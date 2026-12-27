// HIGH OFFICE — THE GARAGE, the place itself: a 20 x 16 m garage, the driveway in front of it and the street at night.
// Built once into the 3D stage renderer (set3d); x runs left to right, the roll-up door is in the wall at z = -8 and the
// street lies beyond it. Everything that moves is a named part here and is placed every frame by mod.rs and fun.rs.
use std::f32::consts::{PI, TAU};

use super::engine::{hx, MB, M4};
use super::world::{self, Collider, Interact, Kind, Seat};
use crate::gfx::*;
use crate::set3d::sets::*;
use crate::set3d::{Build, Fx, Lamp, Mood, Sky, Uv, V3};

/// Half width, half depth and height of the room.
pub const RW: f32 = 10.0; pub const RD: f32 = 8.0; pub const RH: f32 = 4.0;
/// The garage door opening: left, right, height.
pub const DOOR: (f32, f32, f32) = (-3.6, 4.2, 3.1);
/// Middle of the pool table, half the playing length and width, and the height of the cloth.
pub const POOL: (f32, f32, f32, f32, f32) = (-6.2, 3.1, 1.27, 0.635, 0.80);
/// Middle of the dartboard.
pub const DART: V3 = [-6.9, 1.73, 7.86];
/// Middle of the basketball ring (outside, over the door).
pub const HOOP: V3 = [0.3, 3.05, -8.98];
/// Where the punching bag hangs from.
pub const BAG: V3 = [8.0, 3.75, 5.5];
pub const CAR: (f32, f32) = (2.5, -5.45);
pub const FIRE: V3 = [-6.9, 0.35, -12.6];
pub const SCOPE: V3 = [7.2, 0.0, -14.2];
pub const ROCKETS: V3 = [5.4, 0.0, -17.0];
pub const DJ: V3 = [0.0, 1.0, 7.0];
/// Middles of the three arcade screens' cabinets.
pub const CABS: [f32; 3] = [3.6, 4.7, 5.8];

const UP: V3 = [0.0, 1.0, 0.0];
const RX: V3 = [1.0, 0.0, 0.0];
/// The direction to the right as seen by someone facing each wall.
const ON_LEFT: V3 = [0.0, 0.0, -1.0]; const ON_RIGHT: V3 = [0.0, 0.0, 1.0]; const ON_FRONT: V3 = [-1.0, 0.0, 0.0]; const ON_BACK: V3 = RX;
fn add(a: V3, b: V3, k: f32) -> V3 { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }

