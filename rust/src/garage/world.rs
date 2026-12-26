// HIGH OFFICE — THE GARAGE: the man cave (port of js/garage/world.js).
// Procedural textures (drawn with the 2D canvas, sampled by GL), furniture, lights, colliders,
// interactables and item billboards. Room: x -8..8, z -6..6, ceiling 3.4 m; the roll-up door is on z = -6.
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use glow::HasContext;

use super::engine::*;
use crate::gfx::{hsl, hsla, lin, rad, Ctx, Img};

const OL: &str = "#12151c";
const RW: f32 = 8.0; const RD: f32 = 6.0; const RH: f32 = 3.4;

/// The browser version's seeded LCG.
struct Lcg(u32);
impl Lcg {
    fn new(seed: u32) -> Lcg { Lcg(if seed == 0 { 1 } else { seed }) }
    fn r(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); self.0 as f32 / 4294967296.0 }
}
fn rr(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, r: f32) { c.begin_path(); c.round_rect(x, y, w, h, r); c.close_path(); }
fn speck(c: &mut Ctx, w: f32, h: f32, n: usize, r: &mut Lcg, cols: &[&str], smin: f32, smax: f32) {
    for _ in 0..n {
        let col = cols[((r.r() * cols.len() as f32) as usize).min(cols.len() - 1)];
        c.fill_style(col);
        let s = smin + r.r() * (smax - smin);
        let (x, y) = (r.r() * w, r.r() * h);
        c.fill_rect(x, y, s, s);
    }
}
fn line(c: &mut Ctx, a: f32, b: f32, x: f32, y: f32) { c.begin_path(); c.move_to(a, b); c.line_to(x, y); c.stroke(); }

