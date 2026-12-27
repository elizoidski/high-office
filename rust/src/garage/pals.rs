// HIGH OFFICE — THE GARAGE: company. Veto the beagle (naps, wanders, wants the ball, chases the monster truck), and the
// guests who drop by: they walk in off the street, find somewhere to stand, chat, and dance when the party lights are on.
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

use super::engine::{hx, M4, WHITE};
use super::fun::{clamp, wrap, Cam, Cx};
use super::room::{self, blob, orb, pose};
use super::world::Collider;
use super::Pics;
use crate::audio;
use crate::gfx::{rnd, Ctx};
use crate::roster::{self, DrawOpts};
use crate::set3d::sets::{at, rx, rz, ry, t2};
use crate::set3d::{Moving, V3};

// ================================================================ finding a way round the furniture
/// Places to walk between, and which ones connect. 0 is out on the street.
const NODE: [(f32, f32); 19] = [(-1.0, -18.4), (-1.2, -9.6), (-1.4, -5.2), (-4.6, -3.2), (-5.2, -0.6), (-3.7, 2.0), (-3.6, 4.9), (-1.2, 4.5), (1.2, 4.7), (0.0, 5.7), (3.7, 4.7), (4.9, 2.1), (6.4, 0.4), (6.4, -1.7), (-7.2, -4.6), (-6.4, 4.75), (0.0, -1.35), (-5.8, -11.1), (2.2, -11.2)];
const LINK: [(usize, usize); 21] = [(0, 1), (1, 2), (1, 17), (1, 18), (2, 3), (3, 4), (3, 14), (4, 5), (5, 6), (6, 7), (7, 8), (7, 9), (8, 9), (8, 10), (10, 11), (11, 12), (12, 13), (4, 16), (16, 12), (6, 15), (17, 18)];
fn near(x: f32, z: f32) -> usize { (0..NODE.len()).min_by(|&a, &b| ((NODE[a].0 - x).hypot(NODE[a].1 - z)).total_cmp(&(NODE[b].0 - x).hypot(NODE[b].1 - z))).unwrap_or(0) }
fn route(a: usize, b: usize) -> VecDeque<usize> {
    let mut from = [usize::MAX; NODE.len()]; from[a] = a; let mut q = VecDeque::from([a]); while let Some(n) = q.pop_front() { if n == b { break; } for (i, j) in LINK { for (p, r) in [(i, j), (j, i)] { if p == n && from[r] == usize::MAX { from[r] = n; q.push_back(r); } } } }
    let mut out = VecDeque::new(); if from[b] == usize::MAX { return out; } let mut n = b; while n != a { out.push_front(n); n = from[n]; } out.push_front(a); out
}

// ================================================================ the dog
#[derive(Clone, Copy, PartialEq, Debug)]
enum Do { Nap, Walk, Sit, Fetch, Back, Chase, Love }
const BED: (f32, f32) = (4.55, -1.25);
pub struct Dog { pub p: V3, yaw: f32, v: f32, step: f32, act: Do, t: f32, to: (f32, f32), path: VecDeque<usize>, wag: f32, down: f32, ball: V3, bv: V3, pub hand: bool, mouth: bool, flying: bool, pub fetched: f32, bark: f32, hearts: Vec<(V3, f32)>, look: f32, /// riding in the car: where the seat is and which way it points
    pub seat: Option<(V3, f32)> }
