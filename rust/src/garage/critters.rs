// HIGH OFFICE — THE GARAGE: everything alive, or that you think is alive (port of js/garage/critters.js).
// The aquarium bar's fish, kelp, bubbles and food flakes, plus the hallucinations trips produce: fish escaping
// the tank on strong psychedelics, DMT "entities", the shadow figure at the edge of vision on stimulant
// psychosis, and the absinthe green fairy (a famous myth, played as a joke). Produces camera-facing sprites.
use std::f32::consts::TAU;

use super::engine::tex_params;
use super::trips::Chans;
use super::world::AqBox;
use crate::gfx::{hsl, lin, rad, rnd, Ctx, Img};

const OL: &str = "#12151c";
fn clamp(v: f32, a: f32, b: f32) -> f32 { if v < a { a } else if v > b { b } else { v } }
fn rand(a: f32, b: f32) -> f32 { a + rnd() * (b - a) }

// ---------------------------------------------------------------- sprite art (drawn facing right)
fn fish_art(q: &mut Ctx, w: f32, h: f32, k: &str) {
    let (cx, cy) = (w * 0.46, h / 2.0);
    q.line_join("round"); q.line_width(3.0); q.stroke_style(OL);
    let body = |q: &mut Ctx, rx: f32, ry: f32, col: &str| { q.fill_style(col); q.begin_path(); q.ellipse(cx, cy, rx, ry, 0.0, 0.0, TAU, false); q.fill(); q.stroke(); };
    let tail = |q: &mut Ctx, col: &str, s: f32| {
        q.fill_style(col); q.begin_path(); q.move_to(cx - w * 0.28, cy); q.line_to(cx - w * 0.46, cy - h * 0.3 * s); q.line_to(cx - w * 0.42, cy); q.line_to(cx - w * 0.46, cy + h * 0.3 * s); q.close_path(); q.fill(); q.stroke();
    };
    let eye = |q: &mut Ctx, x: f32| {
        q.fill_style("#fff"); q.begin_path(); q.arc(x, cy - h * 0.06, h * 0.09, 0.0, TAU); q.fill(); q.stroke();
        q.fill_style("#111"); q.begin_path(); q.arc(x + 2.0, cy - h * 0.06, h * 0.045, 0.0, TAU); q.fill();
    };
    match k {
        "clown" => {
            tail(q, "#ff7a1a", 1.0); body(q, w * 0.3, h * 0.28, "#ff7a1a");
            q.save(); q.begin_path(); q.ellipse(cx, cy, w * 0.3, h * 0.28, 0.0, 0.0, TAU, false); q.clip();
            q.fill_style("#fff"); for o in [-0.12, 0.06, 0.22] { q.fill_rect(cx + w * o - 6.0, 0.0, 12.0, h); } q.restore();
            q.begin_path(); q.ellipse(cx, cy, w * 0.3, h * 0.28, 0.0, 0.0, TAU, false); q.stroke(); eye(q, cx + w * 0.17);
        }
        "tang" => {
            tail(q, "#ffd21f", 1.0); body(q, w * 0.32, h * 0.3, "#2a62ff");
            q.stroke_style("#0a1a50"); q.line_width(5.0); q.begin_path(); q.move_to(cx - w * 0.2, cy - h * 0.15); q.quad_to(cx, cy - h * 0.3, cx + w * 0.12, cy - h * 0.1); q.stroke();
            q.stroke_style(OL); q.line_width(3.0); eye(q, cx + w * 0.18);
        }
        "yellow" => {
            tail(q, "#ffe23a", 1.0); q.fill_style("#ffe23a"); q.begin_path(); q.move_to(cx - w * 0.28, cy); q.quad_to(cx - w * 0.05, cy - h * 0.48, cx + w * 0.3, cy);
            q.quad_to(cx - w * 0.05, cy + h * 0.48, cx - w * 0.28, cy); q.fill(); q.stroke(); eye(q, cx + w * 0.14);
        }
        "angel" => {
            q.fill_style("#f2f2f2"); q.begin_path(); q.move_to(cx - w * 0.05, cy - h * 0.48); q.line_to(cx + w * 0.26, cy); q.line_to(cx - w * 0.05, cy + h * 0.48); q.line_to(cx - w * 0.3, cy); q.close_path(); q.fill(); q.stroke();
            q.fill_style("#222"); for o in [-0.15, 0.02] { q.fill_rect(cx + w * o, cy - h * 0.38, 7.0, h * 0.76); } eye(q, cx + w * 0.14);
        }
        "tetra" => {
            tail(q, "#9fb7c9", 0.8); body(q, w * 0.34, h * 0.18, "#c9dbe6");
            q.fill_style("#21e4ff"); q.fill_rect(cx - w * 0.25, cy - h * 0.08, w * 0.5, h * 0.07); q.fill_style("#ff2a4a"); q.fill_rect(cx - w * 0.25, cy, w * 0.3, h * 0.1); eye(q, cx + w * 0.2);
        }
        "puffer" => {
            tail(q, "#e8c34a", 0.7); body(q, w * 0.3, h * 0.36, "#ffd966");
            q.fill_style("#8a6a1a"); for i in 0..9 { q.begin_path(); q.arc(cx - w * 0.18 + (i % 3) as f32 * w * 0.12, cy - h * 0.2 + (i / 3) as f32 * h * 0.14, 3.0, 0.0, TAU); q.fill(); }
            eye(q, cx + w * 0.16); q.begin_path(); q.arc(cx + w * 0.27, cy + h * 0.06, 4.0, 0.0, TAU); q.stroke();
        }
        "gold" => {
            tail(q, "#ff9a2a", 1.3); body(q, w * 0.28, h * 0.27, "#ff8f1f"); q.fill_style("rgba(255,255,255,0.4)"); q.begin_path(); q.ellipse(cx, cy - h * 0.1, w * 0.18, h * 0.08, 0.0, 0.0, TAU, false); q.fill(); eye(q, cx + w * 0.16);
        }
        _ => { // betta
            q.fill_style("#a23cff"); q.begin_path(); q.move_to(cx - w * 0.1, cy); q.bezier_to(cx - w * 0.5, cy - h * 0.6, cx - w * 0.55, cy + h * 0.6, cx - w * 0.1, cy); q.fill(); q.stroke();
            body(q, w * 0.24, h * 0.18, "#6a1fd1"); eye(q, cx + w * 0.14);
        }
    }
}
const FISH: [&str; 8] = ["clown", "tang", "yellow", "angel", "tetra", "puffer", "gold", "betta"];