/// A soft glow that turns to face the camera.
pub fn orb(m: &mut MB, p: V3, r: f32, col: V3, k: f32) {
    let c = [col[0], col[1], col[2], k];
    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)] { m.v(p, [r, r, 2.0], c, u, v); }
}
/// A skin stretched over rings of points with smooth shading. Every ring has the same number of points.
pub fn loft(m: &mut MB, rings: &[Vec<V3>], col: [f32; 4]) {
    let (n, k) = (rings.len(), rings[0].len());
    let nrm = |i: usize, j: usize| -> V3 {
        let (a, b) = (rings[(i + 1).min(n - 1)][j], rings[i.saturating_sub(1)][j]); let (c, d) = (rings[i][(j + 1).min(k - 1)], rings[i][j.saturating_sub(1)]);
        let (u, v) = ([a[0] - b[0], a[1] - b[1], a[2] - b[2]], [c[0] - d[0], c[1] - d[1], c[2] - d[2]]);
        let q = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt(); if l < 1e-7 { UP } else { [q[0] / l, q[1] / l, q[2] / l] }
    };
    for i in 0..n - 1 { for j in 0..k - 1 { for (a, b) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j), (i + 1, j + 1), (i, j + 1)] { m.v(rings[a][b], nrm(a, b), col, 0.0, 0.0); } } }
}
/// A stuffed box: soft corners, bulging sides, smooth shading. `e` = 2 for a ball, 4 for a cushion, 8 for nearly a box.
pub fn pillow(m: &mut MB, a: V3, b: V3, e: f32, col: [f32; 4]) {
    let c = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]; let h = [(b[0] - a[0]) / 2.0, (b[1] - a[1]) / 2.0, (b[2] - a[2]) / 2.0]; let (nu, nv) = (28, 14);
    let at = |i: usize, j: usize| -> (V3, V3) {
        let (u, v) = (i as f32 / nu as f32 * TAU, (j as f32 / nv as f32 - 0.5) * PI); let d = [v.cos() * u.cos(), v.sin(), v.cos() * u.sin()]; let q = d.map(|x| x.signum() * x.abs().powf(2.0 / e));
        let n = [0, 1, 2].map(|k| q[k].signum() * q[k].abs().powf(e - 1.0) / h[k]); let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6); ([c[0] + q[0] * h[0], c[1] + q[1] * h[1], c[2] + q[2] * h[2]], [n[0] / l, n[1] / l, n[2] / l])
    };
    for i in 0..nu { for j in 0..nv { for (x, y) in [(i, j), (i, j + 1), (i + 1, j + 1), (i, j), (i + 1, j + 1), (i + 1, j)] { let (p, n) = at(x, y); m.v(p, n, col, 0.0, 0.0); } } }
}
/// A flat picture on a wall: its middle, the direction to its right, its size.
fn pic(b: &mut Build, u: Uv, p: V3, r: V3, w: f32, h: f32, emis: f32) { let s = b.sheet(emis, 0.0, 1.0); quad_pic(b, s, u, p, r, w, h); }
fn quad_pic(b: &mut Build, s: usize, u: Uv, p: V3, r: V3, w: f32, h: f32) {
    let q = |x: f32, y: f32| add(add(p, r, x * w / 2.0), UP, y * h / 2.0); b.tq(s, u, q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0), [1.0; 4]);
}
/// A framed picture: dark frame, picture, a little depth.
fn framed(b: &mut Build, u: Uv, p: V3, r: V3, w: f32, h: f32, frame: &str) {
    let n = [-r[2], 0.0, r[0]]; let f = hx(frame);
    b.g(GLOSS, 0.4, |m| for (x, y, ww, hh) in [(0.0, h / 2.0, w + 0.1, 0.05), (0.0, -h / 2.0, w + 0.1, 0.05), (-w / 2.0, 0.0, 0.05, h), (w / 2.0, 0.0, 0.05, h)] {
        let c = add(add(p, r, x), UP, y); let (a, z) = (add(c, r, -ww / 2.0), add(add(c, r, ww / 2.0), n, 0.04)); m.b(a[0].min(z[0]), c[1] - hh / 2.0, a[2].min(z[2]), a[0].max(z[0]), c[1] + hh / 2.0, a[2].max(z[2]), f);
    });
    pic(b, u, add(p, n, 0.012), r, w, h, 0.0);
}
/// A neon word on a wall. The light it throws is in `lamps`.
fn sign(b: &mut Build, c: &mut Ctx, text: &str, p: V3, r: V3, h: f32, col: &str) {
    c.font("64px Bungee"); let tw = c.measure(text) + 40.0; let hh = 100.0;
    let u = b.paint(c, tw, hh, |c| {
        c.font("64px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.line_join("round");
        c.stroke_style(col); c.line_width(9.0); c.global_alpha(0.55); c.stroke_text(text, tw / 2.0, hh / 2.0); c.global_alpha(1.0); c.line_width(5.0); c.stroke_text(text, tw / 2.0, hh / 2.0);
        c.fill_style("#08080c"); c.fill_text(text, tw / 2.0, hh / 2.0); c.stroke_style("#ffffff"); c.line_width(1.8); c.global_alpha(0.9); c.stroke_text(text, tw / 2.0, hh / 2.0);
    });
    let w = h * tw / hh; let s = b.sheet(5.0, 0.0, 0.99); quad_pic(b, s, u, p, r, w, h);
    let (k, n) = (c3(col), (w / h).ceil().max(1.0) as i32); let out = [-r[2], 0.0, r[0]];
    for j in 0..n { let q = add(add(p, r, ((j as f32 + 0.5) / n as f32 - 0.5) * w), out, 0.06); orb(&mut b.glow, q, h * 1.3, k, 0.28); }
}
/// A ring lying in the plane across `axis` (0 = x, 1 = y, 2 = z).
pub fn torus(m: &mut MB, p: V3, r: f32, t: f32, axis: usize, seg: usize, col: [f32; 4]) {
    let at = |i: usize| { let a = i as f32 / seg as f32 * TAU; let (s, c) = (a.sin() * r, a.cos() * r); match axis { 0 => [p[0], p[1] + s, p[2] + c], 1 => [p[0] + s, p[1], p[2] + c], _ => [p[0] + s, p[1] + c, p[2]] } };
    for i in 0..seg { rod(m, at(i), at(i + 1), t, 6, col); }
}
fn wheel(m: &mut MB) { // axle along x, outside at +x
    let f = m.d.len(); tube(m, 0.0, -0.11, 0.0, 0.33, 0.33, 0.2, 26, hx("#0d0d10"), true); tube(m, 0.0, 0.09, 0.0, 0.33, 0.27, 0.02, 26, hx("#17171b"), true); xf(m, f, &rz(-PI / 2.0)); stamp(m, f, PLAIN, 0.0);
    let f = m.d.len(); tube(m, 0.0, 0.05, 0.0, 0.235, 0.225, 0.062, 24, hx("#8f949e"), true); tube(m, 0.0, 0.1, 0.0, 0.2, 0.2, 0.013, 24, hx("#1a1b20"), true);
    for i in 0..5 { let a = i as f32 / 5.0 * TAU; let g = m.d.len(); bevel(m, -0.035, 0.108, 0.0, 0.035, 0.13, 0.212, 0.01, hx("#dfe3ea")); xf(m, g, &ry(a)); } m.sphere(0.0, 0.125, 0.0, 0.05, 0.02, 0.05, 8, hx("#e8ecf2")); xf(m, f, &rz(-PI / 2.0)); stamp(m, f, METAL, 0.1);
}

// ================================================================ how it looks
/// The four switch settings.
pub const MOODS: [&str; 4] = ["HOUSE LIGHTS", "PARTY", "CHILL", "BLACKLIGHT"];
/// Picture settings for a light mood; `open` = how far up the garage door is (0..1).
pub fn mood(k: usize, open: f32) -> Mood {
    let sky = Sky { top: [0.004, 0.008, 0.030], mid: [0.018, 0.028, 0.085], low: [0.16, 0.10, 0.16], sun: [-0.42, 0.40, -0.82], sun_c: [0.62, 0.70, 0.90], stars: 1.0, clouds: 0.7, size: 0.9985, moon: true };
    let base = Mood { fog: [0.03, 0.03, 0.055], fog_d: 0.006, key: [0.22, 1.0, 0.30], sky: Some(sky), wet: 0.0, refl: 1.0, windows: 1.0, sat: 1.03, part: (0.0, 0.02, 0.008, 60), led: [0.0, 1.95, 1.3, 1.3],
        box_: ([0.0, 1.5, -3.5], 11.5, 13.5), out: [0.060, 0.078, 0.138, -RD], door: [DOOR.0, DOOR.1, DOOR.2 * open, 1.0], ..Default::default() };
    match k % 4 {
        0 => Mood { amb_s: [0.25, 0.25, 0.265], amb_g: [0.20, 0.18, 0.17], key_c: [0.66, 0.65, 0.63], house: 1.0, expo: 1.1, grade: [[0.97, 0.98, 1.03], [1.03, 1.01, 0.97]], ..base },
        1 => Mood { amb_s: [0.085, 0.065, 0.14], amb_g: [0.085, 0.05, 0.11], key_c: [0.05, 0.04, 0.09], house: 0.0, expo: 1.25, grade: [[0.98, 0.94, 1.10], [1.06, 0.98, 1.02]], sat: 1.22, part: (0.0, 0.03, 0.012, 110), ..base },
        2 => Mood { amb_s: [0.125, 0.092, 0.082], amb_g: [0.11, 0.075, 0.058], key_c: [0.17, 0.12, 0.08], house: 0.06, expo: 1.18, grade: [[1.0, 0.95, 0.98], [1.07, 1.0, 0.92]], ..base },
        _ => Mood { amb_s: [0.07, 0.03, 0.22], amb_g: [0.08, 0.03, 0.19], key_c: [0.10, 0.03, 0.34], house: 0.0, expo: 1.3, grade: [[0.94, 0.90, 1.20], [1.02, 0.98, 1.10]], sat: 1.3, ..base },
    }
}
/// Every fixed lamp for this frame.
pub fn lamps(k: usize, t: f32, tv: V3, lava: V3, juke: bool) -> Vec<Lamp> {
    let mut v = vec![]; let house = [1.0, 0.0, 0.16, 0.0][k % 4]; let warm: f32 = [0.85, 0.75, 1.35, 0.12][k % 4]; let neon = [0.8, 1.35, 1.1, 1.5][k % 4];
    let mut l = |x: f32, y: f32, z: f32, r: f32, c: V3, k: f32, fx: Fx, ph: f32| if k > 0.01 { v.push(Lamp { p: [x, y, z], r, c, k, fx, ph }); };
    // white tubes over the floor
    l(2.6, 3.7, -5.0, 11.0, [0.86, 0.93, 1.0], 2.6 * house, Fx::Steady, 0.0); l(-5.0, 3.7, -4.6, 10.0, [1.0, 0.93, 0.82], 2.0 * house, Fx::Steady, 0.0); l(4.8, 3.7, 4.2, 10.0, [1.0, 0.93, 0.82], 1.7 * house, Fx::Steady, 0.0);
    l(POOL.0, 1.95, POOL.1, 5.2, [1.0, 0.86, 0.62], 2.3 * (0.35 + 0.65 * warm.min(1.0)), Fx::Steady, 0.0); // over the pool table
    l(-2.75, 1.55, 3.0, 5.0, [1.0, 0.62, 0.30], 1.9 * warm, Fx::Steady, 0.0); l(0.0, 1.35, -1.6, 5.0, tv, 1.5, Fx::Steady, 0.0);
    l(-9.0, 2.7, 0.0, 5.5, [1.0, 0.07, 0.62], 1.9 * neon, Fx::Steady, 0.0); l(9.0, 2.6, 0.0, 5.5, [0.10, 0.45, 1.0], 1.9 * neon, Fx::Steady, 0.0);
    l(7.6, 0.75, 0.0, 4.2, [0.08, 0.55, 1.0], 2.0 * (0.85 + 0.15 * (t * 2.1).sin()), Fx::Steady, 0.0); l(2.75, 0.95, 3.0, 2.6, lava, 1.3, Fx::Steady, 0.0);
    l(4.7, 1.7, 6.3, 4.6, [0.55, 0.16, 1.0], 2.0 * neon, Fx::Steady, 0.0); l(-8.0, 2.5, -6.6, 4.6, [1.0, 0.72, 0.36], 1.7, Fx::Steady, 0.0);
    l(DJ[0], 2.2, 6.2, 4.6, [0.15, 1.0, 0.40], 1.3 * neon, if juke { Fx::Beat } else { Fx::Steady }, 0.0);
    if k % 4 == 1 { // party: colours chase each other round the room
        for i in 0..3 { let a = t * (0.5 + 0.13 * i as f32) + i as f32 * 2.1; l(a.sin() * 5.0, 3.0, 2.0 + a.cos() * 3.4, 8.5, [1.0; 3], 2.6, Fx::Cycle, i as f32 * 0.33); }
    } else if k % 4 == 3 { l(0.0, 3.6, 0.0, 14.0, [0.22, 0.03, 1.0], 2.4, Fx::Steady, 0.0); }
    // outside
    l(FIRE[0], 0.95, FIRE[2], 7.5, [1.0, 0.44, 0.13], 2.8, Fx::Fire, 1.0); l(-6.9, 4.4, -19.4, 13.0, [1.0, 0.70, 0.38], 3.2, Fx::Steady, 0.0);
    l(5.2, 2.6, -8.7, 5.5, [1.0, 0.75, 0.45], 1.4, Fx::Steady, 0.0); l(-4.6, 2.6, -8.7, 5.5, [1.0, 0.75, 0.45], 1.4, Fx::Steady, 0.0);
    v
}

// ================================================================ the set
pub fn build(c: &mut Ctx, b: &mut Build) {
    b.mood = mood(0, 0.0);
    shell(c, b); lounge(c, b); bar(c, b); kitchen(c, b); workshop(c, b); games(c, b); front(c, b); outside(c, b); parts(c, b);
}
fn shell(c: &mut Ctx, b: &mut Build) {
    let wall = hx("#8e8b92");
    b.fl(EPOXY, 0.0, |m| { m.quad([-RW, 0.0, RD], [RW, 0.0, RD], [RW, 0.0, -RD], [-RW, 0.0, -RD], hx("#7d8188")); });
    let (d0, d1, dh) = DOOR;
    b.g(BLOCK, 1.05, |m| {
        m.quad([RW, 0.0, RD], [-RW, 0.0, RD], [-RW, RH, RD], [RW, RH, RD], wall); m.quad([-RW, 0.0, RD], [-RW, 0.0, -RD], [-RW, RH, -RD], [-RW, RH, RD], wall); m.quad([RW, 0.0, -RD], [RW, 0.0, RD], [RW, RH, RD], [RW, RH, -RD], wall);
        m.quad([-RW, 0.0, -RD], [d0, 0.0, -RD], [d0, RH, -RD], [-RW, RH, -RD], wall); m.quad([d1, 0.0, -RD], [RW, 0.0, -RD], [RW, RH, -RD], [d1, RH, -RD], wall); m.quad([d0, dh, -RD], [d1, dh, -RD], [d1, RH, -RD], [d0, RH, -RD], wall);
    });
    // skirting and the steel frame round the door
    b.g(GLOSS, 0.5, |m| { let k = hx("#1c1e24"); m.b(-RW, 0.0, RD - 0.04, RW, 0.13, RD, k); m.b(-RW, 0.0, -RD, -RW + 0.04, 0.13, RD, k); m.b(RW - 0.04, 0.0, -RD, RW, 0.13, RD, k); m.b(-RW, 0.0, -RD, d0 - 0.16, 0.13, -RD + 0.04, k); m.b(d1 + 0.16, 0.0, -RD, RW, 0.13, -RD + 0.04, k); });
    b.g(METAL, 0.6, |m| {
        let k = hx("#4a505c"); m.b(d0 - 0.16, 0.0, -RD - 0.25, d0, dh + 0.1, -RD + 0.14, k); m.b(d1, 0.0, -RD - 0.25, d1 + 0.16, dh + 0.1, -RD + 0.14, k); m.b(d0 - 0.16, dh, -RD - 0.25, d1 + 0.16, dh + 0.16, -RD + 0.14, k);
        for x in [d0 + 0.05, d1 - 0.05] { m.b(x - 0.04, dh + 0.02, -RD + 0.14, x + 0.04, dh + 0.1, -RD + 3.4, hx("#8a909c")); rod(m, [x, dh + 0.1, -RD + 3.3], [x, RH, -RD + 3.3], 0.02, 5, hx("#8a909c")); } // rails
        rod(m, [d0, dh + 0.32, -RD + 0.25], [d1, dh + 0.32, -RD + 0.25], 0.035, 8, hx("#aab0ba")); // spring bar
        m.b(0.1, dh + 0.28, -RD + 2.6, 0.5, dh + 0.55, -RD + 3.1, hx("#d8dce4")); m.b(0.27, dh + 0.12, -RD + 0.2, 0.33, dh + 0.18, -RD + 2.6, hx("#5a5f6a")); // the opener
    });
    // ceiling: boards, steel beams, an air duct, pipes
    b.up(WOOD, 0.0, |m| { m.quad([-RW, RH, -RD], [RW, RH, -RD], [RW, RH, RD], [-RW, RH, RD], hx("#3a3a42")); });
    b.up(METAL, 0.8, |m| { let k = hx("#343a46"); for i in 0..5 { let z = -5.4 + i as f32 * 2.9; m.b(-RW, RH - 0.26, z - 0.02, RW, RH, z + 0.02, k); m.b(-RW, RH - 0.29, z - 0.11, RW, RH - 0.25, z + 0.11, k); } });
    b.up(METAL, 0.35, |m| {
        let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.24, 0.24, 15.9, 20, hx("#aab0ba"), false); xf(m, f, &t2(&at(-8.6, 3.42, -7.95), &rx(PI / 2.0)));
        for i in 0..9 { torus(m, [-8.6, 3.42, -7.0 + i as f32 * 1.75], 0.25, 0.015, 2, 18, hx("#7c828e")); }
        for (x, r, k) in [(9.6f32, 0.045f32, "#a8552f"), (9.42, 0.03, "#8f949e"), (9.3, 0.025, "#b8923a")] { rod(m, [x, 3.75, -7.95], [x, 3.75, 7.95], r, 8, hx(k)); }
    });
    // hexagon lights over the car, long tubes over the rest: these follow the light switch
    b.up(EMIT, 107.0, |m| {
        let r = 0.62; let w = r * 3f32.sqrt();
        for i in 0..5 { for j in 0..5 { if (i == 0 || i == 4) && (j == 0 || j == 4) { continue; } let (x, z) = (2.5 + (i as f32 - 2.0) * r * 1.5, -5.4 + (j as f32 - 2.0) * w + if i % 2 == 1 { w / 2.0 } else { 0.0 }); if z < -7.3 || z > -2.9 { continue; }
            for k in 0..6 { let (a, q) = (k as f32 * PI / 3.0, (k + 1) as f32 * PI / 3.0); rod(m, [x + a.cos() * r, 3.62, z + a.sin() * r], [x + q.cos() * r, 3.62, z + q.sin() * r], 0.022, 4, hx("#eaf4ff")); } } }
        for (x, z) in [(-5.0f32, -4.0f32), (-1.4, 0.6), (4.6, 1.2), (-6.4, 6.2), (4.6, 5.0)] { m.b(x - 0.95, 3.60, z - 0.035, x + 0.95, 3.64, z + 0.035, hx("#fff3df")); }
    });
    b.up(METAL, 0.5, |m| for (x, z) in [(-5.0f32, -4.0f32), (-1.4, 0.6), (4.6, 1.2), (-6.4, 6.2), (4.6, 5.0)] { m.b(x - 1.0, 3.64, z - 0.08, x + 1.0, 3.70, z + 0.08, hx("#3c414c")); for s in [-0.8f32, 0.8] { rod(m, [x + s, 3.7, z], [x + s, RH, z], 0.008, 4, hx("#777777")); } });
    // string lights all round
    let cols = ["#ff5b4a", "#ffc04d", "#5dff7a", "#4db6ff", "#ff4bd6"];
    for i in 0..5 { let x = -9.6 + i as f32 * 3.84; b.string([x, 3.3, 7.8], [x + 3.84, 3.3, 7.8], 0.11, 7, &cols); }
    for i in 0..4 { let z = -7.6 + i as f32 * 3.8; b.string([-9.82, 3.3, z], [-9.82, 3.3, z + 3.8], 0.11, 7, &cols); b.string([9.82, 3.3, z], [9.82, 3.3, z + 3.8], 0.11, 7, &cols); }
    // parking lines, a drain, an oil stain, the door mat
    let u = b.paint(c, 400.0, 200.0, |c| { c.fill_style("#17181d"); c.round_rect(4.0, 4.0, 392.0, 192.0, 14.0); c.fill(); c.stroke_style("#39ff6a"); c.line_width(6.0); c.begin_path(); c.round_rect(18.0, 18.0, 364.0, 164.0, 8.0); c.stroke(); c.fill_style("#d8ffe4"); c.font("44px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("CHECK YOUR", 200.0, 74.0); c.fill_text("AGENDA", 200.0, 124.0); });
    let s = b.sheet(0.0, 0.0, 1.0); b.tq(s, u, [-2.6, 0.012, -6.6], [-0.8, 0.012, -6.6], [-0.8, 0.012, -7.5], [-2.6, 0.012, -7.5], [1.0; 4]);
    b.g(GLOSS, 0.6, |m| { for x in [1.2f32, 3.8] { m.quad([x - 0.05, 0.006, -2.9], [x + 0.05, 0.006, -2.9], [x + 0.05, 0.006, -7.9], [x - 0.05, 0.006, -7.9], hx("#e0b33a")); } for i in 0..12 { let x = d0 + 0.3 + i as f32 * 0.65; m.quad([x, 0.007, -7.78], [x + 0.32, 0.007, -7.78], [x + 0.20, 0.007, -7.96], [x - 0.12, 0.007, -7.96], hx("#e0b33a")); } });
    b.g(METAL, 0.7, |m| for i in 0..18 { let x = -1.2 + i as f32 * 0.07; m.b(x, 0.0, -2.96, x + 0.03, 0.012, -2.72, hx("#3b3f48")); });
    b.shade.b(CAR.0 - 0.9, 0.3, CAR.1 - 2.2, CAR.0 + 0.9, 0.85, CAR.1 + 2.2, hx("#ffffff"));
}
fn lounge(c: &mut Ctx, b: &mut Build) {
    let rug = b.paint(c, 420.0, 420.0, |c| world::t_rug(c, 420.0, 420.0)); let s = b.sheet(0.0, 0.0, 1.0); b.tq(s, rug, [-2.5, 0.014, 3.5], [2.5, 0.014, 3.5], [2.5, 0.014, -1.4], [-2.5, 0.014, -1.4], [1.0; 4]);
    // a leather sofa: rolled arms, buttoned back, plump cushions
    let (hide, light) = (hx("#4a2a1c"), hx("#5e3724"));
    b.g(GLOSS, 0.75, |m| {
        bevel(m, -2.2, 0.12, 2.25, 2.2, 0.44, 3.3, 0.06, hide); bevel(m, -2.2, 0.44, 3.02, 2.2, 1.02, 3.36, 0.12, hide);
        for x in [-2.22f32, 2.22] { bevel(m, x - 0.17, 0.12, 2.2, x + 0.17, 0.66, 3.34, 0.07, hide); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.17, 0.17, 1.12, 16, light, true); m.sphere(0.0, 0.0, 0.0, 0.17, 0.05, 0.17, 10, light); xf(m, f, &t2(&at(x, 0.70, 2.22), &rx(PI / 2.0))); }
        let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.13, 0.13, 4.4, 16, light, true); xf(m, f, &t2(&at(2.2, 1.02, 3.22), &rz(PI / 2.0)));
        for x in [-1.36f32, 0.0, 1.36] { pillow(m, [x - 0.68, 0.40, 2.16], [x + 0.68, 0.66, 3.0], 5.0, light); let f = m.d.len(); pillow(m, [-0.67, -0.25, -0.15], [0.67, 0.25, 0.15], 4.0, light); xf(m, f, &t2(&at(x, 0.84, 2.98), &rx(0.12))); }
    });
    b.g(METAL, 0.1, |m| { for i in 0..13 { let x = -2.0 + i as f32 / 3.0; m.sphere(x, 1.02, 3.09, 0.014, 0.014, 0.01, 5, hx("#caa24a")); } for x in [-2.1f32, 2.1] { for z in [2.35f32, 3.2] { m.c(x, 0.0, z, 0.04, 0.12, 10, hx("#2a2018")); } } });
    b.g(CLOTH, 1.0, |m| { for (x, a, k) in [(-1.72f32, 0.25f32, "#d9a62a"), (1.75, -0.3, "#2f7fae"), (-1.35, -0.12, "#b83a4c")] { let f = m.d.len(); pillow(m, [-0.25, -0.24, -0.085], [0.25, 0.24, 0.085], 3.2, hx(k)); xf(m, f, &t2(&at(x, 0.82, 2.76), &t2(&rx(-0.35), &rz(a)))); } 
        let f = m.d.len(); let k = hx("#6b7f5a"); let n = 9; for i in 0..n { let (a, e) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let p = |t: f32| { let y = 1.17 - (t - 0.28).abs() * 0.85; [y, 2.76 + t * 0.72] }; let (q, r) = (p(a), p(e)); m.quad([0.55, q[0], q[1]], [1.15, q[0], q[1]], [1.15, r[0], r[1]], [0.55, r[0], r[1]], if i % 2 == 0 { k } else { hx("#8fa37a") }); } let _ = f; });
    // coffee table: a slab of walnut on hairpin legs, with magazines, remotes, a chess board and an ashtray
    b.g(WOOD, 0.0, |m| bevel(m, -0.95, 0.37, 0.5, 0.95, 0.44, 1.5, 0.02, hx("#8a5a34")));
    b.g(METAL, 0.2, |m| for (x, z) in [(-0.82f32, 0.62f32), (0.82, 0.62), (-0.82, 1.38), (0.82, 1.38)] { rod(m, [x - 0.05, 0.0, z], [x - 0.09, 0.37, z], 0.012, 6, hx("#23252b")); rod(m, [x + 0.05, 0.0, z], [x + 0.09, 0.37, z], 0.012, 6, hx("#23252b")); });
    let mag = b.paint(c, 120.0, 160.0, |c| { c.fill_style("#c8352c"); c.fill_rect(0.0, 0.0, 120.0, 160.0); c.fill_style("#fff"); c.font("24px Bungee"); c.text_align("center"); c.fill_text("NAPPING", 60.0, 34.0); c.fill_style("#ffd34d"); c.begin_path(); c.arc(60.0, 92.0, 34.0, 0.0, TAU); c.fill(); c.fill_style("#1b1024"); c.fill_rect(20.0, 130.0, 80.0, 6.0); c.fill_rect(30.0, 142.0, 60.0, 5.0); });
    let s = b.sheet(0.0, 0.0, 1.0); b.tq(s, mag, [-0.98 + 0.13, 0.447, 1.47], [-0.62, 0.447, 1.42], [-0.66, 0.447, 1.13], [-0.89, 0.447, 1.18], [1.0; 4]);
    b.g(PLAIN, 0.0, |m| { bevel(m, 0.55, 0.44, 1.32, 0.61, 0.465, 1.47, 0.006, hx("#15161a")); bevel(m, 0.68, 0.44, 1.33, 0.73, 0.462, 1.46, 0.006, hx("#2b2d34")); tube(m, 0.78, 0.44, 0.62, 0.07, 0.085, 0.03, 16, hx("#8fd0e8"), true); });
    // television on a low cabinet, a slatted wall behind it with a strip of light
    b.g(WOOD, 0.0, |m| { bevel(m, -1.55, 0.08, -2.7, 1.55, 0.55, -2.15, 0.02, hx("#6d4a30")); m.b(-1.5, 0.0, -2.65, 1.5, 0.08, -2.2, hx("#111111")); });
    b.g(PLAIN, 0.0, |m| { bevel(m, -1.22, 0.70, -2.55, 1.22, 2.10, -2.46, 0.02, hx("#0b0b0e")); m.b(-0.3, 0.55, -2.55, 0.3, 0.57, -2.3, hx("#17181c")); m.b(-0.06, 0.55, -2.54, 0.06, 0.72, -2.48, hx("#17181c")); bevel(m, -0.62, 0.56, -2.32, 0.62, 0.64, -2.22, 0.02, hx("#1b1c21")); bevel(m, 0.85, 0.55, -2.5, 1.2, 0.63, -2.2, 0.012, hx("#e9ebef")); for i in 0..2 { bevel(m, -1.15 + i as f32 * 0.19, 0.55, -2.32, -1.0 + i as f32 * 0.19, 0.6, -2.22, 0.015, hx("#202228")); } });
    b.g(WOOD, 1.0, |m| { m.b(-2.45, 0.0, -2.84, 2.45, 2.55, -2.8, hx("#20160f")); for i in 0..33 { let x = -2.42 + i as f32 * 0.148; m.b(x, 0.0, -2.8, x + 0.09, 2.55, -2.755, hx("#9a6a3e")); } });
    b.g(EMIT, 3.2, |m| { m.b(-1.24, 0.69, -2.62, 1.24, 0.71, -2.58, hx("#7a4dff")); m.b(-1.24, 2.10, -2.62, 1.24, 2.12, -2.58, hx("#7a4dff")); for x in [-1.25f32, 1.23] { m.b(x, 0.7, -2.62, x + 0.02, 2.11, -2.58, hx("#7a4dff")); } });
    for (x, y) in [(-1.25f32, 1.4f32), (1.25, 1.4), (0.0, 2.13), (-0.7, 2.13), (0.7, 2.13)] { orb(&mut b.glow, [x, y, -2.60], 0.62, [0.30, 0.12, 1.0], 0.22); }
    // number plates and a clock on the back of that wall, for whoever stands by the car
    for (i, (t, bg, fg)) in [("NAP 420", "#f2efe4", "#1f3557"), ("2 CHILL", "#1f5f3a", "#f6f2dc"), ("NO VETO", "#f3c93a", "#20160f"), ("ZZZ 007", "#b8322a", "#ffffff")].into_iter().enumerate() {
        let u = b.paint(c, 180.0, 90.0, |c| { c.fill_style(bg); c.round_rect(2.0, 2.0, 176.0, 86.0, 10.0); c.fill(); c.stroke_style(fg); c.line_width(4.0); c.begin_path(); c.round_rect(8.0, 8.0, 164.0, 74.0, 8.0); c.stroke(); c.fill_style(fg); c.font("34px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text(t, 90.0, 48.0); });
        pic(b, u, [-1.8 + (i % 2) as f32 * 0.7, 1.9 - (i / 2) as f32 * 0.42, -2.855], [-1.0, 0.0, 0.0], 0.6, 0.3, 0.0);
    }
    b.speaker(-2.02, 0.0, -2.35, 1.18); b.speaker(2.02, 0.0, -2.35, 1.18);
    // lamps
    b.g(METAL, 0.2, |m| { tube(m, -2.75, 0.0, 3.0, 0.17, 0.15, 0.035, 20, hx("#caa24a"), true); rod(m, [-2.75, 0.03, 3.0], [-2.75, 1.52, 3.0], 0.014, 8, hx("#caa24a")); });
    b.g(EMIT, 1.5, |m| tube(m, -2.75, 1.42, 3.0, 0.27, 0.17, 0.34, 22, hx("#ffc58a"), false)); orb(&mut b.glow, [-2.75, 1.58, 3.0], 0.75, [1.0, 0.55, 0.22], 0.35);
    b.g(WOOD, 0.0, |m| { tube(m, 2.75, 0.0, 3.0, 0.12, 0.05, 0.5, 14, hx("#7a4e2c"), true); tube(m, 2.75, 0.5, 3.0, 0.32, 0.32, 0.05, 24, hx("#8a5a34"), true); });
    b.g(METAL, 0.1, |m| { tube(m, 2.75, 0.55, 3.0, 0.095, 0.05, 0.14, 18, hx("#cfd3da"), false); tube(m, 2.75, 1.03, 3.0, 0.045, 0.03, 0.09, 16, hx("#cfd3da"), true); });
    // bean bags: a slumped shape with a dent to sit in
    for (x, k) in [(-3.5f32, "#7a3a72"), (3.5, "#2a6684")] { b.g(CLOTH, 1.0, |m| { // a pear-shaped beanbag with someone's dent in it
        const P: [(f32, f32); 10] = [(0.02, 0.0), (0.44, 0.0), (0.60, 0.10), (0.64, 0.24), (0.57, 0.40), (0.44, 0.55), (0.31, 0.70), (0.19, 0.82), (0.08, 0.90), (0.01, 0.92)]; let mut rings = vec![];
        for i in 0..=27 { let u = i as f32 / 3.0; let j = (u as usize).min(8); let f = u - j as f32; let g = f * f * (3.0 - 2.0 * f) * 0.4 + f * 0.6; let (r, y) = (P[j].0 + (P[j + 1].0 - P[j].0) * g, P[j].1 + (P[j + 1].1 - P[j].1) * g); let v = y / 0.92; let (ox, oz) = (x.signum() * 0.20 * v * v, 0.34 * v * v);
            rings.push((0..=30).map(|q| { let a = q as f32 / 30.0 * TAU; let w = 1.0 + 0.022 * (a * 7.0 + v * 5.0).sin() * (1.0 - v); let dent = 0.10 * (1.0 - ((v - 0.52) * 3.0).powi(2)).max(0.0) * (-a.cos() * 0.8 - a.sin() * x.signum() * 0.5).max(0.0); [x + ox + a.sin() * (r * w - dent), y, 0.3 + oz + a.cos() * (r * w - dent)] }).collect()); } loft(m, &rings, hx(k)); }); }
    // the dog's corner
    b.g(CLOTH, 1.0, |m| { torus(m, [4.55, 0.10, -1.25], 0.42, 0.10, 1, 18, hx("#4a5f8a")); tube(m, 4.55, 0.0, -1.25, 0.42, 0.42, 0.06, 20, hx("#d8c9a8"), true); });
    let u = b.paint(c, 160.0, 60.0, |c| { c.fill_style("#1d2433"); c.fill_rect(0.0, 0.0, 160.0, 60.0); c.fill_style("#ffe9b0"); c.font("34px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("VETO", 80.0, 32.0); });
    pic(b, u, [4.55, 0.13, -0.725], RX, 0.34, 0.13, 0.0);
    b.g(GLOSS, 0.3, |m| { for (x, k) in [(5.35f32, "#c0392b"), (5.7, "#2f6f9e")] { tube(m, x, 0.0, -1.35, 0.15, 0.12, 0.08, 18, hx(k), false); tube(m, x, 0.05, -1.35, 0.11, 0.11, 0.005, 16, hx("#6b4426"), true); } });
    b.plant(-2.85, -2.35, 0.95, "#c9c2b4"); b.plant(2.95, -2.35, 0.8, "#2c3440"); b.plant(9.45, 7.4, 1.25, "#7a4e2c"); b.plant(-9.4, 1.95, 0.75, "#c9c2b4");
}
fn bar(c: &mut Ctx, b: &mut Build) {
    let q = AQ; let (dark, brass) = (hx("#1c1f26"), hx("#c79a3e")); let fy = q.y0 + 0.07;
    b.g(GLOSS, 0.3, |m| { m.b(q.x0 - 0.08, 0.0, q.z0 - 0.08, q.x1 + 0.08, q.y0, q.z1 + 0.08, dark); });
    b.g(METAL, 0.2, |m| {
        for (x, z) in [(q.x0, q.z0), (q.x1, q.z0), (q.x0, q.z1), (q.x1, q.z1), (q.x0, 0.0), (q.x1, 0.0)] { m.b(x - 0.025, q.y0, z - 0.025, x + 0.025, q.y1, z + 0.025, dark); }
        for x in [q.x0, q.x1] { m.b(x - 0.03, q.y1 - 0.03, q.z0, x + 0.03, q.y1 + 0.005, q.z1, dark); } for z in [q.z0, q.z1] { m.b(q.x0, q.y1 - 0.03, z - 0.03, q.x1, q.y1 + 0.005, z + 0.03, dark); }
        let (x0, x1, z0, z1) = (q.x0 - 0.1, q.x1 + 0.1, q.z0 - 0.12, q.z1 + 0.12); for (a, e) in [([x0, 1.09, z0], [x1, 1.09, z0]), ([x0, 1.09, z1], [x1, 1.09, z1]), ([x0, 1.09, z0], [x0, 1.09, z1]), ([x1, 1.09, z0], [x1, 1.09, z1])] { rod(m, a, e, 0.018, 8, brass); }
        rod(m, [q.x0 - 0.2, 0.2, q.z0], [q.x0 - 0.2, 0.2, q.z1], 0.022, 8, brass); for z in [-2.2f32, 0.0, 2.2] { rod(m, [q.x0 - 0.2, 0.2, z], [q.x0 - 0.08, 0.14, z], 0.014, 6, brass); } // foot rail
    });
    b.g(EMIT, 3.0, |m| { m.b(q.x0 - 0.09, 0.03, q.z0, q.x0 - 0.08, 0.06, q.z1, hx("#3fd0ff")); m.b(q.x1 + 0.08, 0.03, q.z0, q.x1 + 0.09, 0.06, q.z1, hx("#3fd0ff")); m.b(q.x0 + 0.05, q.y1 - 0.045, q.z0 + 0.05, q.x0 + 0.08, q.y1 - 0.03, q.z1 - 0.05, hx("#bfeeff")); });
    for i in 0..7 { let z = -2.4 + i as f32 * 0.8; orb(&mut b.glow, [q.x0 - 0.12, 0.05, z], 0.42, [0.08, 0.55, 1.0], 0.22); }
    // inside the tank: sand, rocks, coral, a castle, a chest and the sunken bong
    b.g(SAND, 0.0, |m| { m.b(q.x0, q.y0, q.z0, q.x1, fy, q.z1, hx("#e2c78c")); }); let dx = q.x0 - 5.6;
    b.g(ROCK, 0.0, |m| for (x, z, r, k) in [(5.8f32, -2.2f32, 0.12f32, "#7b808a"), (6.15, -1.9, 0.15, "#6a6f78"), (6.2, 0.6, 0.13, "#858a94"), (5.85, 2.2, 0.1, "#71767f"), (6.05, 1.95, 0.14, "#7b808a")] { m.sphere(x + dx, fy, z, r * 1.3, r, r * 1.1, 10, hx(k)); });
    b.g(EMIT, 0.55, |m| for (cx, cz, k) in [(5.75f32, -0.6f32, "#ff6f61"), (6.25, -0.9, "#ff9de2"), (5.9, 1.1, "#ffd34d"), (6.22, 2.35, "#b06bff"), (5.8, 0.15, "#5dffb0"), (6.2, -2.35, "#ff6f61")] { for k2 in 0..7 { let f = k2 as f32; let a = f * 0.9; rod(m, [cx + dx, fy, cz], [cx + dx + a.cos() * (0.04 + 0.012 * f), fy + 0.14 + 0.035 * f, cz + a.sin() * (0.05 + 0.012 * f)], 0.011, 5, hx(k)); } });
    b.g(CONCRETE, 1.0, |m| { m.b(5.92 + dx, fy, 1.35, 6.18 + dx, fy + 0.2, 1.65, hx("#b9b4aa")); for (x, z) in [(5.92f32, 1.35f32), (6.18, 1.35), (5.92, 1.65), (6.18, 1.65)] { tube(m, x + dx, fy, z, 0.045, 0.045, 0.3, 10, hx("#c8c2b6"), true); tube(m, x + dx, fy + 0.3, z, 0.06, 0.0, 0.1, 10, hx("#a83a3a"), false); } });
    b.g(WOOD, 0.0, |m| { bevel(m, 5.86 + dx, fy, -1.4, 6.1 + dx, fy + 0.11, -1.2, 0.012, hx("#8a5428")); }); b.g(EMIT, 2.0, |m| { m.b(5.88 + dx, fy + 0.1, -1.38, 6.08 + dx, fy + 0.13, -1.22, hx("#ffd34d")); });
    b.g(GLOSS, 0.0, |m| { tube(m, 6.1 + dx, fy, -0.15, 0.065, 0.05, 0.06, 14, hx("#2fbf6a"), true); tube(m, 6.1 + dx, fy + 0.05, -0.15, 0.022, 0.022, 0.26, 12, hx("#59e08f"), true); m.sphere(5.95 + dx, fy + 0.09, 0.42, 0.1, 0.1, 0.1, 14, brass); });
    // glass
    b.gl(GLOSS, 0.0, |m| { let k = [0.35, 0.72, 0.95, 0.20]; let (x0, x1, y0, y1, z0, z1) = (q.x0, q.x1, q.y0, q.y1, q.z0, q.z1); m.quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], k); m.quad([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], k); m.quad([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], k); m.quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], k); m.b(x0 - 0.05, y1, z0 - 0.1, x1 + 0.05, y1 + 0.085, z1 + 0.1, [0.65, 0.88, 1.0, 0.24]); });
    // stools
    for z in [-1.7f32, 0.0, 1.7] { b.g(METAL, 0.15, |m| { tube(m, 6.62, 0.0, z, 0.2, 0.17, 0.03, 20, hx("#c8ccd4"), true); rod(m, [6.62, 0.02, z], [6.62, 0.7, z], 0.024, 10, hx("#c8ccd4")); torus(m, [6.62, 0.28, z], 0.15, 0.012, 1, 16, hx("#c8ccd4")); }); b.g(GLOSS, 0.6, |m| { tube(m, 6.62, 0.7, z, 0.19, 0.21, 0.05, 22, hx("#8a1538"), false); m.sphere(6.62, 0.75, z, 0.21, 0.045, 0.21, 14, hx("#a11d47")); }); }
    // the back wall: a lit cabinet full of bottles, a mirror, taps
    b.g(WOOD, 1.0, |m| { m.b(9.5, 0.0, -2.7, 10.0, 0.95, 2.7, hx("#4a2d1a")); m.b(9.92, 0.95, -2.7, 10.0, 2.75, 2.7, hx("#2b1a10")); for z in [-2.7f32, 2.62] { m.b(9.55, 0.95, z, 10.0, 2.75, z + 0.08, hx("#4a2d1a")); } m.b(9.5, 2.75, -2.75, 10.0, 2.85, 2.75, hx("#4a2d1a")); });
    b.g(MARBLE, 0.0, |m| bevel(m, 9.44, 0.95, -2.75, 9.95, 1.0, 2.75, 0.012, hx("#d8d4cc")));
    for s in 0..3 {
        let y = 1.36 + s as f32 * 0.46;
        b.g(WOOD, 0.0, |m| { m.b(9.62, y, -2.62, 9.93, y + 0.03, 2.62, hx("#8a5a34")); }); b.g(EMIT, 2.4, |m| { m.b(9.62, y - 0.012, -2.6, 9.64, y, 2.6, hx("#4db6ff")); });
        for k in 0..15 { // bottles of every shape
            let z = -2.42 + k as f32 * 0.345 + (s % 2) as f32 * 0.09; let col = hx(["#2f8f4e", "#a85c18", "#cfe6f2", "#8a2434", "#d9ae2f", "#3a6fb0", "#6b3fa0"][(k * 3 + s * 2) % 7]); let h = 0.2 + 0.05 * ((k * 7 + s) % 3) as f32; let r = 0.045 + 0.008 * ((k + s) % 3) as f32;
            b.g(GLOSS, 0.0, |m| { tube(m, 9.78, y + 0.03, z, r, r, h * 0.62, 12, col, false); tube(m, 9.78, y + 0.03 + h * 0.62, z, r, 0.017, h * 0.16, 12, col, false); tube(m, 9.78, y + 0.03 + h * 0.78, z, 0.017, 0.017, h * 0.26, 8, col, true); });
            b.g(PLAIN, 0.0, |m| tube(m, 9.78, y + 0.06 + h * 0.1, z, r + 0.002, r + 0.002, h * 0.3, 12, hx(["#f2ead8", "#111111", "#e8d9a8"][(k + s) % 3]), false));
        }
    }
    b.g(METAL, 0.1, |m| for (i, k) in ["#d4af37", "#c8ccd4", "#b5532a"].iter().enumerate() { let z = -0.36 + i as f32 * 0.36; rod(m, [9.62, 1.0, z], [9.62, 1.3, z], 0.022, 8, hx("#c8ccd4")); rod(m, [9.62, 1.24, z], [9.5, 1.22, z], 0.012, 6, hx("#c8ccd4")); m.sphere(9.62, 1.36, z, 0.03, 0.07, 0.03, 8, hx(k)); });
    for (i, z) in [-1.6f32, 0.0, 1.6].into_iter().enumerate() { // pendants over the bar
        b.up(METAL, 0.3, |m| { rod(m, [7.6, 2.62, z], [7.6, RH, z], 0.008, 4, hx("#222222")); tube(m, 7.6, 2.4, z, 0.2, 0.05, 0.22, 20, hx(["#b5532a", "#c79a3e", "#b5532a"][i]), false); }); b.bulb(7.6, 2.42, z, 0.055, [1.0, 0.66, 0.32]);
    }
    sign(b, c, "THE BAR", [9.9, 3.08, 0.0], ON_RIGHT, 0.72, "#4db6ff");
    // the apothecary shelf on the other side
    b.g(WOOD, 1.0, |m| { for z in [-1.56f32, 1.48] { m.b(-10.0, 0.0, z, -9.42, 2.42, z + 0.08, hx("#4a2d1a")); } m.b(-10.0, 0.0, -1.5, -9.96, 2.42, 1.5, hx("#2b1a10")); });
    b.g(WOOD, 0.0, |m| for y in [0.12f32, 0.55, 1.05, 1.55, 2.05, 2.42] { m.b(-10.0, y, -1.56, -9.42, y + 0.04, 1.56, hx("#8a5a34")); });
    b.g(EMIT, 2.0, |m| for y in [0.55f32, 1.05, 1.55, 2.05] { m.b(-9.44, y - 0.012, -1.48, -9.42, y, 1.48, hx("#ff3fc0")); });
    for y in [0.55f32, 1.05, 1.55, 2.05] { for z in [-0.9f32, 0.0, 0.9] { orb(&mut b.glow, [-9.4, y - 0.02, z], 0.45, [1.0, 0.1, 0.6], 0.14); } }
    for k in 0..12 { let z = -1.36 + k as f32 * 0.245; let col = hx(["#2f8f4e", "#cfe6f2", "#a85c18", "#6b3fa0"][k % 4]); b.g(GLOSS, 0.0, |m| { tube(m, -9.75, 2.09, z, 0.075, 0.075, 0.17, 12, col, true); }); b.g(WOOD, 0.0, |m| { tube(m, -9.75, 2.26, z, 0.055, 0.05, 0.05, 10, hx("#b98a58"), true); }); b.g(PLAIN, 0.0, |m| { tube(m, -9.75, 2.13, z, 0.077, 0.077, 0.08, 12, hx("#f2ead8"), false); }); }
    for k in 0..7 { let z = -1.3 + k as f32 * 0.42; b.g(CLOTH, 0.0, |m| { let mut x = -9.9; for i in 0..4 { let w = 0.05 + 0.02 * ((i + k) % 3) as f32; let _ = x; m.b(-9.85, 0.16, z + i as f32 * 0.075, -9.6, 0.36 + 0.05 * ((i * k) % 3) as f32, z + i as f32 * 0.075 + 0.055, hx(["#8a2434", "#2f5f3a", "#1f3557", "#c79a3e"][(i + k) % 4])); x += w; } }); }
    sign(b, c, "THE CAVE", [-9.94, 2.92, 0.0], ON_LEFT, 0.72, "#ff2bd6");
}
/// The fish tank inside the bar.
pub const AQ: world::AqBox = world::AqBox { x0: 7.2, x1: 8.0, z0: -2.6, z1: 2.6, y0: 0.16, y1: 1.0 };
fn kitchen(c: &mut Ctx, b: &mut Build) {
    // counter with cupboards, sink, tiles
    b.g(GLOSS, 0.5, |m| { bevel(m, -9.9, 0.1, -7.98, -6.3, 0.92, -7.36, 0.01, hx("#2f4a44")); m.b(-9.9, 0.0, -7.9, -6.3, 0.1, -7.42, hx("#101114")); for i in 0..5 { let x = -9.86 + i as f32 * 0.712; bevel(m, x, 0.14, -7.38, x + 0.68, 0.88, -7.335, 0.02, hx("#3a5a52")); } });
    b.g(METAL, 0.1, |m| { for i in 0..5 { let x = -9.86 + i as f32 * 0.712 + 0.34; rod(m, [x - 0.09, 0.78, -7.31], [x + 0.09, 0.78, -7.31], 0.01, 6, hx("#d4af37")); } m.b(-8.75, 0.945, -7.85, -8.05, 0.982, -7.45, hx("#8f949e")); m.b(-8.7, 0.95, -7.8, -8.1, 0.984, -7.5, hx("#4a4e58")); rod(m, [-8.4, 0.97, -7.88], [-8.4, 1.28, -7.88], 0.018, 8, hx("#d8dce4")); rod(m, [-8.4, 1.28, -7.88], [-8.4, 1.26, -7.62], 0.016, 8, hx("#d8dce4")); });
    b.g(MARBLE, 0.0, |m| bevel(m, -9.96, 0.92, -8.0, -6.25, 0.97, -7.3, 0.012, hx("#e6e1d6")));
    b.g(TILE, 0.15, |m| { m.quad([-9.98, 0.97, -7.985], [-5.2, 0.97, -7.985], [-5.2, 1.75, -7.985], [-9.98, 1.75, -7.985], hx("#e9efe9")); });
    // shelf with mugs and spices, a sign, a clock
    b.g(WOOD, 0.0, |m| { bevel(m, -9.8, 1.78, -7.98, -6.4, 1.83, -7.7, 0.01, hx("#8a5a34")); });
    b.g(GLOSS, 0.2, |m| for i in 0..11 { let x = -9.6 + i as f32 * 0.3; let k = hx(["#e8e2d4", "#c0392b", "#2f6f9e", "#d9a62a", "#5b8c5a"][i % 5]); tube(m, x, 1.83, -7.84, 0.045, 0.05, 0.1, 14, k, false); if i % 2 == 0 { torus(m, [x + 0.055, 1.88, -7.84], 0.028, 0.008, 2, 8, k); } });
    // white fridge with magnets, microwave, popcorn machine, coffee maker
    b.g(GLOSS, 0.25, |m| { bevel(m, -6.15, 0.04, -7.98, -5.3, 1.85, -7.28, 0.03, hx("#e4e2da")); bevel(m, -9.75, 0.97, -7.9, -9.15, 1.32, -7.5, 0.015, hx("#1c1d22")); bevel(m, -6.98, 0.97, -7.9, -6.42, 1.06, -7.46, 0.015, hx("#b8322a")); bevel(m, -6.98, 1.52, -7.9, -6.42, 1.72, -7.46, 0.02, hx("#b8322a")); bevel(m, -7.62, 0.97, -7.86, -7.3, 1.36, -7.52, 0.02, hx("#22242a")); });
    b.g(PLAIN, 0.0, |m| { m.b(-6.15, 1.26, -7.275, -5.3, 1.275, -7.27, hx("#9a988f")); tube(m, -7.46, 0.99, -7.58, 0.06, 0.07, 0.13, 14, hx("#3a2214"), false); }); b.g(METAL, 0.1, |m| { rod(m, [-5.42, 1.34, -7.22], [-5.42, 1.7, -7.22], 0.016, 8, hx("#c8ccd4")); rod(m, [-5.42, 0.8, -7.22], [-5.42, 1.18, -7.22], 0.016, 8, hx("#c8ccd4")); });
    b.g(EMIT, 1.6, |m| { m.b(-9.68, 1.03, -7.497, -9.32, 1.26, -7.494, hx("#24402a")); m.b(-9.27, 1.2, -7.497, -9.19, 1.24, -7.494, hx("#39ff6a")); m.b(-6.94, 1.08, -7.88, -6.46, 1.5, -7.86, hx("#ffcf80")); });
    b.gl(GLOSS, 0.0, |m| { m.b(-6.96, 1.06, -7.86, -6.44, 1.52, -7.48, [1.0, 0.9, 0.7, 0.16]).b(-9.7, 1.02, -7.496, -9.3, 1.27, -7.492, [0.1, 0.1, 0.12, 0.3]); });
    b.g(CLOTH, 0.0, |m| for i in 0..46 { let (x, z) = (-6.9 + (i * 37 % 41) as f32 * 0.0105, -7.82 + (i * 23 % 29) as f32 * 0.0105); m.sphere(x, 1.08 + (i % 7) as f32 * 0.022, z, 0.022, 0.018, 0.022, 5, hx(if i % 3 == 0 { "#ffe9a8" } else { "#fff6dc" })); });
    let mag = b.paint(c, 220.0, 260.0, |c| { c.fill_style("#e4e2da"); c.fill_rect(0.0, 0.0, 220.0, 260.0); let note = |c: &mut Ctx, x: f32, y: f32, a: f32, bg: &str, l: &[&str]| { c.save(); c.translate(x, y); c.rotate(a); c.fill_style(bg); c.fill_rect(0.0, 0.0, 92.0, 78.0); c.fill_style("#2b2b30"); c.font("bold 15px Arial"); c.text_align("left"); for (i, s) in l.iter().enumerate() { c.fill_text(s, 7.0, 22.0 + i as f32 * 18.0); } c.fill_style("#c0392b"); c.begin_path(); c.arc(46.0, 3.0, 5.0, 0.0, TAU); c.fill(); c.restore(); }; note(c, 14.0, 20.0, -0.05, "#ffe97a", &["TREATY:", "do not eat", "my yogurt"]); note(c, 118.0, 40.0, 0.07, "#a8e6ff", &["Dog has", "been fed.", "(3 times)"]); note(c, 40.0, 140.0, 0.03, "#ffc2f2", &["10 gold", "lighters??", "FIND THEM"]); });
    pic(b, mag, [-5.75, 1.0, -7.272], RX, 0.6, 0.5, 0.0);
    sign(b, c, "SNACKS", [-8.1, 2.45, -7.92], ON_BACK, 0.62, "#ffd34d");
    // the snack island: a butcher's block on wheels with a rail of towels
    b.g(WOOD, 0.0, |m| bevel(m, -7.98, 0.86, -5.98, -6.42, 0.935, -5.22, 0.015, hx("#c89a62"))); b.g(GLOSS, 0.5, |m| { bevel(m, -7.9, 0.12, -5.9, -6.5, 0.86, -5.3, 0.015, hx("#2f4a44")); for i in 0..3 { bevel(m, -7.86 + i as f32 * 0.455, 0.18, -5.31, -7.44 + i as f32 * 0.455, 0.80, -5.28, 0.015, hx("#3a5a52")); } });
    b.g(METAL, 0.1, |m| { rod(m, [-6.36, 0.72, -5.9], [-6.36, 0.72, -5.3], 0.012, 6, hx("#d4af37")); for x in [-7.8f32, -6.6] { for z in [-5.8f32, -5.4] { m.sphere(x, 0.055, z, 0.03, 0.055, 0.055, 8, hx("#17181c")); } } }); b.g(CLOTH, 0.3, |m| { m.b(-6.375, 0.36, -5.78, -6.345, 0.735, -5.52, hx("#e8e2d4")); });
    // the drinks fridge by the shelving
    b.g(GLOSS, 0.3, |m| { m.b(5.1, 0.0, -7.98, 6.5, 0.1, -7.36, hx("#101114")); m.b(5.1, 0.1, -7.98, 5.16, 2.1, -7.36, hx("#17191f")); m.b(6.44, 0.1, -7.98, 6.5, 2.1, -7.36, hx("#17191f")); m.b(5.1, 2.1, -7.98, 6.5, 2.42, -7.34, hx("#17191f")); m.b(5.1, 0.1, -7.98, 6.5, 2.1, -7.94, hx("#c8d4de")); });
    b.g(METAL, 0.3, |m| for y in [0.18f32, 0.78, 1.38] { m.b(5.16, y - 0.02, -7.94, 6.44, y, -7.42, hx("#aab4c0")); }); b.g(EMIT, 3.0, |m| { for x in [5.17f32, 6.41] { m.b(x, 0.15, -7.5, x + 0.02, 2.05, -7.47, hx("#d8f0ff")); } });
    let u = b.paint(c, 300.0, 68.0, |c| { c.fill_style(lin(0.0, 0.0, 300.0, 0.0).stop(0.0, "#0d3b6b").stop(1.0, "#1b8fd6")); c.fill_rect(0.0, 0.0, 300.0, 68.0); c.fill_style("#fff"); c.font("34px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("COLD ONES", 150.0, 37.0); });
    pic(b, u, [5.8, 2.26, -7.33], RX, 1.38, 0.3, 1.6); b.gl(GLOSS, 0.0, |m| { m.quad([5.16, 0.12, -7.37], [6.44, 0.12, -7.37], [6.44, 2.08, -7.37], [5.16, 2.08, -7.37], [0.7, 0.88, 1.0, 0.10]); }); b.g(METAL, 0.1, |m| rod(m, [5.24, 0.9, -7.33], [5.24, 1.4, -7.33], 0.014, 8, hx("#e8ecf2")));
    orb(&mut b.glow, [5.8, 1.1, -7.2], 0.9, [0.5, 0.75, 1.0], 0.12);
    // the wall by the door: light switches and the door button are drawn by hand of the parts below
    b.g(GLOSS, 0.4, |m| { bevel(m, -4.62, 1.2, -8.0, -4.28, 1.62, -7.95, 0.015, hx("#e4e2da")); bevel(m, -4.08, 1.24, -8.0, -3.88, 1.58, -7.94, 0.015, hx("#3b3f48")); });
    b.g(EMIT, 1.6, |m| { for (i, k) in ["#fff6dc", "#ff3fc0", "#ff9a3a", "#7a3cff"].into_iter().enumerate() { let (x, y) = (-4.54 + (i % 2) as f32 * 0.155, 1.44 - (i / 2) as f32 * 0.16); m.b(x, y, -7.952, x + 0.11, y + 0.11, -7.935, hx(k)); } m.b(-4.03, 1.44, -7.945, -3.93, 1.54, -7.92, hx("#39ff6a")); m.b(-4.03, 1.28, -7.945, -3.93, 1.38, -7.92, hx("#ff5b4a")); });
    let u = b.paint(c, 150.0, 40.0, |c| { c.fill_style("#101114"); c.fill_rect(0.0, 0.0, 150.0, 40.0); c.fill_style("#ffd34d"); c.font("22px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("LIGHTS", 75.0, 22.0); }); pic(b, u, [-4.45, 1.70, -7.96], RX, 0.34, 0.09, 0.4);
}
fn workshop(c: &mut Ctx, b: &mut Build) {
    // bench along the left wall, with a pegboard, a vise, drawers and a lamp
    b.g(WOOD, 1.0, |m| { bevel(m, -9.96, 0.84, -6.1, -9.2, 0.93, -3.3, 0.015, hx("#b98a58")); }); b.g(METAL, 0.6, |m| { for z in [-6.0f32, -3.5] { m.b(-9.3, 0.0, z, -9.22, 0.84, z + 0.08, hx("#39404e")); m.b(-9.92, 0.0, z, -9.84, 0.84, z + 0.08, hx("#39404e")); } m.b(-9.92, 0.22, -6.0, -9.24, 0.26, -3.4, hx("#39404e")); });
    let peg = b.paint(c, 480.0, 240.0, |c| world::t_pegboard(c, 480.0, 240.0)); framed(b, peg, [-9.97, 1.72, -4.7], ON_LEFT, 2.5, 1.2, "#20232a");
    b.g(GLOSS, 0.4, |m| { bevel(m, -9.86, 0.28, -5.8, -9.3, 0.62, -4.9, 0.02, hx("#2f6f9e")); bevel(m, -9.86, 0.28, -4.7, -9.35, 0.55, -4.0, 0.02, hx("#c79a3e")); m.b(-9.75, 0.93, -5.95, -9.5, 1.14, -5.6, hx("#c0392b")); });
    b.g(METAL, 0.4, |m| { bevel(m, -9.46, 0.93, -3.72, -9.16, 1.0, -3.42, 0.01, hx("#2f5f8a")); m.b(-9.4, 1.0, -3.68, -9.1, 1.12, -3.6, hx("#3a70a0")); m.b(-9.4, 1.0, -3.54, -9.1, 1.12, -3.46, hx("#3a70a0")); rod(m, [-9.08, 1.05, -3.75], [-9.08, 1.05, -3.35], 0.012, 6, hx("#c8ccd4")); rod(m, [-9.8, 0.93, -4.3], [-9.72, 1.42, -4.3], 0.014, 6, hx("#e0b33a")); rod(m, [-9.72, 1.42, -4.3], [-9.4, 1.55, -4.3], 0.012, 6, hx("#e0b33a")); });
    b.g(GLOSS, 0.3, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.11, 0.035, 0.13, 16, hx("#e0b33a"), true); xf(m, f, &t2(&at(-9.4, 1.46, -4.3), &rz(0.35))); }); b.bulb(-9.41, 1.46, -4.3, 0.035, [1.0, 0.8, 0.5]);
    // a red tool chest with chrome handles and stickers
    b.g(PAINT, 0.4, |m| { bevel(m, -9.95, 0.12, -3.05, -9.32, 1.18, -2.05, 0.02, hx("#c01f1f")); for i in 0..6 { bevel(m, -9.33, 0.18 + i as f32 * 0.163, -3.0, -9.29, 0.32 + i as f32 * 0.163, -2.1, 0.01, hx("#d42a2a")); } }); b.g(METAL, 0.05, |m| { for i in 0..6 { let y = 0.28 + i as f32 * 0.163; rod(m, [-9.27, y, -2.85], [-9.27, y, -2.25], 0.012, 6, hx("#e8ecf2")); } }); b.g(PLAIN, 0.0, |m| for z in [-2.95f32, -2.15] { for x in [-9.85f32, -9.42] { m.sphere(x, 0.06, z, 0.03, 0.06, 0.06, 8, hx("#111111")); } });
    // steel shelving at the back right: tyres, paint, boxes, a helmet, a trophy nobody claims
    b.g(METAL, 0.5, |m| { for x in [7.0f32, 9.7] { for z in [-7.95f32, -7.35] { m.b(x - 0.025, 0.0, z - 0.025, x + 0.025, 2.5, z + 0.025, hx("#5a6270")); } } for y in [0.12f32, 0.85, 1.55, 2.2] { m.b(6.98, y, -7.98, 9.72, y + 0.035, -7.32, hx("#7a8290")); } });
    b.g(PLAIN, 0.0, |m| for i in 0..4 { let f = m.d.len(); torus(m, [0.0; 3], 0.23, 0.095, 2, 20, hx("#121215")); xf(m, f, &t2(&at(7.28 + i as f32 * 0.24, 0.48, -7.65), &ry(PI / 2.0))); });
    for (i, k) in ["#c0392b", "#2f6f9e", "#e0b33a", "#5b8c5a", "#e8e2d4", "#8a2a7a"].into_iter().enumerate() { let x = 7.25 + i as f32 * 0.27; b.g(METAL, 0.4, |m| tube(m, x, 0.885, -7.6, 0.09, 0.09, 0.2, 16, hx("#b8bec8"), true)); b.g(PLAIN, 0.0, |m| tube(m, x, 0.91, -7.6, 0.092, 0.092, 0.12, 16, hx(k), false)); }
    let lab = ["DECORATIONS", "TREATIES 1-40", "CABLES (??)", "SPARE TIES", "WIGS", "DO NOT OPEN"];
    for (i, t) in lab.into_iter().enumerate() { let (x, y, w) = ([8.95f32, 7.45, 8.35, 9.2, 7.6, 8.7][i], [0.155f32, 1.585, 1.585, 1.585, 2.235, 2.235][i], [0.62f32, 0.72, 0.66, 0.6, 0.8, 0.9][i]); let h = 0.34 + 0.03 * (i % 3) as f32; b.g(CLOTH, 0.0, |m| bevel(m, x - w / 2.0, y, -7.9, x + w / 2.0, y + h, -7.42, 0.008, hx("#a8794a"))); let u = b.paint(c, 200.0, 60.0, |c| { c.fill_style("#a8794a"); c.fill_rect(0.0, 0.0, 200.0, 60.0); c.fill_style("#f3ead6"); c.fill_rect(8.0, 8.0, 184.0, 44.0); c.fill_style("#2b1a10"); c.font("bold 22px Arial"); c.text_align("center"); c.text_baseline("middle"); c.fill_text_max(t, 100.0, 31.0, 172.0); }); pic(b, u, [x, y + h * 0.5, -7.415], RX, w * 0.8, w * 0.24, 0.0); }
    b.g(GLOSS, 0.05, |m| { m.sphere(9.25, 1.02, -7.6, 0.17, 0.17, 0.2, 14, hx("#e8b01f")); }); b.g(DARKGLASS, 0.0, |m| { m.sphere(9.25, 1.02, -7.52, 0.14, 0.09, 0.14, 12, hx("#20242c")); });
    // garden tools, a ladder, a surfboard, bikes on hooks, a fire extinguisher
    b.g(METAL, 0.3, |m| { for i in 0..7 { rod(m, [9.75, 0.35 + i as f32 * 0.32, -6.6], [9.75, 0.35 + i as f32 * 0.32, -6.15], 0.016, 6, hx("#c8ccd4")); } for z in [-6.62f32, -6.13] { m.b(9.72, 0.0, z, 9.78, 2.6, z + 0.03, hx("#c8ccd4")); } });
    b.g(GLOSS, 0.1, |m| { let mut rings = vec![]; for i in 0..=12 { let v = i as f32 / 12.0; let w = 0.27 * (v * PI).sin().powf(0.6); rings.push((0..=12).map(|j| { let a = j as f32 / 12.0 * TAU; [9.8 + a.cos() * 0.035, 0.1 + v * 2.3, -5.3 + a.sin() * w] }).collect()); } loft(m, &rings, hx("#f08a24")); m.b(9.752, 0.3, -5.32, 9.76, 2.2, -5.28, hx("#ffffff")); });
    b.g(GLOSS, 0.2, |m| { tube(m, 9.86, 0.75, -3.6, 0.08, 0.08, 0.42, 14, hx("#c8201a"), true); tube(m, 9.86, 1.17, -3.6, 0.03, 0.02, 0.08, 8, hx("#1a1a1a"), true); });
    let bike = |b: &mut Build, z: f32, y: f32, k: &str| { // hung on the wall by its frame
        let x = -9.82; b.g(PLAIN, 0.0, |m| { for dz in [-0.52f32, 0.52] { torus(m, [x, y, z + dz], 0.33, 0.02, 0, 24, hx("#141418")); } bevel(m, x - 0.05, y + 0.56, z + 0.12, x + 0.05, y + 0.61, z + 0.36, 0.02, hx("#141418")); });
        b.g(METAL, 0.1, |m| for dz in [-0.52f32, 0.52] { for i in 0..8 { let a = i as f32 / 8.0 * TAU; rod(m, [x, y, z + dz], [x, y + a.sin() * 0.32, z + dz + a.cos() * 0.32], 0.003, 3, hx("#c8ccd4")); } });
        b.g(PAINT, 0.2, |m| { let p = |dz: f32, dy: f32| [x, y + dy, z + dz]; let k = hx(k); for (a, e) in [(p(0.52, 0.0), p(0.05, -0.02)), (p(0.05, -0.02), p(-0.36, 0.42)), (p(-0.36, 0.42), p(0.2, 0.44)), (p(0.2, 0.44), p(0.05, -0.02)), (p(0.52, 0.0), p(0.2, 0.44)), (p(-0.52, 0.0), p(-0.36, 0.42)), (p(-0.36, 0.42), p(-0.34, 0.6)), (p(0.2, 0.44), p(0.24, 0.58))] { rod(m, a, e, 0.018, 7, k); } rod(m, [x - 0.02, y + 0.6, z - 0.34], [x + 0.4, y + 0.62, z - 0.34], 0.013, 6, hx("#c8ccd4")); });
    };
    bike(b, 5.9, 2.75, "#2fae6a");
    // cone, jerry can, creeper, a jack
    b.g(PLAIN, 0.0, |m| for (x, z) in [(4.55f32, -7.4f32), (4.75, -6.9)] { m.b(x - 0.16, 0.0, z - 0.16, x + 0.16, 0.03, z + 0.16, hx("#e8601a")); tube(m, x, 0.03, z, 0.12, 0.025, 0.42, 16, hx("#f0701f"), true); tube(m, x, 0.2, z, 0.085, 0.062, 0.1, 16, hx("#f4f0e6"), false); });
    b.g(METAL, 0.4, |m| { bevel(m, 0.55, 0.05, -3.35, 1.0, 0.17, -3.15, 0.02, hx("#c8201a")); rod(m, [0.6, 0.14, -3.25], [0.1, 0.65, -3.25], 0.016, 6, hx("#c8ccd4")); });
}
fn games(c: &mut Ctx, b: &mut Build) {
    // ---- pool table
    let (px, pz, hl, hw, y) = POOL; let w = 0.17;
    b.g(CLOTH, 0.0, |m| { m.b(px - hl - 0.04, y - 0.06, pz - hw - 0.04, px + hl + 0.04, y, pz + hw + 0.04, hx("#0f6b52")); // cloth, then cushions
        for s in [-1.0f32, 1.0] { for (a, e) in [(-hl + 0.07, -0.055), (0.055, hl - 0.07)] { m.quad([px + a, y + 0.045, pz + s * hw], [px + e, y + 0.045, pz + s * hw], [px + e, y + 0.05, pz + s * (hw + 0.06)], [px + a, y + 0.05, pz + s * (hw + 0.06)], hx("#0d5a45")); m.quad([px + a, y, pz + s * (hw + 0.012)], [px + e, y, pz + s * (hw + 0.012)], [px + e, y + 0.045, pz + s * hw], [px + a, y + 0.045, pz + s * hw], hx("#0d5a45")); }
            m.quad([px + s * hl, y + 0.045, pz - hw + 0.07], [px + s * hl, y + 0.045, pz + hw - 0.07], [px + s * (hl + 0.06), y + 0.05, pz + hw - 0.07], [px + s * (hl + 0.06), y + 0.05, pz - hw + 0.07], hx("#0d5a45")); m.quad([px + s * (hl + 0.012), y, pz - hw + 0.07], [px + s * (hl + 0.012), y, pz + hw - 0.07], [px + s * hl, y + 0.045, pz + hw - 0.07], [px + s * hl, y + 0.045, pz - hw + 0.07], hx("#0d5a45")); } });
    b.g(WOOD, 0.0, |m| { let k = hx("#6d3a1e"); for s in [-1.0f32, 1.0] { let (a, e) = (pz + s * (hw + 0.05), pz + s * (hw + 0.05 + w)); bevel(m, px - hl - 0.22, y - 0.2, a.min(e), px + hl + 0.22, y + 0.055, a.max(e), 0.02, k); let (a, e) = (px + s * (hl + 0.05), px + s * (hl + 0.05 + w)); bevel(m, a.min(e), y - 0.2, pz - hw - 0.22, a.max(e), y + 0.055, pz + hw + 0.22, 0.02, k); }
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { let (x, z) = (px + sx * (hl - 0.05), pz + sz * (hw - 0.02)); tube(m, x, 0.0, z, 0.07, 0.05, 0.12, 14, k, false); tube(m, x, 0.12, z, 0.05, 0.1, 0.48, 14, k, false); } m.b(px - hl + 0.05, 0.52, pz - hw + 0.05, px + hl - 0.05, y - 0.06, pz + hw - 0.05, hx("#4a2614")); });
    b.g(PLAIN, 0.0, |m| for (x, z) in pockets() { tube(m, px + x, y - 0.05, pz + z, 0.062, 0.062, 0.053, 18, hx("#050506"), true); }); b.g(METAL, 0.1, |m| { for (x, z) in pockets() { torus(m, [px + x, y + 0.056, pz + z], 0.07, 0.01, 1, 16, hx("#d4af37")); } for i in 1..8 { if i == 4 { continue; } for s in [-1.0f32, 1.0] { m.sphere(px - hl + hl * 0.25 * i as f32, y + 0.056, pz + s * (hw + 0.13), 0.011, 0.003, 0.011, 6, hx("#f4efe0")); } } });
    b.shade.b(px - hl - 0.2, y - 0.2, pz - hw - 0.2, px + hl + 0.2, y, pz + hw + 0.2, hx("#ffffff"));
    // its lamp: a long green shade with brass ends
    b.up(GLOSS, 0.1, |m| { for i in 0..3 { let x = px - 0.75 + i as f32 * 0.75; tube(m, x, 2.05, pz, 0.27, 0.06, 0.24, 22, hx("#0f5a3a"), false); rod(m, [x, 2.29, pz], [x, 2.5, pz], 0.01, 5, hx("#c79a3e")); } }); b.up(METAL, 0.1, |m| { rod(m, [px - 1.0, 2.5, pz], [px + 1.0, 2.5, pz], 0.02, 8, hx("#c79a3e")); for x in [-0.8f32, 0.8] { rod(m, [px + x, 2.5, pz], [px + x, RH, pz], 0.008, 4, hx("#c79a3e")); } });
    for i in 0..3 { b.bulb(px - 0.75 + i as f32 * 0.75, 2.09, pz, 0.05, [1.0, 0.8, 0.5]); }
    // cue rack on the left wall and a chalk board above the table's end
    b.g(WOOD, 1.0, |m| { m.b(-10.0, 0.55, 2.55, -9.93, 0.68, 3.65, hx("#6d3a1e")); m.b(-10.0, 1.42, 2.55, -9.93, 1.52, 3.65, hx("#6d3a1e")); m.b(-9.95, 0.5, 2.55, -9.8, 0.55, 3.65, hx("#6d3a1e")); });
    for i in 0..5 { let z = 2.72 + i as f32 * 0.19; b.g(GLOSS, 0.2, |m| { rod(m, [-9.87, 0.55, z], [-9.87, 1.25, z], 0.016, 8, hx(["#2b1a10", "#8a1538", "#1f3557", "#2b1a10", "#1f5f3a"][i])); rod(m, [-9.87, 1.25, z], [-9.87, 1.98, z], 0.0095, 8, hx("#e8cf9a")); }); }
    // ---- darts
    let u = b.paint(c, 256.0, 256.0, dart_face); let s = b.sheet(0.0, 0.3, 1.0); quad_pic(b, s, u, [DART[0], DART[1], DART[2] - 0.045], ON_FRONT, 0.62, 0.62);
    b.g(WOOD, 1.0, |m| { m.b(DART[0] - 0.95, 1.15, 7.94, DART[0] + 0.95, 2.35, 7.99, hx("#4a2d1a")); for s in [-1.0f32, 1.0] { let x = DART[0] + s * 0.62; m.b((x - 0.3 * s).min(x), 1.3, 7.86, (x - 0.3 * s).max(x) , 1.3, 7.86, hx("#4a2d1a")); } }); b.g(PLAIN, 0.0, |m| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.315, 0.315, 0.06, 34, hx("#141418"), false); xf(m, f, &t2(&at(DART[0], DART[1], 7.95), &rx(-PI / 2.0))); });
    let ln = b.paint(c, 220.0, 40.0, |c| { c.fill_style("#e0b33a"); c.fill_rect(0.0, 0.0, 220.0, 40.0); c.fill_style("#17181d"); c.font("24px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("THROW FROM HERE", 110.0, 22.0); }); let s = b.sheet(0.0, 0.0, 1.0); b.tq(s, ln, [DART[0] + 0.55, 0.008, 5.49], [DART[0] - 0.55, 0.008, 5.49], [DART[0] - 0.55, 0.008, 5.69], [DART[0] + 0.55, 0.008, 5.69], [1.0; 4]);
    b.up(EMIT, 3.0, |m| { m.b(DART[0] - 0.4, 2.52, 7.6, DART[0] + 0.4, 2.55, 7.63, hx("#fff0d0")); }); b.g(METAL, 0.3, |m| { m.b(DART[0] - 0.42, 2.55, 7.58, DART[0] + 0.42, 2.6, 7.66, hx("#23252b")); rod(m, [DART[0], 2.58, 7.62], [DART[0], 2.7, 7.98], 0.012, 5, hx("#23252b")); });
    // ---- the punching bag corner: mat, bracket, dumbbells, gloves on a hook
    b.g(CLOTH, 0.0, |m| { m.b(BAG[0] - 1.25, 0.0, BAG[2] - 1.35, BAG[0] + 1.25, 0.035, BAG[2] + 1.25, hx("#1b1d22")); m.b(BAG[0] - 1.25, 0.034, BAG[2] - 1.35, BAG[0] + 1.25, 0.036, BAG[2] - 1.25, hx("#c8201a")); });
    b.g(METAL, 0.4, |m| { m.b(BAG[0] - 0.05, 3.76, BAG[2] - 0.05, RW, 3.84, BAG[2] + 0.05, hx("#39404e")); rod(m, [BAG[0] + 0.9, 3.78, BAG[2]], [RW, 3.0, BAG[2]], 0.025, 6, hx("#39404e")); for i in 0..3 { for j in 0..2 { let (x, z) = (9.45, 6.35 + i as f32 * 0.34); let y = 0.22 + j as f32 * 0.42; rod(m, [x - 0.12, y, z], [x + 0.12, y, z], 0.018, 6, hx("#c8ccd4")); } } });
    b.g(PLAIN, 0.0, |m| { for i in 0..3 { for j in 0..2 { let (x, z, y) = (9.45f32, 6.35 + i as f32 * 0.34, 0.22 + j as f32 * 0.42); for s in [-0.17f32, 0.17] { let f = m.d.len(); tube(m, 0.0, -0.05, 0.0, 0.085, 0.085, 0.1, 6, hx(["#c8201a", "#2f6f9e", "#e0b33a"][i]), true); xf(m, f, &t2(&at(x + s, y, z), &rz(PI / 2.0))); } } } }); b.g(METAL, 0.6, |m| for j in 0..2 { m.b(9.2, 0.1 + j as f32 * 0.42, 6.2, 9.7, 0.14 + j as f32 * 0.42, 7.2, hx("#2b303b")); });
    let u = b.paint(c, 200.0, 250.0, |c| { c.fill_style("#17181d"); c.fill_rect(0.0, 0.0, 200.0, 250.0); c.fill_style("#ffd34d"); c.font("44px Bungee"); c.text_align("center"); c.fill_text("HIT", 100.0, 66.0); c.fill_text("THE", 100.0, 116.0); c.fill_text("BAG", 100.0, 166.0); c.fill_style("#ff5b4a"); c.font("20px Bungee"); c.fill_text("NOT EACH OTHER", 100.0, 214.0); }); framed(b, u, [9.95, 1.85, 5.4], ON_RIGHT, 0.8, 1.0, "#c8201a");
    // ---- the trophy cabinet
    b.g(WOOD, 1.0, |m| { m.b(9.5, 0.0, 3.05, 10.0, 0.35, 4.55, hx("#4a2d1a")); m.b(9.95, 0.35, 3.05, 10.0, 2.2, 4.55, hx("#2b1a10")); for z in [3.05f32, 4.5] { m.b(9.5, 0.35, z, 10.0, 2.2, z + 0.05, hx("#4a2d1a")); } m.b(9.48, 2.2, 3.02, 10.0, 2.3, 4.58, hx("#4a2d1a")); });
    b.g(EMIT, 2.6, |m| { for y in [0.36f32, 0.97, 1.58] { m.b(9.88, y + 0.56, 3.12, 9.94, y + 0.58, 4.48, hx("#ffd9a0")); } }); b.gl(GLOSS, 0.0, |m| { for y in [0.95f32, 1.56] { m.b(9.52, y, 3.1, 9.95, y + 0.02, 4.5, [0.7, 0.9, 1.0, 0.25]); } m.quad([9.5, 0.35, 3.1], [9.5, 0.35, 4.5], [9.5, 2.2, 4.5], [9.5, 2.2, 3.1], [0.7, 0.9, 1.0, 0.07]); });
    let u = b.paint(c, 260.0, 44.0, |c| { c.fill_style("#4a2d1a"); c.fill_rect(0.0, 0.0, 260.0, 44.0); c.fill_style("#d4af37"); c.font("26px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("TROPHY CABINET", 130.0, 24.0); }); pic(b, u, [9.475, 2.25, 3.8], ON_RIGHT, 0.9, 0.15, 0.5);
}
/// The six pockets, measured from the middle of the table.
pub fn pockets() -> [(f32, f32); 6] { let (l, w) = (POOL.2 + 0.03, POOL.3 + 0.03); [(-l, -w), (0.0, -w - 0.02), (l, -w), (-l, w), (0.0, w + 0.02), (l, w)] }
/// The numbers round a dartboard, clockwise from the top.
pub const RING: [i32; 20] = [20, 1, 18, 4, 13, 6, 10, 15, 2, 17, 3, 19, 7, 16, 8, 11, 14, 9, 12, 5];
fn dart_face(c: &mut Ctx) {
    let k = 128.0 / 0.31; c.fill_style("#101013"); c.begin_path(); c.arc(128.0, 128.0, 127.0, 0.0, TAU); c.fill();
    for i in 0..20 {
        let a = i as f32 * PI / 10.0 - PI / 2.0; let (a0, a1) = (a - PI / 20.0, a + PI / 20.0); let dark = i % 2 == 0;
        for (r, col) in [(0.17f32, if dark { "#c8322a" } else { "#1f8a4a" }), (0.162, if dark { "#17171a" } else { "#efe4c8" }), (0.107, if dark { "#c8322a" } else { "#1f8a4a" }), (0.099, if dark { "#17171a" } else { "#efe4c8" })] { c.fill_style(col); c.begin_path(); c.move_to(128.0, 128.0); c.arc(128.0, 128.0, r * k * 1.35, a0, a1); c.close_path(); c.fill(); }
        c.fill_style("#f4f0e6"); c.font("bold 17px Arial"); c.text_align("center"); c.text_baseline("middle"); c.fill_text(&RING[i].to_string(), 128.0 + a.cos() * 110.0, 128.0 + a.sin() * 110.0);
    }
    for (r, col) in [(0.016f32, "#1f8a4a"), (0.0065, "#c8322a")] { c.fill_style(col); c.begin_path(); c.arc(128.0, 128.0, r * k * 1.35, 0.0, TAU); c.fill(); }
}
fn front(c: &mut Ctx, b: &mut Build) {
    // ---- the jukebox: arched, bubbling, chrome
    let u = b.paint(c, 240.0, 360.0, |c| world::t_jukebox(c, 240.0, 360.0)); let x = -9.0;
    b.g(WOOD, 1.0, |m| { m.b(x - 0.52, 0.0, 7.45, x + 0.52, 1.15, 8.0, hx("#6d3a1e")); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.52, 0.52, 0.55, 28, hx("#6d3a1e"), true); xf(m, f, &t2(&at(x, 1.15, 8.0), &rx(-PI / 2.0))); });
    b.g(EMIT, 2.4, |m| { for i in 0..14 { let (a, e) = (i as f32 / 14.0 * PI, (i + 1) as f32 / 14.0 * PI); let k = hx(["#ff5b4a", "#ffc04d", "#5dff7a", "#4db6ff", "#ff4bd6"][i % 5]); rod(m, [x + a.cos() * 0.47, 1.15 + a.sin() * 0.47, 7.42], [x + e.cos() * 0.47, 1.15 + e.sin() * 0.47, 7.42], 0.035, 7, k); } for s in [-0.47f32, 0.47] { rod(m, [x + s, 0.2, 7.42], [x + s, 1.15, 7.42], 0.035, 8, hx(if s < 0.0 { "#ff4bd6" } else { "#ff8a3a" })); } });
    pic(b, u, [x, 0.82, 7.435], ON_FRONT, 0.8, 1.2, 1.3); for (y, k) in [(1.5f32, [1.0f32, 0.4, 0.2]), (0.7, [1.0, 0.15, 0.6])] { orb(&mut b.glow, [x, y, 7.3], 1.0, k, 0.3); }
    // ---- posters
    let u = b.paint(c, 300.0, 300.0, |c| { c.scale(300.0 / 512.0, 300.0 / 512.0); world::poster(c, "logo", 512.0, 512.0); }); framed(b, u, [-4.75, 1.95, 7.97], ON_FRONT, 1.25, 1.25, "#111216");
    let u = b.paint(c, 300.0, 375.0, |c| { c.scale(300.0 / 512.0, 300.0 / 512.0); world::poster(c, "band", 512.0, 640.0); }); framed(b, u, [-3.45, 1.95, 7.97], ON_FRONT, 0.95, 1.19, "#111216");
    let u = b.paint(c, 280.0, 280.0, |c| { c.scale(280.0 / 512.0, 280.0 / 512.0); world::poster(c, "naps", 512.0, 512.0); }); framed(b, u, [-9.97, 1.95, 6.9], ON_LEFT, 1.1, 1.1, "#c79a3e");
    // ---- DJ booth: decks, mixer, speakers, a wall of lights behind
    b.g(GLOSS, 0.3, |m| { bevel(m, -1.35, 0.0, 6.62, 1.35, 0.92, 7.4, 0.03, hx("#17181f")); }); b.g(LED, 1.0, |m| { m.quad([1.2, 0.14, 6.612], [-1.2, 0.14, 6.612], [-1.2, 0.78, 6.612], [1.2, 0.78, 6.612], hx("#ffffff")); });
    b.g(LED, 0.0, |m| { m.quad([2.3, 1.25, 7.94], [-2.3, 1.25, 7.94], [-2.3, 2.65, 7.94], [2.3, 2.65, 7.94], hx("#ffffff")); }); b.g(METAL, 0.5, |m| { let k = hx("#23252b"); m.b(-2.36, 1.19, 7.9, 2.36, 1.25, 8.0, k); m.b(-2.36, 2.65, 7.9, 2.36, 2.71, 8.0, k); for x in [-2.36f32, 2.3] { m.b(x, 1.19, 7.9, x + 0.06, 2.71, 8.0, k); } });
    b.g(METAL, 0.5, |m| { for x in [-0.88f32, 0.88] { bevel(m, x - 0.36, 0.92, 6.72, x + 0.36, 0.98, 7.32, 0.012, hx("#2c2f38")); rod(m, [x - 0.26, 1.0, 7.22], [x - 0.12, 1.03, 6.95], 0.008, 5, hx("#e8ecf2")); } }); b.g(PLAIN, 0.0, |m| bevel(m, -0.46, 0.92, 6.7, 0.46, 1.0, 7.34, 0.015, hx("#23252d")));
    b.speaker(-1.95, 0.0, 7.45, 1.25); b.speaker(1.95, 0.0, 7.45, 1.25); 
    sign(b, c, "CHILL ZONE", [0.0, 3.08, 7.92], ON_FRONT, 0.62, "#39ff6a");
    // the dance floor
    b.fl(DANCE, 0.0, |m| { m.quad([-2.0, 0.012, 6.0], [2.0, 0.012, 6.0], [2.0, 0.012, 4.0], [-2.0, 0.012, 4.0], hx("#39404e")); }); b.g(METAL, 0.2, |m| { let k = hx("#aab0ba"); m.b(-2.05, 0.0, 3.95, 2.05, 0.02, 4.0, k); m.b(-2.05, 0.0, 6.0, 2.05, 0.02, 6.05, k); m.b(-2.05, 0.0, 3.95, -2.0, 0.02, 6.05, k); m.b(2.0, 0.0, 3.95, 2.05, 0.02, 6.05, k); });
    // ---- arcade cabinets
    for (i, (name, col, trim)) in [("HIGH OFFICE", "#5a1020", "#39ff6a"), ("MOTORCADE", "#10305a", "#ffd34d"), ("GAVEL BREAK", "#2a1450", "#ff4bd6")].into_iter().enumerate() {
        let x = CABS[i]; let k = hx(col);
        let side = |m: &mut MB, x: f32| { let p = [(7.98f32, 0.0f32), (7.35, 0.0), (7.35, 0.85), (7.12, 0.98), (7.42, 1.12), (7.52, 1.62), (7.28, 1.72), (7.28, 1.98), (7.98, 1.98)]; for j in 1..p.len() - 1 { let (a, q, r) = (p[0], p[j], p[j + 1]); for (z, y) in [a, q, r] { m.v([x, y, z], [1.0, 0.0, 0.0], k, 0.0, 0.0); } } };
        b.g(GLOSS, 0.3, |m| { side(m, x - 0.4); side(m, x + 0.4); m.b(x - 0.38, 0.0, 7.4, x + 0.38, 0.86, 7.98, hx("#14151a")); m.b(x - 0.38, 1.98, 7.28, x + 0.38, 2.0, 7.98, hx("#14151a")); m.quad([x + 0.38, 0.86, 7.36], [x - 0.38, 0.86, 7.36], [x - 0.38, 0.98, 7.14], [x + 0.38, 0.98, 7.14], hx("#22242c")); m.quad([x + 0.38, 0.99, 7.13], [x - 0.38, 0.99, 7.13], [x - 0.38, 1.10, 7.44], [x + 0.38, 1.10, 7.44], hx("#22242c")); m.quad([x + 0.38, 1.10, 7.46], [x - 0.38, 1.10, 7.46], [x - 0.38, 1.68, 7.56], [x + 0.38, 1.68, 7.56], hx("#08080a")); });
        b.g(EMIT, 2.6, |m| for s in [-0.41f32, 0.395] { m.b(x + s, 0.0, 7.34, x + s + 0.015, 1.98, 7.355, hx(trim)); });
        let u = b.paint(c, 230.0, 74.0, |c| { c.fill_style(lin(0.0, 0.0, 0.0, 74.0).stop(0.0, col).stop(1.0, "#0b0c12")); c.fill_rect(0.0, 0.0, 230.0, 74.0); c.font("30px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.stroke_style("#000"); c.line_width(6.0); c.line_join("round"); c.stroke_text(name, 115.0, 39.0); c.fill_style(trim); c.fill_text(name, 115.0, 39.0); });
        pic(b, u, [x, 1.85, 7.275], ON_FRONT, 0.76, 0.25, 2.2); orb(&mut b.glow, [x, 1.85, 7.2], 0.6, c3(trim), 0.22);
        b.g(METAL, 0.2, |m| { rod(m, [x + 0.2, 1.02, 7.24], [x + 0.2, 1.12, 7.22], 0.009, 6, hx("#c8ccd4")); }); b.g(GLOSS, 0.0, |m| { m.sphere(x + 0.2, 1.13, 7.22, 0.028, 0.028, 0.028, 8, hx("#e02a2a")); for j in 0..3 { m.sphere(x - 0.02 - j as f32 * 0.1, 1.045 + (j % 2) as f32 * 0.012, 7.26 + (j % 2) as f32 * 0.03, 0.026, 0.013, 0.026, 8, hx(["#ffd34d", "#39ff6a", "#4db6ff"][j])); } });
    }
    sign(b, c, "ARCADE", [4.7, 2.62, 7.92], ON_FRONT, 0.66, "#b06bff");
    // whiteboard frame on the left wall (its writing is painted live)
    b.g(METAL, 0.3, |m| { let (z, y, w, h) = (4.35f32, 1.75f32, 1.55f32, 1.1f32); for (a, q) in [(y - h / 2.0 - 0.03, y - h / 2.0), (y + h / 2.0, y + h / 2.0 + 0.03)] { m.b(-10.0, a, z - w / 2.0 - 0.03, -9.95, q, z + w / 2.0 + 0.03, hx("#aab0ba")); } for a in [z - w / 2.0 - 0.03, z + w / 2.0] { m.b(-10.0, y - h / 2.0, a, -9.95, y + h / 2.0, a + 0.03, hx("#aab0ba")); } m.b(-10.0, y - h / 2.0 - 0.06, z - 0.5, -9.88, y - h / 2.0 - 0.03, z + 0.5, hx("#aab0ba")); for (i, k) in ["#c0392b", "#2f6f9e", "#1f8a4a"].into_iter().enumerate() { m.b(-9.93, y - h / 2.0 - 0.03, z - 0.3 + i as f32 * 0.17, -9.91, y - h / 2.0 - 0.01, z - 0.18 + i as f32 * 0.17, hx(k)); } });
}
/// The dry-wipe board: middle and size.
pub const BOARD: (V3, f32, f32) = ([-9.965, 1.75, 4.35], 1.55, 1.1);
fn outside(c: &mut Ctx, b: &mut Build) {
    let wood = hx("#5f6f7d");
    // the house front
    b.g(WOOD, 0.0, |m| { let z = -RD - 0.24; let (d0, d1, dh) = (DOOR.0 - 0.16, DOOR.1 + 0.16, DOOR.2 + 0.16); m.quad([d0, 0.0, z], [-13.0, 0.0, z], [-13.0, 4.4, z], [d0, 4.4, z], wood); m.quad([13.0, 0.0, z], [d1, 0.0, z], [d1, 4.4, z], [13.0, 4.4, z], wood); m.quad([d1, dh, z], [d0, dh, z], [d0, 4.4, z], [d1, 4.4, z], wood);
        for k in [[[13.0f32, 4.4, z], [-13.0, 4.4, z], [0.0, 7.6, z]]] { for p in k { m.v(p, [0.0, 0.0, -1.0], wood, 0.0, 0.0); } } });
    b.g(PLAIN, 0.0, |m| { let k = hx("#d8dce2"); let z = -RD - 0.32; m.b(-13.1, 0.0, z, -12.9, 4.4, z + 0.1, k); m.b(12.9, 0.0, z, 13.1, 4.4, z + 0.1, k); for s in [-1.0f32, 1.0] { let f = m.d.len(); m.b(0.0, -0.12, z - 0.35, 13.9, 0.1, z + 0.3, hx("#2b3038")); let a = (3.2f32 / 13.0).atan(); xf(m, f, &t2(&at(0.0, 7.62, 0.0), &rz(if s > 0.0 { -a } else { PI + a }))); } m.b(DOOR.0 - 0.34, 0.0, z, DOOR.0 - 0.16, DOOR.2 + 0.34, z + 0.1, k); m.b(DOOR.1 + 0.16, 0.0, z, DOOR.1 + 0.34, DOOR.2 + 0.34, z + 0.1, k); m.b(DOOR.0 - 0.34, DOOR.2 + 0.16, z, DOOR.1 + 0.34, DOOR.2 + 0.34, z + 0.1, k); });
    b.g(EMIT, 1.3, |m| { for x in [-9.2f32, 8.2] { m.b(x - 0.7, 1.3, -RD - 0.27, x + 0.7, 2.5, -RD - 0.25, hx("#ffcf8a")); } m.b(-0.55, 5.1, -RD - 0.27, 0.55, 6.1, -RD - 0.25, hx("#ffcf8a")); });
    b.g(PLAIN, 0.0, |m| { let k = hx("#e8ebef"); for (x, y, w, h) in [(-9.2f32, 1.9f32, 1.4f32, 1.2f32), (8.2, 1.9, 1.4, 1.2), (0.0, 5.6, 1.1, 1.0)] { let z = -RD - 0.30; for (a, q, r, s) in [(-w / 2.0 - 0.07, -h / 2.0 - 0.07, w / 2.0 + 0.07, -h / 2.0), (-w / 2.0 - 0.07, h / 2.0, w / 2.0 + 0.07, h / 2.0 + 0.07), (-w / 2.0 - 0.07, -h / 2.0, -w / 2.0, h / 2.0), (w / 2.0, -h / 2.0, w / 2.0 + 0.07, h / 2.0), (-0.025, -h / 2.0, 0.025, h / 2.0), (-w / 2.0, -0.025, w / 2.0, 0.025)] { m.b(x + a, y + q, z, x + r, y + s, z + 0.05, k); } } });
    for x in [-4.55f32, 5.15] { b.g(METAL, 0.4, |m| { m.b(x - 0.05, 2.35, -RD - 0.34, x + 0.05, 2.6, -RD - 0.24, hx("#17181c")); tube(m, x, 2.58, -RD - 0.42, 0.11, 0.03, 0.1, 6, hx("#17181c"), true); }); b.bulb(x, 2.5, -RD - 0.42, 0.06, [1.0, 0.68, 0.35]); }
    // ground: driveway, lawns, patio, pavement, street
    b.fl(CONCRETE, 0.0, |m| { m.quad([-4.4, 0.0, -RD], [5.0, 0.0, -RD], [5.0, 0.0, -19.0], [-4.4, 0.0, -19.0], hx("#7c7f86")); m.quad([-40.0, 0.0, -19.0], [40.0, 0.0, -19.0], [40.0, 0.0, -21.0], [-40.0, 0.0, -21.0], hx("#8a8c92")); m.quad([-40.0, 0.0, -29.0], [40.0, 0.0, -29.0], [40.0, 0.0, -31.0], [-40.0, 0.0, -31.0], hx("#8a8c92")); });
    b.fl(CONCRETE, 1.0, |m| { m.quad([-40.0, -0.02, -21.0], [40.0, -0.02, -21.0], [40.0, -0.02, -29.0], [-40.0, -0.02, -29.0], hx("#2e3036")); }); b.fl(TILE, 0.55, |m| { m.quad([-9.4, 0.012, -9.2], [-4.4, 0.012, -9.2], [-4.4, 0.012, -15.8], [-9.4, 0.012, -15.8], hx("#8a7a6a")); });
    b.g(PLAIN, 0.0, |m| for i in 0..14 { let x = -36.0 + i as f32 * 5.4; m.quad([x, -0.01, -24.9], [x + 2.4, -0.01, -24.9], [x + 2.4, -0.01, -25.1], [x, -0.01, -25.1], hx("#d8c06a")); });
    b.g(GRASS, 0.0, |m| { let k = hx("#3f7a3a"); for (x0, x1, z0, z1) in [(-40.0f32, -4.4f32, -8.0f32, -19.0f32), (5.0, 40.0, -8.0, -19.0), (-40.0, 40.0, -31.0, -90.0)] { m.quad([x0, -0.005, z0], [x1, -0.005, z0], [x1, -0.005, z1], [x0, -0.005, z1], k); } });
    b.g(GRASS, 0.0, |m| for i in 0..520 { let h = |k: f32| ((i as f32 * k).sin() * 43758.5).fract().abs(); let right = i % 2 == 0; let x = if right { 5.1 + h(12.98) * 5.5 } else { -10.4 + h(12.98) * 5.9 }; let z = -8.6 - h(78.23) * 10.2; if !right && x > -9.5 && z > -15.9 && z < -9.1 { continue; } let (a, l) = (h(37.7) * TAU, 0.08 + 0.09 * h(5.3)); let (s, k) = (a.sin() * 0.03, a.cos() * 0.03); m.quad([x - s, 0.0, z - k], [x + s, 0.0, z + k], [x + s * 0.2 + 0.03 * h(9.1), l, z], [x - s * 0.2 + 0.03 * h(9.1), l, z], hx("#5a9a48")); });
    // fences and hedges down both sides
    for x in [-10.6f32, 10.9] { b.g(PLAIN, 0.0, |m| { let k = hx("#dfe3e8"); for i in 0..34 { let z = -8.6 - i as f32 * 0.3; m.b(x - 0.02, 0.05, z - 0.07, x + 0.02, 1.0, z + 0.07, k); m.quad([x, 1.0, z - 0.07], [x, 1.0, z + 0.07], [x, 1.08, z], [x, 1.08, z], k); } m.b(x - 0.035, 0.3, -18.7, x + 0.035, 0.38, -8.4, k); m.b(x - 0.035, 0.75, -18.7, x + 0.035, 0.83, -8.4, k); }); }
    b.g(LEAF, 0.0, |m| { for i in 0..11 { let x = 6.0 + i as f32 * 0.45; m.sphere(x, 0.38, -8.75, 0.34, 0.42, 0.3, 9, hx("#2f6b35")); } for (x, z, s) in [(-12.6f32, -11.0f32, 1.5f32), (13.2, -13.5, 1.9), (-13.5, -17.0, 1.2), (12.4, -18.0, 1.0)] { for j in 0..9 { let a = j as f32 * 2.4; let r = 0.75 * s * (j as f32 / 9.0).sqrt(); m.sphere(x + a.sin() * r, 2.6 * s * 0.75 + 0.35 * s * (j % 3) as f32, z + a.cos() * r, 0.8 * s, 0.68 * s, 0.8 * s, 9, hx(if j % 2 == 0 { "#2f6b35" } else { "#3a7d3f" })); } } });
    b.g(WOOD, 1.0, |m| for (x, z, s) in [(-12.6f32, -11.0f32, 1.5f32), (13.2, -13.5, 1.9), (-13.5, -17.0, 1.2), (12.4, -18.0, 1.0)] { tube(m, x, 0.0, z, 0.2 * s, 0.12 * s, 2.0 * s, 10, hx("#4a3524"), false); });
    // patio: fire pit, three chairs, string lights on posts
    b.g(ROCK, 0.0, |m| for i in 0..11 { let a = i as f32 / 11.0 * TAU; for j in 0..2 { let q = a + j as f32 * 0.28; let f = m.d.len(); bevel(m, -0.17, 0.0, -0.1, 0.17, 0.17, 0.1, 0.03, hx(["#7a7f8a", "#8d8478", "#6a6f78"][(i + j) % 3])); xf(m, f, &t2(&at(FIRE[0] + q.sin() * 0.55, j as f32 * 0.17, FIRE[2] + q.cos() * 0.55), &ry(q))); } }); b.g(PLAIN, 0.0, |m| tube(m, FIRE[0], 0.0, FIRE[2], 0.48, 0.48, 0.16, 18, hx("#1a1410"), true));
    b.g(WOOD, 0.0, |m| for i in 0..4 { let a = i as f32 * 0.8; rod(m, [FIRE[0] + a.sin() * 0.33, 0.18, FIRE[2] + a.cos() * 0.33], [FIRE[0] - a.sin() * 0.2, 0.36, FIRE[2] - a.cos() * 0.2], 0.05, 7, hx("#5a3418")); });
    for (x, z, a) in chairs() { b.g(WOOD, 0.0, |m| { let f = m.d.len(); let k = hx("#b8673a"); for i in 0..5 { let s = m.d.len(); bevel(m, -0.29 + i as f32 * 0.12, 0.0, -0.02, -0.19 + i as f32 * 0.12, 0.82 - (i as f32 - 2.0).abs() * 0.05, 0.02, 0.008, k); xf(m, s, &t2(&at(0.0, 0.30, 0.28), &rx(0.38))); } for i in 0..5 { m.b(-0.3, 0.36 - i as f32 * 0.015, 0.22 - i as f32 * 0.125, 0.3, 0.385 - i as f32 * 0.015, 0.32 - i as f32 * 0.125, k); } for s in [-1.0f32, 1.0] { m.b(s * 0.36 - 0.06, 0.56, -0.36, s * 0.36 + 0.06, 0.59, 0.36, k); m.b(s * 0.34 - 0.03, 0.0, -0.34, s * 0.34 + 0.03, 0.56, -0.28, k); m.b(s * 0.34 - 0.03, 0.0, 0.26, s * 0.34 + 0.03, 0.56, 0.32, k); } xf(m, f, &t2(&at(x, 0.0, z), &ry(a))); }); }
    b.g(WOOD, 1.0, |m| for (x, z) in [(-9.3f32, -15.7f32), (-4.6, -15.7)] { m.b(x - 0.05, 0.0, z - 0.05, x + 0.05, 3.1, z + 0.05, hx("#6a4a30")); });
    let warm = ["#ffcf7a"]; b.string([-9.3, 3.05, -15.7], [-4.6, 3.05, -15.7], 0.18, 8, &warm); b.string([-9.3, 3.05, -15.7], [-9.0, 3.3, -8.3], 0.3, 11, &warm); b.string([-4.6, 3.05, -15.7], [-5.2, 3.3, -8.3], 0.3, 11, &warm); b.string([-9.3, 3.05, -15.7], [-5.2, 3.3, -8.3], 0.35, 12, &warm);
    // the hoop over the door
    let u = b.paint(c, 240.0, 160.0, |c| { c.fill_style("#f2f4f7"); c.fill_rect(0.0, 0.0, 240.0, 160.0); c.stroke_style("#c8322a"); c.line_width(8.0); c.stroke_rect(6.0, 6.0, 228.0, 148.0); c.stroke_rect(78.0, 62.0, 84.0, 66.0); });
    let (hx0, hz) = (HOOP[0], HOOP[2] + 0.36); b.g(PLAIN, 0.0, |m| { m.b(hx0 - 0.68, 2.92, hz + 0.02, hx0 + 0.68, 3.82, hz + 0.06, hx("#e4e7ec")); }); pic(b, u, [hx0, 3.37, hz + 0.012], [-1.0, 0.0, 0.0], 1.34, 0.9, 0.0);
    b.g(METAL, 0.2, |m| { torus(m, HOOP, 0.235, 0.013, 1, 24, hx("#f0561a")); m.b(hx0 - 0.07, 3.02, HOOP[2] + 0.23, hx0 + 0.07, 3.08, hz + 0.02, hx("#f0561a")); for s in [-0.5f32, 0.5] { rod(m, [hx0 + s, 3.3, hz + 0.06], [hx0 + s, 3.5, -RD - 0.24], 0.03, 6, hx("#39404e")); } });
    let ln = b.paint(c, 220.0, 40.0, |c| { c.fill_style("#e8ebef"); c.fill_rect(0.0, 0.0, 220.0, 40.0); c.fill_style("#23252b"); c.font("24px Bungee"); c.text_align("center"); c.text_baseline("middle"); c.fill_text("FREE THROWS", 110.0, 22.0); }); let s = b.sheet(0.0, 0.0, 1.0); b.tq(s, ln, [HOOP[0] + 0.9, 0.012, -12.9], [HOOP[0] - 0.9, 0.012, -12.9], [HOOP[0] - 0.9, 0.012, -12.62], [HOOP[0] + 0.9, 0.012, -12.62], [1.0; 4]);
    // telescope, rocket crate, letter box, bins, street lamp
    b.g(WOOD, 0.0, |m| { let (x, z) = (ROCKETS[0], ROCKETS[2]); bevel(m, x - 0.45, 0.0, z - 0.3, x + 0.45, 0.42, z + 0.3, 0.015, hx("#a8794a")); }); let u = b.paint(c, 220.0, 100.0, |c| { c.fill_style("#a8794a"); c.fill_rect(0.0, 0.0, 220.0, 100.0); c.fill_style("#c8201a"); c.font("30px Bungee"); c.text_align("center"); c.fill_text("FIREWORKS", 110.0, 44.0); c.font("bold 18px Arial"); c.fill_style("#2b1a10"); c.fill_text("DIPLOMATIC GRADE", 110.0, 74.0); }); pic(b, u, [ROCKETS[0], 0.21, ROCKETS[2] + 0.306], RX, 0.84, 0.38, 0.0);
    b.g(GLOSS, 0.4, |m| for i in 0..6 { let x = ROCKETS[0] - 0.35 + i as f32 * 0.14; tube(m, x, 0.42, ROCKETS[2] - 0.05 + (i % 2) as f32 * 0.14, 0.035, 0.035, 0.24, 10, hx(["#c8322a", "#2f6f9e", "#e0b33a"][i % 3]), false); tube(m, x, 0.66, ROCKETS[2] - 0.05 + (i % 2) as f32 * 0.14, 0.05, 0.0, 0.09, 10, hx("#f4f0e6"), false); });
    b.g(METAL, 0.4, |m| { rod(m, [6.0, 0.0, -18.4], [6.0, 1.05, -18.4], 0.045, 8, hx("#5a4030")); let f = m.d.len(); bevel(m, -0.13, 0.0, -0.26, 0.13, 0.24, 0.26, 0.03, hx("#2f6f9e")); xf(m, f, &at(6.0, 1.05, -18.4)); m.b(6.13, 1.2, -18.5, 6.15, 1.42, -18.46, hx("#c8322a")); });
    b.g(GLOSS, 0.5, |m| for (x, k) in [(6.4f32, "#2f5f3a"), (7.1, "#2a4a7a")] { bevel(m, x - 0.27, 0.05, -9.75, x + 0.27, 0.95, -9.2, 0.03, hx(k)); bevel(m, x - 0.3, 0.95, -9.8, x + 0.3, 1.02, -9.15, 0.02, hx(k)); });
    b.g(METAL, 0.6, |m| { tube(m, -6.9, 0.0, -20.0, 0.14, 0.1, 0.5, 12, hx("#23272f"), false); rod(m, [-6.9, 0.4, -20.0], [-6.9, 4.7, -20.0], 0.055, 10, hx("#23272f")); rod(m, [-6.9, 4.7, -20.0], [-6.9, 4.85, -19.4], 0.04, 8, hx("#23272f")); tube(m, -6.9, 4.62, -19.3, 0.24, 0.06, 0.2, 16, hx("#23272f"), true); }); b.bulb(-6.9, 4.62, -19.3, 0.12, [1.0, 0.68, 0.34]); orb(&mut b.glow, [-6.9, 4.55, -19.3], 1.9, [1.0, 0.6, 0.28], 0.5); cone(&mut b.beam, [-6.9, 4.6, -19.3], [-6.9, 0.0, -19.3], 0.2, 2.1, [1.0, 0.62, 0.3], 0.16);
    // the ends of the street are closed off, with lamps that never quite blink together
    for x in [-36.4f32, 36.4] { for i in 0..3 { let z = -22.4 - i as f32 * 2.6; b.g(PLAIN, 0.0, |m| { for (y, n) in [(0.45f32, 8), (0.82, 8)] { for j in 0..n { let q = z + 1.1 - j as f32 * 0.275; m.b(x - 0.03, y, q - 0.275, x + 0.03, y + 0.22, q, hx(if j % 2 == 0 { "#f4f0e6" } else { "#e0502a" })); } } for q in [-0.85f32, 0.85] { m.b(x - 0.25, 0.0, z + q - 0.03, x + 0.25, 0.05, z + q + 0.03, hx("#3a3d44")); m.b(x - 0.025, 0.0, z + q - 0.025, x + 0.025, 1.1, z + q + 0.025, hx("#3a3d44")); } }); b.bulb(x, 1.18, z + 0.85, 0.06, [1.0, 0.55, 0.1]); orb(&mut b.glow, [x, 1.18, z + 0.85], 0.8, [1.0, 0.45, 0.08], 0.6); } }
    // the neighbours, the city, and a dome on the hill
    for (i, (x, w, h, k)) in [(-24.0f32, 8.0f32, 3.6f32, "#5a4a5a"), (-13.0, 7.0, 4.2, "#4a5a6a"), (-3.0, 7.5, 3.4, "#6a5a4a"), (7.5, 8.0, 4.0, "#4a5f55"), (18.0, 7.0, 3.6, "#5f4a4a"), (28.0, 8.0, 4.0, "#4a4f6a")].into_iter().enumerate() {
        let z = -36.0; b.g(WOOD, 0.0, |m| { m.b(x - w / 2.0, 0.0, z - 6.0, x + w / 2.0, h, z, hx(k)); for s in [0.0f32] { m.quad([x - w / 2.0 - 0.3, h, z + 0.4 + s], [x + w / 2.0 + 0.3, h, z + 0.4], [x + w / 2.0 - 0.8, h + 1.9, z - 3.0], [x - w / 2.0 + 0.8, h + 1.9, z - 3.0], hx("#23252c")); } });
        b.g(EMIT, 1.5, |m| for j in 0..3 { if (i + j) % 3 == 1 { continue; } let wx = x - w * 0.3 + j as f32 * w * 0.3; m.b(wx - 0.55, 1.1, z, wx + 0.55, 2.3, z + 0.03, hx(if (i + j) % 2 == 0 { "#ffc98a" } else { "#9ac8ff" })); }); b.g(PLAIN, 0.0, |m| for j in 0..3 { let wx = x - w * 0.3 + j as f32 * w * 0.3; m.b(wx - 0.03, 1.1, z + 0.02, wx + 0.03, 2.3, z + 0.06, hx("#d8dce2")); m.b(wx - 0.6, 1.02, z, wx + 0.6, 1.1, z + 0.08, hx("#d8dce2")); });
    }
    let mut v = vec![]; for i in 0..26 { v.push((b.rr(0.0, 1.0), b.rr(0.0, 1.0), b.rr(0.0, 1.0), i)); } for (r1, r2, r3, i) in v { let x = -78.0 + i as f32 * 6.2 + r1 * 3.0; if (x - 14.0).abs() < 11.0 { continue; } let (w, h) = (3.0 + r2 * 3.2, 9.0 + r3 * r3 * 24.0); b.g(TOWER, i as f32 + 2.0, |m| { m.b(x - w / 2.0, 0.0, -92.0 - r1 * 14.0, x + w / 2.0, h, -86.0 - r1 * 14.0, hx("#1c2233")); }); if h > 24.0 { orb(&mut b.glow, [x, h + 0.6, -88.0], 1.4, [1.0, 0.08, 0.05], 0.9); } }
    b.g(EMIT, 0.55, |m| { let (x, z) = (14.0f32, -88.0f32); let k = hx("#d8d4c8"); m.b(x - 9.0, 2.0, z - 2.0, x + 9.0, 5.4, z, k); m.b(x - 4.0, 5.4, z - 2.0, x + 4.0, 6.4, z, k); tube(m, x, 6.4, z, 2.6, 2.6, 2.6, 26, k, false); for i in 0..8 { let (a, e) = (i as f32 / 8.0 * PI / 2.0, (i + 1) as f32 / 8.0 * PI / 2.0); tube(m, x, 9.0 + a.sin() * 3.0, z, 2.5 * a.cos(), 2.5 * e.cos(), (e.sin() - a.sin()) * 3.0, 26, k, false); } tube(m, x, 12.0, z, 0.35, 0.3, 1.2, 10, k, true); }); b.g(PLAIN, 0.0, |m| for i in 0..15 { let x = 14.0 - 8.4 + i as f32 * 1.2; m.b(x - 0.2, 2.0, -87.9, x + 0.2, 4.7, -87.7, hx("#8a887f")); }); orb(&mut b.glow, [14.0, 9.0, -86.0], 7.0, [1.0, 0.85, 0.6], 0.22);
}
/// The chairs round the fire: place and the way they face.
pub fn chairs() -> [(f32, f32, f32); 3] { [(FIRE[0] - 0.2, FIRE[2] + 1.85, 0.0), (FIRE[0] - 1.75, FIRE[2] + 0.35, -1.35), (FIRE[0] + 1.75, FIRE[2] + 0.55, 1.3)] }

// ================================================================ the things that move
fn parts(c: &mut Ctx, b: &mut Build) {
    let mut p = |n: &'static str, f: &mut dyn FnMut(&mut MB)| { let mut m = MB::default(); f(&mut m); b.parts.push((n, m)); };
    // one section of the roll-up door (origin: its bottom edge in the middle)
    p("panel", &mut |m| { let (w, h) = (DOOR.1 - DOOR.0, DOOR.2 / 5.0); let s = m.d.len(); m.b(-w / 2.0, 0.005, -0.03, w / 2.0, h - 0.005, 0.03, hx("#c9ccd2")); for i in 0..6 { let x = -w / 2.0 + w * (i as f32 + 0.5) / 6.0; for z in [-0.045f32, 0.03] { bevel(m, x - 0.54, 0.08, z, x + 0.54, h - 0.08, z + 0.015, 0.006, hx("#dfe2e8")); } } stamp(m, s, GLOSS, 0.5); });
    p("car", &mut |m| car_body(m)); p("wheel", &mut |m| wheel(m)); p("beam", &mut |m| { let s = m.d.len(); for x in [-0.62f32, 0.62] { m.sphere(x, 0.62, -2.24, 0.115, 0.115, 0.03, 12, hx("#fff4d8")); } stamp(m, s, EMIT, 4.0); });
    // you, at the wheel, seen mostly from behind: a hoodie, a cap and a firm grip (origin: the car's)
    p("driver", &mut |m| { let (x, z) = (-0.38f32, 0.52f32); let s = m.d.len(); let blue = hx("#2a4a8a"); pillow(m, [x - 0.23, 0.55, z - 0.13], [x + 0.23, 1.10, z + 0.15], 3.0, blue); pillow(m, [x - 0.14, 0.98, z - 0.02], [x + 0.14, 1.14, z + 0.17], 2.4, hx("#233f78")); for s in [-1.0f32, 1.0] { rod(m, [x + s * 0.21, 0.99, z], [x + s * 0.25, 0.80, z - 0.24], 0.055, 10, blue); rod(m, [x + s * 0.25, 0.80, z - 0.24], [x + s * 0.13, 0.90, z - 0.50], 0.046, 10, blue); m.sphere(x + s * 0.25, 0.80, z - 0.24, 0.055, 0.055, 0.055, 9, blue); } stamp(m, s, CLOTH, 0.0);
        let s = m.d.len(); let skin = hx("#b8835a"); tube(m, x, 1.04, z, 0.055, 0.055, 0.12, 12, skin, false); pillow(m, [x - 0.085, 1.10, z - 0.115], [x + 0.085, 1.33, z + 0.10], 2.6, skin); for s in [-1.0f32, 1.0] { m.sphere(x + s * 0.088, 1.215, z, 0.014, 0.03, 0.02, 7, skin); m.sphere(x + s * 0.13, 0.91, z - 0.52, 0.035, 0.035, 0.04, 9, skin); } stamp(m, s, CLOTH, 0.0);
        let s = m.d.len(); pillow(m, [x - 0.09, 1.10, z - 0.105], [x + 0.09, 1.20, z - 0.02], 2.4, hx("#241a14")); pillow(m, [x - 0.092, 1.17, z - 0.05], [x + 0.092, 1.31, z + 0.112], 2.6, hx("#241a14")); stamp(m, s, CLOTH, 0.0); let s = m.d.len(); pillow(m, [x - 0.1, 1.245, z - 0.12], [x + 0.1, 1.385, z + 0.115], 2.6, hx("#1f8a4a")); pillow(m, [x - 0.085, 1.262, z - 0.225], [x + 0.085, 1.285, z - 0.06], 3.0, hx("#17703a")); stamp(m, s, CLOTH, 0.0); let s = m.d.len(); m.b(x - 0.088, 1.215, z - 0.122, x + 0.088, 1.25, z - 0.108, hx("#0c0c10")); stamp(m, s, GLOSS, 0.0); });
    p("cover", &mut |m| { let s = m.d.len(); let prof = [(-2.46f32, 0.05f32, 0.92f32), (-2.42, 0.80, 1.00), (-1.75, 0.99, 1.04), (-0.55, 1.10, 1.04), (0.0, 1.30, 0.98), (0.7, 1.22, 0.98), (1.25, 1.0, 1.03), (2.3, 0.92, 1.0), (2.42, 0.05, 0.92)]; let mut rings = vec![]; for i in 0..=48 { let u = i as f32 / 48.0 * (prof.len() - 1) as f32; let j = (u as usize).min(prof.len() - 2); let f = u - j as f32; let g = f * f * (3.0 - 2.0 * f); let (a, e) = (prof[j], prof[j + 1]); let (z, h, w) = (a.0 + (e.0 - a.0) * f, a.1 + (e.1 - a.1) * g, a.2 + (e.2 - a.2) * g);
        rings.push((0..=20).map(|k| { let q = k as f32 / 20.0 * PI; let (cx, cy) = (-q.cos(), q.sin()); let wr = 1.0 + 0.028 * (z * 9.0 + k as f32 * 1.7).sin() * (1.0 - cy); [cx.signum() * cx.abs().powf(0.45) * w * wr, (cy.powf(0.5) * h).max(0.015), z] }).collect()); } loft(m, &rings, hx("#46566e")); stamp(m, s, CLOTH, 1.0); });
    p("glove", &mut |m| { let s = m.d.len(); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.05, 0.075, 0.62, 18, hx("#2a4a8a"), true); xf(m, f, &t2(&at(0.0, -0.01, 0.12), &rx(PI / 2.0))); for i in 0..5 { torus(m, [0.0, -0.01, 0.2 + i as f32 * 0.09], 0.055 + i as f32 * 0.0036, 0.004, 2, 16, hx("#233f78")); } stamp(m, s, CLOTH, 0.0); let s = m.d.len(); pillow(m, [-0.105, -0.115, -0.215], [0.105, 0.115, 0.07], 2.6, hx("#c8201a")); m.sphere(-0.088, 0.015, -0.03, 0.045, 0.05, 0.09, 14, hx("#c8201a")); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.07, 0.085, 0.17, 22, hx("#c8201a"), true); tube(m, 0.0, 0.03, 0.0, 0.082, 0.084, 0.05, 22, hx("#f4f0e6"), false); tube(m, 0.0, -0.001, 0.0, 0.066, 0.071, 0.012, 22, hx("#e8e0d0"), true); xf(m, f, &t2(&at(0.0, 0.0, 0.17), &rx(-PI / 2.0))); stamp(m, s, GLOSS, 0.4); });
    p("bag", &mut |m| { let s = m.d.len(); let r = 0.2; tube(m, 0.0, -2.72, 0.0, r, r, 1.2, 34, hx("#8a1a1a"), true); m.sphere(0.0, -2.72, 0.0, r, 0.06, r, 18, hx("#8a1a1a")); stamp(m, s, GLOSS, 0.6); let s = m.d.len(); for (y, h, k) in [(-2.12f32, 0.17f32, "#f4f0e6"), (-1.60, 0.07, "#17181c"), (-2.70, 0.05, "#17181c")] { tube(m, 0.0, y, 0.0, r + 0.004, r + 0.004, h, 34, hx(k), false); } stamp(m, s, CLOTH, 0.0); let s = m.d.len(); for i in 0..4 { let a = i as f32 * PI / 2.0; rod(m, [a.sin() * 0.17, -1.52, a.cos() * 0.17], [0.0, -1.05, 0.0], 0.01, 5, hx("#c8ccd4")); } for i in 0..15 { let y = -1.05 + i as f32 * 0.07; torus(m, [0.0, y + 0.035, 0.0], 0.026, 0.006, if i % 2 == 0 { 0 } else { 2 }, 8, hx("#c8ccd4")); } stamp(m, s, METAL, 0.2); });
    p("cue", &mut |m| { let s = m.d.len(); let mut r = |z0: f32, z1: f32, a: f32, e: f32, k: &str| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, a, e, z1 - z0, 10, hx(k), true); xf(m, f, &t2(&at(0.0, 0.0, z0), &rx(PI / 2.0))); }; r(0.0, 0.012, 0.0055, 0.006, "#2f6f9e"); r(0.012, 0.03, 0.006, 0.0062, "#f4f0e6"); r(0.03, 0.78, 0.0062, 0.0105, "#e8cf9a"); r(0.78, 0.8, 0.0115, 0.0115, "#d4af37"); r(0.8, 1.45, 0.0105, 0.015, "#5a1020"); stamp(m, s, GLOSS, 0.2); });
    p("dart", &mut |m| { let s = m.d.len(); rod(m, [0.0, 0.0, 0.0], [0.0, 0.0, 0.035], 0.0012, 5, hx("#d8dce4")); rod(m, [0.0, 0.0, 0.035], [0.0, 0.0, 0.085], 0.0045, 8, hx("#c79a3e")); rod(m, [0.0, 0.0, 0.085], [0.0, 0.0, 0.13], 0.002, 5, hx("#17181c")); stamp(m, s, METAL, 0.1); let s = m.d.len(); for i in 0..4 { let f = m.d.len(); let k = hx(if i % 2 == 0 { "#ff3a2a" } else { "#ffd34d" }); for (z0, z1, h) in [(0.108f32, 0.120f32, 0.018f32), (0.120, 0.150, 0.030), (0.150, 0.164, 0.024)] { m.b(-0.0016, 0.0, z0, 0.0016, h, z1, k); } xf(m, f, &rz(i as f32 * PI / 2.0 + 0.4)); } stamp(m, s, GLOSS, 0.4); });
    p("ball", &mut |m| { let s = m.d.len(); let r = 0.121; m.sphere(0.0, 0.0, 0.0, r, r, r, 18, hx("#d8702a")); stamp(m, s, CLOTH, 0.0); let s = m.d.len(); for a in 0..3 { torus(m, [0.0; 3], r, 0.0026, a, 22, hx("#1a120c")); } stamp(m, s, PLAIN, 0.0); });
    p("toy", &mut |m| { let s = m.d.len(); m.sphere(0.0, 0.0, 0.0, 0.05, 0.05, 0.05, 12, hx("#c8e02a")); torus(m, [0.0; 3], 0.05, 0.003, 0, 14, hx("#f4f0e6")); stamp(m, s, CLOTH, 0.0); });
    // the pool balls: the cue ball, eight colours and the striped nine
    for (i, n) in ["pb0", "pb1", "pb2", "pb3", "pb4", "pb5", "pb6", "pb7", "pb8", "pb9"].into_iter().enumerate() { p(n, &mut |m| { let r = super::pool::R; let s = m.d.len(); m.sphere(0.0, 0.0, 0.0, r, r, r, 16, hx(super::pool::COLS[i])); if i > 0 { for y in [-1.0f32, 1.0] { m.sphere(0.0, y * r * 0.62, 0.0, r * 0.52, r * 0.405, r * 0.52, 12, hx("#f6f2e8")); } if i == 9 { for y in [-1.0f32, 1.0] { m.sphere(y * r * 0.56, 0.0, 0.0, r * 0.47, r * 0.62, r * 0.62, 12, hx("#f6f2e8")); } } } else { m.sphere(0.0, r * 0.93, 0.0, r * 0.12, r * 0.09, r * 0.12, 8, hx("#d02a2a")); } stamp(m, s, GLOSS, 0.0); }); }
    super::drive::parts(&mut p);
    // the remote-control car: a little monster truck
    p("rc", &mut |m| { let s = m.d.len(); bevel(m, -0.13, 0.12, -0.26, 0.13, 0.21, 0.24, 0.02, hx("#1f6fd6")); bevel(m, -0.11, 0.21, -0.08, 0.11, 0.30, 0.13, 0.025, hx("#1f6fd6")); stamp(m, s, PAINT, 0.1); let s = m.d.len(); m.b(-0.112, 0.225, -0.05, 0.112, 0.28, 0.1, hx("#20242c")); stamp(m, s, DARKGLASS, 0.0); let s = m.d.len(); m.b(-0.03, 0.211, -0.25, 0.03, 0.214, -0.09, hx("#ffd34d")); m.b(-0.03, 0.301, -0.06, 0.03, 0.303, 0.11, hx("#ffd34d")); m.b(-0.1, 0.09, -0.2, 0.1, 0.13, 0.2, hx("#17181c")); stamp(m, s, PLAIN, 0.0); let s = m.d.len(); rod(m, [0.09, 0.2, 0.2], [0.09, 0.52, 0.22], 0.003, 4, hx("#c8ccd4")); m.b(-0.12, 0.2, 0.2, 0.12, 0.215, 0.27, hx("#c8ccd4")); stamp(m, s, METAL, 0.1); let s = m.d.len(); for x in [-0.09f32, 0.09] { m.sphere(x, 0.17, -0.262, 0.022, 0.022, 0.01, 8, hx("#fff4d8")); } stamp(m, s, EMIT, 3.5); });
    p("rcwheel", &mut |m| { let f = m.d.len(); tube(m, 0.0, -0.045, 0.0, 0.095, 0.095, 0.09, 14, hx("#0e0e11"), true); xf(m, f, &rz(-PI / 2.0)); stamp(m, f, PLAIN, 0.0); let f = m.d.len(); tube(m, 0.0, -0.047, 0.0, 0.05, 0.05, 0.094, 10, hx("#e0b33a"), true); xf(m, f, &rz(-PI / 2.0)); stamp(m, f, METAL, 0.1); });
    for (n, k) in [("can0", "#c8322a"), ("can1", "#2f6f9e"), ("can2", "#e0b33a")] { p(n, &mut |m| { let s = m.d.len(); tube(m, 0.0, -0.075, 0.0, 0.04, 0.04, 0.15, 16, hx("#c8ccd4"), true); stamp(m, s, METAL, 0.1); let s = m.d.len(); tube(m, 0.0, -0.055, 0.0, 0.0408, 0.0408, 0.11, 16, hx(k), false); tube(m, 0.0, -0.01, 0.0, 0.0412, 0.0412, 0.025, 16, hx("#f4f0e6"), false); stamp(m, s, GLOSS, 0.1); }); }
    p("ramp", &mut |m| { let s = m.d.len(); let k = hx("#a8794a"); m.quad([-0.45, 0.0, 0.6], [0.45, 0.0, 0.6], [0.45, 0.34, -0.5], [-0.45, 0.34, -0.5], k); m.quad([0.45, 0.0, -0.5], [-0.45, 0.0, -0.5], [-0.45, 0.34, -0.5], [0.45, 0.34, -0.5], k); for x in [-0.45f32, 0.45] { for v in [[x, 0.0, 0.6], [x, 0.0, -0.5], [x, 0.34, -0.5]] { m.v(v, [1.0, 0.0, 0.0], k, 0.0, 0.0); } } stamp(m, s, WOOD, 0.0); });
    // telescope tube (turns on its mount) and tripod
    p("scope", &mut |m| { let s = m.d.len(); let mut t = |z0: f32, z1: f32, a: f32, e: f32, k: &str| { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, a, e, z0 - z1, 18, hx(k), true); xf(m, f, &t2(&at(0.0, 0.0, z0), &rx(-PI / 2.0))); }; t(0.32, -0.55, 0.07, 0.07, "#f0f2f5"); t(-0.55, -0.72, 0.085, 0.085, "#1f3557"); t(0.42, 0.32, 0.03, 0.05, "#1f3557"); t(0.52, 0.42, 0.022, 0.022, "#17181c"); stamp(m, s, GLOSS, 0.1); });
    p("tripod", &mut |m| { let s = m.d.len(); for i in 0..3 { let a = i as f32 / 3.0 * TAU; rod(m, [a.sin() * 0.45, 0.0, a.cos() * 0.45], [a.sin() * 0.04, 1.2, a.cos() * 0.04], 0.022, 7, hx("#8a5a34")); } tube(m, 0.0, 1.16, 0.0, 0.06, 0.05, 0.12, 12, hx("#c79a3e"), true); stamp(m, s, METAL, 0.3); });
    // trophies and the golden lighter
    p("cup", &mut |m| { let s = m.d.len(); let k = hx("#e8b93a"); tube(m, 0.0, 0.05, 0.0, 0.03, 0.012, 0.03, 14, k, false); tube(m, 0.0, 0.08, 0.0, 0.012, 0.012, 0.05, 10, k, false); tube(m, 0.0, 0.13, 0.0, 0.02, 0.055, 0.05, 16, k, false); tube(m, 0.0, 0.18, 0.0, 0.055, 0.062, 0.06, 16, k, false); for x in [-0.07f32, 0.07] { torus(m, [x, 0.19, 0.0], 0.026, 0.006, 2, 10, k); } stamp(m, s, METAL, 0.05); let s = m.d.len(); m.b(-0.045, 0.0, -0.045, 0.045, 0.05, 0.045, hx("#1a120c")); stamp(m, s, GLOSS, 0.1); });
    p("lighter", &mut |m| { let s = m.d.len(); let k = hx("#ffce3a"); bevel(m, -0.028, 0.0, -0.013, 0.028, 0.062, 0.013, 0.004, k); bevel(m, -0.028, 0.064, -0.013, 0.028, 0.095, 0.013, 0.004, k); stamp(m, s, METAL, 0.0); });
    // the dog: Veto, a beagle of strong opinions
    let (tan, white, dark) = ("#b8713a", "#f2ead8", "#3a2416");
    p("d_body", &mut |m| { let s = m.d.len(); let mut rings = vec![]; for i in 0..=14 { let v = i as f32 / 14.0; let z = -0.30 + v * 0.62; let r = 0.135 * (v * PI).sin().max(0.0).powf(0.42) * (1.0 + 0.12 * (1.0 - v)); rings.push((0..=16).map(|j| { let a = j as f32 / 16.0 * TAU; [a.sin() * r * 0.9, a.cos() * r + 0.01 * (v * 3.0).sin(), z] }).collect::<Vec<_>>()); } loft(m, &rings, hx(tan)); m.sphere(0.0, -0.035, -0.12, 0.112, 0.118, 0.2, 14, hx(white)); m.sphere(0.0, 0.035, 0.08, 0.117, 0.112, 0.2, 14, hx(dark)); stamp(m, s, CLOTH, 0.0); let s = m.d.len(); torus(m, [0.0, 0.055, -0.27], 0.095, 0.013, 2, 16, hx("#c8201a")); stamp(m, s, GLOSS, 0.3); let s = m.d.len(); m.sphere(0.0, -0.05, -0.29, 0.02, 0.02, 0.008, 8, hx("#ffce3a")); stamp(m, s, METAL, 0.0); });
    p("d_head", &mut |m| { let s = m.d.len(); m.sphere(0.0, 0.05, -0.02, 0.1, 0.098, 0.11, 16, hx(tan)); m.sphere(0.0, 0.065, -0.07, 0.035, 0.09, 0.075, 10, hx(white)); let f = m.d.len(); m.sphere(0.0, 0.0, 0.0, 0.052, 0.045, 0.085, 12, hx(white)); xf(m, f, &at(0.0, 0.015, -0.13)); stamp(m, s, CLOTH, 0.0); let s = m.d.len(); m.sphere(0.0, 0.038, -0.208, 0.02, 0.015, 0.014, 8, hx("#0c0a0a")); for x in [-0.045f32, 0.045] { m.sphere(x, 0.085, -0.105, 0.0165, 0.02, 0.012, 8, hx("#120c0a")); } stamp(m, s, GLOSS, 0.0); let s = m.d.len(); for x in [-0.041f32, 0.049] { m.sphere(x, 0.093, -0.115, 0.005, 0.005, 0.004, 5, hx("#ffffff")); } stamp(m, s, EMIT, 1.2); });
    p("d_ear", &mut |m| { let s = m.d.len(); m.sphere(0.0, -0.07, 0.0, 0.018, 0.085, 0.048, 10, hx("#7a4522")); stamp(m, s, CLOTH, 0.0); }); p("d_tongue", &mut |m| { let s = m.d.len(); m.sphere(0.0, -0.03, -0.17, 0.018, 0.032, 0.012, 8, hx("#ff7a90")); stamp(m, s, GLOSS, 0.2); });
    p("d_leg", &mut |m| { let s = m.d.len(); tube(m, 0.0, -0.13, 0.0, 0.028, 0.045, 0.13, 10, hx(tan), true); tube(m, 0.0, -0.225, 0.0, 0.026, 0.028, 0.1, 10, hx(white), false); m.sphere(0.0, -0.225, -0.015, 0.032, 0.022, 0.045, 8, hx(white)); stamp(m, s, CLOTH, 0.0); });
    p("d_tail", &mut |m| { let s = m.d.len(); let k = 7; for i in 0..k { let (a, e) = (i as f32 / k as f32, (i + 1) as f32 / k as f32); let q = |t: f32| [0.0, t * 0.2, t * 0.09 - t * t * 0.12]; rod(m, q(a), q(e), 0.02 - 0.009 * a, 7, hx(if i > 4 { white } else { dark })); } stamp(m, s, CLOTH, 0.0); });
    p("mallow", &mut |m| { let s = m.d.len(); let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.008, 0.005, 1.0, 6, hx("#8a5a34"), true); xf(m, f, &rx(-PI / 2.0)); stamp(m, s, WOOD, 1.0); });
    p("dial", &mut |m| { let s = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.15, 0.15, 0.012, 30, hx("#0c0c0f"), true); stamp(m, s, GLOSS, 0.1); let s = m.d.len(); tube(m, 0.0, 0.012, 0.0, 0.05, 0.05, 0.002, 20, hx("#ff4bd6"), true); m.b(0.02, 0.0145, -0.006, 0.05, 0.0155, 0.006, hx("#ffffff")); stamp(m, s, PLAIN, 0.0); });
    let _ = c;
}
/// An open-top muscle car, nose toward -z, wheels not included.
fn car_body(m: &mut MB) {
    let k = hx("#b3121f"); // hood and boot: closed rings; middle: a tub with doors
    let ring = |z: f32, w: f32, lo: f32, top: f32| -> Vec<V3> { let h = [(0.0f32, lo), (0.84 * w, lo), (0.95 * w, lo + 0.08), (w, 0.50), (0.985 * w, 0.66), (0.90 * w, top - 0.03), (0.78 * w, top), (0.4 * w, top + 0.025), (0.0, top + 0.03)]; let mut v: Vec<V3> = h.iter().map(|p| [p.0, p.1, z]).collect(); v.extend(h.iter().rev().skip(1).map(|p| [-p.0, p.1, z])); v };
    let cap = |m: &mut MB, r: &[V3], n: V3, k: [f32; 4]| { let c = [0.0, 0.52, r[0][2]]; for i in 0..r.len() - 1 { for p in [c, r[i], r[i + 1]] { m.v(p, n, k, 0.0, 0.0); } } };
    let s = m.d.len();
    let nose: Vec<_> = [(-2.24f32, 0.80f32, 0.34f32, 0.70f32), (-2.17, 0.87, 0.29, 0.76), (-1.95, 0.92, 0.25, 0.80), (-1.4, 0.94, 0.24, 0.835), (-0.9, 0.94, 0.24, 0.86), (-0.62, 0.94, 0.24, 0.875)].iter().map(|q| ring(q.0, q.1, q.2, q.3)).collect(); loft(m, &nose, k); cap(m, &nose[0], [0.0, 0.0, -1.0], hx("#17181c"));
    let tail: Vec<_> = [(1.12f32, 0.95f32, 0.24f32, 0.90f32), (1.5, 0.95, 0.25, 0.90), (2.0, 0.92, 0.27, 0.87), (2.2, 0.87, 0.33, 0.83), (2.25, 0.82, 0.38, 0.79)].iter().map(|q| ring(q.0, q.1, q.2, q.3)).collect(); loft(m, &tail, k); cap(m, &tail[4], [0.0, 0.0, 1.0], hx("#23252b"));
    for x in [-1.0f32, 1.0] { let r: Vec<Vec<V3>> = [-0.62f32, 0.0, 0.6, 1.12].iter().map(|z| [(0.79f32, 0.24f32), (0.893, 0.32), (0.945, 0.50), (0.93, 0.66), (0.86, 0.862), (0.80, 0.87), (0.77, 0.84), (0.75, 0.36)].iter().map(|p| [p.0 * x, p.1, *z]).collect()).collect(); loft(m, &r, k); }
    bevel(m, -0.26, 0.86, -1.75, 0.26, 0.945, -1.0, 0.04, k); // scoop
    stamp(m, s, PAINT, 0.0);
    let s = m.d.len(); for x in [-0.17f32, 0.17] { for (z0, y0, z1, y1) in [(-2.17f32, 0.795f32, -1.95f32, 0.835f32), (-1.95, 0.835, -1.4, 0.87), (-1.4, 0.87, -0.9, 0.895), (-0.9, 0.895, -0.62, 0.91), (1.12, 0.936, 1.5, 0.936), (1.5, 0.936, 2.0, 0.906), (2.0, 0.906, 2.2, 0.866)] { m.quad([x - 0.1, y1, z1], [x + 0.1, y1, z1], [x + 0.1, y0, z0], [x - 0.1, y0, z0], hx("#f4f0e6")); } m.quad([x - 0.1, 0.951, -1.0], [x + 0.1, 0.951, -1.0], [x + 0.1, 0.951, -1.75], [x - 0.1, 0.951, -1.75], hx("#f4f0e6")); } stamp(m, s, PAINT, 0.0);
    // wheel arches, sills, cockpit
    let s = m.d.len(); for (x, z) in [(-1.0f32, -1.42f32), (1.0, -1.42), (-1.0, 1.42), (1.0, 1.42)] { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, 0.40, 0.40, 0.02, 26, hx("#060607"), true); xf(m, f, &t2(&at(x * 0.93, 0.36, z), &rz(-PI / 2.0 * x))); } m.b(-0.76, 0.3, -0.62, 0.76, 0.34, 1.12, hx("#101114")); m.quad([-0.76, 0.34, -0.61], [0.76, 0.34, -0.61], [0.76, 0.87, -0.61], [-0.76, 0.87, -0.61], hx("#17181c")); m.quad([0.76, 0.34, 1.11], [-0.76, 0.34, 1.11], [-0.76, 0.90, 1.11], [0.76, 0.90, 1.11], hx("#17181c")); bevel(m, -0.76, 0.70, -0.62, 0.76, 0.90, -0.36, 0.04, hx("#1b1c21")); stamp(m, s, PLAIN, 0.0);
    let s = m.d.len(); let seat = hx("#e2cfa8"); for x in [-0.38f32, 0.38] { bevel(m, x - 0.27, 0.36, -0.02, x + 0.27, 0.56, 0.5, 0.06, seat); let f = m.d.len(); bevel(m, -0.27, 0.0, -0.07, 0.27, 0.56, 0.08, 0.06, seat); bevel(m, -0.12, 0.56, -0.05, 0.12, 0.70, 0.05, 0.04, seat); xf(m, f, &t2(&at(x, 0.5, 0.52), &rx(0.2))); } bevel(m, -0.72, 0.36, 0.78, 0.72, 0.62, 1.08, 0.06, seat); bevel(m, -0.09, 0.34, -0.4, 0.09, 0.52, 0.5, 0.03, hx("#2b1a10")); stamp(m, s, GLOSS, 0.7);
    // steering wheel, gauges, windscreen frame, chrome
    let s = m.d.len(); let f = m.d.len(); torus(m, [0.0; 3], 0.17, 0.014, 2, 22, hx("#2b1a10")); for i in 0..3 { let a = i as f32 * TAU / 3.0; rod(m, [0.0; 3], [a.sin() * 0.16, a.cos() * -0.16, 0.0], 0.01, 5, hx("#c8ccd4")); } xf(m, f, &t2(&at(-0.38, 0.86, -0.22), &rx(-0.35))); stamp(m, s, GLOSS, 0.2);
    let s = m.d.len(); for (x, r) in [(-0.47f32, 0.055f32), (-0.31, 0.055), (0.0, 0.035), (0.1, 0.035)] { let f = m.d.len(); tube(m, 0.0, 0.0, 0.0, r, r, 0.006, 16, hx("#bfe8ff"), true); xf(m, f, &t2(&at(x, 0.80, -0.362), &rx(PI / 2.0))); } m.b(0.2, 0.755, -0.362, 0.5, 0.83, -0.355, hx("#4dff9a")); stamp(m, s, EMIT, 1.3);
    let s = m.d.len(); let c = hx("#dfe3ea"); rod(m, [-0.78, 0.87, -0.60], [-0.66, 1.26, -0.22], 0.02, 7, c); rod(m, [0.78, 0.87, -0.60], [0.66, 1.26, -0.22], 0.02, 7, c); rod(m, [-0.66, 1.26, -0.22], [0.66, 1.26, -0.22], 0.02, 7, c); bevel(m, -0.13, 1.14, -0.25, 0.13, 1.20, -0.22, 0.015, hx("#17181c"));
    bevel(m, -0.90, 0.40, -2.34, 0.90, 0.52, -2.20, 0.03, c); bevel(m, -0.88, 0.42, 2.22, 0.88, 0.54, 2.34, 0.03, c); for x in [-0.955f32, 0.935] { m.b(x, 0.60, -0.55, x + 0.02, 0.62, 1.95, c); m.b(x, 0.72, 0.62, x + 0.02, 0.745, 0.80, c); } for x in [-0.62f32, 0.62] { let f = m.d.len(); torus(m, [x, 0.62, -2.23], 0.125, 0.018, 2, 18, c); let _ = f; rod(m, [x * 0.7, 0.30, 2.1], [x * 0.7, 0.30, 2.42], 0.04, 10, c); } for i in 0..7 { m.b(-0.45, 0.55 + i as f32 * 0.024, -2.262, 0.45, 0.56 + i as f32 * 0.024, -2.245, c); } for x in [-0.98f32, 0.98] { rod(m, [x * 0.9, 0.90, -0.42], [x, 0.98, -0.42], 0.01, 5, c); m.sphere(x * 1.02, 1.0, -0.42, 0.07, 0.05, 0.03, 10, c); } stamp(m, s, METAL, 0.0);
    let s = m.d.len(); for x in [-0.55f32, 0.55] { m.b(x - 0.24, 0.62, 2.245, x + 0.24, 0.74, 2.262, hx("#ff2a1a")); } stamp(m, s, EMIT, 1.6);
}

// ================================================================ walls you bump into and things you can use
/// Everything solid. The door itself, and the car's place, are checked separately.
pub fn colliders() -> Vec<Collider> {
    let mut v = vec![]; let mut s = |x0: f32, z0: f32, x1: f32, z1: f32| v.push(Collider { x0, z0, x1, z1 });
    s(-14.0, -RD - 0.35, DOOR.0, -RD + 0.05); s(DOOR.1, -RD - 0.35, 14.0, -RD + 0.05); // the wall with the door in it
    s(-2.4, 2.2, 2.4, 3.4); s(-0.95, 0.5, 0.95, 1.5); s(-2.55, -2.85, 2.55, -2.1); s(-2.95, 2.8, -2.55, 3.2); s(2.45, 2.7, 3.05, 3.3); s(-4.0, -0.2, -3.0, 0.8); s(3.0, -0.2, 4.0, 0.8);
    s(7.1, -2.72, 8.1, 2.72); s(9.44, -2.75, 10.0, 2.75); s(-10.0, -1.6, -9.42, 1.6); s(-10.0, -8.0, -5.25, -7.3); s(-7.98, -5.98, -6.4, -5.22); s(5.05, -8.0, 9.8, -7.3); s(-10.0, -6.1, -9.15, -2.0);
    s(POOL.0 - 1.5, POOL.1 - 0.86, POOL.0 + 1.5, POOL.1 + 0.86); s(-9.6, 7.4, -8.4, 8.0); s(-2.6, 6.6, 2.6, 8.0); s(3.15, 7.1, 6.25, 8.0); s(9.45, 3.0, 10.0, 4.6); s(9.15, 6.15, 10.0, 7.25);
    s(FIRE[0] - 0.7, FIRE[2] - 0.7, FIRE[0] + 0.7, FIRE[2] + 0.7); for (x, z, _) in chairs() { s(x - 0.38, z - 0.38, x + 0.38, z + 0.38); } s(SCOPE[0] - 0.35, SCOPE[2] - 0.35, SCOPE[0] + 0.35, SCOPE[2] + 0.35); s(ROCKETS[0] - 0.5, ROCKETS[2] - 0.35, ROCKETS[0] + 0.5, ROCKETS[2] + 0.35); s(6.1, -9.8, 7.45, -9.1); s(-9.4, -15.8, -9.2, -15.6); s(-4.7, -15.8, -4.5, -15.6); s(5.8, -18.6, 6.2, -18.2); s(-7.05, -20.15, -6.75, -19.85);
    s(-40.0, -18.9, -10.5, -RD); s(10.8, -18.9, 40.0, -RD); // next door
    v
}
fn it(kind: Kind, act: &'static str, label: &str, verb: &'static str, p: V3, r: f32) -> Interact { Interact { kind, id: "", act, label: label.into(), verb, x: p[0], y: p[1], z: p[2], r, seat: None, bb: None } }
pub fn interactables() -> Vec<Interact> {
    let mut v = vec![]; let q = AQ;
    for x in [-1.36f32, 0.0, 1.36] { v.push(Interact { seat: Some(Seat { x, z: 2.65, yaw: 0.0, low: false }), ..it(Kind::Seat, "", "Couch", "Sit down", [x, 0.7, 2.6], 0.5) }); }
    for (x, yaw) in [(-3.5f32, -0.9f32), (3.5, 0.9)] { v.push(Interact { seat: Some(Seat { x, z: 0.35, yaw, low: true }), ..it(Kind::Seat, "", "Beanbag", "Sink in", [x, 0.4, 0.3], 0.55) }); }
    for (x, z, a) in chairs() { v.push(Interact { seat: Some(Seat { x, z, yaw: -a, low: true }), ..it(Kind::Seat, "fire", "Fireside chair", "Sit down", [x, 0.6, z], 0.5) }); }
    v.push(it(Kind::Tv, "", "TV", "Change channel", [0.0, 1.4, -2.4], 0.9)); v.push(it(Kind::Juke, "", "Jukebox", "Change station", [-9.0, 1.1, 7.45], 0.65));
    for (act, label, verb, x, z, r) in [("feed", "in the aquarium bar", "Feed the fish", q.x0 - 0.02, -1.0, 0.45), ("tap", "of the aquarium bar", "Tap the glass", q.x0 - 0.02, 1.0, 0.45), ("feed", "in the aquarium bar", "Feed the fish", q.x1 + 0.02, 0.0, 0.6)] { v.push(it(Kind::Tank, act, label, verb, [x, 0.55, z], r)); }
    for (i, l) in ["HIGH OFFICE arcade", "MOTORCADE", "GAVEL BREAK"].into_iter().enumerate() { v.push(it(Kind::Act, ["fight", "road", "bricks"][i], l, if i == 0 { "Back to the fights:" } else { "Play" }, [CABS[i], 1.3, 7.4], 0.48)); }
    for (act, label, verb, p, r) in [
        ("pool", "pool", "Play", [POOL.0, 0.85, POOL.1], 1.15), ("darts", "darts", "Play", [DART[0], DART[1], 7.8], 0.55), ("bag", "the punching bag", "Fight", [BAG[0], 1.75, BAG[2]], 0.5),
        ("beat", "the beat machine", "Use", [0.0, 1.0, 6.9], 0.75), ("lights", "the lights", "Change", [-4.45, 1.42, -7.95], 0.28), ("door", "the garage door", "Open or close", [-3.98, 1.42, -7.95], 0.22),
        ("car", "the car", "Get in", [CAR.0, 0.8, CAR.1], 1.35), ("rc", "the monster truck", "Drive", [-8.2, 0.2, -2.2], 0.45), ("hoops", "hoops", "Shoot", [HOOP[0], 1.0, -12.7], 0.9), ("rockets", "a firework", "Light", [ROCKETS[0], 0.6, ROCKETS[2]], 0.6),
        ("scope", "the telescope", "Look through", [SCOPE[0], 1.3, SCOPE[2]], 0.5), ("mallow", "a marshmallow", "Toast", [FIRE[0], 0.5, FIRE[2]], 0.7), ("board", "the to-do list", "Read", [-9.9, 1.75, 4.35], 0.75), ("trophies", "the trophy cabinet", "Admire", [9.6, 1.3, 3.8], 0.7), ("dog", "Veto", "Pet", [4.55, 0.3, -1.25], 0.42), ("toy", "the ball", "Pick up", [3.95, 0.05, -1.55], 0.28), ("dance", "the dance floor", "Bust a move on", [0.0, 0.05, 5.0], 0.9),
    ] { v.push(it(Kind::Act, act, label, verb, p, r)); }
    v
}
/// Where the golden lighters are hidden.
pub const LIGHTERS: [V3; 10] = [[-9.55, 0.60, 1.2], [2.0, 0.0, -2.95], [9.35, 1.0, -2.5], [-9.35, 0.93, -5.2], [-6.05, 1.85, -7.6], [6.9, 0.0, -9.0], [-2.4, 0.0, 3.62], [8.7, 0.155, -7.4], [-9.0, 0.0, -15.2], [7.75, 2.0, 7.4]];
/// A place on the floor for a flat shadow blob.
pub fn blob(m: &mut MB, x: f32, y: f32, z: f32, r: f32, k: f32) { let n = 14; for i in 0..n { let (a, e) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU); let s = m.d.len(); for (p, al) in [([x, y, z], k), ([x + a.sin() * r, y, z + a.cos() * r], 0.0), ([x + e.sin() * r, y, z + e.cos() * r], 0.0)] { m.v(p, UP, [0.0, 0.0, 0.0, al], 0.0, 0.0); } stamp(m, s, PLAIN, 0.0); } }
/// Move, turn (about y) and lean a part.
pub fn pose(p: V3, yaw: f32, pitch: f32, roll: f32) -> M4 { t2(&at(p[0], p[1], p[2]), &t2(&ry(yaw), &t2(&rx(pitch), &rz(roll)))) }
