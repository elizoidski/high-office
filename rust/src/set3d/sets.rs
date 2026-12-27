// HIGH OFFICE — the sets themselves: seven fight locations built from boxes, tubes and painted panels.
// Units: 1 = 100 game pixels. The fighters stand on y = 0 along z = 0, x runs 0..20; the camera looks toward -z.
// Every wall, sign, poster and prop is made here in code: there are no picture or model files.
use std::f32::consts::{PI, TAU};

use super::{Build, Fan, Fx, Lamp, Mood, Moving, Sky, TexSet, Uv, V3};
use crate::garage::engine::{hx, hxa, mul, tex_params, M4, MB};
use crate::gfx::*;
use crate::roster::{self, DrawOpts};

pub const ATLAS: u32 = 2048;
// materials (see SET_FS)
pub(crate) const PLAIN: f32 = 0.0; pub(crate) const CONCRETE: f32 = 1.0; pub(crate) const WOOD: f32 = 2.0; pub(crate) const METAL: f32 = 3.0; pub(crate) const TILE: f32 = 4.0; pub(crate) const CLOTH: f32 = 5.0; pub(crate) const ROCK: f32 = 6.0; pub(crate) const SAND: f32 = 7.0;
pub(crate) const EMIT: f32 = 8.0; pub(crate) const TOWER: f32 = 9.0; pub(crate) const LEAF: f32 = 10.0; pub(crate) const LED: f32 = 11.0; pub(crate) const DARKGLASS: f32 = 12.0; pub(crate) const WATER: f32 = 13.0; pub(crate) const GLOSS: f32 = 14.0; pub(crate) const NEON: f32 = 15.0; pub(crate) const MARBLE: f32 = 16.0;
pub(crate) const EPOXY: f32 = 17.0; pub(crate) const BLOCK: f32 = 18.0; pub(crate) const PAINT: f32 = 19.0; pub(crate) const GRASS: f32 = 20.0; pub(crate) const DANCE: f32 = 21.0;

// ================================================================ builder helpers
pub(crate) fn c3(h: &str) -> V3 { let c = hx(h); [c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2)] }
/// Mark everything added since `from` with a material.
pub(crate) fn stamp(m: &mut MB, from: usize, mat: f32, par: f32) { let mut i = from; while i < m.d.len() { m.d[i + 10] = mat; m.d[i + 11] = par; i += 12; } }
/// Move, turn or scale everything added since `from`.
pub(crate) fn xf(m: &mut MB, from: usize, t: &M4) {
    let mut i = from;
    while i < m.d.len() {
        let (p, n) = ([m.d[i], m.d[i + 1], m.d[i + 2]], [m.d[i + 3], m.d[i + 4], m.d[i + 5]]);
        for r in 0..3 { m.d[i + r] = t[r] * p[0] + t[4 + r] * p[1] + t[8 + r] * p[2] + t[12 + r]; m.d[i + 3 + r] = t[r] * n[0] + t[4 + r] * n[1] + t[8 + r] * n[2]; }
        i += 12;
    }
}
pub(crate) fn at(x: f32, y: f32, z: f32) -> M4 { let mut m = crate::garage::engine::ident(); m[12] = x; m[13] = y; m[14] = z; m }
pub(crate) fn rx(a: f32) -> M4 { let (s, c) = a.sin_cos(); [1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0] }
pub(crate) fn ry(a: f32) -> M4 { let (s, c) = a.sin_cos(); [c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0] }
pub(crate) fn rz(a: f32) -> M4 { let (s, c) = a.sin_cos(); [c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] }
pub(crate) fn t2(a: &M4, b: &M4) -> M4 { mul(a, b) }

/// A smooth round post from `y0` up, radius r0 at the foot and r1 at the top.
pub(crate) fn tube(m: &mut MB, x: f32, y0: f32, z: f32, r0: f32, r1: f32, h: f32, n: usize, col: [f32; 4], cap: bool) {
    let ny = if h.abs() > 1e-4 { (r0 - r1) / h } else { 0.0 }; let nl = (1.0 + ny * ny).sqrt();
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        let p = |a: f32, r: f32, y: f32| [x + a.sin() * r, y, z + a.cos() * r]; let nn = |a: f32| [a.sin() / nl, ny / nl, a.cos() / nl];
        let q = [(p(a, r0, y0), nn(a), 0.0), (p(b, r0, y0), nn(b), 0.0), (p(b, r1, y0 + h), nn(b), 1.0), (p(a, r1, y0 + h), nn(a), 1.0)];
        for k in [0, 1, 2, 0, 2, 3] { m.v(q[k].0, q[k].1, col, 0.0, q[k].2); }
        if cap { for v in [[x, y0 + h, z], p(a, r1, y0 + h), p(b, r1, y0 + h)] { m.v(v, [0.0, 1.0, 0.0], col, 0.0, 1.0); } }
    }
}
/// A round bar from one point to another.
pub(crate) fn rod(m: &mut MB, a: V3, b: V3, r: f32, n: usize, col: [f32; 4]) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4); let s = m.d.len();
    tube(m, 0.0, 0.0, 0.0, r, r, l, n, col, true);
    let (dx, dy, dz) = (d[0] / l, d[1] / l, d[2] / l); let ay = dx.atan2(dz); let ax = dy.clamp(-1.0, 1.0).acos();
    xf(m, s, &t2(&at(a[0], a[1], a[2]), &t2(&ry(ay), &rx(ax))));
}
/// A box with its edges cut off, so it catches the light.
pub(crate) fn bevel(m: &mut MB, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32, e: f32, col: [f32; 4]) {
    let (a, b, c, d) = ((x0, x0 + e, x1 - e, x1), (y0, y0 + e, y1 - e, y1), (z0, z0 + e, z1 - e, z1), ());
    let _ = d;
    m.quad([a.1, b.1, c.3], [a.2, b.1, c.3], [a.2, b.2, c.3], [a.1, b.2, c.3], col); m.quad([a.2, b.1, c.0], [a.1, b.1, c.0], [a.1, b.2, c.0], [a.2, b.2, c.0], col);
    m.quad([a.3, b.1, c.2], [a.3, b.1, c.1], [a.3, b.2, c.1], [a.3, b.2, c.2], col); m.quad([a.0, b.1, c.1], [a.0, b.1, c.2], [a.0, b.2, c.2], [a.0, b.2, c.1], col);
    m.quad([a.1, b.3, c.2], [a.2, b.3, c.2], [a.2, b.3, c.1], [a.1, b.3, c.1], col); m.quad([a.1, b.0, c.1], [a.2, b.0, c.1], [a.2, b.0, c.2], [a.1, b.0, c.2], col);
    // top edges and the four uprights
    m.quad([a.1, b.2, c.3], [a.2, b.2, c.3], [a.2, b.3, c.2], [a.1, b.3, c.2], col); m.quad([a.2, b.2, c.0], [a.1, b.2, c.0], [a.1, b.3, c.1], [a.2, b.3, c.1], col);
    m.quad([a.3, b.2, c.2], [a.3, b.2, c.1], [a.2, b.3, c.1], [a.2, b.3, c.2], col); m.quad([a.0, b.2, c.1], [a.0, b.2, c.2], [a.1, b.3, c.2], [a.1, b.3, c.1], col);
    m.quad([a.2, b.1, c.3], [a.3, b.1, c.2], [a.3, b.2, c.2], [a.2, b.2, c.3], col); m.quad([a.0, b.1, c.2], [a.1, b.1, c.3], [a.1, b.2, c.3], [a.0, b.2, c.2], col);
    m.quad([a.3, b.1, c.1], [a.2, b.1, c.0], [a.2, b.2, c.0], [a.3, b.2, c.1], col); m.quad([a.1, b.1, c.0], [a.0, b.1, c.1], [a.0, b.2, c.1], [a.1, b.2, c.0], col);
}
pub(crate) fn halo(m: &mut MB, x: f32, y: f32, z: f32, r: f32, col: V3, k: f32) { m.quad([x - r, y - r, z], [x + r, y - r, z], [x + r, y + r, z], [x - r, y + r, z], [col[0], col[1], col[2], k]); }
/// A visible cone of light from `p` toward `to`, `r` wide at the end.
pub(crate) fn cone(m: &mut MB, p: V3, to: V3, r0: f32, r: f32, col: V3, k: f32) {
    let d = [to[0] - p[0], to[1] - p[1], to[2] - p[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4); let s = m.d.len();
    tube(m, 0.0, 0.0, 0.0, r, r0, l, 14, [col[0], col[1], col[2], k], false); // v = 1 at the lamp
    let (dx, dy, dz) = (-d[0] / l, -d[1] / l, -d[2] / l); let ay = dx.atan2(dz); let ax = dy.clamp(-1.0, 1.0).acos();
    xf(m, s, &t2(&at(to[0], to[1], to[2]), &t2(&ry(ay), &rx(ax))));
}

impl Build {
    pub(crate) fn g(&mut self, mat: f32, par: f32, f: impl FnOnce(&mut MB)) { let s = self.o.d.len(); f(&mut self.o); stamp(&mut self.o, s, mat, par); }
    /// Overhead things that must not block the key light.
    pub(crate) fn up(&mut self, mat: f32, par: f32, f: impl FnOnce(&mut MB)) { let s = self.roof.d.len(); f(&mut self.roof); stamp(&mut self.roof, s, mat, par); }
    pub(crate) fn fl(&mut self, mat: f32, par: f32, f: impl FnOnce(&mut MB)) { let s = self.floor.d.len(); f(&mut self.floor); stamp(&mut self.floor, s, mat, par); }
    pub(crate) fn gl(&mut self, mat: f32, par: f32, f: impl FnOnce(&mut MB)) { let s = self.glass.d.len(); f(&mut self.glass); stamp(&mut self.glass, s, mat, par); }
    pub(crate) fn r(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223); (self.seed >> 8) as f32 / 16777216.0 }
    pub(crate) fn rr(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.r() }
    pub(crate) fn lamp(&mut self, p: V3, col: V3, k: f32, r: f32, fx: Fx) { let ph = self.lamps.len() as f32 * 1.7; self.lamps.push(Lamp { p, r, c: col, k, fx, ph }); }
    /// Paint a panel into the stage's picture sheet and get its place back.
    pub(crate) fn paint(&mut self, c: &mut Ctx, w: f32, h: f32, f: impl FnOnce(&mut Ctx)) -> Uv {
        let a = ATLAS as f32; let (mut x, mut y, mut row) = self.shelf;
        if x + w + 4.0 > a { x = 0.0; y += row + 4.0; row = 0.0; }
        self.shelf = (x + w + 4.0, y, row.max(h));
        if y + h > a { return [0.0, 0.0, 0.0, 0.0]; }
        c.save(); c.begin_path(); c.rect(x, y, w, h); c.clip(); c.translate(x, y); f(c); c.restore();
        [(x + 0.5) / a, 1.0 - (y + h - 0.5) / a, (x + w - 0.5) / a, 1.0 - (y + 0.5) / a]
    }
    pub(crate) fn sheet(&mut self, emis: f32, cut: f32, alpha: f32) -> usize {
        if let Some(i) = self.tex.iter().position(|t| t.emis == emis && t.cut == cut && t.alpha == alpha && t.wave == [0.0; 4] && t.src == 0) { return i; }
        self.tex.push(TexSet { mb: MB::default(), emis, cut, wave: [0.0; 4], alpha, src: 0 }); self.tex.len() - 1
    }
    pub(crate) fn tq(&mut self, i: usize, u: Uv, a: V3, b: V3, cc: V3, d: V3, col: [f32; 4]) {
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let e2 = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
        let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]]; let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6); let n = [n[0] / l, n[1] / l, n[2] / l];
        let q = [(a, u[0], u[1]), (b, u[2], u[1]), (cc, u[2], u[3]), (d, u[0], u[3])]; let m = &mut self.tex[i].mb;
        for k in [0, 1, 2, 0, 2, 3] { m.v(q[k].0, n, col, q[k].1, q[k].2); }
    }
    /// A painted panel facing the camera, by its bottom-left corner.
    pub(crate) fn panel(&mut self, u: Uv, x: f32, y: f32, z: f32, w: f32, h: f32, emis: f32) { let i = self.sheet(emis, 0.0, 1.0); self.tq(i, u, [x, y, z], [x + w, y, z], [x + w, y + h, z], [x, y + h, z], [1.0; 4]); }
    /// A neon word: glowing tubes, a halo, and the light it throws.
    pub(crate) fn neon(&mut self, c: &mut Ctx, text: &str, x: f32, y: f32, z: f32, h: f32, col: &str, flick: bool) {
        c.font("64px Bungee"); let tw = c.measure(text) + 40.0; let (w, hh) = (tw.min(1400.0), 100.0);
        let t = text.to_string(); let cl = col.to_string();
        let u = self.paint(c, w, hh, move |c| {
            c.font("64px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.line_join("round");
            c.stroke_style(cl.as_str()); c.line_width(9.0); c.global_alpha(0.55); c.stroke_text(&t, w / 2.0, hh / 2.0); c.global_alpha(1.0);
            c.line_width(5.0); c.stroke_text(&t, w / 2.0, hh / 2.0); c.fill_style("#08080c"); c.fill_text(&t, w / 2.0, hh / 2.0);
            c.stroke_style("#ffffff"); c.line_width(1.8); c.global_alpha(0.9); c.stroke_text(&t, w / 2.0, hh / 2.0);
        });
        let ww = h * w / hh; let i = self.sheet(5.0, 0.0, 0.99); self.tq(i, u, [x - ww / 2.0, y - h / 2.0, z], [x + ww / 2.0, y - h / 2.0, z], [x + ww / 2.0, y + h / 2.0, z], [x - ww / 2.0, y + h / 2.0, z], [1.0; 4]);
        let k = c3(col); let n = (ww / h).ceil().max(1.0) as i32; for j in 0..n { halo(&mut self.glow, x + ((j as f32 + 0.5) / n as f32 - 0.5) * ww, y, z + 0.05, h * 1.5, k, 0.32); }
        self.lamp([x, y, z + 0.9], k, 1.7 + ww * 0.25, 5.0 + ww * 0.6, if flick { Fx::Flicker } else { Fx::Steady });
    }
    pub(crate) fn bulb(&mut self, x: f32, y: f32, z: f32, r: f32, col: V3) { let cc = [col[0].powf(1.0 / 2.2), col[1].powf(1.0 / 2.2), col[2].powf(1.0 / 2.2), 1.0]; self.up(EMIT, 3.6, |m| { m.sphere(x, y, z, r, r, r, 6, cc); }); halo(&mut self.glow, x, y, z + r, r * 6.0, col, 0.5); }
    /// A drooping string of bulbs.
    pub(crate) fn string(&mut self, a: V3, b: V3, sag: f32, n: usize, cols: &[&str]) {
        let p = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t - sag * 4.0 * t * (1.0 - t), a[2] + (b[2] - a[2]) * t];
        for i in 0..n { let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); self.up(PLAIN, 0.0, |m| rod(m, p(t0), p(t1), 0.012, 4, hx("#17171c"))); let q = p((t0 + t1) / 2.0); self.bulb(q[0], q[1] - 0.09, q[2], 0.055, c3(cols[i % cols.len()])); }
    }
    fn fan(&mut self, x: f32, y: f32, z: f32, s: f32, sit: bool) { let (who, ph) = ((self.r() * 97.0) as usize, self.r() * TAU); let flip = x > 10.0; self.fans.push(Fan { p: [x, y, z], who, s, sit, flip, ph }); }
    pub(crate) fn sofa(&mut self, x: f32, z: f32, w: f32, col: &str, sitters: usize) {
        let k = hx(col);
        self.g(CLOTH, 1.0, |m| { bevel(m, x, 0.12, z - 0.45, x + w, 0.48, z + 0.45, 0.07, k); bevel(m, x, 0.3, z - 0.62, x + w, 1.1, z - 0.28, 0.1, k); bevel(m, x - 0.18, 0.1, z - 0.6, x + 0.1, 0.78, z + 0.48, 0.09, k); bevel(m, x + w - 0.1, 0.1, z - 0.6, x + w + 0.18, 0.78, z + 0.48, 0.09, k); });
        let n = (w / 0.8).round().max(1.0) as i32; self.g(CLOTH, 1.0, |m| for i in 0..n { let a = x + 0.1 + (w - 0.2) * i as f32 / n as f32; let b = x + 0.1 + (w - 0.2) * (i + 1) as f32 / n as f32; bevel(m, a + 0.02, 0.44, z - 0.3, b - 0.02, 0.62, z + 0.47, 0.06, [k[0] * 1.15, k[1] * 1.15, k[2] * 1.15, 1.0]); });
        for i in 0..sitters { let fx = x + w * (i as f32 + 0.5) / sitters as f32; self.fan(fx, 0.12, z + 0.12, 0.92, true); }
    }
    pub(crate) fn plant(&mut self, x: f32, z: f32, s: f32, pot: &str) {
        self.g(GLOSS, 0.6, |m| { tube(m, x, 0.0, z, 0.2 * s, 0.28 * s, 0.45 * s, 14, hx(pot), true); });
        let n = 13; let mut v = vec![]; for i in 0..n { v.push((self.r(), self.r(), i)); }
        self.g(LEAF, 0.0, |m| for (r1, r2, i) in v { // arching leaves in three pieces
            let a = i as f32 * 2.4 + r1; let (len, h) = ((0.5 + 0.5 * r2) * s, (0.8 + 0.9 * r1) * s); let w = 0.11 * s; let (sx, sz) = (a.sin(), a.cos()); let col = if i % 3 == 0 { hx("#3f8f4a") } else { hx("#2a6b38") };
            let p = |t: f32| [x + sx * len * t, 0.42 * s + h * (1.4 * t - 0.75 * t * t), z + sz * len * t]; let wd = |t: f32| w * (0.4 + 2.2 * t * (1.0 - t) * 1.6) * if t > 0.99 { 0.05 } else { 1.0 };
            for k in 0..4 { let (t0, t1) = (k as f32 / 4.0, (k + 1) as f32 / 4.0); let (p0, p1) = (p(t0), p(t1)); let (w0, w1) = (wd(t0), wd(t1)); m.quad([p0[0] + sz * w0, p0[1], p0[2] - sx * w0], [p0[0] - sz * w0, p0[1], p0[2] + sx * w0], [p1[0] - sz * w1, p1[1], p1[2] + sx * w1], [p1[0] + sz * w1, p1[1], p1[2] - sx * w1], col); }
        });
    }
    pub(crate) fn flag_cloth(&mut self, c: &mut Ctx, id: &'static str, x: f32, y: f32, z: f32, w: f32, h: f32, hang: bool) {
        let u = self.paint(c, 150.0, 100.0, |c| { let f = crate::stage::flag(id); crate::stage::draw_flag(c, &f, 0.0, 0.0, 150.0, 100.0); });
        let wave = if hang { [0.05, 1.3, 2.2, 0.0] } else { [0.12, 3.0, 2.6, 1.0] };
        let i = self.tex.iter().position(|t| t.wave == wave).unwrap_or_else(|| { self.tex.push(TexSet { mb: MB::default(), emis: 0.05, cut: 0.0, wave, alpha: 1.0, src: 0 }); self.tex.len() - 1 });
        // cut into strips so it can bend; the looser end carries more alpha (see SET_VS)
        let (nx, ny) = if hang { (3, 8) } else { (10, 2) }; let m = &mut self.tex[i].mb;
        for a in 0..nx { for b in 0..ny {
            let p = |i: usize, j: usize| { let (s, t) = (i as f32 / nx as f32, j as f32 / ny as f32); ([x + w * s, y + h * t, z], [1.0, 1.0, 1.0, if hang { (1.0 - t) * 0.9 + 0.02 } else { s * 0.96 + 0.02 }], u[0] + (u[2] - u[0]) * s, u[1] + (u[3] - u[1]) * t) };
            let q = [p(a, b), p(a + 1, b), p(a + 1, b + 1), p(a, b + 1)]; for k in [0, 1, 2, 0, 2, 3] { m.v(q[k].0, [0.0, 0.0, 1.0], q[k].1, q[k].2, q[k].3); }
        } }
    }
    pub(crate) fn speaker(&mut self, x: f32, y: f32, z: f32, s: f32) {
        self.g(PLAIN, 0.0, |m| bevel(m, x - 0.6 * s, y, z - 0.5 * s, x + 0.6 * s, y + 1.0 * s, z + 0.4 * s, 0.05, hx("#1b1a22")));
        self.g(METAL, 0.4, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.42 * s, 0.4 * s, 0.05, 24, hx("#4a4858"), false); xf(m, f, &t2(&at(x, y + 0.5 * s, z + 0.4 * s), &rx(PI / 2.0))); });
        self.g(PLAIN, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.38 * s, 0.12 * s, -0.12, 24, hx("#0c0b10"), true); m.sphere(0.0, -0.06, 0.0, 0.12 * s, 0.08, 0.12 * s, 10, hx("#2c2a36")); xf(m, f, &t2(&at(x, y + 0.5 * s, z + 0.44 * s), &rx(PI / 2.0))); });
    }
}