fn kelp_art(q: &mut Ctx, w: f32, h: f32) {
    q.fill_style("#2f9e4a"); q.stroke_style("#185c2a"); q.line_width(3.0);
    q.begin_path(); q.move_to(w / 2.0 - 5.0, h);
    let mut y = h; while y > 10.0 { q.line_to(w / 2.0 - 6.0 + (y * 0.06).sin() * 10.0, y); y -= 14.0; }
    q.line_to(w / 2.0 + 2.0, 6.0);
    let mut y = 10.0; while y < h { q.line_to(w / 2.0 + 6.0 + (y * 0.06).sin() * 10.0, y); y += 14.0; }
    q.close_path(); q.fill(); q.stroke();
    q.fill_style("#45c46a");
    let mut y = 30.0; while y < h { let odd = (y as i32) % 68 != 0; q.begin_path(); q.ellipse(w / 2.0 + if odd { 14.0 } else { -14.0 } + (y * 0.06).sin() * 10.0, y, 12.0, 6.0, if odd { 0.5 } else { -0.5 }, 0.0, TAU, false); q.fill(); y += 34.0; }
}
fn bubble_art(q: &mut Ctx, w: f32) {
    q.stroke_style("rgba(220,250,255,0.95)"); q.line_width(3.0); q.fill_style("rgba(200,240,255,0.35)"); q.begin_path(); q.arc(w / 2.0, w / 2.0, w / 2.0 - 3.0, 0.0, TAU); q.fill(); q.stroke();
    q.fill_style("#fff"); q.begin_path(); q.arc(w * 0.36, w * 0.34, w * 0.1, 0.0, TAU); q.fill();
}
fn flake_art(q: &mut Ctx, w: f32) { q.fill_style("#ff8a3d"); q.begin_path(); q.move_to(4.0, 8.0); q.line_to(w - 6.0, 3.0); q.line_to(w - 3.0, w - 8.0); q.line_to(8.0, w - 4.0); q.close_path(); q.fill(); }
/// DMT "entities" (people often describe jester-like, self-transforming geometric beings): playful patterned figures
fn elf_art(q: &mut Ctx, w: f32, h: f32, hue: f32) {
    let cx = w / 2.0;
    q.line_width(3.0); q.stroke_style("rgba(255,255,255,0.9)");
    let col = |o: f32, l: f32| hsl((hue + o) % 360.0, 100.0, l);
    q.fill_style(col(0.0, 60.0)); q.begin_path(); q.move_to(cx, h * 0.3); q.line_to(cx + w * 0.32, h * 0.95); q.line_to(cx - w * 0.32, h * 0.95); q.close_path(); q.fill(); q.stroke();
    for i in 0..5 { q.fill_style(col(60.0 + i as f32 * 40.0, 60.0)); q.begin_path(); q.arc(cx, h * 0.42 + i as f32 * h * 0.1, 6.0 + i as f32 * 2.0, 0.0, TAU); q.fill(); }
    q.fill_style(col(180.0, 75.0)); q.begin_path(); q.arc(cx, h * 0.24, w * 0.16, 0.0, TAU); q.fill(); q.stroke();
    for (i, s) in [-1.0f32, 0.0, 1.0].iter().enumerate() {
        let s = *s;
        q.fill_style(col(90.0 + i as f32 * 90.0, 60.0)); q.begin_path(); q.move_to(cx + s * w * 0.06, h * 0.12);
        q.quad_to(cx + s * w * 0.4, h * 0.02, cx + s * w * 0.42, if s != 0.0 { h * 0.12 } else { -h * 0.02 }); q.line_to(cx + s * w * 0.02, h * 0.16); q.fill(); q.stroke();
    }
    q.fill_style("#111"); for s in [-1.0f32, 1.0] { q.begin_path(); q.arc(cx + s * w * 0.06, h * 0.23, 4.0, 0.0, TAU); q.fill(); }
    q.stroke_style("#111"); q.line_width(2.0); q.begin_path(); q.arc(cx, h * 0.26, w * 0.07, 0.2, std::f32::consts::PI - 0.2); q.stroke();
}
fn shadow_art(q: &mut Ctx, w: f32, h: f32) {
    q.fill_style(lin(0.0, 0.0, 0.0, h).stop(0.0, "rgba(5,5,8,0.95)").stop(1.0, "rgba(5,5,8,0.6)"));
    q.begin_path(); q.arc(w / 2.0, h * 0.12, w * 0.16, 0.0, TAU); q.fill();
    q.begin_path(); q.move_to(w * 0.3, h * 0.22); q.line_to(w * 0.7, h * 0.22); q.line_to(w * 0.8, h * 0.62); q.line_to(w * 0.68, h); q.line_to(w * 0.32, h); q.line_to(w * 0.2, h * 0.62); q.close_path(); q.fill();
}
fn fairy_art(q: &mut Ctx, w: f32) {
    let c = w / 2.0;
    q.fill_style(rad(c, c, 2.0, c, c, c).stop(0.0, "rgba(230,255,200,1)").stop(0.35, "rgba(120,255,90,0.75)").stop(1.0, "rgba(60,255,40,0)"));
    q.fill_rect(0.0, 0.0, w, w);
    q.fill_style("rgba(190,255,170,0.85)"); q.begin_path(); q.ellipse(c - 14.0, c - 8.0, 16.0, 8.0, -0.6, 0.0, TAU, false); q.ellipse(c + 14.0, c - 8.0, 16.0, 8.0, 0.6, 0.0, TAU, false); q.fill();
    q.fill_style("#f4ffe8"); q.begin_path(); q.arc(c, c - 10.0, 5.0, 0.0, TAU); q.fill(); q.fill_rect(c - 2.0, c - 6.0, 4.0, 16.0);
}

