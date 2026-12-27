// HIGH OFFICE — the opening screen's film: real fights, played by script on the real fight code, shot by a director
// with cuts, cranes, orbits and slow motion. It runs in a Game of its own, so nothing it does can reach the player's
// ladder, saves or sound. Also the drifting 3D set behind the other menus.
use crate::fighter::*;
use crate::game::Game;
use crate::gfx::*;
use crate::input::{A, NA};
use crate::roster::{self, Def};
use crate::set3d::{Finish, Shot, View};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cam { Crane, Wide, Track, Orbit(f32), Low(f32), Face(usize), Push }
/// One fight: who, where, the buttons each side presses (see `keys`), and when the camera cuts.
struct Scene { stage: &'static str, a: &'static str, b: &'static str, gap: f32, pa: &'static str, pb: &'static str, cuts: &'static [(f32, Cam)], len: f32, meter: f32 }
const SCENES: [Scene; 7] = [
    Scene { stage: "rooftop", a: "mamdani", b: "trump", gap: 1000.0, meter: 0.0, len: 8.4,
        pa: "_30 f3 _3 f40 fJ3 _8 dJ3 _7 u3 _7 J3 _7 J3 _7 K3 _7 K3 _300", pb: "_36 f3 _3 f30 _130 % @105 _6 K3 _8 J3 _8 K3 _8 u3 _8 J3 _8 J3 _8 K3 _8 K3 _60",
        cuts: &[(0.0, Cam::Crane), (1.35, Cam::Low(1.0)), (2.35, Cam::Track), (3.7, Cam::Orbit(1.0)), (5.3, Cam::Low(-1.0)), (6.9, Cam::Wide)] },
    Scene { stage: "rave", a: "macron", b: "takaichi", gap: 520.0, meter: 100.0, len: 7.6,
        pa: "_500", pb: "_30 @100 _6 J3 _8 J3 _8 dJ3 _8 u3 _8 J3 _8 J3 _8 K3 _8 K3 _50 % I3 _60",
        cuts: &[(0.0, Cam::Push), (1.1, Cam::Orbit(-1.0)), (2.5, Cam::Low(-1.0)), (4.0, Cam::Track), (5.4, Cam::Face(1)), (6.1, Cam::Wide)] },
    Scene { stage: "yacht", a: "meloni", b: "burnham", gap: 640.0, meter: 60.0, len: 7.4,
        pa: "_24 @100 _6 K3 _8 J3 _8 K3 _8 u3 _8 J3 _8 J3 _8 K3 _8 K3 _40 % @150 fJ3 _8 dJ3 _8 u3 _8 J3 _8 J3 _8 K3 _60", pb: "_500",
        cuts: &[(0.0, Cam::Wide), (1.0, Cam::Track), (2.4, Cam::Orbit(1.0)), (4.0, Cam::Low(1.0)), (5.8, Cam::Push)] },
    Scene { stage: "summit", a: "mamdani", b: "xi", gap: 420.0, meter: 100.0, len: 8.0,
        pa: "_66 @100 _6 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _4 J3 _60 % I3 _200", pb: "_500",
        cuts: &[(0.0, Cam::Face(0)), (0.6, Cam::Face(1)), (1.2, Cam::Low(1.0)), (2.8, Cam::Orbit(-1.0)), (4.4, Cam::Track), (6.2, Cam::Wide)] },
    Scene { stage: "mesa", a: "lula", b: "modi", gap: 560.0, meter: 100.0, len: 7.6,
        pa: "_30 U3 _50 @100 _6 K3 _9 K3 _9 K3 _9 u3 _9 J3 _9 J3 _9 K3 _9 K3 _200", pb: "_300 % I3 _100",
        cuts: &[(0.0, Cam::Crane), (1.3, Cam::Track), (2.8, Cam::Low(-1.0)), (4.4, Cam::Orbit(1.0)), (6.1, Cam::Push)] },
    Scene { stage: "dispensary", a: "sheinbaum", b: "carney", gap: 420.0, meter: 60.0, len: 7.2,
        pa: "_20 @110 _6 dK3 _8 dK3 _8 u3 _8 J3 _8 J3 _8 K3 _8 K3 _40 % @100 _6 K3 _9 K3 _9 K3 _9 u3 _9 J3 _9 J3 _9 K3 _80", pb: "_500",
        cuts: &[(0.0, Cam::Push), (1.0, Cam::Low(1.0)), (2.4, Cam::Orbit(-1.0)), (4.0, Cam::Track), (5.6, Cam::Wide)] },
    Scene { stage: "cave", a: "mamdani", b: "lee", gap: 760.0, meter: 100.0, len: 7.8,
        pa: "_26 @100 _6 J3 _8 J3 _8 dJ3 _8 u3 _8 J3 _8 J3 _8 K3 _8 K3 _50 % I3 _200", pb: "_500",
        cuts: &[(0.0, Cam::Wide), (1.0, Cam::Low(1.0)), (2.4, Cam::Track), (4.0, Cam::Orbit(1.0)), (5.4, Cam::Push)] },
];
/// A side's script. "f3 _7 dJ3" = hold forward 3 frames, nothing for 7, down and punch for 3; "@110" = run in until that
/// close; "%" = wait until on the ground and free to act.
#[derive(Default)]
struct Part { i: usize, t: f32 }
impl Part {
    /// The buttons held now, or None once the script is over.
    fn next(&mut self, s: &str, dt: f32, facing: f32, gap: f32, free: bool) -> Option<u16> {
        self.t += dt;
        loop {
            let k = s.split_whitespace().nth(self.i)?; let n = k.find(|c: char| c.is_ascii_digit()).unwrap_or(k.len()); let v = k[n..].parse::<f32>().unwrap_or(3.0);
            let done = match &k[..n] { "@" => gap < v || self.t > 1.6, "%" => free || self.t > 1.6, _ => self.t >= v / 60.0 };
            if done { self.t = if matches!(&k[..n], "@" | "%") { 0.0 } else { self.t - v / 60.0 }; self.i += 1; continue; }
            // a double tap forward starts the run
            if &k[..n] == "@" { let f = (self.t * 60.0) as i32; return Some(if (3..6).contains(&f) { 0 } else { 1 << if facing > 0.0 { A::Right } else { A::Left } as u16 }); }
            let mut m = 0u16;
            for ch in k[..n].chars() { m |= 1 << match ch { 'f' => if facing > 0.0 { A::Right } else { A::Left }, 'b' => if facing > 0.0 { A::Left } else { A::Right }, 'u' => A::Up, 'd' => A::Down, 'J' => A::Punch, 'K' => A::Kick, 'U' => A::Special, 'I' => A::Super, 'T' => A::Throw, 'B' => A::Block, _ => continue } as u16; }
            return Some(m);
        }
    }
}
fn who(id: &str) -> &'static Def { roster::roster().by_id(id).unwrap_or(&roster::roster().player) }

