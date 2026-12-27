// HIGH OFFICE — THE GARAGE: everything on wheels. The open-top car (which you can take out on the street) and the
// remote-control monster truck share one driving model: grip, slides, handbrake, skid marks and tyre smoke. Cones,
// cans and boxes get knocked about by both.
use std::f32::consts::{PI, TAU};

use super::engine::{hx, M4, MB};
use super::fun::{clamp, wrap, Cam, Cx};
use super::room::{self, blob, orb, pose};
use super::world::Collider;
use crate::audio;
use crate::gfx::{rnd, Ctx};
use crate::set3d::sets::{cone, stamp, t2, PLAIN};
use crate::set3d::{Fx, Lamp, Moving, V3};

/// What a set of wheels is like: top speed, push, turning circle, grip, size.
#[derive(Clone, Copy)]
pub struct Kit { top: f32, push: f32, base: f32, grip: f32, r: f32, len: f32 }
pub const CAR: Kit = Kit { top: 15.0, push: 7.5, base: 2.7, grip: 5.2, r: 0.95, len: 1.35 };
pub const RC: Kit = Kit { top: 5.2, push: 7.0, base: 0.36, grip: 6.5, r: 0.15, len: 0.12 };
#[derive(Clone, Copy, Default)]
pub struct Wheels { pub p: V3, pub yaw: f32, pub v: (f32, f32), vy: f32, steer: f32, roll: f32, pitch: f32, lean: f32, dive: f32, air: f32, pub slip: f32, turned: f32, hit: f32 }
impl Wheels {
    pub fn at(x: f32, z: f32, yaw: f32) -> Wheels { Wheels { p: [x, 0.0, z], yaw, ..Default::default() } }
    /// The way it points: yaw 0 looks toward the street (-z).
    pub fn fwd(&self) -> (f32, f32) { (self.yaw.sin(), -self.yaw.cos()) }
    pub fn speed(&self) -> f32 { let f = self.fwd(); self.v.0 * f.0 + self.v.1 * f.1 }
    /// gas -1..1, turn -1..1, handbrake
    fn step(&mut self, k: &Kit, gas: f32, turn: f32, brake: bool, boost: f32, walls: &[Collider], ramps: &[(V3, f32)], dt: f32) {
        let f = self.fwd(); let (sx, sz) = (-f.1, f.0); let mut vf = self.speed(); let mut vs = self.v.0 * sx + self.v.1 * sz; let old = vf; let ground = self.air <= 0.0;
        self.steer += (turn * (0.62 - 0.32 * (vf.abs() / k.top).min(1.0)) - self.steer) * (dt * 9.0).min(1.0);
        if ground {
            if gas > 0.0 { vf += k.push * boost * gas * dt * (1.0 - (vf / (k.top * boost)).max(0.0)); } else if gas < 0.0 { vf += if vf > 0.2 { k.push * 1.9 * gas * dt } else { k.push * 0.6 * gas * dt * (1.0 + vf / (k.top * 0.35)).max(0.0) }; } else { vf -= vf * 0.55 * dt + vf.signum() * (0.5 * dt).min(vf.abs()); }
            if brake { vf -= vf.signum() * (k.push * 0.5 * dt).min(vf.abs()); }
            let grip = if brake { k.grip * 0.16 } else if gas > 0.0 && vf.abs() < k.top * 0.5 && self.slip > 0.5 { k.grip * 0.42 } else { k.grip }; vs *= (-grip * dt).exp();
            let rate = vf / k.base * self.steer.tan() * if brake { 1.75 } else { 1.0 }; let lim = 3.4 * if k.r < 0.5 { 1.7 } else { 1.0 }; let dy = clamp(rate, -lim, lim) * dt; self.yaw = wrap(self.yaw + dy);
            self.slip = (vs.abs() / (k.top * 0.12)).min(2.0); self.turned = if self.slip > 0.35 { self.turned + dy } else { self.turned * (1.0 - dt * 0.8).max(0.0) };
        }
        self.v = (f.0 * vf + sx * vs, f.1 * vf + sz * vs); self.p[0] += self.v.0 * dt; self.p[2] += self.v.1 * dt;
        self.lean += (clamp(vs * 0.05 + self.steer * vf * 0.012, -0.12, 0.12) - self.lean) * (dt * 7.0).min(1.0); self.dive += (clamp((vf - old) / dt.max(1e-3) * 0.006, -0.05, 0.05) - self.dive) * (dt * 6.0).min(1.0); self.roll += vf * dt; self.hit = (self.hit - dt).max(0.0);
        // up and over ramps
        let mut g = 0.0f32; let mut slope = 0.0f32; for (p, a) in ramps { let (dx, dz) = (self.p[0] - p[0], self.p[2] - p[2]); let (s, c) = a.sin_cos(); let (lx, lz) = (dx * c - dz * s, dx * s + dz * c); if lx.abs() < 0.45 && lz > -0.5 && lz < 0.6 { g = 0.34 * (0.6 - lz) / 1.1; slope = 0.31 * (self.yaw + a).cos(); } }
        if self.p[1] > g + 0.004 || self.vy > 0.6 { self.air += dt; self.vy -= 9.8 * dt; self.p[1] += self.vy * dt; if self.p[1] <= g { self.p[1] = g; if self.vy < -1.2 { audio::garage_sfx("thud"); } self.vy = 0.0; self.air = 0.0; } self.pitch += (clamp(self.vy * 0.09, -0.5, 0.5) - self.pitch) * (dt * 5.0).min(1.0); }
        else { self.vy = if g > 0.0 { vf * slope } else { 0.0 }; self.p[1] = g; self.air = 0.0; self.pitch += (if g > 0.0 { slope } else { 0.0 } - self.pitch) * (dt * 14.0).min(1.0); }
        // walls: two circles, front and back
        let f = self.fwd(); for s in [-1.0f32, 1.0] { for w in walls {
            let (x, z) = (self.p[0] + f.0 * k.len * s, self.p[2] + f.1 * k.len * s); let (qx, qz) = (clamp(x, w.x0, w.x1), clamp(z, w.z0, w.z1)); let (dx, dz) = (x - qx, z - qz); let d = dx.hypot(dz); if d >= k.r || d < 1e-5 { continue; }
            let (nx, nz) = (dx / d, dz / d); self.p[0] += nx * (k.r - d); self.p[2] += nz * (k.r - d); let into = self.v.0 * nx + self.v.1 * nz;
            if into < 0.0 { self.v.0 -= nx * into * 1.35; self.v.1 -= nz * into * 1.35; if into < -1.0 && self.hit <= 0.0 { self.hit = 0.4; audio::garage_sfx(if into < -4.0 { "crash" } else { "thud" }); } let t = nx * f.1 - nz * f.0; self.yaw += t * s * 0.02; }
        } }
    }
    fn matrix(&self, y: f32, tip: f32, side: f32) -> M4 { t2(&pose([self.p[0], self.p[1] + y, self.p[2]], -self.yaw, self.pitch + self.dive + tip, 0.0), &crate::set3d::sets::rz(self.lean + side)) }
}
/// Something light enough to send flying.
#[derive(Clone, Copy)]
pub struct Prop { pub part: &'static str, pub p: V3, v: V3, a: V3, w: V3, home: (V3, f32), r: f32, h: f32, pub down: bool, rest: bool }
impl Prop {
    fn new(part: &'static str, p: V3, r: f32, h: f32) -> Prop { Prop { part, p, v: [0.0; 3], a: [0.0; 3], w: [0.0; 3], home: (p, 0.0), r, h, down: false, rest: true } }
    /// Knocked from the side by something at `x, z` moving at `v`.
    fn knock(&mut self, x: f32, y: f32, z: f32, reach: f32, v: (f32, f32), lift: f32) -> bool {
        let (dx, dz) = (self.p[0] - x, self.p[2] - z); let d = dx.hypot(dz); let sp = v.0.hypot(v.1); if d > reach + self.r || (self.p[1] - y).abs() > 0.8 || sp < 0.5 { return false; }
        if v.0 * dx + v.1 * dz < 0.0 { return false; } let (nx, nz) = if d > 1e-3 { (dx / d, dz / d) } else { (1.0, 0.0) };
        self.v = [v.0 * 0.9 + nx * sp * 0.45, (sp * lift + rnd()).min(6.5), v.1 * 0.9 + nz * sp * 0.45]; self.w = [(rnd() - 0.5) * 22.0, (rnd() - 0.5) * 10.0, (rnd() - 0.5) * 22.0]; self.rest = false; let first = !self.down; self.down = true; first
    }
    fn step(&mut self, walls: &[Collider], dt: f32) {
        if self.rest { return; } self.v[1] -= 9.8 * dt; for i in 0..3 { self.p[i] += self.v[i] * dt; self.a[i] += self.w[i] * dt; } let lie = self.r;
        if self.p[1] < lie { self.p[1] = lie; if self.v[1] < -0.9 { audio::garage_sfx(if self.part.starts_with("can") { "tin" } else { "cushion" }); } self.v[1] *= -0.36; self.v[0] *= 0.72; self.v[2] *= 0.72; for w in &mut self.w { *w *= 0.6; } let q = (self.a[0] / (PI / 2.0)).round(); let q = if q as i32 % 2 == 0 { q + 1.0 } else { q }; self.a[0] += (q * PI / 2.0 - self.a[0]) * 0.35; self.a[2] *= 0.8;
            if self.v[0].hypot(self.v[2]) < 0.12 && self.v[1].abs() < 0.3 { self.rest = true; self.a[0] = q * PI / 2.0; self.a[2] = 0.0; } }
        for w in walls { let (qx, qz) = (clamp(self.p[0], w.x0, w.x1), clamp(self.p[2], w.z0, w.z1)); let (dx, dz) = (self.p[0] - qx, self.p[2] - qz); let d = dx.hypot(dz); if d < self.r && d > 1e-5 && self.p[1] < 1.2 { self.p[0] = qx + dx / d * self.r; self.p[2] = qz + dz / d * self.r; let n = (dx / d, dz / d); let into = self.v[0] * n.0 + self.v[2] * n.1; if into < 0.0 { self.v[0] -= n.0 * into * 1.5; self.v[2] -= n.1 * into * 1.5; } } }
    }
    fn reset(&mut self) { self.p = self.home.0; self.v = [0.0; 3]; self.a = [0.0; 3]; self.w = [0.0; 3]; self.down = false; self.rest = true; }
}
struct Mark { a: V3, b: V3, k: f32 }
struct Smoke { p: V3, r: f32, t: f32 }

/// The ramps for the monster truck: place and the way up.
pub const RAMPS: [(V3, f32); 2] = [([0.6, 0.0, -10.4], 0.0), ([-3.0, 0.0, -0.9], 0.6)];
const CANS: [(f32, f32); 12] = [(-0.9, 0.05), (4.9, -3.0), (-4.4, 1.2), (-2.9, -6.9), (-3.0, 5.2), (6.2, 4.9), (-7.6, 5.0), (0.4, -11.6), (0.75, -11.6), (0.58, -11.95), (-3.3, -15.8), (3.6, -13.4)];
pub struct Drive {
    pub car: Wheels, pub rc: Wheels, pub props: Vec<Prop>, marks: Vec<Mark>, smoke: Vec<Smoke>, last: Option<[V3; 2]>,
    /// the car's cover: 0 = on, 1 = lying behind it
    pub cover: f32, pub off: bool, pub lights: bool, pub under: usize, bounce: f32, bounce_v: f32, tip: f32, tip_v: f32, side: f32, side_v: f32, pub chase: bool, revs: f32, skid: f32, cam_yaw: f32, look: (f32, f32), clock: Option<f32>, spin: f32,
}
impl Default for Drive {
    fn default() -> Self {
        let mut props = vec![]; for (i, (x, z)) in CANS.into_iter().enumerate() { props.push(Prop::new(["can0", "can1", "can2"][i % 3], [x, 0.075, z], 0.04, 0.15)); }
        for (x, z) in [(-14.0f32, -22.5f32), (-9.0, -27.0), (-3.0, -25.0), (3.0, -25.0), (9.0, -22.5), (14.0, -27.0), (20.0, -25.0), (-20.0, -25.0)] { props.push(Prop::new("cone", [x, 0.0, z], 0.16, 0.45)); }
        for (x, z) in [(-27.0f32, -24.4f32), (-27.7, -25.0), (-27.0, -25.6), (27.0, -24.6), (27.6, -25.4)] { props.push(Prop::new("box", [x, 0.25, z], 0.28, 0.5)); }
        Drive { car: Wheels::at(room::CAR.0, room::CAR.1, 0.0), rc: Wheels::at(-8.2, -1.95, 1.2), props, marks: vec![], smoke: vec![], last: None, cover: 0.0, off: false, lights: false, under: 0, bounce: 0.0, bounce_v: 0.0, tip: 0.0, tip_v: 0.0, side: 0.0, side_v: 0.0, chase: true, revs: 0.0, skid: 0.0, cam_yaw: 0.0, look: (0.0, 0.0), clock: None, spin: 0.0 }
    }
}
pub const GLOWS: [Option<V3>; 5] = [None, Some([0.1, 0.5, 1.0]), Some([1.0, 0.08, 0.6]), Some([0.2, 1.0, 0.3]), Some([1.0, 0.45, 0.05])];
impl Drive {
    pub fn cans_left(&self) -> usize { self.props[..12].iter().filter(|p| !p.down).count() }
    /// Where the car stands, for things that must not walk through it.
    pub fn car_box(&self) -> [(f32, f32, f32); 3] { let f = self.car.fwd(); [-1.35f32, 0.0, 1.35].map(|s| (self.car.p[0] + f.0 * s, self.car.p[2] + f.1 * s, 0.95)) }
    /// Runs whether or not anyone drives: cover, springs, props, smoke.
    pub fn idle(&mut self, walls: &[Collider], dt: f32) {
        if self.off { self.cover = (self.cover + dt * 0.75).min(1.0); }
        for (p, v, k) in [(&mut self.bounce, &mut self.bounce_v, 160.0f32), (&mut self.tip, &mut self.tip_v, 130.0), (&mut self.side, &mut self.side_v, 130.0)] { *v += (-*p * k - *v * 5.5) * dt; *p += *v * dt; }
        for p in &mut self.props { p.step(walls, dt); } for s in &mut self.smoke { s.t += dt; s.r += dt * 0.9; s.p[1] += dt * 0.5; } self.smoke.retain(|s| s.t < 1.3); for m in &mut self.marks { m.k -= dt * 0.012; } self.marks.retain(|m| m.k > 0.0);
    }
    pub fn hop(&mut self, side: f32) { audio::garage_sfx("hop"); self.bounce_v += 1.9; self.tip_v += (rnd() - 0.5) * 0.9 + 0.35; self.side_v += side * 1.3; }
    pub fn enter_car(&mut self) { self.cam_yaw = self.car.yaw; self.look = (0.0, 0.0); self.revs = 0.0; }
    pub fn enter_rc(&mut self, x: &mut Cx) { self.cam_yaw = self.rc.yaw; for p in &mut self.props[..12] { p.reset(); } self.clock = Some(0.0); let _ = x; }
    pub fn leave(&mut self) { audio::garage_motor(60.0, 0.0); self.clock = None; self.last = None; }
    fn trail(&mut self, a: V3, b: V3, slip: f32, big: bool) {
        if slip > 0.42 { if let Some(l) = self.last { for (p, q) in [(l[0], a), (l[1], b)] { if (p[0] - q[0]).hypot(p[2] - q[2]) < 1.5 { self.marks.push(Mark { a: p, b: q, k: slip.min(1.0) }); } } if self.marks.len() > 500 { let n = self.marks.len() - 500; self.marks.drain(..n); } } self.last = Some([a, b]); if big && rnd() < 0.5 { self.smoke.push(Smoke { p: [a[0], 0.2, a[2]], r: 0.3, t: 0.0 }); self.smoke.push(Smoke { p: [b[0], 0.2, b[2]], r: 0.3, t: 0.0 }); } } else { self.last = None; }
    }
    pub fn step_car(&mut self, x: &mut Cx, walls: &[Collider], dt: f32) {
        let was = self.car.v; let gas = x.pad.mv.1; let turn = x.pad.mv.0; let brake = x.pad.brake; self.car.step(&CAR, gas, turn, brake, 1.0, walls, &[], dt);
        self.car.p[0] = clamp(self.car.p[0], -34.0, 34.0); self.car.p[2] = clamp(self.car.p[2], -28.0, 7.0); let f = self.car.fwd(); let sp = self.car.speed();
        let back = |s: f32| [self.car.p[0] - f.0 * 1.42 - f.1 * 0.84 * s, 0.013, self.car.p[2] - f.1 * 1.42 + f.0 * 0.84 * s]; let (a, b) = (back(-1.0), back(1.0)); self.trail(a, b, self.car.slip * if sp.abs() > 1.0 || gas.abs() > 0.5 { 1.0 } else { 0.0 }, true);
        self.skid -= dt; if self.car.slip > 0.6 && self.skid <= 0.0 { self.skid = 0.3; audio::garage_sfx("skid"); }
        self.revs += ((sp.abs() / CAR.top * 0.8 + gas.max(0.0) * 0.35 + self.car.slip * 0.15).min(1.25) - self.revs) * (dt * 5.0).min(1.0); let gear = (sp.abs() / 5.2).fract() * 0.4; audio::garage_motor(46.0 + 90.0 * self.revs * (0.75 + gear), 0.07 + 0.09 * gas.abs());
        if self.car.turned.abs() > TAU { self.car.turned = 0.0; self.spin += 1.0; audio::garage_sfx("cheer"); x.book.win("DONUTS"); x.say(["DONUT!", "ANOTHER ONE!", "That lawn had it coming.", "Somewhere, a motorcade is jealous."][(self.spin as usize - 1) % 4], "#ffd34d", 2.5); }
        let mut n = 0; for p in &mut self.props { for s in [-1.0f32, 0.0, 1.0] { if p.knock(self.car.p[0] + f.0 * 1.35 * s, 0.2, self.car.p[2] + f.1 * 1.35 * s, 0.95, self.car.v, 0.35) { n += 1; } } } if n > 0 { audio::garage_sfx("thud"); }
        if (was.0 - self.car.v.0).hypot(was.1 - self.car.v.1) > 2.5 { self.hop(0.0); }
        if x.pad.click { audio::garage_sfx("horn"); } use crate::plat::KeyCode as K;
        if x.pad.key(K::KeyF) { self.lights = !self.lights; audio::garage_sfx("click"); } if x.pad.key(K::KeyH) { self.hop((rnd() - 0.5) * 2.0); } if x.pad.key(K::KeyC) { self.chase = !self.chase; } if x.pad.key(K::KeyG) { self.under = (self.under + 1) % GLOWS.len(); audio::garage_sfx("click"); }
        self.look.0 = clamp(self.look.0 + x.pad.look.0, -2.6, 2.6); self.look.1 = clamp(self.look.1 - x.pad.look.1, -0.7, 0.6); if sp.abs() > 2.0 && x.pad.look.0.abs() < 1e-4 { self.look.0 *= 1.0 - (dt * 1.2).min(1.0); self.look.1 *= 1.0 - (dt * 1.2).min(1.0); }
        self.cam_yaw = wrap(self.cam_yaw + wrap(self.car.yaw - self.cam_yaw) * (dt * 3.6).min(1.0));
    }
    pub fn step_rc(&mut self, x: &mut Cx, walls: &[Collider], dt: f32) {
        self.rc.step(&RC, x.pad.mv.1, x.pad.mv.0, x.pad.brake, 1.0, walls, &RAMPS, dt); self.rc.p[0] = clamp(self.rc.p[0], -10.2, 10.4); self.rc.p[2] = clamp(self.rc.p[2], -28.5, 7.8); let f = self.rc.fwd(); let sp = self.rc.speed();
        audio::garage_motor(180.0 + 420.0 * sp.abs() / RC.top + 60.0 * x.pad.mv.1.abs(), 0.018 + 0.02 * x.pad.mv.1.abs()); if x.pad.click { audio::garage_sfx("beep"); }
        let mut n = 0; for (i, p) in self.props.iter_mut().enumerate() { if p.knock(self.rc.p[0] + f.0 * 0.12, self.rc.p[1] + 0.07, self.rc.p[2] + f.1 * 0.12, 0.2, self.rc.v, if i < 12 { 0.6 } else { 0.1 }) && i < 12 { n += 1; } }
        if n > 0 { audio::garage_sfx("tin"); let left = self.cans_left(); if left == 0 { let t = self.clock.take().unwrap_or(0.0); let rec = x.book.score("cans", (t * 10.0).round() / 10.0); audio::garage_sfx("win"); x.book.win("CAN CRUSHER"); x.say(format!("EVERY CAN in {t:.1} seconds{}", if rec { ". New record!" } else { "." }), "#ffd34d", 5.0); } else { x.say(format!("CLANG! {left} to go."), "#ffe6a0", 1.6); } }
        if let Some(t) = &mut self.clock { *t += dt; } if self.rc.slip > 0.7 && rnd() < 0.3 { let p = self.rc.p; self.smoke.push(Smoke { p: [p[0], 0.05, p[2]], r: 0.05, t: 0.4 }); }
        self.cam_yaw = wrap(self.cam_yaw + wrap(self.rc.yaw - self.cam_yaw) * (dt * 5.0).min(1.0)); self.look.0 = clamp(self.look.0 + x.pad.look.0, -PI, PI); if x.pad.look.0.abs() < 1e-4 && sp.abs() > 0.5 { self.look.0 *= 1.0 - (dt * 2.0).min(1.0); }
    }
    pub fn cam_car(&self) -> Cam {
        let c = &self.car; let f = c.fwd();
        if self.chase { let y = self.cam_yaw + self.look.0; let h = 1.95 - self.look.1 * 1.2; let d = 5.4; let mut e = [c.p[0] - y.sin() * d, h, c.p[2] + y.cos() * d]; // keep the camera on this side of the garage wall while the car is inside
            if c.p[2] > -room::RD { e[2] = e[2].min(room::RD - 0.6); e[0] = clamp(e[0], -room::RW + 0.5, room::RW - 0.5); } Cam { e, yaw: (c.p[0] + f.0 * 0.6 - e[0]).atan2(-(c.p[2] + f.1 * 0.6 - e[2])), pitch: -0.19 + self.look.1 * 0.22, fov: 68.0 + c.speed().abs() * 0.7 } }
        else { let (s, k) = c.yaw.sin_cos(); let l = |x: f32, z: f32| [c.p[0] + k * x - s * z, 0.0, c.p[2] + s * x + k * z]; let q = l(-0.38, 0.36); Cam { e: [q[0], 1.19 + self.bounce * 0.8, q[2]], yaw: c.yaw + self.look.0, pitch: -0.10 + self.look.1 + c.dive, fov: 76.0 } }
    }
    pub fn cam_rc(&self) -> Cam { let c = &self.rc; let y = self.cam_yaw + self.look.0; let d = 1.35; let mut e = [c.p[0] - y.sin() * d, c.p[1] * 0.6 + 0.62, c.p[2] + y.cos() * d]; if c.p[2] > -room::RD { e[2] = e[2].min(room::RD - 0.2); e[0] = clamp(e[0], -room::RW + 0.2, room::RW - 0.2); } Cam { e, yaw: (c.p[0] - e[0]).atan2(-(c.p[2] - e[2])), pitch: -0.27, fov: 72.0 } }
    pub fn draw(&self, mv: &mut Moving, parts: &mut Vec<(&'static str, M4)>, t: f32) {
        let c = &self.car; let m = c.matrix(self.bounce, self.tip, self.side); parts.push(("car", m)); if self.lights { parts.push(("beam", m)); }
        for (i, (x, z)) in [(-0.84f32, -1.42f32), (0.84, -1.42), (-0.84, 1.42), (0.84, 1.42)].into_iter().enumerate() { let (s, k) = c.yaw.sin_cos(); let p = [c.p[0] + k * x - s * z, 0.335, c.p[2] + s * x + k * z]; let turn = if i < 2 { c.steer } else { 0.0 }; parts.push(("wheel", t2(&pose(p, -c.yaw - turn + if x < 0.0 { PI } else { 0.0 }, 0.0, 0.0), &crate::set3d::sets::rx(if x < 0.0 { c.roll / 0.33 } else { -c.roll / 0.33 })))); }
        for (x, z, r) in self.car_box() { blob(&mut mv.glass, x, 0.016, z, r * 1.45, 0.62); }
        if self.cover < 1.0 { let k = self.cover; let e = k * k * (3.0 - 2.0 * k); let (s, q) = c.yaw.sin_cos(); let back = e * 3.0; let mut m = pose([c.p[0] - s * back, 0.015, c.p[2] + q * back], -c.yaw, 0.0, 0.0); for i in 0..3 { m[4 + i] *= 1.0 - 0.93 * e; m[8 + i] *= 1.0 - 0.45 * e; } parts.push(("cover", m)); }
        else { let mut m = pose([4.6, 0.015, -3.75], 0.5, 0.0, 0.0); for i in 0..3 { m[4 + i] *= 0.12; m[8 + i] *= 0.22; m[i] *= 0.5; } parts.push(("cover", m)); }
        // headlights and the glow underneath
        let f = c.fwd(); let y = 0.62 + self.bounce;
        if self.lights { for s in [-0.62f32, 0.62] { let p = [c.p[0] + f.0 * 2.3 - f.1 * s, y, c.p[2] + f.1 * 2.3 + f.0 * s]; orb(&mut mv.glow, p, 0.55, [1.0, 0.92, 0.72], 0.9); cone(&mut mv.beam, p, [p[0] + f.0 * 8.0, 0.1, p[2] + f.1 * 8.0], 0.1, 1.5, [1.0, 0.9, 0.7], 0.20); } for (d, k, r) in [(4.4f32, 4.6f32, 6.5f32), (8.6, 4.0, 8.5)] { mv.lamps.push(Lamp { p: [c.p[0] + f.0 * d, 1.3, c.p[2] + f.1 * d], r, c: [1.0, 0.9, 0.68], k, fx: Fx::Steady, ph: 0.0 }); } }
        if let Some(k) = GLOWS[self.under] { mv.lamps.push(Lamp { p: [c.p[0], 0.22, c.p[2]], r: 3.4, c: k, k: 3.0 + 0.6 * (t * 6.0).sin(), fx: Fx::Steady, ph: 0.0 }); for i in -2..=2 { let s = i as f32 * 0.85; for q in [-0.95f32, 0.95] { orb(&mut mv.glow, [c.p[0] + f.0 * s - f.1 * q, 0.10, c.p[2] + f.1 * s + f.0 * q], 0.7, k, 0.35); } } }
        // the monster truck
        let r = &self.rc; parts.push(("rc", r.matrix(0.0, 0.0, 0.0))); for (x, z) in [(-0.17f32, -0.17f32), (0.17, -0.17), (-0.17, 0.17), (0.17, 0.17)] { let (s, k) = r.yaw.sin_cos(); let p = [r.p[0] + k * x - s * z, r.p[1] + 0.095 - z * r.pitch, r.p[2] + s * x + k * z]; parts.push(("rcwheel", t2(&pose(p, -r.yaw - if z < 0.0 { r.steer } else { 0.0 }, 0.0, 0.0), &crate::set3d::sets::rx(-r.roll / 0.095)))); } blob(&mut mv.glass, r.p[0], 0.015, r.p[2], 0.32, 0.6 / (1.0 + r.p[1] * 3.0));
        for (p, a) in RAMPS { parts.push(("ramp", pose(p, a, 0.0, 0.0))); }
        for p in &self.props { let up = p.part == "cone"; parts.push((p.part, pose(if up && p.rest && !p.down { p.p } else { [p.p[0], p.p[1], p.p[2]] }, p.a[1], p.a[0], p.a[2]))); blob(&mut mv.glass, p.p[0], 0.012, p.p[2], p.r * 1.8, 0.55); let _ = p.h; }
        // rubber on the road, smoke off the tyres
        let st = mv.glass.d.len(); for m in &self.marks { let (dx, dz) = (m.b[0] - m.a[0], m.b[2] - m.a[2]); let l = dx.hypot(dz).max(1e-4); let (nx, nz) = (-dz / l * 0.09, dx / l * 0.09); let y = 0.014; mv.glass.quad([m.a[0] - nx, y, m.a[2] - nz], [m.b[0] - nx, y, m.b[2] - nz], [m.b[0] + nx, y, m.b[2] + nz], [m.a[0] + nx, y, m.a[2] + nz], [0.01, 0.01, 0.012, 0.55 * m.k]); } stamp(&mut mv.glass, st, PLAIN, 0.0);
        for s in &self.smoke { orb(&mut mv.glow, s.p, s.r, [0.55, 0.58, 0.66], 0.16 * (1.0 - s.t / 1.3)); }
    }
    pub fn hud(&self, c: &mut Ctx, rc: bool, best: f32) {
        if rc { super::fun::score(c, "MONSTER TRUCK", &[("CANS LEFT", self.cans_left().to_string()), ("TIME", self.clock.map(|t| format!("{t:.1}")).unwrap_or("-".into())), ("BEST", if best > 0.0 { format!("{best:.1}s") } else { "-".into() })]); super::fun::hint(c, "WASD: DRIVE   •   SHIFT: HANDBRAKE   •   CLICK: BEEP   •   Q: STOP"); }
        else { super::fun::score(c, "THE CAR", &[("SPEED", format!("{:.0} km/h", self.car.speed().abs() * 7.0)), ("LIGHTS", if self.lights { "ON" } else { "OFF" }.into())]); super::fun::hint(c, "WASD: DRIVE  •  SHIFT: HANDBRAKE  •  CLICK: HORN  •  F: LIGHTS  •  G: GLOW  •  H: HYDRAULICS  •  C: CAMERA  •  Q: GET OUT"); }
    }
}
/// Extra shapes this file needs.
pub fn parts(p: &mut dyn FnMut(&'static str, &mut dyn FnMut(&mut MB))) {
    use crate::set3d::sets::{bevel, tube, CLOTH};
    p("cone", &mut |m| { let s = m.d.len(); m.b(-0.17, 0.0, -0.17, 0.17, 0.03, 0.17, hx("#e8601a")); tube(m, 0.0, 0.03, 0.0, 0.13, 0.025, 0.45, 16, hx("#f0701f"), true); tube(m, 0.0, 0.2, 0.0, 0.096, 0.072, 0.1, 16, hx("#f4f0e6"), false); stamp(m, s, PLAIN, 0.0); });
    p("box", &mut |m| { let s = m.d.len(); bevel(m, -0.25, -0.25, -0.25, 0.25, 0.25, 0.25, 0.012, hx("#a8794a")); stamp(m, s, CLOTH, 0.0); let s = m.d.len(); m.b(-0.252, -0.03, -0.252, 0.252, 0.03, 0.252, hx("#d8c08a")); stamp(m, s, PLAIN, 0.0); });
}