// ---------------------------------------------------------------- state
struct Orbit { r: f32, y: f32, w: f32, a: f32 }
struct Fish { k: usize, x: f32, y: f32, z: f32, vx: f32, vy: f32, vz: f32, tx: f32, ty: f32, tz: f32, retarget: f32, sz: f32, sp: f32, ph: f32, orbit: Orbit }
struct Kelp { x: f32, z: f32, h: f32, ph: f32 }
struct Bubble { x: f32, y: f32, z: f32, s: f32, ph: f32 }
struct Flake { x: f32, y: f32, z: f32, vy: f32, life: f32, eaten: bool }
struct Elf { a: f32, k: usize, ph: f32 }
struct Shadow { x: f32, z: f32, a: f32, gone: bool }
pub struct Sprite { pub tex: glow::Texture, pub x: f32, pub y: f32, pub z: f32, pub w: f32, pub h: f32, pub flip: bool, pub tint: [f32; 4], pub emis: bool }
/// What the critters need to know about you.
pub struct Eye { pub t: f32, pub eye: [f32; 3], pub fwd: [f32; 3], pub yaw: f32 }

#[derive(Default)]
struct Said { esc: bool, elf: bool, sh: bool }

pub struct Critters {
    b: AqBox, imgs: Vec<Img>,
    fish_tex: Vec<glow::Texture>, kelp_t: glow::Texture, bubble_t: glow::Texture, flake_t: glow::Texture, elf_t: Vec<glow::Texture>, shadow_t: glow::Texture, fairy_t: glow::Texture,
    fish: Vec<Fish>, kelp: Vec<Kelp>, bubbles: Vec<Bubble>, flakes: Vec<Flake>, elves: Vec<Elf>,
    pub escape: f32, tap_t: f32, puff_t: f32, shadow: Option<Shadow>, shadow_cool: f32, fairy_a: f32, elf_a: f32, said: Said,
}

