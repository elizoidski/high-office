// HIGH OFFICE — move list + tagged strings. TAB / H (gamepad BACK) opens it during a fight (it pauses) or on
// the How-to screen. Tag strings with J / ENTER; tagged strings are pinned on the fight HUD and light up input
// by input as you perform them. Port of js/movelist.js.
use crate::audio::sfx;
use crate::game::Game;
use crate::gfx::*;
use crate::input::A;

const MAX_TAGS: usize = 6;
const FD: &str = "Bungee";
const ROW_H: f32 = 21.5;

#[derive(Clone)]
pub struct Mv { pub id: &'static str, pub name: String, pub parts: Vec<(Vec<&'static str>, &'static str)> }
struct Cat { cat: &'static str, list: Vec<Mv> }

macro_rules! mv {
    ($id:expr, $name:expr, [$( ([$($k:expr),*], $s:expr) ),*]) => {
        Mv { id: $id, name: $name.to_string(), parts: vec![$( (vec![$($k),*], $s) ),*] }
    };
}

fn base() -> Vec<Cat> {
    vec![
        Cat { cat: "STRINGS", list: vec![
            mv!("jab3", "Jab Chain", [(["J"], "punch"), (["J"], "punch"), (["J"], "punch")]),
            mv!("closer", "The Closer (launches)", [(["J"], "punch"), (["J"], "punch"), (["K"], "kick")]),
            mv!("spin", "Spin Cycle", [(["K"], "kick"), (["K"], "roundhouse")]),
            mv!("lunge", "Lunge Jab", [(["→", "J"], "fpunch")]),
            mv!("swat", "Swat (anti-air)", [(["←", "J"], "bpunch")]),
            mv!("axe", "Axe Kick (overhead)", [(["→", "K"], "axe")]),
            mv!("launch", "Launcher", [(["↓", "J"], "heavy")]),
            mv!("sweep", "Sweep (low)", [(["↓", "K"], "sweep")]),
            mv!("jumpin", "Jump-in", [(["↑", "J"], "airp"), (["K"], "air")]),
            mv!("dive", "Dive Kick", [(["↑", "↓", "K"], "dive")]),
            mv!("flurry", "Gatling Flurry", [(["J"], "punch"), (["J"], "punch"), (["J"], "punch"), (["J"], "flurry")]),
            mv!("cannon", "Double Palm (wall bounce)", [(["J"], "punch"), (["J"], "punch"), (["J"], "punch"), (["J"], "flurry"), (["J"], "cannon")]),
            mv!("roller", "High Roller (launches)", [(["K"], "kick"), (["J"], "elbow"), (["K"], "knee")]),
            mv!("backfist", "Spinning Backfist", [(["→", "J"], "fpunch"), (["→", "J"], "fpunch2"), (["→", "J"], "backfist")]),
            mv!("tornado", "Tornado (launches)", [(["K"], "kick"), (["K"], "roundhouse"), (["K"], "tornado")]),
            mv!("lowrise", "Low Rise (low launch)", [(["↓", "K"], "sweep"), (["↓", "K"], "lowrise")]),
        ] },
        Cat { cat: "ADVANCED", list: vec![
            mv!("hay", "Haymaker", [(["J"], "punch"), (["HOLD"], "charge"), (["LET GO"], "haymaker")]),
            mv!("slide", "Baseball Slide", [(["→", "→"], "dash"), (["K"], "slide")]),
            mv!("shoulder", "Shoulder Check", [(["→", "→"], "dash"), (["J"], "shoulder")]),
            mv!("stomp", "Floor Pound (hit them down)", [(["↓", "K"], "stomp")]),
            mv!("throw", "Throw", [(["O"], "throw")]),
            mv!("rush", "Rush Down (wall bounce)", [(["→", "J"], "fpunch"), (["→", "J"], "fpunch2"), (["→", "K"], "rushfin")]),
        ] },
        Cat { cat: "AIR", list: vec![
            mv!("airchain", "Air Chain", [(["↑", "J"], "airp"), (["J"], "airp2"), (["K"], "air"), (["K"], "airspin")]),
            mv!("airspike", "Air Spike (ground bounce)", [(["↑", "J"], "airp"), (["J"], "airp2"), (["↓", "J"], "spike")]),
            mv!("airdash", "Air Dash", [(["↑", "→", "→"], "airdash"), (["J"], "airp")]),
            mv!("moonsault", "Moonsault", [(["↑", "←", "K"], "moonsault")]),
            mv!("jcancel", "Jump Cancel", [(["↑", "J"], "airp"), (["K"], "air"), (["↑"], "airjump"), (["J"], "airp")]),
        ] },
        Cat { cat: "COMBOS", list: vec![
            mv!("juggle", "Launch & Juggle", [(["↓", "J"], "heavy"), (["↑", "J"], "airp"), (["K"], "air")]),
            mv!("rollersky", "High Roller to the Sky", [(["K"], "kick"), (["J"], "elbow"), (["K"], "knee"), (["↑"], "sjump"), (["J"], "airp"), (["J"], "airp2"), (["K"], "air"), (["K"], "airspin")]),
            mv!("supcancel", "Special into Super", [(["J"], "punch"), (["U"], "sp0"), (["I"], "super")]),
            mv!("cancel", "Special Cancel", [(["J"], "punch"), (["J"], "punch"), (["U"], "sp0")]),
            mv!("closesup", "Closer into Super", [(["J"], "punch"), (["J"], "punch"), (["K"], "kick"), (["I"], "super")]),
            mv!("spinsp", "Spin into Special", [(["K"], "kick"), (["K"], "roundhouse"), (["↓", "U"], "sp1")]),
            mv!("wall", "Wall Bounce Route", [(["J"], "punch"), (["HOLD"], "charge"), (["LET GO"], "haymaker"), (["↓", "J"], "heavy")]),
            mv!("slidesp", "Slide Cancel", [(["→", "→"], "dash"), (["K"], "slide"), (["U"], "sp0")]),
            mv!("rushcancel2", "Tornado Sky", [(["K"], "kick"), (["K"], "roundhouse"), (["K"], "tornado"), (["↑"], "sjump"), (["J"], "airp"), (["J"], "airp2"), (["↓", "J"], "spike")]),
            mv!("pound", "Pound & Relaunch", [(["↓", "K"], "stomp"), (["↓", "J"], "heavy"), (["↑"], "sjump"), (["J"], "airp"), (["K"], "air"), (["K"], "airspin")]),
            mv!("flurrysp", "Flurry Cancel", [(["J"], "punch"), (["J"], "punch"), (["J"], "punch"), (["J"], "flurry"), (["U"], "sp0")]),
            mv!("shouldersp", "Shoulder to the Wall", [(["→", "→"], "dash"), (["J"], "shoulder"), (["→", "→"], "dash"), (["↓", "J"], "heavy")]),
        ] },
        Cat { cat: "AIR COMBOS", list: vec![
            mv!("sky", "Sky High", [(["↓", "J"], "heavy"), (["↑"], "sjump"), (["J"], "airp"), (["J"], "airp2"), (["K"], "air"), (["K"], "airspin")]),
            mv!("meteor", "Meteor", [(["↓", "J"], "heavy"), (["↑"], "sjump"), (["J"], "airp"), (["J"], "airp2"), (["↓", "J"], "spike")]),
            mv!("closersky", "Closer to the Sky", [(["J"], "punch"), (["J"], "punch"), (["K"], "kick"), (["↑"], "sjump"), (["J"], "airp"), (["K"], "air"), (["K"], "airspin")]),
            mv!("rushcancel", "Rush Dash Cancel", [(["→", "J"], "fpunch"), (["→", "J"], "fpunch2"), (["→", "→"], "dash"), (["↓", "J"], "heavy")]),
            mv!("bounce", "Bounce & Relaunch", [(["↓", "J"], "heavy"), (["↑"], "sjump"), (["J"], "airp"), (["↓", "J"], "spike"), (["↓", "J"], "heavy"), (["↑"], "sjump"), (["J"], "airp"), (["J"], "airp2"), (["K"], "air"), (["K"], "airspin")]),
            mv!("sweeprise", "Sweep Rise", [(["↓", "K"], "sweep"), (["↓", "K"], "lowrise"), (["↑"], "sjump"), (["J"], "airp"), (["J"], "airp2"), (["K"], "air"), (["K"], "airspin")]),
            mv!("moonloop", "Moonsault Loop", [(["↑", "J"], "airp"), (["←", "K"], "moonsault"), (["↑"], "airjump"), (["J"], "airp"), (["K"], "air"), (["K"], "airspin")]),
            mv!("restand", "Air Restand", [(["↑", "J"], "airp"), (["J"], "airp2"), (["K"], "air"), (["↑"], "airjump"), (["J"], "airp"), (["J"], "airp2"), (["↓", "J"], "spike")]),
        ] },
    ]
}
fn vape() -> Cat {
    Cat { cat: "VAPE TRICKS (NIC VAPE)", list: vec![
        mv!("vrings", "O-Rings", [(["E"], "vrings")]),
        mv!("vghost", "Ghost (snaps back)", [(["→", "E"], "vghost")]),
        mv!("vtornado", "Vape Tornado (launches)", [(["↓", "E"], "vtornado")]),
        mv!("vfrench", "French Inhale (+meter)", [(["←", "E"], "vfrench")]),
        mv!("vchase", "Cloud Chaser combo", [(["E"], "vrings"), (["→", "E"], "vghost"), (["↓", "E"], "vtornado")]),
    ] }
}
fn specials_cat(g: &Game) -> Cat {
    let p = &crate::roster::roster().player;
    let (s0, s1, sup) = match g.fs.first() {
        Some(f) => (f.specials[0].name.clone(), f.specials[1].name.clone(), f.super_def.name.to_string()),
        None => (p.specials.first().map(|s| s.name.to_string()).unwrap_or("Special 1".into()),
                 p.specials.get(1).map(|s| s.name.to_string()).unwrap_or("Special 2".into()), p.sup.name.to_string()),
    };
    let or = |s: String, d: &str| if s.is_empty() { d.to_string() } else { s };
    let (s0, s1, sup) = (or(s0, "Special 1"), or(s1, "Special 2"), or(sup, "Contact High"));
    Cat { cat: "YOUR MOVES", list: vec![
        Mv { id: "sp0", name: s0.clone(), parts: vec![(vec!["U"], "sp0")] },
        Mv { id: "sp1", name: s1.clone(), parts: vec![(vec!["↓", "U"], "sp1")] },
        Mv { id: "ex0", name: format!("EX {s0}"), parts: vec![(vec!["L", "+", "U"], "ex0")] },
        Mv { id: "ex1", name: format!("EX {s1}"), parts: vec![(vec!["L", "+", "↓", "U"], "ex1")] },
        Mv { id: "super", name: sup, parts: vec![(vec!["I"], "super")] },
    ] }
}

#[derive(Clone, Copy, Default)]
struct Prog { k: usize, done_t: f32, count: u32 }

pub struct MoveList {
    tags: Vec<String>, open: bool, col: usize, row: usize, open_t: f32, paused_before: bool, note: String, note_t: f32,
    recent: Vec<(String, f32)>, prog: std::collections::HashMap<String, Prog>, last_fseq: u32, last_act: u64,
    cols: Option<Vec<Vec<Cat>>>, cols_seq: u32,
}
impl Default for MoveList {
    fn default() -> Self {
        MoveList { tags: load_tags(), open: false, col: 0, row: 0, open_t: 0.0, paused_before: false, note: String::new(), note_t: 0.0,
            recent: vec![], prog: Default::default(), last_fseq: u32::MAX, last_act: u64::MAX, cols: None, cols_seq: u32::MAX }
    }
}
fn load_tags() -> Vec<String> {
    if crate::game::test_mode() { return vec![]; }
    crate::plat::load("tags.txt")
        .map(|s| s.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).take(MAX_TAGS).collect()).unwrap_or_default()
}
impl MoveList {
    fn save_tags(&self) { if crate::game::test_mode() { return; } crate::plat::store("tags.txt", &self.tags.join("\n")); }
    pub fn is_open(&self) -> bool { self.open }
    pub fn net_reset(&mut self) { self.open = false; self.col = 0; self.row = 0; self.open_t = 0.0; self.note_t = 0.0; self.recent.clear(); self.prog.clear(); }
}

fn is_victim(s: &str) -> bool { matches!(s, "hit" | "launched" | "down" | "ko" | "dizzy" | "stunned" | "greenout" | "blockstun") }

impl Game {
    fn ml_columns(&mut self) -> &Vec<Vec<Cat>> {
        if self.ml.cols.is_none() || self.ml.cols_seq != self.fight_seq {
            let mut b = base().into_iter();
            let (c0, c1, c2, c3, c4) = (b.next().unwrap(), b.next().unwrap(), b.next().unwrap(), b.next().unwrap(), b.next().unwrap());
            let sc = specials_cat(self);
            self.ml.cols = Some(vec![vec![c0, c1], vec![c2, sc, vape()], vec![c3], vec![c4]]);
            self.ml.cols_seq = self.fight_seq;
        }
        self.ml.cols.as_ref().unwrap()
    }
    fn ml_by_id(&mut self, id: &str) -> Option<Mv> {
        self.ml_columns().iter().flatten().flat_map(|c| c.list.iter()).find(|m| m.id == id).cloned()
    }
    fn ml_col_list(&mut self, c: usize) -> Vec<Mv> { self.ml_columns()[c].iter().flat_map(|c| c.list.iter().cloned()).collect() }