// ================================================================ the crowd
const CELL: (f32, f32) = (128.0, 204.0);
const FAN_S: f32 = 0.84;
fn fans_n() -> usize { roster::ladder().len().min(20) }
/// Everyone on the ladder, four ways: watching, two kinds of cheering, sitting.
pub fn fan_atlas(c: &mut Ctx) -> Option<(Img, glow::Texture)> {
    let img = c.create_image(2048, 1024); c.begin_offscreen(img, true);
    for (i, def) in roster::ladder().iter().enumerate().take(fans_n()) {
        for (k, (pose, tm)) in [("portrait", 0.3f32), ("victory", 0.35), ("victory", 1.25), ("sit", 0.4)].into_iter().enumerate() {
            let n = i * 4 + k; let (x, y) = ((n % 16) as f32 * CELL.0, (n / 16) as f32 * CELL.1);
            c.save(); c.begin_path(); c.rect(x + 1.0, y + 1.0, CELL.0 - 2.0, CELL.1 - 2.0); c.clip();
            roster::draw_fighter(c, def, pose, 0.5, tm + i as f32 * 0.37, x + CELL.0 / 2.0 - if k == 3 { 8.0 } else { 0.0 }, y + CELL.1 - 5.0, FAN_S, 1.0, &DrawOpts::default());
            c.restore();
        }
    }
    c.end_offscreen(); c.flush();
    let t = c.native_tex(img)?; tex_params(c.gl.as_ref()?, t, false, true); Some((img, t))
}
/// One spectator for this frame: mostly watching, up and cheering when the fight heats up.
pub fn fan_quad(m: &mut MB, f: &Fan, t: f32, hype: f32, beat: f32, lit: f32) {
    let mood = (t * 0.23 + f.ph * 3.0).sin() * 0.5 + 0.5; let wild = hype > 0.15 + mood * 0.75;
    let (cell, hop) = if wild { (1 + ((t * 2.4 + f.ph).floor() as i32).rem_euclid(2) as usize, ((t * 8.0 + f.ph).sin().abs()) * 0.22 * f.s) } else if f.sit { (3, 0.0) } else { (0, (t * 2.0 + f.ph).sin().abs() * 0.02 + beat * 0.03) };
    let n = (f.who % fans_n()) * 4 + cell; let (u, v) = ((n % 16) as f32 * CELL.0 / 2048.0, (n / 16) as f32 * CELL.1 / 1024.0);
    let (w, h) = (CELL.0 / FAN_S / 100.0 * f.s, CELL.1 / FAN_S / 100.0 * f.s); let sway = (t * 1.3 + f.ph).sin() * 0.03;
    let (mut u0, mut u1) = (u + 1.5 / 2048.0, u + (CELL.0 - 1.5) / 2048.0); if f.flip { std::mem::swap(&mut u0, &mut u1); }
    let (v0, v1) = (1.0 - v - (CELL.1 - 1.5) / 1024.0, 1.0 - v - 1.5 / 1024.0); let col = [lit, lit, lit, 1.0]; let (x, y, z) = (f.p[0], f.p[1] + hop - 0.05, f.p[2]);
    let q = [([x - w / 2.0, y, z], u0, v0), ([x + w / 2.0, y, z], u1, v0), ([x + w / 2.0 + sway, y + h, z], u1, v1), ([x - w / 2.0 + sway, y + h, z], u0, v1)];
    for k in [0, 1, 2, 0, 2, 3] { m.v(q[k].0, [0.0, 0.25, 0.97], col, q[k].1, q[k].2); }
}

pub fn build(c: &mut Ctx, id: &str, b: &mut Build) {
    match id { "rooftop" => rooftop(c, b), "dispensary" => dispensary(c, b), "mesa" => mesa(c, b), "rave" => rave(c, b), "yacht" => yacht(c, b), "summit" => summit(c, b), "garage" => crate::garage::room::build(c, b), _ => cave(c, b) }
}