impl Critters {
    pub fn new(c: &mut Ctx, gl: &glow::Context, b: AqBox) -> Critters {
        let mut imgs = vec![];
        let mut mk = |c: &mut Ctx, w: u32, h: u32, f: &dyn Fn(&mut Ctx, f32, f32)| -> Img {
            let img = c.create_image(w, h); c.begin_offscreen(img, true); f(c, w as f32, h as f32); c.end_offscreen(); imgs.push(img); img
        };
        let fish_i: Vec<Img> = FISH.iter().map(|k| mk(c, 128, 64, &|c, w, h| fish_art(c, w, h, k))).collect();
        let kelp_i = mk(c, 64, 256, &kelp_art);
        let bubble_i = mk(c, 32, 32, &|c, w, _| bubble_art(c, w));
        let flake_i = mk(c, 16, 16, &|c, w, _| flake_art(c, w));
        let elf_i: Vec<Img> = [0.0f32, 120.0, 240.0].iter().map(|hu| mk(c, 128, 192, &|c, w, h| elf_art(c, w, h, *hu))).collect();
        let shadow_i = mk(c, 64, 160, &shadow_art);
        let fairy_i = mk(c, 64, 64, &|c, w, _| fairy_art(c, w));
        c.flush();
        let t = |c: &Ctx, i: Img| { let x = c.native_tex(i).expect("tex"); tex_params(gl, x, false, true); x };
        let kinds = ["clown", "clown", "tang", "yellow", "angel", "tetra", "tetra", "tetra", "puffer", "gold", "betta", "tang"];
        let fish = kinds.iter().enumerate().map(|(i, k)| {
            let sz = if *k == "tetra" { 0.1 } else if *k == "angel" { 0.17 } else { 0.15 };
            Fish { k: FISH.iter().position(|f| f == k).unwrap(), x: rand(b.x0 + 0.1, b.x1 - 0.1), y: rand(b.y0 + 0.2, b.y1 - 0.12), z: rand(b.z0 + 0.2, b.z1 - 0.2),
                vx: 0.0, vy: 0.0, vz: 0.0, tx: 0.0, ty: 0.0, tz: 0.0, retarget: 0.0, sz, sp: if *k == "tetra" { 0.32 } else { 0.2 + rnd() * 0.1 }, ph: rnd() * TAU,
                orbit: Orbit { r: rand(1.1, 2.8), y: rand(0.8, 2.5), w: rand(0.25, 0.6) * if i % 2 == 1 { 1.0 } else { -1.0 }, a: rnd() * TAU } }
        }).collect();
        let kelp = (0..11).map(|i| Kelp { x: if i % 2 == 1 { b.x0 + 0.14 } else { b.x1 - 0.14 }, z: b.z0 + 0.25 + i as f32 * ((b.z1 - b.z0 - 0.5) / 10.0), h: rand(0.45, 0.75), ph: rnd() * TAU }).collect();
        let elves = (0..6).map(|i| Elf { a: i as f32 / 6.0 * TAU, k: i % 3, ph: rnd() * TAU }).collect();
        Critters {
            b, fish_tex: fish_i.iter().map(|i| t(c, *i)).collect(), kelp_t: t(c, kelp_i), bubble_t: t(c, bubble_i), flake_t: t(c, flake_i),
            elf_t: elf_i.iter().map(|i| t(c, *i)).collect(), shadow_t: t(c, shadow_i), fairy_t: t(c, fairy_i), imgs,
            fish, kelp, bubbles: vec![], flakes: vec![], elves, escape: 0.0, tap_t: 0.0, puff_t: 0.0, shadow: None, shadow_cool: 3.0, fairy_a: 0.0, elf_a: 0.0, said: Said::default(),
        }
    }
    pub fn free(&self, c: &mut Ctx) { for i in &self.imgs { c.delete_image(*i); } }

