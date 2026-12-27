// HIGH OFFICE — THE CAVE: a multi-level parking garage turned into the G20's luxury man cave, plus the six
// extra maps (port of js/stage.js + js/maps.js). Static layers are pre-rendered to off-screen images once;
// only the small animated bits (neon flicker, TVs, arcades, haze, dust, spectators) are drawn per frame.
use std::f32::consts::PI;

use crate::game::Game;
use crate::gfx::*;
use crate::roster::{self, draw_fighter, DrawOpts};

const W: f32 = 1280.0;
const H: f32 = 720.0;
const M: f32 = 40.0;
const P_FAR: f32 = 0.2;
const P_MID: f32 = 0.5;
const P_CEIL: f32 = 0.75;
const P_FRONT: f32 = 1.3;
const CAM_MAX: f32 = 720.0;
const FLOOR_Y: f32 = 600.0;
const DECK_Y: f32 = 298.0;
const DECK_B: f32 = 344.0;
const BACK_Y: f32 = 480.0;
const HZ: f32 = 360.0;

const FAR_W: f32 = W + 144.0 + 2.0 * M;
const FAR_H: f32 = 360.0;
const MID_W: f32 = W + 360.0 + 2.0 * M;
const MIDB_H: f32 = 330.0;
const MIDF_H: f32 = 490.0;
const CEIL_W: f32 = W + 540.0 + 2.0 * M;
const CEIL_H: f32 = 500.0;

// ---------------------------------------------------------------- small helpers
struct Rng(u32);
impl Rng {
    fn new(seed: u32) -> Rng { Rng(if seed == 0 { 1 } else { seed }) }
    fn f(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); (self.0 as f64 / 4294967296.0) as f32 }
}
fn hash(n: f32) -> f32 { let s = ((n as f64) * 127.1 + 311.7).sin() * 43758.5453; (s - s.floor()) as f32 }
fn rgb_of(hex: &str) -> (f32, f32, f32) { let c = css(hex); (c.r * 255.0, c.g * 255.0, c.b * 255.0) }
fn hex_a(hex: &str, a: f32) -> femtovg::Color { with_alpha(css(hex), a) }
fn shade(hex: &str, f: f32) -> femtovg::Color { let (r, g, b) = rgb_of(hex); rgba((r * f).min(255.0).round(), (g * f).min(255.0).round(), (b * f).min(255.0).round(), 1.0) }
fn fd(c: &mut Ctx, sz: f32) { c.font(&format!("{sz}px Bungee")); }
fn fbody(c: &mut Ctx, sz: f32) { c.font(&format!("{sz}px Arial")); }
fn rr(q: &mut Ctx, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    q.begin_path(); q.move_to(x + r, y);
    q.arc_to(x + w, y, x + w, y + h, r); q.arc_to(x + w, y + h, x, y + h, r);
    q.arc_to(x, y + h, x, y, r); q.arc_to(x, y, x + w, y, r);
    q.close_path();
}
fn star(q: &mut Ctx, cx: f32, cy: f32, r: f32) {
    q.begin_path();
    for i in 0..10 {
        let a = -PI / 2.0 + i as f32 * PI / 5.0; let rad = if i % 2 == 1 { r * 0.45 } else { r };
        if i == 0 { q.move_to(cx + a.cos() * rad, cy + a.sin() * rad); } else { q.line_to(cx + a.cos() * rad, cy + a.sin() * rad); }
    }
    q.close_path(); q.fill();
}
fn radial(q: &mut Ctx, x: f32, y: f32, r: f32, col: &str, a0: f32) {
    q.fill_style(rad(x, y, 0.0, x, y, r).stop(0.0, hex_a(col, a0)).stop(1.0, hex_a(col, 0.0)));
    q.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
}
fn fit_text(q: &mut Ctx, text: &str, cx: f32, cy: f32, max_w: f32) {
    let tw = q.measure(text);
    if tw <= max_w { q.fill_text(text, cx, cy); return; }
    q.save(); q.translate(cx, cy); q.scale(max_w / tw, 1.0); q.fill_text(text, 0.0, 0.0); q.restore();
}
fn hazard(q: &mut Ctx, x: f32, y: f32, w: f32, h: f32, a: f32) {
    q.save(); q.global_alpha(a);
    q.begin_path(); q.rect(x, y, w, h); q.clip();
    q.fill_style("#f5c400"); q.fill_rect(x, y, w, h);
    q.fill_style("#15161a");
    let mut i = -h - 14.0;
    while i < w + h {
        q.begin_path(); q.move_to(x + i, y + h); q.line_to(x + i + 7.0, y + h); q.line_to(x + i + 7.0 + h, y); q.line_to(x + i + h, y); q.close_path(); q.fill();
        i += 14.0;
    }
    q.restore();
}

