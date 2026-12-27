// HIGH OFFICE — core: game state, fight flow (intro → fight → KO/TIME → finisher → result), camera,
// hitstop, persistence. Port of js/core.js. Every other module extends `Game` with its own impl block.
use crate::audio::{music, sfx};
use crate::fighter::{CombatS, Ctrl, Fighter};
use crate::gfx::*;
use crate::input::{Input, Remote, A};
use crate::plat;
use crate::roster::{self, Def};
use crate::stash::Stash;

pub const W: f32 = 1280.0;
pub const H: f32 = 720.0;

#[derive(Clone, Copy, Debug)]
pub struct Cam { pub x: f32, pub shake: f32, pub zoom: f32, pub zoom_target: f32 }

#[derive(Clone, Debug)]
pub struct Settings { pub difficulty: &'static str, pub stage: String, pub muted: bool, /// 0 = 3D, as detailed as the PC can keep smooth, 1 = 3D always at its best, 2 = light 3D, 3 = the original flat stages
    pub gfx: u8 }
impl Default for Settings { fn default() -> Self { Settings { difficulty: "normal", stage: "ladder".into(), muted: false, gfx: 0 } } }
pub const DIFFS: [&str; 4] = ["easy", "normal", "hard", "nightmare"];

#[derive(Clone, Copy, Debug, Default)]
pub struct LastResult { pub won: bool, pub greenout: bool, pub spotless: bool, pub versus: bool, pub winner: i32 }

pub struct Game {
    pub w: f32, pub h: f32, pub floor_y: f32, pub arena_w: f32,
    pub t: f32, pub dt: f32, pub state: &'static str, pub state_t: f32,
    pub ladder_index: usize, pub best: usize, pub opponent: Option<&'static Def>,
    pub fs: Vec<Fighter>, pub round: i32, pub wins: [i32; 2], pub timer: f32,
    pub fight_phase: &'static str, pub phase_t: f32, pub controls_enabled: bool, pub paused: bool,
    pub cam: Cam, pub hitstop: f32, pub slowmo: f32, pub last_result: Option<LastResult>, pub match_taken: f32,
    pub versus: bool, pub net_guest: bool, pub round_winner: usize,
    pub settings: Settings, pub greened: Vec<usize>,
    pub cb: CombatS, pub stash: Stash, pub input: Input, pub remote: Remote,
    pub ui: crate::ui::Ui, pub stage: crate::stage::StageS, pub fin: crate::finishers::FinS,
    pub fight_called: bool, pub hotboxed: bool, pub greened_now: bool, pub over_delay: f32, pub ladder_save: Option<usize>,
    pub quit: bool, pub open_garage: bool, pub fight_seq: u32,
    pub ml: crate::movelist::MoveList, pub cheats: crate::cheats::Cheats,
    pub garage: Option<Box<crate::garage::Garage>>, pub garage_script: Option<String>,
    pub net: crate::net::Net,
    /// smoothed animation state, one per fighter (drawing only: never part of the simulation)
    pub rigs: [crate::anim::Rig; 2],
    pub vis: crate::view::Vis,
    /// the film behind the title screen; `is_reel` marks the game that film runs in
    pub reel: Option<Box<crate::reel::Reel>>, pub is_reel: bool,
}

/// Set by the screenshot test mode: nothing is written to disk.
pub static TEST_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn test_mode() -> bool { TEST_MODE.load(std::sync::atomic::Ordering::Relaxed) }

