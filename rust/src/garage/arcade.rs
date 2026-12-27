// HIGH OFFICE — THE GARAGE: the two arcade cabinets. Both games run on the machines' own screens all the time (they play
// themselves until you walk up), drawn on a 320x240 picture.
use std::f32::consts::TAU;

use super::book::Book;
use super::fun::{clamp, Cx};
use crate::audio;
use crate::gfx::{lin, rad, rnd, Ctx};

const W: f32 = 320.0; const H: f32 = 240.0;
fn t(c: &mut Ctx, s: &str, x: f32, y: f32, px: f32, col: &str, al: &str) { c.text_align(al); c.text_baseline("alphabetic"); c.font(&format!("{px}px Bungee")); c.fill_style("rgba(0,0,0,0.8)"); c.fill_text(s, x + 1.2, y + 1.2); c.fill_style(col); c.fill_text(s, x, y); }
fn ding(demo: bool, s: &str) { if !demo { audio::garage_sfx(s); } }
/// Scan lines and a soft reflection, over the finished picture.
fn glass(c: &mut Ctx) { c.fill_style("rgba(0,0,0,0.16)"); let mut y = 0.0; while y < H { c.fill_rect(0.0, y, W, 1.0); y += 3.0; } c.fill_style(rad(160.0, 120.0, 90.0, 160.0, 120.0, 215.0).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.55)")); c.fill_rect(0.0, 0.0, W, H); }

#[derive(Default)]
pub struct Arcade { pub road: Road, pub bricks: Bricks }

// ================================================================ MOTORCADE: get the limousine through traffic
#[derive(Clone, Copy, PartialEq)]
enum K { Cone, Van, Duck, Tape, Vote, Siren, Bump }
struct Ob { k: K, lane: f32, z: f32, passed: bool, hop: f32 }
pub struct Road { demo: bool, lane: i32, x: f32, obs: Vec<Ob>, dist: f32, speed: f32, score: f32, lives: i32, safe: f32, siren: f32, horn: f32, next: f32, curve: f32, turn: f32, over: f32, clock: f32, shake: f32, msg: (String, f32), held: f32 }
impl Default for Road { fn default() -> Self { Road { demo: true, lane: 1, x: 1.0, obs: vec![], dist: 0.0, speed: 1.0, score: 0.0, lives: 3, safe: 0.0, siren: 0.0, horn: 0.0, next: 0.6, curve: 0.0, turn: 0.0, over: 0.0, clock: 0.0, shake: 0.0, msg: (String::new(), 0.0), held: 0.0 } } }
impl Road {
    pub fn begin(&mut self) { *self = Road { demo: false, clock: self.clock, ..Default::default() }; audio::garage_sfx("coin"); }
    pub fn end(&mut self, book: &mut Book) { if self.over <= 0.0 { book.score("road", (self.score / 10.0).floor() * 10.0); } audio::garage_motor(60.0, 0.0); *self = Road { clock: self.clock, ..Default::default() }; }
    pub fn idle(&mut self, dt: f32) {
        if !self.demo { return; } if self.over > 0.0 || self.score > 2500.0 { *self = Road { clock: self.clock, ..Default::default() }; }
        // the machine drives itself: look ahead and change lanes
        let bad = |l: i32| self.obs.iter().filter(|o| o.lane as i32 == l && o.z > 0.0 && o.z < 0.5 && !matches!(o.k, K::Vote | K::Siren)).map(|o| 1.0 - o.z).fold(0.0f32, f32::max); let here = bad(self.lane);
        let go = if here > 0.62 { let mut b = (here, 0); for d in [-1, 1] { let l = self.lane + d; if (0..4).contains(&l) && bad(l) < b.0 { b = (bad(l), d); } } b.1 } else { 0 }; self.run(go, false, dt, &mut None);
    }
    /// One step while you play. True when the game is over and you walk away.
    pub fn step(&mut self, x: &mut Cx, dt: f32) -> bool {
        if self.over > 0.0 { self.over += dt; if x.pad.click && self.over > 1.0 { self.begin(); } return false; }
        let mut go = x.pad.step.0; if go == 0 && x.pad.look.0.abs() > 0.0 { self.held += x.pad.look.0; if self.held.abs() > 0.10 { go = self.held.signum() as i32; self.held = 0.0; } } else { self.held *= 1.0 - (dt * 4.0).min(1.0); }
        audio::garage_motor(60.0 + 70.0 * self.speed, 0.035); let click = x.pad.click; self.run(go, click, dt, &mut Some(x)); false
    }
    fn say(&mut self, m: impl Into<String>) { self.msg = (m.into(), 0.0); }
    fn run(&mut self, go: i32, horn: bool, dt: f32, x: &mut Option<&mut Cx>) {
        let d = self.demo; self.clock += dt; self.msg.1 += dt; self.shake = (self.shake - dt * 3.0).max(0.0); self.safe = (self.safe - dt).max(0.0); self.siren = (self.siren - dt).max(0.0); self.horn = (self.horn - dt).max(0.0);
        if go != 0 { let l = (self.lane + go).clamp(0, 3); if l != self.lane { self.lane = l; ding(d, "hop"); } } self.x += (self.lane as f32 - self.x) * (dt * 11.0).min(1.0);
        self.speed = (self.speed + dt * 0.016).min(2.3); let v = self.speed * if self.safe > 0.8 { 0.45 } else if self.siren > 0.0 { 1.35 } else { 1.0 }; self.dist += v * dt; self.score += dt * 34.0 * v;
        self.turn = (self.clock * 0.23).sin() * (self.clock * 0.11).cos(); self.curve += (self.turn - self.curve) * dt * 0.8;
        if horn && self.horn <= 0.0 { self.horn = 2.2; ding(d, "horn"); let l = self.lane as f32; let mut n = 0; for o in &mut self.obs { if o.lane == l && o.z < 0.75 && matches!(o.k, K::Van | K::Duck | K::Cone) { o.lane += if o.lane < 1.5 { if o.lane > 0.5 { -1.0 } else { 1.0 } } else if o.lane < 2.5 { 1.0 } else { -1.0 }; o.hop = 1.0; n += 1; } } if n > 0 { self.say("MAKE WAY!"); } }
        self.next -= v * dt; if self.next <= 0.0 { self.next = 0.34 + rnd() * 0.30 - 0.05 * self.speed; let lane = (rnd() * 4.0) as i32 as f32; let r = rnd(); let k = if r < 0.24 { K::Cone } else if r < 0.46 { K::Van } else if r < 0.58 { K::Duck } else if r < 0.70 { K::Tape } else if r < 0.95 { K::Vote } else { K::Siren }; let n = if k == K::Vote { 4 } else { 1 }; for i in 0..n { self.obs.push(Ob { k, lane, z: 1.0 + i as f32 * 0.09, passed: false, hop: 0.0 }); } if k != K::Vote && self.speed > 1.25 && rnd() < 0.5 { let l2 = (lane + 1.0 + (rnd() * 2.0).floor()) % 4.0; self.obs.push(Ob { k: K::Cone, lane: l2, z: 1.0, passed: false, hop: 0.0 }); } }
        let me = self.x; let mut hit = false; let mut say = None;
        for o in &mut self.obs { let vz = match o.k { K::Van => 0.30, K::Duck => 0.42, _ => 0.50 }; o.z -= v * vz * dt; o.hop = (o.hop - dt * 3.0).max(0.0); if o.k == K::Duck && o.hop <= 0.0 { o.lane = clamp(o.lane + (self.clock * 0.7).sin() * dt * 0.0, 0.0, 3.0); }
            if o.passed || o.z > 0.06 || o.z < -0.04 { continue; } if (o.lane - me).abs() > 0.55 { if o.z < 0.0 { o.passed = true; if !matches!(o.k, K::Vote | K::Siren) && (o.lane - me).abs() < 1.2 { self.score += 5.0; } } continue; } o.passed = true;
            match o.k { K::Vote => { self.score += 50.0; o.z = -1.0; ding(d, "blip"); } K::Siren => { self.siren = 5.0; o.z = -1.0; ding(d, "win"); say = Some("SIRENS ON!"); } _ if self.siren > 0.0 => { self.score += 80.0; o.k = K::Bump; ding(d, "thud"); } _ if self.safe > 0.0 => {} _ => { hit = true; o.k = K::Bump; } } }
        self.obs.retain(|o| o.z > -0.12); if let Some(m) = say { self.say(m); }
        if hit { self.lives -= 1; self.safe = 1.8; self.shake = 1.0; self.speed = (self.speed * 0.8).max(1.0); ding(d, "crash"); self.say(["DIPLOMATIC INCIDENT!", "NO COMMENT!", "SEND THE BILL!"][(rnd() * 3.0) as usize % 3]);
            if self.lives <= 0 { self.over = 0.01; ding(d, "lose"); if let Some(x) = x { audio::garage_motor(60.0, 0.0); let s = (self.score / 10.0).floor() * 10.0; if x.book.score("road", s) { x.say(format!("New Motorcade record: {s}!"), "#ffd34d", 4.0); } } } }
        if let Some(x) = x { if self.score >= 3000.0 { x.book.win("MOTORCADE"); } }
    }
    pub fn draw(&self, c: &mut Ctx, best: f32) {
        const HOR: f32 = 92.0; let night = (self.dist * 0.05).sin() * 0.5 + 0.5; let cl = self.clock;
        c.save(); if self.shake > 0.0 { c.translate((cl * 90.0).sin() * 4.0 * self.shake, (cl * 77.0).cos() * 3.0 * self.shake); }
        c.fill_style(lin(0.0, 0.0, 0.0, HOR).stop(0.0, &format!("rgb({},{},{})", 28 + (30.0 * night) as i32, 14, 70)).stop(0.6, "#c03a7a").stop(1.0, "#ffb04a")); c.fill_rect(-8.0, -8.0, W + 16.0, HOR + 8.0);
        let sx = 160.0 - self.curve * 26.0; c.fill_style("#ffe27a"); c.begin_path(); c.arc(sx, HOR - 22.0, 24.0, 0.0, TAU); c.fill(); c.fill_style("#d0508a"); for i in 0..4 { c.fill_rect(sx - 26.0, HOR - 24.0 + i as f32 * 6.0, 52.0, 1.6 + i as f32 * 0.5); }
        // skyline, drifting with the curve
        for l in 0..2 { let k = l as f32; c.fill_style(if l == 0 { "#5a2468" } else { "#2c1444" }); for i in 0..16 { let w = 26.0; let u = (i as f32 * w - self.curve * (30.0 + 26.0 * k) + 800.0).rem_euclid(16.0 * w) - 40.0; let h = 12.0 + ((i * 37 + l * 13) % 23) as f32 * (1.2 - 0.3 * k); c.fill_rect(u, HOR - h, w - 3.0, h + 1.0); if i % 5 == 2 { c.begin_path(); c.arc(u + 11.0, HOR - h, 11.0, std::f32::consts::PI, TAU); c.fill(); c.fill_rect(u + 10.0, HOR - h - 18.0, 2.0, 9.0); } if l == 1 { c.fill_style("#ffd98a"); for q in 0..3 { if (i * 7 + q) % 3 == 0 { c.fill_rect(u + 4.0 + q as f32 * 6.0, HOR - h * 0.6, 2.0, 3.0); } } c.fill_style("#2c1444"); } } }
        let px = |s: f32, lane: f32| 160.0 + (lane - 1.5) * 72.0 * s + self.curve * 90.0 * (1.0 - s) * (1.0 - s) - (self.x - 1.5) * 14.0 * s; let sy = |s: f32| HOR + 158.0 * s; let sc = |z: f32| 1.0 / (1.0 + z.max(-0.09) * 9.0);
        // the road in strips, so the stripes run toward you
        let n = 34; for i in 0..n { let (a, b) = (1.0 - i as f32 / n as f32, 1.0 - (i + 1) as f32 / n as f32); let (s0, s1) = (0.03 + 0.97 * a * a, 0.03 + 0.97 * b * b); let z = (1.0 / s0 - 1.0) / 9.0; let ph = ((z + self.dist * 0.5) * 14.0).rem_euclid(2.0) < 1.0; let (y0, y1) = (sy(s1), sy(s0));
            c.fill_style(if ph { "#1f6a3c" } else { "#1a5a34" }); c.fill_rect(-8.0, y0, W + 16.0, y1 - y0 + 0.8);
            let mut q = |l: f32, r: f32, col: &str| { c.fill_style(col); c.begin_path(); c.move_to(px(s1, l), y0); c.line_to(px(s1, r), y0); c.line_to(px(s0, r), y1 + 0.8); c.line_to(px(s0, l), y1 + 0.8); c.fill(); };
            q(-0.72, 3.72, if ph { "#e8e8ee" } else { "#d02a3a" }); q(-0.55, 3.55, if ph { "#3a3c48" } else { "#353743" }); if ph { for l in [0.5f32, 1.5, 2.5] { q(l - 0.025, l + 0.025, "#f0e6b0"); } } }
        // roadside posts
        for i in 0..7 { let z = 1.0 - (self.dist * 0.5 + i as f32 / 7.0).fract(); let s = sc(z); for l in [-1.25f32, 4.25] { let (x, y) = (px(s, l), sy(s)); let h = 78.0 * s; if (i + (l > 0.0) as usize) % 2 == 0 { c.fill_style("#4a2c18"); c.fill_rect(x - 2.0 * s, y - h * 0.5, 4.0 * s, h * 0.5); c.fill_style("#2f8a4a"); c.begin_path(); c.arc(x, y - h * 0.75, 20.0 * s, 0.0, TAU); c.fill(); } else { c.fill_style("#c8ccd4"); c.fill_rect(x - 1.2 * s, y - h, 2.4 * s, h); c.fill_style("#ffe9a0"); c.begin_path(); c.arc(x, y - h, 5.0 * s, 0.0, TAU); c.fill(); } } }
        let mut v: Vec<&Ob> = self.obs.iter().filter(|o| o.z < 1.02).collect(); v.sort_by(|a, b| b.z.total_cmp(&a.z)); let mut car = false;
        for o in v { if !car && o.z < 0.0 { car = true; self.limo(c, px(1.0, self.x), sy(0.93)); } let s = sc(o.z); let (x, y) = (px(s, o.lane), sy(s) - o.hop * 20.0 * s * (o.hop * 3.14).sin()); c.save(); c.translate(x, y); c.scale(s, s); art(c, o.k, cl); c.restore(); }
        if !car { self.limo(c, px(1.0, self.x), sy(0.93)); } c.restore();
        // the score line
        c.fill_style("rgba(8,8,18,0.62)"); c.fill_rect(0.0, 0.0, W, 22.0); t(c, &format!("{:06}", (self.score / 10.0).floor() as i32 * 10), 8.0, 16.0, 13.0, "#ffd34d", "left"); t(c, &format!("BEST {best}"), 160.0, 16.0, 10.0, "#9fe3ff", "center"); for i in 0..3 { c.fill_style(if i < self.lives { "#ff4b5a" } else { "#3a3440" }); let x = 312.0 - i as f32 * 15.0; c.begin_path(); c.arc(x - 6.5, 9.0, 3.4, 0.0, TAU); c.arc(x - 1.0, 9.0, 3.4, 0.0, TAU); c.fill(); c.begin_path(); c.move_to(x - 9.6, 10.4); c.line_to(x - 3.7, 17.4); c.line_to(x + 2.1, 10.4); c.fill(); }
        if self.msg.1 < 1.3 && !self.msg.0.is_empty() { t(c, &self.msg.0, 160.0, 62.0 - self.msg.1 * 6.0, 15.0, "#ffffff", "center"); } if self.siren > 0.0 { t(c, &format!("SIRENS {:.0}", self.siren.ceil()), 160.0, 38.0, 11.0, if (cl * 8.0).sin() > 0.0 { "#ff4b5a" } else { "#4db6ff" }, "center"); }
        if self.demo { t(c, "MOTORCADE", 160.0, 82.0, 32.0, "#ffd34d", "center"); if (cl * 4.0).sin() > -0.2 { t(c, "INSERT COIN", 160.0, 112.0, 13.0, "#ffffff", "center"); } }
        if self.over > 0.0 { c.fill_style("rgba(8,8,18,0.7)"); c.fill_rect(0.0, 70.0, W, 96.0); t(c, "GAME OVER", 160.0, 106.0, 28.0, "#ff4b5a", "center"); t(c, &format!("SCORE {:.0}", (self.score / 10.0).floor() * 10.0), 160.0, 130.0, 15.0, "#ffd34d", "center"); if (cl * 4.0).sin() > -0.2 { t(c, "CLICK TO PLAY AGAIN", 160.0, 152.0, 11.0, "#ffffff", "center"); } }
        glass(c);
    }
    fn limo(&self, c: &mut Ctx, x: f32, y: f32) {
        if self.safe > 0.0 && (self.clock * 22.0).sin() > 0.3 { return; } let tilt = clamp((self.lane as f32 - self.x) * 0.16, -0.14, 0.14); c.save(); c.translate(x, y + (self.clock * 30.0).sin() * 0.5); c.rotate(tilt);
        c.fill_style("rgba(0,0,0,0.4)"); c.begin_path(); c.ellipse(0.0, 2.0, 32.0, 5.0, 0.0, 0.0, TAU, false); c.fill(); c.fill_style("#08080c"); for s in [-1.0f32, 1.0] { c.begin_path(); c.round_rect(s * 21.0 - 5.0, -10.0, 10.0, 13.0, 3.0); c.fill(); }
        c.fill_style(lin(0.0, -34.0, 0.0, 0.0).stop(0.0, "#3a4258").stop(0.5, "#141824").stop(1.0, "#07080e")); c.begin_path(); c.round_rect(-28.0, -24.0, 56.0, 22.0, 6.0); c.fill(); c.begin_path(); c.move_to(-21.0, -23.0); c.line_to(-15.0, -37.0); c.line_to(15.0, -37.0); c.line_to(21.0, -23.0); c.fill(); c.fill_style("#7ab0d8"); c.begin_path(); c.move_to(-17.0, -24.0); c.line_to(-12.5, -34.5); c.line_to(12.5, -34.5); c.line_to(17.0, -24.0); c.fill();
        c.fill_style("#ff3a3a"); c.fill_rect(-26.0, -17.0, 11.0, 4.5); c.fill_rect(15.0, -17.0, 11.0, 4.5); c.fill_style("#e8ecf2"); c.fill_rect(-9.0, -14.0, 18.0, 8.0); c.fill_style("#1f3557"); c.font("6px Bungee"); c.text_align("center"); c.fill_text("BOSS 1", 0.0, -7.6);
        for (s, k) in [(-1.0f32, "#39ff6a"), (1.0, "#ff2bd6")] { c.stroke_style("#c8ccd4"); c.line_width(1.2); c.begin_path(); c.move_to(s * 25.0, -22.0); c.line_to(s * 25.0, -40.0); c.stroke(); c.fill_style(k); c.begin_path(); c.move_to(s * 25.0, -40.0); c.quad_to(s * 32.0, -42.0 + (self.clock * 20.0).sin() * 2.0, s * 38.0, -37.0); c.line_to(s * 37.0, -31.0); c.line_to(s * 25.0, -32.0); c.fill(); }
        if self.siren > 0.0 { let on = (self.clock * 16.0).sin() > 0.0; for (s, k) in [(-6.0f32, if on { "#ff3a3a" } else { "#5a1010" }), (6.0, if on { "#10205a" } else { "#4d8aff" })] { c.fill_style(k); c.begin_path(); c.round_rect(s - 5.0, -42.0, 10.0, 5.0, 2.0); c.fill(); } c.comp("lighter"); c.fill_style(rad(0.0, -36.0, 0.0, 0.0, -36.0, 60.0).stop(0.0, if on { "rgba(255,60,60,0.45)" } else { "rgba(70,130,255,0.45)" }).stop(1.0, "rgba(0,0,0,0)")); c.fill_rect(-60.0, -96.0, 120.0, 120.0); c.comp("source-over"); }
        if self.horn > 1.7 { c.stroke_style("rgba(255,255,255,0.8)"); c.line_width(2.0); for i in 0..3 { let r = 24.0 + i as f32 * 9.0 + (2.2 - self.horn) * 50.0; c.begin_path(); c.arc(0.0, -30.0, r, -2.4, -0.75); c.stroke(); } } c.restore();
    }
}
fn art(c: &mut Ctx, k: K, cl: f32) {
    c.line_width(2.0); c.stroke_style("#12151c");
    match k {
        K::Cone => { c.fill_style("#ff7a1f"); c.fill_rect(-17.0, -5.0, 34.0, 5.0); c.begin_path(); c.move_to(-11.0, -5.0); c.line_to(-3.0, -38.0); c.line_to(3.0, -38.0); c.line_to(11.0, -5.0); c.fill(); c.stroke(); c.fill_style("#fff"); c.fill_rect(-7.0, -23.0, 14.0, 7.0); }
        K::Van => { c.fill_style("#08080c"); c.fill_rect(-24.0, -8.0, 9.0, 10.0); c.fill_rect(15.0, -8.0, 9.0, 10.0); c.fill_style(lin(0.0, -58.0, 0.0, -4.0).stop(0.0, "#f4f0e6").stop(1.0, "#c8c0a8")); c.begin_path(); c.round_rect(-28.0, -58.0, 56.0, 54.0, 5.0); c.fill(); c.stroke(); c.fill_style("#5a86a8"); c.fill_rect(-22.0, -52.0, 20.0, 15.0); c.fill_rect(2.0, -52.0, 20.0, 15.0); c.fill_style("#1f3557"); c.fill_rect(-28.0, -31.0, 56.0, 13.0); c.fill_style("#fff"); c.font("9px Bungee"); c.text_align("center"); c.fill_text("PRESS", 0.0, -21.0); c.fill_style("#ff3a3a"); c.fill_rect(-26.0, -14.0, 7.0, 5.0); c.fill_rect(19.0, -14.0, 7.0, 5.0); c.stroke_style("#c8ccd4"); c.begin_path(); c.move_to(8.0, -58.0); c.line_to(14.0, -78.0); c.stroke(); }
        K::Duck => { for i in 0..3 { let x = -20.0 + i as f32 * 17.0; let b = (cl * 10.0 + i as f32).sin().abs() * 3.0; let s = if i == 0 { 1.25 } else { 0.85 }; c.fill_style("#ffd83a"); c.begin_path(); c.ellipse(x, -9.0 * s - b, 9.0 * s, 7.0 * s, 0.0, 0.0, TAU, false); c.fill(); c.stroke(); c.begin_path(); c.arc(x - 5.0 * s, -19.0 * s - b, 5.5 * s, 0.0, TAU); c.fill(); c.stroke(); c.fill_style("#ff8a1f"); c.fill_rect(x - 14.0 * s, -19.5 * s - b, 5.0 * s, 3.0 * s); c.fill_style("#111"); c.fill_rect(x - 7.0 * s, -21.5 * s - b, 1.8, 1.8); } }
        K::Tape => { c.fill_style("#c8ccd4"); c.fill_rect(-31.0, -30.0, 4.0, 30.0); c.fill_rect(27.0, -30.0, 4.0, 30.0); c.fill_style("#e0202a"); c.fill_rect(-29.0, -29.0, 58.0, 9.0); c.fill_rect(-29.0, -15.0, 58.0, 9.0); c.fill_style("#fff"); c.font("7px Bungee"); c.text_align("center"); c.fill_text("RED TAPE", 0.0, -21.6); c.fill_text("RED TAPE", 0.0, -7.6); }
        K::Vote => { let b = (cl * 6.0).sin() * 3.0; c.comp("lighter"); c.fill_style(rad(0.0, -20.0, 0.0, 0.0, -20.0, 26.0).stop(0.0, "rgba(120,255,160,0.5)").stop(1.0, "rgba(0,0,0,0)")); c.fill_rect(-26.0, -46.0, 52.0, 52.0); c.comp("source-over"); c.fill_style("#f8fbff"); c.save(); c.translate(0.0, -20.0 + b); c.rotate((cl * 3.0).sin() * 0.2); c.fill_rect(-9.0, -12.0, 18.0, 24.0); c.stroke_rect(-9.0, -12.0, 18.0, 24.0); c.stroke_style("#1f9a4a"); c.line_width(3.4); c.begin_path(); c.move_to(-5.0, 0.0); c.line_to(-1.0, 5.0); c.line_to(6.0, -6.0); c.stroke(); c.restore(); }
        K::Siren => { c.comp("lighter"); c.fill_style(rad(0.0, -20.0, 0.0, 0.0, -20.0, 34.0).stop(0.0, if (cl * 14.0).sin() > 0.0 { "rgba(255,70,70,0.8)" } else { "rgba(70,130,255,0.8)" }).stop(1.0, "rgba(0,0,0,0)")); c.fill_rect(-34.0, -54.0, 68.0, 68.0); c.comp("source-over"); c.fill_style("#e8ecf2"); c.fill_rect(-13.0, -10.0, 26.0, 6.0); c.fill_style("#ff3a3a"); c.begin_path(); c.arc(0.0, -10.0, 10.0, std::f32::consts::PI, TAU); c.fill(); c.stroke(); }
        K::Bump => { for i in 0..7 { let a = i as f32 * 0.9 + cl * 4.0; c.fill_style(["#ffd34d", "#ff7a1f", "#ffffff"][i % 3]); c.fill_rect(a.cos() * 22.0 - 4.0, -26.0 + a.sin() * 22.0, 8.0, 6.0); } }
    }
}

// ================================================================ GAVEL BREAK: knock out the paperwork
struct Ball { x: f32, y: f32, vx: f32, vy: f32, stuck: bool }
struct Drop { x: f32, y: f32, k: usize }
struct Bit { x: f32, y: f32, vx: f32, vy: f32, t: f32, col: &'static str }
pub struct Bricks { demo: bool, px: f32, w: f32, wide: f32, fire: f32, balls: Vec<Ball>, wall: Vec<u8>, drops: Vec<Drop>, bits: Vec<Bit>, score: f32, lives: i32, level: usize, over: f32, clock: f32, clear: f32, shake: f32, msg: (String, f32), combo: u32 }
const COLS: usize = 10; const ROWS: usize = 6; const BW: f32 = 29.6; const BH: f32 = 11.5; const BX: f32 = 12.0; const BY: f32 = 36.0; const PY: f32 = 222.0;
const ROW: [&str; ROWS] = ["#ff4b5a", "#ff8a3a", "#ffd34d", "#4be07a", "#4db6ff", "#b06bff"]; const GIFT: [(&str, &str); 4] = [("WIDE", "#4be07a"), ("+2", "#4db6ff"), ("FIRE", "#ff7a1f"), ("1UP", "#ff4bd6")];
fn layout(l: usize) -> Vec<u8> { (0..ROWS * COLS).map(|i| { let (r, k) = (i / COLS, i % COLS); let on = match l % 4 { 0 => true, 1 => (r + k) % 2 == 0 || r == 0, 2 => (k as i32 * 2 - 9).unsigned_abs() as usize <= r * 2 + 1, _ => k % 3 != 2 }; if !on { 0 } else if l > 0 && r == 0 { 2 } else { 1 } }).collect() }
impl Default for Bricks { fn default() -> Self { Bricks { demo: true, px: 160.0, w: 46.0, wide: 0.0, fire: 0.0, balls: vec![Ball { x: 160.0, y: PY - 8.0, vx: 0.0, vy: 0.0, stuck: true }], wall: layout(0), drops: vec![], bits: vec![], score: 0.0, lives: 3, level: 0, over: 0.0, clock: 0.0, clear: 0.0, shake: 0.0, msg: (String::new(), 9.0), combo: 0 } } }
impl Bricks {
    pub fn begin(&mut self) { *self = Bricks { demo: false, clock: self.clock, msg: ("ORDER! ORDER!".into(), 0.0), ..Default::default() }; audio::garage_sfx("coin"); }
    pub fn end(&mut self, book: &mut Book) { if self.over <= 0.0 { book.score("bricks", self.score); } *self = Bricks { clock: self.clock, ..Default::default() }; }
    pub fn idle(&mut self, dt: f32) {
        if !self.demo { return; } if self.over > 0.0 { *self = Bricks { clock: self.clock, ..Default::default() }; }
        let low = self.balls.iter().filter(|b| b.vy > 0.0 || b.stuck).max_by(|a, b| a.y.total_cmp(&b.y)).map(|b| b.x + (self.clock * 2.1).sin() * 14.0); let go = low.map(|x| clamp(x - self.px, -230.0 * dt, 230.0 * dt)).unwrap_or(0.0); let serve = self.balls.iter().any(|b| b.stuck) && self.clock.fract() < 0.02; self.run(go, serve, dt, &mut None);
    }
    pub fn step(&mut self, x: &mut Cx, dt: f32) -> bool {
        if self.over > 0.0 { self.over += dt; if x.pad.click && self.over > 1.0 { self.begin(); } return false; }
        let go = x.pad.look.0 * 190.0 + x.pad.mv.0 * dt * 260.0; let click = x.pad.click; self.run(go, click, dt, &mut Some(x)); false
    }
    fn run(&mut self, go: f32, serve: bool, dt: f32, x: &mut Option<&mut Cx>) {
        let d = self.demo; self.clock += dt; self.msg.1 += dt; self.shake = (self.shake - dt * 4.0).max(0.0); self.wide = (self.wide - dt).max(0.0); self.fire = (self.fire - dt).max(0.0); let w = if self.wide > 0.0 { 74.0 } else { 46.0 }; self.w += (w - self.w) * (dt * 10.0).min(1.0); self.px = clamp(self.px + go, 6.0 + self.w / 2.0, W - 6.0 - self.w / 2.0);
        for b in &mut self.bits { b.t += dt; b.vy += 260.0 * dt; b.x += b.vx * dt; b.y += b.vy * dt; } self.bits.retain(|b| b.t < 0.7);
        if self.clear > 0.0 { self.clear -= dt; if self.clear <= 0.0 { self.level += 1; self.wall = layout(self.level); self.balls = vec![Ball { x: self.px, y: PY - 8.0, vx: 0.0, vy: 0.0, stuck: true }]; self.drops.clear(); self.msg = (format!("SESSION {}", self.level + 1), 0.0); } return; }
        let sp = 150.0 + 14.0 * self.level as f32 + (self.score * 0.004).min(30.0); let mut won = false;
        for b in &mut self.balls {
            if b.stuck { b.x = self.px; b.y = PY - 8.0; if serve { b.stuck = false; let a = -1.2 + (rnd() - 0.5) * 0.7; b.vx = a.cos() * sp * if rnd() < 0.5 { 1.0 } else { -1.0 }; b.vy = a.sin() * sp; ding(d, "blip"); } continue; }
            for _ in 0..4 { let h = dt / 4.0; b.x += b.vx * h; b.y += b.vy * h; if b.x < 9.0 { b.x = 9.0; b.vx = b.vx.abs(); ding(d, "blop"); } if b.x > W - 9.0 { b.x = W - 9.0; b.vx = -b.vx.abs(); ding(d, "blop"); } if b.y < 28.0 { b.y = 28.0; b.vy = b.vy.abs(); ding(d, "blop"); }
                if b.vy > 0.0 && b.y > PY - 5.0 && b.y < PY + 5.0 && (b.x - self.px).abs() < self.w / 2.0 + 3.0 { let u = clamp((b.x - self.px) / (self.w / 2.0), -1.0, 1.0); let a = u * 1.05; let v = b.vx.hypot(b.vy).max(sp); b.vx = a.sin() * v; b.vy = -a.cos() * v; b.y = PY - 5.0; self.combo = 0; ding(d, "bounce"); }
                // bricks: find the one the ball is in and push out the short way
                let (k, r) = ((b.x - BX) / BW, (b.y - BY) / BH); if k >= 0.0 && r >= 0.0 && (k as usize) < COLS && (r as usize) < ROWS { let i = r as usize * COLS + k as usize; if self.wall[i] > 0 {
                    if self.fire <= 0.0 { let (fx, fy) = (k.fract() - 0.5, r.fract() - 0.5); if (fx.abs() * BW - fy.abs() * BH) > (BW - BH) * 0.5 { b.vx = b.vx.abs() * fx.signum(); } else { b.vy = b.vy.abs() * fy.signum(); } }
                    self.wall[i] -= 1; self.combo += 1; self.score += 10.0 * self.combo.min(10) as f32; self.shake = self.shake.max(0.25); ding(d, if self.wall[i] == 0 { "blip" } else { "thud" }); let (cx, cy) = (BX + (k.floor() + 0.5) * BW, BY + (r.floor() + 0.5) * BH); if self.wall[i] == 0 { for q in 0..8 { let a = q as f32 * 0.8 + rnd(); self.bits.push(Bit { x: cx + (rnd() - 0.5) * 20.0, y: cy, vx: a.cos() * 60.0, vy: a.sin() * 60.0 - 40.0, t: 0.0, col: if q % 2 == 0 { "#f4f0e6" } else { ROW[r as usize] } }); } if rnd() < 0.15 { self.drops.push(Drop { x: cx, y: cy, k: if rnd() < 0.1 { 3 } else { (rnd() * 3.0) as usize % 3 } }); } } if self.wall.iter().all(|w| *w == 0) { won = true; } } } }
            if b.vy.abs() < 24.0 { b.vy = 24.0 * if b.vy < 0.0 { -1.0 } else { 1.0 }; }
        }
        let mut two = false; let (px, pw) = (self.px, self.w); let mut got = vec![]; self.drops.retain_mut(|q| { q.y += 62.0 * dt; if q.y > PY - 6.0 && q.y < PY + 8.0 && (q.x - px).abs() < pw / 2.0 + 10.0 { got.push(q.k); return false; } q.y < H + 10.0 }); for k in got { ding(d, "coin"); self.score += 50.0; match k { 0 => self.wide = 12.0, 1 => two = true, 2 => self.fire = 6.0, _ => self.lives = (self.lives + 1).min(5) } self.msg = (["ROOM TO MANEUVER", "COALITION!", "EXECUTIVE ORDER!", "ANOTHER TERM!"][k].into(), 0.0); }
        if two { if let Some(b) = self.balls.iter().find(|b| !b.stuck) { let (x, y, vx, vy) = (b.x, b.y, b.vx, b.vy); for a in [0.4f32, -0.4] { let (s, k) = a.sin_cos(); self.balls.push(Ball { x, y, vx: vx * k - vy * s, vy: vx * s + vy * k, stuck: false }); } } }
        self.balls.retain(|b| b.y < H + 8.0);
        if won { self.clear = 2.2; self.score += 500.0; ding(d, "win"); self.msg = ("BILL PASSED!".into(), 0.0); if let Some(x) = x { x.book.win("ORDER, ORDER"); } }
        else if self.balls.is_empty() { self.lives -= 1; self.shake = 1.0; self.combo = 0; if self.lives > 0 { ding(d, "lose"); self.msg = ("OBJECTION!".into(), 0.0); self.balls.push(Ball { x: self.px, y: PY - 8.0, vx: 0.0, vy: 0.0, stuck: true }); } else { self.over = 0.01; ding(d, "lose"); if let Some(x) = x { if x.book.score("bricks", self.score) { x.say(format!("New Gavel Break record: {}!", self.score), "#ffd34d", 4.0); } } } }
    }
    pub fn draw(&self, c: &mut Ctx, best: f32) {
        let cl = self.clock; c.save(); if self.shake > 0.0 { c.translate((cl * 95.0).sin() * 3.0 * self.shake, (cl * 80.0).cos() * 2.0 * self.shake); }
        c.fill_style(lin(0.0, 0.0, 0.0, H).stop(0.0, "#1a0e2e").stop(1.0, "#0a1830")); c.fill_rect(-6.0, -6.0, W + 12.0, H + 12.0); c.stroke_style("rgba(120,140,255,0.10)"); c.line_width(1.0); for i in 0..11 { let x = i as f32 * 32.0; c.begin_path(); c.move_to(x, 24.0); c.line_to(x, H); c.stroke(); } for i in 0..8 { let y = 24.0 + (i as f32 * 28.0 + cl * 10.0) % 216.0; c.begin_path(); c.move_to(0.0, y); c.line_to(W, y); c.stroke(); }
        c.fill_style("#6a4a2a"); c.fill_rect(0.0, 20.0, 6.0, H); c.fill_rect(W - 6.0, 20.0, 6.0, H); c.fill_rect(0.0, 20.0, W, 5.0); c.fill_style("#a8794a"); c.fill_rect(1.5, 20.0, 1.5, H); c.fill_rect(W - 4.5, 20.0, 1.5, H);
        for (i, v) in self.wall.iter().enumerate() { if *v == 0 { continue; } let (r, k) = (i / COLS, i % COLS); let (x, y) = (BX + k as f32 * BW + 1.0, BY + r as f32 * BH + 1.0); let (w, h) = (BW - 2.0, BH - 2.0); c.fill_style(if *v == 2 { "#c8ccd4" } else { ROW[r] }); c.begin_path(); c.round_rect(x, y, w, h, 2.0); c.fill(); c.fill_style("rgba(255,255,255,0.38)"); c.fill_rect(x + 1.5, y + 1.0, w - 3.0, 1.6); c.fill_style("rgba(0,0,0,0.25)"); c.fill_rect(x + 1.0, y + h - 2.0, w - 2.0, 2.0); c.fill_style("rgba(255,255,255,0.6)"); c.fill_rect(x + 5.0, y + 4.2, w * 0.45, 1.0); c.fill_rect(x + 5.0, y + 6.2, w * 0.6, 1.0); }
        for b in &self.bits { c.global_alpha(1.0 - b.t / 0.7); c.fill_style(b.col); c.save(); c.translate(b.x, b.y); c.rotate(b.t * 9.0); c.fill_rect(-3.0, -2.0, 6.0, 4.0); c.restore(); } c.global_alpha(1.0);
        for q in &self.drops { let (n, k) = GIFT[q.k]; c.fill_style(k); c.begin_path(); c.round_rect(q.x - 12.0, q.y - 5.5, 24.0, 11.0, 5.5); c.fill(); c.fill_style("#0a0a12"); c.font("7px Bungee"); c.text_align("center"); c.fill_text(n, q.x, q.y + 2.8); }
        // the gavel
        let (x, w) = (self.px, self.w); c.fill_style(lin(0.0, PY - 5.0, 0.0, PY + 5.0).stop(0.0, "#e0a868").stop(1.0, "#7a4522")); c.begin_path(); c.round_rect(x - w / 2.0, PY - 4.5, w, 9.0, 3.0); c.fill(); c.fill_style("#ffce3a"); c.fill_rect(x - w / 2.0 + 5.0, PY - 4.5, 3.0, 9.0); c.fill_rect(x + w / 2.0 - 8.0, PY - 4.5, 3.0, 9.0); c.fill_style("#7a4522"); c.fill_rect(x - 2.5, PY + 4.5, 5.0, 14.0);
        for b in &self.balls { let k = if self.fire > 0.0 { ("rgba(255,120,30,0.75)", "#fff0c0") } else { ("rgba(140,220,255,0.55)", "#ffffff") }; c.comp("lighter"); c.fill_style(rad(b.x, b.y, 0.0, b.x, b.y, 13.0).stop(0.0, k.0).stop(1.0, "rgba(0,0,0,0)")); c.fill_rect(b.x - 13.0, b.y - 13.0, 26.0, 26.0); c.comp("source-over"); c.fill_style(k.1); c.begin_path(); c.arc(b.x, b.y, 3.6, 0.0, TAU); c.fill(); } c.restore();
        c.fill_style("#0a0a14"); c.fill_rect(0.0, 0.0, W, 20.0); t(c, &format!("{:06}", self.score as i32), 8.0, 15.0, 12.0, "#ffd34d", "left"); t(c, &format!("BEST {best}"), 160.0, 15.0, 9.5, "#9fe3ff", "center"); for i in 0..self.lives { c.fill_style("#e0a868"); let x = 308.0 - i as f32 * 13.0; c.fill_rect(x - 5.0, 5.0, 9.0, 5.0); c.fill_rect(x - 1.5, 10.0, 2.0, 6.0); }
        if self.combo > 3 && !self.demo { t(c, &format!("x{}", self.combo.min(10)), 160.0, 130.0, 20.0, ["#ffd34d", "#ff8a3a", "#ff4bd6", "#4be07a"][(cl * 6.0) as usize % 4], "center"); } if self.msg.1 < 1.6 { t(c, &self.msg.0, 160.0, 160.0 - self.msg.1 * 5.0, 17.0, "#ffffff", "center"); }
        if self.demo { t(c, "GAVEL BREAK", 160.0, 150.0, 30.0, "#ffd34d", "center"); if (cl * 4.0).sin() > -0.2 { t(c, "INSERT COIN", 160.0, 176.0, 13.0, "#ffffff", "center"); } } else if self.balls.iter().any(|b| b.stuck) && self.over <= 0.0 && self.clear <= 0.0 { t(c, "CLICK TO SERVE", 160.0, 188.0, 11.0, "#ffffff", "center"); }
        if self.over > 0.0 { c.fill_style("rgba(8,8,18,0.72)"); c.fill_rect(0.0, 116.0, W, 88.0); t(c, "ADJOURNED", 160.0, 150.0, 27.0, "#ff4b5a", "center"); t(c, &format!("SCORE {}", self.score), 160.0, 173.0, 14.0, "#ffd34d", "center"); t(c, "CLICK TO PLAY AGAIN", 160.0, 194.0, 11.0, "#ffffff", "center"); }
        glass(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garage::fun::Pad;
    const DT: f32 = 1.0 / 60.0;
    #[test]
    fn the_machines_play_themselves() { crate::gfx::seed_rng(4); let mut a = Arcade::default(); let mut best = (0.0f32, 0.0f32); for _ in 0..(180.0 / DT) as i32 { a.road.idle(DT); a.bricks.idle(DT); best = (best.0.max(a.road.score), best.1.max(a.bricks.score)); assert!(a.bricks.balls.iter().all(|b| b.x > 0.0 && b.x < W)); } assert!(best.0 > 800.0 && best.1 > 200.0, "{best:?}"); }
    #[test]
    fn a_game_ends_and_starts_again() {
        crate::gfx::seed_rng(8); let mut a = Arcade::default(); let mut book = Book::default(); a.road.begin(); a.bricks.begin();
        for i in 0..(240.0 / DT) as i32 { let pad = Pad { click: i % 90 == 0 && a.road.over <= 0.0, ..Default::default() }; let mut x = Cx { t: 0.0, pad: &pad, book: &mut book, out: vec![], drunk: 0.0 }; a.road.step(&mut x, DT); a.bricks.step(&mut x, DT); }
        assert!(a.road.over > 0.0, "standing still should lose"); assert!(book.best("road") > 0.0); let pad = Pad { click: true, ..Default::default() }; let mut x = Cx { t: 0.0, pad: &pad, book: &mut book, out: vec![], drunk: 0.0 }; a.road.step(&mut x, DT); assert!(a.road.over <= 0.0 && a.road.score < 10.0);
    }
}