impl Default for Dog { fn default() -> Self { Dog { p: [BED.0, 0.0, BED.1], yaw: 2.2, v: 0.0, step: 0.0, act: Do::Nap, t: 6.0, to: BED, path: VecDeque::new(), wag: 0.0, down: 1.0, ball: [3.95, 0.05, -1.55], bv: [0.0; 3], hand: false, mouth: false, flying: false, fetched: 0.0, bark: 2.0, hearts: vec![], look: 0.0, seat: None } } }
impl Dog {
    pub fn ball(&self) -> Option<V3> { (!self.hand && !self.mouth && !self.flying).then_some(self.ball) }
    pub fn pet(&mut self, x: &mut Cx) {
        self.act = Do::Love; self.t = 3.2; self.wag = 1.0; self.path.clear(); audio::garage_sfx(if rnd() < 0.6 { "pant" } else { "bark" }); for i in 0..5 { self.hearts.push(([self.p[0] + (rnd() - 0.5) * 0.3, 0.45 + rnd() * 0.15, self.p[2] + (rnd() - 0.5) * 0.3], -(i as f32) * 0.16)); }
        x.say(["Good dog.", "Veto approves this motion.", "Unanimous support for belly rubs.", "Veto rolls over. The nation heals.", "Best advisor in the building."][(rnd() * 5.0) as usize % 5], "#ffb8d0", 3.0);
    }
    pub fn pick_up(&mut self, x: &mut Cx) { if self.ball().is_some() { self.hand = true; self.act = Do::Sit; self.t = 9.0; self.wag = 1.0; audio::garage_sfx("bark"); x.say("Veto has noticed the ball.", "#c8e02a", 2.5); } }
    pub fn throw(&mut self, you: &Cam) { if !self.hand { return; } let d = you.dir(); self.hand = false; self.flying = true; self.ball = [you.e[0] + d[0] * 0.4, you.e[1] - 0.12, you.e[2] + d[2] * 0.4]; self.bv = [d[0] * 9.0, d[1] * 9.0 + 2.4, d[2] * 9.0]; self.act = Do::Fetch; self.t = 14.0; audio::garage_sfx("throw"); audio::garage_sfx("bark"); }
    fn turn(&mut self, x: f32, z: f32, dt: f32, speed: f32) -> f32 { let (dx, dz) = (x - self.p[0], z - self.p[2]); let d = dx.hypot(dz); let want = dx.atan2(-dz); let off = wrap(want - self.yaw); self.yaw = wrap(self.yaw + clamp(off, -dt * 7.5, dt * 7.5)); let v = if d < 0.05 { 0.0 } else { speed * (1.0 - off.abs() / PI).max(0.1) }; self.v += (v - self.v) * (dt * 7.0).min(1.0); d }
    fn step(&mut self, x: &mut Cx, you: &Cam, walls: &[Collider], rc: Option<V3>, dt: f32) {
        self.t -= dt; self.bark -= dt; for h in &mut self.hearts { h.1 += dt; h.0[1] += dt * if h.1 > 0.0 { 0.32 } else { 0.0 }; } self.hearts.retain(|h| h.1 < 1.5); let dy = (you.e[0] - self.p[0]).hypot(you.e[2] - self.p[2]);
        if let Some((p, yaw)) = self.seat { self.p = p; self.yaw = yaw + (x.t * 0.7).sin() * 0.25; self.v = 0.0; self.act = Do::Sit; self.t = 2.0; self.wag = 1.0; self.down = 0.45; self.look = 0.0; if self.bark <= 0.0 { self.bark = 5.0 + rnd() * 8.0; audio::garage_sfx("bark"); } return; } if self.p[1] > 0.0 { self.p[1] = 0.0; }
        // the ball: bounces off the floor and the furniture
        if self.flying { self.bv[1] -= 9.8 * dt; for i in 0..3 { self.ball[i] += self.bv[i] * dt; } if self.ball[1] < 0.05 { self.ball[1] = 0.05; if self.bv[1] < -0.8 { audio::garage_sfx("cushion"); } self.bv[1] *= -0.58; self.bv[0] *= 0.86; self.bv[2] *= 0.86; } if self.ball[1] > room::RH - 0.1 && self.ball[2] > -room::RD { self.ball[1] = room::RH - 0.1; self.bv[1] = -self.bv[1].abs() * 0.5; }
            self.ball[0] = { let l = if self.ball[2] < -room::RD { 12.0 } else { room::RW - 0.1 }; if self.ball[0].abs() > l { self.bv[0] *= -0.6; } clamp(self.ball[0], -l, l) }; if self.ball[2] > room::RD - 0.1 || self.ball[2] < -19.0 { self.bv[2] *= -0.6; } self.ball[2] = clamp(self.ball[2], -19.0, room::RD - 0.1);
            if self.ball[1] < 0.9 { for w in walls { let (qx, qz) = (clamp(self.ball[0], w.x0, w.x1), clamp(self.ball[2], w.z0, w.z1)); let (dx, dz) = (self.ball[0] - qx, self.ball[2] - qz); let d = dx.hypot(dz); if d < 0.06 { let (nx, nz) = if d > 1e-4 { (dx / d, dz / d) } else { let l = self.bv[0].hypot(self.bv[2]).max(0.1); (-self.bv[0] / l, -self.bv[2] / l) }; self.ball[0] = qx + nx * 0.061; self.ball[2] = qz + nz * 0.061; let into = self.bv[0] * nx + self.bv[2] * nz; if into < 0.0 { self.bv[0] -= nx * into * 1.55; self.bv[2] -= nz * into * 1.55; } } } } }
        if self.hand { self.act = Do::Sit; self.t = 9.0; self.wag = 1.0; }
        if let (Some(r), true) = (rc, !matches!(self.act, Do::Fetch | Do::Back)) { if (r[0] - self.p[0]).hypot(r[2] - self.p[2]) < 4.0 && self.act != Do::Chase { self.act = Do::Chase; self.t = 9.0; audio::garage_sfx("bark"); } }
        match self.act {
            Do::Nap => { self.v *= 1.0 - (dt * 6.0).min(1.0); if self.t <= 0.0 || self.t < 3.0 && dy < 1.8 { self.act = Do::Sit; self.t = 4.0; self.wag = 1.0; } }
            Do::Sit | Do::Love => { self.v *= 1.0 - (dt * 8.0).min(1.0); let want = (you.e[0] - self.p[0]).atan2(-(you.e[2] - self.p[2])); self.yaw = wrap(self.yaw + clamp(wrap(want - self.yaw), -dt * 4.0, dt * 4.0)); if self.t <= 0.0 { let r = rnd(); let g = if r < 0.25 { usize::MAX } else if r < 0.6 { near(you.e[0], you.e[2]) } else { [3, 4, 5, 8, 11, 14, 15, 16, 17][(rnd() * 9.0) as usize % 9] }; self.go(g); } }
            Do::Walk => { let d = self.turn(self.to.0, self.to.1, dt, if dy > 6.0 { 1.9 } else { 1.15 }); if d < 0.3 { if let Some(n) = self.path.pop_front() { let j = (rnd() - 0.5) * 0.4; self.to = if n == usize::MAX { BED } else { (NODE[n].0 + j, NODE[n].1 - j) }; } else { let home = (self.p[0] - BED.0).hypot(self.p[2] - BED.1) < 0.5; self.act = if home { Do::Nap } else { Do::Sit }; self.t = if home { 14.0 + rnd() * 14.0 } else { 3.0 + rnd() * 5.0 }; } } if self.t < -14.0 { self.act = Do::Sit; self.t = 2.0; } }
            Do::Chase => { if let Some(r) = rc { self.turn(r[0], r[2], dt, 3.3); if self.bark <= 0.0 { self.bark = 0.7 + rnd() * 1.2; audio::garage_sfx("bark"); } } if rc.is_none() || self.t <= 0.0 { self.act = Do::Sit; self.t = 3.0; } }
            Do::Fetch => { let d = self.turn(self.ball[0], self.ball[2], dt, 4.4); if d < 0.32 && self.ball[1] < 0.4 { self.mouth = true; self.flying = false; self.act = Do::Back; self.t = 14.0; } else if self.t <= 0.0 { self.p[0] = self.ball[0]; self.p[2] = self.ball[2]; } }
            Do::Back => { let (fx, fz) = (you.yaw.sin(), -you.yaw.cos()); let d = self.turn(you.e[0] + fx * 1.0, you.e[2] + fz * 1.0, dt, 3.6); if d < 0.4 || dy < 1.2 || self.t <= 0.0 { self.mouth = false; self.flying = false; self.ball = [self.p[0] + self.yaw.sin() * 0.42, 0.05, self.p[2] - self.yaw.cos() * 0.42]; self.act = Do::Sit; self.t = 10.0; self.fetched += 1.0; x.book.score("fetch", self.fetched); audio::garage_sfx("pant"); if self.fetched >= 5.0 { x.book.win("GOOD DOG"); } x.say(if self.fetched as u32 % 5 == 0 { format!("{} good fetches. Veto could do this for a full term.", self.fetched) } else { "Veto drops the ball at your feet. Again?".into() }, "#c8e02a", 3.0); } }
        }
        // move, sliding round furniture
        let (s, c) = self.yaw.sin_cos(); self.p[0] += s * self.v * dt; self.p[2] -= c * self.v * dt; for w in walls { let (qx, qz) = (clamp(self.p[0], w.x0, w.x1), clamp(self.p[2], w.z0, w.z1)); let (dx, dz) = (self.p[0] - qx, self.p[2] - qz); let d = dx.hypot(dz); if d < 0.2 { if d > 1e-4 { self.p[0] = qx + dx / d * 0.2; self.p[2] = qz + dz / d * 0.2; let side = dx * c + dz * s; self.yaw = wrap(self.yaw + side.signum() * dt * 2.0); } else { let o = [(w.x0 - 0.2 - self.p[0], 0.0), (w.x1 + 0.2 - self.p[0], 0.0), (0.0, w.z0 - 0.2 - self.p[2]), (0.0, w.z1 + 0.2 - self.p[2])]; let b = o.into_iter().min_by(|a, b| (a.0 + a.1 as f32).abs().total_cmp(&(b.0 + b.1 as f32).abs())).unwrap_or((0.0, 0.0)); self.p[0] += b.0; self.p[2] += b.1; } } }
        self.step += self.v * dt * 7.5; let low = match self.act { Do::Nap => 1.0, Do::Sit => 0.45, Do::Love => 0.7, _ => 0.0 } * (1.0 - (self.v * 2.0).min(1.0)); self.down += (low - self.down) * (dt * 5.0).min(1.0); let w = match self.act { Do::Nap => 0.0, Do::Love | Do::Fetch | Do::Back | Do::Chase => 1.0, _ => if self.hand || dy < 2.0 { 0.9 } else { 0.35 } }; self.wag += (w - self.wag) * (dt * 4.0).min(1.0);
        let up = if self.act == Do::Nap { 0.0 } else { clamp(1.5 - dy * 0.4, 0.0, 0.7) }; self.look += (up - self.look) * (dt * 5.0).min(1.0);
    }
    fn go(&mut self, n: usize) { let a = near(self.p[0], self.p[2]); self.path = route(a, if n == usize::MAX { 12 } else { n }); if n == usize::MAX { self.path.push_back(n); } if let Some(f) = self.path.pop_front() { self.to = NODE[f]; } self.act = Do::Walk; self.t = 0.0; }
    fn draw(&self, mv: &mut Moving, parts: &mut Vec<(&'static str, M4)>, you: V3, t: f32) {
        let d = self.down; let nap = clamp((d - 0.5) * 2.0, 0.0, 1.0); let sit = if d < 0.6 { d / 0.45 } else { 0.0 }.min(1.0); let run = (self.v / 3.0).min(1.0); let br = (t * if self.v > 1.0 { 7.0 } else { 1.8 }).sin(); let hop = (self.step * 2.0).sin().abs() * 0.05 * run; let bed = if (self.p[0] - BED.0).hypot(self.p[2] - BED.1) < 0.45 { 0.09 } else { 0.0 };
        let y = self.p[1] + 0.40 - 0.245 * nap - 0.03 * sit + hop + br * 0.004 + bed; let pitch = 0.42 * sit * (1.0 - nap) - (self.step * 2.0).cos() * 0.10 * run; let body = t2(&pose([self.p[0], y, self.p[2]], -self.yaw, pitch, 0.0), &rz(if self.act == Do::Love { 0.35 * (t * 5.0).sin() * 0.3 } else { 0.0 })); parts.push(("d_body", body));
        let dy = (you[1] - y - 0.2).atan2((you[0] - self.p[0]).hypot(you[2] - self.p[2]).max(0.4)); let hy = clamp(wrap((you[0] - self.p[0]).atan2(-(you[2] - self.p[2])) - self.yaw), -0.9, 0.9) * if self.look > 0.05 { 1.0 } else { 0.0 };
        let head = t2(&t2(&body, &at(0.0, 0.105 - 0.11 * nap, -0.34)), &t2(&ry(-hy * self.look.min(1.0) + if self.act == Do::Sit { (t * 0.9).sin() * 0.12 } else { 0.0 }), &t2(&rx(-pitch + dy * self.look * 0.7 - 0.28 * nap + br * 0.02), &rz(if self.hand { 0.28 * (t * 1.4).sin().signum() * 0.8 } else { 0.0 })))); parts.push(("d_head", head));
        for s in [-1.0f32, 1.0] { let fl = 0.15 + if self.seat.is_some() { 0.5 + 0.3 * (t * 17.0 + s).sin() } else { 0.0 } + 0.35 * run * (self.step * 2.0).sin().abs() + 0.05 * br; parts.push(("d_ear", t2(&t2(&head, &at(s * 0.092, 0.105, -0.005)), &rz(s * fl)))); } if self.act != Do::Nap && !self.mouth && (self.wag > 0.6 || self.v > 1.5) { parts.push(("d_tongue", t2(&head, &at(0.0, 0.004 * br, 0.0)))); }
        for (i, (x, z)) in [(-0.065f32, -0.20f32), (0.065, -0.20), (-0.07, 0.19), (0.07, 0.19)].into_iter().enumerate() { let back = i > 1; let ph = self.step + if run > 0.7 { (if back { PI } else { 0.0 }) + (i % 2) as f32 * 0.5 } else { ((i + i / 2) % 2) as f32 * PI }; let sw = ph.sin() * (0.35 + 0.45 * run) * (self.v * 1.6).min(1.0); let fold = nap * if back { -1.25 } else { 1.25 } + if back { -0.95 * sit * (1.0 - nap) } else { -pitch * 0.9 }; parts.push(("d_leg", t2(&t2(&body, &at(x, -0.075 + 0.02 * nap, z)), &rx(sw + fold)))); }
        parts.push(("d_tail", t2(&t2(&body, &at(0.0, 0.065, 0.29)), &t2(&rx(0.25 + 0.9 * nap), &rz((t * 15.0).sin() * 0.55 * self.wag))))); if self.seat.is_none() { blob(&mut mv.glass, self.p[0], 0.013 + bed, self.p[2], 0.36, 0.6); }
        if self.act == Do::Nap && nap > 0.9 { for i in 0..3 { let l = (t * 0.35 + i as f32 / 3.0).fract(); orb(&mut mv.glow, [self.p[0] + (l * 5.0).sin() * 0.06, 0.45 + l * 0.6, self.p[2]], 0.035 + 0.02 * l, [0.6, 0.8, 1.0], 0.7 * (1.0 - l)); } }
        let b = if self.mouth { [head[12] - head[8] * 0.235, head[13] - head[9] * 0.235 - 0.01, head[14] - head[10] * 0.235] } else { self.ball }; if !self.hand { parts.push(("toy", pose(b, 0.4, if self.flying { t * 9.0 } else { 0.0 }, 0.0))); if !self.mouth { blob(&mut mv.glass, b[0], 0.012, b[2], 0.08 + b[1] * 0.05, 0.6 / (1.0 + b[1] * 2.0)); } }
        for (p, k) in &self.hearts { if *k > 0.0 { let a = (1.0 - k / 1.5) * 1.8; let r = 0.045; for (dx, dy, s) in [(-0.025f32, 0.02f32, 1.0f32), (0.025, 0.02, 1.0), (0.0, -0.012, 0.9)] { let e = (you[0] - p[0]).atan2(you[2] - p[2]); orb(&mut mv.glow, [p[0] + e.cos() * dx, p[1] + dy, p[2] - e.sin() * dx], r * s, [1.0, 0.2, 0.4], a); } } }
    }
    /// The ball in your hand, in front of the camera.
    pub fn in_hand(&self, parts: &mut Vec<(&'static str, M4)>, c: &Cam, t: f32) { if !self.hand { return; } let (s, k) = c.yaw.sin_cos(); let d = c.dir(); let (r, f, u) = (0.30, 0.62, -0.25 + (t * 2.0).sin() * 0.006); parts.push(("toy", pose([c.e[0] + d[0] * f + k * r, c.e[1] + d[1] * f + u, c.e[2] + d[2] * f + s * r], 0.0, 0.3, 0.0))); }
}

// ================================================================ guests
const LINES: [&str; 26] = [
    "Whose playlist is this? It has my vote.", "I only came for the nachos.", "This couch is a national treasure.", "I move that we order pizza.", "Seconded. Extra cheese.", "Is that car road legal? Asking for a friend.", "I have a speech prepared. It is forty minutes.",
    "The fish are judging me.", "My security thinks I'm at a summit.", "Technically, this is a summit.", "I was told there would be a buffet.", "I will be recounting that game of darts.", "Best garage in the free world. I checked.", "The dog has a better approval rating than all of us.",
    "Please tell nobody I dance like this.", "We should do this every week. Form a committee.", "I got lost and followed the bass.", "That lamp. I could look at that lamp for hours.", "Is the hoop regulation height?", "I have not blinked since the fireworks.", "I declare this snack island independent.",
    "Who won? Did I win? I feel like I won.", "Nice place. Needs a flag.", "Let the minutes show: great party.", "I'm just resting my eyes. And my mandate.", "The beanbag has annexed me.",
];
/// Where people like to stand.
const SPOTS: [usize; 9] = [7, 9, 8, 12, 13, 15, 14, 10, 17];
struct Guest { who: usize, p: (f32, f32), path: VecDeque<usize>, off: (f32, f32), wait: f32, leaving: bool, dance: bool, walk: bool, dir: f32, face: f32, say: (usize, f32), ph: f32, slot: usize }
pub struct Pals { pub dog: Dog, guests: Vec<Guest>, next: f32, chat: f32, pub host: bool, frame: usize, used: Vec<usize>, pub knock: bool, crowd: f32, pub tex: Vec<glow::Texture> }
pub const SLOTS: usize = 6; pub const PX: (u32, u32) = (288, 416); const SC: f32 = 1.62; const MH: f32 = 2.25;
impl Default for Pals { fn default() -> Self { Pals { dog: Dog::default(), guests: vec![], next: 24.0, chat: 5.0, host: false, frame: 0, used: vec![], knock: false, crowd: 0.0, tex: vec![] } } }
impl Pals {
    pub fn count(&self) -> usize { self.guests.iter().filter(|g| !g.leaving && g.p.1 > -room::RD).count() }
    pub fn step(&mut self, x: &mut Cx, you: &Cam, walls: &[Collider], mood: usize, door: f32, rc: Option<V3>, dancing: bool, dt: f32) {
        self.dog.step(x, you, walls, rc, dt); let party = mood == 1; let want = if party { SLOTS } else if mood == 2 { 2 } else { 1 }; let here = self.guests.iter().filter(|g| !g.leaving).count();
        self.next -= dt * if party { 7.0 } else { 1.0 }; if self.next <= 0.0 && here < want { self.next = 26.0 + rnd() * 18.0; self.arrive(x); } self.knock = party && door < 0.8 && self.guests.iter().any(|g| !g.leaving && g.p.1 < -room::RD);
        if here > want { if let Some(g) = self.guests.iter_mut().find(|g| !g.leaving && g.wait > 0.0 && g.wait < 20.0) { g.leaving = true; g.path = route(near(g.p.0, g.p.1), 0); g.dance = false; } }
        let taken: Vec<usize> = self.guests.iter().filter_map(|g| g.path.back().copied().or(Some(near(g.p.0, g.p.1)))).collect();
        for g in &mut self.guests {
            g.say.1 -= dt; g.ph += dt; g.walk = false;
            if let Some(&n) = g.path.front() { let (tx, tz) = (NODE[n].0 + g.off.0, NODE[n].1 + g.off.1); let (dx, dz) = (tx - g.p.0, tz - g.p.1); let d = dx.hypot(dz); let shut = door < 0.75 && (g.p.1 + room::RD) * (tz + room::RD) < 0.0 && g.p.1.min(tz) < -room::RD; if shut { g.dir = 0.0; } else if d < 0.12 { g.path.pop_front(); if g.path.is_empty() { g.wait = 14.0 + rnd() * 26.0; } } else { let v = (1.25 * dt).min(d); g.p.0 += dx / d * v; g.p.1 += dz / d * v; g.dir = dx.atan2(-dz); g.walk = true; } }
            else { g.wait -= dt; let floor = matches!(near(g.p.0, g.p.1), 7..=9); g.dance = (party && (floor || g.slot % 2 == 0)) || dancing && floor; if g.wait <= 0.0 && !g.leaving { let free: Vec<usize> = SPOTS.iter().copied().filter(|s| !taken.contains(s) && (!party || *s != 17)).collect(); if !free.is_empty() { let pick = if party && rnd() < 0.5 { free[0] } else { free[(rnd() * free.len() as f32) as usize % free.len()] }; g.path = route(near(g.p.0, g.p.1), pick); g.off = ((rnd() - 0.5) * 0.7, (rnd() - 0.5) * 0.5); } else { g.wait = 6.0; } } }
        }
        self.guests.retain(|g| !(g.leaving && g.path.is_empty()));
        // small talk
        self.chat -= dt; if self.chat <= 0.0 { self.chat = 3.5 + rnd() * 4.0; let n = self.guests.len(); if n > 0 { let i = (rnd() * n as f32) as usize % n; let mut l = (rnd() * LINES.len() as f32) as usize % LINES.len(); while self.used.contains(&l) { l = (l + 1) % LINES.len(); } self.used.push(l); if self.used.len() > 14 { self.used.remove(0); } self.guests[i].say = (l, 4.6); } }
        let c = self.count(); if c >= 5 && !self.host { self.host = true; x.book.win("HOST"); x.say("Five guests. That's officially a party.", "#ff9fe6", 4.0); } self.crowd -= dt; if party && c >= 3 && self.crowd <= 0.0 { self.crowd = 12.0 + rnd() * 10.0; audio::garage_sfx("cheer"); }
    }
    fn arrive(&mut self, x: &mut Cx) {
        let all = roster::roster().all(); let n = all.len(); let mut who = 1 + (rnd() * (n - 1) as f32) as usize % (n - 1); let mut k = 0; while self.guests.iter().any(|g| g.who == who) && k < n { who = 1 + who % (n - 1); k += 1; } let Some(slot) = (0..SLOTS).find(|s| self.guests.iter().all(|g| g.slot != *s)) else { return };
        let to = SPOTS.iter().copied().find(|s| self.guests.iter().all(|g| g.path.back() != Some(s) && near(g.p.0, g.p.1) != *s)).unwrap_or(9); self.guests.push(Guest { who, p: (NODE[0].0 + (rnd() - 0.5) * 2.0, NODE[0].1), path: route(0, to), off: ((rnd() - 0.5) * 0.6, (rnd() - 0.5) * 0.4), wait: 0.0, leaving: false, dance: false, walk: true, dir: 0.0, face: 1.0, say: (0, 0.0), ph: rnd() * 9.0, slot }); audio::garage_sfx("bell"); x.say(format!("{} just walked up the drive.", all[who].name), "#ffe6a0", 4.0);
    }
    /// Draw one guest's picture per call (they take turns), into their own canvas.
    pub fn paint(&mut self, c: &mut Ctx, cv: &[super::world::Canvas], e: &Cam) {
        if self.guests.is_empty() { return; } self.frame += 1; let n = self.guests.len(); let g = &mut self.guests[self.frame % n]; let all = roster::roster().all(); let d = all[g.who];
        let look = (e.e[0] - g.p.0).atan2(-(e.e[2] - g.p.1)); let side = wrap(g.dir - look).sin(); if g.walk { if side.abs() > 0.2 { g.face = if side > 0.0 { -1.0 } else { 1.0 }; } }
        let pose = if g.walk { "walk" } else if g.dance { "victory" } else if g.say.1 > 0.0 { "intro" } else { "idle" }; let img = cv[g.slot].img;
        c.begin_offscreen(img, true); roster::draw_fighter(c, d, pose, 0.6, g.ph, PX.0 as f32 / 2.0 - 8.0 * g.face, PX.1 as f32 - 14.0, SC, g.face, &DrawOpts::default()); c.end_offscreen();
    }
    pub fn draw(&self, mv: &mut Moving, pics: &mut Pics, parts: &mut Vec<(&'static str, M4)>, e: V3, t: f32, _mood: usize) {
        self.dog.draw(mv, parts, e, t); let _ = hx;
        for g in &self.guests { let Some(tex) = self.tex.get(g.slot) else { continue }; let hop = if g.dance { (t * 6.0 + g.ph).sin().abs() * 0.05 } else { 0.0 }; let bed = if g.p.1 > 3.9 && g.p.1 < 6.3 && g.p.0.abs() < 2.4 { 0.03 } else { 0.0 }; pics.stand(*tex, [g.p.0, hop + bed - 0.06, g.p.1], MH * PX.0 as f32 / PX.1 as f32, MH, e, WHITE, 0.20); blob(&mut mv.glass, g.p.0, 0.045, g.p.1, 0.42, 0.7); }
    }
    /// What people are saying: a line of text over each head. `see` turns a place into a screen position.
    pub fn talk(&self, c: &mut Ctx, see: &dyn Fn(V3) -> Option<(f32, f32, f32)>) {
        let all = roster::roster().all(); for g in &self.guests { if let Some((x, y, d)) = see([g.p.0, 2.02, g.p.1]) { if d > 9.0 { continue; } let k = clamp(1.3 - d * 0.09, 0.6, 1.0);
            if g.say.1 > 0.0 { let s = LINES[g.say.0]; let f = format!("600 {}px Arial", (17.0 * k).round()); c.font(&f); let w = c.measure(s) + 24.0; let a = clamp(g.say.1 * 3.0, 0.0, 1.0); c.global_alpha(a); c.fill_style("rgba(250,250,252,0.94)"); c.begin_path(); c.round_rect(x - w / 2.0, y - 34.0 * k, w, 30.0 * k, 12.0); c.fill(); c.begin_path(); c.move_to(x - 7.0, y - 5.0 * k); c.line_to(x + 7.0, y - 5.0 * k); c.line_to(x, y + 5.0); c.fill(); super::Garage::txt(c, s, x, y - 13.0 * k, &f, "#14161c", "center", false); c.global_alpha(1.0); }
            else if d < 4.0 { super::Garage::txt(c, all[g.who].short, x, y, &format!("{}px Bungee", (14.0 * k).round()), "#ffe6a0", "center", true); } } }
    }
}
const _: f32 = TAU;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garage::{book::Book, fun::Pad};
    const DT: f32 = 1.0 / 60.0;
    fn run(p: &mut Pals, b: &mut Book, you: &Cam, mood: usize, secs: f32, each: &mut dyn FnMut(&Pals)) { let pad = Pad::default(); let w = room::colliders(); for i in 0..(secs / DT) as i32 { let mut x = Cx { t: i as f32 * DT, pad: &pad, book: b, out: vec![], drunk: 0.0 }; p.step(&mut x, you, &w, mood, 1.0, None, false, DT); each(p); } }
    #[test]
    fn every_spot_can_be_reached() { for s in SPOTS { let r = route(0, s); assert!(r.len() > 1 && r.back() == Some(&s), "no way to {s}"); } }
    #[test]
    fn nobody_walks_through_the_furniture() { let w = room::colliders(); for (a, b) in LINK { for i in 0..=40 { let k = i as f32 / 40.0; let (x, z) = (NODE[a].0 + (NODE[b].0 - NODE[a].0) * k, NODE[a].1 + (NODE[b].1 - NODE[a].1) * k); assert!(!w.iter().any(|c| x > c.x0 && x < c.x1 && z > c.z0 && z < c.z1), "{a}-{b} runs into something at {x:.1} {z:.1}"); } } }
    #[test]
    fn a_party_fills_up() { crate::gfx::seed_rng(5); let mut p = Pals::default(); let mut b = Book::default(); let you = Cam { e: [0.0, 1.65, 5.0], yaw: 0.0, pitch: 0.0, fov: 70.0 }; run(&mut p, &mut b, &you, 1, 90.0, &mut |_| {}); assert!(p.count() >= 5, "only {} came", p.count()); assert!(b.has(14)); run(&mut p, &mut b, &you, 0, 150.0, &mut |_| {}); assert!(p.count() <= 2, "{} never went home", p.count()); }
    #[test]
    fn veto_brings_the_ball_back() {
        crate::gfx::seed_rng(9); let mut b = Book::default(); let pad = Pad::default();
        for yaw in [0.3f32, 1.4, -1.2, 3.0] { let mut p = Pals::default(); let you = Cam { e: [5.6, 1.65, 3.6], yaw, pitch: 0.05, fov: 70.0 }; { let mut x = Cx { t: 0.0, pad: &pad, book: &mut b, out: vec![], drunk: 0.0 }; p.dog.pick_up(&mut x); } assert!(p.dog.hand); p.dog.throw(&you); run(&mut p, &mut b, &you, 0, 30.0, &mut |_| {}); assert_eq!(p.dog.fetched, 1.0, "yaw {yaw}"); assert!(p.dog.ball().is_some()); let q = p.dog.ball; assert!((q[0] - you.e[0]).hypot(q[2] - you.e[2]) < 5.0, "left at {q:?}"); }
    }
    #[test]
    fn the_dog_stays_out_of_the_furniture() { crate::gfx::seed_rng(3); let mut p = Pals::default(); let mut b = Book::default(); let you = Cam { e: [-4.0, 1.65, 5.0], yaw: 0.0, pitch: 0.0, fov: 70.0 }; let w = room::colliders(); run(&mut p, &mut b, &you, 0, 240.0, &mut |p| { let q = p.dog.p; assert!(!w.iter().any(|c| q[0] > c.x0 + 0.05 && q[0] < c.x1 - 0.05 && q[2] > c.z0 + 0.05 && q[2] < c.z1 - 0.05), "dog inside something at {q:?}"); }); }
}
