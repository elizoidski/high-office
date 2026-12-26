// HIGH OFFICE — "THE BACK ROOM" cheat menu, opened by a secret 12-input code on the title screen or the
// pause menu: ← ← → → E ↓ ↑ J K J U E. Port of js/cheats.js. Settings persist in %APPDATA%\HighOffice\cheats.txt.
use crate::audio::sfx;
use crate::game::Game;
use crate::gfx::*;
use crate::input::A;
use crate::stash::{self, Buff, Pickup};

const CODE: [A; 12] = [A::Left, A::Left, A::Right, A::Right, A::Stash, A::Down, A::Up, A::Punch, A::Kick, A::Punch, A::Special, A::Stash];
const CODE_WINDOW: f32 = 9.0;
const SPEEDS: [f32; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];
const SIZES: [&str; 3] = ["tiny", "normal", "giant"];
const ROWS: [&str; 17] = ["GOD MODE", "INFINITE CONTACT HIGH", "ONE-HIT KO", "NEVER GREEN OUT", "FREEZE THE CLOCK", "FREEZE OPPONENT",
    "GAME SPEED", "LOW GRAVITY", "INFINITE AIR JUMPS", "PLAYER SIZE", "PERMA-TRIP", "ITEM RAIN", "GIVE ITEM NOW", "SHOW HITBOXES",
    "UNLOCK ALL RUNGS", "ALL CHEATS OFF", "CLOSE"];

pub struct Cheats {
    pub god: bool, pub meter: bool, pub one_hit: bool, pub no_green: bool, pub timer: bool, pub freeze_ai: bool,
    pub speed: f32, pub low_grav: bool, pub air_jumps: bool, pub size: &'static str, pub trip: bool, pub rain: &'static str,
    pub hitboxes: bool, pub give: &'static str, pub unlocked: bool,
    pub open: bool, sel: usize, open_t: f32, toast: f32, toast_text: String, last_code_t: f32, rain_t: f32,
}
impl Default for Cheats {
    fn default() -> Self {
        let mut c = Cheats { god: false, meter: false, one_hit: false, no_green: false, timer: false, freeze_ai: false, speed: 1.0,
            low_grav: false, air_jumps: false, size: "normal", trip: false, rain: "off", hitboxes: false, give: "fatty", unlocked: false,
            open: false, sel: 0, open_t: 0.0, toast: 0.0, toast_text: String::new(), last_code_t: -99.0, rain_t: 1.5 };
        c.load();
        c
    }
}
fn path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    let dir = std::path::Path::new(&base).join("HighOffice");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join("cheats.txt"))
}
fn onoff(v: bool) -> String { if v { "ON".into() } else { "OFF".into() } }
fn item_name(id: &str) -> String { let it = stash::item(id); it.short.unwrap_or(it.name).to_uppercase() }
fn cyc<T: PartialEq + Copy>(list: &[T], v: T, d: i32) -> T {
    let n = list.len() as i32;
    let i = list.iter().position(|x| *x == v).map(|i| i as i32).unwrap_or(-1);
    list[((i + d) % n + n) as usize % n as usize]
}
fn rain_opts() -> Vec<&'static str> { let mut v = vec!["off", "random"]; v.extend(stash::ORDER.iter().copied()); v }