    fn step_of(&self) -> Option<String> {
        let f = self.fs.first()?;
        let st = f.state;
        if st == "special" {
            if let Some(sp) = &f.sp {
                let i = f.specials.iter().position(|s| s.name == sp.d.name).unwrap_or(0);
                return Some(format!("{}{}", if sp.ex { "ex" } else { "sp" }, i));
            }
        }
        if st == "jump" { if let Some(tg) = f.jump_tag { return Some(tg.to_string()); } }
        if st == "stash" { if let Some(tr) = f.trick { return Some(format!("v{tr}")); } }
        Some(st.to_string())
    }
    fn progress_of(recent: &[(String, f32)], m: &Mv) -> usize {
        let n = m.parts.len();
        for k in (1..=n.min(recent.len())).rev() {
            let base = recent.len() - k;
            if (0..k).all(|i| recent[base + i].0 == m.parts[i].1) { return k; }
        }
        0
    }
    fn ml_track(&mut self) {
        let Some(f) = self.fs.first() else { return };
        let (act, state) = (f.act_id, f.state);
        if self.fight_seq != self.ml.last_fseq { self.ml.last_fseq = self.fight_seq; self.ml.last_act = act; self.ml.recent.clear(); self.ml.prog.clear(); }
        let now = self.t;
        if is_victim(state) || self.ml.recent.last().map(|r| now - r.1 > 1.1).unwrap_or(false) { self.ml.recent.clear(); }
        let tags = self.ml.tags.clone();
        let moves: Vec<Mv> = tags.iter().filter_map(|id| self.ml_by_id(id)).collect();
        if act != self.ml.last_act {
            self.ml.last_act = act;
            if let Some(s) = self.step_of().filter(|s| s != "idle") {
                self.ml.recent.push((s, now));
                if self.ml.recent.len() > 12 { self.ml.recent.remove(0); }
                for m in &moves {
                    let k = Self::progress_of(&self.ml.recent, m);
                    let p = self.ml.prog.entry(m.id.to_string()).or_insert(Prog { done_t: -9.0, ..Default::default() });
                    if k == m.parts.len() { p.done_t = now; p.count += 1; sfx("select"); }
                }
            }
        }
        for m in &moves {
            let k = if self.ml.recent.is_empty() { 0 } else { Self::progress_of(&self.ml.recent, m) };
            let p = self.ml.prog.entry(m.id.to_string()).or_insert(Prog { done_t: -9.0, ..Default::default() });
            p.k = if now - p.done_t < 0.7 { m.parts.len() } else { k };
            if p.k == m.parts.len() && now - p.done_t >= 0.7 { p.k = 0; }
        }
    }
    fn ml_toggle(&mut self, m: &Mv) {
        if let Some(i) = self.ml.tags.iter().position(|t| t == m.id) {
            self.ml.tags.remove(i); self.ml.note = format!("UNTAGGED {}", m.name.to_uppercase());
        } else if self.ml.tags.len() >= MAX_TAGS {
            self.ml.note = format!("MAX {MAX_TAGS} TAGS: UNTAG ONE FIRST"); sfx("back"); self.ml.note_t = 1.4; return;
        } else {
            self.ml.tags.push(m.id.to_string()); self.ml.note = format!("TAGGED {}", m.name.to_uppercase());
        }
        self.ml.note_t = 1.2; self.ml.save_tags(); sfx("confirm");
    }
    fn ml_close(&mut self) {
        self.ml.open = false;
        if self.state == "fight" && !self.ml.paused_before { self.paused = false; }
        sfx("back");
    }
    /// Runs before the UI update; true = the move list ate this frame's input.
    pub fn movelist_update(&mut self) -> bool {
        let dt = self.dt;
        self.ml.note_t = (self.ml.note_t - dt).max(0.0);
        if self.state == "fight" && !self.paused { self.ml_track(); }
        if self.ml.open {
            if self.state != "fight" && self.state != "howto" { self.ml.open = false; return false; }
            if self.state == "fight" && !self.paused { self.ml.open = false; return true; }
            self.ml.open_t += dt;
            if self.ml.open_t < 0.12 { return true; }
            let p = |a: A| self.input.pressed(a);
            let (close, up, down, left, right, conf, kick) = (p(A::Moves) || p(A::Back), p(A::Up), p(A::Down), p(A::Left), p(A::Right), p(A::Confirm) || p(A::Punch), p(A::Kick));
            if close { self.ml_close(); return true; }
            let l = self.ml_col_list(self.ml.col);
            let n = l.len().max(1);
            if up { self.ml.row = (self.ml.row + n - 1) % n; sfx("select"); }
            if down { self.ml.row = (self.ml.row + 1) % n; sfx("select"); }
            if left || right {
                self.ml.col = (self.ml.col + if right { 1 } else { 3 }) % 4;
                let n2 = self.ml_col_list(self.ml.col).len();
                self.ml.row = self.ml.row.min(n2.saturating_sub(1)); sfx("select");
            }
            if conf && !self.versus { let m = self.ml_col_list(self.ml.col)[self.ml.row].clone(); self.ml_toggle(&m); }
            if kick && !self.versus { self.ml.tags.clear(); self.ml.save_tags(); self.ml.note = "ALL TAGS CLEARED".into(); self.ml.note_t = 1.2; sfx("back"); }
            return true;
        }
        let can = !self.cheats.open && (self.state == "howto"
            || (self.state == "fight" && !self.fs.is_empty() && (self.fight_phase == "fight" || self.fight_phase == "intro")));
        if self.input.pressed(A::Moves) && can {
            self.ml.open = true; self.ml.open_t = 0.0; self.ml.paused_before = self.paused;
            if self.state == "fight" { self.paused = true; }
            sfx("confirm");
            return true;
        }
        false
    }
    /// Pointer press while the list is open. true = handled.
    pub fn movelist_pointer(&mut self, px: f32, py: f32) -> bool {
        if !self.ml.open { return false; }
        let c = (self.ml.col >> 1) * 2 + if px < 640.0 { 0 } else { 1 };
        let mut y = 112.0; let mut i = 0; let mut hit = None;
        for cat in &self.ml_columns()[c] {
            y += 24.0;
            for m in &cat.list { if (py - y).abs() < 10.5 { hit = Some((m.clone(), i)); } y += ROW_H; i += 1; }
            y += 6.0;
        }
        if let Some((m, i)) = hit { self.ml.col = c; self.ml.row = i; self.ml_toggle(&m); }
        else if py > 670.0 { self.ml_close(); }
        true
    }