pub struct Reel {
    g: Box<Game>, scene: usize, t: f32, held: [u16; 2], parts: [Part; 2], cut: usize, cut_t: f32, slow: f32, slow_cd: f32, mx: f32, top: f32, gap: f32, wipe: f32,
    /// seconds since the title screen first opened, whether the menu is out, how far out it is, and how long nobody has touched anything
    pub boot: f32, pub menu_on: bool, pub menu: f32, pub idle: f32, pub slam: bool,
    /// nobody has touched anything for a while: just the film, with the logo small in the corner
    pub attract: f32,
}
impl Reel {
    pub fn new() -> Reel {
        crate::audio::hush(true); let mut g = Box::new(Game::new()); g.is_reel = true; g.cb.impact_frames = false; // no black-and-white flashes behind a menu
        g.set_state("fight"); crate::audio::hush(false);
        let mut r = Reel { g, scene: 0, t: 0.0, held: [0; 2], parts: Default::default(), cut: 99, cut_t: 0.0, slow: 0.0, slow_cd: 0.0, mx: 1000.0, top: 0.0, gap: 0.0, wipe: 0.45, boot: 0.0, menu_on: false, menu: 0.0, idle: 0.0, slam: false, attract: 0.0 };
        r.start(0); r
    }
    pub fn names(&self) -> (&'static str, &'static str, &'static str, f32) { let s = &SCENES[self.scene]; (who(s.a).short, who(s.b).short, s.stage, self.t) }
    fn start(&mut self, i: usize) {
        self.scene = i % SCENES.len(); let s = &SCENES[self.scene]; let g = &mut self.g;
        crate::audio::hush(true);
        g.settings.stage = s.stage.to_string(); g.settings.difficulty = "hard"; g.start_versus(who(s.a), who(s.b)); g.versus = false; g.set_phase("fight"); g.controls_enabled = true;
        crate::audio::hush(false);
        for (k, f) in g.fs.iter_mut().enumerate() { f.x = 1000.0 + (k as f32 - 0.5) * s.gap; f.meter = s.meter; f.max_hp = 1e6; f.hp = 1e6; }
        self.t = 0.0; self.held = [0; 2]; self.parts = Default::default(); self.cut = 99; self.slow = 0.0; self.slow_cd = 0.6; self.wipe = 0.45;
    }
    fn step(&mut self, dt: f32) {
        let s = &SCENES[self.scene]; let cd = &mut self.slow_cd; *cd = (*cd - dt).max(0.0); self.slow = (self.slow - dt).max(0.0);
        let rate = if self.slow > 0.0 { 0.28 + 0.72 * clamp(1.0 - self.slow / 0.25, 0.0, 1.0) } else { 1.0 };
        let dt = dt * rate; self.t += dt; self.cut_t += dt; let g = &mut self.g;
        crate::audio::hush(true);
        g.t += dt; g.dt = dt; g.state_t += dt;
        for (i, pat) in [s.pa, s.pb].into_iter().enumerate() {
            let dir = if g.fs[0].x <= g.fs[1].x { 1.0 } else { -1.0 } * if i == 0 { 1.0 } else { -1.0 };
            let (gap, me) = ((g.fs[0].x - g.fs[1].x).abs(), &g.fs[i]); let free = me.on_ground && matches!(me.state, "idle" | "walk");
            match self.parts[i].next(pat, dt, dir, gap, free) {
                Some(m) => {
                    if i == 0 { let mut now = [false; NA]; for (k, n) in now.iter_mut().enumerate() { *n = m & (1 << k) != 0; } g.input.begin_frame(g.t, now); }
                    else { g.remote.end_frame(); g.remote.feed(m, m & !self.held[1], g.t); }
                    self.held[i] = m;
                }
                None if g.fs[i].ctrl != Ctrl::Ai => { g.fs[i].ctrl = Ctrl::Ai; g.fs[i].ai = Some(Box::new(Ai::new(18, "nightmare"))); if i == 0 { g.input.begin_frame(g.t, [false; NA]); } }
                None => {}
            }
        }
        g.sim_step(dt); g.timer = 99.0; g.stash.pickups.clear(); for f in &mut g.fs { f.hp = f.max_hp; }
        g.cb.fx.retain(|f| !matches!(f.k, FxK::Pop { .. } | FxK::Burst { .. }));
        crate::audio::hush(false);
        if self.slow_cd <= 0.0 && g.cb.hits.iter().any(|h| h.kind == 0 && h.pow > 0.72) { self.slow = 0.75; self.slow_cd = 2.6; }
        self.wipe = (self.wipe - dt / rate).max(0.0);
        if self.t > s.len { let n = self.scene + 1; self.start(n); }
    }
    /// The clocks, the fight and the camera, one frame on.
    fn run(&mut self, dt: f32) -> (View, f32) {
        self.boot += dt; self.idle += dt; if self.boot > 5.4 { self.menu_on = self.idle < 45.0; }
        self.menu += (if self.menu_on { 1.0 } else { 0.0 } - self.menu) * (1.0 - (-dt * 5.0).exp());
        self.attract += (if self.boot > 5.4 && !self.menu_on { 1.0 } else { 0.0 } - self.attract) * (1.0 - (-dt * 4.0).exp());
        self.step(dt); self.shoot(dt, 640.0 - 225.0 * self.menu)
    }
    /// The director: where the camera is right now. `sx` = where on the screen the action should sit.
    fn shoot(&mut self, dt: f32, sx: f32) -> (View, f32) {
        let s = &SCENES[self.scene]; let k = s.cuts.iter().rposition(|c| self.t >= c.0).unwrap_or(0); let fresh = k != self.cut; if fresh { self.cut = k; self.cut_t = 0.0; }
        let (a, b) = (&self.g.fs[0], &self.g.fs[1]); let mid = (a.x + b.x) / 2.0; let gap = (a.x - b.x).abs(); let top = (a.y - 250.0 * a.sz).min(b.y - 250.0 * b.sz);
        let q = if fresh { 1.0 } else { 1.0 - (-dt * 5.0).exp() }; self.mx += (mid - self.mx) * q; self.top += (top - self.top) * if fresh { 1.0 } else { 1.0 - (-dt * 7.0).exp() }; self.gap += (gap - self.gap) * q;
        let t = self.cut_t; let e = 1.0 - (-t * 1.1).exp(); let fit = clamp(lerp(900.0, 640.0, self.menu) / (self.gap + lerp(360.0, 190.0, self.menu)), 0.70, 2.0); let mut blur = 0.6;
        let mut v = View { cx: self.mx, cy: 0.0, z: 1.0, roll: 0.0, d: 9.0, ey: 1.8, yaw: 0.0 }; let mut foot = 235.0;
        match s.cuts[k].1 {
            Cam::Crane => { v.z = (0.70 + 0.24 * e).min(fit); v.ey = 5.2 - 3.4 * e; v.d = 9.5; v.yaw = 0.16 - 0.10 * e; foot = 60.0 + 170.0 * e; blur = 0.3; }
            Cam::Wide => { v.z = (0.84 + 0.035 * t).min(fit); v.ey = 2.5 - 0.2 * t; v.d = 9.0; v.yaw = -0.14 + 0.04 * t; foot = 226.0; blur = 0.35; }
            Cam::Track => { v.z = fit.min(1.22) + 0.03 * t; v.d = 6.6; v.ey = 1.5; v.yaw = 0.07 - 0.03 * t; v.cx += 24.0 * t - 30.0; foot = 250.0; }
            Cam::Orbit(o) => { v.z = fit.min(1.38); v.d = 6.2; v.ey = 1.35 + 0.25 * t; v.yaw = o * (0.30 - 0.20 * t); foot = 262.0; blur = 0.8; }
            Cam::Low(o) => { v.z = fit.min(1.62) + 0.05 * t; v.d = 5.0; v.ey = 0.42; v.roll = o * (0.055 - 0.012 * t); v.yaw = -o * (0.10 - 0.05 * t); foot = 300.0; blur = 0.9; }
            Cam::Push => { v.z = (1.02 + 0.13 * t).min(fit.max(0.9)); v.d = 7.5 - 0.5 * t; v.ey = 1.7; v.yaw = 0.05 * (t * 0.7).cos(); foot = 240.0; }
            Cam::Face(i) => { let f = &self.g.fs[i]; v.z = 2.5 + 0.12 * t; v.cx = f.x + f.facing * (46.0 - 10.0 * t); v.cy = f.y - 196.0 * f.sz; v.d = 4.6; v.ey = 1.85; v.roll = -0.03 * f.facing; v.yaw = f.facing * (0.16 - 0.06 * t); blur = 1.0; }
        }
        if !matches!(s.cuts[k].1, Cam::Face(_)) {
            v.cy = 600.0 - foot / v.z; // the floor line, then rise with anybody in the air
            let over = (v.cy - 360.0 / v.z) + 70.0 / v.z - self.top; if over > 0.0 { let lift = over.min((720.0 - 60.0) / v.z); v.cy -= lift; v.ey += lift * 0.006; let need = (600.0 - self.top + 90.0) * 1.05; v.z = v.z.min((720.0 / need).max(0.72)); }
        }
        v.cx += (640.0 - sx) / v.z; let half = 640.0 / v.z; v.cx = clamp(v.cx, half - 120.0, 2120.0 - half);
        v.cx += (self.t * 0.9).sin() * 4.0; v.cy += (self.t * 1.3).sin() * 2.5; v.roll += (self.t * 0.7).sin() * 0.004;
        (v, blur)
    }
}

impl Game {
    /// Film one frame of the opening. False = no 3D here, draw the plain backdrop instead.
    pub fn draw_reel(&mut self, c: &mut Ctx) -> bool {
        if !self.set_ready(c) { return false; }
        let mut r = match self.reel.take() { Some(r) => r, None => Box::new(Reel::new()) };
        let (v, blur) = r.run(self.dt.min(0.05));
        let g = &mut r.g; g.vis.set = self.vis.set.take(); g.settings.gfx = self.settings.gfx; g.vis.real_dt = self.vis.real_dt; g.vis.direct = Some((v, blur));
        g.vis.bars = 0.085 - 0.03 * r.menu; let left = SCENES[r.scene].len - r.t; g.vis.fade = clamp(r.wipe / 0.45, 0.0, 1.0).max(clamp(1.0 - left / 0.3, 0.0, 1.0)); if r.boot < 0.7 { g.vis.fade = g.vis.fade.max(1.0 - r.boot / 0.7); }
        let ok = g.draw_fight_3d(c); self.vis.set = g.vis.set.take(); if !ok { self.vis.failed = true; }
        self.reel = Some(r); ok
    }
    /// The film runs on with nobody watching (fast-forward for screenshots).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn reel_skip(&mut self, dt: f32) { if let Some(r) = self.reel.as_mut() { r.run(dt); r.g.cb.hits.clear(); } }
    /// The title appears: a jolt through the picture behind it.
    pub fn reel_jolt(&mut self) { if let Some(r) = self.reel.as_mut() { let (x, y) = r.g.vis.direct.map(|(v, _)| (v.cx, v.cy)).unwrap_or((1000.0, 400.0)); r.g.cb.hits.push(HitSeen { x, y, pow: 1.0, col: css("#39ff6a"), kind: 2 }); r.g.shake(16.0); } }