impl Game {
    pub fn new() -> Game {
        let mut g = Game {
            w: W, h: H, floor_y: 600.0, arena_w: 2000.0, t: 0.0, dt: 0.0, state: "title", state_t: 0.0,
            ladder_index: 0, best: 0, opponent: None, fs: vec![], round: 1, wins: [0, 0], timer: 99.0,
            fight_phase: "intro", phase_t: 0.0, controls_enabled: false, paused: false,
            cam: Cam { x: 360.0, shake: 0.0, zoom: 1.0, zoom_target: 1.0 }, hitstop: 0.0, slowmo: 1.0, last_result: None, match_taken: 0.0,
            versus: false, net_guest: false, round_winner: 0, settings: Settings::default(), greened: vec![],
            cb: CombatS { impact_frames: true, ..Default::default() }, stash: Stash::default(), input: Input::default(), remote: Remote::default(),
            ui: Default::default(), stage: Default::default(), fin: Default::default(),
            fight_called: false, hotboxed: false, greened_now: false, over_delay: 2.2, ladder_save: None, quit: false, open_garage: false, fight_seq: 0,
            ml: Default::default(), cheats: Default::default(), garage: None, garage_script: None, net: Default::default(), rigs: Default::default(), vis: Default::default(), reel: None, is_reel: false,
        };
        g.load();
        g.opponent = roster::ladder().get(g.ladder_index);
        g
    }