    pub fn feed(&mut self) -> &'static str {
        let b = self.b;
        for _ in 0..14 {
            let side = if rnd() < 0.5 { -1.0 } else { 1.0 };
            self.flakes.push(Flake { x: rand(b.x0 + 0.1, b.x1 - 0.1), y: b.y1 - 0.04, z: rand(-0.8, 0.8) + side * rand(0.0, 1.2), vy: -rand(0.03, 0.07), life: 25.0, eaten: false });
        }
        if self.escape > 0.5 { "You sprinkle flakes into the tank. The fish are all out here with you, so... nobody eats." } else { "You sprinkle in some flakes. Feeding frenzy!" }
    }
    pub fn tap(&mut self) -> &'static str {
        self.tap_t = 2.5; self.puff_t = 5.0;
        let l = ["The fish scatter. The pufferfish puffs up and stares at you.", "Tap tap. The pufferfish is now a ball and it is judging you.", "Everyone darts behind the castle. Rude."];
        l[((rnd() * 3.0) as usize).min(2)]
    }

    pub fn update(&mut self, dt: f32, ch: &Chans, e: &Eye) -> Vec<(&'static str, &'static str)> {
        let g = |k: &str| ch.g(k);
        let t = e.t; let b = self.b;
        let mut msgs = vec![];
        // how far "out of the tank" the fish are: strong psychedelics only (and they swim back as it wears off)
        let psy = g("warp") + g("geoL") + g("geoO") + g("kal") * 1.5;
        let want = if psy > 1.15 { 1.0 } else { 0.0 };
        self.escape += clamp(want - self.escape, -dt * 0.25, dt * 0.35);
        if self.escape > 0.6 && !self.said.esc { self.said.esc = true; msgs.push(("The fish have left the aquarium and are swimming through the garage. You decide this is fine.", "#7fe3ff")); }
        if self.escape < 0.05 && self.said.esc { self.said.esc = false; }
        self.tap_t = (self.tap_t - dt).max(0.0); self.puff_t = (self.puff_t - dt).max(0.0);
        // food flakes sink
        for f in &mut self.flakes { f.y = (b.y0 + 0.08).max(f.y + f.vy * dt); f.life -= dt; }
        self.flakes.retain(|f| f.life > 0.0 && !f.eaten);
        // fish: wander inside the glass, chase flakes, flee a tap
        let (escape, tap_t) = (self.escape, self.tap_t);
        for f in &mut self.fish {
            f.retarget -= dt;
            let mut food: Option<usize> = None; let mut best = 9.0f32;
            if !self.flakes.is_empty() && escape < 0.3 {
                for (i, fl) in self.flakes.iter().enumerate() { let d = ((fl.x - f.x).powi(2) + (fl.y - f.y).powi(2) + (fl.z - f.z).powi(2)).sqrt(); if d < best { best = d; food = Some(i); } }
            }
            if let Some(i) = food { let fl = &mut self.flakes[i]; f.tx = fl.x; f.ty = fl.y; f.tz = fl.z; if best < 0.05 { fl.eaten = true; } }
            else if tap_t > 0.0 { f.tx = b.x1 - 0.1; f.ty = b.y0 + 0.15; f.tz = f.z + if f.z >= 0.0 { 0.3 } else { -0.3 }; }
            else if f.retarget <= 0.0 { f.retarget = rand(2.0, 6.0); f.tx = rand(b.x0 + 0.1, b.x1 - 0.1); f.ty = rand(b.y0 + 0.15, b.y1 - 0.1); f.tz = rand(b.z0 + 0.15, b.z1 - 0.15); }
            let sp = f.sp * if food.is_some() { 2.2 } else if tap_t > 0.0 { 3.0 } else { 1.0 };
            let (dx, dy, dz) = (f.tx - f.x, f.ty - f.y, f.tz - f.z); let d = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-6);
            let k = 1.0 - (-dt * 2.5).exp();
            f.vx += (dx / d * sp - f.vx) * k; f.vy += (dy / d * sp * 0.4 - f.vy) * k; f.vz += (dz / d * sp - f.vz) * k;
            f.x = clamp(f.x + f.vx * dt, b.x0 + 0.06, b.x1 - 0.06); f.y = clamp(f.y + f.vy * dt, b.y0 + 0.12, b.y1 - 0.06); f.z = clamp(f.z + f.vz * dt, b.z0 + 0.08, b.z1 - 0.08);
            f.orbit.a += f.orbit.w * dt;
        }
        // bubbles from the air stone
        if rnd() < dt * 9.0 { self.bubbles.push(Bubble { x: 6.28 + rand(-0.02, 0.02), y: b.y0 + 0.1, z: 2.0 + rand(-0.02, 0.02), s: rand(0.012, 0.03), ph: rnd() * TAU }); }
        for bb in &mut self.bubbles { bb.y += dt * (0.25 + bb.s * 4.0); bb.x += (t * 6.0 + bb.ph).sin() * dt * 0.03; }
        self.bubbles.retain(|bb| bb.y <= b.y1 - 0.03);
        // DMT / breakthrough entities circle you
        let elf_t = clamp((g("kal") - 0.55) * 2.2 + g("breakthrough") * 2.0, 0.0, 1.0);
        self.elf_a += (elf_t - self.elf_a) * (dt * 1.5).min(1.0);
        if self.elf_a > 0.5 && !self.said.elf { self.said.elf = true; msgs.push(("Little self-transforming beings are dancing around you. They seem thrilled you made it.", "#e0b3ff")); }
        if self.elf_a < 0.05 { self.said.elf = false; }
        for el in &mut self.elves { el.a += dt * 0.6; }
        // the shadow figure: only ever at the edge of your vision, gone the moment you look at it
        let sh_t = g("shadow");
        if sh_t > 0.4 {
            match &mut self.shadow {
                None => {
                    self.shadow_cool -= dt;
                    if self.shadow_cool <= 0.0 {
                        let side = if rnd() < 0.5 { -1.0 } else { 1.0 };
                        let a = e.fwd[0].atan2(-e.fwd[2]) + side * rand(1.2, 1.55); let r = rand(2.6, 4.0);
                        self.shadow = Some(Shadow { x: e.eye[0] + a.sin() * r, z: e.eye[2] - a.cos() * r, a: 0.0, gone: false });
                    }
                }
                Some(s) => {
                    let (dx, dz) = (s.x - e.eye[0], s.z - e.eye[2]); let d = (dx * dx + dz * dz).sqrt().max(1e-6);
                    let fl = (e.fwd[0] * e.fwd[0] + e.fwd[2] * e.fwd[2]).sqrt().max(1e-6);
                    let look = (dx * e.fwd[0] + dz * e.fwd[2]) / d / fl;
                    if look > 0.82 && !s.gone { s.gone = true; if !self.said.sh { self.said.sh = true; msgs.push(("...nobody there. There was definitely somebody there.", "#ff8a8a")); } }
                    s.a = clamp(s.a + if s.gone { -dt * 4.0 } else { dt * 0.8 }, 0.0, 0.85);
                    if s.gone && s.a <= 0.0 { self.shadow = None; self.shadow_cool = rand(4.0, 9.0); }
                }
            }
        } else if let Some(s) = &mut self.shadow { s.a -= dt; if s.a <= 0.0 { self.shadow = None; } }
        // the absinthe "green fairy"
        self.fairy_a += (clamp(g("fairy"), 0.0, 1.0) - self.fairy_a) * (dt * 2.0).min(1.0);
        msgs
    }

    /// camera-facing sprites: {tex, x, y (centre), z, w, h, flip, tint, emis}
    pub fn sprites(&self, e: &Eye) -> Vec<Sprite> {
        let mut out = vec![];
        let right = [e.yaw.cos(), e.yaw.sin()]; let t = e.t; let b = self.b;
        let sp = |tex, x, y, z, w, h, tint: [f32; 4], emis: bool| Sprite { tex, x, y, z, w, h, flip: false, tint, emis };
        for k in &self.kelp { out.push(sp(self.kelp_t, k.x + (t * 0.8 + k.ph).sin() * 0.02, b.y0 + 0.07 + k.h / 2.0, k.z, k.h * 0.25, k.h, [0.8, 1.0, 0.9, 1.0], false)); }
        for bb in &self.bubbles { out.push(sp(self.bubble_t, bb.x, bb.y, bb.z, bb.s, bb.s, [1.0; 4], true)); }
        for f in &self.flakes { out.push(sp(self.flake_t, f.x, f.y, f.z, 0.025, 0.025, [1.0; 4], true)); }
        let es = self.escape; let e3 = es * es * (3.0 - 2.0 * es);
        for f in &self.fish {
            let ox = e.eye[0] + f.orbit.a.cos() * f.orbit.r; let oz = e.eye[2] + f.orbit.a.sin() * f.orbit.r; let oy = f.orbit.y + (t * 0.9 + f.ph).sin() * 0.15;
            let (x, y, z) = (f.x + (ox - f.x) * e3, f.y + (oy - f.y) * e3, f.z + (oz - f.z) * e3);
            let vx = f.vx * (1.0 - e3) + (-f.orbit.a.sin() * f.orbit.w) * e3; let vz = f.vz * (1.0 - e3) + (f.orbit.a.cos() * f.orbit.w) * e3;
            let puff = if FISH[f.k] == "puffer" && self.puff_t > 0.0 { 1.0 + 0.7 * self.puff_t.min(1.0) } else { 1.0 };
            let s = f.sz * (1.0 + e3 * 2.2) * puff; let wig = 1.0 + (t * 9.0 + f.ph).sin() * 0.04;
            out.push(Sprite { tex: self.fish_tex[f.k], x, y, z, w: s * 2.0 * wig, h: s * if FISH[f.k] == "angel" { 1.3 } else { 1.0 } * if puff > 1.0 { 1.5 } else { 1.0 },
                flip: (vx * right[0] + vz * right[1]) < 0.0, emis: e3 > 0.3, tint: if e3 > 0.3 { [1.1, 1.1, 1.1, 1.0] } else { [0.85, 0.95, 1.05, 1.0] } });
        }
        if self.elf_a > 0.02 {
            for el in &self.elves {
                let r = 1.7 + (t * 1.3 + el.ph).sin() * 0.3; let a = el.a;
                out.push(sp(self.elf_t[el.k], e.eye[0] + a.cos() * r, 1.2 + (t * 2.2 + el.ph).sin() * 0.25, e.eye[2] + a.sin() * r, 0.55 * self.elf_a, 0.82 * self.elf_a, [1.0; 4], true));
            }
        }
        if let Some(s) = &self.shadow { if s.a > 0.3 { out.push(sp(self.shadow_t, s.x, 0.95, s.z, 0.75, 1.9, [0.03, 0.03, 0.04, 1.0], false)); } }
        if self.fairy_a > 0.03 {
            let a = t * 0.9; let fx = e.eye[0] + e.fwd[0] * 1.3 + a.cos() * 0.6; let fz = e.eye[2] + e.fwd[2] * 1.3 + (a * 2.0).sin() * 0.4;
            out.push(sp(self.fairy_t, fx, e.eye[1] + (t * 2.6).sin() * 0.18, fz, 0.32 * self.fairy_a, 0.32 * self.fairy_a, [1.0; 4], true));
        }
        out
    }
}