impl Cheats {
    fn load(&mut self) {
        if crate::game::test_mode() { return; }
        let Some(s) = path().and_then(|p| std::fs::read_to_string(p).ok()) else { return };
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (v, b) = (v.trim(), v.trim() == "1");
            match k.trim() {
                "god" => self.god = b, "meter" => self.meter = b, "oneHit" => self.one_hit = b, "noGreen" => self.no_green = b,
                "timer" => self.timer = b, "freezeAI" => self.freeze_ai = b, "lowGrav" => self.low_grav = b, "airJumps" => self.air_jumps = b,
                "trip" => self.trip = b, "hitboxes" => self.hitboxes = b, "unlocked" => self.unlocked = b,
                "speed" => if let Ok(x) = v.parse::<f32>() { if SPEEDS.contains(&x) { self.speed = x; } },
                "size" => if let Some(z) = SIZES.iter().find(|z| **z == v) { self.size = z; },
                "rain" => if let Some(z) = rain_opts().into_iter().find(|z| *z == v) { self.rain = z; },
                "give" => if let Some(z) = stash::intern(v) { self.give = z; },
                _ => {}
            }
        }
    }
    fn save(&self) {
        if crate::game::test_mode() { return; }
        let Some(p) = path() else { return };
        let b = |x: bool| if x { 1 } else { 0 };
        let s = format!("god={}\nmeter={}\noneHit={}\nnoGreen={}\ntimer={}\nfreezeAI={}\nspeed={}\nlowGrav={}\nairJumps={}\nsize={}\ntrip={}\nrain={}\nhitboxes={}\ngive={}\nunlocked={}\n",
            b(self.god), b(self.meter), b(self.one_hit), b(self.no_green), b(self.timer), b(self.freeze_ai), self.speed, b(self.low_grav),
            b(self.air_jumps), self.size, b(self.trip), self.rain, b(self.hitboxes), self.give, b(self.unlocked));
        let _ = std::fs::write(p, s);
    }
    pub fn any_on(&self) -> bool {
        self.god || self.meter || self.one_hit || self.no_green || self.timer || self.freeze_ai || self.speed != 1.0 || self.low_grav
            || self.air_jumps || self.size != "normal" || self.trip || self.rain != "off" || self.hitboxes
    }
    fn say(&mut self, t: &str) { self.toast_text = t.to_string(); self.toast = 1.6; }
    fn value(&self, i: usize) -> String {
        match i {
            0 => onoff(self.god), 1 => onoff(self.meter), 2 => onoff(self.one_hit), 3 => onoff(self.no_green), 4 => onoff(self.timer),
            5 => onoff(self.freeze_ai), 6 => format!("{}x", self.speed), 7 => onoff(self.low_grav), 8 => onoff(self.air_jumps),
            9 => self.size.to_uppercase(), 10 => onoff(self.trip),
            11 => match self.rain { "off" => "OFF".into(), "random" => "RANDOM".into(), r => item_name(r) },
            12 => format!("◀ {} ▶", item_name(self.give)), 13 => onoff(self.hitboxes),
            _ => String::new(),
        }
    }
    /// Effective game-speed multiplier.
    pub fn speed(&self) -> f32 { self.speed }
    pub fn freeze_ai(&self) -> bool { self.freeze_ai }
}

