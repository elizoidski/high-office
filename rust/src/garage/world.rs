// HIGH OFFICE — THE GARAGE: the man cave (port of js/garage/world.js).
// Pictures drawn with the 2D canvas (posters, screens, snacks), what you can use, and where the stash stands.
// The room itself is in room.rs.
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use super::engine::*;
use crate::gfx::{hsl, hsla, lin, Ctx, Img};

const OL: &str = "#12151c";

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
pub fn t_rug(c: &mut Ctx, w: f32, h: f32) {
    // a woven rug in deep blues, rust and cream: border bands, a field of small diamonds and a stepped medallion
    let k = w / 420.0; c.save(); c.scale(k, h / 420.0); c.fill_style("#6a2a22"); c.fill_rect(0.0, 0.0, 420.0, 420.0);
    for (i, col) in ["#d8c8a2", "#24324a", "#a2543a", "#24324a", "#d8c8a2"].into_iter().enumerate() { let o = [10.0, 16.0, 34.0, 40.0, 60.0][i]; let t = [5.0, 17.0, 5.0, 19.0, 4.0][i]; c.stroke_style(col); c.line_width(t); c.stroke_rect(o + t / 2.0, o + t / 2.0, 420.0 - 2.0 * o - t, 420.0 - 2.0 * o - t); }
    let dia = |c: &mut Ctx, x: f32, y: f32, r: f32, col: &str| { c.fill_style(col); c.begin_path(); c.move_to(x, y - r); c.line_to(x + r, y); c.line_to(x, y + r); c.line_to(x - r, y); c.close_path(); c.fill(); };
    for i in 0..20 { let q = 24.0 + i as f32 * 19.6; for (x, y) in [(q, 50.0), (q, 370.0), (50.0, q), (370.0, q)] { dia(c, x, y, 6.0, if i % 2 == 0 { "#d8c8a2" } else { "#b8683f" }); } }
    for y in 0..14 { for x in 0..14 { let (px, py) = (76.0 + x as f32 * 20.6, 76.0 + y as f32 * 20.6); dia(c, px, py, if (x + y) % 2 == 0 { 7.0 } else { 3.5 }, if (x + y) % 2 == 0 { "#7c382c" } else { "#c39a64" }); } }
    for (r, col) in [(132.0, "#d8c8a2"), (125.0, "#24324a"), (104.0, "#a2543a"), (96.0, "#d8c8a2"), (90.0, "#33486a"), (64.0, "#c39a64"), (57.0, "#6a2a22"), (34.0, "#d8c8a2"), (27.0, "#24324a"), (11.0, "#c39a64")] { c.fill_style(col); let n = 8; let s = r / n as f32; for i in 0..n { let hw = r - i as f32 * s; c.fill_rect(210.0 - hw, 210.0 - (i + 1) as f32 * s, hw * 2.0, s * (2 * i + 2) as f32); } } // stepped edges, like the weave
    let mut r = Lcg::new(17); speck(c, 420.0, 420.0, 5000, &mut r, &["rgba(0,0,0,0.10)", "rgba(255,240,210,0.06)"], 1.0, 2.0); c.fill_style("rgba(0,0,0,0.05)"); let mut y = 0.0; while y < 420.0 { c.fill_rect(0.0, y, 420.0, 1.0); y += 3.0; } c.restore();
}
pub fn t_pegboard(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#b48a5a"); c.fill_rect(0.0, 0.0, w, h);
    c.fill_style("rgba(40,25,10,0.6)");
    let mut y = 8.0; while y < h { let mut x = 8.0; while x < w { c.begin_path(); c.arc(x, y, 2.2, 0.0, TAU); c.fill(); x += 16.0; } y += 16.0; }
    c.fill_style("#c0392b"); rr(c, 40.0, 40.0, 20.0, 90.0, 6.0); c.fill(); c.fill_style("#9aa3ad"); c.fill_rect(44.0, 130.0, 12.0, 70.0); // screwdriver
    c.fill_style("#2c3e50"); c.fill_rect(110.0, 50.0, 16.0, 110.0); c.fill_style("#9aa3ad"); c.fill_rect(95.0, 40.0, 46.0, 24.0); // hammer
    c.stroke_style("#9aa3ad"); c.line_width(12.0); c.begin_path(); c.arc(220.0, 90.0, 34.0, 0.3, 5.9); c.stroke(); // wrench-ish ring
    c.fill_style("#f1c40f"); rr(c, 300.0, 50.0, 70.0, 50.0, 8.0); c.fill(); c.fill_style(OL); c.fill_rect(330.0, 100.0, 10.0, 60.0); // tape measure
    c.fill_style("#e67e22"); rr(c, 400.0, 40.0, 60.0, 120.0, 10.0); c.fill(); // drill
}
pub fn t_jukebox(c: &mut Ctx, w: f32, h: f32) {
    c.fill_style("#1a0f0a"); c.fill_rect(0.0, 0.0, w, h);
    for (i, col) in ["#ff2bd6", "#ffd34d", "#39ff6a", "#4db6ff"].iter().enumerate() {
        let rr_ = w * 0.42 - i as f32 * 14.0;
        c.stroke_style(*col); c.line_width(10.0); c.begin_path();
        c.arc(w / 2.0, h * 0.45, rr_, PI, TAU); c.line_to(w / 2.0 + rr_, h * 0.95);
        c.move_to(w / 2.0 - rr_, h * 0.45); c.line_to(w / 2.0 - rr_, h * 0.95); c.stroke();
    }
    c.fill_style("#ffe9b0"); c.font("bold 26px sans-serif"); c.text_align("center"); c.fill_text("TUNES", w / 2.0, h * 0.62);
}
pub fn poster(c: &mut Ctx, kind: &str, w: f32, h: f32) {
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
    c.save(); c.scale(ARC.0 / 256.0, ARC.1 / 192.0); c.fill_style("#05060a"); c.fill_rect(0.0, 0.0, 256.0, 192.0);
    for i in 0..30 { let fi = i as f32; c.fill_style(format!("rgba(255,255,255,{})", 0.2 + 0.5 * ((i * 7) % 3) as f32 / 3.0)); c.fill_rect((fi * 53.0 + t * 30.0 * (1.0 + (i % 3) as f32)) % 256.0, (fi * 37.0) % 192.0, 2.0, 2.0); }
    c.text_align("center"); c.text_baseline("alphabetic"); c.font("bold 30px sans-serif"); c.fill_style("#39ff6a"); c.fill_text("HIGH", 128.0, 70.0); c.fill_style("#ff2bd6"); c.fill_text("OFFICE", 128.0, 104.0);
    if (t * 5.0).sin() > 0.0 { c.fill_style("#ffd34d"); c.font("bold 14px sans-serif"); c.fill_text("INSERT COIN", 128.0, 150.0); }
    c.text_align("left"); c.restore();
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
pub enum Kind { Seat, Tv, Tank, Juke, Drug, Snack, Drink, /// an activity: `act` says which one
    Act }
#[derive(Clone, Copy, Debug)]
pub struct Seat { pub x: f32, pub z: f32, pub yaw: f32, pub low: bool }
#[derive(Clone, Debug)]
pub struct Interact { pub kind: Kind, pub id: &'static str, pub act: &'static str, pub label: String, pub verb: &'static str,
    pub x: f32, pub y: f32, pub z: f32, pub r: f32, pub seat: Option<Seat>, pub bb: Option<usize> }
/// Something you can pick up: a picture that always faces you.
pub struct Billboard { pub kind: Kind, pub id: &'static str, pub x: f32, pub y: f32, pub z: f32, pub h: f32, pub tex: glow::Texture }
#[derive(Clone, Copy)]
pub struct Collider { pub x0: f32, pub z0: f32, pub x1: f32, pub z1: f32 }
#[derive(Clone, Copy)]
pub struct AqBox { pub x0: f32, pub x1: f32, pub z0: f32, pub z1: f32, pub y0: f32, pub y1: f32 }
/// An image the 2D canvas draws into and GL samples.
#[derive(Clone, Copy)]
pub struct Canvas { pub img: Img, pub tex: glow::Texture }
pub struct World {
    pub colliders: Vec<Collider>, pub interact: Vec<Interact>, pub billboards: Vec<Billboard>,
    pub tv: Canvas, pub arc: [Canvas; 3], pub board: Canvas, pub pals: Vec<Canvas>, pub imgs: Vec<Img>,
}
impl World { pub fn free(&self, c: &mut Ctx) { for i in &self.imgs { c.delete_image(*i); } } }

/// Size of the pictures on the arcade screens and the dry-wipe board.
pub const ARC: (f32, f32) = (640.0, 480.0);
pub const BOARD_PX: (f32, f32) = (620.0, 440.0);

pub fn build(c: &mut Ctx, gl: &glow::Context) -> World {
    let mut imgs: Vec<(Img, bool)> = vec![];
    let mut paint = |c: &mut Ctx, w: u32, h: u32, mips: bool, f: &dyn Fn(&mut Ctx)| -> usize { let img = c.create_image(w, h); c.begin_offscreen(img, true); f(c); c.end_offscreen(); imgs.push((img, mips)); imgs.len() - 1 };
    let tv = paint(c, 320, 180, false, &|c| draw_tv(c, 0, 0.0, 0.0));
    let arc = [0, 1, 2].map(|_| paint(c, ARC.0 as u32, ARC.1 as u32, false, &|c| draw_arcade(c, 0.0)));
    let board = paint(c, BOARD_PX.0 as u32, BOARD_PX.1 as u32, false, &|c| { c.fill_style("#fff"); c.fill_rect(0.0, 0.0, BOARD_PX.0, BOARD_PX.1); });
    let pals: Vec<usize> = (0..super::pals::SLOTS).map(|_| paint(c, super::pals::PX.0, super::pals::PX.1, false, &|c| c.clear_rect(0.0, 0.0, super::pals::PX.0 as f32, super::pals::PX.1 as f32))).collect();
    // everything you can take: where it stands and its picture (one per id)
    let mut places: Vec<(Kind, &'static str, f32, f32, f32, f32)> = vec![]; let mut put = |k: Kind, id: &'static str, x: f32, y: f32, z: f32, h: f32| places.push((k, id, x, y, z, h));
    let (d, s, k) = (Kind::Drug, Kind::Snack, Kind::Drink); let f = |i: usize| i as f32;
    for (i, id) in ["joint", "bong", "bubbler", "pipe"].into_iter().enumerate() { put(d, id, -0.6 + f(i) * 0.4, 0.44, 0.8, if id == "bong" { 0.36 } else { 0.28 }); }
    for (i, id) in ["vape", "cart", "fatty", "dabs", "cigar"].into_iter().enumerate() { put(d, id, -0.45 + f(i) * 0.26, 0.44, 1.2, if id == "fatty" || id == "dabs" { 0.32 } else { 0.25 }); }
    // on the aquarium's glass top: the pills, powders and syrups...
    for (i, id) in ["coke", "ketamine", "molly", "xanax", "adderall", "bathsalts", "poppers", "whippets", "2cb", "dxm", "kratom", "spice"].into_iter().enumerate() { put(d, id, 7.8, 1.1, -2.42 + f(i) * 0.44, 0.27); }
    // ...and the drinks: alcohol is the only thing in here that can black you out
    for (i, id) in ["shot", "whiskey", "wine", "rumcola", "absinthe", "shot"].into_iter().enumerate() { put(k, id, 7.38, 1.1, -2.2 + f(i) * 0.88, 0.26); }
    for (row, y) in [(["acid", "shrooms", "peyote"], 1.09f32), (["dmt", "salvia", "ayahuasca"], 1.59), (["toad", "kava", "nutmeg"], 0.59)] { for (i, id) in row.into_iter().enumerate() { put(d, id, -9.62, y, -0.9 + f(i) * 0.9, 0.38); } }
    // the snack island, the popcorn machine and the drinks fridge
    put(d, "brownie", -7.72, 0.94, -5.45, 0.26); put(d, "lean", -6.66, 0.94, -5.45, 0.3);
    for (i, id) in ["chips", "pizza", "donut", "gummies", "nachos"].into_iter().enumerate() { put(s, id, -7.76 + f(i) * 0.28, 0.94, if i % 2 == 0 { -5.75 } else { -5.62 }, 0.26); }
    put(s, "popcorn", -6.7, 0.97, -7.38, 0.24);
    for (i, id) in ["water", "soda", "energy", "beer", "coffee", "oj"].into_iter().enumerate() { put(k, id, 5.5 + (i % 2) as f32 * 0.6, 0.19 + (i / 2) as f32 * 0.6, -7.58, 0.34); }
    let mut icons: HashMap<&'static str, usize> = HashMap::new();
    for (kind, id, ..) in &places { if !icons.contains_key(id) { let i = if *kind == Kind::Drug { paint(c, 256, 256, true, &|c| crate::stash::draw_item(c, id, 128.0, 128.0, 200.0, 0.0)) } else { paint(c, 256, 256, true, &|c| draw_snack(c, id, 128.0, 128.0, 210.0, 0.0)) }; icons.insert(id, i); } }
    c.flush();
    let texs: Vec<glow::Texture> = imgs.iter().map(|(i, mips)| { let t = c.native_tex(*i).expect("native texture"); tex_params(gl, t, false, *mips); t }).collect();
    let canvas = |i: usize| Canvas { img: imgs[i].0, tex: texs[i] };
    let mut interact = super::room::interactables(); let mut billboards: Vec<Billboard> = vec![];
    for (kind, id, x, y, z, h) in places {
        billboards.push(Billboard { kind, id, x, y, z, h, tex: texs[icons[id]] });
        let label = if kind == Kind::Drug { crate::stash::find_item(id).map(|i| i.name).unwrap_or(id).to_string() } else { super::trips::consume_def(id).map(|c| c.name).unwrap_or(id).to_string() };
        interact.push(Interact { kind, id, act: "", label, verb: "", x, y: y + h * 0.5, z, r: 0.2, seat: None, bb: Some(billboards.len() - 1) });
    }
    World { colliders: super::room::colliders(), interact, billboards, tv: canvas(tv), arc: arc.map(canvas), board: canvas(board), pals: pals.into_iter().map(canvas).collect(), imgs: imgs.iter().map(|i| i.0).collect() }
}
