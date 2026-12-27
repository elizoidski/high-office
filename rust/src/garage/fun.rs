// HIGH OFFICE — THE GARAGE: things to do. This file runs whatever you are doing (its camera, controls and score), and
// holds the smaller games: darts, hoops, the punching bag, marshmallows, the telescope, fireworks and the beat machine.
// Bigger ones have their own files: pool.rs, drive.rs, arcade.rs, pals.rs (the dog and the guests).
use std::f32::consts::{PI, TAU};

use super::arcade::Arcade;
use super::book::Book;
use super::drive::Drive;
use super::engine::{hx, M4, MB};
use super::pals::Pals;
use super::pool::Pool;
use super::room::{self, blob, orb, pose, torus, BAG, DART, FIRE, HOOP, ROCKETS, SCOPE};
use super::world::Collider;
use super::Garage;
use crate::audio::{self, Beat, TRACKS};
use crate::gfx::{rnd, Ctx};
use crate::plat::KeyCode;
use crate::set3d::sets::{rod, rx, stamp, t2, CLOTH, EMIT, PLAIN, WOOD};
use crate::set3d::{Fx, Lamp, Moving, V3};

pub fn clamp(v: f32, a: f32, b: f32) -> f32 { v.max(a).min(b) }
pub fn wrap(a: f32) -> f32 { (a + PI).rem_euclid(TAU) - PI }
#[derive(Clone, Copy, Debug)]
pub struct Cam { pub e: V3, pub yaw: f32, pub pitch: f32, pub fov: f32 }
impl Cam {
    pub fn mix(&self, o: &Cam, k: f32) -> Cam { let m = |a: f32, b: f32| a + (b - a) * k; Cam { e: [m(self.e[0], o.e[0]), m(self.e[1], o.e[1]), m(self.e[2], o.e[2])], yaw: self.yaw + wrap(o.yaw - self.yaw) * k, pitch: m(self.pitch, o.pitch), fov: m(self.fov, o.fov) } }
    pub fn dir(&self) -> V3 { let c = self.pitch.cos(); [self.yaw.sin() * c, self.pitch.sin(), -self.yaw.cos() * c] }
}
/// Controls for this frame, the same for mouse, keys, pad and touch.
#[derive(Clone, Default)]
pub struct Pad { pub look: (f32, f32), pub mv: (f32, f32), pub click: bool, pub held: bool, pub brake: bool, pub step: (i32, i32), pub keys: Vec<KeyCode> }
impl Pad { pub fn key(&self, k: KeyCode) -> bool { self.keys.contains(&k) } }
/// What a game may use while it runs.
pub struct Cx<'a> { pub t: f32, pub pad: &'a Pad, pub book: &'a mut Book, pub out: Vec<(String, &'static str, f32)>, pub drunk: f32 }
impl Cx<'_> { pub fn say(&mut self, m: impl Into<String>, col: &'static str, dur: f32) { self.out.push((m.into(), col, dur)); } }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Act { #[default] None, Pool, Darts, Hoops, Bag, Beat, Car, Rc, Scope, Mallow, Road, Bricks, Board }

// ================================================================ on-screen bits shared by the games
const FD: &str = "Bungee"; const FB: &str = "Arial";
pub fn txt(c: &mut Ctx, s: &str, x: f32, y: f32, px: f32, disp: bool, col: &str, align: &str) { Garage::txt(c, s, x, y, &format!("{}px {}", px, if disp { FD } else { FB }), col, align, true); }
pub fn plate(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32) { c.fill_style("rgba(8,9,16,0.66)"); c.begin_path(); c.round_rect(x, y, w, h, 10.0); c.fill(); c.stroke_style("rgba(255,255,255,0.14)"); c.line_width(1.5); c.stroke(); }
/// Score plate at the top.
pub fn score(c: &mut Ctx, title: &str, cells: &[(&str, String)]) {
    let w = 190.0 + cells.len() as f32 * 118.0; let x = 640.0 - w / 2.0; plate(c, x, 14.0, w, 56.0); txt(c, title, x + 18.0, 49.0, 19.0, true, "#ffd34d", "left");
    for (i, (k, v)) in cells.iter().enumerate() { let cx = x + w - 62.0 - (cells.len() - 1 - i) as f32 * 118.0; txt(c, k, cx, 32.0, 11.0, false, "#9aa3ad", "center"); txt(c, v, cx, 57.0, 20.0, true, "#ffffff", "center"); }
}
pub fn hint(c: &mut Ctx, s: &str) { c.font("600 14px Arial"); let w = c.measure(s) + 36.0; c.fill_style("rgba(8,9,16,0.55)"); c.begin_path(); c.round_rect(640.0 - w / 2.0, 682.0, w, 26.0, 13.0); c.fill(); Garage::txt(c, s, 640.0, 700.0, "600 14px Arial", "#dfe5ee", "center", false); }
/// The hold-and-release meter; `sweet` marks the part to aim for.
pub fn power(c: &mut Ctx, v: f32, tip: &str, sweet: Option<(f32, f32)>) {
    let (w, h, x, y) = (360.0, 20.0, 460.0, 640.0); plate(c, x - 6.0, y - 6.0, w + 12.0, h + 12.0); c.fill_style("#1c1f29"); c.fill_rect(x, y, w, h);
    if let Some((a, b)) = sweet { c.fill_style("rgba(57,255,106,0.45)"); c.fill_rect(x + w * a, y, w * (b - a), h); }
    if v > 0.0 { let g = crate::gfx::lin(x, 0.0, x + w, 0.0).stop(0.0, "#39ff6a").stop(0.6, "#ffd34d").stop(1.0, "#ff3b3b"); c.fill_style(g); c.fill_rect(x, y + 3.0, w * v.min(1.0), h - 6.0); c.fill_style("#ffffff"); c.fill_rect(x + w * v.min(1.0) - 2.0, y - 3.0, 4.0, h + 6.0); }
    hint(c, &format!("{tip}   •   Q: STOP"));
}

// ================================================================ darts
#[derive(Default)]
pub struct Darts { aim: (f32, f32), hold: f32, stuck: Vec<(f32, f32, f32)>, fly: Option<(f32, f32, f32)>, round: u32, sum: u32, total: u32, last: String, wait: f32, n: u32, ph: f32 }
/// Points for a spot on the board, measured from its middle.
pub fn dart_points(x: f32, y: f32) -> (u32, String) {
    let r = x.hypot(y); if r < 0.0095 { return (50, "BULLSEYE".into()); } if r < 0.0225 { return (25, "OUTER BULL".into()); } if r > 0.2295 { return (0, "OFF THE BOARD".into()); }
    let a = (x.atan2(y) / (PI / 10.0)).round().rem_euclid(20.0) as usize % 20; let n = room::RING[a] as u32;
    if r > 0.2187 { (n * 2, format!("DOUBLE {n}")) } else if r > 0.1337 && r < 0.1445 { (n * 3, format!("TRIPLE {n}")) } else { (n, n.to_string()) }
}
impl Darts {
    fn sway(&self) -> (f32, f32) { let t = self.ph; let steady = if self.hold > 0.0 { (1.0 - (self.hold * 1.6).min(0.8)) + (self.hold - 1.7).max(0.0) * 0.9 } else { 1.0 }; let k = 0.052 * steady; ((t * 1.13).sin() * k + (t * 2.7).sin() * k * 0.35, (t * 1.47 + 1.0).sin() * k + (t * 3.1).cos() * k * 0.3) }
    fn step(&mut self, x: &mut Cx, dt: f32) {
        self.ph += dt * (1.0 + x.drunk * 0.8); if let Some((tx, ty, t)) = &mut self.fly { *t += dt / 0.24; if *t >= 1.0 { let (px, py) = (*tx, *ty); self.fly = None; self.land(px, py, x); } return; }
        if self.wait > 0.0 { self.wait -= dt; if self.wait <= 0.0 { self.stuck.clear(); if self.round >= 3 { self.round = 0; self.total = 0; self.last.clear(); } self.sum = 0; } return; }
        self.aim.0 = clamp(self.aim.0 + x.pad.look.0 * 0.55 + x.pad.mv.0 * dt * 0.16, -0.42, 0.42); self.aim.1 = clamp(self.aim.1 - x.pad.look.1 * 0.55 + x.pad.mv.1 * dt * 0.16, -0.42, 0.42);
        if x.pad.held { self.hold += dt; } else if self.hold > 0.0 { let s = self.sway(); self.hold = 0.0; audio::garage_sfx("throw"); self.fly = Some((self.aim.0 + s.0 + (rnd() - 0.5) * 0.008, self.aim.1 + s.1 + (rnd() - 0.5) * 0.008, 0.0)); }
    }
    fn land(&mut self, px: f32, py: f32, x: &mut Cx) {
        audio::garage_sfx("dart"); let (p, name) = dart_points(px, py); self.stuck.push((px, py, rnd())); self.sum += p; self.total += p; self.last = if p > 0 { format!("{name}  +{p}") } else { name }; self.n += 1;
        if p == 50 { audio::garage_sfx("cheer"); x.book.win("BULLSEYE"); x.say("BULLSEYE!", "#ffd34d", 3.0); }
        if self.stuck.len() == 3 { self.round += 1; self.wait = 1.7; if self.sum == 180 { x.say("ONE HUNDRED AND EIGHTYYY!", "#ffd34d", 4.0); audio::garage_sfx("cheer"); } if self.round >= 3 { self.wait = 3.4; let rec = x.book.score("darts", self.total as f32); audio::garage_sfx(if rec { "win" } else { "coin" }); x.say(format!("Nine darts: {} points{}", self.total, if rec { ". New record!" } else { "." }), "#ffd34d", 4.0); } }
    }
    fn cam(&self) -> Cam { let k = (self.hold * 2.0).min(1.0); let s = self.sway(); Cam { e: [DART[0], 1.68, 5.62 + 0.25 * k], yaw: PI + (self.aim.0 + s.0) / 2.3 * 0.9, pitch: (self.aim.1 + s.1 + 0.05) / 2.3 * 0.9, fov: 34.0 - 9.0 * k } }
    fn draw(&self, parts: &mut Vec<(&'static str, M4)>, active: bool) {
        let put = |parts: &mut Vec<(&'static str, M4)>, x: f32, y: f32, z: f32, tip: f32, roll: f32| parts.push(("dart", t2(&pose([DART[0] - x, DART[1] + y, z], 0.0, 0.0, 0.0), &t2(&t2(&crate::set3d::sets::ry(PI), &rx(tip)), &crate::set3d::sets::rz(roll))))); // the tip looks along +z after the turn
        for (x, y, r) in &self.stuck { put(parts, *x, *y, DART[2] - 0.047, -0.42 + r * 0.24, r * 6.0); }
        if let Some((x, y, t)) = self.fly { let z = 5.9 + (DART[2] - 0.03 - 5.9) * t; let yy = y + (1.60 - DART[1] - y) * (1.0 - t) + 0.28 * t * (1.0 - t); put(parts, x + (0.12 - x) * (1.0 - t), yy, z, 0.25 - 0.45 * t, t * 9.0); }
        else if active && self.wait <= 0.0 { let k = (self.hold * 3.0).min(1.0); let c = self.cam(); let (s, q) = c.yaw.sin_cos(); let (r, f, d) = (0.10, 0.40 - 0.10 * k, -0.09); parts.push(("dart", t2(&pose([c.e[0] + q * r + s * f, c.e[1] + d, c.e[2] + s * r - q * f], -c.yaw, 0.0, 0.0), &rx(0.18)))); }
    }
    fn hud(&self, c: &mut Ctx, best: f32) {
        score(c, "DARTS", &[("ROUND", format!("{}/3", (self.round + if self.wait > 0.0 { 0 } else { 1 }).clamp(1, 3))), ("THIS ONE", self.sum.to_string()), ("TOTAL", self.total.to_string()), ("BEST", if best > 0.0 { format!("{best}") } else { "-".into() })]);
        if !self.last.is_empty() { txt(c, &self.last, 640.0, 120.0, 30.0, true, "#ffffff", "center"); }
        if self.fly.is_none() && self.wait <= 0.0 { let k = (self.hold * 2.0).min(1.0); let r = 26.0 - 14.0 * k; c.stroke_style("rgba(255,255,255,0.85)"); c.line_width(2.0); c.begin_path(); c.arc(640.0, 360.0, r, 0.0, TAU); c.stroke(); c.fill_style("#ffd34d"); c.begin_path(); c.arc(640.0, 360.0, 3.0, 0.0, TAU); c.fill(); }
        hint(c, "HOLD TO STEADY YOUR ARM, LET GO TO THROW   •   Q: STOP");
    }
}

// ================================================================ hoops
pub struct Hoops { aim: (f32, f32), side: f32, pull: f32, dir: f32, ball: Option<(V3, V3, f32)>, rest: V3, spin: f32, rim: bool, prev: f32, net: f32, streak: u32, made: u32, shots: u32, score: u32, wait: f32, scored: bool }
impl Default for Hoops { fn default() -> Self { Hoops { aim: (0.0, 0.0), side: 0.0, pull: 0.0, dir: 1.0, ball: None, rest: [HOOP[0] + 0.55, 0.121, -12.4], spin: 0.0, rim: false, prev: 0.0, net: 0.0, streak: 0, made: 0, shots: 0, score: 0, wait: 0.0, scored: false } } }
impl Hoops {
    fn hand(&self) -> V3 { [HOOP[0] + self.side, 1.95, -12.75 - self.side.abs() * 0.05] }
    fn toward(&self) -> f32 { let h = self.hand(); (HOOP[0] - h[0]).atan2(-(HOOP[2] - h[2])) }
    /// How hard to throw to drop it straight in from here.
    fn ideal(&self) -> f32 { let h = self.hand(); let d = (HOOP[0] - h[0]).hypot(HOOP[2] - h[2]); let a = self.up(); let y = HOOP[1] - h[1]; let q = 2.0 * a.cos().powi(2) * (d * a.tan() - y); if q <= 0.05 { 9.0 } else { (9.8 * d * d / q).sqrt() } }
    fn up(&self) -> f32 { clamp(0.98 + self.aim.1 * 0.8, 0.7, 1.25) }
    fn step(&mut self, x: &mut Cx, dt: f32) {
        self.net = (self.net - dt * 1.6).max(0.0); self.aim.0 = clamp(self.aim.0 + x.pad.look.0 * 0.5, -0.5, 0.5); self.aim.1 = clamp(self.aim.1 - x.pad.look.1 * 0.5, -0.4, 0.4); if self.ball.is_none() { self.side = clamp(self.side - x.pad.mv.0 * dt * 1.8, -3.2, 3.2); }
        if self.ball.is_some() { self.fly(x, dt); if self.wait > 0.0 { self.wait -= dt; if self.wait <= 0.0 { if let Some(b) = self.ball.take() { self.rest = b.0; } } } return; }
        if x.pad.held { self.pull += dt * 0.95 * self.dir; if self.pull > 1.0 { self.pull = 1.0; self.dir = -1.0; } if self.pull < 0.03 && self.dir < 0.0 { self.dir = 1.0; } }
        else if self.pull > 0.0 {
            let v = 5.0 + 4.6 * self.pull; let a = self.up(); let y = self.toward() + self.aim.0 + x.drunk * (rnd() - 0.5) * 0.08; let h = self.hand(); self.ball = Some((h, [y.sin() * a.cos() * v, a.sin() * v, -y.cos() * a.cos() * v], 0.0)); self.pull = 0.0; self.dir = 1.0; self.rim = false; self.scored = false; self.shots += 1; self.wait = 0.0; self.prev = h[1]; audio::garage_sfx("throw");
        }
    }
    fn fly(&mut self, x: &mut Cx, dt: f32) {
        const R: f32 = 0.121; let Some((mut p, mut v, mut age)) = self.ball else { return }; let bz = HOOP[2] + 0.36;
        for _ in 0..6 {
            let h = dt / 6.0; v[1] -= 9.8 * h; for i in 0..3 { p[i] += v[i] * h; } self.spin += h * 9.0;
            // backboard
            if (p[0] - HOOP[0]).abs() < 0.70 && p[1] > 2.90 && p[1] < 3.86 && p[2] + R > bz && p[2] < bz + 0.05 && v[2] > 0.0 { p[2] = bz - R; v[2] *= -0.62; v[0] *= 0.9; self.rim = true; audio::garage_sfx("bounce"); }
            // the house
            if p[2] + R > -room::RD - 0.26 && v[2] > 0.0 && !(p[0] > room::DOOR.0 && p[0] < room::DOOR.1 && p[1] < room::DOOR.2) { p[2] = -room::RD - 0.26 - R; v[2] *= -0.55; audio::garage_sfx("bounce"); }
            // ring: push away from the nearest point of the circle
            let (dx, dz) = (p[0] - HOOP[0], p[2] - HOOP[2]); let d = dx.hypot(dz).max(1e-5); let q = [HOOP[0] + dx / d * 0.235, HOOP[1], HOOP[2] + dz / d * 0.235]; let n = [p[0] - q[0], p[1] - q[1], p[2] - q[2]]; let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-5);
            if l < R + 0.013 { let n = [n[0] / l, n[1] / l, n[2] / l]; for i in 0..3 { p[i] = q[i] + n[i] * (R + 0.0135); } let into = v[0] * n[0] + v[1] * n[1] + v[2] * n[2]; if into < 0.0 { for i in 0..3 { v[i] -= n[i] * into * 1.55; } if into < -0.6 { audio::garage_sfx("rim"); self.rim = true; } } }
            if !self.scored && self.prev >= HOOP[1] && p[1] < HOOP[1] && d < 0.2 { self.scored = true; self.net = 1.0; self.made += 1; self.streak += 1; let clean = !self.rim; let pts = (2 + if clean { 1 } else { 0 }) * if self.streak >= 5 { 2 } else { 1 }; self.score += pts; audio::garage_sfx("swish"); v[0] *= 0.35; v[2] *= 0.35; v[1] *= 0.6;
                x.book.score("hoops", self.streak as f32); let m = if self.streak >= 5 { format!("ON FIRE! {} in a row  +{pts}", self.streak) } else if clean { format!("SWISH!  +{pts}") } else { format!("It's in!  +{pts}") }; x.say(m, if self.streak >= 5 { "#ff8a3a" } else { "#b8ffcc" }, 2.0); if self.streak == 5 { x.book.win("ON FIRE"); audio::garage_sfx("cheer"); } self.wait = 1.3; }
            self.prev = p[1];
            if p[1] < R { p[1] = R; if v[1] < -0.7 { audio::garage_sfx("bounce"); } v[1] *= -0.68; v[0] *= 0.84; v[2] *= 0.84; if !self.scored && self.wait <= 0.0 { if self.streak >= 3 { x.say(format!("Streak over at {}.", self.streak), "#ff8a8a", 2.0); } self.streak = 0; self.wait = 1.1; } }
        }
        age += dt; if age > 6.0 { self.wait = self.wait.max(0.01); } self.ball = Some((p, v, age));
    }
    fn cam(&self) -> Cam { let h = self.hand(); let y = self.toward() + self.aim.0 * 0.8; let look = self.ball.map(|b| ((b.0[1] - 1.8) * 0.07).clamp(-0.1, 0.12)).unwrap_or(0.0); Cam { e: [h[0], 1.72, h[2]], yaw: y, pitch: 0.27 + self.aim.1 * 0.5 + look, fov: 60.0 } }
    fn draw(&self, mv: &mut Moving, parts: &mut Vec<(&'static str, M4)>, active: bool, t: f32) {
        let p = match (&self.ball, active) { (Some(b), _) => b.0, (None, true) => { let c = self.cam(); let (s, k) = c.yaw.sin_cos(); let b = 0.12 * self.pull; [c.e[0] + s * (0.62 - b), c.e[1] - 0.30 - b * 0.6 + (t * 2.2).sin() * 0.006, c.e[2] - k * (0.62 - b)] } _ => self.rest };
        parts.push(("ball", pose(p, 0.4, self.spin, 0.2))); blob(&mut mv.glass, p[0], 0.014, p[2], 0.2 + p[1] * 0.05, 0.6 / (1.0 + p[1]));
        // the net: strands that hang from the ring and kick when a ball drops through
        let s = mv.o.d.len(); let n = 12; let kick = (self.net * 14.0).sin() * self.net; let ring = |i: usize, l: f32| { let a = (i as f32 + if (l * 4.0) as i32 % 2 == 1 { 0.5 } else { 0.0 }) / n as f32 * TAU; let r = 0.235 * (1.0 - 0.45 * l) + self.net * 0.03 * (l * 3.0).sin(); [HOOP[0] + a.sin() * r, HOOP[1] - l * 0.42 * (1.0 - 0.3 * kick) , HOOP[2] + a.cos() * r + kick * 0.05 * l] };
        for l in 0..4 { for i in 0..n { let (a, b) = (l as f32 / 4.0, (l + 1) as f32 / 4.0); let up = ring(i, a); let odd = l % 2 == 1; for j in [if odd { i } else { (i + n - 1) % n }, if odd { (i + 1) % n } else { i }] { rod(&mut mv.o, up, ring(j, b), 0.004, 3, hx("#f4f4f0")); } } } stamp(&mut mv.o, s, CLOTH, 0.0);
    }
    fn hud(&self, c: &mut Ctx, best: f32) {
        score(c, "HOOPS", &[("POINTS", self.score.to_string()), ("MADE", format!("{}/{}", self.made, self.shots)), ("STREAK", self.streak.to_string()), ("BEST", if best > 0.0 { format!("{best}") } else { "-".into() })]);
        let i = (self.ideal() - 5.0) / 4.6; power(c, self.pull, "HOLD, LET GO IN THE GREEN   •   A / D: MOVE   •   MOUSE: AIM", Some((clamp(i - 0.035, 0.0, 1.0), clamp(i + 0.045, 0.0, 1.0))));
        c.stroke_style("rgba(255,255,255,0.7)"); c.line_width(2.0); c.begin_path(); c.arc(640.0, 360.0, 8.0, 0.0, TAU); c.stroke();
    }
}

// ================================================================ the punching bag
#[derive(Default)]
pub struct Bag { a: (f32, f32), v: (f32, f32), time: f32, ready: f32, pub score: f32, combo: u32, since: f32, hold: f32, fist: [f32; 2], heavy: [bool; 2], side: usize, shake: f32, pops: Vec<(String, f32, f32, f32)>, top: u32 }
impl Bag {
    fn begin(&mut self) { let a = self.a; let v = self.v; *self = Bag { a, v, ready: 3.0, ..Default::default() }; }
    fn swing(&mut self, dt: f32) { for (a, v) in [(&mut self.a.0, &mut self.v.0), (&mut self.a.1, &mut self.v.1)] { *v += (-*a * 7.4 - *v * 0.85) * dt; *a += *v * dt; if a.abs() > 0.62 { *a = 0.62 * a.signum(); *v *= -0.3; } } }
    fn step(&mut self, x: &mut Cx, dt: f32) {
        self.shake = (self.shake - dt * 4.0).max(0.0); self.since += dt; for f in &mut self.fist { *f = (*f - dt * 4.6).max(0.0); } for p in &mut self.pops { p.3 += dt; } self.pops.retain(|p| p.3 < 0.9);
        if self.ready > 0.0 { let a = self.ready.ceil(); self.ready -= dt; if self.ready.ceil() < a { audio::garage_sfx(if self.ready > 0.0 { "blip" } else { "bell" }); } if self.ready <= 0.0 { self.time = 30.0; } return; }
        if self.time <= 0.0 { if x.pad.click && self.since > 1.2 { self.begin(); } return; }
        self.time -= dt; if self.since > 1.1 && self.combo > 0 { self.combo = 0; }
        if x.pad.held { self.hold += dt; } else if self.hold > 0.0 { let h = self.hold > 0.32; self.hold = 0.0; let s = self.side; self.side = 1 - s; self.hit(x, s, h); }
        if x.pad.step.0 != 0 { let s = if x.pad.step.0 < 0 { 0 } else { 1 }; self.side = 1 - s; self.hit(x, s, false); }
        if self.time <= 0.0 { audio::garage_sfx("bell"); self.since = 0.0; let s = self.score.round(); let rec = x.book.score("bag", s); if s >= 2000.0 { x.book.win("HEAVYWEIGHT"); } x.say(format!("{s} points, best combo {}{}", self.top, if rec { ". New record!" } else { "." }), "#ffd34d", 5.0); }
    }
    fn hit(&mut self, x: &mut Cx, side: usize, heavy: bool) {
        self.fist[side] = 1.0; self.heavy[side] = heavy; let coming = self.v.0 < -0.25; let near = self.a.0 < 0.34; // swinging back at you: that is the moment
        if !near { audio::garage_sfx("throw"); self.combo = 0; self.since = 0.0; self.pops.push(("MISS".into(), 640.0, 330.0, 0.0)); return; }
        self.combo += 1; self.top = self.top.max(self.combo); self.since = 0.0; let mul = 1.0 + (self.combo.min(30) as f32) * 0.06; let base = if heavy { 34.0 } else { 13.0 }; let d = base * mul * if coming { 1.8 } else { 1.0 }; self.score += d;
        self.v.0 += if heavy { 2.3 } else { 1.0 } * if coming { 1.15 } else { 1.0 }; self.v.1 += (if side == 0 { -1.0 } else { 1.0 }) * if heavy { 0.8 } else { 0.4 }; self.shake = if heavy { 1.0 } else { 0.45 }; audio::garage_sfx(if heavy { "wham" } else { "thud" });
        let m = if coming { format!("COUNTER! {}", d.round()) } else { format!("{}", d.round()) }; self.pops.push((m, 640.0 + (rnd() - 0.5) * 260.0, 330.0 + (rnd() - 0.5) * 90.0, 0.0)); if self.combo > 0 && self.combo % 10 == 0 { x.say(format!("{} HIT COMBO!", self.combo), "#ff8a3a", 1.6); }
    }
    fn cam(&self, t: f32) -> Cam { let k = self.shake * 0.02; Cam { e: [BAG[0] + (t * 1.7).sin() * 0.03 + (t * 61.0).sin() * k, 1.62 + (t * 3.4).sin() * 0.012 + (t * 73.0).cos() * k, BAG[2] - 1.12], yaw: PI + self.a.1 * 0.15, pitch: 0.02, fov: 70.0 } }
    fn draw(&self, mv: &mut Moving, parts: &mut Vec<(&'static str, M4)>, active: bool, t: f32) {
        parts.push(("bag", t2(&pose(BAG, 0.0, 0.0, 0.0), &t2(&rx(-self.a.0), &crate::set3d::sets::rz(self.a.1))))); blob(&mut mv.glass, BAG[0], 0.04, BAG[2] + self.a.0.sin() * 1.8, 0.42, 0.55);
        if !active { return; } let c = self.cam(t);
        for s in 0..2 { let sg = if s == 0 { 1.0f32 } else { -1.0 }; let f = self.fist[s]; let ext = if f > 0.0 { (f * PI).sin().max(0.0).powf(0.6) } else { 0.0 }; let hook = if self.heavy[s] { 0.32 } else { 0.10 }; let wind = if self.side == s { (self.hold * 3.0).min(1.0) * 0.14 } else { 0.0 }; let bob = (t * 3.4 + s as f32 * 1.5).sin() * 0.012;
            let p = [c.e[0] + sg * (0.21 - ext * 0.14 + (ext * PI).sin() * hook), c.e[1] - 0.21 + bob + ext * 0.13, c.e[2] + 0.42 - wind + ext * 0.40]; let q = [c.e[0] + sg * 0.30, c.e[1] - 0.52, c.e[2] - 0.08]; let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); // the arm comes up from the shoulder
            let mut m = pose(p, -d[0].atan2(-d[2]), (d[1] / l).asin() * (0.55 + 0.2 * ext), sg * 0.5 * (1.0 - ext)); if s == 0 { for i in 0..3 { m[i] = -m[i]; } } parts.push(("glove", m)); }
    }
    fn hud(&self, c: &mut Ctx, best: f32) {
        score(c, "THE BAG", &[("POINTS", format!("{}", self.score.round())), ("COMBO", self.combo.to_string()), ("TIME", format!("{:.0}", self.time.max(0.0).ceil())), ("BEST", if best > 0.0 { format!("{best}") } else { "-".into() })]);
        for (m, x, y, t) in &self.pops { c.global_alpha((1.0 - t / 0.9).max(0.0)); let big = m.starts_with('C'); txt(c, m, *x, y - t * 70.0, if big { 38.0 } else { 28.0 }, true, if big { "#ffd34d" } else if m == "MISS" { "#ff6a6a" } else { "#ffffff" }, "center"); c.global_alpha(1.0); }
        if self.ready > 0.0 { txt(c, &format!("{}", self.ready.ceil()), 640.0, 380.0, 110.0, true, "#ffd34d", "center"); }
        hint(c, if self.time <= 0.0 && self.ready <= 0.0 { "CLICK: GO AGAIN   •   Q: STOP" } else { "CLICK: JAB   •   HOLD AND LET GO: HAYMAKER   •   HIT IT AS IT SWINGS BACK AT YOU   •   Q: STOP" });
    }
}

// ================================================================ marshmallows
#[derive(Default)]
pub struct Mallow { cook: f32, dip: f32, up: f32, fire: f32, streak: u32, eaten: u32 }
impl Mallow {
    fn step(&mut self, x: &mut Cx, dt: f32) {
        let was = self.cook; self.dip += ((if x.pad.held { 1.0 } else { 0.0 }) - self.dip) * (dt * 5.0).min(1.0); self.cook += dt * (0.03 + 0.23 * self.dip * (0.8 + 0.35 * (x.t * 2.3).sin())); if self.cook > 0.4 && was <= 0.4 { audio::garage_sfx("sizzle"); } if self.cook > 1.12 { if self.fire <= 0.0 { audio::garage_sfx("fuse"); } self.fire += dt; }
        if x.pad.held { self.up = 0.0; } else if self.cook > 0.12 { self.up += dt; } if x.pad.step.1 > 0 || self.up > 1.6 {
            let (m, col): (&str, &'static str) = if self.fire > 0.0 { self.streak = 0; ("That is charcoal. You eat it anyway, out of principle.", "#ff8a8a") } else if self.cook > 0.95 { self.streak = 0; ("A bit burnt. Smoky, you decide.", "#ffb347") } else if self.cook > 0.70 { self.streak += 1; x.book.win("GOLDEN BROWN"); audio::garage_sfx("win"); ("GOLDEN BROWN. Perfection. World peace seems possible.", "#ffd34d") } else if self.cook > 0.4 { ("Warm and squishy. Could have been golden.", "#ffe6a0") } else { ("That is a cold marshmallow.", "#c8ccd4") };
            x.say(m, col, 3.5); audio::garage_sfx("eat"); self.eaten += 1; let s = self.streak; *self = Mallow { streak: s, eaten: self.eaten, ..Default::default() };
        }
    }
    fn cam(&self) -> Cam { Cam { e: [FIRE[0] + 0.15, 1.28, FIRE[2] + 1.42], yaw: -0.06, pitch: -0.40, fov: 58.0 } }
    fn draw(&self, mv: &mut Moving, parts: &mut Vec<(&'static str, M4)>, t: f32) {
        let tip = [FIRE[0] + 0.02 + (t * 1.3).sin() * 0.012, 0.92 - 0.30 * self.dip, FIRE[2] + 0.12]; let hand = [FIRE[0] + 0.42, 0.98, FIRE[2] + 1.12]; let (dx, dy, dz) = (hand[0] - tip[0], hand[1] - tip[1], hand[2] - tip[2]); let l = (dx * dx + dy * dy + dz * dz).sqrt(); let _ = &parts;
        let s = mv.o.d.len(); rod(&mut mv.o, [tip[0] - dx / l * 0.03, tip[1] - dy / l * 0.03, tip[2] - dz / l * 0.03], hand, 0.007, 6, hx("#8a5a34")); stamp(&mut mv.o, s, WOOD, 1.0);
        mv.lamps.push(Lamp { p: [FIRE[0] + 0.35, 1.35, FIRE[2] + 0.95], r: 2.0, c: [1.0, 0.86, 0.68], k: 2.2, fx: Fx::Steady, ph: 0.0 });
        let k = self.cook; let mixc = |a: V3, b: V3, u: f32| { let u = clamp(u, 0.0, 1.0); [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u] }; let c = if k < 0.85 { mixc([0.98, 0.96, 0.92], [0.86, 0.55, 0.22], (k - 0.25) / 0.6) } else { mixc([0.86, 0.55, 0.22], [0.07, 0.05, 0.04], (k - 0.85) / 0.35) };
        let s = mv.o.d.len(); let puff = 1.0 + 0.22 * k.min(1.0); mv.o.sphere(tip[0], tip[1], tip[2], 0.042 * puff, 0.048 * puff, 0.042 * puff, 12, [c[0], c[1], c[2], 1.0]); stamp(&mut mv.o, s, CLOTH, 0.0);
        if self.fire > 0.0 { for i in 0..6 { let l = (t * 2.0 + i as f32 / 6.0).fract(); orb(&mut mv.glow, [tip[0], tip[1] + l * 0.2, tip[2]], 0.09 * (1.0 - l * 0.6), [1.0, 0.5 - 0.3 * l, 0.1], 1.6 * (1.0 - l)); } }
    }
    fn hud(&self, c: &mut Ctx) { score(c, "MARSHMALLOWS", &[("PERFECT", self.streak.to_string()), ("EATEN", self.eaten.to_string())]); power(c, self.cook / 1.2, "HOLD: INTO THE HEAT   •   LET GO: LIFT IT OUT AND EAT", Some((0.70 / 1.2, 0.95 / 1.2))); }
}

// ================================================================ the telescope
/// Things to spot: name, direction (yaw, pitch), and what you say.
const SIGHTS: [(&str, f32, f32, &str); 5] = [("THE MOON", -0.473, 0.41, "There is a flag up there. And a deck chair."), ("A FLYING SAUCER", 0.62, 0.40, "It waves. You wave back."), ("SPACE STATION NAP-1", -1.05, 0.62, "Everybody on board is asleep."), ("THE BIG SLIPPER", 0.10, 0.72, "An ancient constellation. The ancients were tired too."), ("SATURN", 1.15, 0.27, "It has a ring. It did not even ask for one.")];
#[derive(Default)]
pub struct Scope { yaw: f32, pitch: f32, lock: f32, on: Option<usize> }
fn sight_dir(i: usize, t: f32) -> V3 { let (_, y, p, _) = SIGHTS[i]; let (y, p) = match i { 1 => (y + (t * 0.21).sin() * 0.10, p + (t * 0.53).sin() * 0.03), 2 => (y + (t * 0.05).sin() * 0.2, p), _ => (y, p) }; let c = p.cos(); [y.sin() * c, p.sin(), -y.cos() * c] }
impl Scope {
    fn step(&mut self, x: &mut Cx, dt: f32) {
        self.yaw = clamp(self.yaw + x.pad.look.0 * 0.22 + x.pad.mv.0 * dt * 0.25, -1.7, 1.7); self.pitch = clamp(self.pitch - x.pad.look.1 * 0.22 + x.pad.mv.1 * dt * 0.2, 0.04, 1.2);
        let d = self.cam().dir(); let hit = (0..5).find(|&i| { let s = sight_dir(i, x.t); s[0] * d[0] + s[1] * d[1] + s[2] * d[2] > 0.99935 });
        if hit == self.on { self.lock += dt; } else { self.on = hit; self.lock = 0.0; }
        if let Some(i) = hit { if self.lock > 0.9 && x.book.sights >> i & 1 == 0 { x.book.sights |= 1 << i; x.book.touch(); audio::garage_sfx("coin"); x.say(format!("SPOTTED: {}. {}", SIGHTS[i].0, SIGHTS[i].3), "#9fe3ff", 5.0); if x.book.sights == 31 { x.book.win("STARGAZER"); } } }
    }
    fn cam(&self) -> Cam { let c = Cam { e: [SCOPE[0], 1.45, SCOPE[2]], yaw: self.yaw, pitch: self.pitch, fov: 11.0 }; let d = c.dir(); Cam { e: [c.e[0] + d[0] * 0.8, c.e[1] + d[1] * 0.8, c.e[2] + d[2] * 0.8], ..c } }
    fn draw(&self, parts: &mut Vec<(&'static str, M4)>, active: bool) { parts.push(("tripod", pose(SCOPE, 0.0, 0.0, 0.0))); if !active { parts.push(("scope", pose([SCOPE[0], 1.32, SCOPE[2]], -self.yaw + 0.3, self.pitch.max(0.35), 0.0))); } }
    fn hud(&self, c: &mut Ctx, seen: u32) {
        c.fill_style("#000000"); c.begin_path(); c.rect(0.0, 0.0, 1280.0, 720.0); c.move_to(970.0, 360.0); c.arc(640.0, 360.0, 330.0, 0.0, TAU); c.close_path(); c.fill_evenodd(); c.fill_style(crate::gfx::rad(640.0, 360.0, 250.0, 640.0, 360.0, 332.0).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.85)")); c.begin_path(); c.arc(640.0, 360.0, 332.0, 0.0, TAU); c.fill(); c.stroke_style("rgba(255,255,255,0.22)"); c.line_width(1.5); for (a, b, x, y) in [(640.0, 40.0, 640.0, 330.0), (640.0, 390.0, 640.0, 680.0), (320.0, 360.0, 610.0, 360.0), (670.0, 360.0, 960.0, 360.0)] { c.begin_path(); c.move_to(a, b); c.line_to(x, y); c.stroke(); }
        score(c, "TELESCOPE", &[("SPOTTED", format!("{}/5", seen.count_ones()))]); if let Some(i) = self.on { txt(c, if seen >> i & 1 == 1 { SIGHTS[i].0 } else { "HOLD STILL..." }, 640.0, 112.0, 24.0, true, "#9fe3ff", "center"); }
        for i in 0..5 { let on = seen >> i & 1 == 1; txt(c, if on { SIGHTS[i].0 } else { "?" }, 40.0, 560.0 + i as f32 * 26.0, 14.0, true, if on { "#9fe3ff" } else { "#5a6270" }, "left"); } hint(c, "MOUSE OR WASD: LOOK AROUND THE SKY   •   Q: STOP");
    }
}
/// The things in the sky themselves.
fn draw_sights(mv: &mut Moving, t: f32) {
    let at = |i: usize, d: f32, dx: f32, dy: f32| { let v = sight_dir(i, t); let (_, y, ..) = SIGHTS[i]; [SCOPE[0] + v[0] * d + y.cos() * dx, 1.45 + v[1] * d + dy, SCOPE[2] + v[2] * d + y.sin() * dx] };
    // deck chair and flag on the moon
    let s = mv.o.d.len(); let p = |x: f32, y: f32| at(0, 200.0, x, y); rod(&mut mv.o, p(-1.0, 7.9), p(-1.0, 10.2), 0.07, 4, hx("#ffffff")); mv.o.quad(p(-1.0, 9.2), p(1.0, 9.2), p(1.0, 10.2), p(-1.0, 10.2), hx("#39ff6a")); for (a, b) in [((1.6, 8.0), (3.1, 8.0)), ((1.6, 8.0), (1.1, 9.2)), ((1.8, 8.0), (1.6, 7.4)), ((2.9, 8.0), (3.1, 7.4))] { rod(&mut mv.o, p(a.0, a.1), p(b.0, b.1), 0.08, 4, hx("#ff8a3a")); } stamp(&mut mv.o, s, EMIT, 0.9);
    // saucer
    let q = at(1, 160.0, 0.0, 0.0); let s = mv.o.d.len(); mv.o.sphere(q[0], q[1], q[2], 2.4, 0.42, 2.4, 14, hx("#b8c4d4")); mv.o.sphere(q[0], q[1] + 0.35, q[2], 0.95, 0.75, 0.95, 12, hx("#7de8c8")); stamp(&mut mv.o, s, EMIT, 0.5); for i in 0..8 { let a = i as f32 / 8.0 * TAU + t * 1.6; let k = [[0.2f32, 1.0, 0.6], [1.0, 0.3, 0.8]][i % 2]; orb(&mut mv.glow, [q[0] + a.sin() * 2.2, q[1] - 0.12, q[2] + a.cos() * 2.2], 0.55, k, 1.4); } orb(&mut mv.glow, q, 3.4, [0.3, 1.0, 0.7], 0.22);
    // station
    let c = at(2, 170.0, 0.0, 0.0); let s = mv.o.d.len(); let b = |m: &mut MB, dx: f32, dy: f32, w: f32, h: f32, k: &str| { let (x, y) = (c[0] + dx, c[1] + dy); m.quad([x - w, y - h, c[2]], [x + w, y - h, c[2]], [x + w, y + h, c[2]], [x - w, y + h, c[2]], hx(k)); }; b(&mut mv.o, 0.0, 0.0, 3.6, 0.16, "#aab4c4"); for x in [-3.0f32, -1.7, 1.7, 3.0] { b(&mut mv.o, x, 1.0, 0.5, 0.8, "#3a63c8"); b(&mut mv.o, x, -1.0, 0.5, 0.8, "#3a63c8"); } b(&mut mv.o, 0.0, 0.0, 0.55, 0.75, "#e8ecf2"); b(&mut mv.o, 0.0, 0.2, 0.2, 0.14, "#ffc98a"); stamp(&mut mv.o, s, EMIT, 0.8); if (t * 1.2).fract() < 0.2 { orb(&mut mv.glow, c, 1.2, [1.0, 0.2, 0.2], 1.4); }
    // a slipper made of stars
    const PTS: [(f32, f32); 9] = [(-5.0, 0.0), (-2.5, -1.6), (1.5, -1.7), (5.0, -1.2), (5.6, 0.2), (3.0, 1.2), (0.4, 1.0), (-2.6, 2.6), (-4.8, 2.0)]; for i in 0..9 { let (a, b) = (PTS[i], PTS[(i + 1) % 9]); let (p, q) = (at(3, 190.0, a.0, a.1), at(3, 190.0, b.0, b.1)); orb(&mut mv.glow, p, 0.75, [0.8, 0.9, 1.0], 1.8); for j in 1..12 { let k = j as f32 / 12.0; orb(&mut mv.glow, [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, p[2] + (q[2] - p[2]) * k], 0.12, [0.5, 0.7, 1.0], 0.5); } }
    // saturn
    let q = at(4, 180.0, 0.0, 0.0); let s = mv.o.d.len(); mv.o.sphere(q[0], q[1], q[2], 1.9, 1.75, 1.9, 18, hx("#d9b878")); torus(&mut mv.o, [0.0; 3], 3.0, 0.16, 1, 40, hx("#c8a878")); torus(&mut mv.o, [0.0; 3], 3.6, 0.11, 1, 40, hx("#a88a60")); let from = s + 18 * 18 * 6 * 12; crate::set3d::sets::xf(&mut mv.o, from, &t2(&pose(q, 0.4, 0.35, 0.2), &rx(0.12))); stamp(&mut mv.o, s, EMIT, 0.5);
}

// ================================================================ fireworks
struct Spark { p: V3, v: V3, c: V3, t: f32, life: f32, drag: f32, r: f32 }
#[derive(Default)]
pub struct Rockets { up: Vec<(V3, V3, f32, u32)>, sparks: Vec<Spark>, flash: Vec<(V3, V3, f32)>, pub fired: u32, cool: f32, queue: Vec<f32> }
impl Rockets {
    pub fn light(&mut self, x: &mut Cx) {
        if self.cool > 0.0 { return; } self.cool = 0.5; self.fired += 1; self.queue.push(0.9); audio::garage_sfx("fuse");
        if self.fired % 10 == 0 { for i in 0..14 { self.queue.push(1.4 + i as f32 * 0.28); } x.book.win("GRAND FINALE"); x.say("GRAND FINALE! The neighbours are on the phone.", "#ffd34d", 4.0); } else if self.fired == 1 { x.say("Fuse lit. Look up!", "#ffe6a0", 2.5); }
    }
    pub fn step(&mut self, dt: f32) {
        self.cool = (self.cool - dt).max(0.0); let mut go = 0; self.queue.retain_mut(|q| { *q -= dt; if *q <= 0.0 { go += 1; false } else { true } });
        for _ in 0..go { audio::garage_sfx("rocket"); self.up.push(([ROCKETS[0] + (rnd() - 0.5) * 0.6, 0.8, ROCKETS[2]], [(rnd() - 0.62) * 7.0, 17.0 + rnd() * 5.0, -9.0 - rnd() * 7.0], 0.0, (rnd() * 7.0) as u32)); }
        let mut pop = vec![]; self.up.retain_mut(|(p, v, t, k)| { *t += dt; v[1] -= 7.0 * dt; for i in 0..3 { p[i] += v[i] * dt; } self.sparks.push(Spark { p: *p, v: [(rnd() - 0.5) * 0.6, -1.0, (rnd() - 0.5) * 0.6], c: [1.0, 0.6, 0.25], t: 0.0, life: 0.5, drag: 1.0, r: 0.16 }); if v[1] < 3.0 { pop.push((*p, *k)); false } else { true } });
        for (p, k) in pop { self.burst(p, k); }
        for s in &mut self.sparks { s.t += dt; let k = (-s.drag * dt).exp(); for i in 0..3 { s.v[i] *= k; s.p[i] += s.v[i] * dt; } s.v[1] -= 2.6 * dt; } self.sparks.retain(|s| s.t < s.life); if self.sparks.len() > 1400 { let n = self.sparks.len() - 1400; self.sparks.drain(..n); } for f in &mut self.flash { f.2 -= dt * 2.2; } self.flash.retain(|f| f.2 > 0.0);
    }
    fn burst(&mut self, p: V3, kind: u32) {
        audio::garage_sfx("boom"); const COL: [V3; 6] = [[1.0, 0.25, 0.2], [0.3, 0.6, 1.0], [1.0, 0.8, 0.25], [0.35, 1.0, 0.45], [1.0, 0.35, 0.9], [0.95, 0.95, 1.0]]; let c = COL[(rnd() * 6.0) as usize % 6]; let d = COL[(rnd() * 6.0) as usize % 6]; self.flash.push((p, c, 1.0));
        let n = if kind == 3 { 110 } else { 90 }; let sp = 15.0 + rnd() * 6.0;
        for i in 0..n { let f = i as f32; let y = 1.0 - 2.0 * (f + 0.5) / n as f32; let r = (1.0 - y * y).sqrt(); let a = f * 2.399; let dir = [a.cos() * r, y, a.sin() * r];
            let (v, life, drag, cc) = match kind { 1 => { let a = f / n as f32 * TAU; ([a.cos() * sp, a.sin() * sp * 0.25, a.sin() * sp], 1.7, 1.1, c) } // ring
                2 => ([dir[0] * sp * 0.7, dir[1] * sp * 0.7 + 2.0, dir[2] * sp * 0.7], 3.0, 0.9, [1.0, 0.72, 0.3]), // willow
                3 => { let a = f / n as f32 * TAU; let (hx_, hy) = (16.0 * a.sin().powi(3), 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()); ([hx_ * 0.95, hy * 0.95, 0.0], 2.1, 1.25, [1.0, 0.25, 0.45]) } // heart
                4 => { let k = if i % 2 == 0 { 1.0 } else { 0.5 }; ([dir[0] * sp * k, dir[1] * sp * k, dir[2] * sp * k], 1.8, 1.2, if i % 2 == 0 { c } else { d }) } // two shells
                5 => { let a = (i % 6) as f32 / 6.0 * TAU; let l = 0.3 + (i / 6) as f32 / 15.0; ([a.cos() * sp * l, a.sin() * sp * l, (rnd() - 0.5) * 1.0], 2.0, 1.1, c) } // star
                _ => ([dir[0] * sp, dir[1] * sp, dir[2] * sp], 1.7, 1.15, c) };
            let k = 0.92 + rnd() * 0.16; self.sparks.push(Spark { p, v: [v[0] * k, v[1] * k, v[2] * k], c: cc, t: 0.0, life: life * (0.8 + rnd() * 0.4), drag, r: 0.46 }); }
    }
    pub fn draw(&self, mv: &mut Moving, t: f32) {
        for s in &self.sparks { let k = 1.0 - s.t / s.life; let tw = if k < 0.4 { 0.5 + 0.5 * (t * 40.0 + s.p[0] * 9.0).sin() } else { 1.0 }; orb(&mut mv.glow, s.p, s.r * (0.5 + 0.7 * k), s.c, 2.4 * k * tw); if s.t < 0.9 && s.r > 0.2 { for (b, w) in [(0.035f32, 0.7f32), (0.07, 0.5), (0.11, 0.35)] { orb(&mut mv.glow, [s.p[0] - s.v[0] * b, s.p[1] - s.v[1] * b, s.p[2] - s.v[2] * b], s.r * w, s.c, 1.3 * k * w); } } }
        for (p, c, k) in &self.flash { orb(&mut mv.glow, *p, 16.0 * (1.3 - k), *c, 0.8 * k); mv.lamps.push(Lamp { p: [p[0] * 0.6, 9.0, p[2] * 0.55 - 4.0], r: 30.0, c: *c, k: 5.0 * k, fx: Fx::Steady, ph: 0.0 }); }
        for (i, q) in self.queue.iter().enumerate().take(1) { orb(&mut mv.glow, [ROCKETS[0] - 0.35 + i as f32 * 0.14, 0.72, ROCKETS[2]], 0.25, [1.0, 0.8, 0.4], 1.6 * (0.6 + 0.4 * (q * 60.0).sin())); }
    }
}

// ================================================================ the beat machine
pub struct Mixer { pub beat: Beat, cur: (f32, f32), age: f32, preset: usize, pub on: bool, clicks: u32 }
impl Default for Mixer { fn default() -> Self { Mixer { beat: PRESETS(0), cur: (640.0, 360.0), age: 0.0, preset: 0, on: false, clicks: 0 } } }
#[allow(non_snake_case)]
fn PRESETS(i: usize) -> Beat {
    let rows: ([&str; 7], f32) = match i % 4 { 0 => (["1...1...1...1...", "....1.......1...", "............1...", "..1...1...1...1.", "1..1..2...1..3..", "1.......2.......", "................"], 104.0), 1 => (["1......1..1.....", "....1.......1..1", "................", "1.1.1.1.1.1.1.12", "1.....1...2.....", "1...............", "....1..3..2.5..."], 84.0), 2 => (["1..1..1...1..1..", "....1.......1...", "....1.......1...", "1111111111111112", "1..1..1.2.2.3...", "................", "1.3.5.6.5.3.2.3."], 138.0), _ => (["................"; 7], 96.0) };
    let mut b = Beat { bpm: rows.1, ..Default::default() }; for (r, s) in rows.0.iter().enumerate() { for (k, ch) in s.bytes().enumerate().take(16) { b.on[r][k] = if ch == b'.' { 0 } else { ch - b'0' }; } } b
}
const GRID: (f32, f32, f32, f32) = (322.0, 196.0, 50.0, 48.0); const NOTES: [u8; 7] = [1, 1, 1, 2, 3, 3, 6]; const TCOL: [&str; 7] = ["#ff5b4a", "#ff9a3a", "#ffd34d", "#5dff7a", "#4db6ff", "#b06bff", "#ff4bd6"];
impl Mixer {
    pub fn code(&self) -> String { let mut s = format!("{:.0}:", self.beat.bpm); for r in self.beat.on { for v in r { s.push((b'0' + v) as char); } } s }
    pub fn load(&mut self, s: &str) { if let Some((b, r)) = s.split_once(':') { let r = r.as_bytes(); if r.len() == 112 && r.iter().all(|c| (b'0'..=b'6').contains(c)) { self.beat.bpm = clamp(b.parse().unwrap_or(96.0), 60.0, 170.0); for i in 0..112 { self.beat.on[i / 16][i % 16] = (r[i] - b'0').min(NOTES[i / 16]); } } } }
    fn buttons() -> [(f32, f32, &'static str); 5] { [(322.0, 150.0, "SLOWER"), (478.0, 150.0, "FASTER"), (634.0, 170.0, "NEXT PRESET"), (810.0, 130.0, "CLEAR"), (946.0, 180.0, "KEEP PLAYING")] }
    /// Returns true when you leave with the beat still playing.
    fn step(&mut self, x: &mut Cx, dt: f32) -> bool {
        self.age += dt; self.cur.0 = clamp(self.cur.0 + x.pad.look.0 * 560.0, 200.0, 1150.0); self.cur.1 = clamp(self.cur.1 + x.pad.look.1 * 560.0, 130.0, 620.0); if x.pad.step != (0, 0) { self.cur.0 = clamp(((self.cur.0 - GRID.0) / GRID.2).floor() * GRID.2 + GRID.0 + GRID.2 / 2.0 + x.pad.step.0 as f32 * GRID.2, GRID.0 + 5.0, GRID.0 + GRID.2 * 16.0 - 5.0); self.cur.1 = clamp(((self.cur.1 - GRID.1) / GRID.3).floor() * GRID.3 + GRID.1 + GRID.3 / 2.0 - x.pad.step.1 as f32 * GRID.3, GRID.1 + 5.0, 585.0); }
        let filled = self.beat.on.iter().flatten().filter(|v| **v > 0).count(); if self.on && self.clicks >= 4 && filled >= 8 && self.age > 8.0 { x.book.win("RESIDENT DJ"); }
        if !x.pad.click { return false; }
        let (gx, gy) = ((self.cur.0 - GRID.0) / GRID.2, (self.cur.1 - GRID.1) / GRID.3);
        if (0.0..16.0).contains(&gx) && (0.0..7.0).contains(&gy) { let (r, k) = (gy as usize, gx as usize); let v = &mut self.beat.on[r][k]; *v = if *v >= NOTES[r] { 0 } else { *v + 1 }; self.clicks += 1; if self.clicks == 1 { self.age = 0.0; } audio::garage_sfx("click"); }
        else if (548.0..=592.0).contains(&self.cur.1) { for (i, (bx, w, _)) in Mixer::buttons().into_iter().enumerate() { if self.cur.0 >= bx && self.cur.0 <= bx + w { audio::garage_sfx("click"); match i { 0 => self.beat.bpm = (self.beat.bpm - 6.0).max(60.0), 1 => self.beat.bpm = (self.beat.bpm + 6.0).min(170.0), 2 => { self.preset = (self.preset + 1) % 3; self.beat = PRESETS(self.preset); } 3 => self.beat.on = [[0; 16]; 7], _ => return true } } } }
        audio::garage_beat(self.beat); x.book.beat = self.code(); x.book.touch(); false
    }
    fn hud(&self, c: &mut Ctx) {
        c.fill_style("rgba(5,6,12,0.74)"); c.fill_rect(0.0, 0.0, 1280.0, 720.0); plate(c, 170.0, 84.0, 990.0, 540.0); txt(c, "THE BEAT MACHINE", 200.0, 134.0, 30.0, true, "#39ff6a", "left"); txt(c, &format!("{:.0} BPM", self.beat.bpm), 1130.0, 134.0, 26.0, true, "#ffd34d", "right");
        let pos = audio::garage_pos().0; let now = if self.on { pos.rem_euclid(16.0) as usize } else { 99 }; let (x0, y0, w, h) = GRID;
        for r in 0..7 { txt(c, TRACKS[r], x0 - 18.0, y0 + r as f32 * h + 31.0, 18.0, true, TCOL[r], "right");
            for k in 0..16 { let v = self.beat.on[r][k]; let (x, y) = (x0 + k as f32 * w + 3.0, y0 + r as f32 * h + 3.0); let hot = k == now; c.begin_path(); c.round_rect(x, y, w - 6.0, h - 6.0, 7.0); if v > 0 { c.fill_style(TCOL[r]); c.global_alpha(if hot { 1.0 } else { 0.78 }); } else { c.fill_style(if hot { "#4a5064" } else if k / 4 % 2 == 0 { "#232735" } else { "#1a1d29" }); } c.fill(); c.global_alpha(1.0);
                if v > 0 && hot { c.stroke_style("#ffffff"); c.line_width(3.0); c.stroke(); } if v > 0 && NOTES[r] > 1 { for j in 0..v { c.fill_style("rgba(8,9,16,0.75)"); c.fill_rect(x + 6.0, y + h - 14.0 - j as f32 * 5.5, w - 18.0, 3.5); } } } }
        for (bx, bw, l) in Mixer::buttons() { let on = self.cur.0 >= bx && self.cur.0 <= bx + bw && (548.0..=592.0).contains(&self.cur.1); c.begin_path(); c.round_rect(bx, 548.0, bw, 44.0, 10.0); c.fill_style(if on { "#39ff6a" } else { "#2a2f3f" }); c.fill(); Garage::txt(c, l, bx + bw / 2.0, 576.0, "17px Bungee", if on { "#08110b" } else { "#dfe5ee" }, "center", false); }
        c.fill_style("#ffffff"); c.stroke_style("#08090f"); c.line_width(2.5); c.begin_path(); let (x, y) = self.cur; for (i, (a, b)) in [(0.0, 0.0), (0.0, 24.0), (6.0, 18.5), (11.0, 28.0), (15.0, 26.0), (10.5, 16.8), (18.0, 16.0)].into_iter().enumerate() { if i == 0 { c.move_to(x + a, y + b) } else { c.line_to(x + a, y + b) } } c.close_path(); c.fill(); c.stroke();
        hint(c, "MOUSE OR ARROWS: MOVE   •   CLICK: ADD A NOTE (AGAIN: NEXT NOTE, THEN OFF)   •   Q: STOP");
    }
}

// ================================================================ everything together
#[derive(Default)]
pub struct Fun { pub act: Act, pub pool: Pool, pub darts: Darts, pub hoops: Hoops, pub bag: Bag, pub mallow: Mallow, pub scope: Scope, pub rockets: Rockets, pub mixer: Mixer, pub drive: Drive, pub arcade: Arcade, pub pals: Pals, pub book: Book, from: Option<Cam>, blend: f32, view: Option<Cam>, banner: Option<(usize, f32)>, pub dancing: f32, dog_in: bool }
/// What the garage should do after a step.
#[derive(Default)]
pub struct Told { pub say: Vec<(String, &'static str, f32)>, pub open_door: bool, pub station: Option<usize>, pub stand: Option<(f32, f32, f32)> }
impl Fun {
    pub fn load() -> Fun { let mut f = Fun { book: Book::load(), ..Default::default() }; let b = f.book.beat.clone(); f.mixer.load(&b); f }
    pub fn busy(&self) -> bool { self.act != Act::None }
    /// Begin something. Returns true if it took over the controls.
    pub fn start(&mut self, act: &str, told: &mut Told, t: f32) -> bool {
        let pad = Pad::default(); let mut book = std::mem::take(&mut self.book); let mut x = Cx { t, pad: &pad, book: &mut book, out: vec![], drunk: 0.0 };
        let a = match act {
            "pool" => Act::Pool, "darts" => { self.darts = Darts::default(); Act::Darts } "hoops" => { self.hoops.streak = 0; Act::Hoops } "bag" => { self.bag.begin(); Act::Bag } "beat" => { audio::garage_beat(self.mixer.beat); told.station = Some(4); self.mixer.on = true; self.mixer.age = 0.0; self.mixer.clicks = 0; Act::Beat }
            "car" => { if !self.drive.off { self.drive.off = true; audio::garage_sfx("cloth"); x.say("Under the cover: the good car. She's all yours.", "#ffd34d", 4.0); Act::None } else { self.drive.enter_car(); told.open_door = true; self.drive.lights = true; let (d, c) = (self.pals.dog.p, self.drive.car.p); self.dog_in = (d[0] - c[0]).hypot(d[2] - c[2]) < 6.0; if self.dog_in { audio::garage_sfx("bark"); x.say("Veto called shotgun.", "#ffb8d0", 3.0); } Act::Car } }
            "rc" => { self.drive.enter_rc(&mut x); told.open_door = true; x.say("Twelve cans are hidden round the garage and the drive. Flatten them all!", "#ffe6a0", 4.5); Act::Rc } "scope" => { self.scope.yaw = -0.2; self.scope.pitch = 0.35; Act::Scope } "mallow" => { self.mallow = Mallow { streak: self.mallow.streak, eaten: self.mallow.eaten, ..Default::default() }; Act::Mallow }
            "road" => { self.arcade.road.begin(); Act::Road } "bricks" => { self.arcade.bricks.begin(); Act::Bricks } "board" => Act::Board, "rockets" => { self.rockets.light(&mut x); Act::None } "trophies" => { let n = x.book.count(); x.say(if n == 0 { "Empty shelves. The to-do list is on the whiteboard by the pool cues.".into() } else { format!("{n} of 15 trophies, {} of 10 golden lighters.", x.book.lighters.count_ones()) }, "#ffd34d", 4.0); Act::None }
            "dog" => { self.pals.dog.pet(&mut x); Act::None } "toy" => { self.pals.dog.pick_up(&mut x); Act::None } "dance" => { self.dancing = 6.0; audio::garage_sfx("cheer"); x.say(["The robot. Flawless.", "The filibuster shuffle.", "You dance like nobody is on the record.", "The running mate."][(rnd() * 4.0) as usize % 4], "#ff9fe6", 3.0); Act::None } _ => Act::None };
        told.say.append(&mut x.out); self.book = book; if a != Act::None { self.from = self.view; self.blend = 0.0; self.act = a; audio::garage_sfx("click"); } a != Act::None
    }
    pub fn stop(&mut self, told: &mut Told) {
        let was = self.act; if was == Act::None { return; } self.from = self.view; self.blend = 0.0; self.act = Act::None; match was { Act::Pool => self.pool.leave(), Act::Car => { self.drive.leave(); let c = &self.drive.car; let f = c.fwd(); let s = if c.p[2] > -room::RD && c.p[0] > 1.0 { -1.0 } else { 1.0 }; told.stand = Some((c.p[0] - f.1 * 1.45 * s, c.p[2] + f.0 * 1.45 * s, c.yaw)); } Act::Rc => self.drive.leave(), Act::Road => self.arcade.road.end(&mut self.book), Act::Bricks => self.arcade.bricks.end(&mut self.book), Act::Hoops => { self.hoops.pull = 0.0; } _ => {} } self.book.flush();
    }
    /// Everything that goes on, whether or not you take part. `you` = where you are, `walls` = what is solid.
    pub fn step(&mut self, pad: &Pad, you: &Cam, walls: &[Collider], mood: usize, door: f32, drunk: f32, t: f32, dt: f32) -> Told {
        let mut told = Told::default(); let mut book = std::mem::take(&mut self.book); let a = self.act; let mut leave = false;
        { let mut x = Cx { t, pad, book: &mut book, out: vec![], drunk };
            self.drive.idle(walls, dt); self.rockets.step(dt); self.bag.swing(dt); self.dancing = (self.dancing - dt).max(0.0); self.pool.step(&mut x, dt, a == Act::Pool);
            match a {
                Act::Darts => self.darts.step(&mut x, dt), Act::Hoops => self.hoops.step(&mut x, dt), Act::Bag => self.bag.step(&mut x, dt), Act::Mallow => self.mallow.step(&mut x, dt), Act::Scope => self.scope.step(&mut x, dt), Act::Beat => leave = self.mixer.step(&mut x, dt), Act::Car => self.drive.step_car(&mut x, walls, dt), Act::Rc => self.drive.step_rc(&mut x, walls, dt), Act::Road => leave = self.arcade.road.step(&mut x, dt), Act::Bricks => leave = self.arcade.bricks.step(&mut x, dt), Act::Board => leave = pad.click, Act::None | Act::Pool => {}
            }
            if a != Act::Road { self.arcade.road.idle(dt); } if a != Act::Bricks { self.arcade.bricks.idle(dt); }
            let c = self.drive.car; let (s, k) = c.yaw.sin_cos(); self.pals.dog.seat = (a == Act::Car && self.dog_in).then(|| ([c.p[0] + k * 0.38 - s * 0.42, 0.42, c.p[2] + s * 0.38 + k * 0.42], c.yaw));
            let rc = (a == Act::Rc).then_some(self.drive.rc.p); self.pals.step(&mut x, you, walls, mood, door, rc, self.dancing > 0.0, dt);
            if a == Act::None { for i in 0..10 { let p = room::LIGHTERS[i]; if x.book.lighters >> i & 1 == 0 && (p[0] - you.e[0]).powi(2) + (p[2] - you.e[2]).powi(2) < 1.1 { let d = you.dir(); let v = [p[0] - you.e[0], p[1] + 0.05 - you.e[1], p[2] - you.e[2]]; let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); if (v[0] * d[0] + v[1] * d[1] + v[2] * d[2]) / l > 0.93 { x.book.lighters |= 1 << i; x.book.touch(); let n = x.book.lighters.count_ones(); audio::garage_sfx("coin"); x.say(format!("GOLDEN LIGHTER! {n} of 10."), "#ffce3a", 4.0); if n == 10 { x.book.win("LIGHTER THIEF"); } } } } }
            told.say.append(&mut x.out); }
        told.open_door |= self.pals.knock; self.book = book; self.book.tick(dt); if self.banner.is_none() { if !self.book.fresh.is_empty() { let i = self.book.fresh.remove(0); audio::garage_sfx("trophy"); self.banner = Some((i, 0.0)); } } else if let Some(b) = &mut self.banner { b.1 += dt; if b.1 > 4.6 { self.banner = None; } }
        if leave { self.stop(&mut told); } self.blend = (self.blend + dt / 0.55).min(1.0); told
    }
    /// The camera for this frame, easing between you and whatever you are doing.
    pub fn cam(&mut self, you: Cam, t: f32) -> Cam {
        let to = match self.act { Act::None => you, Act::Pool => self.pool.cam(), Act::Darts => self.darts.cam(), Act::Hoops => self.hoops.cam(), Act::Bag => self.bag.cam(t), Act::Mallow => self.mallow.cam(), Act::Scope => self.scope.cam(), Act::Car => self.drive.cam_car(), Act::Rc => self.drive.cam_rc(), Act::Road => Cam { e: [room::CABS[1], 1.41, 6.76], yaw: PI, pitch: -0.035, fov: 46.0 }, Act::Bricks => Cam { e: [room::CABS[2], 1.41, 6.76], yaw: PI, pitch: -0.035, fov: 46.0 },
            Act::Beat => Cam { e: [0.0, 1.75, 6.0], yaw: PI, pitch: -0.42, fov: 62.0 }, Act::Board => { let (p, ..) = room::BOARD; Cam { e: [p[0] + 1.12, p[1], p[2]], yaw: -PI / 2.0, pitch: 0.0, fov: 60.0 } } };
        // pool changes between two views: glide
        let to = if self.act == Act::Pool { let k = 0.14; self.view.map(|v| if self.blend >= 1.0 { v.mix(&to, k) } else { to }).unwrap_or(to) } else { to };
        let v = match self.from { Some(f) if self.blend < 1.0 => { let k = self.blend; f.mix(&to, k * k * (3.0 - 2.0 * k)) } _ => to }; self.view = Some(v); v
    }
    pub fn draw(&self, mv: &mut Moving, pics: &mut super::Pics, parts: &mut Vec<(&'static str, M4)>, e: V3, t: f32, mood: usize) {
        let a = self.act; self.pool.draw(mv, parts, a == Act::Pool); self.darts.draw(parts, a == Act::Darts); self.hoops.draw(mv, parts, a == Act::Hoops, t); self.bag.draw(mv, parts, a == Act::Bag, t); if a == Act::Mallow { self.mallow.draw(mv, parts, t); } self.scope.draw(parts, a == Act::Scope);
        let mut l = |p: V3, r: f32, c: V3, k: f32| mv.lamps.push(Lamp { p, r, c, k, fx: Fx::Steady, ph: 0.0 }); match a { Act::Darts => l([DART[0], 2.45, 6.95], 3.4, [1.0, 0.93, 0.8], 2.6), Act::Hoops => { l([HOOP[0] - 2.6, 4.6, -12.4], 9.0, [1.0, 0.95, 0.88], 3.2); l([HOOP[0] + 2.6, 4.6, -12.4], 9.0, [0.85, 0.92, 1.0], 2.6); } Act::Bag => l([BAG[0] - 0.8, 3.1, BAG[2] - 1.3], 4.5, [1.0, 0.92, 0.82], 2.4), _ => {} } if a == Act::Car { let c = &self.drive.car; parts.push(("driver", pose([c.p[0], c.p[1], c.p[2]], -c.yaw, 0.0, 0.0))); } draw_sights(mv, t); self.rockets.draw(mv, t); self.drive.draw(mv, parts, t); self.pals.draw(mv, pics, parts, e, t, mood);
        // decks: the records turn, the pads light up with the beat
        let rate = audio::garage_pos(); for x in [-0.88f32, 0.88] { parts.push(("dial", pose([x, 0.985, 7.02], -t * if rate.1 > 0.0 { 3.4 } else { 0.0 }, 0.0, 0.0))); } let s = mv.o.d.len(); let st = rate.0.rem_euclid(16.0) as usize;
        for i in 0..16 { let (x, z) = (-0.36 + (i % 4) as f32 * 0.09, 6.80 + (i / 4) as f32 * 0.09); let on = rate.1 > 0.0 && (i + (rate.0 as usize / 16) * 5) % 16 == st || (i * 7 + st) % 11 == 0 && rate.1 > 0.0; let k = hx(TCOL[i % 7]); let d = if on { 1.0 } else { 0.18 }; mv.o.b(x, 1.0, z, x + 0.075, 1.012, z + 0.075, [k[0] * d, k[1] * d, k[2] * d, 1.0]); } stamp(&mut mv.o, s, EMIT, 1.8);
        let s = mv.o.d.len(); for i in 0..6 { let x = 0.08 + i as f32 * 0.055; let h = if rate.1 > 0.0 { 0.3 + 0.7 * ((t * 5.0 + i as f32 * 1.7).sin() * 0.5 + 0.5) } else { 0.1 }; mv.o.b(x, 1.001, 7.26 - 0.18 * h, x + 0.035, 1.006, 7.26, hx("#39ff6a")); mv.o.b(x + 0.005, 1.0, 6.80 + 0.12 * ((i * 5) % 7) as f32 / 7.0, x + 0.03, 1.02, 6.83 + 0.12 * ((i * 5) % 7) as f32 / 7.0, hx("#c8ccd4")); } stamp(&mut mv.o, s, EMIT, 0.8);
        // golden lighters still hidden, and trophies won
        for i in 0..10 { if self.book.lighters >> i & 1 == 0 { let p = room::LIGHTERS[i]; parts.push(("lighter", pose([p[0], p[1] + 0.012 + 0.01 * (t * 2.0 + i as f32).sin().abs(), p[2]], t * 1.1 + i as f32, 0.0, 0.0))); let tw = (t * 1.4 + i as f32 * 1.3).sin(); if tw > 0.55 { orb(&mut mv.glow, [p[0], p[1] + 0.09, p[2]], 0.16, [1.0, 0.8, 0.3], (tw - 0.55) * 3.2); } } else { parts.push(("lighter", pose([9.62, 0.972, 3.18 + i as f32 * 0.137], 1.2, 0.0, 0.0))); } }
        for i in 0..15 { if self.book.has(i) { let (row, k) = (i / 8, i % 8); parts.push(("cup", pose([9.72, [1.582f32, 0.352][row], 3.2 + k as f32 * 0.172], -PI / 2.0 + 0.2, 0.0, 0.0))); } }
    }
    pub fn hud(&mut self, c: &mut Ctx, t: f32) {
        let b = |k: &str| self.book.best(k);
        match self.act { Act::Pool => self.pool.hud(c, b("pool")), Act::Darts => self.darts.hud(c, b("darts")), Act::Hoops => self.hoops.hud(c, b("hoops")), Act::Bag => self.bag.hud(c, b("bag")), Act::Mallow => self.mallow.hud(c), Act::Scope => self.scope.hud(c, self.book.sights), Act::Beat => self.mixer.hud(c), Act::Car => self.drive.hud(c, false, 0.0), Act::Rc => self.drive.hud(c, true, b("cans")), Act::Road => hint(c, "A / D: CHANGE LANE   •   CLICK: HORN (CLEARS THE LANE)   •   Q: STOP"), Act::Bricks => hint(c, "MOUSE OR A / D: MOVE THE GAVEL   •   CLICK: SERVE   •   Q: STOP"), Act::Board => hint(c, "CLICK OR Q: STEP BACK"), Act::None => {} }
        if let Some((i, a)) = self.banner { // a trophy!
            let k = clamp((a * 3.0).min((4.6 - a) * 3.0), 0.0, 1.0); let e = 1.0 - (1.0 - k).powi(3); let y = 96.0 - 150.0 * (1.0 - e); c.global_alpha(k); c.fill_style(crate::gfx::lin(400.0, 0.0, 880.0, 0.0).stop(0.0, "rgba(120,80,10,0.0)").stop(0.2, "rgba(74,48,8,0.94)").stop(0.8, "rgba(74,48,8,0.94)").stop(1.0, "rgba(120,80,10,0.0)")); c.fill_rect(330.0, y, 620.0, 74.0); c.fill_style("#ffd34d"); c.fill_rect(400.0, y, 480.0, 2.0); c.fill_rect(400.0, y + 72.0, 480.0, 2.0);
            txt(c, "TROPHY FOR THE CABINET", 640.0, y + 24.0, 14.0, true, "#ffd34d", "center"); txt(c, super::book::GOALS[i].0, 640.0, y + 58.0, 32.0, true, "#ffffff", "center"); c.global_alpha(1.0); }
        let _ = (t, PLAIN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    const YOU: Cam = Cam { e: [0.0, 1.65, 5.0], yaw: 0.0, pitch: 0.0, fov: 70.0 };
    fn go(f: &mut Fun, pad: Pad, secs: f32) { let w = room::colliders(); for i in 0..(secs / DT).round() as i32 { let mut p = pad.clone(); if i > 0 { p.click = false; p.step = (0, 0); } f.step(&p, &YOU, &w, 0, 1.0, 0.0, 0.0, DT); } }
    fn new() -> Fun { crate::game::TEST_MODE.store(true, std::sync::atomic::Ordering::Relaxed); crate::gfx::seed_rng(12); Fun::load() }
    #[test]
    fn a_throw_in_the_green_goes_in() {
        for side in [-3.0f32, -1.4, 0.0, 1.4, 3.0] { let mut f = new(); f.start("hoops", &mut Told::default(), 0.0); f.hoops.side = side; let want = (f.hoops.ideal() - 5.0) / 4.6; assert!(want > 0.15 && want < 0.85, "side {side}: {want}"); while f.hoops.pull < want { go(&mut f, Pad { held: true, ..Default::default() }, DT); } go(&mut f, Pad::default(), 2.0); assert_eq!(f.hoops.made, 1, "missed from {side}"); }
    }
    #[test]
    fn the_dart_board_counts_right() {
        let n = |x: f32, y: f32| dart_points(x, y).0; assert_eq!((n(0.0, 0.0), n(0.0, 0.016), n(0.0, 0.139), n(0.0, 0.224), n(0.0, 0.18), n(0.0, 0.3)), (50, 25, 60, 40, 20, 0)); assert_eq!((n(0.18, 0.0), n(0.0, -0.18), n(-0.18, 0.0)), (6, 3, 11));
        let mut f = new(); f.start("darts", &mut Told::default(), 0.0); for _ in 0..9 { go(&mut f, Pad { held: true, ..Default::default() }, 0.9); go(&mut f, Pad::default(), 2.2); } assert!(f.book.best("darts") > 20.0);
    }
    #[test]
    fn hitting_the_bag_scores_and_timing_pays() { let mut f = new(); f.start("bag", &mut Told::default(), 0.0); go(&mut f, Pad::default(), 3.1); let mut n = 0; while f.bag.time > 0.0 { let hit = f.bag.a.0 < 0.3 && f.bag.v.0 < -0.3; if hit { go(&mut f, Pad { held: true, click: true, ..Default::default() }, DT); go(&mut f, Pad::default(), DT * 3.0); n += 1; } else { let p = if n == 0 { Pad { held: true, click: true, ..Default::default() } } else { Pad::default() }; n += (n == 0) as i32; go(&mut f, p, DT); } } assert!(f.bag.score > 400.0, "{} from {n} hits", f.bag.score); assert!(f.book.best("bag") > 0.0); }
    #[test]
    fn a_beat_survives_saving() { let mut m = Mixer::default(); m.beat.on[6][3] = 5; m.beat.bpm = 126.0; let s = m.code(); let mut k = Mixer { beat: PRESETS(3), ..Default::default() }; k.load(&s); assert_eq!(k.code(), s); k.load("90:nonsense"); assert_eq!(k.code(), s); }
    #[test]
    fn the_car_drives_out_and_spins() {
        let mut f = new(); let mut t = Told::default(); assert!(!f.start("car", &mut t, 0.0)); go(&mut f, Pad::default(), 2.0); assert!(f.start("car", &mut t, 0.0) && t.open_door); go(&mut f, Pad { mv: (0.0, 1.0), ..Default::default() }, 2.6); assert!(f.drive.car.p[2] < -16.0, "{:?}", f.drive.car.p);
        for _ in 0..12 { go(&mut f, Pad { mv: (1.0, 1.0), brake: true, ..Default::default() }, 0.5); go(&mut f, Pad { mv: (1.0, 1.0), ..Default::default() }, 0.4); } assert!(f.book.has(7), "no donut"); let c = f.drive.car.p; assert!(c[0].abs() < 35.0 && c[2] < -8.0 && c[2] > -29.0, "{c:?}"); f.stop(&mut t); assert!(t.stand.is_some() && !f.busy());
    }
    #[test]
    fn the_truck_flattens_cans() { let mut f = new(); f.start("rc", &mut Told::default(), 0.0); f.drive.rc = super::super::drive::Wheels::at(-4.4, 3.2, 0.0); go(&mut f, Pad { mv: (0.0, 1.0), ..Default::default() }, 1.4); assert_eq!(f.drive.cans_left(), 11); }
    #[test]
    fn marshmallows_go_golden() { let mut f = new(); f.start("mallow", &mut Told::default(), 0.0); while f.mallow.cook < 0.8 { go(&mut f, Pad { held: true, ..Default::default() }, DT); } go(&mut f, Pad::default(), 2.0); assert_eq!((f.mallow.eaten, f.mallow.streak), (1, 1)); }
    #[test]
    fn ten_rockets_make_a_finale() { let mut f = new(); for _ in 0..10 { f.start("rockets", &mut Told::default(), 0.0); go(&mut f, Pad::default(), 0.7); } assert!(f.book.has(11)); go(&mut f, Pad::default(), 12.0); assert!(f.rockets.sparks.is_empty() && f.rockets.up.is_empty()); }
    #[test]
    fn the_sky_can_be_ticked_off() { let mut f = new(); f.start("scope", &mut Told::default(), 0.0); for i in 0..5 { let d = sight_dir(i, 0.0); f.scope.yaw = d[0].atan2(-d[2]); f.scope.pitch = d[1].asin(); go(&mut f, Pad::default(), 1.2); } assert_eq!(f.book.sights, 31); assert!(f.book.has(12)); }
}