    // ---------- persistence ----------
    pub fn load(&mut self) {
        let Some(s) = plat::load("save.txt") else { return };
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k.trim() {
                "best" => self.best = v.trim().parse::<usize>().unwrap_or(0).min(19),
                "difficulty" => if let Some(d) = DIFFS.iter().find(|d| **d == v.trim()) { self.settings.difficulty = d; },
                "stage" => self.settings.stage = v.trim().to_string(),
                "graphics" => self.settings.gfx = v.trim().parse::<u8>().unwrap_or(0).min(3),
                "muted" => self.settings.muted = v.trim() == "1",
                "greened" => self.greened = v.split(',').filter_map(|x| x.trim().parse().ok()).collect(),
                _ => {}
            }
        }
    }
    pub fn save(&self) {
        if test_mode() || self.is_reel { return; }
        let (diff, stage) = self.net_saved().map(|(d, s)| (*d, s.as_str())).unwrap_or((self.settings.difficulty, self.settings.stage.as_str()));
        let gr: Vec<String> = self.greened.iter().map(|x| x.to_string()).collect();
        let s = format!("best={}\ndifficulty={}\nstage={}\nmuted={}\ngraphics={}\ngreened={}\n", self.best, diff, stage,
            if self.settings.muted { 1 } else { 0 }, self.settings.gfx, gr.join(","));
        plat::store("save.txt", &s);
    }

    // ---------- helpers other modules call ----------
    pub fn shake(&mut self, px: f32) { self.cam.shake = self.cam.shake.max(px); }
    pub fn add_hitstop(&mut self, s: f32) { self.hitstop = self.hitstop.max(s.min(0.25)); }
    pub fn announce(&mut self, text: &str, sub: &str, dur: f32) { self.ui.announce(text, sub, dur); }
    pub fn pop(&mut self, x: f32, y: f32, text: &str, color: &str) { self.cb.pop(x, y, text, color); }
    pub fn player(&self) -> Option<&Fighter> { self.fs.first() }
    pub fn enemy(&self) -> Option<&Fighter> { self.fs.get(1) }

    // ---------- flow ----------
    pub fn set_state(&mut self, s: &'static str) { self.state = s; self.state_t = 0.0; self.paused = false; }
    pub fn set_phase(&mut self, p: &'static str) { self.fight_phase = p; self.phase_t = 0.0; }
    pub fn to_title(&mut self) { self.set_state("title"); music("menu"); }
    pub fn to_howto(&mut self) { self.set_state("howto"); }
    pub fn to_roster(&mut self) { self.set_state("roster"); }
    pub fn to_ladder(&mut self) { self.opponent = roster::ladder().get(self.ladder_index); self.set_state("ladder"); music("menu"); }
    pub fn new_run(&mut self) { self.ladder_index = 0; self.to_ladder(); }
    pub fn continue_run(&mut self) { self.ladder_index = self.best; self.to_ladder(); }
    pub fn to_versus(&mut self) { self.opponent = roster::ladder().get(self.ladder_index); self.set_state("versus"); sfx("select"); }

    /// LAN versus: the host is P1 (keyboard), player 2 drives the right-hand fighter through the network.
    pub fn start_versus(&mut self, d1: &'static Def, d2: &'static Def) {
        self.versus = true;
        self.fight_seq += 1;
        if self.ladder_save.is_none() { self.ladder_save = Some(self.ladder_index); }
        self.ladder_index = (rnd() * 20.0) as usize % 20; // a different stage each match when STAGE is set to ROTATE
        self.opponent = Some(d2);
        let diff = self.settings.difficulty;
        let mut p = Fighter::new(d1, 'p', 0, false, diff); p.ctrl = Ctrl::Local;
        let mut e = Fighter::new(d2, 'e', 0, false, diff); e.ctrl = Ctrl::Peer;
        self.fs = vec![p, e];
        self.round = 1; self.wins = [0, 0]; self.match_taken = 0.0; self.last_result = None;
        self.set_state("fight");
        music("fight");
        self.start_round();
    }
    pub fn start_fight(&mut self) {
        self.versus = false;
        self.fight_seq += 1;
        let lad = roster::ladder();
        self.ladder_index = self.ladder_index.min(lad.len().saturating_sub(1));
        let opp = &lad[self.ladder_index];
        self.opponent = Some(opp);
        let diff = self.settings.difficulty;
        let mut p = Fighter::new(&roster::roster().player, 'p', 0, false, diff); p.ctrl = Ctrl::Local;
        let e = Fighter::new(opp, 'e', self.ladder_index as i32, true, diff);
        self.fs = vec![p, e];
        self.round = 1; self.wins = [0, 0]; self.match_taken = 0.0; self.last_result = None;
        self.set_state("fight");
        music(if self.ladder_index >= 17 { "boss" } else { "fight" });
        self.start_round();
    }
    pub fn after_victory(&mut self) {
        if self.ladder_index >= 19 { self.set_state("champion"); music("victory"); return; }
        self.ladder_index += 1;
        self.best = self.best.max(self.ladder_index); self.save();
        self.to_ladder();
    }
    pub fn retry(&mut self) { self.to_versus(); }
    pub fn toggle_pause(&mut self) { if self.state == "fight" { self.paused = !self.paused; sfx(if self.paused { "back" } else { "confirm" }); } }
    pub fn quit_fight(&mut self) {
        self.paused = false;
        if self.versus { self.net_to_select(); } else { self.to_ladder(); }
    }

    fn start_round(&mut self) {
        self.combat_reset_round();
        self.stash_reset();
        self.timer = 99.0; self.slowmo = 1.0; self.hitstop = 0.0; self.cam.zoom_target = 1.0;
        self.controls_enabled = false;
        for f in self.fs.iter_mut() { f.taken = 0.0; }
        self.cam.x = self.clamp_cam((self.fs[0].x + self.fs[1].x) / 2.0 - self.w / 2.0);
        self.set_phase("intro");
        let sub = if self.round == 3 { "TIEBREAKER".to_string() } else { self.opponent.map(|o| o.name.to_uppercase()).unwrap_or_default() };
        self.announce(&format!("ROUND {}", self.round), &sub, 1.2);
        sfx("round");
        self.input.clear_history();
        self.fight_called = false; self.hotboxed = false; self.greened_now = false;
        self.stage_on_round();
        self.cheats_round_reset();
    }
    pub fn clamp_cam(&self, x: f32) -> f32 { x.min(self.arena_w - self.w).max(0.0) }

    fn update_fight(&mut self, dt: f32) {
        self.phase_t += dt;
        if self.fs.len() < 2 { return; }
        let before = self.fs[0].hp;
        // simulation
        let sim_dt = dt * self.slowmo * if self.versus { 1.0 } else { self.cheats.speed() };
        let cheats = !self.versus;
        if cheats { self.cheats_pre_sim(); }
        if !self.net_guest { self.combat_update(sim_dt); }
        if cheats { self.cheats_post_sim(sim_dt); }
        self.stash_update(sim_dt);
        if cheats { self.cheats_post_stash(sim_dt); }
        if self.fs[0].hp < before { self.match_taken += before - self.fs[0].hp; }
        // camera
        let target = self.clamp_cam((self.fs[0].x + self.fs[1].x) / 2.0 - self.w / 2.0);
        self.cam.x += (target - self.cam.x) * (dt * 6.0).min(1.0);
        if self.net_guest { return; } // the host runs the match flow
        match self.fight_phase {
            "intro" => {
                if self.phase_t > 1.3 && !self.fight_called {
                    self.fight_called = true;
                    self.announce("SPARK IT!", "", 0.9); sfx("fight");
                }
                if self.phase_t > 2.1 { self.set_phase("fight"); self.controls_enabled = true; self.fight_called = false; }
            }
            "fight" => {
                self.timer = (self.timer - dt).max(0.0);
                let (p, e) = (&self.fs[0], &self.fs[1]);
                let (p_down, e_down, time_up) = (p.hp <= 0.0, e.hp <= 0.0, self.timer <= 0.0);
                if p_down || e_down || time_up {
                    self.controls_enabled = false;
                    let winner = if p_down && e_down { if p.hp >= e.hp { 0 } else { 1 } }
                        else if e_down { 0 } else if p_down { 1 }
                        else if p.hp / p.max_hp >= e.hp / e.max_hp { 0 } else { 1 };
                    self.round_winner = winner;
                    self.wins[winner] += 1;
                    self.slowmo = if time_up { 1.0 } else { 0.35 };
                    self.announce(if time_up { "TIME!" } else { "K.O." }, "", 1.6);
                    sfx(if time_up { "round" } else { "ko" });
                    self.shake(if time_up { 0.0 } else { 18.0 });
                    self.set_phase("roundEnd");
                }
            }
            "roundEnd" => {
                if self.phase_t > 0.9 { self.slowmo = 1.0; }
                if self.phase_t > 2.6 {
                    if self.versus && (self.wins[0] >= 2 || self.wins[1] >= 2) { // LAN match over: no finisher, straight to the result
                        let p1 = self.wins[0] >= 2;
                        let wi = if p1 { 0 } else { 1 };
                        self.last_result = Some(LastResult { won: p1, versus: true, winner: if p1 { 1 } else { 2 }, ..Default::default() });
                        self.fs[wi].set_state("victory");
                        let nm = self.fs[wi].def.name.to_uppercase();
                        self.announce(if p1 { "PLAYER 1 WINS" } else { "PLAYER 2 WINS" }, &nm, 2.0);
                        sfx("cheer");
                        self.over_delay = 2.4;
                        self.set_phase("over");
                    } else if self.wins[0] >= 2 {
                        // deciding round won by player -> finisher chance
                        self.fs[1].hp = 0.0;
                        self.fs[1].set_state("dizzy");
                        self.fs[1].stun_t = 99.0;
                        self.fs[0].set_state("idle");
                        self.input.clear_history();
                        self.announce("SMOKE 'EM OUT!", "PICK A FINISHER  •  ↓  ↓  E", 1.8);
                        sfx("cheer");
                        self.set_phase("finishPrompt");
                        self.fin_reset();
                    } else if self.wins[1] >= 2 {
                        self.end_fight(false, false, None);
                    } else {
                        self.round += 1;
                        self.start_round();
                    }
                }
            }
            "finishPrompt" => {
                match self.fin_prompt() {
                    Some("start") => { self.set_phase("finisher"); self.fin_start(); }
                    Some("timeout") => { self.fs[1].set_state("ko"); self.fs[1].stun_t = 0.0; sfx("ko"); self.end_fight(true, false, Some(1.6)); }
                    _ => {}
                }
            }
            "finisher" => {
                if self.fin_active() {
                    if self.fin_update(dt) { self.cam.zoom_target = 1.0; self.end_fight(true, true, Some(0.0)); }
                    return;
                }
                // fallback: the classic bong hotbox
                if self.phase_t < 1.7 && self.fs[0].state != "stash" { self.fs[0].set_state("stash"); self.fs[0].stash_item = Some("bong"); }
                if self.phase_t > 0.7 && !self.hotboxed {
                    self.hotboxed = true;
                    let (x, y) = (self.fs[1].x, self.floor_y - 100.0);
                    self.hotbox(Some(x), Some(y));
                    sfx("inhale");
                }
                if self.phase_t > 1.9 && !self.greened_now {
                    self.greened_now = true;
                    self.fs[1].set_state("greenout"); self.fs[1].stun_t = 99.0;
                    self.fs[0].set_state("victory");
                    let short = self.opponent.map(|o| o.short).unwrap_or("");
                    self.announce("GREENOUT!", &format!("{short} IS ON THE COUCH NOW"), 2.4);
                    sfx("greenout");
                    self.shake(10.0);
                }
                if self.phase_t > 5.0 { self.hotboxed = false; self.greened_now = false; self.cam.zoom_target = 1.0; self.end_fight(true, true, Some(0.0)); }
            }
            "over" => {
                if self.phase_t > self.over_delay && self.versus { self.set_state("vsresult"); music("victory"); return; }
                if self.phase_t > self.over_delay {
                    let won = self.last_result.map(|r| r.won).unwrap_or(false);
                    self.set_state(if won { "victory" } else { "defeat" });
                    music(if won { "victory" } else { "menu" });
                }
            }
            _ => {}
        }
    }

    pub fn end_fight(&mut self, won: bool, greenout: bool, delay: Option<f32>) {
        self.controls_enabled = false;
        let spotless = won && self.match_taken <= 0.0;
        self.last_result = Some(LastResult { won, greenout, spotless, ..Default::default() });
        if won && spotless && !greenout { self.announce("SPOTLESS SESH", "NOT ONE HIT TAKEN", 1.6); }
        if won { self.best = self.best.max((self.ladder_index + 1).min(19)); self.save(); }
        if won { self.fs[0].set_state("victory"); } else { self.fs[1].set_state("victory"); }
        self.over_delay = delay.unwrap_or(2.2);
        self.set_phase("over");
    }

    // ---------- render ----------
    fn draw_fight(&mut self, c: &mut Ctx) {
        if self.draw_fight_3d(c) {
            self.stage_title(c); self.combat_draw_screen(c); self.stash_draw_screen(c); self.fin_draw_screen(c); self.ui_draw_hud(c); return;
        }
        let z = self.cam.zoom;
        let sx = if self.cam.shake > 0.0 { (rnd() * 2.0 - 1.0) * self.cam.shake } else { 0.0 };
        let sy = if self.cam.shake > 0.0 { (rnd() * 2.0 - 1.0) * self.cam.shake * 0.6 } else { 0.0 };
        c.save();
        if (z - 1.0).abs() > 1e-4 {
            let fy = self.floor_y - 150.0;
            c.translate(self.w / 2.0, fy); c.scale(z, z); c.translate(-self.w / 2.0, -fy);
        }
        c.translate(sx, sy);
        self.stage_draw_back(c);
        c.save();
        c.translate(-self.cam.x.round(), 0.0);
        self.stage_draw_mid(c);
        self.stash_draw_world_back(c);
        self.combat_draw_world(c, None);
        self.fin_draw_world(c);
        self.stash_draw_world_front(c);
        c.restore();
        self.stage_draw_front(c);
        c.restore();
        self.combat_draw_screen(c);
        self.stash_draw_screen(c);
        self.fin_draw_screen(c);
        self.ui_draw_hud(c);
    }

    /// One frame: input → update → draw. `pads` = actions held on any gamepad.
    pub fn frame(&mut self, c: &mut Ctx, dt: f32, pads: [bool; crate::input::NA]) {
        self.vis.real_dt = dt;
        let dt = dt.clamp(0.0, 0.05);
        if self.net_locked() { self.net_frame(c, dt, pads); return; } // LAN match: fixed 60 Hz lockstep
        self.t += dt; self.dt = dt; self.state_t += dt;
        self.input.begin_frame(self.t, pads);
        if self.open_garage { self.open_garage = false; self.enter_garage(c); }
        if self.state == "garage" { self.garage_frame(c, dt); return; }
        self.sim_step(dt);
        self.draw_all(c);
        self.net_end_frame();
    }
    /// A frame nobody looks at (fast-forward for screenshots).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn frame_unseen(&mut self, dt: f32, pads: [bool; crate::input::NA]) { self.t += dt; self.dt = dt; self.state_t += dt; self.input.begin_frame(self.t, pads); self.sim_step(dt); self.cb.hits.clear(); if self.state == "title" { self.reel_skip(dt); } }
    /// Input -> update, with no drawing (also one LAN lockstep tick).
    pub fn sim_step(&mut self, dt: f32) {
        if self.state == "fight" && (self.input.pressed(A::Pause) || self.input.pressed(A::Back)) && self.fight_phase != "over" && !self.versus_guest_lock() {
            self.toggle_pause();
        }
        self.net_tick(dt);
        if self.net_owns() { self.net_update(dt); } else { self.ui_update(dt); }
        if self.state == "fight" && !self.paused {
            if self.hitstop > 0.0 { self.hitstop -= dt; for f in &mut self.fs { f.hold_buffer(dt); } } else { self.update_fight(dt); }
            self.cam.shake = (self.cam.shake - dt * 40.0).max(0.0);
            self.cam.zoom += (self.cam.zoom_target - self.cam.zoom) * (dt * 5.0).min(1.0);
        } else if self.state != "fight" {
            self.cam.zoom = 1.0; self.cam.shake = 0.0;
        }
    }
    pub fn draw_all(&mut self, c: &mut Ctx) {
        c.reset_transform();
        c.clear_rect(0.0, 0.0, self.w, self.h);
        if self.state == "fight" && self.fs.len() == 2 { self.draw_fight(c); }
        else if self.net_owns() { self.net_draw(c); }
        else { self.ui_draw_screen(c); }
    }
    // ---------- the garage (chill mode) ----------
    fn enter_garage(&mut self, c: &mut Ctx) {
        if self.garage.is_none() {
            match crate::garage::Garage::new(c) {
                Ok(g) => self.garage = Some(Box::new(g)),
                Err(e) => {
                    plat::store("garage_error.txt", &e);
                    self.announce("GARAGE CLOSED", "YOUR GRAPHICS DRIVER COULD NOT OPEN THE 3D ROOM", 3.0); return;
                }
            }
        }
        self.set_state("garage");
        if let Some(g) = self.garage.as_mut() { g.open(); if let Some(s) = self.garage_script.take() { g.script(&s); } }
        self.input.blur();
    }
    fn garage_frame(&mut self, c: &mut Ctx, dt: f32) {
        c.reset_transform();
        c.clear_rect(0.0, 0.0, self.w, self.h);
        let muted = self.settings.muted;
        if self.vis.set.is_none() { self.vis.set = crate::set3d::Set3D::new(c).ok().map(Box::new); }
        let left = match (self.garage.as_mut(), self.vis.set.as_mut()) { (Some(g), Some(set)) => { set.quality(match self.settings.gfx { 3 => 2, q => q }); set.pace(dt); g.frame(c, dt, &self.input, muted, set) } _ => true };
        if left { self.to_title(); self.ui_draw_screen(c); }
    }
    /// The mouse belongs to the camera right now (hide and capture the pointer).
    pub fn wants_mouse_lock(&self) -> bool { self.state == "garage" && self.garage.as_ref().map(|g| g.wants_lock()).unwrap_or(false) }
    fn versus_guest_lock(&self) -> bool { false }
}