impl Game {
    fn cheat_code_entered(&mut self) -> bool {
        let h = &self.input.history;
        let n = CODE.len();
        if h.len() < n { return false; }
        let tail = &h[h.len() - n..];
        let last = tail[n - 1].t;
        if last != self.t && self.t - last > 0.05 { return false; }
        if last - tail[0].t > CODE_WINDOW || last <= self.cheats.last_code_t { return false; }
        if tail.iter().zip(CODE.iter()).any(|(p, a)| p.a != *a) { return false; }
        self.cheats.last_code_t = last;
        true
    }
    fn set_trip(&mut self, on: bool) {
        let Some(p) = self.fs.first_mut() else { return };
        p.buffs.retain(|b| !b.cheat);
        if on {
            let mk = |id: &'static str| Buff { t: 0.5, match_long: true, cheat: true, ..Buff::new(id, 99999.0) };
            p.buffs.push(Buff { foe_time: 0.75, meter_gain: 1.5, ..mk("acid") });
            p.buffs.push(Buff { dodge: 0.3, dmg: 0.9, ..mk("shrooms") });
            p.buffs.push(mk("peyote"));
        }
    }
    fn give_now(&mut self) {
        if self.state != "fight" || self.fs.is_empty() { self.cheats.say("ONLY DURING A FIGHT"); sfx("back"); return; }
        let id = self.cheats.give;
        let (x, y) = (self.fs[0].x, self.floor_y);
        self.stash.pickups.push(Pickup { id, x, y, vy: 0.0, rot: 0.0, vr: 0.0, chute: false, chute_t: 0.0, landed: true, touched: true,
            life: 12.0, age: 0.0, land_t: 1.0, seed: rnd() * 10.0 });
        let n = self.stash.pickups.len();
        let ok = self.stash_try_use(0);
        if !ok && self.stash.pickups.len() == n { self.stash.pickups.pop(); }
        let msg = if ok { format!("{} — ENJOY", item_name(id)) } else { "CAN’T USE IT RIGHT NOW".into() };
        self.cheats.say(&msg);
    }
    fn cheat_change(&mut self, i: usize, d: i32) {
        let c = &mut self.cheats;
        match i {
            0 => c.god = !c.god, 1 => c.meter = !c.meter, 2 => c.one_hit = !c.one_hit, 3 => c.no_green = !c.no_green,
            4 => c.timer = !c.timer, 5 => c.freeze_ai = !c.freeze_ai,
            6 => c.speed = cyc(&SPEEDS, c.speed, if d == 0 { 1 } else { d }),
            7 => c.low_grav = !c.low_grav, 8 => c.air_jumps = !c.air_jumps,
            9 => c.size = cyc(&SIZES, c.size, if d == 0 { 1 } else { d }),
            10 => { c.trip = !c.trip; let on = c.trip; self.set_trip(on); }
            11 => c.rain = cyc(&rain_opts(), c.rain, if d == 0 { 1 } else { d }),
            12 => if d != 0 { c.give = cyc(&stash::ORDER, c.give, d); } else { self.give_now(); },
            13 => c.hitboxes = !c.hitboxes,
            14 => if d == 0 { self.best = 19; self.save(); self.cheats.say("ALL 20 RUNGS UNLOCKED"); sfx("cheer"); },
            15 => if d == 0 {
                let u = (c.give, c.unlocked);
                *c = Cheats { give: u.0, unlocked: u.1, open: true, sel: c.sel, open_t: c.open_t, ..Cheats::blank() };
                self.set_trip(false); self.cheats.save(); self.cheats.say("ALL CHEATS OFF");
            },
            16 => if d == 0 { self.cheats.open = false; self.cheats.save(); sfx("back"); },
            _ => {}
        }
    }
    /// Runs first in the UI update. true = the cheat menu ate this frame.
    pub fn cheats_update(&mut self) -> bool {
        let dt = self.dt;
        self.cheats.toast = (self.cheats.toast - dt).max(0.0);
        if self.cheats.open {
            self.cheats.open_t += dt;
            if self.state == "fight" && !self.paused { self.cheats.open = false; self.cheats.save(); return true; }
            if self.cheats.open_t < 0.15 { return true; }
            let p = |a: A| self.input.pressed(a);
            if p(A::Back) { self.cheats.open = false; self.cheats.save(); sfx("back"); return true; }
            let n = ROWS.len();
            if p(A::Up) { self.cheats.sel = (self.cheats.sel + n - 1) % n; sfx("select"); }
            if p(A::Down) { self.cheats.sel = (self.cheats.sel + 1) % n; sfx("select"); }
            let d = if p(A::Left) { Some(-1) } else if p(A::Right) { Some(1) } else if p(A::Confirm) || p(A::Punch) { Some(0) } else { None };
            if let Some(d) = d {
                let i = self.cheats.sel;
                let before = self.cheats.value(i);
                self.cheat_change(i, d);
                if i != 16 { sfx(if self.cheats.value(i) != before || d == 0 { "confirm" } else { "select" }); self.cheats.save(); }
            }
            return true;
        }
        let can = self.state == "title" || (self.state == "fight" && self.paused && !self.versus);
        if can && self.cheat_code_entered() {
            self.cheats.open = true; self.cheats.sel = 0; self.cheats.open_t = 0.0;
            if !self.cheats.unlocked { self.cheats.unlocked = true; self.cheats.save(); }
            sfx("super"); self.cheats.say("WELCOME TO THE BACK ROOM");
            return true;
        }
        false
    }
    /// Before the combat sim.
    pub fn cheats_pre_sim(&mut self) {
        if self.fs.len() < 2 { return; }
        let c = &self.cheats;
        self.fs[0].dmg_scale = if c.one_hit { 60.0 } else { 1.0 };
        self.fs[0].cheat_size = match c.size { "giant" => 1.5, "tiny" => 0.65, _ => 1.0 };
        if c.timer { self.timer = 99.0; }
        let has = self.fs[0].buffs.iter().any(|b| b.cheat);
        let (trip, freeze) = (c.trip, c.freeze_ai);
        self.cb.debug = c.hitboxes;
        if trip && !has { self.set_trip(true); }
        if !trip && has { self.set_trip(false); }
        if freeze { if let Some(ai) = self.fs[1].ai.as_mut() { ai.held = [false; crate::input::NA]; ai.press = [false; crate::input::NA]; ai.plan = None; } }
    }
    /// After the combat sim (dt already scaled by game speed).
    pub fn cheats_post_sim(&mut self, dt: f32) {
        if self.fs.len() < 2 { return; }
        let c = &self.cheats;
        let (god, meter, ng, aj, lg) = (c.god, c.meter, c.no_green, c.air_jumps, c.low_grav);
        if c.freeze_ai { if let Some(ai) = self.fs[1].ai.as_mut() { ai.held = [false; crate::input::NA]; ai.press = [false; crate::input::NA]; } }
        let p = &mut self.fs[0];
        if god && p.hp > 0.0 { p.hp = p.max_hp; }
        if meter { p.meter = 100.0; }
        if ng { p.high = 0.0; }
        if aj && p.state == "jump" { p.dj = false; }
        if (aj || lg) && p.y < 90.0 { p.y = 90.0; if p.vy < 0.0 { p.vy = 0.0; } }
        if lg { for f in self.fs.iter_mut() { if !f.on_ground && f.state != "ko" { f.vy -= 1450.0 * dt; } } }
    }
    /// After the stash update.
    pub fn cheats_post_stash(&mut self, dt: f32) {
        if self.fs.is_empty() { return; }
        if self.cheats.god && self.fs[0].hp > 0.0 { self.fs[0].hp = self.fs[0].max_hp; }
        if self.cheats.no_green { self.fs[0].high = 0.0; }
        if self.cheats.rain != "off" && self.fight_phase == "fight" {
            self.cheats.rain_t -= dt;
            if self.cheats.rain_t <= 0.0 && self.stash.pickups.len() < 5 {
                self.cheats.rain_t = 1.4;
                let id = if self.cheats.rain == "random" { stash::ORDER[(rnd() * stash::ORDER.len() as f32) as usize % stash::ORDER.len()] } else { self.cheats.rain };
                let x = clamp(self.cam.x + 120.0 + rnd() * 1040.0, 80.0, self.arena_w - 80.0);
                self.stash.pickups.push(Pickup { id, x, y: -70.0, vy: 0.0, rot: 0.0, vr: (rnd() - 0.5) * 6.0, chute: false, chute_t: 0.0,
                    landed: false, touched: false, life: 12.0, age: 0.0, land_t: 0.0, seed: rnd() * 10.0 });
            }
        }
    }
    pub fn cheats_round_reset(&mut self) { self.cheats.rain_t = 1.5; }