    pub fn movelist_draw_pins(&mut self, c: &mut Ctx) {
        if self.versus || self.ml.tags.is_empty() || self.ml.open || self.paused || self.state != "fight" { return; }
        c.save(); c.text_baseline("middle");
        let mut y = 172.0;
        for id in self.ml.tags.clone() {
            let Some(m) = self.ml_by_id(&id) else { continue };
            let p = self.ml.prog.get(&id).copied().unwrap_or(Prog { done_t: -9.0, ..Default::default() });
            let done = self.t - p.done_t < 0.7;
            let ph = fit_h(c, &m, 15.0, 360.0);
            let pw = parts_row(c, &m, 0.0, 0.0, ph, 0, true).max(282.0);
            let bw = pw + 30.0;
            c.fill_style(if done { "rgba(57,255,106,0.28)" } else { "rgba(8,9,13,0.62)" }); c.fill_rect(14.0, y - 15.0, bw, 40.0);
            c.fill_style(if done { "#39ff6a" } else { "#f5c400" }); c.fill_rect(14.0, y - 15.0, 3.0, 40.0);
            c.font("600 11px Arial"); c.text_align("left"); c.fill_style("#cfd3da");
            let lab = format!("{}{}", m.name.to_uppercase(), if p.count > 0 { format!("   ×{}", p.count) } else { String::new() });
            c.fill_text(&lab, 24.0, y - 5.0);
            parts_row(c, &m, 24.0, y + 12.0, ph, p.k, false);
            if done { c.font("18px Bungee"); c.fill_style("#39ff6a"); c.text_align("right"); c.fill_text("✓", 14.0 + bw - 8.0, y + 4.0); }
            y += 46.0;
        }
        c.restore();
    }
    pub fn movelist_draw(&mut self, c: &mut Ctx) {
        if !self.ml.open { return; }
        c.save();
        c.fill_style("rgba(5,6,10,0.9)"); c.fill_rect(0.0, 0.0, 1280.0, 720.0);
        c.text_baseline("middle");
        c.font("34px Bungee"); c.text_align("left"); c.fill_style("#f5c400"); c.fill_text("MOVE LIST", 48.0, 46.0);
        c.font("600 14px Arial"); c.fill_style("#aeb4bd");
        c.fill_text(&format!("★ TAG A STRING TO PIN IT ON YOUR HUD ({}/{MAX_TAGS}).  → MEANS TOWARD YOUR OPPONENT.", self.ml.tags.len()), 50.0, 80.0);
        let page = self.ml.col >> 1;
        c.font("600 13px Arial"); c.text_align("right"); c.fill_style("#f5c400");
        c.fill_text(&format!("PAGE {}/2  •  {}   (← → TO FLIP)", page + 1, if page > 0 { "COMBOS" } else { "MOVES" }), 1236.0, 46.0);
        let (col, row) = (self.ml.col, self.ml.row);
        let tags = self.ml.tags.clone();
        let cols: Vec<Vec<(String, Vec<Mv>)>> = self.ml_columns().iter().map(|cs| cs.iter().map(|ct| (ct.cat.to_string(), ct.list.clone())).collect()).collect();
        for (ci, cats) in cols.iter().enumerate() {
            if ci >> 1 != page { continue; }
            let x0 = 40.0 + (ci % 2) as f32 * 610.0;
            let (mut y, mut i) = (112.0, 0);
            for (name, list) in cats {
                c.font("15px Bungee"); c.text_align("left"); c.fill_style(if ci > 0 { "#ff2bd6" } else { "#39ff6a" });
                c.fill_text(name, x0 + 6.0, y); y += 24.0;
                for m in list {
                    let on = ci == col && i == row;
                    let tagged = tags.iter().any(|t| t == m.id);
                    if on { c.fill_style("rgba(245,196,0,0.95)"); c.fill_rect(x0, y - 10.5, 590.0, 21.0); }
                    c.font("16px Bungee"); c.text_align("left");
                    c.fill_style(if tagged { if on { "#7a5a00" } else { "#f5c400" } } else if on { "#12141a" } else { "#4a4f58" });
                    c.fill_text(if tagged { "★" } else { "☆" }, x0 + 8.0, y + 1.0);
                    c.font("600 14px Arial"); c.fill_style(if on { "#12141a" } else { "#e7e9ee" });
                    c.fill_text(&m.name, x0 + 34.0, y + 1.0);
                    let h = fit_h(c, m, 18.0, 332.0);
                    parts_row(c, m, x0 + 250.0, y + 1.0, h, 0, false);
                    y += ROW_H; i += 1;
                }
                y += 6.0;
            }
        }
        c.font("600 13px Arial"); c.text_align("left"); c.fill_style("#8a8f98");
        c.fill_text("↑ ↓ PICK   ← → COLUMN   J / ENTER TAG   K CLEAR ALL TAGS   TAB / ESC CLOSE", 48.0, 694.0);
        if self.ml.note_t > 0.0 {
            c.global_alpha((self.ml.note_t / 0.3).min(1.0));
            c.font("18px Bungee"); c.text_align("right"); c.fill_style("#39ff6a"); c.fill_text(&self.ml.note, 1236.0, 694.0);
        }
        c.restore();
    }
}

fn cap(c: &mut Ctx, label: &str, x: f32, y: f32, h: f32, lit: bool, dry: bool) -> f32 {
    c.font(&format!("{}px {FD}", (h * 0.55).round()));
    if label == "+" { if !dry { c.fill_style("#9aa0aa"); c.text_align("left"); c.fill_text("+", x + 2.0, y); } return 14.0; }
    let w = h.max(c.measure(label) + 12.0);
    if dry { return w + 4.0; }
    c.fill_style(if lit { "#39ff6a" } else { "#d8dce3" });
    c.begin_path(); c.rect(x, y - h / 2.0, w, h); c.fill();
    c.fill_style("#12141a"); c.text_align("center"); c.fill_text(label, x + w / 2.0, y + 1.0);
    w + 4.0
}
fn parts_row(c: &mut Ctx, m: &Mv, x: f32, y: f32, h: f32, k: usize, dry: bool) -> f32 {
    let mut cx = x;
    for (i, (keys, _)) in m.parts.iter().enumerate() {
        if i > 0 {
            if !dry { c.fill_style(if i <= k { "#39ff6a" } else { "#6d727c" }); c.font(&format!("{}px {FD}", (h * 0.6).round())); c.text_align("left"); c.fill_text("›", cx, y); }
            cx += (h * 0.6).max(8.0);
        }
        for t in keys { cx += cap(c, t, cx, y, h, i < k, dry); }
    }
    cx - x
}
fn fit_h(c: &mut Ctx, m: &Mv, mut h: f32, max_w: f32) -> f32 {
    while h > 8.0 && parts_row(c, m, 0.0, 0.0, h, 0, true) > max_w { h -= 1.0; }
    h
}