// ---------------------------------------------------------------- flags (simplified, for banners & bunting)
pub enum Fl { V(&'static [&'static str], &'static [f32]), Hz(&'static [&'static str], &'static [f32]), Uk, Usa, Bg(&'static str) }
pub struct Flag { f: Fl, emb: &'static str, ec: &'static str, bg: &'static str }
pub fn flag(id: &str) -> Flag {
    let fl = |f, emb, ec, bg| Flag { f, emb, ec, bg };
    match id {
        "canada" => fl(Fl::V(&["#d52b1e", "#ffffff", "#d52b1e"], &[1.0, 2.0, 1.0]), "leaf", "#d52b1e", ""),
        "uk" => fl(Fl::Uk, "", "", ""),
        "italy" => fl(Fl::V(&["#009246", "#ffffff", "#ce2b37"], &[]), "", "", ""),
        "skorea" => fl(Fl::Bg("#ffffff"), "taeguk", "", "#ffffff"),
        "germany" => fl(Fl::Hz(&["#111111", "#dd0000", "#ffce00"], &[]), "", "", ""),
        "brazil" => fl(Fl::Bg("#009c3b"), "brazil", "", "#009c3b"),
        "mexico" => fl(Fl::V(&["#006847", "#ffffff", "#ce1126"], &[]), "dot", "#8a5a2b", ""),
        "japan" => fl(Fl::Bg("#ffffff"), "disc", "#bc002d", "#ffffff"),
        "france" => fl(Fl::V(&["#0055a4", "#ffffff", "#ef4135"], &[]), "", "", ""),
        "eu" => fl(Fl::Bg("#003399"), "ring", "#ffcc00", "#003399"),
        "ukraine" => fl(Fl::Hz(&["#0057b7", "#ffd700"], &[]), "", "", ""),
        "turkey" => fl(Fl::Bg("#e30a17"), "crescent", "", "#e30a17"),
        "saudi" => fl(Fl::Bg("#006c35"), "bar", "#ffffff", "#006c35"),
        "nkorea" => fl(Fl::Hz(&["#024fa2", "#ffffff", "#ed1c27", "#ffffff", "#024fa2"], &[5.0, 1.0, 14.0, 1.0, 5.0]), "", "", ""),
        "india" => fl(Fl::Hz(&["#ff9933", "#ffffff", "#138808"], &[]), "wheel", "#000080", ""),
        "usa" => fl(Fl::Usa, "", "", ""),
        "russia" => fl(Fl::Hz(&["#ffffff", "#0039a6", "#d52b1e"], &[]), "", "", ""),
        "china" => fl(Fl::Bg("#de2910"), "star", "#ffde00", "#de2910"),
        _ => fl(Fl::V(&["#003884", "#ffffff", "#ff6319"], &[]), "", "", ""), // nyc
    }
}
pub const FLAG_ORDER: [&str; 19] = ["canada", "uk", "italy", "skorea", "germany", "brazil", "mexico", "japan", "france", "eu",
    "ukraine", "turkey", "saudi", "nkorea", "india", "usa", "russia", "china", "nyc"];
const BANNER_FLAGS: [&str; 8] = ["usa", "china", "eu", "nyc", "uk", "france", "india", "germany"];

pub fn draw_flag(q: &mut Ctx, f: &Flag, x: f32, y: f32, w: f32, h: f32) {
    match &f.f {
        Fl::V(cols, ws) | Fl::Hz(cols, ws) => {
            let vert = matches!(f.f, Fl::V(..));
            let ws: Vec<f32> = if ws.is_empty() { vec![1.0; cols.len()] } else { ws.to_vec() };
            let tot: f32 = ws.iter().sum();
            let mut acc = 0.0;
            for (i, col) in cols.iter().enumerate() {
                q.fill_style(*col);
                if vert { q.fill_rect(x + w * acc / tot, y, w * ws[i] / tot + 0.5, h); } else { q.fill_rect(x, y + h * acc / tot, w, h * ws[i] / tot + 0.5); }
                acc += ws[i];
            }
        }
        Fl::Uk => {
            q.fill_style("#012169"); q.fill_rect(x, y, w, h);
            q.save(); q.begin_path(); q.rect(x, y, w, h); q.clip();
            let m = w.min(h);
            q.begin_path(); q.move_to(x, y); q.line_to(x + w, y + h); q.move_to(x + w, y); q.line_to(x, y + h);
            q.stroke_style("#ffffff"); q.line_width(m * 0.2); q.stroke();
            q.stroke_style("#c8102e"); q.line_width(m * 0.07); q.stroke();
            q.restore();
            let (t, t2) = (m * 0.3, m * 0.17);
            q.fill_style("#ffffff"); q.fill_rect(x + w / 2.0 - t / 2.0, y, t, h); q.fill_rect(x, y + h / 2.0 - t / 2.0, w, t);
            q.fill_style("#c8102e"); q.fill_rect(x + w / 2.0 - t2 / 2.0, y, t2, h); q.fill_rect(x, y + h / 2.0 - t2 / 2.0, w, t2);
        }
        Fl::Usa => {
            for i in 0..13 { q.fill_style(if i % 2 == 1 { "#ffffff" } else { "#b22234" }); q.fill_rect(x, y + h * i as f32 / 13.0, w, h / 13.0 + 0.5); }
            q.fill_style("#3c3b6e"); q.fill_rect(x, y, w * 0.45, h * 0.54);
            q.fill_style("#ffffff");
            for r in 0..4 { for c in 0..3 { q.fill_rect(x + w * 0.07 + c as f32 * w * 0.13, y + h * 0.06 + r as f32 * h * 0.12, 1.2, 1.2); } }
        }
        Fl::Bg(bg) => { q.fill_style(*bg); q.fill_rect(x, y, w, h); }
    }
    let (cx, cy, m) = (x + w / 2.0, y + h / 2.0, w.min(h));
    match f.emb {
        "leaf" => { q.fill_style(f.ec); star(q, cx, cy, m * 0.2); }
        "taeguk" => {
            q.fill_style("#cd2e3a"); q.begin_path(); q.arc(cx, cy, m * 0.22, PI, TAU); q.fill();
            q.fill_style("#0047a0"); q.begin_path(); q.arc(cx, cy, m * 0.22, 0.0, PI); q.fill();
            q.fill_style("#111");
            for (fx, fy) in [(0.12, 0.12), (0.76, 0.12), (0.12, 0.82), (0.76, 0.82)] { q.fill_rect(x + w * fx, y + h * fy, m * 0.12, m * 0.06); }
        }
        "brazil" => {
            q.fill_style("#ffdf00"); q.begin_path();
            q.move_to(x + w * 0.08, cy); q.line_to(cx, y + h * 0.1); q.line_to(x + w * 0.92, cy); q.line_to(cx, y + h * 0.9); q.close_path(); q.fill();
            q.fill_style("#002776"); q.begin_path(); q.circle(cx, cy, m * 0.2); q.fill();
        }
        "dot" => { q.fill_style(f.ec); q.begin_path(); q.circle(cx, cy, m * 0.1); q.fill(); }
        "disc" => { q.fill_style(f.ec); q.begin_path(); q.circle(cx, cy, m * 0.27); q.fill(); }
        "ring" => {
            q.fill_style(f.ec);
            for i in 0..12 { let a = i as f32 * TAU / 12.0; q.begin_path(); q.circle(cx + a.cos() * m * 0.3, cy + a.sin() * m * 0.3, (m * 0.035).max(0.8)); q.fill(); }
        }
        "crescent" => {
            q.fill_style("#ffffff"); q.begin_path(); q.circle(cx - m * 0.06, cy, m * 0.24); q.fill();
            q.fill_style(f.bg); q.begin_path(); q.circle(cx, cy, m * 0.19); q.fill();
            q.fill_style("#ffffff"); star(q, cx + m * 0.22, cy, m * 0.08);
        }
        "bar" => {
            q.fill_style(f.ec); q.fill_rect(x + w * 0.22, cy + h * 0.14, w * 0.56, (m * 0.05).max(1.0));
            q.global_alpha(0.8); q.fill_rect(x + w * 0.26, cy - h * 0.1, w * 0.48, (m * 0.07).max(1.0)); q.global_alpha(1.0);
        }
        "wheel" => { q.stroke_style(f.ec); q.line_width((m * 0.03).max(0.8)); q.begin_path(); q.circle(cx, cy, m * 0.1); q.stroke(); }
        "star" => { q.fill_style(f.ec); star(q, x + w * 0.27, y + h * 0.27, m * 0.14); }
        _ => {}
    }
}

// ---------------------------------------------------------------- layout
struct Pillar { x: f32, band: &'static str, color: &'static str, vert: &'static str, vcol: &'static str }
const PILLARS: [Pillar; 4] = [
    Pillar { x: 140.0, band: "P2", color: "#1f6feb", vert: "COMPACT ONLY", vcol: "#1f6feb" },
    Pillar { x: 560.0, band: "LEVEL 4", color: "#b8322a", vert: "NO IDLING", vcol: "#b8322a" },
    Pillar { x: 980.0, band: "P2", color: "#1f6feb", vert: "RESERVED: G20", vcol: "#a7790a" },
    Pillar { x: 1400.0, band: "LEVEL 4", color: "#b8322a", vert: "COMPACT ONLY", vcol: "#2e8b57" },
];
const PILLAR_W: f32 = 74.0;
const BAYS: [f32; 3] = [177.0, 597.0, 1017.0];
const SEAT: f32 = 38.0;
const ARM: f32 = 12.0;
const COUCH_COLS: [&str; 7] = ["#5b3420", "#7a1f2b", "#26344f", "#3d5530", "#6a4424", "#4a2340", "#2c2c31"];
const TV_CX: f32 = 770.0;
const ARCADES: [f32; 3] = [1046.0, 1090.0, 1134.0];
const TENT_CX: f32 = 1507.0;
const POPCORN_CX: f32 = 1612.0;
const FLICKER_LAMP: usize = 3;
const STRING_SPANS: [(f32, f32); 3] = [(170.0, 470.0), (470.0, 770.0), (1070.0, 1370.0)];
const BUNTING_SPANS: [(f32, f32); 4] = [(20.0, 300.0), (560.0, 860.0), (1180.0, 1440.0), (1700.0, 1890.0)];
struct Sign { text: &'static str, color: &'static str, size: f32, ceil: bool, x: f32, y: f32, seed: f32, dim: f32 }
const SIGNS: [Sign; 5] = [
    Sign { text: "THE CAVE", color: "#ff2bd6", size: 24.0, ceil: false, x: TV_CX, y: 321.0, seed: 1.0, dim: 1.0 },
    Sign { text: "G20 LOUNGE", color: "#39ff6a", size: 16.0, ceil: false, x: 1190.0, y: 321.0, seed: 2.0, dim: 1.0 },
    Sign { text: "PUFF PUFF PASS", color: "#3fd7ff", size: 13.0, ceil: false, x: 313.0, y: 360.0, seed: 3.0, dim: 0.8 },
    Sign { text: "OPEN 24/7", color: "#ffb347", size: 10.0, ceil: false, x: 1600.0, y: 364.0, seed: 5.0, dim: 0.8 },
    Sign { text: "NO PARKING — SESH ONLY", color: "#ff5a3c", size: 13.0, ceil: true, x: 1000.0, y: 150.0, seed: 4.0, dim: 1.0 },
];
const STALL_LABELS: [&str; 11] = ["G7", "NATO", "G20", "BRICS", "UN", "MAYOR", "EU", "OPEC", "APEC", "DAVOS", "G20"];
const FRONT_P: [f32; 4] = [-130.0, 650.0, 1430.0, 2210.0];
const FP_W: f32 = 170.0;

struct Couch { x0: f32, n: usize, color: &'static str }
struct Layout { couches: Vec<Couch>, seats: Vec<f32>, seat_face: Vec<f32>, tables: Vec<(f32, bool)>, tvs: Vec<[f32; 4]>, lamps: Vec<f32> }
fn layout() -> Layout {
    let mut l = Layout { couches: vec![], seats: vec![], seat_face: vec![], tables: vec![], tvs: vec![], lamps: vec![] };
    let mut ci = 0;
    let mut couch = |l: &mut Layout, x0: f32, n: usize| -> f32 {
        l.couches.push(Couch { x0, n, color: COUCH_COLS[ci % COUCH_COLS.len()] }); ci += 1;
        for k in 0..n { l.seats.push(x0 + ARM + SEAT / 2.0 + k as f32 * SEAT); l.seat_face.push(if (k as f32) < n as f32 / 2.0 { 1.0 } else { -1.0 }); }
        x0 + n as f32 * SEAT + 2.0 * ARM
    };
    for (i, b) in BAYS.iter().enumerate() {
        let e = couch(&mut l, b + 16.0, 4);
        l.tables.push((e + 15.0, i == 1));
        couch(&mut l, e + 30.0, 2);
    }
    let e = couch(&mut l, 1467.0, 3);
    l.tables.push((e + 18.0, true));
    for r in 0..2 { for c in 0..4 { l.tvs.push([607.0 + c as f32 * 82.0, 350.0 + r as f32 * 50.0, 76.0, 45.0]); } }
    let mut lx = 170.0; while lx < CEIL_W { l.lamps.push(lx); lx += 300.0; }
    l
}

struct Neon { off: Img, on: Img, w: f32, h: f32, streak: Img }
struct Layers {
    far: Img, mid_back: Img, mid_front: Img, ceil: Img, cones: Img, cone1: Img, haze1: Img, haze2: Img,
    glow_blue: Img, glow_pink: Img, glow_warm: Img, streak_warm: Img, streak_blue: Img, streak_pink: Img,
    neon: Vec<Neon>, edge_l: Img, edge_r: Img, front_pillar: Img, vig: Img, bulbs: Vec<(f32, f32)>,
}
struct MapLayers { far: Img, mid: Img, vig: Img }

#[derive(Default)]
pub struct StageS { l: Option<Layers>, lay: Option<Layout>, maps: Vec<(&'static str, MapLayers)>, chosen: &'static str, fight_key: u32 }

// ---------------------------------------------------------------- sprites
fn img(c: &mut Ctx, w: f32, h: f32) -> Img { c.create_image(w.ceil().max(1.0) as u32, h.ceil().max(1.0) as u32) }
fn make_glow(c: &mut Ctx, col: &str) -> Img {
    let i = img(c, 128.0, 128.0); c.begin_offscreen(i, true);
    c.fill_style(rad(64.0, 64.0, 0.0, 64.0, 64.0, 64.0).stop(0.0, hex_a(col, 1.0)).stop(0.35, hex_a(col, 0.45)).stop(1.0, hex_a(col, 0.0)));
    c.fill_rect(0.0, 0.0, 128.0, 128.0);
    c.end_offscreen(); i
}
fn make_streak(c: &mut Ctx, col: &str) -> Img {
    let i = img(c, 64.0, 128.0); c.begin_offscreen(i, true);
    c.save(); c.scale(1.0, 2.0);
    c.fill_style(rad(32.0, 2.0, 0.0, 32.0, 2.0, 62.0).stop(0.0, hex_a(col, 0.9)).stop(0.4, hex_a(col, 0.3)).stop(1.0, hex_a(col, 0.0)));
    c.fill_rect(0.0, 0.0, 64.0, 64.0);
    c.restore();
    c.end_offscreen(); i
}
fn make_haze(c: &mut Ctx, seed: u32) -> Img {
    let i = img(c, 1024.0, 256.0); c.begin_offscreen(i, true);
    let mut r = Rng::new(seed);
    for _ in 0..48 {
        let (bx, by, rad_, a) = (r.f() * 1024.0, 50.0 + r.f() * 156.0, 40.0 + r.f() * 110.0, 0.05 + r.f() * 0.08);
        for k in -1..=1 {
            let x = bx + k as f32 * 1024.0;
            if x + rad_ < 0.0 || x - rad_ > 1024.0 { continue; }
            c.fill_style(rad(x, by, 0.0, x, by, rad_).stop(0.0, rgba(220.0, 230.0, 220.0, a)).stop(1.0, rgba(220.0, 230.0, 220.0, 0.0)));
            c.fill_rect(x - rad_, by - rad_, rad_ * 2.0, rad_ * 2.0);
        }
    }
    c.comp("destination-in");
    c.fill_style(lin(0.0, 0.0, 0.0, 256.0).stop(0.0, "rgba(0,0,0,0)").stop(0.3, "rgba(0,0,0,1)").stop(0.7, "rgba(0,0,0,1)").stop(1.0, "rgba(0,0,0,0)"));
    c.fill_rect(0.0, 0.0, 1024.0, 256.0);
    c.comp("source-over");
    c.end_offscreen(); i
}
fn make_neon(c: &mut Ctx, sg: &Sign) -> Neon {
    fd(c, sg.size);
    let tw = c.measure(sg.text).ceil();
    let (bw, bh) = (tw + sg.size * 0.9, sg.size * 1.5);
    let pad = (sg.size * 1.6).round();
    let (w, h) = ((bw + pad * 2.0).ceil(), (bh + pad * 2.0).ceil());
    let off = img(c, w, h);
    c.begin_offscreen(off, true);
    rr(c, pad, pad, bw, bh, 5.0); c.fill_style("rgba(10,10,14,0.88)"); c.fill();
    c.stroke_style("rgba(255,255,255,0.09)"); c.line_width(1.0); c.stroke();
    c.fill_style("rgba(200,200,200,0.35)");
    c.fill_rect(pad + 3.0, pad + 3.0, 2.0, 2.0); c.fill_rect(pad + bw - 5.0, pad + 3.0, 2.0, 2.0);
    c.fill_rect(pad + 3.0, pad + bh - 5.0, 2.0, 2.0); c.fill_rect(pad + bw - 5.0, pad + bh - 5.0, 2.0, 2.0);
    fd(c, sg.size); c.text_align("center"); c.text_baseline("middle");
    let ty = h / 2.0 + sg.size * 0.05;
    c.fill_style(hex_a(sg.color, 0.22)); c.fill_text(sg.text, w / 2.0, ty);
    c.end_offscreen();
    let on = img(c, w, h);
    c.begin_offscreen(on, true);
    c.save(); c.translate(w / 2.0, h / 2.0); c.scale(w / 2.0, h / 2.0);
    c.fill_style(rad(0.0, 0.0, 0.0, 0.0, 0.0, 1.0).stop(0.0, hex_a(sg.color, 0.28)).stop(0.5, hex_a(sg.color, 0.09)).stop(1.0, hex_a(sg.color, 0.0)));
    c.begin_path(); c.circle(0.0, 0.0, 1.0); c.fill();
    c.restore();
    fd(c, sg.size); c.text_align("center"); c.text_baseline("middle");
    c.shadow_color(sg.color); c.shadow_blur(sg.size * 0.7);
    if sg.size >= 16.0 {
        c.shadow_blur(0.0); c.fill_style(hex_a(sg.color, 0.35)); c.fill_text(sg.text, w / 2.0, ty);
        c.neon_text(on, 1.0, sg.text, w / 2.0, ty, sg.size, sg.color, (sg.size * 0.08).max(1.4), &[sg.size * 0.7, sg.size * 0.7]);
    } else {
        c.fill_style(sg.color); c.fill_text(sg.text, w / 2.0, ty); c.fill_text(sg.text, w / 2.0, ty);
        c.shadow_blur(0.0); c.fill_style("rgba(255,255,255,0.45)"); c.fill_text(sg.text, w / 2.0, ty);
    }
    c.end_offscreen();
    let streak = make_streak(c, sg.color);
    Neon { off, on, w, h, streak }
}

// ---------------------------------------------------------------- FAR layer (0.2x): deep garage, spiral ramp, skyline
fn render_far(q: &mut Ctx) -> Img {
    let i = img(q, FAR_W, FAR_H); q.begin_offscreen(i, true);
    let mut r = Rng::new(7);
    q.fill_style(lin(0.0, 0.0, 0.0, FAR_H).stop(0.0, "#07080b").stop(0.3, "#101116").stop(0.72, "#1f1a15").stop(1.0, "#2a221a"));
    q.fill_rect(0.0, 0.0, FAR_W, FAR_H);
    let (ox, oy, ow, oh) = (1040.0, 140.0, 300.0, 156.0);
    q.fill_style(lin(0.0, oy, 0.0, oy + oh).stop(0.0, "#070b24").stop(0.55, "#1d1640").stop(1.0, "#4a2238"));
    q.fill_rect(ox, oy, ow, oh);
    q.fill_style("rgba(255,255,255,0.55)");
    for _ in 0..26 { let (a, b) = (r.f(), r.f()); q.fill_rect(ox + a * ow, oy + b * oh * 0.4, 1.0, 1.0); }
    radial(q, ox + 236.0, oy + 34.0, 40.0, "#ffecc8", 0.25);
    q.fill_style("#f3ead2"); q.begin_path(); q.circle(ox + 236.0, oy + 34.0, 10.0); q.fill();
    let tx = ox + 118.0;
    q.fill_style("#0c0e1a");
    q.fill_rect(tx - 11.0, oy + 40.0, 22.0, oh - 40.0); q.fill_rect(tx - 7.0, oy + 22.0, 14.0, 20.0); q.fill_rect(tx - 3.0, oy + 8.0, 6.0, 16.0); q.fill_rect(tx - 1.0, oy - 4.0, 2.0, 14.0);
    q.fill_style("rgba(255,60,60,0.9)"); q.fill_rect(tx - 1.0, oy - 6.0, 2.0, 2.0);
    q.fill_style("rgba(255,210,130,0.8)");
    let mut wy = oy + 46.0;
    while wy < oy + oh - 4.0 { let mut wx = tx - 8.0; while wx < tx + 8.0 { if r.f() < 0.4 { q.fill_rect(wx, wy, 2.0, 2.0); } wx += 4.0; } wy += 6.0; }
    let mut bx = ox - 4.0;
    while bx < ox + ow {
        let (bw, bh) = (12.0 + r.f() * 22.0, 26.0 + r.f() * 70.0);
        if (bx + bw / 2.0 - tx).abs() > 22.0 {
            q.fill_style("#0a0c17"); q.fill_rect(bx, oy + oh - bh, bw, bh);
            q.fill_style("rgba(255,205,120,0.75)");
            let mut wy = oy + oh - bh + 5.0;
            while wy < oy + oh - 4.0 { let mut wx = bx + 3.0; while wx < bx + bw - 3.0 { if r.f() < 0.3 { q.fill_rect(wx, wy, 2.0, 2.0); } wx += 5.0; } wy += 6.0; }
        }
        bx += bw + 1.0;
    }
    q.fill_style("rgba(60,40,40,0.22)"); q.fill_rect(ox, oy, ow, oh);
    q.fill_style("#141519"); q.fill_rect(ox - 8.0, oy - 8.0, ow + 16.0, 8.0); q.fill_rect(ox - 8.0, oy + oh, ow + 16.0, 10.0);
    q.fill_style("#0b0c0f"); q.fill_rect(0.0, 0.0, FAR_W, 98.0);
    q.fill_style("#1a1b20"); q.fill_rect(0.0, 96.0, FAR_W, 5.0);
    let mut lx = 14.0; while lx < FAR_W { radial(q, lx, 104.0, 12.0, "#ffaa50", 0.5); q.fill_style("#ffd59a"); q.fill_rect(lx - 3.0, 102.0, 6.0, 2.0); lx += 52.0; }
    let mut lx = 0.0; while lx < FAR_W { q.fill_style("rgba(255,190,110,0.35)"); q.fill_rect(lx, 122.0, 4.0, 1.0); lx += 34.0; }
    let (rcx, base, r0, ry, pitch, th1): (f32, f32, f32, f32, f32, f32) = (520.0, 300.0, 120.0, 16.0, 12.0, PI * 6.2);
    q.fill_style("#040405"); q.begin_path(); q.ellipse(rcx, 99.0, r0 + 22.0, 10.0, 0.0, 0.0, TAU, false); q.fill();
    let mut px = 10.0; while px < FAR_W { q.fill_style("#1b1a1b"); q.fill_rect(px, 118.0, 9.0, 176.0); q.fill_style("rgba(255,170,90,0.12)"); q.fill_rect(px + 7.0, 118.0, 2.0, 176.0); px += 64.0; }
    let mut px = 40.0;
    while px < FAR_W {
        q.fill_style(lin(px, 0.0, px + 22.0, 0.0).stop(0.0, "#121316").stop(0.6, "#24262a").stop(1.0, "#17181b"));
        q.fill_rect(px, 100.0, 22.0, 200.0);
        q.fill_style("rgba(255,170,90,0.16)"); q.fill_rect(px + 19.0, 100.0, 2.0, 200.0);
        q.fill_style("rgba(245,196,0,0.25)"); q.fill_rect(px, 250.0, 22.0, 6.0);
        px += 150.0;
    }
    let mut lx = 60.0; while lx < FAR_W { q.save(); q.translate(lx, 294.0); q.scale(1.0, 0.12); radial(q, 0.0, 0.0, 90.0, "#ffa850", 0.22); q.restore(); lx += 200.0; }
    let helix = |q: &mut Ctx, front: bool, col: &str, lw: f32, dy: f32| {
        q.stroke_style(col); q.line_width(lw); q.begin_path();
        let mut pen = false; let mut th: f32 = 0.0;
        while th <= th1 {
            let s = th.sin(); let is_f = s < 0.0;
            let (px, py) = (rcx + r0 * th.cos(), base - th * pitch + ry * s + dy);
            if is_f == front { if !pen { q.move_to(px, py); pen = true; } else { q.line_to(px, py); } } else { pen = false; }
            th += 0.04;
        }
        q.stroke();
    };
    helix(q, false, "#19181a", 10.0, 0.0);
    q.fill_style(lin(rcx - 24.0, 0.0, rcx + 24.0, 0.0).stop(0.0, "#111214").stop(0.55, "#2a2b2f").stop(1.0, "#141517"));
    q.fill_rect(rcx - 24.0, 60.0, 48.0, base - 60.0);
    q.fill_style("#1d7a3a"); q.fill_rect(rcx - 12.0, 238.0, 24.0, 11.0);
    q.fill_style("#e8ffe8"); fbody(q, 8.0); q.text_align("center"); q.text_baseline("middle"); q.fill_text("UP ▲", rcx, 244.0);
    helix(q, true, "#3a342d", 10.0, 0.0);
    helix(q, true, "#141312", 2.0, 6.0);
    helix(q, true, "rgba(255,179,71,0.55)", 1.5, -6.0);
    let mut th: f32 = 0.3;
    while th < th1 {
        if th.sin() < 0.0 { let (px, py) = (rcx + r0 * th.cos(), base - th * pitch + ry * th.sin() - 6.0); radial(q, px, py, 7.0, "#ffb347", 0.7); }
        th += 0.55;
    }
    q.fill_style(lin(0.0, 120.0, 0.0, FAR_H).stop(0.0, "rgba(140,110,80,0)").stop(0.6, "rgba(150,110,70,0.12)").stop(1.0, "rgba(120,90,60,0.2)"));
    q.fill_rect(0.0, 120.0, FAR_W, FAR_H - 120.0);
    q.end_offscreen(); i
}

// ---------------------------------------------------------------- MID layer (0.5x) — back part: banners, couches
fn draw_couch(q: &mut Ctx, x0: f32, n: usize, fy: f32, color: &str) {
    let w = n as f32 * SEAT + 2.0 * ARM;
    let (dk, lt) = (shade(color, 0.6), shade(color, 1.35));
    q.fill_style("rgba(0,0,0,0.45)"); q.begin_path(); q.ellipse(x0 + w / 2.0, fy, w / 2.0 + 6.0, 4.0, 0.0, 0.0, TAU, false); q.fill();
    q.fill_style("#111"); q.fill_rect(x0 + 6.0, fy - 6.0, 5.0, 6.0); q.fill_rect(x0 + w - 11.0, fy - 6.0, 5.0, 6.0);
    rr(q, x0 + 4.0, fy - 66.0, w - 8.0, 46.0, 9.0); q.fill_style(dk); q.fill();
    for k in 0..n {
        let sx = x0 + ARM + k as f32 * SEAT;
        rr(q, sx + 2.0, fy - 62.0, SEAT - 4.0, 34.0, 8.0); q.fill_style(lin(0.0, fy - 62.0, 0.0, fy - 28.0).stop(0.0, lt).stop(1.0, color)); q.fill();
        q.fill_style(dk);
        q.begin_path(); q.circle(sx + SEAT / 2.0 - 8.0, fy - 48.0, 1.4); q.circle(sx + SEAT / 2.0 + 8.0, fy - 48.0, 1.4); q.fill();
    }
    rr(q, x0 + 2.0, fy - 30.0, w - 4.0, 24.0, 6.0); q.fill_style(color); q.fill();
    for k in 0..n { rr(q, x0 + ARM + k as f32 * SEAT + 1.0, fy - 31.0, SEAT - 2.0, 9.0, 4.0); q.fill_style(lt); q.fill(); }
    q.fill_style("rgba(0,0,0,0.25)"); q.fill_rect(x0 + 3.0, fy - 16.0, w - 6.0, 10.0);
    for s in 0..2 {
        let ax = if s == 1 { x0 + w - ARM - 4.0 } else { x0 };
        rr(q, ax, fy - 46.0, ARM + 4.0, 40.0, 7.0); q.fill_style(color); q.fill();
        rr(q, ax, fy - 46.0, ARM + 4.0, 9.0, 5.0); q.fill_style(lt); q.fill();
    }
    q.fill_style("rgba(255,220,170,0.10)"); q.fill_rect(x0 + 8.0, fy - 65.0, w - 16.0, 2.0);
}
fn draw_side_table(q: &mut Ctx, x: f32, fy: f32, bong: bool) {
    q.fill_style("#2a1c14"); q.fill_rect(x - 11.0, fy - 26.0, 22.0, 4.0); q.fill_rect(x - 9.0, fy - 22.0, 3.0, 22.0); q.fill_rect(x + 6.0, fy - 22.0, 3.0, 22.0);
    let lx = x - 4.0;
    radial(q, lx, fy - 50.0, 36.0, "#ffd696", 0.32);
    q.fill_style("#c9a46a"); q.fill_rect(lx - 1.0, fy - 44.0, 2.0, 18.0); q.fill_rect(lx - 4.0, fy - 28.0, 8.0, 2.0);
    q.begin_path(); q.move_to(lx - 9.0, fy - 44.0); q.line_to(lx + 9.0, fy - 44.0); q.line_to(lx + 6.0, fy - 56.0); q.line_to(lx - 6.0, fy - 56.0); q.close_path();
    q.fill_style("#f1d6a0"); q.fill();
    if bong {
        let bx = x + 6.0;
        q.fill_style("rgba(120,220,200,0.55)");
        q.fill_rect(bx - 2.0, fy - 50.0, 4.0, 20.0);
        q.begin_path(); q.ellipse(bx, fy - 30.0, 6.0, 4.0, 0.0, 0.0, TAU, false); q.fill();
        q.stroke_style("rgba(120,220,200,0.7)"); q.line_width(1.2); q.begin_path(); q.move_to(bx - 3.0, fy - 32.0); q.line_to(bx - 8.0, fy - 38.0); q.stroke();
        q.fill_style("rgba(255,255,255,0.5)"); q.fill_rect(bx - 1.0, fy - 48.0, 1.0, 14.0);
    }
}
fn draw_banner(q: &mut Ctx, cx: f32, f: &Flag) {
    let (w, h, top) = (42.0, 96.0, 70.0); let x0 = cx - w / 2.0;
    q.stroke_style("rgba(30,30,34,0.9)"); q.line_width(1.0);
    q.begin_path(); q.move_to(x0 + 4.0, 0.0); q.line_to(x0 + 4.0, top); q.move_to(x0 + w - 4.0, 0.0); q.line_to(x0 + w - 4.0, top); q.stroke();
    q.fill_style("#2a2a2e"); q.fill_rect(x0 - 3.0, top - 3.0, w + 6.0, 4.0);
    q.save();
    q.begin_path(); q.move_to(x0, top); q.line_to(x0 + w, top); q.line_to(x0 + w, top + h); q.line_to(cx, top + h - 14.0); q.line_to(x0, top + h); q.close_path(); q.clip();
    draw_flag(q, f, x0, top, w, h);
    for k in 0..4 { q.fill_style(if k % 2 == 1 { "rgba(0,0,0,0.2)" } else { "rgba(255,255,255,0.06)" }); q.fill_rect(x0 + k as f32 * w / 4.0, top, w / 8.0, h); }
    q.fill_style("rgba(8,8,12,0.38)"); q.fill_rect(x0, top, w, h);
    q.fill_style(lin(0.0, top + h - 40.0, 0.0, top + h).stop(0.0, "rgba(255,179,71,0)").stop(1.0, "rgba(255,179,71,0.14)"));
    q.fill_rect(x0, top + h - 40.0, w, 40.0);
    q.restore();
}
fn render_mid_back(q: &mut Ctx, l: &Layout) -> Img {
    let i = img(q, MID_W, MIDB_H); q.begin_offscreen(i, true);
    let mut bxs = vec![];
    for b in BAYS { bxs.push(b + 70.0); bxs.push(b + 276.0); }
    bxs.push(1437.0 + 70.0); bxs.push(1437.0 + 200.0);
    for (k, x) in bxs.iter().enumerate() { draw_banner(q, *x, &flag(BANNER_FLAGS[k % BANNER_FLAGS.len()])); }
    q.fill_style("#3a2a1e"); q.fill_rect(62.0, DECK_Y - 22.0, 22.0, 22.0);
    q.stroke_style("#1f3a22"); q.line_width(3.0);
    for k in 0..6 {
        let a = -PI / 2.0 + (k as f32 - 2.5) * 0.4;
        q.begin_path(); q.move_to(73.0, DECK_Y - 22.0);
        q.quad_to(73.0 + a.cos() * 20.0, DECK_Y - 22.0 + a.sin() * 34.0, 73.0 + a.cos() * 34.0, DECK_Y - 30.0 + a.sin() * 26.0); q.stroke();
    }
    for c in &l.couches { draw_couch(q, c.x0, c.n, DECK_Y, c.color); }
    for (x, b) in &l.tables { draw_side_table(q, *x, DECK_Y, *b); }
    q.end_offscreen(); i
}

// ---------------------------------------------------------------- MID layer (0.5x) — front part
struct PO { band: &'static str, color: &'static str, band_y: f32, band_h: f32, band_size: f32, vert: &'static str, vcol: &'static str, vert_y: f32, vert_size: f32, vert_max: f32, guard: f32 }
fn draw_pillar(q: &mut Ctx, cx: f32, top: f32, bot: f32, w: f32, o: &PO) {
    let x0 = cx - w / 2.0;
    q.fill_style(lin(x0, 0.0, x0 + w, 0.0).stop(0.0, "#1c1e23").stop(0.18, "#3b3f47").stop(0.5, "#555a63").stop(0.82, "#40444c").stop(1.0, "#202227"));
    q.fill_rect(x0, top, w, bot - top);
    q.begin_path(); q.move_to(x0 - 10.0, top); q.line_to(x0 + w + 10.0, top); q.line_to(x0 + w, top + 22.0); q.line_to(x0, top + 22.0); q.close_path(); q.fill();
    q.fill_style("rgba(255,179,71,0.22)"); q.fill_rect(x0 + w - 5.0, top, 3.0, bot - top);
    q.fill_style("rgba(120,150,255,0.06)"); q.fill_rect(x0 + 2.0, top, 3.0, bot - top);
    q.fill_style("rgba(0,0,0,0.18)");
    let mut yy = top + 40.0; while yy < bot { q.fill_rect(x0, yy, w, 1.0); yy += 64.0; }
    let mut r = Rng::new((cx * 7.0 + w) as u32);
    let n = (w * (bot - top) / 90.0) as usize;
    for _ in 0..n {
        let k = r.f();
        q.fill_style(if k < 0.5 { "rgba(0,0,0,0.12)" } else { "rgba(255,255,255,0.05)" });
        let (a, b, c2, d) = (r.f(), r.f(), r.f(), r.f());
        q.fill_rect(x0 + a * w, top + b * (bot - top), 1.0 + c2 * 2.0, 1.0 + d * 2.0);
    }
    for _ in 0..3 {
        let (sx, sy, sh) = (x0 + 6.0 + r.f() * (w - 12.0), top + 30.0 + r.f() * 60.0, 60.0 + r.f() * 90.0);
        q.fill_style(lin(0.0, sy, 0.0, sy + sh).stop(0.0, "rgba(0,0,0,0.16)").stop(1.0, "rgba(0,0,0,0)"));
        let ww = 3.0 + r.f() * 4.0;
        q.fill_rect(sx, sy, ww, sh);
    }
    if !o.band.is_empty() {
        q.fill_style(o.color); q.fill_rect(x0, o.band_y, w, o.band_h);
        q.fill_style("rgba(255,255,255,0.15)"); q.fill_rect(x0, o.band_y, w, 2.0);
        q.fill_style("rgba(0,0,0,0.25)"); q.fill_rect(x0, o.band_y + o.band_h - 2.0, w, 2.0);
        q.fill_style("#ffffff"); fd(q, o.band_size); q.text_align("center"); q.text_baseline("middle");
        fit_text(q, o.band, cx, o.band_y + o.band_h / 2.0 + 1.0, w - 10.0);
    }
    if !o.vert.is_empty() {
        q.save(); q.translate(cx, o.vert_y); q.rotate(-PI / 2.0);
        fd(q, o.vert_size);
        let tw = q.measure(o.vert).min(o.vert_max);
        q.fill_style(hex_a(o.vcol, 0.75)); q.fill_rect(-tw / 2.0 - 6.0, -o.vert_size * 0.75, tw + 12.0, o.vert_size * 1.5);
        q.fill_style("rgba(255,255,255,0.85)"); q.text_align("center"); q.text_baseline("middle");
        fit_text(q, o.vert, 0.0, 1.0, o.vert_max);
        q.restore();
    }
    if o.guard > 0.0 { hazard(q, x0, bot - o.guard, w, o.guard, 0.9); }
    q.fill_style(lin(0.0, bot - 50.0, 0.0, bot).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.35)"));
    q.fill_rect(x0, bot - 50.0, w, 50.0);
}
fn fan_leaf(q: &mut Ctx, cx: f32, cy: f32, r: f32) {
    for j in -3..=3 {
        let a = -PI / 2.0 + j as f32 * 0.42; let len = r * (1.0 - (j as f32).abs() * 0.18);
        q.save(); q.translate(cx, cy); q.rotate(a);
        q.begin_path(); q.ellipse(len / 2.0, 0.0, len / 2.0, len * 0.11 + 0.8, 0.0, 0.0, TAU, false); q.fill();
        q.restore();
    }
}
fn plant(q: &mut Ctx, bx: f32, by: f32, s: f32) {
    q.fill_style("#2a1d16"); q.fill_rect(bx - 7.0 * s, by - 10.0 * s, 14.0 * s, 10.0 * s);
    q.stroke_style("#0d2a14"); q.line_width(2.0);
    q.begin_path(); q.move_to(bx, by - 10.0 * s); q.line_to(bx, by - 70.0 * s); q.stroke();
    q.fill_style("#0f3a1a");
    for k in 0..4 { fan_leaf(q, bx + (if k % 2 == 1 { 4.0 } else { -4.0 }) * s, by - (24.0 + k as f32 * 13.0) * s, (18.0 - k as f32 * 3.0) * s); }
}
fn render_mid_front(q: &mut Ctx, l: &Layout) -> Img {
    let i = img(q, MID_W, MIDF_H); q.begin_offscreen(i, true);
    let mut r = Rng::new(99);
    q.fill_style(lin(0.0, DECK_B, 0.0, BACK_Y).stop(0.0, "#15171b").stop(1.0, "#20232a"));
    q.fill_rect(0.0, DECK_B, MID_W, BACK_Y - DECK_B);
    q.fill_style("rgba(0,0,0,0.3)");
    let mut x = 30.0; while x < MID_W { q.fill_rect(x, DECK_B, 1.0, BACK_Y - DECK_B); x += 120.0; }
    q.fill_style("rgba(31,111,235,0.35)"); q.fill_rect(0.0, 446.0, MID_W, 7.0);
    q.fill_style("rgba(245,196,0,0.22)"); q.fill_rect(0.0, 455.0, MID_W, 2.0);
    q.fill_style("#0f1013"); q.fill_rect(0.0, BACK_Y - 8.0, MID_W, 8.0);
    q.fill_style("#3a3d43"); q.fill_rect(0.0, 352.0, MID_W, 3.0);
    q.fill_style("rgba(255,255,255,0.08)"); q.fill_rect(0.0, 352.0, MID_W, 1.0);
    let mut x = 70.0;
    while x < MID_W {
        q.fill_style("#ffcf8a"); q.fill_rect(x - 8.0, DECK_B, 16.0, 2.0);
        q.fill_style(lin(0.0, DECK_B, 0.0, 430.0).stop(0.0, "rgba(255,200,130,0.16)").stop(1.0, "rgba(255,200,130,0)"));
        q.begin_path(); q.move_to(x - 8.0, DECK_B); q.line_to(x + 8.0, DECK_B); q.line_to(x + 40.0, 430.0); q.line_to(x - 40.0, 430.0); q.close_path(); q.fill();
        x += 140.0;
    }
    // vending machine
    rr(q, 46.0, 372.0, 54.0, 108.0, 3.0); q.fill_style("#1c2a4a"); q.fill();
    q.fill_style("rgba(160,210,255,0.35)"); q.fill_rect(51.0, 388.0, 34.0, 78.0);
    let snack = ["#e74c3c", "#f1c40f", "#2ecc71", "#e67e22", "#9b59b6"];
    for row in 0..5 { for k in 0..4 { q.fill_style(snack[(row + k) % 5]); q.fill_rect(53.0 + k as f32 * 8.0, 392.0 + row as f32 * 15.0, 6.0, 9.0); } }
    q.fill_style("#0d1424"); q.fill_rect(88.0, 392.0, 9.0, 30.0); q.fill_style("#39ff6a"); q.fill_rect(89.0, 394.0, 7.0, 3.0);
    q.fill_style("#c0392b"); q.fill_rect(48.0, 375.0, 50.0, 11.0);
    q.fill_style("#fff"); fd(q, 7.0); q.text_align("center"); q.text_baseline("middle"); fit_text(q, "MUNCHIES", 73.0, 381.0, 46.0);
    // bar (bay A)
    q.fill_style("#1a120d"); q.fill_rect(190.0, 372.0, 246.0, 60.0);
    q.fill_style(lin(0.0, 372.0, 0.0, 430.0).stop(0.0, "rgba(255,170,80,0.10)").stop(1.0, "rgba(255,170,80,0.28)")); q.fill_rect(192.0, 374.0, 242.0, 56.0);
    let bottles = ["#3f8f4f", "#a0522d", "#d4a017", "#6b8e9f", "#8b1a1a", "#e8e8d0"];
    for s in 0..2 {
        let sy = 398.0 + s as f32 * 22.0;
        q.fill_style("#3a2618"); q.fill_rect(194.0, sy, 238.0, 3.0);
        let mut bx = 198.0;
        while bx < 426.0 {
            let (bh, bw) = (10.0 + r.f() * 8.0, 4.0 + r.f() * 2.0);
            q.fill_style(bottles[(r.f() * 6.0) as usize % 6]); q.fill_rect(bx, sy - bh, bw, bh); q.fill_rect(bx + bw / 2.0 - 1.0, sy - bh - 4.0, 2.0, 4.0);
            q.fill_style("rgba(255,255,255,0.25)"); q.fill_rect(bx + 1.0, sy - bh + 2.0, 1.0, bh - 4.0);
            bx += 7.0 + r.f() * 4.0;
        }
    }
    q.fill_style("#7a5230"); q.fill_rect(184.0, 430.0, 258.0, 6.0);
    q.fill_style("rgba(255,230,190,0.35)"); q.fill_rect(184.0, 430.0, 258.0, 1.0);
    q.fill_style("#2a1a12"); q.fill_rect(188.0, 436.0, 250.0, 44.0);
    q.fill_style("rgba(0,0,0,0.3)"); let mut x = 196.0; while x < 436.0 { q.fill_rect(x, 438.0, 2.0, 38.0); x += 12.0; }
    q.fill_style(lin(0.0, 466.0, 0.0, 480.0).stop(0.0, "rgba(63,215,255,0)").stop(1.0, "rgba(63,215,255,0.45)")); q.fill_rect(188.0, 466.0, 250.0, 14.0);
    q.fill_style("#9fe9ff"); q.fill_rect(188.0, 478.0, 250.0, 1.0);
    for k in 0..3 { let tx = 300.0 + k as f32 * 12.0; q.fill_style("#b8bcc4"); q.fill_rect(tx, 418.0, 3.0, 12.0); q.fill_style("#222"); q.fill_rect(tx - 1.0, 415.0, 5.0, 4.0); }
    for k in 0..4 {
        let sx = 214.0 + k as f32 * 58.0;
        q.fill_style("#18181b"); q.fill_rect(sx - 1.0, 448.0, 3.0, 32.0); q.fill_rect(sx - 7.0, 466.0, 15.0, 2.0); q.fill_rect(sx - 8.0, 478.0, 17.0, 2.0);
        q.fill_style("#8e1b1b"); q.begin_path(); q.ellipse(sx, 447.0, 11.0, 4.0, 0.0, 0.0, TAU, false); q.fill();
        q.fill_style("rgba(255,255,255,0.15)"); q.fill_rect(sx - 7.0, 444.0, 10.0, 1.0);
    }
    // beer fridge
    rr(q, 448.0, 370.0, 62.0, 110.0, 4.0); q.fill_style("#202328"); q.fill();
    q.fill_style(lin(0.0, 378.0, 0.0, 470.0).stop(0.0, "#d8efff").stop(1.0, "#6f9fd0")); q.fill_rect(454.0, 378.0, 50.0, 92.0);
    let cans = ["#c0392b", "#bdc3c7", "#2980b9", "#27ae60", "#f39c12"];
    for s in 0..4 {
        q.fill_style("rgba(40,60,80,0.6)"); q.fill_rect(454.0, 398.0 + s as f32 * 20.0, 50.0, 2.0);
        for k in 0..6 { q.fill_style(cans[(s * 2 + k) % 5]); q.fill_rect(456.0 + k as f32 * 8.0, 386.0 + s as f32 * 20.0, 6.0, 12.0); }
    }
    q.fill_style("rgba(255,255,255,0.22)"); q.begin_path(); q.move_to(458.0, 378.0); q.line_to(470.0, 378.0); q.line_to(456.0, 440.0); q.line_to(454.0, 440.0); q.close_path(); q.fill();
    q.fill_style("#9aa0a8"); q.fill_rect(500.0, 400.0, 2.0, 30.0);
    q.fill_style("#fff"); fd(q, 7.0); q.text_align("center"); q.text_baseline("middle"); q.fill_text("COLD", 479.0, 374.0);
    // TV wall
    q.fill_style("#1b1410"); q.fill_rect(600.0, 344.0, 340.0, 108.0);
    q.fill_style("rgba(255,255,255,0.03)"); let mut x = 602.0; while x < 940.0 { q.fill_rect(x, 344.0, 1.0, 108.0); x += 8.0; }
    for tv in &l.tvs {
        rr(q, tv[0], tv[1], tv[2], tv[3], 3.0); q.fill_style("#0b0b0d"); q.fill();
        q.fill_style("#05070a"); q.fill_rect(tv[0] + 3.0, tv[1] + 3.0, tv[2] - 6.0, tv[3] - 6.0);
        q.fill_style("#ff3b3b"); q.fill_rect(tv[0] + tv[2] - 6.0, tv[1] + tv[3] - 2.0, 2.0, 1.0);
    }
    rr(q, 618.0, 452.0, 304.0, 30.0, 10.0); q.fill_style(lin(0.0, 452.0, 0.0, 480.0).stop(0.0, "#4a2f1d").stop(1.0, "#25170e")); q.fill();
    for k in 0..6 { rr(q, 624.0 + k as f32 * 49.0, 449.0, 46.0, 12.0, 6.0); q.fill_style("#563622"); q.fill(); }
    q.fill_style("rgba(120,170,255,0.18)"); q.fill_rect(620.0, 449.0, 300.0, 2.0);
    // arcade cabinets
    let ac = ["#ff2bd6", "#39ff6a", "#3fd7ff"]; let an = ["VETO", "POLLS", "SUMMIT"];
    for (k, cx) in ARCADES.iter().enumerate() {
        let cx = *cx;
        q.fill_style("#16171c"); q.fill_rect(cx - 19.0, 372.0, 38.0, 108.0);
        q.fill_style(hex_a(ac[k], 0.35)); q.fill_rect(cx - 19.0, 372.0, 3.0, 108.0); q.fill_rect(cx + 16.0, 372.0, 3.0, 108.0);
        q.fill_style(ac[k]); q.fill_rect(cx - 17.0, 375.0, 34.0, 11.0);
        radial(q, cx, 380.0, 26.0, ac[k], 0.25);
        q.fill_style("#0b0b0d"); fd(q, 7.0); q.text_align("center"); q.text_baseline("middle"); fit_text(q, an[k], cx, 381.0, 30.0);
        q.fill_style("#050507"); q.fill_rect(cx - 15.0, 391.0, 30.0, 26.0);
        q.fill_style("#2a2c33"); q.begin_path(); q.move_to(cx - 19.0, 422.0); q.line_to(cx + 19.0, 422.0); q.line_to(cx + 22.0, 432.0); q.line_to(cx - 22.0, 432.0); q.close_path(); q.fill();
        q.fill_style("#111"); q.fill_rect(cx - 9.0, 418.0, 2.0, 6.0);
        q.fill_style("#e74c3c"); q.begin_path(); q.circle(cx - 8.0, 418.0, 2.5); q.fill();
        q.fill_style("#f1c40f"); q.begin_path(); q.circle(cx + 4.0, 427.0, 2.0); q.fill();
        q.fill_style("#3498db"); q.begin_path(); q.circle(cx + 10.0, 427.0, 2.0); q.fill();
        q.fill_style("#0e0f12"); q.fill_rect(cx - 9.0, 446.0, 18.0, 18.0);
        q.fill_style("#ff7a1a"); q.fill_rect(cx - 5.0, 451.0, 3.0, 6.0); q.fill_rect(cx + 2.0, 451.0, 3.0, 6.0);
    }
    // pool table + billiard lamp
    q.stroke_style("#111"); q.line_width(1.0);
    q.begin_path(); q.move_to(1230.0, DECK_B); q.line_to(1230.0, 402.0); q.move_to(1296.0, DECK_B); q.line_to(1296.0, 402.0); q.stroke();
    q.fill_style(lin(0.0, 412.0, 0.0, 446.0).stop(0.0, "rgba(255,240,190,0.22)").stop(1.0, "rgba(255,240,190,0.04)"));
    q.begin_path(); q.move_to(1206.0, 412.0); q.line_to(1320.0, 412.0); q.line_to(1348.0, 446.0); q.line_to(1178.0, 446.0); q.close_path(); q.fill();
    rr(q, 1200.0, 400.0, 126.0, 12.0, 4.0); q.fill_style("#1e5a34"); q.fill();
    q.fill_style("#fff2c4"); q.fill_rect(1206.0, 411.0, 114.0, 2.0);
    q.fill_style("#1f7a45"); q.fill_rect(1182.0, 439.0, 162.0, 7.0);
    let balls = ["#f1c40f", "#2980b9", "#c0392b", "#8e44ad", "#e67e22", "#27ae60", "#111", "#fff"];
    for k in 0..8 { q.fill_style(balls[k]); q.begin_path(); q.circle(1210.0 + k as f32 * 16.0 + if k > 5 { 18.0 } else { 0.0 }, 437.0, 3.2); q.fill(); }
    q.fill_style("#5a3a1e"); q.fill_rect(1176.0, 445.0, 174.0, 16.0);
    q.fill_style("rgba(255,220,160,0.25)"); q.fill_rect(1176.0, 445.0, 174.0, 1.0);
    q.fill_style("#3d2714"); q.fill_rect(1182.0, 461.0, 10.0, 19.0); q.fill_rect(1334.0, 461.0, 10.0, 19.0); q.fill_rect(1258.0, 461.0, 10.0, 19.0);
    q.stroke_style("#c8a878"); q.line_width(2.0); q.begin_path(); q.move_to(1356.0, 480.0); q.line_to(1362.0, 380.0); q.stroke();
    // grow tent
    let (tx0, tx1, tt) = (1452.0, 1562.0, 358.0);
    q.fill_style("#4a4d55"); q.fill_rect(tx0 + 40.0, DECK_B, 14.0, tt - DECK_B);
    q.fill_style("#17171b"); q.fill_rect(tx0, tt, tx1 - tx0, BACK_Y - tt);
    q.stroke_style("rgba(200,200,210,0.25)"); q.line_width(1.0); q.stroke_rect(tx0 + 0.5, tt + 0.5, tx1 - tx0 - 1.0, BACK_Y - tt - 1.0);
    let (ix0, ix1, iy0) = (tx0 + 14.0, tx1 - 14.0, tt + 14.0);
    q.fill_style(lin(0.0, iy0, 0.0, BACK_Y).stop(0.0, "#ffd2ff").stop(0.15, "#ff4fd8").stop(0.7, "#9b2cff").stop(1.0, "#3b0f5a"));
    q.fill_rect(ix0, iy0, ix1 - ix0, BACK_Y - 2.0 - iy0);
    q.fill_style("#fff0ff"); q.fill_rect(ix0 + 6.0, iy0 + 3.0, ix1 - ix0 - 12.0, 3.0);
    plant(q, ix0 + 16.0, BACK_Y - 3.0, 0.95); plant(q, (ix0 + ix1) / 2.0 + 2.0, BACK_Y - 3.0, 1.1); plant(q, ix1 - 15.0, BACK_Y - 3.0, 0.9);
    rr(q, ix0 - 2.0, iy0 - 7.0, ix1 - ix0 + 4.0, 9.0, 4.0); q.fill_style("#222228"); q.fill();
    q.fill_style("#1d1d22"); q.begin_path(); q.move_to(ix1 - 2.0, iy0); q.line_to(ix1 + 10.0, iy0); q.line_to(ix1 + 13.0, BACK_Y); q.line_to(ix1 - 8.0, BACK_Y); q.close_path(); q.fill();
    q.fill_style("rgba(230,200,255,0.25)"); q.fill_rect(ix0, iy0, 1.0, BACK_Y - iy0);
    // popcorn machine
    let px0 = POPCORN_CX - 24.0;
    q.fill_style("#8e1b1b"); q.fill_rect(px0, 446.0, 48.0, 28.0);
    q.fill_style("#f5c400"); q.fill_rect(px0, 452.0, 48.0, 2.0); q.fill_rect(px0, 466.0, 48.0, 2.0);
    q.fill_style("#111"); q.begin_path(); q.circle(px0 + 8.0, 476.0, 4.0); q.circle(px0 + 40.0, 476.0, 4.0); q.fill();
    q.fill_style("#a32020"); q.fill_rect(px0 - 2.0, 400.0, 52.0, 6.0);
    q.fill_style("rgba(255,214,120,0.45)"); q.fill_rect(px0 + 2.0, 406.0, 44.0, 40.0);
    q.fill_style("#fff2c4");
    for _ in 0..40 { let (a, b) = (r.f(), r.f()); q.begin_path(); q.circle(px0 + 4.0 + a * 40.0, 446.0 - b * 9.0, 1.6); q.fill(); }
    q.fill_style("#b8bcc4"); q.begin_path(); q.circle(POPCORN_CX, 415.0, 6.0); q.fill();
    q.fill_style("#a32020"); q.fill_rect(px0, 406.0, 2.0, 40.0); q.fill_rect(px0 + 46.0, 406.0, 2.0, 40.0);
    q.fill_style("#f5c400"); q.fill_rect(px0 + 4.0, 391.0, 40.0, 9.0);
    q.fill_style("#a32020"); fd(q, 7.0); q.text_align("center"); q.text_baseline("middle"); fit_text(q, "POPCORN", POPCORN_CX, 396.0, 38.0);
    // deck shadow + floor contact shadow
    q.fill_style(lin(0.0, DECK_B, 0.0, DECK_B + 40.0).stop(0.0, "rgba(0,0,0,0.55)").stop(1.0, "rgba(0,0,0,0)")); q.fill_rect(0.0, DECK_B, MID_W, 40.0);
    q.fill_style(lin(0.0, BACK_Y - 16.0, 0.0, BACK_Y).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.4)")); q.fill_rect(0.0, BACK_Y - 16.0, MID_W, 16.0);
    // deck slab
    q.fill_style(lin(0.0, DECK_Y, 0.0, DECK_B).stop(0.0, "#41454d").stop(0.5, "#33363d").stop(1.0, "#24272c")); q.fill_rect(0.0, DECK_Y, MID_W, DECK_B - DECK_Y);
    q.fill_style("#6a6f78"); q.fill_rect(0.0, DECK_Y, MID_W, 2.0);
    hazard(q, 0.0, DECK_Y + 3.0, MID_W, 6.0, 0.85);
    q.fill_style("rgba(0,0,0,0.35)"); q.fill_rect(0.0, DECK_B - 3.0, MID_W, 3.0);
    for _ in 0..160 {
        let k = r.f(); q.fill_style(if k < 0.5 { "rgba(0,0,0,0.15)" } else { "rgba(255,255,255,0.05)" });
        let (a, b) = (r.f(), r.f()); q.fill_rect(a * MID_W, DECK_Y + 10.0 + b * 32.0, 2.0, 1.0);
    }
    fd(q, 11.0); q.text_align("center"); q.text_baseline("middle"); q.fill_style("rgba(235,235,225,0.35)");
    q.fill_text("P2 · VIP DECK", 360.0, 327.0); q.fill_text("P2 · VIP DECK", 1560.0, 327.0);
    // glass railing
    q.fill_style("rgba(150,190,215,0.06)"); q.fill_rect(0.0, DECK_Y - 30.0, MID_W, 30.0);
    q.fill_style("#5d626b"); q.fill_rect(0.0, DECK_Y - 32.0, MID_W, 3.0);
    q.fill_style("rgba(255,220,170,0.35)"); q.fill_rect(0.0, DECK_Y - 32.0, MID_W, 1.0);
    q.fill_style("rgba(200,220,235,0.08)");
    let mut x = 0.0;
    while x < MID_W { q.begin_path(); q.move_to(x + 10.0, DECK_Y - 29.0); q.line_to(x + 22.0, DECK_Y - 29.0); q.line_to(x + 8.0, DECK_Y); q.line_to(x - 4.0, DECK_Y); q.close_path(); q.fill(); x += 90.0; }
    q.fill_style("#3e4249"); let mut x = 28.0; while x < MID_W { q.fill_rect(x, DECK_Y - 30.0, 3.0, 30.0); x += 64.0; }
    for p in &PILLARS {
        draw_pillar(q, p.x, 34.0, BACK_Y + 2.0, PILLAR_W, &PO { band: p.band, color: p.color, band_y: 192.0, band_h: 32.0, band_size: 12.0,
            vert: p.vert, vcol: p.vcol, vert_y: 404.0, vert_size: 10.0, vert_max: 96.0, guard: 22.0 });
    }
    q.end_offscreen(); i
}

// ---------------------------------------------------------------- CEILING layer (0.75x)
fn catenary(a: f32, b: f32, y0: f32, sag: f32, s: f32) -> (f32, f32) { (a + (b - a) * s, y0 + sag * 4.0 * s * (1.0 - s)) }
fn render_ceil(q: &mut Ctx, l: &Layout, glow: Img, bulbs: &mut Vec<(f32, f32)>) -> Img {
    let i = img(q, CEIL_W, CEIL_H); q.begin_offscreen(i, true);
    q.fill_style(lin(0.0, 0.0, 0.0, 64.0).stop(0.0, "#0f1014").stop(1.0, "#23262c")); q.fill_rect(0.0, 0.0, CEIL_W, 64.0);
    q.fill_style("rgba(0,0,0,0.25)"); let mut x = 0.0; while x < CEIL_W { q.fill_rect(x, 0.0, 1.0, 64.0); x += 46.0; }
    q.fill_style("rgba(255,179,71,0.10)"); q.fill_rect(0.0, 62.0, CEIL_W, 2.0);
    q.fill_style("#7a1c1c"); q.fill_rect(0.0, 46.0, CEIL_W, 5.0);
    q.fill_style("rgba(255,255,255,0.12)"); q.fill_rect(0.0, 46.0, CEIL_W, 1.0);
    let mut x = 75.0; while x < CEIL_W { q.fill_style("#8b6b2f"); q.fill_rect(x - 1.0, 51.0, 3.0, 6.0); q.fill_rect(x - 4.0, 57.0, 9.0, 2.0); x += 150.0; }
    let mut bx = 60.0;
    while bx < CEIL_W {
        q.fill_style(lin(bx, 0.0, bx + 56.0, 0.0).stop(0.0, "#1a1c21").stop(0.5, "#30343b").stop(1.0, "#1d1f24")); q.fill_rect(bx, 0.0, 56.0, 98.0);
        q.fill_style("rgba(255,179,71,0.18)"); q.fill_rect(bx, 95.0, 56.0, 3.0);
        q.fill_style("rgba(0,0,0,0.35)"); q.fill_rect(bx + 52.0, 0.0, 4.0, 98.0);
        bx += 260.0;
    }
    let mut x = 30.0; while x < CEIL_W { q.fill_style("#3a3d43"); q.fill_rect(x, 56.0, 3.0, 12.0); x += 190.0; }
    q.fill_style(lin(0.0, 66.0, 0.0, 92.0).stop(0.0, "#2b2f35").stop(0.35, "#7b8189").stop(0.55, "#5a5f67").stop(1.0, "#1e2126")); q.fill_rect(0.0, 66.0, CEIL_W, 26.0);
    let mut x = 20.0; while x < CEIL_W { q.fill_style("rgba(0,0,0,0.3)"); q.fill_rect(x, 66.0, 2.0, 26.0); q.fill_style("rgba(255,255,255,0.08)"); q.fill_rect(x + 2.0, 66.0, 1.0, 26.0); x += 64.0; }
    q.fill_style("rgba(255,179,71,0.12)"); q.fill_rect(0.0, 90.0, CEIL_W, 2.0);
    q.fill_style("#4a4d53"); q.fill_rect(0.0, 95.0, CEIL_W, 2.0);
    for &lx in &l.lamps {
        q.fill_style("#16181c"); q.fill_rect(lx - 14.0, 92.0, 2.0, 12.0); q.fill_rect(lx + 12.0, 92.0, 2.0, 12.0);
        q.begin_path(); q.move_to(lx - 26.0, 104.0); q.line_to(lx + 26.0, 104.0); q.line_to(lx + 20.0, 112.0); q.line_to(lx - 20.0, 112.0); q.close_path();
        q.fill_style("#2b2d31"); q.fill();
        q.fill_style("rgba(255,255,255,0.1)"); q.fill_rect(lx - 25.0, 104.0, 50.0, 1.0);
        q.fill_style("#ffd08a"); q.fill_rect(lx - 19.0, 111.0, 38.0, 3.0);
    }
    // bunting
    let mut fi = 0;
    for (a, b) in BUNTING_SPANS {
        let b = b.min(CEIL_W - 4.0);
        q.stroke_style("#141414"); q.line_width(1.0); q.begin_path();
        let mut s = 0.0; let mut first = true;
        while s <= 1.0001 { let p = catenary(a, b, 100.0, 18.0, s); if first { q.move_to(p.0, p.1); first = false; } else { q.line_to(p.0, p.1); } s += 0.05; }
        q.stroke();
        let n = ((b - a) / 26.0) as usize;
        for k in 1..n {
            let p = catenary(a, b, 100.0, 18.0, k as f32 / n as f32);
            draw_flag(q, &flag(FLAG_ORDER[fi % FLAG_ORDER.len()]), p.0 - 7.0, p.1, 14.0, 10.0); fi += 1;
            q.fill_style("rgba(0,0,0,0.3)"); q.fill_rect(p.0 - 7.0, p.1, 14.0, 10.0);
        }
    }
    // string lights
    for (a, b) in STRING_SPANS {
        q.stroke_style("#0e0e0e"); q.line_width(1.0); q.begin_path();
        let mut s = 0.0; let mut first = true;
        while s <= 1.0001 { let p = catenary(a, b, 114.0, 26.0, s); if first { q.move_to(p.0, p.1); first = false; } else { q.line_to(p.0, p.1); } s += 0.04; }
        q.stroke();
        let n = 14;
        for k in 1..n {
            let p = catenary(a, b, 114.0, 26.0, k as f32 / n as f32);
            bulbs.push((p.0, p.1 + 3.0));
            q.global_alpha(0.55); q.draw_image_wh(glow, p.0 - 9.0, p.1 - 6.0, 18.0, 18.0); q.global_alpha(1.0);
            q.fill_style("#fff2c8"); q.begin_path(); q.circle(p.0, p.1 + 3.0, 1.8); q.fill();
        }
    }
    let sg = &SIGNS[4];
    q.stroke_style("rgba(120,120,125,0.7)"); q.line_width(1.0); q.set_line_dash(&[2.0, 2.0]);
    q.begin_path(); q.move_to(sg.x - 70.0, 92.0); q.line_to(sg.x - 70.0, sg.y - 10.0); q.move_to(sg.x + 70.0, 92.0); q.line_to(sg.x + 70.0, sg.y - 10.0); q.stroke();
    q.set_line_dash(&[]);
    let cbx = 1560.0;
    q.stroke_style("rgba(120,120,125,0.7)"); q.set_line_dash(&[2.0, 2.0]);
    q.begin_path(); q.move_to(cbx - 70.0, 92.0); q.line_to(cbx - 70.0, 118.0); q.move_to(cbx + 70.0, 92.0); q.line_to(cbx + 70.0, 118.0); q.stroke();
    q.set_line_dash(&[]);
    hazard(q, cbx - 84.0, 118.0, 168.0, 14.0, 1.0);
    q.fill_style("#f5c400"); q.fill_rect(cbx - 46.0, 117.0, 92.0, 16.0);
    q.fill_style("#111"); fd(q, 9.0); q.text_align("center"); q.text_baseline("middle"); fit_text(q, "CLEARANCE: HIGH", cbx, 125.5, 86.0);
    q.fill_style("rgba(0,0,0,0.3)"); q.fill_rect(cbx - 84.0, 130.0, 168.0, 2.0);
    q.end_offscreen(); i
}
fn draw_cone(q: &mut Ctx, lx: f32, a: f32) {
    let (top, bot) = (112.0, 486.0);
    let widths = [200.0, 145.0, 90.0]; let alphas = [0.09, 0.08, 0.08];
    for i in 0..3 {
        q.fill_style(lin(0.0, top, 0.0, bot).stop(0.0, rgba(255.0, 179.0, 71.0, alphas[i] * 2.2 * a)).stop(0.45, rgba(255.0, 160.0, 60.0, alphas[i] * 0.8 * a)).stop(1.0, "rgba(255,160,60,0)"));
        q.begin_path(); q.move_to(lx - 19.0, top); q.line_to(lx + 19.0, top); q.line_to(lx + widths[i], bot); q.line_to(lx - widths[i], bot); q.close_path(); q.fill();
    }
    q.fill_style(rad(lx, 112.0, 0.0, lx, 112.0, 70.0).stop(0.0, rgba(255.0, 205.0, 130.0, 0.6 * a)).stop(1.0, "rgba(255,205,130,0)"));
    q.fill_rect(lx - 70.0, 42.0, 140.0, 140.0);
}
fn render_cones(q: &mut Ctx, l: &Layout) -> (Img, Img) {
    let i = img(q, CEIL_W, CEIL_H); q.begin_offscreen(i, true);
    for (k, &lx) in l.lamps.iter().enumerate() { if k != FLICKER_LAMP { draw_cone(q, lx, 1.0); } }
    q.end_offscreen();
    let one = img(q, 420.0, CEIL_H); q.begin_offscreen(one, true); draw_cone(q, 210.0, 1.0); q.end_offscreen();
    (i, one)
}
fn render_edge_pillar(q: &mut Ctx, label: &'static str, vert: &'static str, vcol: &'static str) -> Img {
    let i = img(q, 150.0, 670.0); q.begin_offscreen(i, true);
    draw_pillar(q, 75.0, 0.0, 664.0, 128.0, &PO { band: label, color: "#1f6feb", band_y: 250.0, band_h: 46.0, band_size: 20.0,
        vert, vcol, vert_y: 470.0, vert_size: 15.0, vert_max: 160.0, guard: 54.0 });
    q.fill_style(lin(11.0, 0.0, 139.0, 0.0).stop(0.0, "rgba(0,0,0,0.35)").stop(0.5, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.3)"));
    q.fill_rect(11.0, 0.0, 128.0, 664.0);
    q.end_offscreen(); i
}
fn render_front_pillar(q: &mut Ctx) -> Img {
    let i = img(q, FP_W, 800.0); q.begin_offscreen(i, true);
    q.fill_style(lin(0.0, 0.0, FP_W, 0.0).stop(0.0, "rgba(5,6,8,0)").stop(0.1, "rgba(5,6,8,0.92)").stop(0.5, "rgba(10,11,14,0.96)")
        .stop(0.86, "rgba(14,13,12,0.94)").stop(0.92, "rgba(70,45,20,0.7)").stop(1.0, "rgba(5,6,8,0)"));
    q.fill_rect(0.0, 0.0, FP_W, 800.0);
    hazard(q, FP_W * 0.1, 640.0, FP_W * 0.8, 70.0, 0.18);
    q.fill_style("rgba(31,111,235,0.14)"); q.fill_rect(FP_W * 0.1, 260.0, FP_W * 0.8, 40.0);
    q.end_offscreen(); i
}
fn render_vignette(q: &mut Ctx) -> Img {
    let i = img(q, W, H); q.begin_offscreen(i, true);
    q.fill_style(rad(W / 2.0, H * 0.56, 260.0, W / 2.0, H * 0.56, 860.0).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.55)")); q.fill_rect(0.0, 0.0, W, H);
    q.fill_style(lin(0.0, 0.0, 0.0, 90.0).stop(0.0, "rgba(0,0,0,0.38)").stop(1.0, "rgba(0,0,0,0)")); q.fill_rect(0.0, 0.0, W, 90.0);
    q.fill_style(lin(0.0, 630.0, 0.0, H).stop(0.0, "rgba(210,220,210,0)").stop(1.0, "rgba(210,220,210,0.05)")); q.fill_rect(0.0, 630.0, W, H - 630.0);
    q.end_offscreen(); i
}
fn build(c: &mut Ctx, l: &Layout) -> Layers {
    let far = render_far(c);
    let mid_back = render_mid_back(c, l);
    let mid_front = render_mid_front(c, l);
    let glow_warm = make_glow(c, "#ffd98a");
    let mut bulbs = vec![];
    let ceil = render_ceil(c, l, glow_warm, &mut bulbs);
    let (cones, cone1) = render_cones(c, l);
    let neon = SIGNS.iter().map(|s| make_neon(c, s)).collect();
    Layers {
        far, mid_back, mid_front, ceil, cones, cone1, haze1: make_haze(c, 3), haze2: make_haze(c, 21),
        glow_blue: make_glow(c, "#5aa0ff"), glow_pink: make_glow(c, "#ff4fd8"), glow_warm,
        streak_warm: make_streak(c, "#ffb347"), streak_blue: make_streak(c, "#5aa0ff"), streak_pink: make_streak(c, "#ff4fd8"),
        neon, edge_l: render_edge_pillar(c, "LEVEL 4", "COMPACT ONLY", "#b8322a"), edge_r: render_edge_pillar(c, "P2", "RESERVED: G20", "#a7790a"),
        front_pillar: render_front_pillar(c), vig: render_vignette(c), bulbs,
    }
}

// ---------------------------------------------------------------- animation helpers
fn flicker(t: f32, seed: f32) -> f32 {
    let k = (t * 14.0).floor();
    let h1 = hash(k * 0.73 + seed * 17.1);
    let burst = hash((t * 0.5).floor() * 1.31 + seed * 3.3);
    if burst > 0.84 && h1 < 0.45 { return 0.15 + h1; }
    0.9 + 0.1 * (t * 9.0 + seed).sin()
}
fn lamp_flicker(t: f32) -> f32 {
    if hash((t * 0.7).floor() * 1.7 + 9.0) > 0.72 { return if hash((t * 18.0).floor() * 1.37) > 0.5 { 1.0 } else { 0.2 }; }
    0.95 + 0.05 * (t * 50.0).sin()
}
fn draw_haze(c: &mut Ctx, im: Img, off: f32, y: f32, h: f32, a: f32) {
    let tw = 1434.0;
    let mut x = -M - (((off % tw) + tw) % tw);
    c.global_alpha(a);
    while x < W + M { c.draw_image_wh(im, x, y, tw, h); x += tw; }
    c.global_alpha(1.0);
}
fn draw_traffic_cone(c: &mut Ctx, x: f32, y: f32, s: f32) {
    c.fill_style("rgba(0,0,0,0.35)"); c.begin_path(); c.ellipse(x, y, 16.0 * s, 3.0 * s, 0.0, 0.0, TAU, false); c.fill();
    c.fill_style("#1b1b1b"); c.fill_rect(x - 13.0 * s, y - 3.0 * s, 26.0 * s, 3.0 * s);
    c.fill_style("#e8641a");
    c.begin_path(); c.move_to(x - 9.0 * s, y - 3.0 * s); c.line_to(x + 9.0 * s, y - 3.0 * s); c.line_to(x + 2.0 * s, y - 32.0 * s); c.line_to(x - 2.0 * s, y - 32.0 * s); c.close_path(); c.fill();
    c.fill_style("#e9e9e2"); c.fill_rect(x - 6.0 * s, y - 18.0 * s, 12.0 * s, 5.0 * s);
    c.fill_style("rgba(255,200,140,0.3)"); c.fill_rect(x + 1.0 * s, y - 30.0 * s, 2.0 * s, 26.0 * s);
}

const TICKER: &str = "BREAKING: TARIFFS ON TARIFFS  •  SUMMIT RUNS 9 HRS LATE  •  RENT FREEZE: STILL FROZEN  •  G20 COMMUNIQUE SAYS \"VIBES\"  •  ";
const BARS: [&str; 7] = ["#c0c0c0", "#c0c000", "#00c0c0", "#00c000", "#c000c0", "#c00000", "#0000c0"];

impl Game {
    pub fn draw_tv(&self, c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, i: usize, t: f32) {
        let fi = i as f32;
        let ch = (((t / 6.0 + fi * 0.61).floor() as i64 + i as i64 * 2) % 7 + 7) % 7;
        c.save();
        c.begin_path(); c.rect(x, y, w, h); c.clip();
        match ch {
            0 => {
                let bw = w / 7.0;
                for k in 0..7 { c.fill_style(BARS[k]); c.fill_rect(x + k as f32 * bw, y, bw + 0.5, h * 0.72); }
                c.fill_style("#111"); c.fill_rect(x, y + h * 0.72, w, h * 0.28);
                c.fill_style("#ddd"); c.fill_rect(x + w * 0.1, y + h * 0.8, w * 0.2, h * 0.12);
            }
            1 => {
                c.fill_style("#0e2a66"); c.fill_rect(x, y, w, h);
                c.fill_style("#0a1a40"); c.fill_rect(x + w * 0.32, y + h * 0.38, w * 0.36, h * 0.4);
                c.fill_style("#d9b08c"); c.begin_path(); c.circle(x + w / 2.0, y + h * 0.3, h * 0.13); c.fill();
                c.fill_style("#c81e1e"); c.fill_rect(x, y + h * 0.7, w, h * 0.3);
                c.fill_style("#fff"); fbody(c, 7.0); c.text_align("left"); c.text_baseline("alphabetic");
                let tw = c.measure(TICKER).max(100.0);
                let off = (t * 26.0 + fi * 40.0) % tw;
                c.fill_text(TICKER, x + 2.0 - off, y + h - 3.0);
                c.fill_text(TICKER, x + 2.0 - off + tw, y + h - 3.0);
            }
            2 => {
                c.fill_style("#1f7a3a"); c.fill_rect(x, y, w, h);
                c.fill_style("#23883f"); let mut k = 0.0; while k < w { c.fill_rect(x + k, y, 6.0, h); k += 12.0; }
                c.stroke_style("rgba(255,255,255,0.7)"); c.line_width(1.0);
                c.begin_path(); c.move_to(x + w / 2.0, y); c.line_to(x + w / 2.0, y + h); c.stroke();
                c.begin_path(); c.circle(x + w / 2.0, y + h / 2.0, h * 0.22); c.stroke();
                let (bx, by) = (x + w / 2.0 + (t * 1.7 + fi).sin() * w * 0.38, y + h / 2.0 + (t * 2.3 + fi).sin() * h * 0.32);
                c.fill_style("#e33"); c.fill_rect(bx - 6.0 + (t * 3.0).sin() * 3.0, by - 3.0, 3.0, 3.0); c.fill_rect(bx + 8.0, by + 4.0 + (t * 2.0).sin() * 3.0, 3.0, 3.0);
                c.fill_style("#36f"); c.fill_rect(bx + 4.0, by - 7.0, 3.0, 3.0); c.fill_rect(bx - 10.0, by + 5.0, 3.0, 3.0);
                c.fill_style("#fff"); c.fill_rect(bx, by, 2.0, 2.0);
            }
            3 => {
                c.fill_style("#2a2a2a"); c.fill_rect(x, y, w, h);
                let fr = (t * 24.0).floor();
                for k in 0..16 {
                    let kf = k as f32;
                    let v = hash(kf * 3.7 + fr * 1.3 + fi);
                    c.fill_style(if v > 0.5 { "#9a9a9a" } else { "#4a4a4a" });
                    c.fill_rect(x + hash(kf + fr * 0.7 + fi * 5.0) * w, y + v * h, 3.0 + v * 14.0, 1.0 + (k % 3) as f32);
                }
            }
            4 => {
                c.fill_style("#06140c"); c.fill_rect(x, y, w, h);
                c.fill_style("rgba(57,255,106,0.12)"); for k in 1..4 { c.fill_rect(x, y + k as f32 * h / 4.0, w, 1.0); }
                c.stroke_style("#39ff6a"); c.line_width(1.2); c.begin_path();
                let base = (t * 1.5).floor() + fi * 7.0;
                for k in 0..=10 {
                    let v = 0.25 + 0.5 * hash(base + k as f32) - k as f32 * 0.03;
                    let (px, py) = (x + 3.0 + k as f32 * (w - 6.0) / 10.0, y + 8.0 + clamp(v, 0.0, 1.0) * (h - 12.0));
                    if k == 0 { c.move_to(px, py); } else { c.line_to(px, py); }
                }
                c.stroke();
                c.fill_style("#39ff6a"); fbody(c, 6.0); c.text_align("left"); c.text_baseline("top");
                c.fill_text("BONG IDX ▲", x + 2.0, y + 1.0);
            }
            5 => {
                c.fill_style("#101018"); c.fill_rect(x, y, w, h);
                if self.state == "fight" && self.fs.len() == 2 {
                    let (a, b) = (clamp(self.fs[0].hp / self.fs[0].max_hp, 0.0, 1.0), clamp(self.fs[1].hp / self.fs[1].max_hp, 0.0, 1.0));
                    c.fill_style("#333"); c.fill_rect(x + 4.0, y + h * 0.45, w * 0.4, 5.0); c.fill_rect(x + w * 0.56, y + h * 0.45, w * 0.4, 5.0);
                    c.fill_style("#1f6feb"); c.fill_rect(x + 4.0 + w * 0.4 * (1.0 - a), y + h * 0.45, w * 0.4 * a, 5.0);
                    c.fill_style("#ffb347"); c.fill_rect(x + w * 0.56, y + h * 0.45, w * 0.4 * b, 5.0);
                    c.fill_style("#ddd"); fd(c, 7.0); c.text_align("center"); c.text_baseline("middle");
                    c.fill_text("VS", x + w / 2.0, y + h * 0.47);
                } else {
                    c.fill_style(rgba(57.0, 255.0, 106.0, 0.6 + 0.4 * (t * 3.0).sin()));
                    fd(c, 14.0); c.text_align("center"); c.text_baseline("middle");
                    c.fill_text("G20", x + w / 2.0, y + h / 2.0 + 2.0);
                }
                if (t * 5.0).sin() > 0.0 { c.fill_style("#ff2b2b"); c.begin_path(); c.circle(x + 5.0, y + 5.0, 2.0); c.fill(); }
                c.fill_style("#fff"); fbody(c, 6.0); c.text_align("left"); c.text_baseline("middle"); c.fill_text("LIVE", x + 9.0, y + 5.5);
            }
            _ => {
                c.fill_style("#1a0802"); c.fill_rect(x, y, w, h);
                for k in 0..5 {
                    let kf = k as f32;
                    let (fx, fh) = (x + w * (0.2 + kf * 0.15), h * (0.35 + 0.25 * (t * (3.0 + kf) + kf * 1.7).sin().abs()));
                    c.fill_style(if k % 2 == 1 { "#ff7a1a" } else { "#ffb347" });
                    c.begin_path(); c.ellipse(fx, y + h - fh / 2.0, 5.0, fh / 2.0, 0.0, 0.0, TAU, false); c.fill();
                }
                c.fill_style("#ffe08a"); c.fill_rect(x + w * 0.3, y + h - 5.0, w * 0.4, 3.0);
            }
        }
        c.fill_style("rgba(255,255,255,0.05)"); c.fill_rect(x, y, w, h * 0.4);
        c.restore();
    }

    fn draw_mid_anim(&self, c: &mut Ctx, lay: &Layout, ly: &Layers, lx: f32, t: f32) {
        for (i, tv) in lay.tvs.iter().enumerate() {
            let sx = tv[0] + lx;
            if sx > W + 20.0 || sx + tv[2] < -20.0 { continue; }
            self.draw_tv(c, sx + 3.0, tv[1] + 3.0, tv[2] - 6.0, tv[3] - 6.0, i, t);
        }
        for (i, ax) in ARCADES.iter().enumerate() {
            let cx = ax + lx;
            if !(-30.0..=W + 30.0).contains(&cx) { continue; }
            let (sx, sy) = (cx - 13.0, 393.0);
            c.fill_style("#02030a"); c.fill_rect(sx, sy, 26.0, 22.0);
            if i == 0 {
                c.fill_style("#39ff6a");
                let ox = (t * 2.0).sin() * 2.5;
                for r in 0..2 { for k in 0..4 { c.fill_rect(sx + 3.0 + k as f32 * 6.0 + ox, sy + 3.0 + r as f32 * 5.0 + (t.floor() % 4.0), 3.0, 2.0); } }
                c.fill_style("#fff"); c.fill_rect(sx + 11.0 + (t * 3.1).sin() * 9.0, sy + 18.0, 4.0, 2.0);
            } else if i == 1 {
                c.fill_style("#fff");
                let ph = (t * 0.9) % 2.0; let bxp = if ph < 1.0 { ph } else { 2.0 - ph };
                let by = sy + 11.0 + (t * 4.1).sin() * 8.0;
                c.fill_rect(sx + 2.0, by - 4.0 + (t * 3.0).sin() * 2.0, 2.0, 7.0); c.fill_rect(sx + 22.0, by - 3.0 + (t * 3.0).cos() * 2.0, 2.0, 7.0);
                c.fill_rect(sx + 4.0 + bxp * 17.0, by, 2.0, 2.0);
            } else {
                c.fill_style(hsl((t * 90.0) % 360.0, 90.0, 55.0)); c.fill_rect(sx + 3.0, sy + 6.0, 20.0, 6.0);
                c.fill_style(hsl((t * 90.0 + 120.0) % 360.0, 90.0, 55.0)); c.fill_rect(sx + 6.0, sy + 14.0, 14.0, 3.0);
            }
        }
        let pcx = POPCORN_CX + lx;
        if pcx > -40.0 && pcx < W + 40.0 {
            c.fill_style("#fff6d8");
            for k in 0..4 {
                let kf = k as f32;
                let ph = (t * 1.3 + kf * 0.29) % 1.0;
                c.fill_rect(pcx - 18.0 + hash(kf + (t * 1.3 + kf * 0.29).floor()) * 34.0, 440.0 - (ph * PI).sin() * 26.0, 2.0, 2.0);
            }
        }
        c.comp("lighter");
        let tvx = TV_CX + lx;
        if tvx > -260.0 && tvx < W + 260.0 { c.global_alpha(0.2 + 0.05 * (t * 3.1).sin() + 0.04 * (t * 7.3).sin()); c.draw_image_wh(ly.glow_blue, tvx - 240.0, 320.0, 480.0, 200.0); }
        let gx2 = TENT_CX + lx;
        if gx2 > -160.0 && gx2 < W + 160.0 { c.global_alpha(0.3 + 0.08 * (t * 1.6).sin()); c.draw_image_wh(ly.glow_pink, gx2 - 150.0, 330.0, 300.0, 190.0); }
        c.global_alpha(1.0);
        c.comp("source-over");
    }

    /// the rest of the G20, lounging on the VIP deck (the beaten ones passed out)
    fn draw_spectators(&self, c: &mut Ctx, lay: &Layout, lx: f32, t: f32) {
        let lad = roster::ladder();
        let fight = self.state == "fight";
        let champ = self.state == "champion";
        let li = self.ladder_index;
        for (s, &seat) in lay.seats.iter().enumerate() {
            let sx = seat + lx;
            if !(-60.0..=W + 60.0).contains(&sx) { continue; }
            let (def, pose) = if s < 20 {
                if fight && !self.versus && s == li { continue; }
                let Some(d) = lad.get(s) else { continue };
                (d, if champ || (!self.versus && s < li) { "greenout" } else { "sit" })
            } else {
                if fight { continue; }
                (&roster::roster().player, "sit")
            };
            let face = lay.seat_face[s];
            draw_fighter(c, def, pose, 0.0, t + s as f32 * 0.37, sx.round(), DECK_Y, 0.42, face,
                &DrawOpts { green: if pose == "greenout" { 0.5 } else { 0.0 }, ..Default::default() });
            if pose == "greenout" {
                c.fill_style("rgba(57,255,106,0.7)"); fd(c, 9.0); c.text_align("center"); c.text_baseline("middle");
                let ph = (t * 0.6 + s as f32 * 0.37) % 1.0;
                c.global_alpha(1.0 - ph); c.fill_text("z", sx + 10.0 + ph * 8.0, DECK_Y - 80.0 - ph * 22.0); c.global_alpha(1.0);
            }
        }
    }

    fn draw_signs(c: &mut Ctx, ly: &Layers, ceil: bool, lx: f32, t: f32) {
        for (i, sg) in SIGNS.iter().enumerate() {
            if sg.ceil != ceil { continue; }
            let sp = &ly.neon[i];
            let sx = sg.x + lx;
            if sx + sp.w / 2.0 < -20.0 || sx - sp.w / 2.0 > W + 20.0 { continue; }
            let (dx, dy) = ((sx - sp.w / 2.0).round(), (sg.y - sp.h / 2.0).round());
            c.draw_image(sp.off, dx, dy);
            c.global_alpha(clamp(flicker(t, sg.seed) * sg.dim, 0.0, 1.0));
            c.draw_image(sp.on, dx, dy);
            c.global_alpha(1.0);
        }
    }

    fn draw_dust(c: &mut Ctx, lay: &Layout, t: f32, lx_c: f32) {
        c.fill_style("#ffdcaa");
        for i in 0..48 {
            let fi = i as f32;
            let sx0 = lay.lamps[i % lay.lamps.len()] + lx_c;
            if !(-220.0..=W + 220.0).contains(&sx0) { continue; }
            let (h1, h2, h3) = (hash(fi * 3.1), hash(fi * 7.7 + 1.0), hash(fi * 1.3 + 5.0));
            let fy = (h2 * 340.0 + t * (5.0 + h3 * 9.0)) % 340.0;
            let spread = 20.0 + (fy / 340.0) * 170.0;
            let x = sx0 + (h1 * 2.0 - 1.0) * spread + (t * (0.4 + h3) + fi).sin() * 8.0;
            let a = (0.25 + 0.35 * (t * (1.0 + h1 * 2.0) + fi * 2.0).sin()) * (1.0 - fy / 380.0);
            if a <= 0.02 { continue; }
            c.global_alpha(a); c.fill_rect(x, 130.0 + fy, 2.0, 2.0);
        }
        c.global_alpha(1.0);
    }

    // ---------------------------------------------------------------- floor (screen-space math, world-aligned)
    fn draw_floor(&self, c: &mut Ctx, lay: &Layout, ly: &Layers, cam_x: f32) {
        let t = self.t;
        let p_at = |y: f32| (y - HZ) / (FLOOR_Y - HZ);
        let gx = |x: f32, y: f32| W / 2.0 + (x - cam_x - W / 2.0) * p_at(y);
        let on_floor = |c: &mut Ctx, x: f32, y: f32, squash: f32, f: &dyn Fn(&mut Ctx)| {
            let p0 = p_at(y); let d = x - cam_x - W / 2.0; let sx = W / 2.0 + d * p0;
            if !(-320.0..=W + 320.0).contains(&sx) { return; }
            c.save(); c.translate(sx, y); c.transform(p0, 0.0, d / (FLOOR_Y - HZ), 1.0, 0.0, 0.0); c.scale(1.0, squash);
            f(c);
            c.restore();
        };
        c.fill_style(lin(0.0, BACK_Y, 0.0, H).stop(0.0, "#111317").stop(0.45, "#22252b").stop(0.55, "#272a31").stop(1.0, "#30343c"));
        c.fill_rect(-80.0, BACK_Y, W + 160.0, H - BACK_Y + 80.0);
        let (lx_c, lx_m) = (-M - cam_x * P_CEIL, -M - cam_x * P_MID);
        c.comp("lighter");
        for (i, &lamp) in lay.lamps.iter().enumerate() {
            let sx = lamp + lx_c;
            if !(-160.0..=W + 160.0).contains(&sx) { continue; }
            c.global_alpha(0.16 * if i == FLICKER_LAMP { lamp_flicker(t) } else { 1.0 });
            c.draw_image_wh(ly.streak_warm, sx - 70.0, BACK_Y + 4.0, 140.0, 210.0);
        }
        for (i, sg) in SIGNS.iter().enumerate() {
            if sg.ceil { continue; }
            let sx = sg.x + lx_m;
            if !(-120.0..=W + 120.0).contains(&sx) { continue; }
            c.global_alpha(0.22 * flicker(t, sg.seed) * sg.dim);
            c.draw_image_wh(ly.neon[i].streak, sx - 60.0, BACK_Y + 2.0, 120.0, 120.0);
        }
        let sx = TV_CX + lx_m;
        if sx > -200.0 && sx < W + 200.0 { c.global_alpha(0.16 + 0.04 * (t * 3.1).sin()); c.draw_image_wh(ly.streak_blue, sx - 170.0, BACK_Y, 340.0, 110.0); }
        let sx = TENT_CX + lx_m;
        if sx > -120.0 && sx < W + 120.0 { c.global_alpha(0.22 + 0.06 * (t * 1.6).sin()); c.draw_image_wh(ly.streak_pink, sx - 80.0, BACK_Y, 160.0, 110.0); }
        c.global_alpha(1.0);
        c.comp("source-over");
        c.fill_style(lin(0.0, BACK_Y, 0.0, BACK_Y + 26.0).stop(0.0, "rgba(0,0,0,0.55)").stop(1.0, "rgba(0,0,0,0)"));
        c.fill_rect(-80.0, BACK_Y, W + 160.0, 26.0);
        c.line_width(1.0);
        c.stroke_style("rgba(0,0,0,0.35)");
        c.begin_path();
        let mut x = -600.0;
        while x <= 2600.0 {
            let (x1, x2) = (gx(x, BACK_Y), gx(x, H + 40.0));
            if !(x1.max(x2) < -60.0 || x1.min(x2) > W + 60.0) { c.move_to(x1, BACK_Y); c.line_to(x2, H + 40.0); }
            x += 250.0;
        }
        for y in [522.5, 590.5, 680.5] { c.move_to(-80.0, y); c.line_to(W + 80.0, y); }
        c.stroke();
        c.stroke_style("rgba(255,255,255,0.035)");
        c.begin_path();
        for y in [523.5, 591.5, 681.5] { c.move_to(-80.0, y); c.line_to(W + 80.0, y); }
        c.stroke();
        let (y0, y1) = (BACK_Y + 6.0, 584.0); let (p0, p1) = (p_at(y0), p_at(y1));
        c.fill_style("rgba(245,196,0,0.42)");
        c.begin_path();
        for k in 0..12 {
            let x = 30.0 + k as f32 * 170.0;
            let (a0, a1) = (gx(x, y0), gx(x, y1));
            if a0.max(a1) < -20.0 || a0.min(a1) > W + 20.0 { continue; }
            let (w0, w1) = (2.2 * p0, 2.2 * p1);
            c.move_to(a0 - w0, y0); c.line_to(a0 + w0, y0); c.line_to(a1 + w1, y1); c.line_to(a1 - w1, y1); c.close_path();
        }
        c.fill();
        for k in 0..11 {
            let kf = k as f32;
            let xc = 30.0 + kf * 170.0 + 85.0;
            let cxs = gx(xc, 540.0);
            if !(-140.0..=W + 140.0).contains(&cxs) { continue; }
            if hash(kf * 3.3) > 0.4 {
                let yy = 532.0 + hash(kf * 1.9) * 30.0; let pp = p_at(yy);
                c.fill_style("rgba(0,0,0,0.2)");
                c.begin_path(); c.ellipse(gx(xc + (hash(kf) - 0.5) * 60.0, yy), yy, 26.0 * pp, 4.5 * pp, 0.0, 0.0, TAU, false); c.fill();
            }
            let (xl, xr) = (gx(xc - 34.0, 499.0), gx(xc + 34.0, 499.0));
            c.fill_style("#3d4047"); c.fill_rect(xl, 494.0, xr - xl, 9.0);
            c.fill_style("rgba(245,196,0,0.5)"); c.fill_rect(xl, 494.0, xr - xl, 2.0);
            c.fill_style("rgba(0,0,0,0.35)"); c.fill_rect(xl, 503.0, xr - xl, 2.0);
            let label = STALL_LABELS[k];
            on_floor(c, xc, 552.0, 0.42, &|c: &mut Ctx| {
                fd(c, 18.0); c.text_align("center"); c.text_baseline("middle");
                c.fill_style(if label == "MAYOR" { "rgba(90,160,255,0.42)" } else { "rgba(245,196,0,0.32)" });
                c.fill_text(label, 0.0, 0.0);
            });
        }
        for cxw in [150.0, 1850.0] {
            let cs = gx(cxw, 572.0);
            if cs > -40.0 && cs < W + 40.0 { draw_traffic_cone(c, cs, 572.0, p_at(572.0)); }
        }
        c.fill_style("rgba(245,196,0,0.34)");
        c.fill_rect(-80.0, 612.0, W + 160.0, 3.0); c.fill_rect(-80.0, 619.0, W + 160.0, 3.0);
        c.fill_style("rgba(245,196,0,0.38)");
        let yl = 660.0;
        let mut x = -150.0;
        while x < 2150.0 { let (a, b) = (gx(x, yl), gx(x + 75.0, yl)); if !(b < -10.0 || a > W + 10.0) { c.fill_rect(a, yl - 3.0, b - a, 6.0); } x += 150.0; }
        let arrow = |dir: f32| move |c: &mut Ctx| {
            c.scale(dir, 1.0);
            c.fill_style("rgba(232,232,222,0.2)");
            c.begin_path();
            c.move_to(-70.0, -9.0); c.line_to(20.0, -9.0); c.line_to(20.0, -24.0); c.line_to(64.0, 0.0); c.line_to(20.0, 24.0); c.line_to(20.0, 9.0); c.line_to(-70.0, 9.0);
            c.close_path(); c.fill();
        };
        on_floor(c, 400.0, 696.0, 0.36, &arrow(1.0));
        on_floor(c, 1600.0, 696.0, 0.36, &arrow(-1.0));
        on_floor(c, 1000.0, 698.0, 0.36, &|c: &mut Ctx| {
            fd(c, 46.0); c.text_align("center"); c.text_baseline("middle");
            c.fill_style("rgba(245,196,0,0.24)"); c.fill_text("SESH ZONE", 0.0, 0.0);
        });
        c.fill_style(lin(0.0, 590.0, 0.0, 650.0).stop(0.0, "rgba(255,179,71,0)").stop(0.5, "rgba(255,179,71,0.035)").stop(1.0, "rgba(255,179,71,0)"));
        c.fill_rect(-80.0, 590.0, W + 160.0, 60.0);
        for (ex0, im) in [(-20.0, ly.edge_l), (2020.0, ly.edge_r)] {
            let ex = ex0 - cam_x;
            if !(-120.0..=W + 120.0).contains(&ex) { continue; }
            c.fill_style("rgba(0,0,0,0.45)"); c.begin_path(); c.ellipse(ex, 606.0, 92.0, 10.0, 0.0, 0.0, TAU, false); c.fill();
            c.draw_image(im, ex - 75.0, -60.0);
        }
    }

    fn draw_back_at(&self, c: &mut Ctx, lay: &Layout, ly: &Layers, cam_x: f32) {
        let t = self.t;
        let (lx_f, lx_m, lx_c) = (-M - cam_x * P_FAR, -M - cam_x * P_MID, -M - cam_x * P_CEIL);
        c.save();
        c.fill_style("#0d0f14"); c.fill_rect(-60.0, -60.0, W + 120.0, H + 120.0);
        c.draw_image(ly.far, lx_f, 0.0);
        draw_haze(c, ly.haze1, t * 7.0 + cam_x * 0.25, 110.0, 220.0, 0.5);
        c.draw_image(ly.mid_back, lx_m, 0.0);
        self.draw_spectators(c, lay, lx_m, t);
        c.draw_image(ly.mid_front, lx_m, 0.0);
        self.draw_mid_anim(c, lay, ly, lx_m, t);
        c.fill_style(lin(0.0, 150.0, 0.0, BACK_Y).stop(0.0, "rgba(6,7,10,0)").stop(0.3, "rgba(6,7,10,0.14)").stop(0.55, "rgba(6,7,10,0.22)")
            .stop(0.7, "rgba(6,7,10,0.36)").stop(1.0, "rgba(6,7,10,0.46)"));
        c.fill_rect(-60.0, 150.0, W + 120.0, BACK_Y - 150.0 + 2.0);
        Self::draw_signs(c, ly, false, lx_m, t);
        draw_haze(c, ly.haze2, t * 12.0 + cam_x * 0.5, 200.0, 280.0, 0.35);
        c.draw_image(ly.ceil, lx_c, 0.0);
        c.comp("lighter");
        c.global_alpha(0.85); c.draw_image(ly.cones, lx_c, 0.0);
        c.global_alpha(0.85 * lamp_flicker(t)); c.draw_image(ly.cone1, lay.lamps[FLICKER_LAMP] - 210.0 + lx_c, 0.0);
        let mut i = 0;
        while i < ly.bulbs.len() {
            let (bx0, by) = ly.bulbs[i]; let bx = bx0 + lx_c;
            if (-20.0..=W + 20.0).contains(&bx) {
                let tw = (t * (1.3 + hash(i as f32) * 2.0) + i as f32 * 1.7).sin();
                if tw >= 0.6 { c.global_alpha((tw - 0.6) * 1.6); c.draw_image_wh(ly.glow_warm, bx - 12.0, by - 12.0, 24.0, 24.0); }
            }
            i += 3;
        }
        c.global_alpha(1.0);
        c.comp("source-over");
        Self::draw_signs(c, ly, true, lx_c, t);
        Self::draw_dust(c, lay, t, lx_c);
        c.restore();
    }
    fn draw_front_at(&self, c: &mut Ctx, ly: &Layers, cam_x: f32) {
        let t = self.t;
        c.save();
        for fp in FRONT_P {
            let sx = fp - cam_x * P_FRONT;
            if sx > W + 10.0 || sx + FP_W < -10.0 { continue; }
            let d = (sx + FP_W / 2.0 - W / 2.0).abs();
            let a = clamp((d - 430.0) / 160.0, 0.0, 1.0);
            if a <= 0.0 { continue; }
            c.global_alpha(a);
            c.draw_image(ly.front_pillar, sx, -40.0);
        }
        c.global_alpha(1.0);
        draw_haze(c, ly.haze1, t * 18.0 + cam_x * 1.3, -30.0, 190.0, 0.16);
        c.draw_image_wh(ly.vig, -M, -M / 2.0, W + 2.0 * M, H + M);
        c.restore();
    }

    fn stage_ensure(&mut self, c: &mut Ctx) {
        if self.stage.l.is_some() { return; }
        let lay = layout();
        let l = build(c, &lay);
        self.stage.l = Some(l);
        self.stage.lay = Some(lay);
    }
    fn cam_round(&self) -> f32 { self.cam.x.round() }

    /// which map this fight is on (re-chosen when a new fight starts)
    pub fn stage_current(&mut self) -> &'static str {
        if matches!(self.state, "title" | "howto" | "roster") { return "cave"; }
        let key = self.fight_seq;
        if key != self.stage.fight_key || self.stage.chosen.is_empty() {
            self.stage.fight_key = key;
            let want = self.settings.stage.as_str();
            self.stage.chosen = if want == "random" { MAP_ORDER[(rnd() * MAP_ORDER.len() as f32) as usize % MAP_ORDER.len()] }
                else if want == "ladder" { MAP_ORDER[self.ladder_index % MAP_ORDER.len()] }
                else { MAP_ORDER.iter().copied().find(|m| *m == want).unwrap_or("cave") };
        }
        self.stage.chosen
    }

    /// the place the next ladder fight will be in, for the menus before it
    pub fn stage_preview(&self) -> &'static str {
        match self.settings.stage.as_str() { "random" => "cave", "ladder" => MAP_ORDER[self.ladder_index % MAP_ORDER.len()], w => MAP_ORDER.iter().copied().find(|m| *m == w).unwrap_or("cave") }
    }
    pub fn stage_on_round(&mut self) {}

    pub fn stage_draw_back(&mut self, c: &mut Ctx) {
        let id = self.stage_current();
        if id != "cave" { self.map_draw_back(c, id); return; }
        self.stage_ensure(c);
        let st = std::mem::take(&mut self.stage);
        let cx = self.cam_round();
        self.draw_back_at(c, st.lay.as_ref().unwrap(), st.l.as_ref().unwrap(), cx);
        self.stage = st;
    }
    /// called inside the world transform: undo it and draw the floor in screen space
    pub fn stage_draw_mid(&mut self, c: &mut Ctx) {
        let id = self.stage_current();
        let cx = self.cam_round();
        c.save(); c.translate(cx, 0.0);
        if id != "cave" { map_floor(c, id, cx, self.t); } else {
            self.stage_ensure(c);
            let st = std::mem::take(&mut self.stage);
            self.draw_floor(c, st.lay.as_ref().unwrap(), st.l.as_ref().unwrap(), cx);
            self.stage = st;
        }
        c.restore();
    }
    pub fn stage_draw_front(&mut self, c: &mut Ctx) {
        let id = self.stage_current();
        let cx = self.cam_round();
        if id != "cave" { self.map_draw_front(c, id, cx); return; }
        self.stage_ensure(c);
        let st = std::mem::take(&mut self.stage);
        self.draw_front_at(c, st.l.as_ref().unwrap(), cx);
        self.stage = st;
    }
    /// the drifting cave behind every menu screen
    pub fn stage_draw_menu_backdrop(&mut self, c: &mut Ctx) {
        if self.draw_menu_set(c) { c.fill_style("rgba(6,7,11,0.30)"); c.fill_rect(0.0, 0.0, W, H); return; }
        self.stage_ensure(c);
        let st = std::mem::take(&mut self.stage);
        let cam_x = CAM_MAX / 2.0 + (self.t * 0.07).sin() * (CAM_MAX / 2.0);
        let (lay, ly) = (st.lay.as_ref().unwrap(), st.l.as_ref().unwrap());
        c.save();
        self.draw_back_at(c, lay, ly, cam_x);
        self.draw_floor(c, lay, ly, cam_x);
        self.draw_front_at(c, ly, cam_x);
        c.fill_style("rgba(6,7,11,0.36)"); c.fill_rect(-60.0, -60.0, W + 120.0, H + 120.0);
        c.restore();
        self.stage = st;
    }

    // ---------------------------------------------------------------- the six extra maps
    fn map_layers(&mut self, c: &mut Ctx, id: &'static str) -> (Img, Img, Img) {
        if let Some((_, m)) = self.stage.maps.iter().find(|(k, _)| *k == id) { return (m.far, m.mid, m.vig); }
        let far = img(c, FAR_W, H); c.begin_offscreen(far, true); map_far(c, id, &mut Rng::new(id.len() as u32 * 977 + 13)); c.end_offscreen();
        let mid = img(c, MID_W, H); c.begin_offscreen(mid, true); map_mid(c, id, &mut Rng::new(id.len() as u32 * 131 + 7)); c.end_offscreen();
        let vig = img(c, W, H); c.begin_offscreen(vig, true);
        c.fill_style(rad(W / 2.0, H / 2.0, H * 0.35, W / 2.0, H / 2.0, H * 0.95).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.55)"));
        c.fill_rect(0.0, 0.0, W, H);
        c.end_offscreen();
        self.stage.maps.push((id, MapLayers { far, mid, vig }));
        (far, mid, vig)
    }
    fn map_draw_back(&mut self, c: &mut Ctx, id: &'static str) {
        let (far, mid, _) = self.map_layers(c, id);
        let cx = self.cam_round();
        c.draw_image(far, -M - (cx * P_FAR).round(), 0.0);
        c.draw_image(mid, -M - (cx * P_MID).round(), 0.0);
        map_anim_back(c, id, cx, self.t);
    }
    fn map_draw_front(&mut self, c: &mut Ctx, id: &'static str, cx: f32) {
        let (_, _, vig) = self.map_layers(c, id);
        if id == "summit" {
            c.fill_style("#08060a");
            for i in 0..14 { let x = ((i * 157) % 2200) as f32 - cx * 1.3 - 100.0; let h = 22.0 + (i % 3) as f32 * 10.0; c.begin_path(); c.circle(x, H + 10.0 - h, 30.0); c.fill(); }
        }
        c.draw_image(vig, 0.0, 0.0);
        self.stage_title(c);
    }
    /// The name of the place, while the round is being announced.
    pub fn stage_title(&mut self, c: &mut Ctx) {
        let id = self.stage_current(); if id == "cave" { return; }
        if self.state == "fight" && self.fight_phase == "intro" && self.phase_t < 1.6 {
            let a = (self.phase_t * 4.0).min(1.0) * ((1.6 - self.phase_t) * 3.0).min(1.0);
            let (name, sub) = map_name(id);
            c.save(); c.global_alpha(a); c.text_align("center"); c.text_baseline("alphabetic");
            fd(c, 30.0); c.fill_style("#fff"); c.fill_text(name, W / 2.0, 664.0);
            c.font("600 13px Arial"); c.fill_style("#cfd3da"); c.fill_text(sub, W / 2.0, 688.0);
            c.restore();
        }
    }
}

// ---------------------------------------------------------------- maps.js
pub const MAP_ORDER: [&str; 7] = ["cave", "rooftop", "dispensary", "mesa", "rave", "yacht", "summit"];
pub fn map_name(id: &str) -> (&'static str, &'static str) {
    match id {
        "rooftop" => ("THE PENTHOUSE ROOF", "NO HELICOPTERS WERE HARMED"),
        "dispensary" => ("THE DISPENSARY", "PLEASE HAVE ID READY"),
        "mesa" => ("SUNDOWN MESA", "THE COYOTES ARE WATCHING"),
        "rave" => ("WAREHOUSE RAVE", "THE BASS IS A HEALTH HAZARD"),
        "yacht" => ("THE SUPERYACHT", "INTERNATIONAL WATERS, INTERNATIONAL RULES"),
        "summit" => ("THE SUMMIT HALL", "THE PRESS IS ROLLING"),
        _ => ("THE CAVE", ""),
    }
}
fn grad(y0: f32, y1: f32, stops: &[(f32, &str)]) -> Style { let mut g = lin(0.0, y0, 0.0, y1); for (o, c) in stops { g.add_stop(*o, *c); } g }
fn rect(q: &mut Ctx, col: &str, x: f32, y: f32, w: f32, h: f32) { q.fill_style(col); q.fill_rect(x, y, w, h); }
fn glow(q: &mut Ctx, x: f32, y: f32, r: f32, col: femtovg::Color) {
    q.fill_style(rad(x, y, 0.0, x, y, r).stop(0.0, col).stop(1.0, "rgba(0,0,0,0)")); q.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
}
fn persp(c: &mut Ctx, cam_x: f32, hz: f32, top: f32, cols: &[(f32, &str)], lines: bool, line_col: &str, spacing: f32) {
    c.fill_style(grad(hz, H, cols)); c.fill_rect(-M, hz, W + 2.0 * M, H - hz + M);
    if !lines { return; }
    c.stroke_style(line_col); c.line_width(2.0);
    let sp = spacing;
    let mut wx = -sp * 2.0;
    while wx < 2000.0 + sp * 2.0 {
        let sx = wx - cam_x; let bx = W / 2.0 + (sx - W / 2.0) * 1.9;
        c.begin_path(); c.move_to(W / 2.0 + (sx - W / 2.0) * 0.62, top); c.line_to(bx, H + M); c.stroke();
        wx += sp;
    }
    for i in 1..6 { let y = top + (H - top) * (i as f32 / 6.0).powf(1.6); c.begin_path(); c.move_to(-M, y); c.line_to(W + M, y); c.stroke(); }
}
fn map_far(q: &mut Ctx, id: &str, r: &mut Rng) {
    match id {
        "rooftop" => {
            q.fill_style(grad(0.0, 520.0, &[(0.0, "#060a1c"), (0.6, "#16204a"), (1.0, "#3a2f5c")])); q.fill_rect(0.0, 0.0, FAR_W, H);
            for _ in 0..160 { q.global_alpha(0.3 + r.f() * 0.7); let (a, b) = (r.f(), r.f()); rect(q, "#fff", a * FAR_W, b * 330.0, 2.0, 2.0); }
            q.global_alpha(1.0); q.fill_style("#f4f1dc"); q.begin_path(); q.circle(FAR_W * 0.78, 110.0, 44.0); q.fill();
            q.fill_style("#16204a"); q.begin_path(); q.circle(FAR_W * 0.78 + 16.0, 100.0, 40.0); q.fill();
            let mut x = 0.0;
            while x < FAR_W {
                let (w, h) = (40.0 + r.f() * 70.0, 90.0 + r.f() * 200.0);
                rect(q, "#151a33", x, 520.0 - h, w, h);
                let mut wy = 520.0 - h + 10.0;
                while wy < 510.0 { let mut wx = x + 6.0; while wx < x + w - 6.0 { if r.f() < 0.3 { let col = if r.f() < 0.5 { "#ffd98a" } else { "#9fc4ff" }; rect(q, col, wx, wy, 5.0, 7.0); } wx += 11.0; } wy += 14.0; }
                x += w + 4.0;
            }
        }
        "dispensary" => {
            q.fill_style(grad(0.0, H, &[(0.0, "#14231a"), (1.0, "#0a120d")])); q.fill_rect(0.0, 0.0, FAR_W, H);
            let mut x = 0.0; while x < FAR_W { rect(q, "rgba(255,255,255,0.025)", x, 0.0, 22.0, H); x += 46.0; }
        }
        "mesa" => {
            q.fill_style(grad(0.0, 500.0, &[(0.0, "#2b1748"), (0.45, "#c2456b"), (0.8, "#ff9a4d"), (1.0, "#ffd38a")])); q.fill_rect(0.0, 0.0, FAR_W, H);
            q.fill_style("#fff1b8"); q.begin_path(); q.circle(FAR_W * 0.55, 470.0, 90.0); q.fill();
            q.fill_style("#7a2f4c");
            q.begin_path(); q.move_to(0.0, 500.0);
            let mut x: f32 = 0.0;
            while x <= FAR_W { q.line_to(x, 430.0 - ((x * 0.006 + 1.0).sin() * 110.0).max(0.0) - if x % 300.0 < 200.0 { 20.0 } else { 0.0 }); x += 30.0; }
            q.line_to(FAR_W, 500.0); q.fill();
        }
        "rave" => {
            q.fill_style("#07060c"); q.fill_rect(0.0, 0.0, FAR_W, H);
            let mut x = 0.0; while x < FAR_W { rect(q, "#14121e", x, 0.0, 8.0, 480.0); x += 120.0; }
            let mut y = 60.0; while y < 480.0 { rect(q, "#14121e", 0.0, y, FAR_W, 6.0); y += 90.0; }
        }
        "yacht" => {
            q.fill_style(grad(0.0, 420.0, &[(0.0, "#3b2a6a"), (0.5, "#ff6f61"), (1.0, "#ffcf7a")])); q.fill_rect(0.0, 0.0, FAR_W, 420.0);
            q.fill_style("#fff3c4"); q.begin_path(); q.circle(FAR_W * 0.4, 380.0, 70.0); q.fill();
            q.fill_style(grad(410.0, H, &[(0.0, "#ff8f6b"), (0.25, "#2a4d7a"), (1.0, "#0f2240")])); q.fill_rect(0.0, 410.0, FAR_W, H - 410.0);
            q.fill_style("#3a2d4a"); q.begin_path(); q.move_to(FAR_W * 0.75, 412.0); q.quad_to(FAR_W * 0.82, 360.0, FAR_W * 0.9, 412.0); q.fill();
        }
        _ => {
            q.fill_style(grad(0.0, H, &[(0.0, "#2a1f18"), (1.0, "#120c08")])); q.fill_rect(0.0, 0.0, FAR_W, H);
            q.fill_style("rgba(255,214,140,0.12)"); let mut x = 60.0; while x < FAR_W { q.begin_path(); q.arc(x, 0.0, 90.0, 0.0, PI); q.fill(); x += 220.0; }
        }
    }
}
fn map_mid(q: &mut Ctx, id: &str, r: &mut Rng) {
    match id {
        "rooftop" => {
            let mut x = -20.0;
            while x < MID_W {
                let (w, h) = (120.0 + r.f() * 120.0, 220.0 + r.f() * 220.0);
                q.fill_style(grad(500.0 - h, 500.0, &[(0.0, "#232a4a"), (1.0, "#0d1024")])); q.fill_rect(x, 500.0 - h, w, h);
                let mut wy = 500.0 - h + 16.0;
                while wy < 490.0 { let mut wx = x + 10.0; while wx < x + w - 12.0 { if r.f() < 0.38 { let col = if r.f() < 0.6 { "#ffcf6b" } else { "#7fb0ff" }; rect(q, col, wx, wy, 9.0, 12.0); } wx += 18.0; } wy += 22.0; }
                if r.f() < 0.5 { rect(q, "#0d1024", x + w / 2.0 - 2.0, 500.0 - h - 60.0, 4.0, 60.0); }
                x += w + 30.0 + r.f() * 60.0;
            }
            rect(q, "#2a2d38", 0.0, 470.0, MID_W, 40.0); rect(q, "#3b3f4d", 0.0, 466.0, MID_W, 6.0);
            let mut x = 30.0;
            while x < MID_W { rect(q, "#5c616e", x, 420.0, 90.0, 50.0); rect(q, "#454955", x + 8.0, 428.0, 74.0, 34.0); for k in 0..4 { rect(q, "#2b2e37", x + 12.0, 432.0 + k as f32 * 8.0, 66.0, 3.0); } x += 260.0; }
        }
        "dispensary" => {
            let jar = ["#39ff6a", "#ffd34d", "#b04dff", "#ff7ab8", "#9fe3ff", "#ff8a2a"];
            for s in 0..3 {
                let x0 = 60.0 + s as f32 * 560.0;
                rect(q, "#3a2616", x0, 130.0, 440.0, 340.0); rect(q, "#24170d", x0 + 10.0, 140.0, 420.0, 320.0);
                for row in 0..4 {
                    let y = 150.0 + row as f32 * 80.0; rect(q, "#5a3a20", x0 + 10.0, y + 62.0, 420.0, 8.0);
                    for j in 0..7 {
                        let jx = x0 + 24.0 + j as f32 * 58.0; let col = jar[(row * 7 + j + s) % jar.len()];
                        q.fill_style("rgba(220,240,230,0.25)"); q.fill_rect(jx, y + 18.0, 40.0, 44.0);
                        q.fill_style(col); q.global_alpha(0.75); q.fill_rect(jx + 4.0, y + 34.0, 32.0, 26.0); q.global_alpha(1.0);
                        rect(q, "#1c1c1c", jx - 2.0, y + 12.0, 44.0, 8.0); rect(q, "#fff", jx + 8.0, y + 40.0, 24.0, 10.0);
                    }
                }
            }
            rect(q, "#2b1b10", 0.0, 400.0, MID_W, 90.0); rect(q, "#6b4a2a", 0.0, 396.0, MID_W, 10.0);
            rect(q, "rgba(160,230,255,0.15)", 0.0, 340.0, MID_W, 56.0);
        }
        "mesa" => {
            q.fill_style("#4a1f2e");
            for m in [(80.0, 260.0, 330.0), (700.0, 380.0, 260.0), (1300.0, 300.0, 300.0)] {
                q.begin_path(); q.move_to(m.0, 500.0); q.line_to(m.0 + 40.0, m.2); q.line_to(m.0 + m.1 - 40.0, m.2); q.line_to(m.0 + m.1, 500.0); q.fill();
            }
            for i in 0..6 {
                let (x, h) = (140.0 + i as f32 * 280.0 + r.f() * 80.0, 90.0 + r.f() * 70.0);
                q.fill_style("#2b3d26"); q.fill_rect(x, 500.0 - h, 18.0, h);
                q.fill_rect(x - 24.0, 500.0 - h * 0.6, 24.0, 12.0); q.fill_rect(x - 24.0, 500.0 - h * 0.85, 12.0, h * 0.25 + 12.0);
                q.fill_rect(x + 18.0, 500.0 - h * 0.45, 22.0, 12.0); q.fill_rect(x + 28.0, 500.0 - h * 0.7, 12.0, h * 0.25 + 12.0);
            }
        }
        "rave" => {
            let cx = MID_W / 2.0;
            rect(q, "#191624", cx - 260.0, 300.0, 520.0, 180.0); rect(q, "#24203a", cx - 270.0, 290.0, 540.0, 14.0);
            for s in [-1.0, 1.0] {
                for k in 0..3 {
                    let (x, y) = (cx + s * 420.0 - 70.0, 220.0 + k as f32 * 90.0);
                    rect(q, "#121018", x, y, 140.0, 86.0); q.stroke_style("#2b2838"); q.line_width(4.0); q.stroke_rect(x, y, 140.0, 86.0);
                    q.fill_style("#05040a"); q.begin_path(); q.circle(x + 70.0, y + 43.0, 32.0); q.fill(); q.stroke_style("#3a3650"); q.stroke();
                }
            }
            q.fill_style("#0c0a14");
            for _ in 0..40 { let (x, s) = (r.f() * MID_W, 0.8 + r.f() * 0.4); q.begin_path(); q.circle(x, 455.0 - 40.0 * s, 14.0 * s); q.fill(); q.fill_rect(x - 18.0 * s, 455.0 - 28.0 * s, 36.0 * s, 60.0); }
        }
        "yacht" => {
            rect(q, "#e9e4da", 0.0, 300.0, MID_W, 170.0);
            let mut x = 40.0; while x < MID_W { rect(q, "#1b2a3e", x, 330.0, 120.0, 60.0); rect(q, "rgba(255,207,122,0.35)", x + 6.0, 336.0, 50.0, 48.0); x += 160.0; }
            rect(q, "#c9c2b4", 0.0, 296.0, MID_W, 8.0); rect(q, "#b8b1a3", 0.0, 460.0, MID_W, 12.0);
            q.stroke_style("#d8dee6"); q.line_width(5.0);
            let mut y = 430.0; while y <= 470.0 { q.begin_path(); q.move_to(0.0, y); q.line_to(MID_W, y); q.stroke(); y += 20.0; }
            let mut x = 0.0; while x < MID_W { q.begin_path(); q.move_to(x, 420.0); q.line_to(x, 480.0); q.stroke(); x += 90.0; }
            let mut x = 300.0;
            while x < MID_W {
                q.stroke_style("#ff5a3c"); q.line_width(12.0); q.begin_path(); q.circle(x, 445.0, 26.0); q.stroke();
                q.stroke_style("#fff"); for k in 0..4 { let a = k as f32 * PI / 2.0; q.begin_path(); q.arc(x, 445.0, 26.0, a, a + 0.4); q.stroke(); }
                x += 700.0;
            }
        }
        _ => {
            let flag_cols = [["#2457b8", "#fff", "#c8102e"], ["#1d8a4a", "#fff", "#e07a1f"], ["#111", "#d00", "#f6c200"], ["#5aa0e0", "#fff", "#5aa0e0"], ["#8a1538", "#fff", "#8a1538"], ["#007a5e", "#f6c200", "#c8102e"]];
            for i in 0..8 {
                let x = 70.0 + i as f32 * 200.0; let f = flag_cols[i % flag_cols.len()];
                rect(q, "#3a2b1e", x + 70.0, 60.0, 6.0, 410.0);
                for k in 0..3 { rect(q, f[k], x, 80.0 + k as f32 * 40.0, 70.0, 40.0); }
                rect(q, "rgba(0,0,0,0.2)", x + 50.0, 80.0, 20.0, 120.0);
            }
            for i in 0..5 {
                let x = 160.0 + i as f32 * 340.0;
                q.fill_style(grad(0.0, 480.0, &[(0.0, "#d8c6a4"), (1.0, "#8a7656")])); q.fill_rect(x, 30.0, 50.0, 450.0);
                rect(q, "#e6d8bc", x - 8.0, 30.0, 66.0, 16.0); rect(q, "#e6d8bc", x - 8.0, 464.0, 66.0, 16.0);
            }
            rect(q, "#5a1420", MID_W / 2.0 - 60.0, 360.0, 120.0, 120.0); rect(q, "#7a1c2c", MID_W / 2.0 - 70.0, 350.0, 140.0, 14.0);
            q.fill_style("#d4af37"); q.begin_path(); q.circle(MID_W / 2.0, 410.0, 22.0); q.fill();
        }
    }
}
/// animated bits drawn over the map's back layers (searchlights, neon, lasers, press flashes)
fn map_anim_back(c: &mut Ctx, id: &str, cam_x: f32, t: f32) {
    match id {
        "rooftop" => {
            c.save(); c.comp("lighter");
            for (i, s) in [(200.0, 0.35, 0.7), (1500.0, -0.25, 0.9)].iter().enumerate() {
                let bx = s.0 - cam_x * P_MID; let a = s.1 + (t * s.2 + i as f32).sin() * 0.55;
                c.save(); c.translate(bx, 520.0); c.rotate(a);
                c.fill_style(lin(0.0, 0.0, 0.0, -900.0).stop(0.0, "rgba(200,220,255,0.28)").stop(1.0, "rgba(200,220,255,0)"));
                c.begin_path(); c.move_to(-14.0, 0.0); c.line_to(-120.0, -900.0); c.line_to(120.0, -900.0); c.line_to(14.0, 0.0); c.fill(); c.restore();
            }
            c.restore();
            if (t * 3.0).sin() > 0.6 { for i in 0..5 { let x = (i * 433 + 120) as f32 - cam_x * P_MID; glow(c, x, 140.0 + (i % 3) as f32 * 40.0, 10.0, rgba(255.0, 40.0, 40.0, 0.9)); } }
        }
        "dispensary" => {
            let x = 1000.0 - cam_x * P_MID; let on = (t * 7.0).sin() > -0.85;
            c.save(); c.text_align("center"); c.text_baseline("middle");
            fd(c, 64.0); c.shadow_blur(if on { 30.0 } else { 0.0 }); c.shadow_color("#39ff6a");
            c.fill_style(if on { "#b8ffcc" } else { "#2f4a37" }); c.fill_text("OPEN", x - 70.0, 70.0);
            c.shadow_color("#ff2bd6"); c.fill_style("#ffc2f2"); c.fill_text("4:20", x + 110.0, 70.0);
            c.restore();
        }
        "rave" => {
            let beat = (1.0 - ((t * 2.1) % 1.0) * 3.0).max(0.0);
            c.save(); c.comp("lighter");
            let cx = MID_W / 2.0 - M - cam_x * P_MID;
            let cols = [(57.0, 255.0, 106.0), (255.0, 43.0, 214.0), (77.0, 182.0, 255.0)];
            for i in 0..9 {
                let fi = i as f32;
                let a = PI / 2.0 + (t * (0.8 + fi * 0.13) + fi).sin() * 1.1;
                let col = cols[i % 3];
                c.stroke_style(rgba(col.0, col.1, col.2, 0.35 + 0.4 * beat)); c.line_width(3.0);
                c.begin_path(); c.move_to(cx + (fi - 4.0) * 30.0, 300.0); c.line_to(cx + (fi - 4.0) * 30.0 + a.cos() * 1600.0, 300.0 + a.sin() * 1600.0); c.stroke();
            }
            glow(c, cx, 300.0, 200.0, rgba(176.0, 77.0, 255.0, 0.25 + 0.3 * beat));
            c.comp("source-over"); c.fill_style("#0c0a14");
            for i in 0..26 {
                let x = ((i * 97) as f32 % MID_W) - M - cam_x * P_MID; let b = (t * 4.2 + i as f32).sin().abs() * 10.0;
                c.begin_path(); c.circle(x, 405.0 - b, 13.0); c.fill();
                if i % 3 == 0 { c.fill_rect(x + 8.0, 360.0 - b * 2.0, 5.0, 44.0); }
            }
            c.restore();
            if beat > 0.85 { c.fill_style("rgba(255,255,255,0.05)"); c.fill_rect(-M, -M, W + 2.0 * M, H + 2.0 * M); }
        }
        "yacht" => {
            c.save(); c.global_alpha(0.5); c.fill_style("#ffe0a0");
            for i in 0..30 { let x = (((i * 59) as f32 + t * 20.0 * (1 + i % 3) as f32) % FAR_W) - M - cam_x * P_FAR; c.fill_rect(x, 420.0 + (i % 5) as f32 * 6.0, 18.0 + (i % 4) as f32 * 6.0, 2.0); }
            c.global_alpha(1.0); c.stroke_style("#1b1b24"); c.line_width(3.0);
            for i in 0..3 {
                let fi = i as f32;
                let x = ((t * 40.0 + fi * 400.0) % 1800.0) - 200.0 - cam_x * 0.3; let y = 120.0 + fi * 50.0 + (t * 2.0 + fi).sin() * 10.0; let f = (t * 8.0 + fi).sin() * 8.0;
                c.begin_path(); c.move_to(x - 16.0, y + f); c.quad_to(x - 8.0, y - 6.0, x, y); c.quad_to(x + 8.0, y - 6.0, x + 16.0, y + f); c.stroke();
            }
            c.restore();
        }
        "summit" => {
            for i in 0..12 {
                let fi = i as f32;
                let ph = (t * (0.7 + (i % 5) as f32 * 0.21) + fi * 0.37) % 1.0;
                if ph > 0.06 { continue; }
                let x = ((i * 173) as f32 % MID_W) - M - cam_x * P_MID; let y = 420.0 + (i % 3) as f32 * 20.0;
                glow(c, x, y, 60.0, rgba(255.0, 255.0, 255.0, 0.9 - ph * 12.0));
            }
        }
        _ => {}
    }
}
/// the map's floor in screen space (and anything that sits on it, behind the fighters)
fn map_floor(c: &mut Ctx, id: &str, cam_x: f32, t: f32) {
    match id {
        "rooftop" => {
            persp(c, cam_x, 500.0, 500.0, &[(0.0, "#3a3d48"), (1.0, "#1d1f26")], true, "rgba(255,255,255,0.05)", 220.0);
            let cx = 1000.0 - cam_x;
            c.save(); c.stroke_style("rgba(255,214,77,0.55)"); c.line_width(6.0);
            c.begin_path(); c.ellipse(cx, 640.0, 300.0, 60.0, 0.0, 0.0, TAU, false); c.stroke();
            c.fill_style("rgba(255,214,77,0.5)"); fd(c, 70.0); c.text_align("center"); c.text_baseline("alphabetic");
            c.save(); c.translate(cx, 660.0); c.scale(1.0, 0.35); c.fill_text("H", 0.0, 0.0); c.restore();
            c.restore();
        }
        "dispensary" => {
            persp(c, cam_x, 490.0, 490.0, &[(0.0, "#2a3a2e"), (1.0, "#121a14")], false, "", 160.0);
            c.save();
            for r in 0..6 {
                let y0 = 490.0 + (H - 490.0) * (r as f32 / 6.0).powf(1.5); let y1 = 490.0 + (H - 490.0) * ((r + 1) as f32 / 6.0).powf(1.5);
                for col in -2..22 {
                    if (r + col) % 2 != 0 { continue; }
                    let wx = col as f32 * 110.0 - cam_x;
                    let (f0, f1) = (0.62 + 1.28 * (y0 - 490.0) / (H - 490.0), 0.62 + 1.28 * (y1 - 490.0) / (H - 490.0));
                    let p = |x: f32, f: f32| W / 2.0 + (x - W / 2.0) * f;
                    c.fill_style("rgba(240,240,230,0.08)");
                    c.begin_path(); c.move_to(p(wx, f0), y0); c.line_to(p(wx + 110.0, f0), y0); c.line_to(p(wx + 110.0, f1), y1); c.line_to(p(wx, f1), y1); c.fill();
                }
            }
            c.restore();
        }
        "mesa" => {
            persp(c, cam_x, 496.0, 496.0, &[(0.0, "#c9824a"), (1.0, "#7a4426")], false, "", 160.0);
            c.fill_style("rgba(80,40,20,0.25)");
            for i in 0..40 { let wx = ((i * 211) % 2000) as f32; let sx = wx - cam_x; let y = 520.0 + ((i * 37) % 180) as f32; c.fill_rect(W / 2.0 + (sx - W / 2.0) * (0.7 + (y - 496.0) / 200.0), y, 6.0, 3.0); }
            let fx = 1000.0 - cam_x;
            glow(c, fx, 560.0, 160.0 + (t * 13.0).sin() * 10.0, rgba(255.0, 140.0, 40.0, 0.35));
            c.fill_style("#4a2a14"); c.fill_rect(fx - 40.0, 560.0, 80.0, 10.0);
            for i in 0..3 {
                let fi = i as f32;
                let h = 40.0 + (t * 11.0 + fi * 2.0).sin() * 10.0;
                c.fill_style(["#ff5a1f", "#ffb347", "#fff1b8"][i]);
                c.begin_path(); c.move_to(fx - 26.0 + fi * 8.0, 562.0); c.quad_to(fx + (t * 9.0 + fi).sin() * 8.0, 562.0 - h * (1.4 - fi * 0.3), fx + 26.0 - fi * 8.0, 562.0); c.fill();
            }
            let tw = ((t * 140.0) % 2600.0) - 300.0 - cam_x;
            c.save(); c.translate(tw, 560.0 - (t * 4.0).sin().abs() * 30.0); c.rotate(t * 5.0);
            c.stroke_style("#8a6a3a"); c.line_width(2.0);
            for i in 0..6 { let a = i as f32; c.begin_path(); c.arc(0.0, 0.0, 22.0, a, a + 2.4); c.stroke(); }
            c.restore();
        }
        "rave" => persp(c, cam_x, 490.0, 490.0, &[(0.0, "#15121f"), (1.0, "#07060c")], true, "rgba(176,77,255,0.12)", 160.0),
        "yacht" => {
            persp(c, cam_x, 480.0, 480.0, &[(0.0, "#a56a3c"), (1.0, "#5e3a20")], false, "", 160.0);
            c.stroke_style("rgba(40,20,10,0.45)"); c.line_width(2.0);
            for i in 1..14 { let y = 480.0 + (H - 480.0) * (i as f32 / 14.0).powf(1.4); c.begin_path(); c.move_to(-M, y); c.line_to(W + M, y); c.stroke(); }
        }
        _ => {
            persp(c, cam_x, 486.0, 486.0, &[(0.0, "#4a1018"), (1.0, "#22070b")], false, "", 160.0);
            c.fill_style("rgba(212,175,55,0.35)"); c.fill_rect(-M, 486.0, W + 2.0 * M, 4.0);
            let cx = 1000.0 - cam_x; c.fill_style("rgba(160,20,40,0.5)");
            c.begin_path(); c.move_to(cx - 140.0, 490.0); c.line_to(cx + 140.0, 490.0); c.line_to(cx + 420.0, H + M); c.line_to(cx - 420.0, H + M); c.fill();
        }
    }
}