    pub fn cheats_draw_hud_tag(&self, c: &mut Ctx) {
        if self.versus || !self.cheats.any_on() || self.cheats.open { return; }
        c.save();
        c.font("12px Bungee"); c.text_align("center"); c.text_baseline("middle");
        c.line_width(4.0); c.stroke_style("rgba(0,0,0,0.85)"); c.stroke_text("CHEATS ACTIVE", 640.0, 704.0);
        c.fill_style("#ff2bd6"); c.fill_text("CHEATS ACTIVE", 640.0, 704.0);
        c.restore();
    }
    pub fn cheats_draw(&self, c: &mut Ctx) {
        let ch = &self.cheats;
        if ch.toast > 0.0 {
            c.save(); c.global_alpha((ch.toast / 0.3).min(1.0));
            c.font("22px Bungee"); c.text_align("center"); c.text_baseline("middle");
            let y = if ch.open { 676.0 } else { 640.0 };
            c.line_width(6.0); c.stroke_style("#0d0f14"); c.stroke_text(&ch.toast_text, 640.0, y);
            c.fill_style("#39ff6a"); c.fill_text(&ch.toast_text, 640.0, y);
            c.restore();
        }
        if !ch.open { return; }
        c.save();
        c.fill_style("rgba(4,5,9,0.86)"); c.fill_rect(0.0, 0.0, 1280.0, 720.0);
        let (x, y, w, h) = (300.0, 40.0, 680.0, 610.0);
        c.fill_style("#12141b"); c.fill_rect(x, y, w, h);
        let hue = (self.t * 80.0) % 360.0;
        c.stroke_style(hsl(hue, 100.0, 60.0)); c.line_width(3.0); c.stroke_rect(x, y, w, h);
        c.text_baseline("middle");
        c.font("34px Bungee"); c.text_align("center"); c.fill_style(hsl(hue, 100.0, 65.0)); c.fill_text("THE BACK ROOM", 640.0, y + 36.0);
        c.font("600 13px Arial"); c.fill_style("#8a8f98");
        c.fill_text("NOBODY SAW YOU COME IN HERE.   ↑ ↓ PICK   ← → / ENTER CHANGE   ESC CLOSE", 640.0, y + 66.0);
        let rh = 30.0;
        for (i, lab) in ROWS.iter().enumerate() {
            let ry = y + 96.0 + i as f32 * rh;
            let on = i == ch.sel;
            if on { c.fill_style("rgba(245,196,0,0.95)"); c.fill_rect(x + 20.0, ry - rh / 2.0 + 2.0, w - 40.0, rh - 4.0); }
            c.text_align("left"); c.font("16px Bungee");
            c.fill_style(if on { "#12141a" } else { "#e7e9ee" }); c.fill_text(lab, x + 36.0, ry);
            let v = ch.value(i);
            if !v.is_empty() {
                c.text_align("right");
                c.fill_style(if on { "#12141a" } else if v == "OFF" { "#6d727c" } else { "#39ff6a" });
                c.fill_text(&v, x + w - 36.0, ry);
            }
        }
        c.restore();
    }
}

impl Cheats {
    fn blank() -> Cheats {
        Cheats { god: false, meter: false, one_hit: false, no_green: false, timer: false, freeze_ai: false, speed: 1.0,
            low_grav: false, air_jumps: false, size: "normal", trip: false, rain: "off", hitboxes: false, give: "fatty", unlocked: false,
            open: false, sel: 0, open_t: 0.0, toast: 0.0, toast_text: String::new(), last_code_t: -99.0, rain_t: 1.5 }
    }
}
