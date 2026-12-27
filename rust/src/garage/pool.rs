// HIGH OFFICE — THE GARAGE: nine-ball practice on the pool table. Real ball physics (rolling friction, cushions, pockets),
// an aiming line, and one control: hold to draw the cue back, let go to shoot.
use super::fun::{clamp, Cam, Cx};
use super::room::{self, POOL};
use crate::audio;
use crate::gfx::Ctx;
use crate::set3d::sets::{stamp, EMIT};
use crate::set3d::{Moving, V3};
use super::engine::{hx, ident, mul, M4, MB};

/// Ball radius (a touch bigger than life, so you can see them).
pub const R: f32 = 0.031;
pub const COLS: [&str; 10] = ["#fbf8ee", "#f2c21f", "#1f4fb8", "#d42a2a", "#6a2f9e", "#f07a1a", "#1f7a44", "#7a1f24", "#15151a", "#f2c21f"];
#[derive(Clone, Copy)]
struct Ball { x: f32, z: f32, vx: f32, vz: f32, on: bool, rot: M4, fall: f32 }
pub struct Pool { balls: [Ball; 10], aim: f32, tilt: f32, pull: f32, dir: f32, pub shots: u32, pots: u32, run: u32, wait: f32, over: bool, moving: bool, shot_pots: u32, scratch: bool }
impl Default for Pool { fn default() -> Self { let b = Ball { x: 0.0, z: 0.0, vx: 0.0, vz: 0.0, on: true, rot: ident(), fall: 0.0 }; let mut p = Pool { balls: [b; 10], aim: 0.0, tilt: 0.42, pull: 0.0, dir: 1.0, shots: 0, pots: 0, run: 0, wait: 0.0, over: false, moving: false, shot_pots: 0, scratch: false }; p.rack(); p } }
impl Pool {
    pub fn rack(&mut self) {
        let s = R * 2.02; let mut k = 1; const ORDER: [usize; 9] = [1, 5, 3, 7, 9, 2, 6, 8, 4]; let mut place = vec![];
        for (row, n) in [1, 2, 3, 2, 1].into_iter().enumerate() { for i in 0..n { place.push((0.62 + row as f32 * s * 0.87, (i as f32 - (n - 1) as f32 / 2.0) * s)); } }
        for b in &mut self.balls { *b = Ball { x: 0.0, z: 0.0, vx: 0.0, vz: 0.0, on: true, rot: ident(), fall: 0.0 }; } self.balls[0].x = -0.68;
        for (x, z) in place { let i = ORDER[k - 1]; self.balls[i].x = x; self.balls[i].z = z; k += 1; }
        self.shots = 0; self.pots = 0; self.run = 0; self.over = false; self.moving = false; self.aim = 0.0;
    }
    /// One slice of time for every ball. Returns how hard the loudest knock was.
    fn slice(&mut self, h: f32) -> f32 {
        let (hl, hw) = (POOL.2, POOL.3); let mut loud = 0.0f32; let mut edge = false;
        for b in self.balls.iter_mut().filter(|b| b.on) {
            let v = (b.vx * b.vx + b.vz * b.vz).sqrt(); if v < 0.012 { b.vx = 0.0; b.vz = 0.0; continue; }
            let k = ((v - 0.42 * h - v * 0.10 * h) / v).max(0.0); b.vx *= k; b.vz *= k; b.x += b.vx * h; b.z += b.vz * h;
            let a = v * h / R; let ax = [b.vz / v, 0.0, -b.vx / v]; b.rot = mul(&spin(ax, a), &b.rot);
            // cushions, open where the pockets are
            if b.x.abs() > hl - R && b.z.abs() < hw - 0.055 && b.vx * b.x > 0.0 { b.vx *= -0.80; b.vz *= 0.96; b.x = (hl - R) * b.x.signum(); edge = true; }
            if b.z.abs() > hw - R && b.x.abs() < hl - 0.055 && b.x.abs() > 0.052 && b.vz * b.z > 0.0 { b.vz *= -0.80; b.vx *= 0.96; b.z = (hw - R) * b.z.signum(); edge = true; }
        }
        for i in 0..10 { for j in i + 1..10 {
            let (a, b) = (self.balls[i], self.balls[j]); if !a.on || !b.on { continue; }
            let (dx, dz) = (b.x - a.x, b.z - a.z); let d = (dx * dx + dz * dz).sqrt(); if d >= R * 2.0 || d < 1e-6 { continue; }
            let (nx, nz) = (dx / d, dz / d); let push = (R * 2.0 - d) / 2.0; let rel = (a.vx - b.vx) * nx + (a.vz - b.vz) * nz;
            self.balls[i].x -= nx * push; self.balls[i].z -= nz * push; self.balls[j].x += nx * push; self.balls[j].z += nz * push;
            if rel > 0.0 { let q = rel * 0.975; self.balls[i].vx -= nx * q; self.balls[i].vz -= nz * q; self.balls[j].vx += nx * q; self.balls[j].vz += nz * q; loud = loud.max(rel); }
        } }
        for (i, b) in self.balls.iter_mut().enumerate().filter(|(_, b)| b.on) {
            for (px, pz) in room::pockets() { if (b.x - px).powi(2) + (b.z - pz).powi(2) < 0.066 * 0.066 || b.x.abs() > hl + 0.05 || b.z.abs() > hw + 0.05 {
                b.on = false; b.fall = 0.35; b.vx = 0.0; b.vz = 0.0; b.x = px; b.z = pz; audio::garage_sfx("pocket"); if i == 0 { self.scratch = true; } else { self.shot_pots += 1; self.pots += 1; } break;
            } }
        }
        if edge && loud < 0.1 { loud = loud.max(-1.0); audio::garage_sfx("cushion"); } loud
    }
    pub fn step(&mut self, x: &mut Cx, dt: f32, active: bool) {
        for b in &mut self.balls { b.fall = (b.fall - dt).max(0.0); }
        if self.moving {
            let mut loud = 0.0f32; for _ in 0..10 { loud = loud.max(self.slice(dt / 10.0)); } if loud > 0.9 { audio::garage_sfx("clack"); } else if loud > 0.06 { audio::garage_sfx("clack2"); }
            if self.balls.iter().all(|b| !b.on || (b.vx == 0.0 && b.vz == 0.0)) { self.moving = false; self.settle(x); }
            return;
        }
        if !active { return; }
        if self.over { self.wait -= dt; if self.wait <= 0.0 { self.rack(); x.say("Racked and ready.", "#b8ffcc", 2.5); } return; }
        if !self.balls[0].on { self.balls[0] = Ball { x: -0.68, z: 0.0, vx: 0.0, vz: 0.0, on: true, rot: ident(), fall: 0.0 }; while self.balls[1..].iter().any(|b| b.on && (b.x - self.balls[0].x).hypot(b.z - self.balls[0].z) < R * 2.1) { self.balls[0].z += 0.02; } }
        self.aim += x.pad.look.0 * 0.45 + x.pad.mv.0 * dt * 0.5; self.tilt = clamp(self.tilt - x.pad.look.1 * 0.6 + x.pad.mv.1 * dt * 0.7, 0.16, 1.25);
        if x.pad.held { self.pull += dt * 0.95 * self.dir; if self.pull > 1.0 { self.pull = 1.0; self.dir = -1.0; } if self.pull < 0.04 && self.dir < 0.0 { self.pull = 0.04; self.dir = 1.0; } }
        else if self.pull > 0.0 {
            let v = 0.35 + 4.6 * self.pull * self.pull.sqrt(); self.balls[0].vx = self.aim.cos() * v; self.balls[0].vz = self.aim.sin() * v; self.moving = true; self.shots += 1; self.shot_pots = 0; self.scratch = false; self.pull = 0.0; self.dir = 1.0; audio::garage_sfx("clack");
        }
    }
    fn settle(&mut self, x: &mut Cx) {
        if self.scratch { self.shots += 1; self.run = 0; x.say("Scratch! One shot penalty.", "#ff8a8a", 3.0); }
        else if self.shot_pots > 0 { self.run += self.shot_pots; let m = match self.shot_pots { 1 if self.run > 2 => format!("{} in a row!", self.run), 1 => "Nice pot.".into(), 2 => "TWO at once! Filibuster that.".into(), n => format!("{n} BALLS! The table resigns.") }; x.say(m, "#b8ffcc", 2.5); }
        else { self.run = 0; }
        if self.balls[1..].iter().all(|b| !b.on) {
            self.over = true; self.wait = 4.0; let rec = x.book.score("pool", self.shots as f32); audio::garage_sfx("win"); x.book.win("POOL SHARK");
            x.say(format!("TABLE CLEARED in {} shots{}", self.shots, if rec { ". New record!" } else { "." }), "#ffd34d", 5.0);
        }
    }
    pub fn leave(&mut self) { self.pull = 0.0; self.dir = 1.0; }
    fn at(&self, i: usize) -> V3 { let b = &self.balls[i]; [POOL.0 + b.x, POOL.4 + R - if b.on { 0.0 } else { 0.35 - b.fall }, POOL.1 + b.z] }
    pub fn cam(&self) -> Cam {
        let b = self.at(0); let (s, c) = self.aim.sin_cos();
        if self.moving || self.over || !self.balls[0].on { return Cam { e: [POOL.0, 2.15, POOL.1 + 1.45], yaw: 0.0, pitch: -0.78, fov: 62.0 }; }
        let d = 0.42 + self.tilt * 0.75; let (h, back) = (self.tilt.sin() * d + 0.08, self.tilt.cos() * d + 0.18);
        Cam { e: [b[0] - c * back, b[1] + h, b[2] - s * back], yaw: c.atan2(-s), pitch: -(h / (back + 0.55)).atan(), fov: 62.0 }
    }
    pub fn draw(&self, mv: &mut Moving, parts: &mut Vec<(&'static str, M4)>, active: bool) {
        const NAMES: [&str; 10] = ["pb0", "pb1", "pb2", "pb3", "pb4", "pb5", "pb6", "pb7", "pb8", "pb9"];
        for (i, b) in self.balls.iter().enumerate() { if !b.on && b.fall <= 0.0 { continue; } let p = self.at(i); let mut m = b.rot; m[12] = p[0]; m[13] = p[1]; m[14] = p[2]; parts.push((NAMES[i], m)); if b.on { room::blob(&mut mv.glass, p[0], POOL.4 + 0.002, p[2], R * 1.9, 0.75); } }
        if !active || self.over { return; }
        let b = self.at(0); let (s, c) = self.aim.sin_cos();
        let back = R + 0.008 + self.pull * 0.24;
        if self.moving { return; }
        parts.push(("cue", room::pose([b[0] - c * back, b[1] + 0.012, b[2] - s * back], (-c).atan2(-s), -0.075, 0.0)));
        // aiming line: to the first ball or cushion, then where that ball will go
        let (x, z) = (self.balls[0].x, self.balls[0].z); let mut hit: Option<(f32, usize)> = None;
        for (i, q) in self.balls.iter().enumerate().skip(1).filter(|q| q.1.on) { let (dx, dz) = (q.x - x, q.z - z); let along = dx * c + dz * s; if along <= 0.0 { continue; } let off2 = dx * dx + dz * dz - along * along; let rr = 4.0 * R * R; if off2 < rr { let d = along - (rr - off2).sqrt(); if hit.map(|h| d < h.0).unwrap_or(true) { hit = Some((d, i)); } } }
        let mut wall = 9.0f32; if c.abs() > 1e-4 { wall = wall.min(((POOL.2 - R) * c.signum() - x) / c); } if s.abs() > 1e-4 { wall = wall.min(((POOL.3 - R) * s.signum() - z) / s); }
        let len = hit.map(|h| h.0).unwrap_or(wall).min(wall); let y = POOL.4 + 0.003; let st = mv.o.d.len();
        let dash = |m: &mut MB, x0: f32, z0: f32, c: f32, s: f32, l: f32, k: [f32; 4]| { let mut d = 0.05f32; while d < l { let e = (d + 0.028).min(l); let (nx, nz) = (-s * 0.0032, c * 0.0032); let q = |t: f32, k: f32| [POOL.0 + x0 + c * t + nx * k, y, POOL.1 + z0 + s * t + nz * k]; m.quad(q(d, -1.0), q(e, -1.0), q(e, 1.0), q(d, 1.0), k); d += 0.05; } };
        dash(&mut mv.o, x, z, c, s, len, hx("#ffffff"));
        if let Some((d, i)) = hit.filter(|h| h.0 < wall) { let (gx, gz) = (x + c * d, z + s * d); let q = &self.balls[i]; let (nx, nz) = ((q.x - gx) / (2.0 * R), (q.z - gz) / (2.0 * R)); dash(&mut mv.o, q.x, q.z, nx, nz, 0.42, hx("#ffd34d")); room::torus(&mut mv.o, [POOL.0 + gx, y, POOL.1 + gz], R, 0.0022, 1, 18, hx("#ffffff")); }
        stamp(&mut mv.o, st, EMIT, 1.1);
    }
    pub fn hud(&self, c: &mut Ctx, best: f32) {
        super::fun::power(c, self.pull, "HOLD TO DRAW BACK, LET GO TO SHOOT", None);
        let left = self.balls[1..].iter().filter(|b| b.on).count(); super::fun::score(c, "POOL", &[("SHOTS", self.shots.to_string()), ("LEFT", left.to_string()), ("BEST", if best > 0.0 { format!("{} shots", best) } else { "-".into() })]);
    }
}
/// Turn about an axis.
fn spin(a: V3, t: f32) -> M4 { let (s, c) = t.sin_cos(); let k = 1.0 - c; let [x, y, z] = a; [c + x * x * k, y * x * k + z * s, z * x * k - y * s, 0.0, x * y * k - z * s, c + y * y * k, z * y * k + x * s, 0.0, x * z * k + y * s, y * z * k - x * s, c + z * z * k, 0.0, 0.0, 0.0, 0.0, 1.0] }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garage::{book::Book, fun::Pad};
    #[test]
    fn balls_stay_on_the_table_until_it_is_clear() {
        crate::gfx::seed_rng(21); let mut p = Pool::default(); let mut b = Book::default(); let (mut shots, mut done) = (0, false);
        for shot in 0..400 {
            if p.over { done = true; break; } shots = shot; // aim at the nearest ball, a little off, full power
            if !p.balls[0].on { let pad = Pad::default(); let mut x = Cx { t: 0.0, pad: &pad, book: &mut b, out: vec![], drunk: 0.0 }; p.step(&mut x, 1.0 / 60.0, true); }
            let c = p.balls[0]; if let Some(n) = p.balls[1..].iter().filter(|q| q.on).min_by(|a, e| (a.x - c.x).hypot(a.z - c.z).total_cmp(&(e.x - c.x).hypot(e.z - c.z))) { p.aim = (n.z - c.z).atan2(n.x - c.x) + (crate::gfx::rnd() - 0.5) * 0.06; }
            for i in 0..3000 { let pad = Pad { held: i < 40, ..Default::default() }; let mut x = Cx { t: 0.0, pad: &pad, book: &mut b, out: vec![], drunk: 0.0 }; p.step(&mut x, 1.0 / 60.0, true); for q in p.balls.iter().filter(|q| q.on) { assert!(q.x.abs() < POOL.2 + 0.06 && q.z.abs() < POOL.3 + 0.06 && q.x.is_finite(), "a ball left the table"); } if i > 41 && !p.moving { break; } }
            assert!(!p.moving, "the balls never stop");
        }
        assert!(done, "never cleared in {shots}"); assert!(b.has(0) && b.best("pool") > 0.0);
    }
}