    /// The empty set, drifting, behind the other menus.
    pub fn draw_menu_set(&mut self, c: &mut Ctx) -> bool {
        if !self.set_ready(c) { return false; }
        let Some(mut set) = self.vis.set.take() else { return false };
        let stage = match self.state { "ladder" | "versus" | "defeat" | "victory" => self.stage_preview(), "champion" => "summit", "lan" | "vsresult" => "rave", _ => "cave" };
        if stage == "cave" { self.draw_tvs(c, &set); }
        let t = self.t; let z = 1.02 + 0.05 * (t * 0.11).sin();
        let v = View { cx: 1000.0 + (t * 0.09).sin() * 260.0, cy: 600.0 - 262.0 / z, z, roll: 0.0, d: 7.5, ey: 1.9 + 0.35 * (t * 0.13).sin(), yaw: 0.13 * (t * 0.07).cos() };
        let party = matches!(self.state, "champion" | "victory");
        let shot = Shot { stage, view: v, t, dt: self.dt, hype: if party { 1.0 } else { 0.12 }, dim: 0.0, blur: 1.4, flashes: &[], actors: false, fans: true };
        set.pace(self.vis.real_dt); set.quality(self.settings.gfx); let out = set.render(c, &shot);
        if let Some((bg, _)) = out { c.draw_image_wh(bg, 0.0, 0.0, 1280.0, 720.0); if let Some(p) = set.finish(c, &Finish { t, ..Default::default() }) { c.draw_image_wh(p, 0.0, 0.0, 1280.0, 720.0); } }
        self.vis.set = Some(set); if out.is_none() { self.vis.failed = true; }
        out.is_some()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Every scene of the opening film lands real combos, and it leaves no trace on the game that shows it.
    #[test]
    fn opening_film_has_action() {
        crate::game::TEST_MODE.store(true, std::sync::atomic::Ordering::Relaxed); 
        for seed in [5u64, 77, 901, 4242] { crate::gfx::seed_rng(seed); // whatever the dice say
        let mut r = Reel::new(); let mut best = [0i32; 7]; let mut log = String::new(); let mut act = [0u64; 2];
        for _ in 0..60 * 75 {
            let s = r.scene; let t = r.t; r.step(1.0 / 60.0); r.shoot(1.0 / 60.0, 640.0); r.g.cb.hits.clear(); if r.scene != s { log += &format!("\n -- {} {}\n", s, best[s]); if r.scene == 0 { break; } continue; }
            for i in 0..2 { let f = &r.g.fs[i]; best[s] = best[s].max(f.combo); if f.act_id != act[i] { act[i] = f.act_id; log += &format!("{:.2}{}:{} ", t, if i == 0 { "A" } else { "B" }, f.state); } }
        }
        println!("{log}\nbest combo in each scene: {best:?}");
        assert!(best.iter().all(|b| *b >= 4), "seed {seed}: {best:?}"); }
    }
}