// ================================================================ THE CAVE: an underground car park turned lounge
const GOLD: &str = "#d4af37";
fn cave(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.085, 0.09, 0.13], amb_g: [0.05, 0.04, 0.05], fog: [0.030, 0.022, 0.045], fog_d: 0.012, fog_low: 0.10, key: [-0.25, 1.0, 0.75], key_c: [0.34, 0.36, 0.42], wet: 0.34, refl: 1.0, expo: 1.35, part: (0.0, 0.03, 0.014, 70), ..Default::default() };
    // floor with painted bays
    b.fl(CONCRETE, 0.0, |m| { m.quad([-14.0, 0.0, 6.0], [34.0, 0.0, 6.0], [34.0, 0.0, -12.0], [-14.0, 0.0, -12.0], hx("#6d6f7a")); });
    b.fl(PLAIN, 0.0, |m| {
        let y = 0.006; let ln = hx("#e0b02c"); let q = |m: &mut MB, x0: f32, z0: f32, x1: f32, z1: f32, c: [f32; 4]| { m.quad([x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0], c); };
        for i in -4..16 { let x = i as f32 * 2.6 - 1.0; q(m, x, -10.5, x + 0.1, -4.2, ln); }
        q(m, -14.0, 1.75, 34.0, 1.84, ln); q(m, -14.0, 1.95, 34.0, 2.04, ln); q(m, -14.0, -4.2, 34.0, -4.1, ln);
        for i in 0..12 { let x = -9.0 + i as f32 * 3.4; q(m, x, -2.45, x + 1.5, -2.33, hx("#c9ccd4")); }
    });
    for (i, t) in ["G7", "NATO", "MAYOR", "G20", "UN", "EU", "BRICS", "VIP"].iter().enumerate() { // names on the bays, lying on the floor
        let t = t.to_string(); let u = b.paint(c, 200.0, 90.0, move |c| { c.font("54px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_style("#e8c251"); c.fill_text(&t, 100.0, 46.0); });
        let x = -5.9 + i as f32 * 5.2 - 1.0; let s = b.sheet(0.0, 0.0, 0.97); b.tq(s, u, [x, 0.012, -4.5], [x + 2.0, 0.012, -4.5], [x + 2.0, 0.012, -6.3], [x, 0.012, -6.3], [0.9; 4]);
    }
    // shell
    b.g(CONCRETE, 0.0, |m| { m.quad([-14.0, 0.0, -12.0], [34.0, 0.0, -12.0], [34.0, 7.0, -12.0], [-14.0, 7.0, -12.0], hx("#6b6a78")); m.b(-14.0, 0.0, -11.99, 34.0, 0.55, -11.8, hx("#3d3c48")); });
    b.up(CONCRETE, 0.0, |m| { m.quad([-14.0, 6.5, -12.0], [34.0, 6.5, -12.0], [34.0, 6.5, 4.0], [-14.0, 6.5, 4.0], hx("#54535f")); for i in 0..9 { let x = -11.0 + i as f32 * 5.6; m.b(x, 5.95, -12.0, x + 0.7, 6.5, 4.0, hx("#5d5c69")); } });
    // pillars
    for i in 0..7 {
        let x = -8.4 + i as f32 * 6.1; let z = -5.4; let blue = i % 2 == 0;
        b.g(CONCRETE, 1.0, |m| tube(m, x, 0.0, z, 0.46, 0.46, 6.5, 26, hx("#8b8a96"), false));
        b.g(PLAIN, 0.0, |m| { tube(m, x, 2.5, z, 0.475, 0.475, 0.85, 26, if blue { hx("#1f5fd0") } else { hx("#b3342b") }, false); tube(m, x, 0.0, z, 0.5, 0.5, 0.16, 26, hx("#24232b"), false); });
        for k in 0..5 { let y = 0.16 + k as f32 * 0.16; b.g(PLAIN, 0.0, |m| tube(m, x, y, z, 0.48, 0.48, 0.16, 26, if k % 2 == 0 { hx("#e3b01e") } else { hx("#17161b") }, false)); }
        let t = if blue { "P2" } else { "L4" }; let u = b.paint(c, 100.0, 70.0, move |c| { c.font("50px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_style("#ffffff"); c.fill_text(t, 50.0, 37.0); });
        let s = b.sheet(0.1, 0.0, 0.98); b.tq(s, u, [x - 0.36, 2.66, z + 0.49], [x + 0.36, 2.66, z + 0.49], [x + 0.36, 3.18, z + 0.49], [x - 0.36, 3.18, z + 0.49], [1.0; 4]);
    }
    // pipes, ducts, tubes of light
    b.up(METAL, 0.2, |m| { rod(m, [-14.0, 5.7, -3.4], [34.0, 5.7, -3.4], 0.11, 12, hx("#a8503a")); rod(m, [-14.0, 5.55, -3.0], [34.0, 5.55, -3.0], 0.06, 10, hx("#9ba3b0")); rod(m, [-14.0, 5.8, -8.6], [34.0, 5.8, -8.6], 0.15, 12, hx("#6f7683")); for i in 0..16 { let x = -13.0 + i as f32 * 3.0; m.b(x, 5.4, -3.5, x + 0.05, 6.5, -2.9, hx("#4c505a")); } m.b(-14.0, 5.2, -10.9, 34.0, 5.75, -10.1, hx("#8d95a1")); });
    for i in 0..9 {
        let x = -9.5 + i as f32 * 5.0; b.up(PLAIN, 0.0, |m| { m.b(x - 1.1, 5.72, -6.75, x + 1.1, 5.84, -6.45, hx("#cfd3da")); }); b.up(EMIT, 3.2, |m| { m.b(x - 1.05, 5.64, -6.69, x + 1.05, 5.72, -6.51, hx("#dfeaff")); });
        halo(&mut b.glow, x, 5.6, -6.4, 1.5, [0.5, 0.62, 0.9], 0.3); if (0..8).contains(&i) { cone(&mut b.beam, [x, 5.6, -6.6], [x, 0.0, -6.0], 0.5, 2.4, [0.4, 0.5, 0.75], 0.10); }
    }
    for i in 0..4 { b.lamp([-2.0 + i as f32 * 8.0, 5.2, -4.6], [0.66, 0.78, 1.0], 2.5, 11.0, if i == 2 { Fx::Flicker } else { Fx::Steady }); }
    // the lounge: screens, couches, tables
    b.g(PLAIN, 0.0, |m| bevel(m, 6.0, 1.55, -11.9, 14.0, 4.35, -11.6, 0.08, hx("#15141b")));
    { let i = b.tex.len(); b.tex.push(TexSet { mb: MB::default(), emis: 2.4, cut: 0.0, wave: [0.0; 4], alpha: 1.0, src: 1 });
      for r in 0..2 { for k in 0..4 { let (x, y) = (6.18 + k as f32 * 1.94, 1.68 + r as f32 * 1.3); let n = r * 4 + k; let (u, v) = ((n % 4) as f32 * 0.25, 1.0 - (n / 4) as f32 * 0.5); let uu = [u + 0.002, v - 0.498, u + 0.248, v - 0.002]; b.tq(i, uu, [x, y, -11.57], [x + 1.82, y, -11.57], [x + 1.82, y + 1.22, -11.57], [x, y + 1.22, -11.57], [1.0; 4]); } } }
    b.lamp([10.0, 2.7, -10.2], [0.45, 0.6, 1.0], 2.6, 7.0, Fx::Pulse);
    b.neon(c, "THE CAVE", 10.0, 5.0, -11.5, 1.05, "#ff2bd6", false);
    b.neon(c, "G20 LOUNGE", 18.4, 4.3, -11.7, 0.75, "#39ff6a", false);
    b.neon(c, "PUFF PUFF PASS", 1.1, 4.35, -11.7, 0.6, "#3fd7ff", true);
    b.neon(c, "OPEN 24/7", 25.5, 4.2, -11.7, 0.62, "#ffb347", false);
    b.sofa(5.6, -9.6, 3.3, "#7a1f2b", 3); b.sofa(10.6, -9.6, 3.6, "#26344f", 4); b.sofa(0.0, -9.8, 3.2, "#5b3420", 3); b.sofa(16.8, -9.7, 3.3, "#3d5530", 3); b.sofa(23.6, -9.6, 3.0, "#4a2340", 2);
    for x in [9.75, 4.2, 15.6] { b.g(WOOD, 0.0, |m| bevel(m, x - 0.35, 0.55, -9.7, x + 0.35, 0.62, -9.1, 0.02, hx("#7a4c28"))); b.g(METAL, 0.2, |m| tube(m, x, 0.0, -9.4, 0.2, 0.05, 0.55, 12, hx("#8c8f98"), false)); b.g(GLOSS, 0.0, |m| { tube(m, x - 0.12, 0.62, -9.35, 0.05, 0.04, 0.26, 8, hx("#3f8f4a"), true); tube(m, x + 0.12, 0.62, -9.4, 0.06, 0.06, 0.14, 8, hx("#c0392b"), true); }); }
    // arcade row
    for (i, (t, col)) in [("VETO", "#ff2bd6"), ("POLLS", "#39ff6a"), ("SUMMIT", "#3fd7ff")].iter().enumerate() {
        let x = 20.6 + i as f32 * 1.05; let z = -10.9; let k = hx(col);
        b.g(GLOSS, 0.3, |m| { m.b(x - 0.45, 0.0, z - 0.5, x + 0.45, 1.0, z + 0.4, hx("#1a1822")); m.b(x - 0.45, 1.0, z - 0.5, x + 0.45, 2.3, z - 0.05, hx("#1a1822")); m.b(x - 0.47, 0.0, z - 0.52, x - 0.43, 2.3, z + 0.42, k); m.b(x + 0.43, 0.0, z - 0.52, x + 0.47, 2.3, z + 0.42, k); });
        let (t, col) = (t.to_string(), col.to_string()); let u = b.paint(c, 128.0, 128.0, move |c| { c.fill_style("#05060c"); c.fill_rect(0.0, 0.0, 128.0, 128.0); c.fill_style(col.as_str()); c.fill_rect(0.0, 0.0, 128.0, 34.0); c.fill_style("#0a0a10"); c.font("24px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text(&t, 64.0, 18.0); c.fill_style(col.as_str()); for r in 0..4 { for k in 0..7 { if (r * 3 + k * 5) % 4 != 0 { c.fill_rect(14.0 + k as f32 * 15.0, 46.0 + r as f32 * 13.0, 10.0, 8.0); } } } c.fill_style("#ffffff"); c.fill_rect(56.0, 112.0, 16.0, 6.0); });
        b.panel(u, x - 0.42, 1.12, z, 0.84, 1.1, 2.6);
    }
    b.lamp([21.6, 1.8, -9.6], [0.7, 0.4, 1.0], 1.6, 5.0, Fx::Pulse);
    // pool table under its lamp
    { let (x, z) = (15.2, -7.2); b.g(WOOD, 0.0, |m| { bevel(m, x - 1.5, 0.62, z - 0.8, x + 1.5, 0.95, z + 0.8, 0.05, hx("#6b3d1f")); for (dx, dz) in [(-1.3, -0.6), (1.3, -0.6), (-1.3, 0.6), (1.3, 0.6)] { tube(m, x + dx, 0.0, z + dz, 0.08, 0.13, 0.65, 10, hx("#54300f"), false); } }); b.g(CLOTH, 0.2, |m| { m.b(x - 1.36, 0.93, z - 0.66, x + 1.36, 0.965, z + 0.66, hx("#14894a")); });
      for (i, k) in ["#f4f1e6", "#e6b422", "#1f4fc9", "#c62828", "#6a2c91", "#e2701a", "#111111"].iter().enumerate() { let (bx, bz) = (x - 0.9 + (i * 37 % 19) as f32 * 0.1, z - 0.4 + (i * 53 % 9) as f32 * 0.1); b.g(GLOSS, 0.0, |m| { m.sphere(bx, 1.02, bz, 0.06, 0.06, 0.06, 8, hx(k)); }); }
      b.up(GLOSS, 0.2, |m| { m.b(x - 0.9, 3.05, z - 0.22, x + 0.9, 3.35, z + 0.22, hx("#0f5a33")); rod(m, [x - 0.6, 3.3, z], [x - 0.6, 6.5, z], 0.012, 4, hx("#222222")); rod(m, [x + 0.6, 3.3, z], [x + 0.6, 6.5, z], 0.012, 4, hx("#222222")); }); b.up(EMIT, 3.0, |m| { m.b(x - 0.85, 3.02, z - 0.18, x + 0.85, 3.05, z + 0.18, hx("#ffe0a0")); });
      cone(&mut b.beam, [x, 3.0, z], [x, 0.9, z], 0.8, 1.7, [1.0, 0.75, 0.4], 0.16); b.lamp([x, 2.7, z + 0.2], [1.0, 0.76, 0.42], 2.4, 5.5, Fx::Steady); }
    // the bar
    { let z = -10.6; b.g(WOOD, 0.0, |m| { bevel(m, -8.5, 0.0, z, -2.6, 1.2, z + 0.7, 0.03, hx("#5a3218")); bevel(m, -8.7, 1.2, z - 0.1, -2.4, 1.32, z + 0.85, 0.03, hx("#8a5a2e")); m.b(-8.3, 1.5, -11.9, -2.8, 1.58, -11.5, hx("#6b4020")); m.b(-8.3, 2.3, -11.9, -2.8, 2.38, -11.5, hx("#6b4020")); m.b(-8.3, 3.1, -11.9, -2.8, 3.18, -11.5, hx("#6b4020")); });
      b.g(EMIT, 0.9, |m| { m.quad([-8.2, 1.4, -11.93], [-2.9, 1.4, -11.93], [-2.9, 3.9, -11.93], [-8.2, 3.9, -11.93], hx("#ff9d3c")); });
      let cols = ["#2e8b57", "#c0392b", "#d9a520", "#8e5a2b", "#e8e4d8", "#1f6feb", "#7b2fa0"]; for r in 0..3 { for i in 0..22 { let x = -8.1 + i as f32 * 0.24; let h = 0.36 + 0.14 * b.r(); let k = hx(cols[(b.r() * 7.0) as usize % 7]); let y = 1.58 + r as f32 * 0.8; b.g(GLOSS, 0.0, |m| { tube(m, x, y, -11.7, 0.075, 0.075, h * 0.65, 8, k, true); tube(m, x, y + h * 0.65, -11.7, 0.03, 0.025, h * 0.35, 6, k, true); }); } }
      for i in 0..5 { let x = -7.8 + i as f32 * 1.15; b.g(METAL, 0.0, |m| { tube(m, x, 0.0, z + 1.35, 0.22, 0.2, 0.05, 14, hx("#9aa0ab"), true); tube(m, x, 0.05, z + 1.35, 0.035, 0.035, 0.75, 8, hx("#9aa0ab"), false); }); b.g(CLOTH, 0.3, |m| tube(m, x, 0.8, z + 1.35, 0.22, 0.24, 0.12, 14, hx("#8d1f2d"), true)); if i % 2 == 0 { b.fan(x, 0.0, z + 1.6, 1.0, false); } }
      b.lamp([-5.5, 2.6, -9.7], [1.0, 0.58, 0.24], 3.0, 8.0, Fx::Steady); }
    // a very diplomatic car
    { let (x, z) = (26.5, -7.4); car(b, x, z, "#0d0e14", false); let u = b.paint(c, 160.0, 50.0, |c| { c.fill_style("#f3f1e8"); c.fill_rect(0.0, 0.0, 160.0, 50.0); c.fill_style("#1a2c6b"); c.font("30px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("H1GH", 80.0, 27.0); }); b.panel(u, x - 2.9, 0.5, z + 1.02, 0.5, 0.16, 0.2); }
    b.fan(3.9, 0.0, -7.2, 1.0, false); b.fan(-0.8, 0.0, -7.6, 1.0, false); b.fan(12.6, 0.0, -7.9, 1.0, false); b.fan(17.4, 0.0, -7.5, 1.0, false); b.fan(19.9, 0.0, -8.2, 1.0, false); b.fan(22.9, 0.0, -7.7, 1.0, false); b.fan(-3.4, 0.0, -7.9, 1.0, false);
    // odds and ends
    for (x, z) in [(-1.7, -4.7), (20.9, -4.6), (8.2, -6.6)] { b.g(GLOSS, 0.5, |m| { m.b(x - 0.22, 0.0, z - 0.22, x + 0.22, 0.04, z + 0.22, hx("#e2571b")); tube(m, x, 0.04, z, 0.17, 0.03, 0.62, 14, hx("#f0641e"), true); }); b.g(PLAIN, 0.0, |m| tube(m, x, 0.26, z, 0.118, 0.09, 0.13, 14, hx("#f4f4f4"), false)); }
    b.plant(4.9, -10.9, 1.2, "#b8623a"); b.plant(14.7, -11.0, 1.4, "#3a4a68"); b.plant(24.4, -10.9, 1.1, "#b8623a"); b.plant(-1.6, -11.1, 1.3, "#6a6a72");
    b.string([-8.0, 5.4, -4.0], [3.0, 5.4, -4.0], 0.55, 14, &["#ffcf7a"]); b.string([3.0, 5.4, -4.0], [13.0, 5.4, -4.0], 0.6, 13, &["#ffcf7a"]); b.string([13.0, 5.4, -4.0], [26.0, 5.4, -4.0], 0.6, 16, &["#ffcf7a"]);
    for (i, id) in ["usa", "uk", "france", "canada", "japan", "india", "germany", "brazil"].into_iter().enumerate() { b.flag_cloth(c, id, -7.0 + i as f32 * 4.4 + if i > 3 { 1.2 } else { 0.0 }, 4.55, -8.55, 1.2, 0.85, true); }
}
/// A long low saloon, side-on. `warm` lights its lamps.
pub(crate) fn car(b: &mut Build, x: f32, z: f32, col: &str, warm: bool) {
    let k = hx(col);
    b.g(GLOSS, 0.0, |m| {
        bevel(m, x - 2.6, 0.34, z - 0.95, x + 2.6, 0.92, z + 0.95, 0.16, k);
        let prof = [(-1.75f32, 0.9f32), (-1.0, 1.5), (0.9, 1.52), (1.8, 0.92)]; let w = 0.78;
        for i in 0..3 { let (a, c) = (prof[i], prof[i + 1]); m.quad([x + a.0, a.1, z + w], [x + c.0, c.1, z + w], [x + c.0, c.1, z - w], [x + a.0, a.1, z - w], k); }
        for s in [1.0f32, -1.0] { let zz = z + w * s; m.quad([x + prof[0].0, 0.9, zz], [x + prof[3].0, 0.9, zz], [x + prof[2].0, prof[2].1, zz], [x + prof[1].0, prof[1].1, zz], k); }
    });
    b.g(DARKGLASS, 0.0, |m| for s in [1.0f32, -1.0] { let zz = z + 0.79 * s; m.quad([x - 1.5, 0.96, zz], [x - 0.12, 0.96, zz], [x - 0.12, 1.44, zz], [x - 0.95, 1.44, zz], hx("#2a3444")); m.quad([x + 0.02, 0.96, zz], [x + 1.55, 0.96, zz], [x + 0.85, 1.44, zz], [x + 0.02, 1.44, zz], hx("#2a3444")); });
    b.g(METAL, 0.0, |m| { m.b(x - 2.64, 0.36, z - 0.9, x - 2.56, 0.48, z + 0.9, hx("#c8ccd4")); m.b(x + 2.56, 0.36, z - 0.9, x + 2.64, 0.48, z + 0.9, hx("#c8ccd4")); m.b(x - 2.5, 0.86, z + 0.95, x + 2.5, 0.885, z + 0.97, hx("#c8ccd4")); });
    for dx in [-1.65f32, 1.65] { for s in [1.0f32, -1.0] {
        b.g(PLAIN, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, -0.11, 0.0, 0.36, 0.36, 0.22, 22, hx("#0c0c0f"), true); xf(m, f, &t2(&at(x + dx, 0.36, z + 0.86 * s), &rx(PI / 2.0 * s))); });
        b.g(METAL, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.22, 0.2, 0.125, 10, hx("#b9bec8"), true); xf(m, f, &t2(&at(x + dx, 0.36, z + 0.86 * s), &rx(PI / 2.0 * s))); });
    } }
    b.g(EMIT, if warm { 4.0 } else { 1.6 }, |m| { m.b(x - 2.63, 0.62, z + 0.5, x - 2.5, 0.76, z + 0.9, hx("#fff2c8")); m.b(x + 2.5, 0.62, z + 0.5, x + 2.63, 0.74, z + 0.9, hx("#ff2a1a")); });
    halo(&mut b.glow, x + 2.6, 0.68, z + 1.0, 0.5, [1.0, 0.1, 0.05], 0.5); halo(&mut b.glow, x - 2.6, 0.7, z + 1.0, 0.7, [1.0, 0.85, 0.55], if warm { 0.8 } else { 0.4 });
}

// ================================================================ THE PENTHOUSE ROOF
fn rooftop(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.075, 0.10, 0.20], amb_g: [0.10, 0.06, 0.09], fog: [0.075, 0.05, 0.13], fog_d: 0.0045, fog_low: 0.02, key: [0.55, 0.62, -0.62], key_c: [0.30, 0.38, 0.62], wet: 0.5, refl: 1.0, expo: 1.35, windows: 1.0, part: (0.0, 0.02, 0.012, 40),
        sky: Some(Sky { top: [0.006, 0.010, 0.035], mid: [0.03, 0.035, 0.11], low: [0.26, 0.11, 0.20], sun: [0.45, 0.30, -0.84], sun_c: [0.55, 0.62, 0.8], stars: 1.0, clouds: 0.8, size: 0.9988, moon: true }), grade: [[0.94, 0.97, 1.10], [1.05, 1.0, 0.98]], ..Default::default() };
    b.fl(TILE, 1.6, |m| { m.quad([-16.0, 0.0, 6.0], [36.0, 0.0, 6.0], [36.0, 0.0, -9.0], [-16.0, 0.0, -9.0], hx("#5e6472")); });
    // landing circle
    let u = b.paint(c, 512.0, 512.0, |c| { c.stroke_style("#f2c230"); c.line_width(26.0); c.begin_path(); c.circle(256.0, 256.0, 236.0); c.stroke(); c.line_width(8.0); c.begin_path(); c.circle(256.0, 256.0, 200.0); c.stroke(); c.fill_style("#f4f4f4"); c.fill_rect(160.0, 140.0, 48.0, 232.0); c.fill_rect(304.0, 140.0, 48.0, 232.0); c.fill_rect(200.0, 232.0, 112.0, 48.0); });
    let s = b.sheet(0.12, 0.0, 0.9); b.tq(s, u, [5.4, 0.012, 2.6], [14.6, 0.012, 2.6], [14.6, 0.012, -6.6], [5.4, 0.012, -6.6], [0.85, 0.85, 0.85, 1.0]);
    for i in 0..18 { let a = i as f32 / 18.0 * TAU; let (x, z) = (10.0 + a.cos() * 4.8, -2.0 + a.sin() * 4.8); if z < 2.4 { b.g(EMIT, 4.0, |m| { m.sphere(x, 0.05, z, 0.07, 0.05, 0.07, 6, hx("#4dff9a")); }); halo(&mut b.glow, x, 0.08, z + 0.05, 0.34, [0.2, 1.0, 0.5], 0.5); } }
    // the edge
    b.g(CONCRETE, 1.0, |m| { m.b(-16.0, 0.0, -9.4, 36.0, 0.75, -9.0, hx("#4b4f5c")); m.b(-16.0, 0.75, -9.5, 36.0, 0.86, -8.9, hx("#767c8a")); });
    b.g(METAL, 0.1, |m| { for i in 0..38 { let x = -15.0 + i as f32 * 1.35; tube(m, x, 0.86, -9.2, 0.03, 0.03, 0.75, 6, hx("#aeb6c4"), false); } for y in [1.1, 1.35, 1.6] { rod(m, [-16.0, y, -9.2], [36.0, y, -9.2], 0.025, 6, hx("#aeb6c4")); } });
    b.g(EMIT, 2.6, |m| { m.b(-16.0, 0.62, -8.99, 36.0, 0.67, -8.95, hx("#7a4dff")); }); b.lamp([4.0, 0.6, -8.2], [0.45, 0.25, 1.0], 2.0, 8.0, Fx::Pulse); b.lamp([16.0, 0.6, -8.2], [0.45, 0.25, 1.0], 2.0, 8.0, Fx::Pulse);
    // the city: three rings of towers going back
    for (ring, (z0, n, h0, h1, w0)) in [(-24.0f32, 13, 1.0f32, 11.0f32, 3.0f32), (-44.0, 18, 6.0, 20.0, 4.2), (-80.0, 24, 8.0, 30.0, 6.0)].into_iter().enumerate() {
        let span = -z0 * 2.6 + 26.0;
        for i in 0..n {
            let x = 10.0 + (i as f32 / (n - 1) as f32 - 0.5) * span + b.rr(-1.2, 1.2); let z = z0 + b.rr(-6.0, 6.0); let (h, w, d) = (b.rr(h0, h1), w0 * b.rr(0.7, 1.35), w0 * b.rr(0.7, 1.3)); let seed = (ring * 40 + i) as f32 + 1.0; let col = hx(["#1c2238", "#231f36", "#192a3c", "#2a2233"][i % 4]);
            b.g(TOWER, seed, |m| { m.b(x - w / 2.0, -30.0, z - d / 2.0, x + w / 2.0, h, z + d / 2.0, col); if i % 3 == 0 { m.b(x - w / 3.4, h, z - d / 3.4, x + w / 3.4, h * 1.18 + 1.0, z + d / 3.4, col); } });
            if i % 3 == 0 { let top = h * 1.18 + 1.0; b.g(METAL, 0.3, |m| tube(m, x, top, z, 0.1, 0.02, 3.0, 6, hx("#5a6072"), false)); halo(&mut b.glow, x, top + 3.0, z, 0.9 + ring as f32 * 0.6, [1.0, 0.06, 0.05], 0.8); }
            if i % 4 == 1 && ring < 2 { b.g(EMIT, 2.0, |m| { m.b(x - w / 2.0 - 0.03, h - 0.12, z - d / 2.0, x + w / 2.0 + 0.03, h, z + d / 2.0 + 0.04, hx(["#ff2bd6", "#3fd7ff", "#ffb347"][i % 3])); }); }
        }
    }
    b.g(LED, 0.0, |m| { m.quad([-9.5, 2.6, -19.0], [-3.5, 2.6, -19.0], [-3.5, 6.4, -19.0], [-9.5, 6.4, -19.0], hx("#101018")); }); b.mood.led = [-6.5, 4.5, 2.6, 3.8]; b.g(METAL, 0.2, |m| { m.b(-9.7, 2.4, -19.3, -3.3, 6.6, -19.05, hx("#2a2d38")); for x in [-8.5, -4.5] { m.b(x, -10.0, -19.4, x + 0.25, 2.6, -19.1, hx("#2a2d38")); } });
    b.neon(c, "HIGH OFFICE", 23.0, 5.6, -20.0, 2.0, "#39ff6a", true); if let Some(l) = b.lamps.last_mut() { l.k = 2.2; l.r = 9.0; } b.g(METAL, 0.3, |m| { for i in 0..7 { m.b(18.3 + i as f32 * 1.55, -8.0, -20.4, 18.4 + i as f32 * 1.55, 6.4, -20.2, hx("#22242e")); } m.b(17.8, 4.4, -20.35, 28.2, 4.5, -20.15, hx("#3a3d49")); });
    // water tower
    { let (x, z) = (-3.4, -7.0); b.g(METAL, 0.5, |m| for (dx, dz) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] { rod(m, [x + dx * 1.25, 0.0, z + dz * 1.25], [x + dx, 2.5, z + dz], 0.06, 8, hx("#5d4a40")); }); b.g(WOOD, 1.0, |m| tube(m, x, 2.5, z, 1.25, 1.2, 2.1, 26, hx("#7d5636"), true)); b.g(METAL, 0.2, |m| { for y in [2.8, 3.5, 4.2] { tube(m, x, y, z, 1.27, 1.26, 0.06, 26, hx("#3a3a40"), false); } }); b.g(CLOTH, 0.4, |m| tube(m, x, 4.6, z, 1.42, 0.02, 0.9, 26, hx("#4a3a34"), false)); }
    // air units
    for (i, x) in [1.0f32, 3.1, 18.6].into_iter().enumerate() { let z = -8.0; b.g(METAL, 0.5, |m| { bevel(m, x - 0.85, 0.12, z - 0.5, x + 0.85, 1.25, z + 0.5, 0.06, hx("#a2a8b4")); for k in 0..7 { m.b(x - 0.75, 0.28 + k as f32 * 0.12, z + 0.5, x - 0.05, 0.33 + k as f32 * 0.12, z + 0.53, hx("#5c616e")); } }); b.g(PLAIN, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.36, 0.36, 0.04, 20, hx("#16171d"), true); xf(m, f, &t2(&at(x + 0.42, 0.72, z + 0.5), &rx(PI / 2.0))); }); let _ = i; }
    // the stairwell
    { let (x0, z) = (20.5, -7.2); b.g(CONCRETE, 1.0, |m| { m.b(x0, 0.0, z - 1.2, x0 + 3.2, 2.9, z + 0.8, hx("#5a5e6c")); m.b(x0 - 0.15, 2.9, z - 1.3, x0 + 3.35, 3.05, z + 1.0, hx("#7a7f8d")); }); b.g(METAL, 0.4, |m| bevel(m, x0 + 1.0, 0.0, z + 0.8, x0 + 2.1, 2.2, z + 0.86, 0.02, hx("#9b3b30"))); b.g(EMIT, 4.0, |m| { m.b(x0 + 1.35, 2.4, z + 0.82, x0 + 1.75, 2.55, z + 0.98, hx("#ffd9a0")); }); halo(&mut b.glow, x0 + 1.55, 2.45, z + 1.05, 1.1, [1.0, 0.75, 0.42], 0.6); cone(&mut b.beam, [x0 + 1.55, 2.4, z + 0.95], [x0 + 1.55, 0.0, z + 1.4], 0.15, 1.3, [1.0, 0.72, 0.4], 0.25); b.lamp([x0 + 1.55, 2.2, z + 1.6], [1.0, 0.72, 0.42], 2.6, 6.0, Fx::Steady);
      let u = b.paint(c, 200.0, 60.0, |c| { c.fill_style("#0b3d1c"); c.fill_rect(0.0, 0.0, 200.0, 60.0); c.fill_style("#8dffb0"); c.font("40px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("EXIT", 100.0, 32.0); }); b.panel(u, x0 + 1.15, 2.62, z + 0.83, 0.8, 0.24, 2.2); }
    heli(b, 13.2, -6.6);
    // lounge corner with a gas fire
    b.sofa(-0.6, -5.8, 2.6, "#3a3d55", 2); b.sofa(4.7, -8.0, 2.3, "#3a3d55", 2);
    { let (x, z) = (3.4, -5.6); b.g(CONCRETE, 1.0, |m| bevel(m, x - 0.6, 0.0, z - 0.45, x + 0.6, 0.45, z + 0.45, 0.05, hx("#6a6e7b"))); b.lamp([x, 0.9, z + 0.2], [1.0, 0.45, 0.12], 3.2, 6.5, Fx::Fire); halo(&mut b.glow, x, 0.75, z + 0.3, 1.2, [1.0, 0.4, 0.1], 0.35); }
    for x in [-6.0f32, 0.2, 6.6, 15.6, 19.6, 25.0] { b.g(METAL, 0.3, |m| tube(m, x, 0.0, -8.6, 0.05, 0.04, 4.2, 8, hx("#3c404c"), true)); }
    for w in [-6.0f32, 0.2, 6.6, 15.6, 19.6, 25.0].windows(2) { b.string([w[0], 4.15, -8.6], [w[1], 4.15, -8.6], 0.55, (((w[1] - w[0]) * 1.4) as usize).max(4), &["#ffd08a"]); }
    b.lamp([3.4, 3.6, -7.6], [1.0, 0.75, 0.42], 2.0, 7.5, Fx::Steady); b.lamp([11.0, 3.6, -7.2], [1.0, 0.75, 0.42], 2.0, 8.0, Fx::Steady);
    for x in [-1.8f32, 7.6, 17.2, 24.6] { b.plant(x, -8.2, 1.3, "#2c2f3a"); }
    for i in 0..11 { let x = -5.4 + i as f32 * 2.5 + b.rr(-0.4, 0.4); if (11.5..16.6).contains(&x) || (19.8..24.5).contains(&x) { continue; } b.fan(x, 0.0, -7.4 - (i % 2) as f32 * 0.6, 1.0, false); }
}
fn heli(b: &mut Build, x: f32, z: f32) {
    let k = hx("#1d3f8f");
    b.g(GLOSS, 0.1, |m| { m.sphere(x, 1.35, z, 1.25, 0.85, 0.75, 20, k); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.34, 0.12, 3.2, 14, k, true); xf(m, f, &t2(&at(x + 0.9, 1.55, z), &rz(-PI / 2.0 + 0.06))); m.b(x + 3.7, 1.5, z - 0.04, x + 4.25, 2.6, z + 0.04, k); m.b(x + 3.2, 1.72, z - 0.6, x + 3.6, 1.78, z + 0.6, k); });
    b.g(GLOSS, 0.1, |m| { m.b(x - 0.2, 1.28, z + 0.68, x + 1.1, 1.36, z + 0.76, hx("#e9ecf2")); m.b(x + 1.0, 1.42, z + 0.3, x + 3.6, 1.48, z + 0.36, hx("#e9ecf2")); });
    b.g(DARKGLASS, 0.0, |m| { m.sphere(x - 0.38, 1.5, z, 0.98, 0.66, 0.72, 16, hx("#31415c")); });
    b.g(METAL, 0.2, |m| { for s in [-0.55f32, 0.55] { rod(m, [x - 1.3, 0.08, z + s], [x + 1.2, 0.08, z + s], 0.05, 8, hx("#b4bac6")); rod(m, [x - 1.3, 0.08, z + s], [x - 1.55, 0.22, z + s], 0.05, 8, hx("#b4bac6")); for d in [-0.6f32, 0.6] { rod(m, [x + d, 0.08, z + s], [x + d * 0.8, 0.8, z + s * 0.7], 0.035, 8, hx("#b4bac6")); } } tube(m, x, 2.1, z, 0.16, 0.08, 0.42, 10, hx("#5d636f"), true); });
    b.lamp([x - 1.2, 0.5, z + 1.2], [1.0, 0.25, 0.2], 1.2, 3.5, Fx::Pulse);
}

// ================================================================ THE DISPENSARY: a bright, polished shop
fn dispensary(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.12, 0.13, 0.11], amb_g: [0.07, 0.06, 0.05], fog: [0.02, 0.04, 0.025], fog_d: 0.006, key: [-0.3, 1.0, 0.8], key_c: [0.42, 0.40, 0.34], wet: 0.22, refl: 0.9, expo: 1.3, part: (0.0, 0.02, 0.010, 40), grade: [[0.96, 1.02, 0.97], [1.04, 1.02, 0.95]], ..Default::default() };
    b.fl(TILE, 1.1, |m| { m.quad([-14.0, 0.0, 6.0], [34.0, 0.0, 6.0], [34.0, 0.0, -11.0], [-14.0, 0.0, -11.0], hx("#a9b3a4")); });
    b.fl(TILE, 1.1, |m| for i in 0..44 { for j in 0..16 { if (i + j) % 2 == 0 { let (x, z) = (-14.3 + i as f32 * 1.1, -11.0 + j as f32 * 1.1); m.quad([x, 0.004, z + 1.1], [x + 1.1, 0.004, z + 1.1], [x + 1.1, 0.004, z], [x, 0.004, z], hx("#24382c")); } } });
    b.g(WOOD, 1.0, |m| { m.quad([-14.0, 0.0, -11.0], [34.0, 0.0, -11.0], [34.0, 7.0, -11.0], [-14.0, 7.0, -11.0], hx("#5b3f2a")); for i in 0..60 { let x = -14.0 + i as f32 * 0.8; m.b(x, 4.6, -11.0, x + 0.12, 7.0, -10.9, hx("#7a563a")); } });
    b.up(WOOD, 0.0, |m| { m.quad([-14.0, 6.3, -11.0], [34.0, 6.3, -11.0], [34.0, 6.3, 4.0], [-14.0, 6.3, 4.0], hx("#3a2a1e")); for i in 0..12 { let x = -13.0 + i as f32 * 4.0; m.b(x, 5.85, -11.0, x + 0.4, 6.3, 4.0, hx("#5e4129")); } });
    // walls of jars, lit from behind
    let jar = ["#39ff6a", "#ffd34d", "#b04dff", "#ff7ab8", "#9fe3ff", "#ff8a2a"];
    for s in 0..5 {
        let x0 = -7.6 + s as f32 * 7.2; let w = 5.4;
        b.g(WOOD, 1.0, |m| { m.b(x0 - 0.12, 1.2, -10.98, x0, 4.5, -10.4, hx("#6b4526")); m.b(x0 + w, 1.2, -10.98, x0 + w + 0.12, 4.5, -10.4, hx("#6b4526")); m.b(x0 - 0.2, 4.5, -10.98, x0 + w + 0.2, 4.66, -10.35, hx("#7d5230")); });
        b.g(EMIT, 0.16, |m| { m.quad([x0, 1.25, -10.95], [x0 + w, 1.25, -10.95], [x0 + w, 4.5, -10.95], [x0, 4.5, -10.95], hx("#ffe2ae")); });
        for r in 0..4 {
            let y = 1.3 + r as f32 * 0.8; b.g(WOOD, 0.0, |m| { m.b(x0, y - 0.05, -10.95, x0 + w, y, -10.4, hx("#7d5230")); }); b.g(EMIT, 2.0, |m| { m.b(x0, y - 0.075, -10.43, x0 + w, y - 0.05, -10.4, hx("#fff0cf")); });
            for j in 0..11 { let x = x0 + 0.27 + j as f32 * 0.485; let k = hx(jar[(r * 7 + j + s) % 6]); let f = 0.26 + 0.12 * b.r();
                b.g(LEAF, 0.0, |m| tube(m, x, y + 0.02, -10.65, 0.145, 0.145, f, 10, k, true)); b.gl(GLOSS, 0.0, |m| tube(m, x, y, -10.65, 0.17, 0.17, 0.5, 12, hxa("#dff5ff", 0.12), true)); b.g(GLOSS, 0.2, |m| tube(m, x, y + 0.5, -10.65, 0.175, 0.16, 0.08, 12, hx("#1c1c20"), true)); b.g(PLAIN, 0.0, |m| { m.b(x - 0.09, y + 0.14, -10.48, x + 0.09, y + 0.27, -10.475, hx("#f4f0e4")); }); }
        }
        if s % 2 == 0 { b.lamp([x0 + w / 2.0, 3.0, -9.6], [1.0, 0.82, 0.55], 1.9, 7.0, Fx::Steady); }
    }
    // the counter: wood below, glass case above
    b.g(WOOD, 1.0, |m| { m.b(1.0, 0.0, -8.6, 19.0, 0.85, -7.7, hx("#8a5c34")); }); b.g(MARBLE, 0.0, |m| bevel(m, 0.85, 0.85, -8.7, 19.15, 0.95, -7.55, 0.03, hx("#efece4")));
    b.gl(GLOSS, 0.0, |m| { m.b(4.0, 0.95, -8.5, 16.0, 1.45, -7.75, hxa("#cfeeff", 0.16)); }); b.g(METAL, 0.0, |m| { for x in [4.0f32, 8.0, 12.0, 16.0] { m.b(x - 0.025, 0.95, -7.77, x + 0.025, 1.47, -7.72, hx("#d9b45a")); } m.b(4.0, 1.45, -8.5, 16.0, 1.48, -7.72, hx("#d9b45a")); }); b.g(EMIT, 2.4, |m| { m.b(4.05, 1.42, -8.45, 15.95, 1.445, -8.4, hx("#fff6de")); });
    for i in 0..26 { let x = 4.35 + i as f32 * 0.45; let k = hx(jar[i % 6]); let h = 0.1 + 0.12 * b.r(); b.g(GLOSS, 0.2, |m| { if i % 3 == 0 { m.sphere(x, 1.05, -8.1, 0.1, 0.08, 0.1, 8, k); } else { bevel(m, x - 0.12, 0.96, -8.25, x + 0.12, 0.96 + h, -8.0, 0.02, k); } }); }
    b.g(GLOSS, 0.1, |m| { bevel(m, 17.0, 0.95, -8.4, 17.9, 1.2, -7.9, 0.03, hx("#23252c")); m.b(17.15, 1.2, -8.3, 17.8, 1.75, -8.22, hx("#23252c")); }); b.g(EMIT, 1.4, |m| { m.quad([17.2, 1.25, -8.21], [17.75, 1.25, -8.21], [17.75, 1.7, -8.21], [17.2, 1.7, -8.21], hx("#7fd6ff")); });
    for x in [2.0f32, 6.0, 10.0, 14.0, 18.0] { b.up(METAL, 0.1, |m| { rod(m, [x, 3.6, -8.0], [x, 6.3, -8.0], 0.012, 4, hx("#222222")); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.42, 0.08, 0.36, 18, hx("#c99a3a"), true); xf(m, f, &at(x, 3.3, -8.0)); }); b.bulb(x, 3.3, -8.0, 0.1, [1.0, 0.75, 0.42]); cone(&mut b.beam, [x, 3.3, -8.0], [x, 0.9, -8.0], 0.35, 1.1, [1.0, 0.75, 0.42], 0.14); }
    b.lamp([4.0, 3.0, -6.9], [1.0, 0.78, 0.48], 2.3, 8.0, Fx::Steady); b.lamp([14.0, 3.0, -6.9], [1.0, 0.78, 0.48], 2.3, 8.0, Fx::Steady);
    b.neon(c, "OPEN", 6.6, 5.25, -10.4, 1.1, "#39ff6a", true); b.neon(c, "4:20", 13.8, 5.25, -10.4, 1.1, "#ff2bd6", false); b.neon(c, "THE DISPENSARY", 10.2, 0.45, -7.62, 0.55, "#39ff6a", false); b.lamps.pop();
    for (i, (t, l)) in [("MENU", ["HOUSE BLEND", "MAYOR'S MIX", "G20 SPECIAL", "VETO KUSH"]), ("TODAY", ["SNACKS  2 FOR 1", "WATER  FREE", "SOFA  TAKEN", "ID  REQUIRED"])].into_iter().enumerate() {
        let u = b.paint(c, 300.0, 200.0, |c| { c.fill_style("#0d1410"); c.fill_rect(0.0, 0.0, 300.0, 200.0); c.fill_style("#39ff6a"); c.font("34px Bungee"); c.text_align("left"); c.text_baseline("middle"); c.fill_text(t, 18.0, 28.0); c.fill_rect(18.0, 50.0, 264.0, 3.0); c.fill_style("#f2efe2"); c.font("600 23px Arial"); for (k, s) in l.iter().enumerate() { c.fill_text(s, 18.0, 78.0 + k as f32 * 31.0); } });
        let x = if i == 0 { -1.35 } else { 20.1 }; b.g(METAL, 0.3, |m| { m.b(x - 0.06, 2.0, -10.4, x + 1.56, 3.12, -10.34, hx("#2a2c30")); }); b.panel(u, x, 2.06, -10.33, 1.5, 1.0, 1.3);
    }
    for (x, s) in [(-3.0f32, 1.6f32), (0.2, 1.3), (20.0, 1.5), (23.5, 1.7), (-7.0, 1.4)] { b.plant(x, -7.4, s, "#e8e2d4"); }
    b.g(LEAF, 0.0, |m| for i in 0..30 { let x = -12.0 + i as f32 * 1.5; let l = 0.5 + ((i * 37) % 10) as f32 * 0.07; for k in 0..5 { let y = 6.1 - k as f32 * l * 0.3; m.quad([x - 0.12, y - 0.22, -9.6], [x + 0.12, y - 0.24, -9.5], [x + 0.06, y, -9.55], [x - 0.06, y, -9.55], hx("#3f8f4a")); } });
    b.sofa(-6.6, -6.4, 2.6, "#2f5d44", 2); b.sofa(24.6, -6.4, 2.6, "#2f5d44", 2);
    for (i, x) in [3.0f32, 7.4, 9.2, 13.2, 16.4].into_iter().enumerate() { b.fan(x, 0.0, -6.7 - (i % 2) as f32 * 0.4, 1.0, false); } b.fan(11.0, 0.55, -9.2, 1.0, false); b.fan(21.8, 0.0, -6.2, 1.0, false); b.fan(-1.2, 0.0, -6.5, 1.0, false);
}

// ================================================================ SUNDOWN MESA
fn butte(b: &mut Build, x: f32, z: f32, w: f32, h: f32, col: &str) {
    let k = hx(col); let n = 11; let mut r = vec![]; for _ in 0..n { r.push(0.82 + 0.3 * b.r()); }
    b.g(ROCK, 0.0, |m| {
        let rings = [(0.0f32, 1.55f32), (0.32, 1.15), (0.40, 0.92), (0.93, 0.84), (1.0, 0.78)]; // apron, ledge, cliff, rim
        for q in rings.windows(2) { for i in 0..n { let j = (i + 1) % n; let p = |i: usize, (hh, rr): (f32, f32)| { let a = i as f32 / n as f32 * TAU; [x + a.sin() * w * rr * r[i], hh * h - 0.6, z + a.cos() * w * 0.7 * rr * r[i]] }; m.quad(p(i, q[0]), p(j, q[0]), p(j, q[1]), p(i, q[1]), k); } }
        for i in 0..n { let j = (i + 1) % n; let p = |i: usize| { let a = i as f32 / n as f32 * TAU; [x + a.sin() * w * 0.78 * r[i], h - 0.6, z + a.cos() * w * 0.546 * r[i]] }; let (a, d) = (p(i), p(j)); for v in [[x, h - 0.5, z], a, d] { m.v(v, [0.0, 1.0, 0.0], k, 0.0, 0.0); } }
    });
}
fn cactus(b: &mut Build, x: f32, z: f32, h: f32) {
    let k = hx("#3f6b3a"); let (a1, a2, s) = (0.42 + 0.15 * b.r(), 0.55 + 0.15 * b.r(), if b.r() > 0.5 { 1.0 } else { -1.0 });
    b.g(LEAF, 0.0, |m| { let r = 0.13 * h.sqrt(); tube(m, x, -0.05, z, r, r * 0.86, h, 12, k, false); m.sphere(x, h - 0.05, z, r * 0.86, r, r * 0.86, 10, k);
        for (sd, at_, up) in [(s, a1, 0.42), (-s, a2, 0.3)] { let (ex, y) = (x + sd * r * 3.2, h * at_); rod(m, [x, y, z], [ex, y + 0.05, z], r * 0.62, 10, k); m.sphere(ex, y + 0.05, z, r * 0.64, r * 0.64, r * 0.64, 8, k); tube(m, ex, y + 0.05, z, r * 0.62, r * 0.55, h * up, 10, k, false); m.sphere(ex, y + h * up + 0.05, z, r * 0.55, r * 0.6, r * 0.55, 8, k); } });
}
fn mesa(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.17, 0.11, 0.16], amb_g: [0.15, 0.07, 0.04], fog: [0.85, 0.30, 0.13], fog_d: 0.0052, fog_low: 0.02, key: [-0.42, 0.24, -0.72], key_c: [2.6, 1.15, 0.42], refl: 0.0, expo: 0.86, shaft: 0.55, part: (0.0, 0.05, 0.016, 110),
        sky: Some(Sky { top: [0.035, 0.025, 0.12], mid: [0.42, 0.10, 0.17], low: [1.05, 0.42, 0.14], sun: [-0.40, 0.14, -0.90], sun_c: [1.9, 0.95, 0.38], stars: 0.5, clouds: 0.95, size: 0.9978, moon: false }), grade: [[1.0, 0.93, 1.02], [1.06, 1.0, 0.92]], sat: 1.15, ..Default::default() };
    b.fl(SAND, 0.0, |m| { m.quad([-60.0, 0.0, 6.0], [80.0, 0.0, 6.0], [80.0, 0.0, -150.0], [-60.0, 0.0, -150.0], hx("#c98552")); });
    for (x, z, w, h) in [(-20.0f32, -60.0f32, 7.0f32, 15.0f32), (3.0, -80.0, 6.0, 20.0), (26.0, -52.0, 8.0, 13.0), (44.0, -85.0, 13.0, 21.0), (-48.0, -95.0, 14.0, 23.0), (15.0, -120.0, 20.0, 15.0), (36.0, -34.0, 3.6, 7.5), (-15.0, -30.0, 3.4, 6.0)] { butte(b, x, z, w, h, "#b5563a"); }
    for i in 0..9 { let (x, z, w) = (-26.0 + i as f32 * 8.5 + b.rr(-2.0, 2.0), -17.0 - b.r() * 9.0, 4.0 + b.r() * 4.0); let h = 0.5 + b.r() * 0.9; b.g(SAND, 0.0, |m| { m.sphere(x, -0.15, z, w, h, w * 0.5, 14, hx("#c07a49")); }); }
    for (x, z, h) in [(-3.6f32, -6.5f32, 3.4f32), (2.2, -11.0, 2.7), (16.6, -8.0, 3.1), (22.6, -6.8, 3.9), (12.0, -17.0, 3.0), (-9.0, -12.0, 3.6), (28.5, -13.0, 3.4), (7.0, -22.0, 3.2)] { cactus(b, x, z, h); }
    for _ in 0..26 { let (x, z, s) = (b.rr(-12.0, 32.0), b.rr(-14.0, -2.6), b.rr(0.10, 0.42)); let sh = 0.6 + 0.4 * b.r(); b.g(ROCK, 0.0, |m| { m.sphere(x, s * 0.3, z, s * 1.2, s * sh, s, 7, hx("#9c5136")); }); }
    for i in 0..24 { let (x, z) = (b.rr(-12.0, 32.0), b.rr(-13.0, -3.0)); let h = b.rr(0.2, 0.5); b.g(LEAF, 0.0, |m| for k in 0..7 { let a = k as f32 * 0.9 + i as f32; m.quad([x - 0.02, 0.0, z], [x + 0.02, 0.0, z], [x + a.sin() * h * 0.7 + 0.012, h * (0.7 + 0.3 * a.cos().abs()), z + a.cos() * h * 0.5], [x + a.sin() * h * 0.7, h * (0.7 + 0.3 * a.cos().abs()), z + a.cos() * h * 0.5], hx("#a58a4a")); }); }
    // the camp fire
    { let (x, z) = (10.0, -3.6); for i in 0..11 { let a = i as f32 / 11.0 * TAU; b.g(ROCK, 0.0, |m| { m.sphere(x + a.sin() * 0.62, 0.07, z + a.cos() * 0.5, 0.15, 0.13, 0.14, 7, hx("#6e5a50")); }); }
      for i in 0..5 { let a = i as f32 * 1.25; b.g(WOOD, 0.0, |m| rod(m, [x + a.sin() * 0.42, 0.06, z + a.cos() * 0.36], [x - a.sin() * 0.08, 0.42, z - a.cos() * 0.08], 0.06, 8, hx("#4a2c18"))); } b.g(EMIT, 2.2, |m| { m.sphere(x, 0.06, z, 0.36, 0.07, 0.3, 8, hx("#ff5a14")); });
      b.lamp([x, 0.9, z + 0.2], [1.0, 0.45, 0.13], 2.6, 7.0, Fx::Fire); halo(&mut b.glow, x, 0.6, z + 0.2, 1.9, [1.0, 0.38, 0.09], 0.4); }
    for (x, z, r) in [(7.6f32, -4.6f32, 0.25f32), (12.5, -4.5, -0.3), (8.7, -6.0, 0.08)] { b.g(WOOD, 0.0, |m| rod(m, [x - 0.95, 0.24, z + r], [x + 0.95, 0.24, z - r], 0.23, 12, hx("#6b4428"))); }
    b.fan(7.3, 0.06, -4.5, 0.95, true); b.fan(8.2, 0.06, -4.7, 0.95, true); b.fan(12.2, 0.06, -4.4, 0.95, true); b.fan(13.0, 0.06, -4.6, 0.95, true); b.fan(8.9, 0.06, -5.9, 0.95, true);
    // the camper van
    { let (x, z) = (0.6, -7.6); b.g(GLOSS, 0.1, |m| { bevel(m, x - 2.7, 0.45, z - 1.05, x + 2.7, 1.45, z + 1.05, 0.12, hx("#2e8f8a")); bevel(m, x - 2.6, 1.42, z - 1.0, x + 2.55, 2.75, z + 1.0, 0.2, hx("#f2ead8")); bevel(m, x - 2.2, 2.72, z - 0.75, x + 1.6, 3.0, z + 0.75, 0.08, hx("#e7dcc4")); });
      b.g(EMIT, 0.9, |m| for i in 0..3 { m.quad([x - 2.1 + i as f32 * 1.25, 1.65, z + 1.012], [x - 1.1 + i as f32 * 1.25, 1.65, z + 1.012], [x - 1.1 + i as f32 * 1.25, 2.35, z + 1.012], [x - 2.1 + i as f32 * 1.25, 2.35, z + 1.012], hx("#ffcf80")); }); b.g(DARKGLASS, 0.0, |m| { m.quad([x + 1.75, 1.6, z + 1.015], [x + 2.4, 1.6, z + 1.015], [x + 2.25, 2.4, z + 1.015], [x + 1.75, 2.4, z + 1.015], hx("#3a3340")); });
      for dx in [-1.7f32, 1.7] { b.g(PLAIN, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, -0.12, 0.0, 0.42, 0.42, 0.24, 20, hx("#17130f"), true); xf(m, f, &t2(&at(x + dx, 0.42, z + 0.98), &rx(PI / 2.0))); }); b.g(METAL, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.24, 0.2, 0.14, 14, hx("#d6d2c8"), true); xf(m, f, &t2(&at(x + dx, 0.42, z + 0.98), &rx(PI / 2.0))); }); }
      b.g(CLOTH, 0.4, |m| for i in 0..8 { let a = x - 2.4 + i as f32 * 0.5; m.quad([a, 2.0, z + 2.6], [a + 0.5, 2.0, z + 2.6], [a + 0.5, 2.62, z + 1.0], [a, 2.62, z + 1.0], if i % 2 == 0 { hx("#e2572b") } else { hx("#f6efdf") }); }); b.g(METAL, 0.2, |m| { tube(m, x - 2.35, 0.0, z + 2.55, 0.03, 0.03, 2.0, 6, hx("#d0d0d0"), false); tube(m, x + 1.55, 0.0, z + 2.55, 0.03, 0.03, 2.0, 6, hx("#d0d0d0"), false); });
      b.string([x - 2.7, 3.0, z + 1.2], [x + 3.9, 3.2, z + 0.4], 0.25, 9, &["#ffcf7a", "#ff8a5a"]); b.lamp([x, 1.9, z + 2.0], [1.0, 0.68, 0.35], 1.8, 5.0, Fx::Steady); b.fan(x - 1.4, 0.0, z + 2.0, 1.0, false); b.fan(x + 0.6, 0.0, z + 1.9, 1.0, false); }
    // tents
    for (x, z, k) in [(18.6f32, -8.6f32, "#e8a13a"), (21.4, -10.2, "#4f7fb0")] { let k = hx(k); b.g(CLOTH, 0.3, |m| { let (a, d, e, f) = ([x - 1.3, 0.0, z + 0.9], [x + 1.3, 0.0, z + 0.9], [x, 1.7, z + 0.5], [x, 1.55, z - 1.2]); m.quad(a, [x - 0.35, 0.0, z + 0.95], e, e, k); m.quad([x + 0.35, 0.0, z + 0.95], d, e, e, k); m.quad([x - 1.4, 0.0, z - 1.4], a, e, f, k); m.quad(d, [x + 1.4, 0.0, z - 1.4], f, e, k); }); b.g(EMIT, 0.5, |m| { m.quad([x - 0.35, 0.0, z + 0.7], [x + 0.35, 0.0, z + 0.7], [x, 1.5, z + 0.5], [x, 1.5, z + 0.5], hx("#ffb45a")); }); }
    for x in [15.4f32, 16.9, 23.6, 24.6, -6.2, -5.0] { b.fan(x, 0.0, -6.6, 1.0, false); }
    // roadside sign and a broken fence
    { let u = b.paint(c, 320.0, 160.0, |c| { c.fill_style("#1c6b43"); c.fill_rect(0.0, 0.0, 320.0, 160.0); c.stroke_style("#f3efe0"); c.line_width(6.0); c.stroke_rect(8.0, 8.0, 304.0, 144.0); c.fill_style("#f3efe0"); c.font("44px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("SUNDOWN", 160.0, 52.0); c.font("30px Bungee"); c.fill_text("POP. 20 + YOU", 160.0, 108.0); }); b.g(WOOD, 1.0, |m| { m.b(25.6, 0.0, -7.6, 25.75, 2.6, -7.45, hx("#6b4a30")); m.b(27.6, 0.0, -7.6, 27.75, 2.6, -7.45, hx("#6b4a30")); }); b.panel(u, 25.3, 1.4, -7.4, 2.8, 1.4, 0.05); }
    b.g(WOOD, 0.0, |m| { for i in 0..22 { let x = -13.0 + i as f32 * 2.1; if (3..=15).contains(&i) { continue; } m.b(x, 0.0, -9.6, x + 0.13, 1.05, -9.47, hx("#7b563a")); rod(m, [x, 0.8, -9.5], [x + 2.1, 0.74, -9.5], 0.05, 6, hx("#7b563a")); rod(m, [x, 0.45, -9.5], [x + 2.1, 0.5, -9.5], 0.05, 6, hx("#7b563a")); } });
}

// ================================================================ WAREHOUSE RAVE
fn rave(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.045, 0.03, 0.085], amb_g: [0.03, 0.015, 0.05], fog: [0.040, 0.012, 0.075], fog_d: 0.018, fog_low: 0.22, key: [0.1, 1.0, 0.7], key_c: [0.10, 0.08, 0.16], wet: 0.42, refl: 1.25, expo: 1.4, led: [10.0, 3.6, 1.2, 5.0], part: (3.0, 0.10, 0.045, 60), grade: [[1.0, 0.93, 1.10], [1.02, 0.99, 1.04]], sat: 1.25, crowd_lit: 0.95, ..Default::default() };
    b.fl(CONCRETE, 1.0, |m| { m.quad([-16.0, 0.0, 6.0], [36.0, 0.0, 6.0], [36.0, 0.0, -15.0], [-16.0, 0.0, -15.0], hx("#3a3844")); });
    b.g(METAL, 0.5, |m| { for i in 0..88 { let x = -16.0 + i as f32 * 0.6; let z = if i % 2 == 0 { -15.0 } else { -14.88 }; m.quad([x, 0.0, z], [x + 0.6, 0.0, z], [x + 0.6, 9.0, z], [x, 9.0, z], hx("#3b3648")); } });
    b.up(METAL, 0.4, |m| { for i in 0..11 { let x = -15.0 + i as f32 * 5.0; m.b(x, 8.0, -15.0, x + 0.3, 8.4, 4.0, hx("#241f30")); } m.quad([-16.0, 8.6, -15.0], [36.0, 8.6, -15.0], [36.0, 8.6, 4.0], [-16.0, 8.6, 4.0], hx("#17141f")); });
    // light rig
    for z in [-3.2f32, -8.8] { b.up(METAL, 0.1, |m| { for (dy, dz) in [(0.0, 0.0), (0.42, 0.0), (0.21, 0.36)] { rod(m, [-14.0, 6.0 + dy, z + dz], [34.0, 6.0 + dy, z + dz], 0.04, 6, hx("#8d8a9c")); } for i in 0..64 { let x = -14.0 + i as f32 * 0.75; rod(m, [x, 6.0, z], [x + 0.75, 6.42, z], 0.022, 5, hx("#8d8a9c")); rod(m, [x, 6.0, z], [x + 0.37, 6.21, z + 0.36], 0.022, 5, hx("#8d8a9c")); } }); }
    // stage, screen, speaker towers
    b.g(PLAIN, 0.0, |m| bevel(m, 3.4, 0.0, -13.6, 16.6, 1.0, -9.8, 0.05, hx("#1a1722"))); b.g(EMIT, 3.0, |m| { m.b(3.4, 0.9, -9.79, 16.6, 0.97, -9.76, hx("#b04dff")); }); b.g(LED, 1.0, |m| { m.quad([3.6, 0.08, -9.78], [16.4, 0.08, -9.78], [16.4, 0.86, -9.78], [3.6, 0.86, -9.78], hx("#101010")); });
    b.g(LED, 0.0, |m| { m.quad([4.4, 1.2, -14.2], [15.6, 1.2, -14.2], [15.6, 6.4, -14.2], [4.4, 6.4, -14.2], hx("#101010")); m.quad([-3.4, 1.6, -14.4], [0.4, 1.6, -14.4], [0.4, 5.6, -14.4], [-3.4, 5.6, -14.4], hx("#101010")); m.quad([19.6, 1.6, -14.4], [23.4, 1.6, -14.4], [23.4, 5.6, -14.4], [19.6, 5.6, -14.4], hx("#101010")); });
    b.g(METAL, 0.2, |m| { m.b(4.2, 1.0, -14.6, 15.8, 6.6, -14.25, hx("#15131c")); m.b(-3.6, 0.0, -14.8, 0.6, 5.8, -14.45, hx("#15131c")); m.b(19.4, 0.0, -14.8, 23.6, 5.8, -14.45, hx("#15131c")); });
    b.g(PLAIN, 0.0, |m| bevel(m, 8.3, 1.0, -12.2, 11.7, 2.1, -11.2, 0.06, hx("#201c2b"))); b.g(EMIT, 2.6, |m| { m.b(8.4, 1.95, -11.19, 11.6, 2.02, -11.16, hx("#39ff6a")); }); b.g(GLOSS, 0.1, |m| for x in [8.9f32, 11.1] { tube(m, x, 2.1, -11.7, 0.42, 0.42, 0.05, 20, hx("#0d0d10"), true); tube(m, x, 2.15, -11.7, 0.12, 0.12, 0.01, 12, hx("#ff8a2a"), true); });
    let u = b.paint(c, 420.0, 110.0, |c| { c.fill_style("#ffffff"); c.font("74px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("DJ FILIBUSTER", 210.0, 58.0); }); b.panel(u, 8.5, 1.15, -11.18, 3.0, 0.72, 2.0); b.fan(10.0, 1.0, -12.4, 1.12, false);
    for s in [1.9f32, 18.1] { for k in 0..4 { b.speaker(s, 0.0 + k as f32 * 1.22, -11.4, 1.2); } } for s in [0.4f32, 19.6] { for k in 0..3 { b.speaker(s, k as f32 * 1.05, -10.9, 1.02); } }
    b.neon(c, "BASS", 5.9, 7.3, -14.0, 1.15, "#ff2bd6", true); b.neon(c, "HAZARD", 14.4, 7.3, -14.0, 1.15, "#ff2bd6", false); b.neon(c, "EXIT?", -5.6, 3.4, -14.6, 0.7, "#ff5a3c", true); b.neon(c, "WATER HERE", 26.4, 3.2, -14.6, 0.6, "#3fd7ff", false);
    for (i, x) in [3.0f32, 10.0, 17.0].into_iter().enumerate() { b.lamp([x, 5.6, -7.6], [1.0, 1.0, 1.0], 6.0, 13.0, Fx::Cycle); let _ = i; } b.lamp([10.0, 3.8, -12.2], [0.7, 0.3, 1.0], 6.0, 13.0, Fx::Beat); b.lamp([5.0, 5.5, 1.5], [0.5, 0.3, 1.0], 2.6, 11.0, Fx::Steady); b.lamp([15.0, 5.5, 1.5], [0.2, 0.7, 1.0], 2.6, 11.0, Fx::Steady);
    // three deep and nobody standing still
    for r in 0..3 { for i in 0..15 { let x = -5.0 + i as f32 * 2.1 + b.rr(-0.5, 0.5) + r as f32 * 0.7; let z = -5.2 - r as f32 * 1.35 + b.rr(-0.25, 0.25); b.fan(x, 0.0, z, 1.0, false); } }
    b.g(METAL, 0.2, |m| { for i in 0..20 { let x = -10.0 + i as f32 * 2.1; for y in [0.35f32, 1.02] { rod(m, [x, y, -4.3], [x + 1.95, y, -4.3], 0.035, 6, hx("#a9a6b8")); } for k in 0..8 { rod(m, [x + k as f32 * 0.278, 0.35, -4.3], [x + k as f32 * 0.278, 1.02, -4.3], 0.015, 5, hx("#a9a6b8")); } tube(m, x, 0.0, -4.3, 0.035, 0.035, 1.02, 6, hx("#a9a6b8"), true); } });
}

// ================================================================ THE SUPERYACHT
fn yacht(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.15, 0.13, 0.22], amb_g: [0.12, 0.07, 0.07], fog: [0.52, 0.22, 0.22], fog_d: 0.0035, key: [0.36, 0.30, -0.76], key_c: [2.0, 0.95, 0.48], wet: 0.30, refl: 0.9, expo: 0.88, shaft: 0.45, part: (0.0, 0.04, 0.012, 40),
        sky: Some(Sky { top: [0.022, 0.03, 0.13], mid: [0.30, 0.11, 0.26], low: [1.05, 0.40, 0.20], sun: [0.34, 0.085, -0.93], sun_c: [1.8, 0.88, 0.42], stars: 0.6, clouds: 0.9, size: 0.9975, moon: false }), grade: [[0.97, 0.96, 1.06], [1.06, 1.0, 0.94]], sat: 1.15, ..Default::default() };
    b.g(WATER, 0.0, |m| { m.quad([-300.0, -4.2, 20.0], [320.0, -4.2, 20.0], [320.0, -4.2, -250.0], [-300.0, -4.2, -250.0], hx("#123a5c")); });
    b.fl(WOOD, 0.0, |m| { m.quad([-16.0, 0.0, 6.0], [36.0, 0.0, 6.0], [36.0, 0.0, -9.6], [-16.0, 0.0, -9.6], hx("#b98452")); });
    b.g(GLOSS, 0.1, |m| { m.b(-16.0, -4.2, -9.9, 36.0, 0.02, -9.6, hx("#f3f1ec")); m.b(-16.0, 0.0, -9.75, 36.0, 0.30, -9.55, hx("#f3f1ec")); }); b.g(EMIT, 2.2, |m| { m.b(-16.0, 0.14, -9.55, 36.0, 0.18, -9.53, hx("#7fd8ff")); });
    b.g(METAL, 0.0, |m| { for i in 0..34 { let x = -15.0 + i as f32 * 1.5; tube(m, x, 0.3, -9.65, 0.028, 0.028, 0.95, 8, hx("#e6e9ee"), false); } for y in [0.62, 0.92] { rod(m, [-16.0, y, -9.65], [36.0, y, -9.65], 0.016, 6, hx("#e6e9ee")); } }); b.g(WOOD, 0.0, |m| rod(m, [-16.0, 1.27, -9.65], [36.0, 1.27, -9.65], 0.055, 8, hx("#8a5a30")));
    // the upper decks, to the left
    b.g(GLOSS, 0.1, |m| { bevel(m, -14.0, 0.0, -9.4, 3.4, 2.75, -5.6, 0.18, hx("#f5f3ee")); bevel(m, -14.0, 2.75, -9.6, 4.3, 2.95, -5.1, 0.06, hx("#ffffff")); bevel(m, -14.0, 2.95, -9.4, 0.6, 5.2, -6.4, 0.2, hx("#f0eee8")); bevel(m, -14.0, 5.2, -9.6, 1.4, 5.36, -5.9, 0.06, hx("#ffffff")); });
    b.g(DARKGLASS, 0.0, |m| { m.quad([-11.0, 0.9, -5.58], [1.3, 0.9, -5.58], [0.7, 2.2, -5.58], [-11.0, 2.2, -5.58], hx("#3c4658")); m.quad([-11.0, 3.5, -6.38], [-0.4, 3.5, -6.38], [-0.9, 4.7, -6.38], [-11.0, 4.7, -6.38], hx("#3c4658")); });
    b.g(EMIT, 0.8, |m| { for i in 0..5 { let x = -10.4 + i as f32 * 2.3; m.quad([x, 1.0, -5.57], [x + 0.9, 1.0, -5.57], [x + 0.9, 2.1, -5.57], [x, 2.1, -5.57], hx("#ffc87a")); } }); b.g(EMIT, 3.0, |m| { m.b(-14.0, 2.70, -5.12, 4.2, 2.745, -5.09, hx("#7fd8ff")); m.b(-14.0, 5.15, -5.92, 1.3, 5.19, -5.89, hx("#7fd8ff")); }); b.lamp([0.0, 2.3, -4.3], [0.5, 0.82, 1.0], 1.9, 7.0, Fx::Steady);
    b.g(METAL, 0.0, |m| { for i in 0..13 { let x = -13.0 + i as f32 * 1.4; tube(m, x, 2.95, -5.3, 0.022, 0.022, 0.75, 6, hx("#e6e9ee"), false); } rod(m, [-14.0, 3.7, -5.3], [4.1, 3.7, -5.3], 0.03, 8, hx("#e6e9ee")); rod(m, [-14.0, 3.35, -5.3], [4.1, 3.35, -5.3], 0.014, 6, hx("#e6e9ee")); });
    for i in 0..6 { b.fan(-6.2 + i as f32 * 1.75, 2.93, -5.7, 0.95, false); }
    b.g(METAL, 0.1, |m| { rod(m, [-5.0, 5.3, -7.6], [-5.6, 8.6, -7.8], 0.09, 10, hx("#e6e9ee")); rod(m, [-3.4, 5.3, -7.6], [-5.4, 7.8, -7.8], 0.07, 10, hx("#e6e9ee")); }); b.g(GLOSS, 0.0, |m| { m.sphere(-2.0, 6.0, -7.6, 0.62, 0.68, 0.62, 16, hx("#fbfaf6")); });
    let u = b.paint(c, 640.0, 90.0, |c| { c.fill_style("#1b2a4a"); c.font("60px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("M/Y TAX HAVEN", 320.0, 48.0); }); let s = b.sheet(0.1, 0.0, 0.97); b.tq(s, u, [-3.4, 0.22, -5.55], [1.9, 0.22, -5.55], [1.9, 0.92, -5.55], [-3.4, 0.92, -5.55], [1.0; 4]);
    // hot tub, loungers, parasols, bar
    { let (x, z) = (6.6, -7.2); b.g(MARBLE, 0.0, |m| tube(m, x, 0.0, z, 1.75, 1.75, 0.72, 30, hx("#ece8df"), false)); b.g(MARBLE, 0.0, |m| for i in 0..30 { let (a, d) = (i as f32 / 30.0 * TAU, (i + 1) as f32 / 30.0 * TAU); let p = |a: f32, r: f32| [x + a.sin() * r, 0.72, z + a.cos() * r]; m.quad(p(a, 1.75), p(d, 1.75), p(d, 1.45), p(a, 1.45), hx("#f4f1ea")); }); b.g(EMIT, 0.9, |m| tube(m, x, 0.6, z, 1.45, 1.45, 0.04, 26, hx("#3fd0ff"), true)); b.lamp([x, 1.2, z + 0.4], [0.25, 0.8, 1.0], 2.8, 5.0, Fx::Pulse); halo(&mut b.glow, x, 0.8, z + 1.0, 1.6, [0.2, 0.7, 1.0], 0.25); b.fan(x - 0.6, 0.02, z + 0.2, 0.92, true); b.fan(x + 0.5, 0.02, z - 0.3, 0.92, true); }
    for x in [15.6f32, 17.9, 20.2, 22.5] { b.g(WOOD, 0.0, |m| { m.b(x - 0.95, 0.24, -7.6, x + 0.95, 0.32, -6.85, hx("#9c6b3e")); for (dx, dz) in [(-0.8, -7.5), (0.8, -7.5), (-0.8, -6.95), (0.8, -6.95)] { m.b(x + dx - 0.04, 0.0, dz - 0.04, x + dx + 0.04, 0.26, dz + 0.04, hx("#9c6b3e")); } }); b.g(CLOTH, 0.4, |m| { bevel(m, x - 0.92, 0.32, -7.55, x + 0.35, 0.46, -6.9, 0.05, hx("#fbf6ea")); let f = m.d.len(); bevel(m, 0.0, 0.0, -0.32, 0.85, 0.14, 0.33, 0.05, hx("#fbf6ea")); xf(m, f, &t2(&at(x + 0.32, 0.34, -7.22), &rz(0.7))); }); }
    for x in [16.7f32, 21.3] { b.g(METAL, 0.1, |m| tube(m, x, 0.0, -7.9, 0.035, 0.035, 2.7, 8, hx("#e2e2e2"), false)); b.g(CLOTH, 0.3, |m| for i in 0..12 { let (a, d) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU); let p = |a: f32| [x + a.sin() * 1.55, 2.35, -7.9 + a.cos() * 1.3]; m.quad(p(a), p(d), [x, 2.95, -7.9], [x, 2.95, -7.9], if i % 2 == 0 { hx("#f7f2e6") } else { hx("#1f6fae") }); }); }
    for (i, x) in [16.0f32, 18.6, 20.7, 23.2, 12.2, 10.6, 25.4].into_iter().enumerate() { b.fan(x, 0.0, if i > 3 { -8.4 } else { -8.6 }, 1.0, false); }
    for x in [9.2f32, 13.8, 24.4] { b.g(GLOSS, 0.2, |m| for k in 0..16 { let (a, d) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU); rod(m, [x + a.cos() * 0.34, 0.78 + a.sin() * 0.34, -9.5], [x + d.cos() * 0.34, 0.78 + d.sin() * 0.34, -9.5], 0.085, 8, if (k / 2) % 2 == 0 { hx("#ff5a3c") } else { hx("#fbf8f0") }); }); }
    for w in [4.2f32, 9.4, 14.6, 19.8, 25.0, 30.0].windows(2) { b.string([w[0], 3.6, -9.2], [w[1], 3.6, -9.2], 0.45, 7, &["#ffd08a"]); } for x in [4.2f32, 9.4, 14.6, 19.8, 25.0, 30.0] { b.g(METAL, 0.0, |m| tube(m, x, 0.0, -9.2, 0.035, 0.03, 3.65, 8, hx("#e6e9ee"), false)); }
    b.lamp([12.0, 3.4, -6.4], [1.0, 0.72, 0.4], 0.9, 7.0, Fx::Steady); b.lamp([20.5, 3.4, -6.4], [1.0, 0.72, 0.4], 0.9, 7.0, Fx::Steady);
    b.flag_cloth(c, "nyc", 26.6, 2.2, -9.5, 1.5, 1.0, false); b.g(METAL, 0.0, |m| tube(m, 26.6, 0.0, -9.5, 0.04, 0.03, 3.4, 8, hx("#e6e9ee"), true));
    // far away: islands and other people's boats
    for (x, z, w, h) in [(-50.0f32, -170.0f32, 34.0f32, 12.0f32), (75.0, -200.0, 42.0, 15.0), (-8.0, -220.0, 24.0, 6.0)] { b.g(ROCK, 0.0, |m| { m.sphere(x, -5.0, z, w, h, 9.0, 16, hx("#5a3f52")); m.sphere(x + w * 0.5, -5.0, z - 3.0, w * 0.6, h * 0.66, 8.0, 14, hx("#5a3f52")); }); }
    for (x, z, s) in [(-9.0f32, -62.0f32, 2.2f32), (30.0, -80.0, 2.8), (12.0, -120.0, 3.0)] { b.g(GLOSS, 0.3, |m| { bevel(m, x - 2.0 * s, -4.4, z, x + 2.0 * s, -4.0 + 0.35 * s, z + s, 0.1 * s, hx("#e9e4da")); bevel(m, x - 1.2 * s, -4.0 + 0.3 * s, z + 0.1 * s, x + 0.9 * s, -4.0 + 0.8 * s, z + 0.9 * s, 0.08 * s, hx("#f7f4ec")); }); b.g(EMIT, 2.4, |m| { m.b(x - 1.0 * s, -4.0 + 0.45 * s, z + 0.905 * s, x + 0.7 * s, -4.0 + 0.62 * s, z + 0.92 * s, hx("#ffcf80")); }); }
}

// ================================================================ THE SUMMIT HALL
fn summit(c: &mut Ctx, b: &mut Build) {
    b.mood = Mood { amb_s: [0.13, 0.11, 0.09], amb_g: [0.09, 0.05, 0.045], fog: [0.10, 0.065, 0.035], fog_d: 0.007, key: [0.55, 0.85, 0.5], key_c: [0.55, 0.47, 0.36], wet: 0.26, refl: 1.0, expo: 1.25, part: (0.0, 0.02, 0.012, 60), grade: [[1.0, 0.97, 0.98], [1.05, 1.01, 0.93]], ..Default::default() };
    b.fl(MARBLE, 0.0, |m| { m.quad([-14.0, 0.0, 6.0], [34.0, 0.0, 6.0], [34.0, 0.0, -13.0], [-14.0, 0.0, -13.0], hx("#cdb89a")); }); b.fl(MARBLE, 0.0, |m| { for i in -5..13 { let x = i as f32 * 2.9; m.quad([x - 0.45, 0.004, -2.6], [x, 0.004, -2.15], [x + 0.45, 0.004, -2.6], [x, 0.004, -3.05], hx("#5a2028")); } m.quad([-14.0, 0.003, 1.75], [34.0, 0.003, 1.75], [34.0, 0.003, 1.55], [-14.0, 0.003, 1.55], hx("#5a2028")); });
    b.g(CLOTH, 0.2, |m| { m.quad([7.4, 0.012, 6.0], [12.6, 0.012, 6.0], [11.7, 0.012, -9.4], [8.3, 0.012, -9.4], hx("#9c1424")); }); b.g(METAL, 0.0, |m| { m.quad([7.25, 0.011, 6.0], [7.4, 0.011, 6.0], [8.3, 0.011, -9.4], [8.2, 0.011, -9.4], hx(GOLD)); m.quad([12.6, 0.011, 6.0], [12.75, 0.011, 6.0], [11.8, 0.011, -9.4], [11.7, 0.011, -9.4], hx(GOLD)); });
    // walls: dado, panels, cornice, tall windows
    b.g(PLAIN, 0.0, |m| { m.quad([-14.0, 0.0, -13.0], [34.0, 0.0, -13.0], [34.0, 9.0, -13.0], [-14.0, 9.0, -13.0], hx("#a87c52")); }); b.g(WOOD, 1.0, |m| { m.b(-14.0, 0.0, -13.0, 34.0, 1.35, -12.86, hx("#5d3a22")); }); b.g(METAL, 0.0, |m| { m.b(-14.0, 1.35, -13.0, 34.0, 1.43, -12.8, hx(GOLD)); m.b(-14.0, 7.5, -13.0, 34.0, 7.62, -12.7, hx(GOLD)); });
    for i in 0..9 { let x = -11.0 + i as f32 * 5.2; if (7.0..13.0).contains(&x) { continue; } b.g(EMIT, 0.55, |m| { m.quad([x - 0.85, 1.9, -12.95], [x + 0.85, 1.9, -12.95], [x + 0.85, 6.6, -12.95], [x - 0.85, 6.6, -12.95], hx("#3a5fae")); }); b.g(WOOD, 1.0, |m| { m.b(x - 0.95, 1.8, -12.95, x - 0.82, 6.75, -12.8, hx("#e6d8bc")); m.b(x + 0.82, 1.8, -12.95, x + 0.95, 6.75, -12.8, hx("#e6d8bc")); m.b(x - 0.95, 6.6, -12.95, x + 0.95, 6.8, -12.8, hx("#e6d8bc")); m.b(x - 0.04, 1.8, -12.94, x + 0.04, 6.6, -12.85, hx("#e6d8bc")); for y in [3.0f32, 4.2, 5.4] { m.b(x - 0.9, y, -12.94, x + 0.9, y + 0.07, -12.85, hx("#e6d8bc")); } });
        b.g(CLOTH, 1.0, |m| for s in [-1.0f32, 1.0] { for k in 0..5 { let a = x + s * (0.95 + k as f32 * 0.13); let d = if k % 2 == 0 { 0.12 } else { 0.0 }; let e = if k % 2 == 0 { 0.0 } else { 0.12 }; let (p, q) = (a, a + s * 0.13); let (p, q, d, e) = if s > 0.0 { (p, q, d, e) } else { (q, p, e, d) }; m.quad([p, 0.1, -12.6 + d], [q, 0.1, -12.6 + e], [q, 7.1, -12.7 + e], [p, 7.1, -12.7 + d], hx("#7d1626")); } }); }
    b.up(PLAIN, 0.0, |m| { m.quad([-14.0, 8.4, -13.0], [34.0, 8.4, -13.0], [34.0, 8.4, 4.0], [-14.0, 8.4, 4.0], hx("#d9c7a0")); for i in 0..14 { m.b(-14.0 + i as f32 * 3.6, 8.0, -13.0, -13.6 + i as f32 * 3.6, 8.4, 4.0, hx("#e9dcc0")); } for j in 0..5 { m.b(-14.0, 8.05, -12.6 + j as f32 * 3.4, 34.0, 8.4, -12.25 + j as f32 * 3.4, hx("#e9dcc0")); } });
    // columns
    for i in 0..8 { let x = -7.5 + i as f32 * 5.0; let z = -8.6; b.g(MARBLE, 0.0, |m| { let n = 40; for k in 0..n { let (a, d) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU); let r = |k: usize| if k % 2 == 0 { 0.52 } else { 0.465 }; let p = |a: f32, r: f32, y: f32| [x + a.sin() * r, y, z + a.cos() * r]; m.quad(p(a, r(k), 0.5), p(d, r(k + 1), 0.5), p(d, r(k + 1) * 0.86, 7.3), p(a, r(k) * 0.86, 7.3), hx("#efe6d2")); } bevel(m, x - 0.72, 0.0, z - 0.72, x + 0.72, 0.32, z + 0.72, 0.05, hx("#efe6d2")); tube(m, x, 0.32, z, 0.66, 0.54, 0.2, 26, hx("#efe6d2"), false); }); b.g(METAL, 0.0, |m| { tube(m, x, 7.2, z, 0.46, 0.7, 0.45, 26, hx(GOLD), true); bevel(m, x - 0.76, 7.65, z - 0.76, x + 0.76, 8.0, z + 0.76, 0.05, hx(GOLD)); }); }
    // the dais
    b.g(MARBLE, 0.0, |m| { bevel(m, 5.4, 0.0, -12.8, 14.6, 0.28, -9.6, 0.04, hx("#e6dcc8")); bevel(m, 6.0, 0.28, -12.8, 14.0, 0.56, -10.2, 0.04, hx("#e6dcc8")); }); b.g(WOOD, 1.0, |m| { bevel(m, 9.35, 0.56, -11.3, 10.65, 1.75, -10.6, 0.05, hx("#6a1f22")); bevel(m, 9.2, 1.72, -11.4, 10.8, 1.86, -10.5, 0.03, hx("#7d2b2a")); });
    let seal = |c: &mut Ctx| { c.fill_style("#12244f"); c.begin_path(); c.circle(128.0, 128.0, 124.0); c.fill(); c.stroke_style("#d4af37"); c.line_width(9.0); c.begin_path(); c.circle(128.0, 128.0, 118.0); c.stroke(); c.line_width(3.0); c.begin_path(); c.circle(128.0, 128.0, 84.0); c.stroke(); c.fill_style("#d4af37"); for i in 0..20 { let a = i as f32 / 20.0 * TAU; c.begin_path(); c.circle(128.0 + a.cos() * 101.0, 128.0 + a.sin() * 101.0, 5.0); c.fill(); } c.font("46px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("G20", 128.0, 112.0); c.font("20px Bungee"); c.fill_text("HIGH OFFICE", 128.0, 150.0); };
    let u = b.paint(c, 256.0, 256.0, seal); let s = b.sheet(0.25, 0.0, 0.99); b.tq(s, u, [9.62, 0.8, -10.58], [10.38, 0.8, -10.58], [10.38, 1.56, -10.58], [9.62, 1.56, -10.58], [1.0; 4]); b.tq(s, u, [8.5, 3.6, -12.84], [11.5, 3.6, -12.84], [11.5, 6.6, -12.84], [8.5, 6.6, -12.84], [1.0; 4]);
    b.g(METAL, 0.0, |m| for x in [9.75f32, 10.0, 10.25] { rod(m, [x, 1.86, -10.8], [x + (x - 10.0) * 0.4, 2.18, -10.6], 0.012, 5, hx("#222222")); m.sphere(x + (x - 10.0) * 0.4, 2.2, -10.6, 0.04, 0.06, 0.04, 6, hx("#222222")); }); b.fan(10.0, 0.56, -11.7, 1.0, false);
    // flags of the room
    for (i, id) in ["usa", "china", "eu", "uk", "france", "india", "germany", "brazil", "japan", "canada", "mexico", "italy"].into_iter().enumerate() { let x = if i < 6 { 5.9 - i as f32 * 1.45 } else { 14.1 + (i - 6) as f32 * 1.45 }; let z = -11.4 + (i % 2) as f32 * 0.35; b.g(METAL, 0.0, |m| { tube(m, x, 0.0, z, 0.2, 0.16, 0.08, 14, hx(GOLD), true); tube(m, x, 0.08, z, 0.028, 0.022, 3.5, 8, hx(GOLD), true); m.sphere(x, 3.62, z, 0.07, 0.09, 0.07, 8, hx(GOLD)); }); b.flag_cloth(c, id, x + 0.02, 2.35, z, 1.2, 0.85, false); }
    // chandeliers
    for x in [0.0f32, 10.0, 20.0] { let (y, z) = (6.1, -5.6); b.up(METAL, 0.0, |m| { rod(m, [x, y + 0.4, z], [x, 8.4, z], 0.03, 6, hx(GOLD)); tube(m, x, y, z, 0.1, 0.24, 0.5, 14, hx(GOLD), true); for r in 0..2 { let (n, rad, yy) = if r == 0 { (12, 1.25, y) } else { (8, 0.75, y + 0.5) }; for k in 0..n { let a = k as f32 / n as f32 * TAU; let d = (k + 1) as f32 / n as f32 * TAU; rod(m, [x + a.sin() * rad, yy, z + a.cos() * rad], [x + d.sin() * rad, yy, z + d.cos() * rad], 0.03, 6, hx(GOLD)); rod(m, [x, yy + 0.1, z], [x + a.sin() * rad, yy, z + a.cos() * rad], 0.014, 4, hx(GOLD)); } } }); for r in 0..2 { let (n, rad, yy) = if r == 0 { (12, 1.25, y) } else { (8, 0.75, y + 0.5) }; for k in 0..n { let a = k as f32 / n as f32 * TAU; b.up(EMIT, 4.0, |m| { m.sphere(x + a.sin() * rad, yy + 0.13, z + a.cos() * rad, 0.05, 0.09, 0.05, 6, hx("#ffe6b4")); }); } } halo(&mut b.glow, x, y + 0.3, z + 1.3, 2.8, [1.0, 0.75, 0.42], 0.42); b.lamp([x, y - 0.4, z + 0.6], [1.0, 0.80, 0.52], 3.6, 13.0, Fx::Steady); }
    b.lamp([10.0, 4.6, -10.0], [1.0, 0.86, 0.62], 2.6, 7.0, Fx::Steady);
    // the press, and the front rows
    b.g(METAL, 0.0, |m| for i in 0..17 { let x = -8.0 + i as f32 * 2.2; if (6.8..13.0).contains(&x) { continue; } tube(m, x, 0.0, -4.4, 0.15, 0.03, 0.05, 14, hx(GOLD), true); tube(m, x, 0.04, -4.4, 0.03, 0.03, 0.95, 8, hx(GOLD), false); m.sphere(x, 1.03, -4.4, 0.06, 0.06, 0.06, 8, hx(GOLD)); }); b.g(CLOTH, 0.1, |m| for i in 0..16 { let x = -8.0 + i as f32 * 2.2; if (4.7..13.0).contains(&x) { continue; } for k in 0..8 { let p = |t: f32| [x + 2.2 * t, 0.94 - 0.28 * 4.0 * t * (1.0 - t), -4.4]; rod(m, p(k as f32 / 8.0), p((k + 1) as f32 / 8.0), 0.035, 6, hx("#8e1226")); } });
    for i in 0..18 { let x = -7.0 + i as f32 * 1.98; if (7.0..12.9).contains(&x) { continue; } b.fan(x, 0.0, -5.4 - (i % 2) as f32 * 0.8, 1.0, false); }
    for (i, x) in [-4.6f32, 1.2, 4.6, 15.4, 19.0, 24.4].into_iter().enumerate() { let z = -6.9; b.g(METAL, 0.4, |m| { for a in 0..3 { let t = a as f32 * 2.1 + 0.5; rod(m, [x + t.sin() * 0.42, 0.0, z + t.cos() * 0.42], [x, 1.45, z], 0.025, 5, hx("#1c1c20")); } bevel(m, x - 0.2, 1.45, z - 0.35, x + 0.2, 1.78, z + 0.2, 0.03, hx("#1f2026")); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.11, 0.14, 0.28, 12, hx("#0d0d10"), true); xf(m, f, &t2(&at(x, 1.62, z + 0.2), &rx(PI / 2.0))); }); b.g(EMIT, 4.0, |m| { m.sphere(x + 0.14, 1.83, z + 0.1, 0.03, 0.03, 0.03, 5, hx("#ff2020")); }); if i % 2 == 0 { b.lamp([x, 1.9, z + 0.8], [0.9, 0.95, 1.0], 11.0, 8.0, Fx::Flash); } }
}

// ================================================================ things that move
pub fn animate(id: &str, t: f32, beat: f32, m: &mut Moving) {
    let col = |i: usize| [[1.0f32, 0.08, 0.6], [0.1, 0.9, 1.0], [0.3, 1.0, 0.25], [1.0, 0.45, 0.05], [0.55, 0.15, 1.0]][i % 5];
    match id {
        "rooftop" => {
            for (i, (x, s)) in [(-14.0f32, 0.31f32), (9.0, -0.24), (31.0, 0.27)].into_iter().enumerate() { let a = (t * s + i as f32 * 2.0).sin() * 0.55; cone(&mut m.beam, [x, -6.0, -58.0], [x + a.sin() * 60.0, 46.0, -70.0], 0.7, 5.0, [0.55, 0.7, 1.0], 0.5); }
            let s = m.o.d.len(); let (x, y, z) = (13.2, 2.52, -6.6); let a = t * 1.1; for k in 0..4 { let r = a + k as f32 * PI / 2.0; let (sx, cx) = r.sin_cos(); m.o.quad([x - cx * 0.09, y, z + sx * 0.09], [x + cx * 0.09, y, z - sx * 0.09], [x + sx * 2.7 + cx * 0.09, y + 0.03, z + cx * 2.7 - sx * 0.09], [x + sx * 2.7 - cx * 0.09, y + 0.03, z + cx * 2.7 + sx * 0.09], hx("#20232b")); } stamp(&mut m.o, s, METAL, 0.5);
            for (i, x) in [1.0f32, 3.1, 18.6].into_iter().enumerate() { let s = m.o.d.len(); for k in 0..5 { let r = t * (5.0 + i as f32) + k as f32 * TAU / 5.0; let f = m.o.d.len(); m.o.quad([-0.05, 0.04, 0.0], [0.05, 0.04, 0.0], [0.1, 0.33, 0.0], [-0.06, 0.33, 0.0], hx("#8b92a0")); xf(&mut m.o, f, &t2(&at(x + 0.42, 0.72, -7.45), &rz(r))); } stamp(&mut m.o, s, METAL, 0.3); }
            flame(m, 3.4, 0.45, -5.6, 0.55, t);
            let k = (t * 0.05).rem_euclid(1.0); let (x, y) = (-60.0 + k * 150.0, 24.0 + k * 6.0); halo(&mut m.glow, x, y, -100.0, 1.0, [1.0, 1.0, 1.0], 0.9); if (t * 1.6).fract() < 0.15 { halo(&mut m.glow, x + 1.2, y, -100.0, 1.6, [1.0, 0.1, 0.1], 1.0); }
        }
        "mesa" => {
            flame(m, 10.0, 0.08, -3.6, 1.15, t);
            for i in 0..14 { let f = i as f32; let l = (t * (0.35 + 0.05 * (f * 1.7).sin()) + f * 0.31).fract(); halo(&mut m.glow, 10.0 + (f * 4.0 + l * 7.0).sin() * 0.45 * (0.3 + l) + l * 0.5, 0.4 + l * 3.6, -3.6 + (f * 2.0).cos() * 0.25, 0.05, [1.0, 0.42, 0.08], (1.0 - l) * 1.4); }
            // tumbleweed
            let k = (t * 0.075).fract(); let (x, y, z) = (-14.0 + k * 50.0, 0.42 + (t * 3.6).sin().abs() * 0.42, -5.2); let s = m.o.d.len(); for i in 0..9 { let a = i as f32 * 0.7; let f = m.o.d.len(); let n = 12; for j in 0..n { let (p, q) = (j as f32 / n as f32 * TAU, (j + 1) as f32 / n as f32 * TAU); let r = 0.4; m.o.quad([p.cos() * r, p.sin() * r, -0.012], [q.cos() * r, q.sin() * r, -0.012], [q.cos() * r * 0.95, q.sin() * r * 0.95, 0.012], [p.cos() * r * 0.95, p.sin() * r * 0.95, 0.012], hx("#8a6636")); } xf(&mut m.o, f, &t2(&at(x, y, z), &t2(&rz(-t * 4.0), &t2(&ry(a), &rx(a * 1.3))))); } stamp(&mut m.o, s, PLAIN, 0.0);
            // the coyotes are watching
            for (i, (x, z)) in [(4.7f32, -12.6f32), (15.4, -13.4), (-7.2, -12.4), (26.8, -12.6)].into_iter().enumerate() { let b = (t * 0.6 + i as f32 * 1.9).sin(); if b < -0.93 || (t * 0.11 + i as f32 * 0.27).fract() < 0.25 { continue; } for s in [-0.07f32, 0.07] { halo(&mut m.glow, x + s, 0.62, z, 0.07, [1.0, 0.8, 0.2], 1.6); } }
            for i in 0..3 { let f = i as f32; let k = (t * 0.02 + f * 0.33).fract(); let (x, y) = (-20.0 + k * 60.0, 11.0 + f * 1.4 + (t * 0.4 + f).sin()); bird(m, x, y, -40.0 - f * 6.0, 0.9, t * 4.0 + f); }
        }
        "rave" => {
            for i in 0..6 { let f = i as f32; let x = -0.5 + f * 4.2; let a = (t * (0.7 + 0.11 * f) + f * 1.3).sin() * 0.8; let b = (t * 0.53 + f * 2.1).cos() * 3.0; let c = col(i + (t * 0.5) as usize); cone(&mut m.beam, [x, 5.95, -3.2], [x + a * 5.0, 0.0, -3.2 + b * 0.8], 0.12, 1.0, c, 0.30 + 0.35 * beat); halo(&mut m.glow, x, 5.95, -3.0, 0.45, c, 0.9); }
            for i in 0..8 { let f = i as f32; let a = PI / 2.0 + ((t * (0.9 + f * 0.07) + f * 0.8).sin()) * 1.15; let c = col(i / 2); let (x0, y0) = (6.0 + f * 1.15, 2.35); let (x1, y1) = (x0 + a.cos() * 34.0, y0 + a.sin().abs() * 9.0 + (t * 1.3 + f).sin() * 3.0); let k = if (t * 2.1 + f * 0.25).fract() < 0.8 { 1.2 } else { 0.2 }; line(&mut m.glow, [x0, y0, -10.8], [x1, y1, 1.5], 0.035, c, k); line(&mut m.glow, [x0, y0, -10.8], [x1, y1, 1.5], 0.16, c, k * 0.22); }
            // mirror ball
            let (x, y, z) = (10.0, 5.1, -5.2); let s = m.o.d.len(); m.o.sphere(0.0, 0.0, 0.0, 0.62, 0.62, 0.62, 18, hx("#d7dbe6")); xf(&mut m.o, s, &t2(&at(x, y, z), &ry(t * 0.6))); stamp(&mut m.o, s, TILE, 0.11); let s = m.o.d.len(); rod(&mut m.o, [x, y + 0.6, z], [x, 8.5, z], 0.02, 5, hx("#555555")); stamp(&mut m.o, s, PLAIN, 0.0);
            for i in 0..40 { let f = i as f32; let a = t * 0.6 + f * 2.399; let e = (f * 0.618).fract() * 1.1 + 0.12; let (dx, dz) = (a.sin(), a.cos()); let r = y / e.tan().max(0.15); if r > 20.0 { continue; } let (px, pz) = (x + dx * r, z + dz * r); if pz > 3.5 || pz < -13.0 { continue; } let q = 0.13 + r * 0.012; let c = col(i); m.glow.quad([px - q * 1.5, 0.02, pz + q], [px + q * 1.5, 0.02, pz + q], [px + q * 1.5, 0.02, pz - q], [px - q * 1.5, 0.02, pz - q], [c[0] * 0.5 + 0.5, c[1] * 0.5 + 0.5, c[2] * 0.5 + 0.5, 0.7]); }
        }
        "yacht" => {
            for i in 0..6 { let f = i as f32; let k = (t * 0.03 + f * 0.17).fract(); bird(m, -16.0 + k * 54.0, 6.0 + f * 0.7 + (t * 0.8 + f).sin() * 0.5, -22.0 - f * 3.0, 0.42, t * 7.0 + f * 1.3); }
            for i in 0..5 { let f = i as f32; let l = (t * 0.5 + f * 0.2).fract(); halo(&mut m.glow, 6.6 + (f * 2.7).sin() * 0.9, 0.75 + l * 1.6, -6.9, 0.5 + l * 0.6, [0.7, 0.85, 1.0], 0.10 * (1.0 - l) * l * 4.0); }
            let s = (t * 0.9).sin(); m.lamps.push(Lamp { p: [-5.6, 8.7, -7.8], r: 6.0, c: [1.0, 0.1, 0.1], k: if s > 0.7 { 2.0 } else { 0.0 }, fx: Fx::Steady, ph: 0.0 }); if s > 0.7 { halo(&mut m.glow, -5.6, 8.7, -7.7, 0.6, [1.0, 0.1, 0.1], 1.0); }
        }
        "summit" => { for i in 0..12 { let f = i as f32; let k = (t * (0.33 + 0.07 * (f * 1.9).sin()) + f * 0.37).fract(); if k > 0.045 { continue; } let x = -7.0 + f * 2.85; halo(&mut m.glow, x, 1.7 + (i % 3) as f32 * 0.25, -5.0, 1.5, [0.95, 0.97, 1.0], 1.8 * (1.0 - k / 0.045)); } }
        "cave" => { let c = [[1.0f32, 0.15, 0.7], [0.2, 0.8, 1.0], [0.3, 1.0, 0.4]][(t * 0.25) as usize % 3]; halo(&mut m.glow, 21.6, 1.7, -10.2, 1.3, c, 0.14 + 0.05 * (t * 3.0).sin()); }
        _ => {}
    }
}
pub(crate) fn flame(m: &mut Moving, x: f32, y: f32, z: f32, s: f32, t: f32) {
    for i in 0..9 { let f = i as f32; let l = (t * 1.5 + f * 0.111).fract(); let w = (1.0 - l) * 0.36 * s + 0.05; let (cx, cy) = (x + ((t * 3.0 + f * 5.0).sin() * 0.16 + (f * 2.2).sin() * 0.14) * s * (1.0 - l * 0.5), y + l * 1.25 * s); let c = [1.0, 0.62 - 0.45 * l, 0.16 * (1.0 - l)]; m.glow.quad([cx - w, cy - w * 1.4, z + 0.02 * f], [cx + w, cy - w * 1.4, z + 0.02 * f], [cx + w, cy + w * 1.9, z + 0.02 * f], [cx - w, cy + w * 1.9, z + 0.02 * f], [c[0], c[1], c[2], 1.5 * (1.0 - l) * (l * 8.0).min(1.0)]); }
}
/// A bright line facing the camera (soft across its width).
pub(crate) fn line(m: &mut MB, a: V3, b: V3, w: f32, col: V3, k: f32) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l = (dx * dx + dy * dy).sqrt().max(1e-4); let (nx, ny) = (-dy / l * w, dx / l * w); let c = [col[0], col[1], col[2], k];
    let n = [0.0, 0.0, 1.0]; let q = [([a[0] - nx, a[1] - ny, a[2]], 0.0), ([b[0] - nx * 2.0, b[1] - ny * 2.0, b[2]], 0.0), ([b[0] + nx * 2.0, b[1] + ny * 2.0, b[2]], 1.0), ([a[0] + nx, a[1] + ny, a[2]], 1.0)];
    for i in [0, 1, 2, 0, 2, 3] { m.v(q[i].0, n, c, 0.5, q[i].1); }
}
fn bird(m: &mut Moving, x: f32, y: f32, z: f32, s: f32, a: f32) { let f = a.sin() * 0.5 * s; let st = m.o.d.len(); let k = hx("#17131c"); m.o.quad([x - s, y + f, z], [x, y - 0.06 * s, z], [x, y + 0.08 * s, z], [x - s * 0.9, y + f + 0.05 * s, z], k); m.o.quad([x, y - 0.06 * s, z], [x + s, y + f, z], [x + s * 0.9, y + f + 0.05 * s, z], [x, y + 0.08 * s, z], k); stamp(&mut m.o, st, PLAIN, 0.0); }