// ---------------------------------------------------------------- textures
fn t_concrete(c: &mut Ctx, w: f32, h: f32) {
    let mut r = Lcg::new(11); c.fill_style("#77756f"); c.fill_rect(0.0, 0.0, w, h);
    speck(c, w, h, 9000, &mut r, &["rgba(0,0,0,0.08)", "rgba(255,255,255,0.06)", "rgba(60,50,40,0.1)"], 1.0, 3.0);
    for _ in 0..7 {
        let (x0, y0, x1, y1, rr1) = (r.r() * w, r.r() * h, r.r() * w, r.r() * h, 30.0 + r.r() * 70.0);
        c.fill_style(rad(x0, y0, 2.0, x1, y1, rr1).stop(0.0, "rgba(20,18,16,0.35)").stop(1.0, "rgba(20,18,16,0)"));
        c.fill_rect(0.0, 0.0, w, h);
    }
    c.stroke_style("rgba(30,28,26,0.35)"); c.line_width(1.5);
    for _ in 0..5 {
        let (mut x, mut y) = (r.r() * w, r.r() * h);
        c.begin_path(); c.move_to(x, y);
        for _ in 0..8 { x += (r.r() - 0.5) * 40.0; y += r.r() * 30.0; c.line_to(x, y); }
        c.stroke();
    }
    c.stroke_style("rgba(0,0,0,0.25)"); c.line_width(3.0); c.stroke_rect(0.0, 0.0, w, h); // slab joints
}
fn t_block(c: &mut Ctx, w: f32, h: f32) {
    let mut r = Lcg::new(7); c.fill_style("#6e7279"); c.fill_rect(0.0, 0.0, w, h);
    let (bw, bh) = (w / 5.0, h / 10.0);
    for row in 0..10 { for col in -1..6 {
        let x = col as f32 * bw + (row % 2) as f32 * bw / 2.0; let y = row as f32 * bh; let v = 128.0 + r.r() * 16.0;
        c.fill_style(format!("rgb({},{},{})", v - 6.0, v, v + 10.0)); c.fill_rect(x + 3.0, y + 3.0, bw - 6.0, bh - 6.0);
    } }
    speck(c, w, h, 3000, &mut r, &["rgba(0,0,0,0.07)", "rgba(255,255,255,0.05)"], 1.0, 2.0);
    c.fill_style(lin(0.0, h * 0.75, 0.0, h).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(10,10,14,0.35)")); c.fill_rect(0.0, 0.0, w, h);
}
fn t_ceiling(c: &mut Ctx, w: f32, h: f32) { let mut r = Lcg::new(3); c.fill_style("#2b2d33"); c.fill_rect(0.0, 0.0, w, h); speck(c, w, h, 3000, &mut r, &["rgba(0,0,0,0.2)", "rgba(255,255,255,0.04)"], 1.0, 3.0); }
fn t_door(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#9da3ab"); c.fill_rect(0.0, 0.0, w, h);
    for i in 0..5 {
        let y = i as f32 * h / 5.0;
        c.fill_style(lin(0.0, y, 0.0, y + h / 5.0).stop(0.0, "#b7bcc3").stop(0.5, "#9da3ab").stop(1.0, "#6d737b"));
        c.fill_rect(0.0, y, w, h / 5.0); c.fill_style("#3d4249"); c.fill_rect(0.0, y + h / 5.0 - 3.0, w, 3.0);
        for k in 1..4 { c.fill_style("rgba(0,0,0,0.12)"); c.fill_rect(0.0, y + k as f32 * h / 20.0, w, 2.0); }
    }
    let mut r = Lcg::new(5); speck(c, w, h, 1500, &mut r, &["rgba(80,60,40,0.12)", "rgba(0,0,0,0.08)"], 1.0, 4.0);
    c.fill_style("#2b2f36"); c.fill_rect(w / 2.0 - 30.0, h - 40.0, 60.0, 10.0);
}
fn t_wood(c: &mut Ctx, w: f32, h: f32) {
    let mut r = Lcg::new(9); c.fill_style("#6b4426"); c.fill_rect(0.0, 0.0, w, h);
    for i in 0..4 { let (a, b) = ((90.0 + r.r() * 30.0) as i32, (55.0 + r.r() * 20.0) as i32); c.fill_style(format!("rgba({a},{b},30,0.6)")); c.fill_rect(0.0, i as f32 * h / 4.0, w, h / 4.0 - 2.0); }
    c.stroke_style("rgba(40,22,10,0.35)");
    for _ in 0..60 {
        c.line_width(1.0 + r.r()); let y = r.r() * h;
        c.begin_path(); c.move_to(0.0, y);
        let (a, b, d) = ((r.r() - 0.5) * 10.0, (r.r() - 0.5) * 10.0, (r.r() - 0.5) * 6.0);
        c.bezier_to(w * 0.3, y + a, w * 0.6, y + b, w, y + d); c.stroke();
    }
}
fn t_fabric(c: &mut Ctx, w: f32, h: f32) {
    let mut r = Lcg::new(13); c.fill_style("#ffffff"); c.fill_rect(0.0, 0.0, w, h);
    let mut y = 0.0; while y < h { c.fill_style(format!("rgba(0,0,0,{})", 0.04 + r.r() * 0.05)); c.fill_rect(0.0, y, w, 1.0); y += 2.0; }
    speck(c, w, h, 2000, &mut r, &["rgba(0,0,0,0.08)", "rgba(255,255,255,0.2)"], 1.0, 2.0);
}
fn t_rug(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#5a1a22"); c.fill_rect(0.0, 0.0, w, h);
    c.stroke_style("#d9a441"); c.line_width(10.0); c.stroke_rect(18.0, 18.0, w - 36.0, h - 36.0);
    c.stroke_style("#1f3557"); c.line_width(16.0); c.stroke_rect(40.0, 40.0, w - 80.0, h - 80.0);
    let (cx, cy) = (w / 2.0, h / 2.0);
    for ring in (1..=6).rev() {
        c.fill_style(if ring % 2 == 1 { "#1f3557" } else { "#d9a441" }); c.begin_path();
        for i in 0..=16 { let a = i as f32 / 16.0 * TAU; let rr_ = ring as f32 * 30.0 * if i % 2 == 1 { 0.75 } else { 1.0 };
            let (x, y) = (cx + a.cos() * rr_ * 1.3, cy + a.sin() * rr_); if i == 0 { c.move_to(x, y) } else { c.line_to(x, y) } }
        c.fill();
    }
    let mut r = Lcg::new(17); speck(c, w, h, 6000, &mut r, &["rgba(0,0,0,0.12)", "rgba(255,255,255,0.05)"], 1.0, 2.0);
}
fn t_felt(c: &mut Ctx, w: f32, h: f32) { let mut r = Lcg::new(19); c.fill_style("#1f6b3c"); c.fill_rect(0.0, 0.0, w, h); speck(c, w, h, 4000, &mut r, &["rgba(0,0,0,0.1)", "rgba(255,255,255,0.05)"], 1.0, 2.0); }
fn t_pegboard(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#b48a5a"); c.fill_rect(0.0, 0.0, w, h);
    c.fill_style("rgba(40,25,10,0.6)");
    let mut y = 8.0; while y < h { let mut x = 8.0; while x < w { c.begin_path(); c.arc(x, y, 2.2, 0.0, TAU); c.fill(); x += 16.0; } y += 16.0; }
    c.fill_style("#c0392b"); rr(c, 40.0, 40.0, 20.0, 90.0, 6.0); c.fill(); c.fill_style("#9aa3ad"); c.fill_rect(44.0, 130.0, 12.0, 70.0); // screwdriver
    c.fill_style("#2c3e50"); c.fill_rect(110.0, 50.0, 16.0, 110.0); c.fill_style("#9aa3ad"); c.fill_rect(95.0, 40.0, 46.0, 24.0); // hammer
    c.stroke_style("#9aa3ad"); c.line_width(12.0); c.begin_path(); c.arc(220.0, 90.0, 34.0, 0.3, 5.9); c.stroke(); // wrench-ish ring
    c.fill_style("#f1c40f"); rr(c, 300.0, 50.0, 70.0, 50.0, 8.0); c.fill(); c.fill_style(OL); c.fill_rect(330.0, 100.0, 10.0, 60.0); // tape measure
    c.fill_style("#e67e22"); rr(c, 400.0, 40.0, 60.0, 120.0, 10.0); c.fill(); // drill
}
fn t_glass_fridge(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#0c1a26"); c.fill_rect(0.0, 0.0, w, h);
    c.fill_style(lin(0.0, 0.0, w, 0.0).stop(0.0, "rgba(160,220,255,0.35)").stop(0.5, "rgba(160,220,255,0.08)").stop(1.0, "rgba(160,220,255,0.3)")); c.fill_rect(0.0, 0.0, w, h);
    for s in 1..4 { c.fill_style("#d9eef9"); c.fill_rect(0.0, s as f32 * h / 4.0 - 3.0, w, 3.0); }
    c.stroke_style("#e6f6ff"); c.line_width(8.0); c.stroke_rect(4.0, 4.0, w - 8.0, h - 8.0);
}
fn t_jukebox(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#1a0f0a"); c.fill_rect(0.0, 0.0, w, h);
    for (i, col) in ["#ff2bd6", "#ffd34d", "#39ff6a", "#4db6ff"].iter().enumerate() {
        let rr_ = w * 0.42 - i as f32 * 14.0;
        c.stroke_style(*col); c.line_width(10.0); c.begin_path();
        c.arc(w / 2.0, h * 0.45, rr_, PI, TAU); c.line_to(w / 2.0 + rr_, h * 0.95);
        c.move_to(w / 2.0 - rr_, h * 0.45); c.line_to(w / 2.0 - rr_, h * 0.95); c.stroke();
    }
    c.fill_style("#ffe9b0"); c.font("bold 26px sans-serif"); c.text_align("center"); c.fill_text("TUNES", w / 2.0, h * 0.62);
}
fn t_sand(c: &mut Ctx, w: f32, h: f32) {
    let mut r = Lcg::new(31); c.fill_style("#d8c79a"); c.fill_rect(0.0, 0.0, w, h);
    speck(c, w, h, 3000, &mut r, &["#c2ad7a", "#efe0b6", "#a8946a", "#f6f0dc", "#8fb7c9", "#d97a5a"], 2.0, 6.0);
}
fn neon(c: &mut Ctx, text: &str, col: &str, w: f32, h: f32) {
    c.fill_style("#07070b"); rr(c, 4.0, 4.0, w - 8.0, h - 8.0, 18.0); c.fill();
    c.stroke_style("rgba(255,255,255,0.08)"); c.line_width(4.0); c.stroke();
    c.font(&format!("bold {}px sans-serif", (h * 0.5) as i32)); c.text_align("center"); c.text_baseline("middle");
    for k in (0..=4).rev() {
        c.shadow_color(col); c.shadow_blur(8.0 + k as f32 * 8.0);
        if k > 0 { c.fill_style(col); c.global_alpha(0.55); } else { c.fill_style("#ffffff"); c.global_alpha(1.0); }
        c.fill_text(text, w / 2.0, h / 2.0 + 2.0);
    }
    c.global_alpha(1.0); c.shadow_blur(0.0);
}
fn poster(c: &mut Ctx, kind: &str, w: f32, h: f32) {
    match kind {
        "logo" => {
            c.fill_style("#0b0c12"); c.fill_rect(0.0, 0.0, w, h);
            c.text_align("center"); c.font("bold 92px sans-serif"); c.shadow_blur(24.0);
            c.shadow_color("#39ff6a"); c.fill_style("#b8ffcc"); c.fill_text("HIGH", w / 2.0, 150.0);
            c.shadow_color("#ff2bd6"); c.fill_style("#ffc2f2"); c.fill_text("OFFICE", w / 2.0, 260.0);
            c.shadow_blur(0.0); c.fill_style("#ffd34d"); c.font("bold 26px sans-serif"); c.fill_text("THE MANCAVE LADDER", w / 2.0, 330.0);
            c.fill_style("#9aa3ad"); c.font("20px sans-serif"); c.fill_text("NOW SHOWING IN YOUR GARAGE", w / 2.0, 460.0);
        }
        "band" => {
            c.fill_style(lin(0.0, 0.0, 0.0, h).stop(0.0, "#ff6f3c").stop(1.0, "#5b1a6b")); c.fill_rect(0.0, 0.0, w, h);
            c.fill_style("#ffe14d"); c.begin_path(); c.arc(w / 2.0, h * 0.42, 120.0, 0.0, TAU); c.fill();
            c.fill_style("#1b1024"); for i in 0..6 { c.fill_rect(i as f32 * w / 6.0, h * 0.42 + (i as f32).sin() * 20.0, w / 6.0 - 6.0, 300.0); }
            c.text_align("center"); c.fill_style("#fff"); c.font("bold 52px sans-serif"); c.fill_text("THE DIPLOMATS", w / 2.0, 80.0);
            c.font("bold 26px sans-serif"); c.fill_text("LIVE AT THE SUMMIT", w / 2.0, 120.0); c.fill_text("ONE NIGHT ONLY • NO VETOES", w / 2.0, h - 30.0);
        }
        _ => {
            c.fill_style("#f2e8d5"); c.fill_rect(0.0, 0.0, w, h);
            c.fill_style("#c0392b"); c.fill_rect(0.0, 0.0, w, 110.0); c.fill_style("#fff"); c.font("bold 70px sans-serif"); c.text_align("center"); c.fill_text("VOTE", w / 2.0, 82.0);
            c.fill_style("#1f3557"); c.font("bold 150px sans-serif"); c.fill_text("NAPS", w / 2.0, 290.0);
            c.font("bold 30px sans-serif"); c.fill_text("A NAP IN EVERY OFFICE", w / 2.0, 360.0); c.font("22px sans-serif"); c.fill_text("PAID FOR BY THE COMMITTEE TO STAY HORIZONTAL", w / 2.0, h - 30.0);
        }
    }
}

// ---------------------------------------------------------------- snack and drink icons (-50..50 space, like the stash icons)
fn snack_art(c: &mut Ctx, id: &str, lw: f32, t: f32) {
    let txt = |c: &mut Ctx, s: &str, font: &str, x: f32, y: f32, mid: bool| { c.font(font); c.text_align("center"); c.text_baseline(if mid { "middle" } else { "alphabetic" }); c.fill_text(s, x, y); };
    match id {
        "chips" => {
            c.begin_path(); c.move_to(-34.0, -44.0); c.line_to(34.0, -44.0); c.line_to(30.0, 44.0); c.line_to(-30.0, 44.0); c.close_path();
            c.fill_style("#ffcf3a"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#d6332f"); c.fill_rect(-32.0, -14.0, 64.0, 26.0); c.fill_style("#fff"); txt(c, "CHIPZ", "bold 15px sans-serif", 0.0, -1.0, true);
            c.stroke_style(OL); c.line_width(lw * 0.6);
            let mut x = -30.0; while x <= 30.0 { line(c, x, -44.0, x + 3.0, -50.0); line(c, x, 44.0, x + 3.0, 50.0); x += 6.0; }
        }
        "pizza" => {
            c.begin_path(); c.move_to(0.0, 46.0); c.line_to(-40.0, -30.0); c.quad_to(0.0, -50.0, 40.0, -30.0); c.close_path();
            c.fill_style("#ffd36b"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#c98a3d"); c.begin_path(); c.move_to(-40.0, -30.0); c.quad_to(0.0, -50.0, 40.0, -30.0); c.line_to(36.0, -22.0); c.quad_to(0.0, -40.0, -36.0, -22.0); c.fill(); c.stroke();
            c.fill_style("#c0392b"); for (x, y) in [(-10.0, -10.0), (12.0, -6.0), (0.0, 14.0), (-18.0, -24.0)] { c.begin_path(); c.arc(x, y, 7.0, 0.0, TAU); c.fill(); }
        }
        "donut" => {
            c.fill_style("#d9a05b"); c.begin_path(); c.arc(0.0, 0.0, 42.0, 0.0, TAU); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#ff7ab8"); c.begin_path();
            for i in 0..=24 { let a = i as f32 / 24.0 * TAU; let r = 36.0 + (i % 2) as f32 * 4.0; if i == 0 { c.move_to(a.cos() * r, a.sin() * r) } else { c.line_to(a.cos() * r, a.sin() * r) } }
            c.fill();
            c.fill_style("#0b0c12"); c.begin_path(); c.arc(0.0, 0.0, 12.0, 0.0, TAU); c.fill(); c.stroke();
            let cs = ["#fff", "#4db6ff", "#ffe14d", "#39ff6a"];
            for i in 0..16 { let a = i as f32 * 2.4; let r = 20.0 + (i % 3) as f32 * 5.0; c.save(); c.translate(a.cos() * r, a.sin() * r); c.rotate(a); c.fill_style(cs[i % 4]); c.fill_rect(-4.0, -1.5, 8.0, 3.0); c.restore(); }
        }
        "gummies" => {
            let bear = |c: &mut Ctx, x: f32, y: f32, col: &str| {
                c.fill_style(col); c.stroke_style(OL); c.line_width(lw * 0.7);
                c.begin_path(); c.ellipse(x, y + 8.0, 12.0, 15.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke();
                c.begin_path(); c.arc(x, y - 12.0, 10.0, 0.0, TAU); c.fill(); c.stroke();
                c.begin_path(); c.arc(x - 8.0, y - 20.0, 4.0, 0.0, TAU); c.arc(x + 8.0, y - 20.0, 4.0, 0.0, TAU); c.fill();
                c.fill_style("rgba(255,255,255,0.45)"); c.begin_path(); c.arc(x - 4.0, y - 14.0, 3.0, 0.0, TAU); c.fill();
            };
            bear(c, -24.0, 10.0, "#ff3b3b"); bear(c, 0.0, -6.0, "#39d96a"); bear(c, 24.0, 12.0, "#ffc531");
        }
        "nachos" => {
            c.fill_style("#2b2f38"); rr(c, -44.0, 10.0, 88.0, 30.0, 8.0); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            for i in 0..7 { let x = -34.0 + i as f32 * 11.0; let up = (i % 2) as f32 * 8.0; c.fill_style("#f4c542"); c.begin_path(); c.move_to(x - 12.0, 14.0); c.line_to(x + 2.0, -26.0 - up); c.line_to(x + 14.0, 14.0); c.close_path(); c.fill(); c.stroke(); }
            c.stroke_style("#ffb300"); c.line_width(6.0); c.begin_path(); c.move_to(-36.0, -2.0); c.bezier_to(-10.0, -16.0, 10.0, 10.0, 36.0, -6.0); c.stroke();
        }
        "popcorn" => {
            c.begin_path(); c.move_to(-30.0, -16.0); c.line_to(30.0, -16.0); c.line_to(22.0, 46.0); c.line_to(-22.0, 46.0); c.close_path(); c.fill_style("#fff"); c.fill();
            c.save(); c.clip(); c.fill_style("#d6332f"); let mut x = -30.0; while x < 30.0 { c.fill_rect(x, -20.0, 7.0, 70.0); x += 14.0; } c.restore();
            c.begin_path(); c.move_to(-30.0, -16.0); c.line_to(30.0, -16.0); c.line_to(22.0, 46.0); c.line_to(-22.0, 46.0); c.close_path();
            c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#fff6d0");
            for i in 0..9 { c.begin_path(); c.arc(-24.0 + (i % 5) as f32 * 12.0, -24.0 - (i / 5) as f32 * 12.0 + (i % 2) as f32 * 4.0, 9.0, 0.0, TAU); c.fill(); c.line_width(lw * 0.5); c.stroke(); }
        }
        "water" => {
            rr(c, -16.0, -30.0, 32.0, 76.0, 10.0); c.fill_style("rgba(170,220,255,0.85)"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#4db6ff"); c.fill_rect(-16.0, -4.0, 32.0, 20.0); c.fill_style("#fff"); txt(c, "H2O", "bold 11px sans-serif", 0.0, 6.0, true);
            c.fill_style("#2b78c2"); rr(c, -9.0, -42.0, 18.0, 12.0, 3.0); c.fill(); c.stroke();
        }
        "soda" => {
            rr(c, -22.0, -40.0, 44.0, 82.0, 8.0); c.fill_style("#d6332f"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#c9c9c9"); c.fill_rect(-22.0, -40.0, 44.0, 8.0); c.fill_style("#fff"); txt(c, "FIZZ", "bold 16px sans-serif", 0.0, 4.0, true);
            c.stroke_style("#fff"); c.line_width(3.0); c.begin_path(); c.move_to(-18.0, 22.0); c.bezier_to(-6.0, 12.0, 6.0, 32.0, 18.0, 20.0); c.stroke();
        }
        "energy" => {
            rr(c, -18.0, -44.0, 36.0, 90.0, 8.0); c.fill_style("#16181f"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#c9c9c9"); c.fill_rect(-18.0, -44.0, 36.0, 7.0);
            c.fill_style("#7dff3a"); c.begin_path(); c.move_to(4.0, -30.0); c.line_to(-10.0, 4.0); c.line_to(0.0, 4.0); c.line_to(-6.0, 34.0); c.line_to(10.0, -4.0); c.line_to(0.0, -4.0); c.close_path(); c.fill();
            c.fill_style("#fff"); txt(c, "VOLT", "bold 10px sans-serif", 0.0, 42.0, false);
        }
        "beer" => {
            c.begin_path(); c.move_to(-14.0, 46.0); c.line_to(-14.0, -6.0); c.quad_to(-14.0, -18.0, -6.0, -24.0); c.line_to(-6.0, -44.0); c.line_to(6.0, -44.0); c.line_to(6.0, -24.0); c.quad_to(14.0, -18.0, 14.0, -6.0); c.line_to(14.0, 46.0); c.close_path();
            c.fill_style("#8a4b12"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#f2e3b3"); c.fill_rect(-14.0, 6.0, 28.0, 24.0); c.fill_style("#8a1538"); txt(c, "LAGER", "bold 9px sans-serif", 0.0, 18.0, true);
        }
        "shot" => {
            c.begin_path(); c.move_to(-20.0, -16.0); c.line_to(20.0, -16.0); c.line_to(15.0, 42.0); c.line_to(-15.0, 42.0); c.close_path();
            c.fill_style("rgba(230,240,250,0.55)"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#f2c94c"); c.begin_path(); c.move_to(-18.0, -2.0); c.line_to(18.0, -2.0); c.line_to(15.0, 36.0); c.line_to(-15.0, 36.0); c.close_path(); c.fill();
            c.fill_style("#9be15d"); c.begin_path(); c.arc(14.0, -18.0, 12.0, PI, TAU); c.close_path(); c.fill(); c.stroke();
            c.fill_style("#fff"); txt(c, "TEQ", "bold 10px sans-serif", 0.0, 18.0, true);
        }
        "whiskey" => {
            c.begin_path(); c.move_to(-28.0, -18.0); c.line_to(28.0, -18.0); c.line_to(26.0, 40.0); c.line_to(-26.0, 40.0); c.close_path();
            c.fill_style("rgba(230,240,250,0.5)"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#c8841a"); c.fill_rect(-25.0, 6.0, 50.0, 32.0);
            c.fill_style("rgba(220,245,255,0.85)"); rr(c, -18.0, -2.0, 18.0, 18.0, 3.0); c.fill(); rr(c, 2.0, 4.0, 16.0, 16.0, 3.0); c.fill();
            c.fill_style(OL); txt(c, "DOUBLE", "bold 9px sans-serif", 0.0, 32.0, true);
        }
        "wine" => {
            c.begin_path(); c.move_to(-24.0, -40.0); c.quad_to(-26.0, 0.0, 0.0, 6.0); c.quad_to(26.0, 0.0, 24.0, -40.0); c.close_path();
            c.fill_style("rgba(230,240,250,0.5)"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#7a1f2b"); c.begin_path(); c.move_to(-23.0, -20.0); c.quad_to(-22.0, 2.0, 0.0, 5.0); c.quad_to(22.0, 2.0, 23.0, -20.0); c.close_path(); c.fill();
            c.stroke_style(OL); line(c, 0.0, 6.0, 0.0, 38.0); line(c, -16.0, 42.0, 16.0, 42.0);
        }
        "rumcola" => {
            rr(c, -22.0, -34.0, 44.0, 78.0, 6.0); c.fill_style("rgba(230,240,250,0.5)"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#4a2210"); c.fill_rect(-19.0, -16.0, 38.0, 57.0);
            c.fill_style("#9be15d"); c.begin_path(); c.arc(-18.0, -34.0, 13.0, 0.0, TAU); c.fill(); c.stroke();
            c.stroke_style("#ff2bd6"); c.line_width(5.0); line(c, 6.0, -34.0, 16.0, -58.0);
        }
        "coffee" => {
            c.begin_path(); c.move_to(-24.0, -30.0); c.line_to(24.0, -30.0); c.line_to(17.0, 44.0); c.line_to(-17.0, 44.0); c.close_path();
            c.fill_style("rgba(240,240,240,0.9)"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#7a4a24"); c.begin_path(); c.move_to(-22.0, -12.0); c.line_to(22.0, -12.0); c.line_to(17.0, 42.0); c.line_to(-17.0, 42.0); c.fill();
            c.fill_style("#d9c2a0"); c.fill_rect(-21.0, -12.0, 42.0, 10.0);
            c.fill_style("#fff"); c.begin_path(); c.ellipse(0.0, -30.0, 26.0, 7.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke();
            c.stroke_style("#2bb37c"); c.line_width(5.0); line(c, 6.0, -30.0, 14.0, -54.0);
        }
        "oj" => {
            c.begin_path(); c.move_to(-24.0, -20.0); c.line_to(0.0, -44.0); c.line_to(24.0, -20.0); c.line_to(24.0, 46.0); c.line_to(-24.0, 46.0); c.close_path();
            c.fill_style("#ff9a1f"); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
            c.fill_style("#ffd24d"); c.begin_path(); c.arc(0.0, 14.0, 15.0, 0.0, TAU); c.fill(); c.stroke();
            c.stroke_style("#ff9a1f"); c.line_width(2.0); for i in 0..6 { let a = i as f32 / 6.0 * TAU; line(c, 0.0, 14.0, a.cos() * 14.0, 14.0 + a.sin() * 14.0); }
            c.fill_style("#fff"); txt(c, "SUNNY", "bold 10px sans-serif", 0.0, -6.0, false);
        }
        "absinthe" => { crate::stash::draw_item(c, "absinthe", 0.0, 0.0, 100.0, t); }
        _ => {}
    }
}
pub fn draw_snack(c: &mut Ctx, id: &str, x: f32, y: f32, size: f32, t: f32) {
    c.save(); c.translate(x, y); c.scale(size / 100.0, size / 100.0); c.line_join("round"); c.line_cap("round");
    snack_art(c, id, 5.0, t);
    c.restore();
}
/// Any item's icon: a stash drug, or a snack/drink.
pub fn draw_icon(c: &mut Ctx, id: &str, x: f32, y: f32, size: f32, t: f32) {
    if crate::stash::find_item(id).is_some() { crate::stash::draw_item(c, id, x, y, size, t); }
    else { draw_snack(c, if id == "caffeine" { "coffee" } else if id == "alcohol" { "beer" } else { id }, x, y, size, t); }
}

// ---------------------------------------------------------------- animated screens
pub const TV_CH: [&str; 4] = ["THE DEEP", "NEWS 24/7", "HIGH OFFICE", "STATIC"];
pub fn draw_tv(c: &mut Ctx, ch: usize, t: f32, psy: f32) {
    let (w, h) = (320.0, 180.0);
    if psy > 0.75 && ch != 3 { // tripping hard: the TV starts talking to you specifically
        let hue = (t * 30.0) % 360.0;
        c.fill_style(hsl(hue, 70.0, 18.0)); c.fill_rect(0.0, 0.0, w, h);
        for i in 0..8 { c.stroke_style(hsla((hue + i as f32 * 45.0) % 360.0, 100.0, 60.0, 0.5)); c.line_width(3.0); c.begin_path(); c.arc(w / 2.0, h / 2.0, 10.0 + ((t * 30.0 + i as f32 * 22.0) % 180.0), 0.0, TAU); c.stroke(); }
        let lines = ["HEY. YES, YOU.", "THE CARPET IS BREATHING. THAT IS FINE.", "YOU HAVE BEEN ON THIS CHANNEL FOR 3 HOURS", "THE FISH KNOW.", "DRINK SOME WATER", "EVERYTHING IS CONNECTED (ESPECIALLY THE SNACKS)"];
        c.fill_style("#fff"); c.font("bold 20px sans-serif"); c.text_align("center"); c.text_baseline("middle");
        c.fill_text_max(lines[((t / 3.5) as usize) % lines.len()], w / 2.0, h / 2.0, w - 12.0); c.text_align("left"); c.text_baseline("alphabetic");
        return;
    }
    c.text_align("left"); c.text_baseline("alphabetic");
    match ch {
        0 => { // ocean doc
            c.fill_style(lin(0.0, 0.0, 0.0, h).stop(0.0, "#0d5a8a").stop(1.0, "#021a30")); c.fill_rect(0.0, 0.0, w, h);
            for i in 0..6 { let fi = i as f32; c.fill_style("rgba(180,230,255,0.08)"); c.begin_path(); c.move_to(fi * 60.0 + (t + fi).sin() * 20.0, 0.0); c.line_to(fi * 60.0 + 40.0 + (t + fi).sin() * 20.0, 0.0); c.line_to(fi * 60.0 - 20.0, h); c.line_to(fi * 60.0 - 50.0, h); c.fill(); }
            for i in 0..7 { let fi = i as f32; let x = ((t * (20.0 + fi * 6.0) + fi * 70.0) % (w + 80.0)) - 40.0; let y = 40.0 + fi * 18.0 + (t * 2.0 + fi).sin() * 6.0;
                c.fill_style(["#ffb347", "#ff7ab8", "#ffe14d", "#9fe3ff"][i % 4]); c.begin_path(); c.ellipse(x, y, 12.0, 6.0, 0.0, 0.0, TAU, false); c.fill();
                c.begin_path(); c.move_to(x - 10.0, y); c.line_to(x - 20.0, y - 6.0); c.line_to(x - 20.0, y + 6.0); c.fill(); }
            c.fill_style("rgba(255,255,255,0.7)"); c.font("bold 11px sans-serif"); c.fill_text("THE DEEP • EP. 4: \"JELLY\"", 10.0, h - 10.0);
        }
        1 => {
            c.fill_style("#16213a"); c.fill_rect(0.0, 0.0, w, h); c.fill_style("#c0392b"); c.fill_rect(0.0, h - 40.0, w, 22.0);
            c.fill_style("#fff"); c.font("bold 12px sans-serif"); c.fill_text("BREAKING", 8.0, h - 25.0);
            let news = "LOCAL MAN STILL ON COUCH  •  SNACK SUPPLIES \"HOLDING\"  •  EXPERTS: GARAGE IS \"PRETTY CHILL\"  •  WEATHER: INDOORS  •  ";
            c.fill_style("#ffe14d"); c.fill_rect(0.0, h - 18.0, w, 18.0); c.fill_style("#111"); c.font("bold 11px sans-serif");
            let nw = c.measure(news).max(1.0);
            let x0 = -((t * 50.0) % nw);
            c.fill_text(news, x0, h - 5.0); c.fill_text(news, x0 + nw, h - 5.0);
            c.fill_style("#2b3d66"); c.fill_rect(30.0, 20.0, 120.0, 90.0); c.fill_style("#ffd36b"); c.begin_path(); c.arc(90.0, 55.0, 20.0, 0.0, TAU); c.fill(); c.fill_style("#1a2340"); c.fill_rect(62.0, 78.0, 56.0, 32.0);
            c.fill_style("#fff"); c.font("bold 16px sans-serif"); c.fill_text("NEWS 24/7", 170.0, 50.0); c.font("11px sans-serif"); c.fill_text("Nothing happened.", 170.0, 70.0); c.fill_text("More at 11.", 170.0, 86.0);
        }
        2 => {
            c.fill_style("#07080c"); c.fill_rect(0.0, 0.0, w, h); c.text_align("center"); c.font("bold 44px sans-serif");
            c.shadow_blur(16.0); c.shadow_color("#39ff6a"); c.fill_style("#b8ffcc"); c.fill_text("HIGH", w / 2.0, 76.0); c.shadow_color("#ff2bd6"); c.fill_style("#ffc2f2"); c.fill_text("OFFICE", w / 2.0, 122.0); c.shadow_blur(0.0);
            if (t * 4.0).sin() > 0.0 { c.fill_style("#ffd34d"); c.font("bold 12px sans-serif"); c.fill_text("PRESS START", w / 2.0, 160.0); }
            c.text_align("left");
        }
        _ => { // static: coarse random blocks (per-pixel noise would be 57k rects a frame)
            c.fill_style("#777"); c.fill_rect(0.0, 0.0, w, h);
            let mut y = 0.0; while y < h { let mut x = 0.0; while x < w { let v = (crate::gfx::rnd() * 255.0) as i32; c.fill_style(format!("rgb({v},{v},{v})")); c.fill_rect(x, y, 4.0, 3.0); x += 4.0; } y += 3.0; }
        }
    }
}
pub fn draw_arcade(c: &mut Ctx, t: f32) {
    c.fill_style("#05060a"); c.fill_rect(0.0, 0.0, 256.0, 192.0);
    for i in 0..30 { let fi = i as f32; c.fill_style(format!("rgba(255,255,255,{})", 0.2 + 0.5 * ((i * 7) % 3) as f32 / 3.0)); c.fill_rect((fi * 53.0 + t * 30.0 * (1.0 + (i % 3) as f32)) % 256.0, (fi * 37.0) % 192.0, 2.0, 2.0); }
    c.text_align("center"); c.text_baseline("alphabetic"); c.font("bold 30px sans-serif"); c.fill_style("#39ff6a"); c.fill_text("HIGH", 128.0, 70.0); c.fill_style("#ff2bd6"); c.fill_text("OFFICE", 128.0, 104.0);
    if (t * 5.0).sin() > 0.0 { c.fill_style("#ffd34d"); c.font("bold 14px sans-serif"); c.fill_text("INSERT COIN", 128.0, 150.0); }
    c.text_align("left");
}
/// aquarium glass: a water tint with caustic streaks (and colour when you're tripping)
pub fn draw_glass(c: &mut Ctx, w: f32, h: f32, t: f32, psy: f32) {
    c.clear_rect(0.0, 0.0, w, h);
    c.fill_style(lin(0.0, 0.0, 0.0, h).stop(0.0, "rgba(120,220,255,1)").stop(1.0, "rgba(20,90,170,1)")); c.fill_rect(0.0, 0.0, w, h);
    c.comp("lighter");
    for i in 0..14 {
        let fi = i as f32;
        let x0 = ((fi * 53.0 + t * 18.0) % (w + 60.0)) - 30.0;
        c.stroke_style(format!("rgba(200,255,255,{})", 0.16 + 0.08 * (t * 2.0 + fi).sin())); c.line_width(2.0 + (i % 3) as f32);
        c.begin_path(); let mut y = 0.0; let mut first = true;
        while y <= h { let x = x0 + (y * 0.09 + t * 1.6 + fi).sin() * 10.0; if first { c.move_to(x, y); first = false; } else { c.line_to(x, y); } y += 8.0; }
        c.stroke();
    }
    if psy > 0.05 {
        c.global_alpha(psy.min(1.0) * 0.6);
        for i in 0..6 { c.fill_style(hsl((t * 40.0 + i as f32 * 60.0) % 360.0, 100.0, 60.0)); c.fill_rect(0.0, (i as f32 / 6.0) * h, w, h / 6.0); }
        c.global_alpha(1.0);
    }
    c.comp("source-over");
    c.fill_style("rgba(255,255,255,0.5)"); c.fill_rect(0.0, 0.0, w, 3.0); // waterline glint
}

// ---------------------------------------------------------------- build
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Seat, Tv, Tank, Pool, Car, Door, Arcade, Juke, Drug, Snack, Drink }
#[derive(Clone, Copy, Debug)]
pub struct Seat { pub x: f32, pub z: f32, pub yaw: f32, pub low: bool }
#[derive(Clone, Debug)]
pub struct Interact { pub kind: Kind, pub id: &'static str, pub act: &'static str, pub label: String, pub verb: &'static str,
    pub x: f32, pub y: f32, pub z: f32, pub r: f32, pub seat: Option<Seat>, pub bb: Option<usize> }
fn it(kind: Kind, label: &str, verb: &'static str, x: f32, y: f32, z: f32, r: f32) -> Interact {
    Interact { kind, id: "", act: "", label: label.to_string(), verb, x, y, z, r, seat: None, bb: None }
}
pub struct Billboard { pub kind: Kind, pub id: &'static str, pub x: f32, pub y: f32, pub z: f32, pub h: f32, pub tex: glow::Texture }
pub struct Light { pub x: f32, pub y: f32, pub z: f32, pub r: f32, pub c: [f32; 3], pub base: f32, pub tag: &'static str }
#[derive(Clone, Copy)]
pub struct Collider { pub x0: f32, pub z0: f32, pub x1: f32, pub z1: f32 }
#[derive(Clone, Copy)]
pub struct AqBox { pub x0: f32, pub x1: f32, pub z0: f32, pub z1: f32, pub y0: f32, pub y1: f32 }
pub struct Draw { pub mesh: Mesh, pub tex: glow::Texture, pub emis: bool, pub glass: f32, pub name: &'static str }
/// An image the 2D canvas draws into and GL samples.
#[derive(Clone, Copy)]
pub struct Canvas { pub img: Img, pub tex: glow::Texture }
pub struct World {
    pub draws: Vec<Draw>, pub lights: Vec<Light>, pub colliders: Vec<Collider>, pub interact: Vec<Interact>, pub billboards: Vec<Billboard>,
    pub bb_quad: Mesh, pub tv: Canvas, pub arc: Canvas, pub aqua: Canvas, pub aq: AqBox, pub bounds: (f32, f32, f32, f32), pub imgs: Vec<Img>,
}
impl World {
    pub fn free(&self, gl: &glow::Context, c: &mut Ctx) {
        for d in &self.draws { free_mesh(gl, &d.mesh); }
        free_mesh(gl, &self.bb_quad);
        for i in &self.imgs { c.delete_image(*i); }
    }
}

struct Mat { mb: MB, tex: usize, emis: bool, glass: f32 }
/// Material table in creation order (draw order matters for the glass pass, as in the browser).
struct Mats { order: Vec<&'static str>, m: HashMap<&'static str, Mat> }
impl Mats {
    fn get(&mut self, name: &'static str, tex: usize, emis: bool, glass: f32) -> &mut MB {
        if !self.m.contains_key(name) { self.order.push(name); self.m.insert(name, Mat { mb: MB::default(), tex, emis, glass }); }
        &mut self.m.get_mut(name).unwrap().mb
    }
}

pub fn build(c: &mut Ctx, gl: &glow::Context) -> World {
    // ---- 1. draw every canvas texture with the 2D context (index 0 is plain white)
    struct TexReq { img: Img, repeat: bool, mips: bool }
    let mut reqs: Vec<TexReq> = vec![];
    let mut paint = |c: &mut Ctx, w: u32, h: u32, repeat: bool, mips: bool, f: &dyn Fn(&mut Ctx, f32, f32)| -> usize {
        let img = c.create_image(w, h);
        c.begin_offscreen(img, true); f(c, w as f32, h as f32); c.end_offscreen();
        reqs.push(TexReq { img, repeat, mips });
        reqs.len() - 1
    };
    let white = paint(c, 4, 4, false, false, &|c, w, h| { c.fill_style("#fff"); c.fill_rect(0.0, 0.0, w, h); });
    let concrete = paint(c, 512, 512, true, true, &t_concrete);
    let block = paint(c, 512, 512, true, true, &t_block);
    let ceil = paint(c, 256, 256, true, true, &t_ceiling);
    let door = paint(c, 512, 512, false, true, &t_door);
    let wood = paint(c, 256, 256, true, true, &t_wood);
    let fabric = paint(c, 128, 128, true, true, &t_fabric);
    let rug = paint(c, 512, 512, false, true, &t_rug);
    let felt = paint(c, 128, 128, true, true, &t_felt);
    let peg = paint(c, 512, 256, false, true, &t_pegboard);
    let fridge = paint(c, 256, 512, false, true, &t_glass_fridge);
    let juke = paint(c, 256, 384, false, true, &t_jukebox);
    let sand = paint(c, 256, 256, true, true, &t_sand);
    let bar_neon = paint(c, 512, 128, false, true, &|c, w, h| neon(c, "THE BAR", "#4db6ff", w, h));
    let cave_neon = paint(c, 512, 128, false, true, &|c, w, h| neon(c, "THE CAVE", "#ff2bd6", w, h));
    let snack_neon = paint(c, 512, 128, false, true, &|c, w, h| neon(c, "SNACKS", "#ffd34d", w, h));
    let chill_neon = paint(c, 512, 128, false, true, &|c, w, h| neon(c, "CHILL ZONE", "#39ff6a", w, h));
    let p1 = paint(c, 512, 512, false, true, &|c, w, h| poster(c, "logo", w, h));
    let p2 = paint(c, 512, 640, false, true, &|c, w, h| poster(c, "band", w, h));
    let p3 = paint(c, 512, 512, false, true, &|c, w, h| poster(c, "naps", w, h));
    let tv = paint(c, 320, 180, false, false, &|c, _, _| draw_tv(c, 0, 0.0, 0.0));
    let arc = paint(c, 256, 192, false, false, &|c, _, _| draw_arcade(c, 0.0));
    let aqua = paint(c, 128, 128, false, false, &|c, w, h| draw_glass(c, w, h, 0.0, 0.0));
    // item icons, one texture per id
    let mut icon_of: HashMap<&'static str, usize> = HashMap::new();
    let mut icon = |c: &mut Ctx, kind: Kind, id: &'static str, icon_of: &mut HashMap<&'static str, usize>| -> usize {
        if let Some(i) = icon_of.get(id) { return *i; }
        let i = if kind == Kind::Drug { paint(c, 256, 256, false, true, &|c, _, _| crate::stash::draw_item(c, id, 128.0, 128.0, 200.0, 0.0)) }
            else { paint(c, 256, 256, false, true, &|c, _, _| draw_snack(c, id, 128.0, 128.0, 210.0, 0.0)) };
        icon_of.insert(id, i);
        i
    };
    // ---- items (placed below; icons drawn now so one flush covers everything)
    struct Place { kind: Kind, id: &'static str, x: f32, y: f32, z: f32, h: f32, tex: usize }
    let mut places: Vec<Place> = vec![];
    let mut place = |c: &mut Ctx, kind: Kind, id: &'static str, x: f32, y: f32, z: f32, h: f32| {
        let tex = icon(c, kind, id, &mut icon_of);
        places.push(Place { kind, id, x, y, z, h, tex });
    };
    for (i, id) in ["joint", "bong", "bubbler", "pipe"].iter().enumerate() { place(c, Kind::Drug, id, -0.6 + i as f32 * 0.4, 0.44, 0.8, if *id == "bong" { 0.36 } else { 0.28 }); }
    for (i, id) in ["vape", "cart", "fatty", "dabs", "cigar"].iter().enumerate() { place(c, Kind::Drug, id, -0.68 + i as f32 * 0.34, 0.44, 1.2, if *id == "fatty" || *id == "dabs" { 0.34 } else { 0.27 }); }
    // on the aquarium's glass top: the pills, powders and syrups...
    for (i, id) in ["coke", "ketamine", "molly", "xanax", "adderall", "bathsalts", "poppers", "whippets", "2cb", "dxm", "kratom", "spice"].iter().enumerate() {
        place(c, Kind::Drug, id, 6.2, 1.1, -2.42 + i as f32 * 0.44, 0.27);
    }
    // ...and the drinks: alcohol is the only thing in here that can black you out
    for (i, id) in ["shot", "whiskey", "wine", "rumcola", "absinthe", "shot"].iter().enumerate() { place(c, Kind::Drink, id, 5.78, 1.1, -2.2 + i as f32 * 0.88, 0.26); }
    for (i, id) in ["acid", "shrooms", "peyote"].iter().enumerate() { place(c, Kind::Drug, id, -7.7, 1.09, -0.9 + i as f32 * 0.9, 0.38); }
    for (i, id) in ["dmt", "salvia", "ayahuasca"].iter().enumerate() { place(c, Kind::Drug, id, -7.7, 1.59, -0.9 + i as f32 * 0.9, 0.38); }
    for (i, id) in ["toad", "kava", "nutmeg"].iter().enumerate() { place(c, Kind::Drug, id, -7.7, 0.59, -0.9 + i as f32 * 0.9, 0.36); }
    place(c, Kind::Drug, "brownie", -6.9, 0.97, -5.6, 0.26); place(c, Kind::Drug, "lean", -6.45, 0.97, -5.6, 0.3);
    for (i, id) in ["chips", "pizza", "donut", "gummies", "nachos"].iter().enumerate() {
        place(c, Kind::Snack, id, -6.0 + (i % 3) as f32 * 0.42 - if i > 2 { 0.2 } else { 0.0 }, 0.97, if i > 2 { -5.45 } else { -5.75 }, 0.26);
    }
    place(c, Kind::Snack, "popcorn", -4.97, 1.62, -5.6, 0.26);
    for (i, id) in ["water", "soda", "energy", "beer", "coffee", "oj"].iter().enumerate() { place(c, Kind::Drink, id, 6.6 + (i % 2) as f32 * 0.6, 0.2 + (i / 2) as f32 * 0.6, -5.3, 0.3); }

    // ---- 2. render them all, then hand the textures to GL
    c.flush();
    let texs: Vec<glow::Texture> = reqs.iter().map(|r| {
        let t = c.native_tex(r.img).expect("native texture");
        tex_params(gl, t, r.repeat, r.mips);
        t
    }).collect();
    let canvas = |i: usize| Canvas { img: reqs[i].img, tex: texs[i] };

    // ---- 3. geometry
    let mut mats = Mats { order: vec![], m: HashMap::new() };
    let w = hx;
    let mut colliders: Vec<Collider> = vec![];
    let mut interact: Vec<Interact> = vec![];
    let mut solid = |x0: f32, z0: f32, x1: f32, z1: f32| colliders.push(Collider { x0, z0, x1, z1 });
    // shell
    mats.get("floor", concrete, false, 0.0).quad_uv([-RW, 0.0, RD], [RW, 0.0, RD], [RW, 0.0, -RD], [-RW, 0.0, -RD], WHITE, 16.0 / 3.0, 12.0 / 3.0);
    mats.get("ceil", ceil, false, 0.0).quad_uv([-RW, RH, -RD], [RW, RH, -RD], [RW, RH, RD], [-RW, RH, RD], WHITE, 8.0, 6.0);
    {
        let wall = mats.get("wall", block, false, 0.0);
        wall.quad_uv([-RW, 0.0, -RD], [RW, 0.0, -RD], [RW, RH, -RD], [-RW, RH, -RD], WHITE, 16.0 / 2.4, RH / 2.4);
        wall.quad_uv([RW, 0.0, RD], [-RW, 0.0, RD], [-RW, RH, RD], [RW, RH, RD], WHITE, 16.0 / 2.4, RH / 2.4);
        wall.quad_uv([-RW, 0.0, RD], [-RW, 0.0, -RD], [-RW, RH, -RD], [-RW, RH, RD], WHITE, 12.0 / 2.4, RH / 2.4);
        wall.quad_uv([RW, 0.0, -RD], [RW, 0.0, RD], [RW, RH, RD], [RW, RH, -RD], WHITE, 12.0 / 2.4, RH / 2.4);
    }
    mats.get("door", door, false, 0.0).quad([-3.4, 0.0, -RD + 0.03], [3.4, 0.0, -RD + 0.03], [3.4, 2.9, -RD + 0.03], [-3.4, 2.9, -RD + 0.03], WHITE);
    {
        let plain = mats.get("plain", white, false, 0.0);
        plain.b(-3.6, 0.0, -RD, -3.4, 3.0, -RD + 0.12, w("#3d4249")).b(3.4, 0.0, -RD, 3.6, 3.0, -RD + 0.12, w("#3d4249")).b(-3.6, 2.9, -RD, 3.6, 3.05, -RD + 0.12, w("#3d4249"));
        for i in 0..4 { plain.b(-RW, RH - 0.28, -4.5 + i as f32 * 3.0, RW, RH, -4.2 + i as f32 * 3.0, w("#3a3d45")); } // ceiling beams
    }
    {
        let p = mats.get("paint", white, false, 0.0);
        for x in [-4.2, 1.2, 5.6] { p.quad([x - 0.06, 0.004, -2.6], [x + 0.06, 0.004, -2.6], [x + 0.06, 0.004, -RD], [x - 0.06, 0.004, -RD], w("#e0b33a")); }
        p.b(-RW, 0.0, RD - 0.05, RW, 0.12, RD, w("#2b2d33"));
    }
    // fluorescent fixtures + string lights (emissive)
    for (px, pz) in [(-3.0, -1.0), (3.0, 1.0), (-5.0, 3.6), (4.0, -3.5)] {
        mats.get("plain", white, false, 0.0).b(px - 0.75, RH - 0.34, pz - 0.13, px + 0.75, RH - 0.28, pz + 0.13, w("#50545c"));
        mats.get("glow", white, true, 0.0).b(px - 0.7, RH - 0.37, pz - 0.07, px + 0.7, RH - 0.34, pz + 0.07, w("#eaf4ff"));
    }
    {
        let bulbs = ["#ff5b5b", "#ffd34d", "#39ff6a", "#4db6ff", "#ff2bd6"];
        let mut bi = 0usize;
        let glow = mats.get("glow", white, true, 0.0);
        let mut x = -7.6f32;
        while x <= 7.6 + 1e-4 {
            glow.sphere(x, 3.0 + (x * 2.1).sin() * 0.06, RD - 0.15, 0.04, 0.05, 0.04, 6, w(bulbs[bi % 5])); bi += 1;
            glow.sphere(x, 3.0 + (x * 1.7).cos() * 0.06, -RD + 0.15, 0.04, 0.05, 0.04, 6, w(bulbs[bi % 5])); bi += 1;
            x += 0.55;
        }
        let mut z = -5.6f32;
        while z <= 5.6 + 1e-4 {
            glow.sphere(-RW + 0.15, 3.0 + (z * 2.3).sin() * 0.06, z, 0.04, 0.05, 0.04, 6, w(bulbs[bi % 5])); bi += 1;
            glow.sphere(RW - 0.15, 3.0 + (z * 2.0).cos() * 0.06, z, 0.04, 0.05, 0.04, 6, w(bulbs[bi % 5])); bi += 1;
            z += 0.55;
        }
    }

    // ---- lounge: rug, couch, coffee table, TV, lamps, beanbags
    mats.get("rug", rug, false, 0.0).quad([-2.3, 0.008, 3.3], [2.3, 0.008, 3.3], [2.3, 0.008, -1.3], [-2.3, 0.008, -1.3], WHITE);
    {
        let (couch, cush) = (w("#4a2a20"), w("#5b3626"));
        let fab = mats.get("fabric", fabric, false, 0.0);
        fab.bx(-2.1, 0.08, 2.3, 2.1, 0.45, 3.3, couch, tile(0.5)).bx(-2.1, 0.45, 3.0, 2.1, 1.05, 3.3, couch, tile(0.5));
        fab.bx(-2.3, 0.08, 2.3, -2.0, 0.75, 3.3, couch, tile(0.5)).bx(2.0, 0.08, 2.3, 2.3, 0.75, 3.3, couch, tile(0.5));
        for x in [-1.3f32, 0.0, 1.3] { fab.bx(x - 0.62, 0.45, 2.35, x + 0.62, 0.56, 3.0, cush, tile(0.5)); fab.bx(x - 0.6, 0.56, 2.86, x + 0.6, 1.0, 3.04, cush, tile(0.5)); }
        fab.bx(-1.75, 0.58, 2.88, -1.3, 0.9, 2.98, w("#c9a227"), tile(0.3)).bx(1.35, 0.58, 2.88, 1.8, 0.9, 2.98, w("#2f6f9e"), tile(0.3)); // throw pillows
    }
    solid(-2.3, 2.3, 2.3, 3.4);
    for x in [-1.3f32, 0.0, 1.3] { let mut i = it(Kind::Seat, "Couch", "Sit down", x, 0.7, 2.6, 0.5); i.seat = Some(Seat { x, z: 2.65, yaw: 0.0, low: false }); interact.push(i); }
    {
        let wd = mats.get("wood", wood, false, 0.0);
        wd.bx(-0.85, 0.38, 0.55, 0.85, 0.44, 1.45, w("#ffffff"), tile(0.8));
        for (px, pz) in [(-0.78, 0.62), (0.72, 0.62), (-0.78, 1.38), (0.72, 1.38)] { wd.b(px, 0.0, pz - 0.04, px + 0.06, 0.38, pz + 0.02, w("#cccccc")); }
    }
    solid(-0.85, 0.55, 0.85, 1.45);
    // TV + stand + speakers
    mats.get("wood", wood, false, 0.0).bx(-1.35, 0.0, -2.65, 1.35, 0.55, -2.1, w("#5a5a5a"), tile(0.8));
    {
        let plain = mats.get("plain", white, false, 0.0);
        plain.b(-1.08, 0.7, -2.48, 1.08, 1.98, -2.36, w("#0c0d10")).b(-0.12, 0.55, -2.46, 0.12, 0.72, -2.38, w("#0c0d10"));
        plain.b(-1.9, 0.0, -2.6, -1.5, 1.1, -2.2, w("#1a1b20")).b(1.5, 0.0, -2.6, 1.9, 1.1, -2.2, w("#1a1b20"));
        for x in [-1.7f32, 1.7] { plain.cyl(x, 0.75, -2.19, 0.13, 0.01, 16, w("#2c2e36"), CylO { cap: false, ..Default::default() }); }
    }
    solid(-1.95, -2.65, 1.95, -2.1);
    mats.get("tv", tv, true, 0.0).quad([-1.0, 0.76, -2.355], [1.0, 0.76, -2.355], [1.0, 1.92, -2.355], [-1.0, 1.92, -2.355], WHITE);
    interact.push(it(Kind::Tv, "TV", "Change channel", 0.0, 1.35, -2.3, 0.75));
    // floor lamp + lava lamp
    mats.get("plain", white, false, 0.0).c(-2.75, 0.0, 3.0, 0.16, 0.04, 16, w("#20232a")).c(-2.75, 0.04, 3.0, 0.025, 1.45, 8, w("#20232a"));
    mats.get("shade", white, true, 0.0).cyl(-2.75, 1.42, 3.0, 0.3, 0.32, 18, w("#ffc98a"), CylO { r1: Some(0.18), cap: false, cap_col: None });
    solid(-2.95, 2.8, -2.55, 3.2);
    mats.get("wood", wood, false, 0.0).c(2.75, 0.0, 3.0, 0.3, 0.55, 18, w("#bbbbbb"));
    mats.get("plain", white, false, 0.0).cyl(2.75, 0.55, 3.0, 0.09, 0.08, 14, w("#c9c9c9"), CylO { r1: Some(0.06), ..Default::default() });
    {
        let lava = mats.get("lava", white, true, 0.0);
        lava.cyl(2.75, 0.63, 3.0, 0.06, 0.3, 14, WHITE, CylO { r1: Some(0.075), ..Default::default() }); lava.sphere(2.75, 0.78, 3.0, 0.045, 0.06, 0.045, 8, WHITE);
    }
    solid(2.45, 2.7, 3.05, 3.3);
    // beanbags
    mats.get("fabric", fabric, false, 0.0).sphere(-3.3, 0.28, 0.3, 0.55, 0.32, 0.55, 14, w("#7a1f6b")).sphere(3.3, 0.28, 0.3, 0.55, 0.32, 0.55, 14, w("#1f5c7a"));
    solid(-3.75, -0.15, -2.85, 0.75); solid(2.85, -0.15, 3.75, 0.75);
    { let mut i = it(Kind::Seat, "Beanbag", "Sink in", -3.3, 0.4, 0.3, 0.55); i.seat = Some(Seat { x: -3.3, z: 0.35, yaw: -0.9, low: true }); interact.push(i); }
    { let mut i = it(Kind::Seat, "Beanbag", "Sink in", 3.3, 0.4, 0.3, 0.55); i.seat = Some(Seat { x: 3.3, z: 0.35, yaw: 0.9, low: true }); interact.push(i); }

    // ---- THE AQUARIUM BAR (right): the whole bar is a fish tank with a glass top; the stash sits on the glass
    let aq = AqBox { x0: 5.6, x1: 6.4, z0: -2.6, z1: 2.6, y0: 0.16, y1: 1.0 };
    let (metal, brass) = (w("#1c1f26"), w("#b8913a"));
    mats.get("plain", white, false, 0.0).b(5.52, 0.0, -2.68, 6.48, aq.y0, 2.68, metal); // plinth
    mats.get("glow", white, true, 0.0).b(5.515, 0.05, -2.6, 5.52, 0.09, 2.6, w("#3fd0ff")).b(6.48, 0.05, -2.6, 6.485, 0.09, 2.6, w("#3fd0ff")); // under-glow strips
    {
        let plain = mats.get("plain", white, false, 0.0);
        for (px, pz) in [(aq.x0, aq.z0), (aq.x1, aq.z0), (aq.x0, aq.z1), (aq.x1, aq.z1), (aq.x0, 0.0), (aq.x1, 0.0)] { plain.b(px - 0.025, aq.y0, pz - 0.025, px + 0.025, aq.y1, pz + 0.025, metal); } // posts
        for x in [aq.x0, aq.x1] { plain.b(x - 0.03, aq.y1 - 0.03, aq.z0, x + 0.03, aq.y1 + 0.005, aq.z1, metal); plain.b(x - 0.03, aq.y0, aq.z0, x + 0.03, aq.y0 + 0.04, aq.z1, metal); }
        for z in [aq.z0, aq.z1] { plain.b(aq.x0, aq.y1 - 0.03, z - 0.03, aq.x1, aq.y1 + 0.005, z + 0.03, metal); }
        plain.b(5.54, 1.085, -2.7, 6.46, 1.1, -2.66, brass).b(5.54, 1.085, 2.66, 6.46, 1.1, 2.7, brass).b(5.54, 1.085, -2.7, 5.58, 1.1, 2.7, brass).b(6.42, 1.085, -2.7, 6.46, 1.1, 2.7, brass); // brass rail
    }
    // inside: gravel, rocks, coral, a castle, a treasure chest, a sunken bong and a diver's helmet
    mats.get("sand", sand, false, 0.0).bx(aq.x0, aq.y0, aq.z0, aq.x1, aq.y0 + 0.07, aq.z1, w("#ffffff"), BoxO { tile: 0.5, skip: SK_BOTTOM, inward: false });
    let fy = aq.y0 + 0.07;
    {
        let plain = mats.get("plain", white, false, 0.0);
        for (x, z, r, col) in [(5.8, -2.2, 0.09, "#6b6f78"), (6.15, -1.9, 0.12, "#5a5e66"), (6.2, 0.6, 0.1, "#73777f"), (5.85, 2.2, 0.08, "#61656d"), (6.05, 1.95, 0.11, "#6b6f78")] {
            plain.sphere(x, fy, z, r * 1.3, r, r * 1.1, 10, w(col));
        }
        for (cx, cz, col) in [(5.75f32, -0.6f32, "#ff6f61"), (6.25, -0.9, "#ff9de2"), (5.9, 1.1, "#ffd34d"), (6.22, 2.35, "#b06bff")] {
            for k in 0..4 { let kf = k as f32; plain.cyl(cx + (kf * 1.7).cos() * 0.04, fy, cz + (kf * 1.7).sin() * 0.04, 0.018, 0.12 + kf * 0.04, 6, w(col), CylO { r1: Some(0.008), ..Default::default() }); }
            plain.sphere(cx, fy + 0.15, cz, 0.035, 0.035, 0.035, 6, w(col));
        }
        // castle
        plain.b(5.92, fy, 1.35, 6.18, fy + 0.2, 1.65, w("#a9a49a"));
        for (px, pz) in [(5.92, 1.35), (6.18, 1.35), (5.92, 1.65), (6.18, 1.65)] { plain.cyl(px, fy, pz, 0.045, 0.3, 10, w("#b8b2a6"), CylO { cap_col: Some(w("#8a2b2b")), ..Default::default() }); }
        plain.b(5.915, fy, 1.46, 5.92, fy + 0.1, 1.54, w("#1a1410"));
    }
    // treasure chest (lid ajar, glowing gold)
    mats.get("wood", wood, false, 0.0).b(5.88, fy, -1.38, 6.08, fy + 0.1, -1.22, w("#7a4a24")).b(5.88, fy + 0.1, -1.38, 6.08, fy + 0.14, -1.22, w("#5a3418"));
    mats.get("glow", white, true, 0.0).b(5.9, fy + 0.1, -1.36, 6.06, fy + 0.115, -1.24, w("#ffd34d"));
    // the sunken bong (house joke) and a brass diving helmet
    {
        let plain = mats.get("plain", white, false, 0.0);
        plain.c(6.1, fy, -0.15, 0.06, 0.05, 12, w("#2fbf6a")).c(6.1, fy + 0.05, -0.15, 0.022, 0.24, 10, w("#59e08f")).cyl(6.1, fy + 0.29, -0.15, 0.035, 0.02, 10, w("#59e08f"), CylO { r1: Some(0.04), ..Default::default() });
        plain.c(6.05, fy + 0.08, -0.1, 0.008, 0.09, 6, w("#9aa3ad"));
        plain.sphere(5.95, fy + 0.08, 0.35, 0.1, 0.1, 0.1, 12, brass);
        plain.c(6.28, fy, 2.0, 0.02, 0.02, 8, w("#33373f")); // air stone
    }
    mats.get("glow", white, true, 0.0).sphere(5.86, fy + 0.09, 0.35, 0.012, 0.05, 0.05, 8, w("#9fe3ff"));
    // the glass: four tinted walls and the bar top, drawn last with blending
    {
        let g4 = mats.get("aquaGlass", aqua, true, 0.3);
        g4.quad([aq.x0, aq.y0, aq.z0], [aq.x0, aq.y0, aq.z1], [aq.x0, aq.y1, aq.z1], [aq.x0, aq.y1, aq.z0], WHITE);
        g4.quad([aq.x1, aq.y0, aq.z1], [aq.x1, aq.y0, aq.z0], [aq.x1, aq.y1, aq.z0], [aq.x1, aq.y1, aq.z1], WHITE);
        g4.quad([aq.x1, aq.y0, aq.z0], [aq.x0, aq.y0, aq.z0], [aq.x0, aq.y1, aq.z0], [aq.x1, aq.y1, aq.z0], WHITE);
        g4.quad([aq.x0, aq.y0, aq.z1], [aq.x1, aq.y0, aq.z1], [aq.x1, aq.y1, aq.z1], [aq.x0, aq.y1, aq.z1], WHITE);
    }
    mats.get("aquaTop", white, false, 0.22).b(5.55, 1.0, -2.7, 6.45, 1.085, 2.7, w("#bfeaff"));
    solid(5.52, -2.7, 6.48, 2.7);
    for (act, label, verb, x, z, r) in [("feed", "in the aquarium bar", "Feed the fish", aq.x0 - 0.02, -1.3, 0.5), ("tap", "of the aquarium bar", "Tap the glass", aq.x0 - 0.02, 1.3, 0.5),
        ("feed", "in the aquarium bar", "Feed the fish", aq.x1 + 0.02, 0.0, 0.6)] {
        let mut i = it(Kind::Tank, label, verb, x, 0.55, z, r); i.act = act; interact.push(i);
    }
    for z in [-1.6f32, 0.0, 1.6] { mats.get("plain", white, false, 0.0).c(5.1, 0.0, z, 0.03, 0.72, 8, w("#9aa3ad")); mats.get("fabric", fabric, false, 0.0).c(5.1, 0.72, z, 0.2, 0.07, 16, w("#8a1538")); }
    mats.get("wood", wood, false, 0.0).bx(7.55, 0.0, -2.6, 8.0, 2.4, 2.6, w("#2b1a10"), tile(0.8)); solid(7.55, -2.6, 8.0, 2.6);
    for s in 0..3 {
        let sf = s as f32;
        mats.get("wood", wood, false, 0.0).bx(7.45, 1.1 + sf * 0.45, -2.5, 7.6, 1.13 + sf * 0.45, 2.5, w("#ffffff"), tile(0.8));
        let bottles = mats.get("bottles", white, false, 0.0);
        for k in 0..9 {
            let z = -2.2 + k as f32 * 0.55 + (s % 2) as f32 * 0.2; let col = ["#2f8f4e", "#8a4b12", "#d9eef9", "#7a1f2b", "#c9a227"][(k + s) % 5];
            bottles.cyl(7.52, 1.13 + sf * 0.45, z, 0.05, 0.22, 10, w(col), CylO { r1: Some(0.045), ..Default::default() }); bottles.c(7.52, 1.35 + sf * 0.45, z, 0.018, 0.08, 6, w(col));
        }
    }
    mats.get("barNeon", bar_neon, true, 0.0).quad([7.98, 2.55, -1.2], [7.98, 2.55, 1.2], [7.98, 3.15, 1.2], [7.98, 3.15, -1.2], WHITE);
    // ---- apothecary shelf (left) with the psychedelics
    mats.get("wood", wood, false, 0.0).b(-8.0, 0.0, -1.5, -7.5, 2.3, -1.42, w("#2b1a10")).b(-8.0, 0.0, 1.42, -7.5, 2.3, 1.5, w("#2b1a10"));
    for y in [0.55f32, 1.05, 1.55, 2.05] { mats.get("wood", wood, false, 0.0).bx(-8.0, y, -1.5, -7.45, y + 0.04, 1.5, w("#ffffff"), tile(0.8)); }
    for k in 0..10 { mats.get("bottles", white, false, 0.0).c(-7.88, 2.09, -1.3 + k as f32 * 0.29, 0.07, 0.18, 10, w(["#2f8f4e", "#d9eef9", "#7a4a24"][k % 3])); }
    solid(-8.0, -1.5, -7.45, 1.5);
    mats.get("caveNeon", cave_neon, true, 0.0).quad([-7.98, 2.5, 1.3], [-7.98, 2.5, -1.3], [-7.98, 3.1, -1.3], [-7.98, 3.1, 1.3], WHITE);
    // ---- kitchenette (back left): counter, fridge, microwave, popcorn machine
    mats.get("wood", wood, false, 0.0).bx(-7.9, 0.0, -6.0, -4.6, 0.92, -5.35, w("#30333b"), tile(0.8)).bx(-7.95, 0.92, -6.0, -4.55, 0.97, -5.3, w("#d9d4c8"), tile(0.8));
    solid(-7.95, -6.0, -4.55, -5.3);
    mats.get("plain", white, false, 0.0).b(-4.45, 0.0, -6.0, -3.75, 1.55, -5.35, w("#e8e8e8")).b(-4.4, 0.85, -5.36, -4.36, 1.35, -5.33, w("#9aa3ad"));
    solid(-4.45, -6.0, -3.75, -5.35);
    mats.get("plain", white, false, 0.0).b(-7.7, 0.97, -5.95, -7.15, 1.3, -5.55, w("#1c1d22")); mats.get("glow", white, true, 0.0).b(-7.62, 1.02, -5.549, -7.3, 1.25, -5.548, w("#2a3b2a"));
    mats.get("plain", white, false, 0.0).b(-5.2, 0.97, -5.95, -4.75, 1.62, -5.5, w("#c0392b")); mats.get("glow", white, true, 0.0).b(-5.15, 1.1, -5.499, -4.8, 1.5, -5.498, w("#ffe6a0"));
    mats.get("snackNeon", snack_neon, true, 0.0).quad([-7.2, 2.2, -5.98], [-5.0, 2.2, -5.98], [-5.0, 2.75, -5.98], [-7.2, 2.75, -5.98], WHITE);
    // ---- glass-door drinks fridge (back right)
    mats.get("plain", white, false, 0.0).b(6.2, 0.0, -6.0, 7.6, 2.05, -5.4, w("#15171c")); solid(6.2, -6.0, 7.6, -5.3);
    mats.get("fridgeGlass", fridge, true, 0.0).quad([6.28, 0.12, -5.395], [7.52, 0.12, -5.395], [7.52, 1.95, -5.395], [6.28, 1.95, -5.395], WHITE);
    // ---- pool table (front left)
    mats.get("felt", felt, false, 0.0).bx(-5.55, 0.74, 2.6, -3.25, 0.82, 3.9, w("#ffffff"), BoxO { tile: 0.6, skip: SK_BOTTOM, inward: false });
    mats.get("wood", wood, false, 0.0).b(-5.7, 0.7, 2.45, -3.1, 0.9, 2.6, w("#5a3418")).b(-5.7, 0.7, 3.9, -3.1, 0.9, 4.05, w("#5a3418")).b(-5.7, 0.7, 2.6, -5.55, 0.9, 3.9, w("#5a3418")).b(-3.25, 0.7, 2.6, -3.1, 0.9, 3.9, w("#5a3418"));
    for (px, pz) in [(-5.6, 2.5), (-3.25, 2.5), (-5.6, 3.85), (-3.25, 3.85)] { mats.get("wood", wood, false, 0.0).b(px, 0.0, pz, px + 0.14, 0.7, pz + 0.14, w("#3b2414")); }
    for (col, x, z) in [("#ffd34d", -4.9, 3.1), ("#c0392b", -4.6, 3.4), ("#2f6f9e", -4.2, 3.0), ("#ffffff", -3.8, 3.25), ("#111111", -4.5, 2.95)] { mats.get("glow", white, true, 0.0).sphere(x, 0.855, z, 0.035, 0.035, 0.035, 8, w(col)); }
    solid(-5.7, 2.45, -3.1, 4.05);
    interact.push(it(Kind::Pool, "Pool table", "Take a shot", -4.4, 0.85, 3.25, 0.9));
    // ---- car under a cover (back right)
    mats.get("fabric", fabric, false, 0.0).bx(1.9, 0.0, -5.6, 5.1, 0.85, -3.6, w("#3d4a5c"), tile(0.6)).bx(2.6, 0.85, -5.35, 4.3, 1.32, -3.85, w("#3d4a5c"), tile(0.6));
    solid(1.9, -5.6, 5.1, -3.6);
    interact.push(it(Kind::Car, "Car (covered)", "Peek under the cover", 3.5, 1.0, -4.6, 1.4));
    mats.get("plain", white, false, 0.0).c(1.35, 0.0, -5.4, 0.3, 0.9, 16, w("#2f6f4e")); solid(1.05, -5.7, 1.65, -5.1);
    for k in 0..4 { mats.get("plain", white, false, 0.0).cyl(5.55, k as f32 * 0.22, -4.6, 0.36, 0.2, 18, w("#15161a"), CylO { cap_col: Some(w("#0a0a0c")), ..Default::default() }); }
    solid(5.15, -5.0, 5.95, -4.2);
    interact.push(it(Kind::Door, "Garage door", "Open it", 0.0, 1.4, -5.9, 1.6));
    // ---- workbench + pegboard (left back)
    mats.get("wood", wood, false, 0.0).bx(-7.95, 0.85, -4.9, -7.25, 0.92, -2.4, w("#ffffff"), tile(0.8)); mats.get("plain", white, false, 0.0).b(-7.9, 0.0, -4.85, -7.3, 0.85, -2.45, w("#4a4d55"));
    mats.get("peg", peg, false, 0.0).quad([-7.97, 1.05, -2.45], [-7.97, 1.05, -4.85], [-7.97, 2.25, -4.85], [-7.97, 2.25, -2.45], WHITE);
    solid(-8.0, -4.9, -7.25, -2.4);
    // ---- arcade cabinets + jukebox (front wall)
    for (i, x) in [3.0f32, 4.0].iter().enumerate() {
        let x = *x;
        mats.get("plain", white, false, 0.0).b(x - 0.4, 0.0, 5.4, x + 0.4, 1.85, 6.0, w(if i == 1 { "#2a1450" } else { "#5a1020" }));
        mats.get("plain", white, false, 0.0).b(x - 0.42, 0.9, 5.3, x + 0.42, 0.98, 5.55, w("#1a1b20"));
        mats.get("arcade", arc, true, 0.0).quad([x + 0.32, 1.05, 5.39], [x - 0.32, 1.05, 5.39], [x - 0.32, 1.55, 5.39], [x + 0.32, 1.55, 5.39], WHITE);
        mats.get("glow", white, true, 0.0).b(x - 0.38, 1.65, 5.385, x + 0.38, 1.8, 5.39, w(if i == 1 { "#ff2bd6" } else { "#39ff6a" }));
        interact.push(it(Kind::Arcade, "HIGH OFFICE arcade", "Play (back to the fight)", x, 1.3, 5.4, 0.5));
    }
    solid(2.55, 5.3, 4.45, 6.0);
    mats.get("plain", white, false, 0.0).b(-6.95, 0.0, 5.45, -6.05, 1.7, 6.0, w("#5a2a10"));
    mats.get("juke", juke, true, 0.0).quad([-6.1, 0.25, 5.44], [-6.9, 0.25, 5.44], [-6.9, 1.6, 5.44], [-6.1, 1.6, 5.44], WHITE);
    solid(-7.0, 5.4, -6.0, 6.0);
    interact.push(it(Kind::Juke, "Jukebox", "Change station", -6.5, 1.0, 5.45, 0.6));
    // ---- posters
    mats.get("p1", p1, false, 0.0).quad([1.6, 1.3, 5.97], [0.2, 1.3, 5.97], [0.2, 2.7, 5.97], [1.6, 2.7, 5.97], WHITE);
    mats.get("p2", p2, false, 0.0).quad([7.97, 1.0, 3.0], [7.97, 1.0, 4.6], [7.97, 3.0, 4.6], [7.97, 3.0, 3.0], WHITE);
    mats.get("p3", p3, false, 0.0).quad([-7.97, 1.0, 4.4], [-7.97, 1.0, 2.9], [-7.97, 2.5, 2.9], [-7.97, 2.5, 4.4], WHITE);
    mats.get("chill", chill_neon, true, 0.0).quad([-1.6, 2.3, 5.97], [-3.6, 2.3, 5.97], [-3.6, 2.8, 5.97], [-1.6, 2.8, 5.97], WHITE);

    // ---- items → billboards + interactables
    let mut billboards: Vec<Billboard> = vec![];
    for p in &places {
        billboards.push(Billboard { kind: p.kind, id: p.id, x: p.x, y: p.y, z: p.z, h: p.h, tex: texs[p.tex] });
        let label = if p.kind == Kind::Drug { crate::stash::find_item(p.id).map(|i| i.name).unwrap_or(p.id).to_string() }
            else { super::trips::consume_def(p.id).map(|c| c.name).unwrap_or(p.id).to_string() };
        interact.push(Interact { kind: p.kind, id: p.id, act: "", label, verb: "", x: p.x, y: p.y + p.h * 0.5, z: p.z, r: 0.2, seat: None, bb: Some(billboards.len() - 1) });
    }

    // ---- lights (x, y, z, radius) + (colour, intensity); the main loop animates some of them
    let mut lights: Vec<Light> = vec![];
    let mut l = |x: f32, y: f32, z: f32, r: f32, col: &str, k: f32, tag: &'static str| { let c4 = hx(col); lights.push(Light { x, y, z, r, c: [c4[0], c4[1], c4[2]], base: k, tag }); };
    l(-3.0, 3.0, -1.0, 12.0, "#dfe9ff", 1.25, "tube"); l(3.0, 3.0, 1.0, 12.0, "#dfe9ff", 1.2, "tube");
    l(-5.0, 3.0, 3.6, 10.0, "#dfe9ff", 0.95, "tube"); l(4.0, 3.0, -3.5, 10.0, "#dfe9ff", 0.95, "tube");
    l(-2.75, 1.5, 3.0, 5.5, "#ffb46b", 1.2, "lamp"); l(0.0, 1.35, -1.9, 4.5, "#6aa8ff", 0.8, "tv");
    l(-7.5, 2.8, 0.0, 4.5, "#ff2bd6", 0.9, "neon"); l(7.3, 2.8, 0.0, 4.5, "#4db6ff", 0.8, "neon");
    l(6.9, 1.0, -4.9, 2.8, "#bfe6ff", 0.9, "fridge"); l(2.75, 0.9, 3.0, 2.6, "#ff6a3d", 0.8, "lava");
    l(3.5, 1.4, 4.6, 4.0, "#b04dff", 1.0, "arcade"); l(-6.1, 2.4, -5.2, 4.5, "#ffd9a0", 0.8, "kitchen");
    l(6.0, 0.75, -1.3, 2.6, "#3fb8ff", 1.3, "aqua"); l(6.0, 0.75, 1.3, 2.6, "#3fd8ff", 1.3, "aqua"); // the tank glows from inside
    l(4.9, 0.5, 0.0, 2.2, "#2a9fff", 0.6, "aqua");

    let mut draws = vec![];
    for name in mats.order.clone() {
        let m = mats.m.remove(name).unwrap();
        if let Some(mesh) = upload(gl, &m.mb) { draws.push(Draw { mesh, tex: texs[m.tex], emis: m.emis, glass: m.glass, name }); }
    }
    let mut q = MB::default(); q.quad([-0.5, 0.0, 0.0], [0.5, 0.0, 0.0], [0.5, 1.0, 0.0], [-0.5, 1.0, 0.0], WHITE);
    let bb_quad = upload(gl, &q).expect("quad");
    let _ = gl;
    unsafe { gl.bind_vertex_array(None); }
    World {
        draws, lights, colliders, interact, billboards, bb_quad, tv: canvas(tv), arc: canvas(arc), aqua: canvas(aqua), aq,
        bounds: (-RW + 0.3, RW - 0.3, -RD + 0.3, RD - 0.35), imgs: reqs.iter().map(|r| r.img).collect(),
    }
}
