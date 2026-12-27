// HIGH OFFICE — combat drawing: fighters with their FX (slashes, auras, shields, beams), projectiles,
// sparks / bursts / pops, anime impact frames, the air-combo backdrop and the screen-space super cut-in.
use std::f32::consts::PI;

use femtovg::Color;

use crate::fighter::*;
use crate::game::Game;
use crate::gfx::*;
use crate::roster::{draw_fighter, draw_rigged, DrawOpts};

fn fd(c: &mut Ctx, size: f32) { c.font_spec(FontSpec { size, display: true, bold: false, italic: false }); }
fn fb(c: &mut Ctx, size: f32, bold: bool) { c.font_spec(FontSpec { size, display: false, bold, italic: false }); }

/// centred outlined label, shrunk to fit max_w
pub fn label<F: IntoStyle + Clone>(c: &mut Ctx, text: &str, x: f32, y: f32, size: f32, fill: F, stroke: Option<&str>, max_w: f32) {
    if text.is_empty() { return; }
    let mut s = size;
    fd(c, s);
    let w = c.measure(text);
    if max_w > 0.0 && w > max_w { s = (s * max_w / w).floor().max(8.0); fd(c, s); }
    c.text_align("center"); c.text_baseline("middle");
    if let Some(st) = stroke { c.line_join("round"); c.line_width((s * 0.28).max(2.0)); c.stroke_style(st); c.stroke_text(text, x, y); }
    c.fill_style(fill); c.fill_text(text, x, y);
}
fn star_path(c: &mut Ctx, cx: f32, cy: f32, rx: f32, ry: f32, n: i32, inner: f32, rot: f32) {
    c.begin_path();
    for i in 0..n * 2 {
        let a = rot + (i as f32 / (n * 2) as f32) * TAU;
        let m = if i % 2 == 0 { 1.0 } else { inner };
        let (px, py) = (cx + a.cos() * rx * m, cy + a.sin() * ry * m);
        if i == 0 { c.move_to(px, py); } else { c.line_to(px, py); }
    }
    c.close_path();
}
fn ease_out(x: f32) -> f32 { let u = 1.0 - clamp(x, 0.0, 1.0); 1.0 - u * u * u }
/// A blade of light swept from angle `a0` to `a1`: thin at the tail, full near the leading edge, pointed at both ends.
fn crescent(c: &mut Ctx, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, thick: f32, facing: f32) {
    const N: i32 = 22; c.begin_path();
    let at = |u: f32, rr: f32| { let a = a0 + (a1 - a0) * u; (cx + facing * a.cos() * rr, cy + a.sin() * rr) };
    for i in 0..=N { let (x, y) = at(i as f32 / N as f32, r); if i == 0 { c.move_to(x, y); } else { c.line_to(x, y); } }
    for i in (0..=N).rev() { let u = i as f32 / N as f32; let w = u.powf(1.4) * ((1.0 - u) * 7.0).min(1.0).sqrt(); let (x, y) = at(u, (r - thick * w).max(2.0)); c.line_to(x, y); }
    c.close_path();
}
fn tint_of(hue: f32, amt: f32) -> [f32; 4] { let k = hsl(hue, 95.0, 60.0); [k.r * 255.0, k.g * 255.0, k.b * 255.0, amt] }
fn fx_color(f: &Fighter) -> &'static str { if f.super_def.color.is_empty() { "#7fe9ff" } else { f.super_def.color } }

const SLASH: [(&str, [f32; 4]); 14] = [("kick", [-0.9, 0.5, 125.0, 130.0]), ("roundhouse", [-1.9, 0.8, 150.0, 140.0]), ("axe", [-2.0, 0.3, 140.0, 150.0]),
    ("sweep", [0.2, 1.3, 150.0, 40.0]), ("air", [-0.2, 1.3, 120.0, 90.0]), ("airspin", [-3.0, 3.0, 145.0, 120.0]), ("spike", [-1.3, 1.9, 150.0, 120.0]),
    ("rushfin", [-1.4, 0.7, 170.0, 140.0]), ("slide", [0.6, 1.2, 140.0, 40.0]), ("dive", [0.4, 1.3, 120.0, 70.0]),
    ("tornado", [1.2, -5.0, 150.0, 150.0]), ("lowrise", [1.3, -1.3, 140.0, 80.0]), ("moonsault", [1.4, -2.6, 140.0, 150.0]), ("stomp", [-1.4, 1.2, 110.0, 70.0])];
fn is_thrust(s: &str) -> bool { matches!(s, "shoulder" | "flurry" | "punch" | "fpunch" | "fpunch2" | "bpunch" | "airp" | "airp2" | "haymaker" | "heavy") }

impl Game {
    fn draw_shadow(&self, c: &mut Ctx, f: &Fighter, k0: f32) {
        let fl = self.floor_y;
        let h = (fl - f.y).max(0.0);
        let s = clamp(1.0 - h / 520.0, 0.35, 1.0);
        let lying = matches!(f.state, "ko" | "down" | "greenout") && f.on_ground;
        let k = f.sz;
        c.fill_style(rgba(0.0, 0.0, 0.0, k0 * s * clamp(f.alpha, 0.2, 1.0)));
        c.begin_path();
        c.ellipse(f.x, fl + 3.0, (if lying { 110.0 } else { 62.0 * s }) * k, 13.0 * s * k, 0.0, 0.0, TAU, false);
        c.fill();
    }

    fn draw_slash(&self, c: &mut Ctx, fi: usize) {
        let f = &self.fs[fi];
        let Some(a) = &f.atk else { return };
        if !is_atk_state(f.state) || a.name != f.state { return; }
        let d = a.d; let t = f.state_t;
        if t < d.s || t > d.s + d.a + 0.09 { return; }
        let p = clamp((t - d.s) / (d.a + 0.09), 0.0, 1.0); let k = f.sz; let col = fx_color(f);
        c.save(); c.comp("lighter");
        if let Some((_, s0)) = SLASH.iter().find(|(n, _)| *n == f.state) {
            let (cx, cy, r) = (f.x + f.facing * 18.0 * k, f.y - s0[3] * k, s0[2] * k);
            let head = s0[0] + (s0[1] - s0[0]) * ease_out(p * 1.6);
            let tail = s0[0] + (s0[1] - s0[0]) * (p * 1.5 - 0.6).max(0.0);
            let fade = 1.0 - (p - 0.5).max(0.0) / 0.5;
            // three crescents, one inside the other: a wide soft one, the fighter's colour, a white-hot edge
            for (al, th, dr, colr) in [(0.20, 74.0, 16.0, col), (0.55, 44.0, 7.0, col), (0.95, 15.0, 1.0, "#ffffff")] { c.global_alpha(fade * al); c.fill_style(colr); crescent(c, cx, cy, r + dr * k, tail, head, th * k * (0.55 + 0.45 * fade), f.facing); c.fill(); }
            // streaks peeling off the edge
            c.line_cap("round"); c.stroke_style("#ffffff");
            for i in 0..4 { let u = head - (head - tail) * (0.12 + 0.2 * i as f32); let r1 = r + (18.0 + 13.0 * i as f32) * k; c.global_alpha(fade * (0.6 - 0.12 * i as f32)); c.line_width((3.2 - 0.6 * i as f32) * k); c.begin_path();
                for j in 0..6 { let a = u - (head - tail) * 0.05 * j as f32; let (px, py) = (cx + f.facing * a.cos() * r1, cy + a.sin() * r1); if j == 0 { c.move_to(px, py); } else { c.line_to(px, py); } } c.stroke(); }
        } else if is_thrust(f.state) {
            let h = self.get_hit(fi);
            let bx = h.as_ref().map(|h| h.bx.x + if f.facing > 0.0 { h.bx.w } else { 0.0 }).unwrap_or(f.x + f.facing * 110.0 * k);
            let by = h.as_ref().map(|h| h.bx.y + h.bx.h / 2.0).unwrap_or(f.y - 170.0 * k);
            let up = f.state == "heavy"; let many = f.state == "flurry"; let big = matches!(f.state, "haymaker" | "shoulder" | "heavy" | "fpunch2");
            let fade = 1.0 - p; let n = if many { 5 } else { 1 };
            // a punch pushes a spear of air in front of the fist; a flurry throws a whole fan of them
            for i in 0..n {
                let off = if many { ((i as f32 * 2.4 + (t * 40.0).floor() * 1.7).sin()) * 58.0 * k } else { 0.0 };
                let len = (if big { 190.0 } else if many { 130.0 } else { 140.0 }) * k * (0.6 + 0.4 * ease_out(p * 3.0)); let w = (if big { 34.0 } else { 20.0 }) * k * fade;
                let (tx, ty, dx, dy) = if up { (bx - f.facing * 26.0 * k, by - 30.0 * k, 0.0, 1.0) } else { (bx + f.facing * 14.0 * k, by + off, -f.facing, 0.0) };
                let (nx, ny) = (-dy, dx);
                for (al, ws, ls, colr) in [(0.22, 1.9, 1.0, col), (0.6, 1.0, 0.86, col), (0.95, 0.36, 0.66, "#ffffff")] {
                    c.global_alpha(fade * al * if many { 0.7 } else { 1.0 }); c.fill_style(colr); let (w, l) = (w * ws, len * ls);
                    c.begin_path(); c.move_to(tx, ty); c.quad_to(tx + dx * l * 0.12 + nx * w, ty + dy * l * 0.12 + ny * w, tx + dx * l, ty + dy * l); c.quad_to(tx + dx * l * 0.12 - nx * w, ty + dy * l * 0.12 - ny * w, tx, ty); c.close_path(); c.fill();
                }
            }
            if big { let r = (18.0 + 70.0 * ease_out(p * 1.4)) * k; c.global_alpha(fade * 0.7); c.stroke_style("#ffffff"); c.line_width(5.0 * k * fade + 0.5); c.begin_path();
                if up { c.ellipse(bx - f.facing * 26.0 * k, by, r, r * 0.3, 0.0, 0.0, TAU, false); } else { c.ellipse(bx - f.facing * 20.0 * k, by, r * 0.3, r, 0.0, 0.0, TAU, false); } c.stroke(); }
        }
        c.restore();
    }

    /// full meter: a flickering power aura
    fn draw_power_aura(&self, c: &mut Ctx, f: &Fighter) {
        if f.meter < 100.0 || f.state == "super" || f.hp <= 0.0 || is_nohit(f.state) { return; }
        let (k, t, col, cx, base) = (f.sz, self.cb.time, fx_color(f), f.x, f.y);
        c.save();
        c.comp("lighter");
        let gr = rad(cx, base - 110.0 * k, 10.0, cx, base - 110.0 * k, 150.0 * k).stop(0.0, col).stop(1.0, "rgba(0,0,0,0)");
        c.global_alpha(0.16 + 0.05 * (t * 13.0).sin()); c.fill_style(gr);
        c.begin_path(); c.ellipse(cx, base - 110.0 * k, 105.0 * k, 150.0 * k, 0.0, 0.0, TAU, false); c.fill();
        for i in 0..9 {
            let fi = i as f32;
            let ph = (t * 2.2 + fi * 0.37) % 1.0;
            let x = cx + (fi * 2.4 + t * 3.0).sin() * 62.0 * k;
            let h = (70.0 + (i % 3) as f32 * 30.0) * k;
            let y = base - 10.0 - ph * 210.0 * k;
            c.global_alpha(0.35 * (1.0 - ph)); c.fill_style(if i % 3 != 0 { col } else { "#ffffff" });
            c.begin_path(); c.move_to(x - 9.0 * k, y); c.quad_to(x, y - h, x + 9.0 * k, y); c.close_path(); c.fill();
        }
        c.restore();
    }

    fn draw_ghost(&self, c: &mut Ctx, x: &Fx) {
        let FxK::Ghost { def, pose, pt, facing, sz, hue } = &x.k else { return };
        let a = 1.0 - x.t / x.life;
        draw_fighter(c, def, pose, *pt, self.t, x.x, x.y, *sz, *facing,
            &DrawOpts { alpha: 0.42 * a, flash: 0.35, tint: tint_of(*hue, 0.85), ..Default::default() });
    }

    fn draw_aura(&self, c: &mut Ctx, fi: usize) {
        let f = &self.fs[fi];
        let Some(s) = &f.sup else { return };
        if f.state != "super" || !(self.cb.freeze_t > 0.0 || s.phase == "dash") || self.cb.super_owner != Some(fi) { return; }
        let (col, cx, cy) = (f.super_def.color, f.x, f.y - 120.0);
        let r = 170.0 + (self.cb.time * 30.0).sin() * 10.0;
        c.save();
        c.global_alpha(0.6); c.fill_style(rad(cx, cy, 10.0, cx, cy, r).stop(0.0, col).stop(1.0, "rgba(0,0,0,0)"));
        c.begin_path(); c.circle(cx, cy, r); c.fill();
        c.global_alpha(0.8); c.stroke_style(col); c.line_width(3.0);
        let rot = self.t * 3.0;
        for i in 0..14 {
            let a = rot + (i as f32 / 14.0) * TAU;
            c.begin_path();
            c.move_to(cx + a.cos() * r * 0.55, cy + a.sin() * r * 0.55);
            c.line_to(cx + a.cos() * r * 1.05, cy + a.sin() * r * 1.05);
            c.stroke();
        }
        c.restore();
    }

    fn draw_speed_lines(&self, c: &mut Ctx, f: &Fighter) {
        if f.sj_t > 0.0 || (f.state == "launched" && f.vy < -800.0) { // vertical streaks under a super jump / big launch
            c.save(); c.stroke_style(if f.state == "launched" { "#ffffff" } else { fx_color(f) }); c.line_cap("round");
            for i in 0..7 {
                let x = f.x + (i as f32 - 3.0) * 22.0 + ((i * 13) % 9) as f32;
                let len = 60.0 + ((i * 41) % 70) as f32;
                c.global_alpha(0.3 + 0.12 * (i % 3) as f32); c.line_width(2.0 + (i % 2) as f32 * 2.0);
                c.begin_path(); c.move_to(x, f.y + 10.0 + (i % 3) as f32 * 14.0); c.line_to(x, f.y + 10.0 + len); c.stroke();
            }
            c.restore();
        }
        let moving = matches!(f.state, "dash" | "airdash" | "shoulder" | "rushfin" | "slide" | "fpunch2");
        let sp_dash = f.state == "special" && f.sp.as_ref().map(|s| s.dashing).unwrap_or(false);
        let sup_dash = f.state == "super" && f.sup.as_ref().map(|s| s.phase == "dash").unwrap_or(false) && self.cb.freeze_t <= 0.0;
        if !(moving || sp_dash || sup_dash) { return; }
        let col = if moving { if f.state == "airdash" { "#bfe6ff" } else { fx_color(f) } }
            else if f.state == "super" { f.super_def.color } else { f.sp.as_ref().map(|s| s.d.color).unwrap_or("#ffffff") };
        c.save();
        c.stroke_style(col); c.line_cap("round");
        for i in 0..6 {
            let y = f.y - 30.0 - i as f32 * 34.0 - ((i * 37) % 11) as f32;
            let len = 70.0 + ((i * 53) % 60) as f32;
            c.global_alpha(0.25 + 0.1 * (i % 3) as f32);
            c.line_width(3.0 + (i % 2) as f32 * 2.0);
            c.begin_path(); c.move_to(f.x - f.facing * 40.0, y); c.line_to(f.x - f.facing * (40.0 + len), y); c.stroke();
        }
        c.restore();
    }

    fn draw_shield(&self, c: &mut Ctx, f: &Fighter) {
        if f.shield_t <= 0.0 { return; }
        let col = f.shield_color;
        let a = (f.shield_t / 0.25).min(1.0);
        let wob = (self.cb.time * 18.0).sin() * 4.0;
        c.save();
        c.global_alpha(0.16 * a); c.fill_style(col);
        c.begin_path(); c.ellipse(f.x, f.y - 115.0, 88.0 + wob, 136.0 - wob, 0.0, 0.0, TAU, false); c.fill();
        c.global_alpha(0.85 * a); c.stroke_style(col); c.line_width(4.0); c.stroke();
        c.global_alpha(0.5 * a); c.stroke_style("#ffffff"); c.line_width(2.0);
        c.begin_path(); c.ellipse(f.x, f.y - 115.0, 70.0 + wob, 118.0 - wob, 0.0, -2.4, -1.4, false); c.stroke();
        c.global_alpha(a);
        label(c, &f.shield_label, f.x, f.y - 262.0, 13.0, "#ffffff", Some("#111"), 160.0);
        c.restore();
    }

    fn draw_armor(&self, c: &mut Ctx, f: &Fighter) {
        if !f.has_armor() { return; }
        c.save();
        c.global_alpha(0.45 + 0.35 * (self.cb.time * 40.0).sin());
        c.stroke_style("#ffd34d"); c.line_width(5.0);
        c.begin_path(); c.ellipse(f.x, f.y - 112.0, 62.0, 125.0, 0.0, 0.0, TAU, false); c.stroke();
        c.restore();
    }

    fn draw_beam(&self, c: &mut Ctx, f: &Fighter) {
        let Some(s) = &f.sp else { return };
        if f.state != "special" || s.kind != "beam" { return; }
        let (t, col, dir) = (s.t, s.d.color, f.facing);
        let (hx, hy) = (f.x + dir * 55.0, f.y - 165.0);
        c.save();
        if t < 0.25 {
            let r = 6.0 + 22.0 * (t / 0.25);
            c.global_alpha(0.85); c.fill_style(col); c.begin_path(); c.circle(hx, hy, r); c.fill();
            c.fill_style("#ffffff"); c.begin_path(); c.circle(hx, hy, r * 0.45); c.fill();
        } else if t < 0.95 {
            let grow = clamp((t - 0.25) / 0.07, 0.0, 1.0);
            let fade = if t > 0.85 { clamp(1.0 - (t - 0.85) / 0.1, 0.0, 1.0) } else { 1.0 };
            let l = 450.0 * grow; let x0 = if dir > 0.0 { hx } else { hx - l };
            let fl = 1.0 + (self.cb.time * 60.0).sin() * 0.12;
            c.global_alpha(0.35 * fade); c.fill_style(col); c.fill_rect(x0, hy - 30.0 * fl, l, 60.0 * fl);
            c.global_alpha(0.9 * fade); c.fill_rect(x0, hy - 16.0 * fl, l, 32.0 * fl);
            c.fill_style("#ffffff"); c.fill_rect(x0, hy - 5.0, l, 10.0);
            c.fill_style(col); c.begin_path(); c.circle(hx + dir * l, hy, 22.0 * fl); c.fill();
            c.global_alpha(fade);
            label(c, &s.d.label, hx + dir * l * 0.5, hy, 18.0, "#ffffff", Some("#111"), (l - 40.0).max(40.0));
        }
        c.restore();
    }

    // ---------------------------------------------------------------- projectile art (centred at 0,0)
    fn draw_shape(&self, c: &mut Ctx, p: &Proj) {
        let col = p.color; let t = p.t;
        match p.shape {
            "doc" => {
                c.save();
                c.rotate((t * 9.0).sin() * 0.22);
                c.fill_style("#f6f4ec");
                c.begin_path(); c.move_to(-22.0, -29.0); c.line_to(12.0, -29.0); c.line_to(22.0, -19.0); c.line_to(22.0, 29.0); c.line_to(-22.0, 29.0); c.close_path();
                c.fill(); c.stroke_style("#222"); c.line_width(2.0); c.stroke();
                c.fill_style("#d8d4c4"); c.begin_path(); c.move_to(12.0, -29.0); c.line_to(12.0, -19.0); c.line_to(22.0, -19.0); c.close_path(); c.fill();
                c.fill_style(col); c.fill_rect(-18.0, -25.0, 28.0, 8.0);
                c.stroke_style("#9a9a9a"); c.line_width(2.0);
                let mut y = -8.0; while y <= 16.0 { c.begin_path(); c.move_to(-16.0, y); c.line_to(16.0, y); c.stroke(); y += 8.0; }
                c.fill_style(col); c.begin_path(); c.circle(11.0, 21.0, 5.0); c.fill();
                label(c, &p.label, 0.0, 3.0, 12.0, col, Some("#ffffff"), 84.0);
                c.restore();
            }
            "coin" => {
                let sq = (t * 13.0).cos().abs().max(0.12);
                c.save(); c.scale(sq, 1.0);
                c.fill_style("#f2c230"); c.begin_path(); c.circle(0.0, 0.0, 22.0); c.fill();
                c.line_width(4.0); c.stroke_style(col); c.stroke();
                c.fill_style("#c9971a"); c.begin_path(); c.circle(0.0, 0.0, 13.0); c.fill();
                c.restore();
                label(c, &p.label, 0.0, -36.0, 13.0, "#ffe680", Some("#111"), 110.0);
            }
            "bus" => {
                c.save(); c.scale(p.dir, 1.0);
                crate::stash::rr(c, -64.0, -28.0, 128.0, 50.0, 8.0); c.fill_style(col); c.fill(); c.stroke_style("#111"); c.line_width(2.0); c.stroke();
                c.fill_style("rgba(0,0,0,0.25)"); c.fill_rect(-62.0, -27.0, 124.0, 6.0);
                c.fill_style("#bfe6ff");
                for i in 0..5 { c.fill_rect(-56.0 + i as f32 * 21.0, -18.0, 15.0, 13.0); }
                c.fill_rect(51.0, -18.0, 10.0, 22.0);
                c.fill_style("#111"); c.begin_path(); c.circle(-38.0, 23.0, 10.0); c.circle(38.0, 23.0, 10.0); c.fill();
                c.fill_style("#888"); c.begin_path(); c.circle(-38.0, 23.0, 4.0); c.circle(38.0, 23.0, 4.0); c.fill();
                c.fill_style("#fff6a0"); c.fill_rect(60.0, 8.0, 4.0, 7.0);
                c.restore();
                label(c, &p.label, 0.0, 7.0, 14.0, "#ffffff", Some("#111"), 116.0);
            }
            "rocket" => {
                let fl = 16.0 + rnd() * 14.0;
                c.save(); c.scale(p.dir, 1.0);
                c.fill_style("#ffb347"); c.begin_path(); c.move_to(-40.0, -10.0); c.line_to(-40.0 - fl, 0.0); c.line_to(-40.0, 10.0); c.close_path(); c.fill();
                c.fill_style("#fff6a0"); c.begin_path(); c.move_to(-40.0, -5.0); c.line_to(-40.0 - fl * 0.55, 0.0); c.line_to(-40.0, 5.0); c.close_path(); c.fill();
                c.fill_style(col);
                c.begin_path(); c.move_to(-36.0, -13.0); c.line_to(-52.0, -24.0); c.line_to(-24.0, -13.0); c.close_path(); c.fill();
                c.begin_path(); c.move_to(-36.0, 13.0); c.line_to(-52.0, 24.0); c.line_to(-24.0, 13.0); c.close_path(); c.fill();
                crate::stash::rr(c, -40.0, -14.0, 74.0, 28.0, 10.0); c.fill_style("#e8e8ee"); c.fill(); c.stroke_style("#222"); c.line_width(2.0); c.stroke();
                c.fill_style(col); c.fill_rect(-32.0, -13.0, 10.0, 26.0);
                c.begin_path(); c.move_to(32.0, -13.0); c.quad_to(60.0, 0.0, 32.0, 13.0); c.close_path(); c.fill();
                c.restore();
                label(c, &p.label, 2.0, 1.0, 12.0, "#111", Some("#ffffff"), 56.0);
            }
            "card" => {
                c.save();
                c.rotate((t * 7.0).sin() * 0.45);
                crate::stash::rr(c, -21.0, -29.0, 42.0, 58.0, 6.0); c.fill_style("#ffffff"); c.fill(); c.stroke_style(col); c.line_width(3.0); c.stroke();
                c.fill_style(col);
                c.begin_path(); c.move_to(0.0, -15.0); c.line_to(11.0, 0.0); c.line_to(0.0, 15.0); c.line_to(-11.0, 0.0); c.close_path(); c.fill();
                c.begin_path(); c.circle(-13.0, -21.0, 3.0); c.circle(13.0, 21.0, 3.0); c.fill();
                label(c, &p.label, 0.0, 1.0, 12.0, "#ffffff", Some("#111"), 90.0);
                c.restore();
            }
            "wave" => {
                c.save(); c.scale(p.dir, 1.0);
                c.global_alpha(0.35); c.fill_style(col);
                c.begin_path(); c.ellipse(0.0, 0.0, 22.0, 56.0, 0.0, -PI / 2.0, PI / 2.0, false); c.ellipse(-10.0, 0.0, 12.0, 48.0, 0.0, PI / 2.0, -PI / 2.0, true); c.close_path(); c.fill();
                for i in 0..3 {
                    c.global_alpha(0.8 - i as f32 * 0.22); c.stroke_style(if i == 0 { "#ffffff" } else { col }); c.line_width(10.0 - i as f32 * 2.0);
                    c.begin_path(); c.ellipse(-(i as f32) * 12.0, 0.0, 18.0 + (t * 20.0 + i as f32).sin() * 3.0, 54.0, 0.0, -PI / 2.0, PI / 2.0, false); c.stroke();
                }
                c.restore();
                label(c, &p.label, 0.0, -68.0, 13.0, "#ffffff", Some("#111"), 120.0);
            }
            "spirit" => { // peyote spirit coyote: a glowing ghost running low along the floor
                let run = (t * 26.0).sin();
                c.save();
                c.scale(p.dir, 1.0);
                c.fill_style(rad(0.0, 0.0, 4.0, 0.0, 0.0, 90.0).stop(0.0, "rgba(255,214,150,0.55)").stop(1.0, "rgba(255,140,60,0)"));
                c.begin_path(); c.ellipse(0.0, 0.0, 90.0, 50.0, 0.0, 0.0, TAU, false); c.fill();
                for i in 1..=3 {
                    let fi = i as f32;
                    c.global_alpha(0.25 / fi); c.fill_style("#7fffd4");
                    c.begin_path(); c.ellipse(-40.0 - fi * 22.0, -4.0 + (t * 9.0 + fi).sin() * 5.0, 26.0 - fi * 5.0, 12.0 - fi * 2.0, 0.0, 0.0, TAU, false); c.fill();
                }
                c.global_alpha(0.9);
                c.fill_style(lin(-50.0, 0.0, 50.0, 0.0).stop(0.0, "rgba(127,255,212,0.85)").stop(1.0, "rgba(255,179,71,0.95)"));
                c.stroke_style("rgba(255,255,255,0.85)"); c.line_width(2.0);
                c.begin_path();
                c.move_to(-40.0, -6.0); c.quad_to(-72.0, -26.0 + run * 4.0, -78.0, -2.0); c.quad_to(-60.0, -4.0, -40.0, 4.0); c.close_path();
                c.fill(); c.stroke();
                c.begin_path(); c.ellipse(-2.0, -2.0, 44.0, 17.0, -0.05, 0.0, TAU, false); c.fill(); c.stroke();
                c.begin_path();
                c.move_to(30.0, -10.0); c.line_to(42.0, -34.0); c.line_to(48.0, -18.0); c.line_to(56.0, -32.0); c.line_to(60.0, -14.0);
                c.line_to(82.0, -6.0); c.line_to(60.0, 4.0); c.quad_to(40.0, 8.0, 30.0, 4.0); c.close_path();
                c.fill(); c.stroke();
                c.line_width(6.0); c.line_cap("round"); c.stroke_style("rgba(255,200,120,0.95)");
                for (lx, ls) in [(-28.0, 1.0), (-14.0, -1.0), (14.0, 1.0), (28.0, -1.0)] {
                    let sw = run * ls * 14.0;
                    c.begin_path(); c.move_to(lx, 10.0); c.line_to(lx + sw, 30.0); c.stroke();
                }
                c.fill_style("#ffffff"); c.begin_path(); c.circle(56.0, -10.0, 3.0); c.fill();
                c.restore();
            }
            "crate" => {
                c.save();
                c.rotate(t * (if p.kind == "summon" { 1.5 } else { 3.0 }) * p.dir);
                c.fill_style("#9a6a35"); c.fill_rect(-30.0, -30.0, 60.0, 60.0);
                c.stroke_style("#6e4a22"); c.line_width(5.0);
                c.begin_path(); c.move_to(-27.0, -27.0); c.line_to(27.0, 27.0); c.move_to(27.0, -27.0); c.line_to(-27.0, 27.0); c.stroke();
                c.stroke_style("#5a3a18"); c.line_width(4.0); c.stroke_rect(-30.0, -30.0, 60.0, 60.0);
                label(c, &p.label, 0.0, 1.0, 12.0, col, Some("#111"), 64.0);
                c.restore();
            }
            _ => { // orb
                let r = 22.0 + (t * 22.0).sin() * 2.0;
                c.fill_style(rad(0.0, 0.0, 2.0, 0.0, 0.0, r * 1.7).stop(0.0, "#ffffff").stop(0.3, col).stop(1.0, "rgba(0,0,0,0)"));
                c.begin_path(); c.circle(0.0, 0.0, r * 1.7); c.fill();
                c.stroke_style("rgba(255,255,255,0.75)"); c.line_width(2.0);
                c.begin_path(); c.arc(0.0, 0.0, r, t * 8.0, t * 8.0 + 4.0); c.stroke();
                label(c, &p.label, 0.0, 1.0, 13.0, "#ffffff", Some("#111"), 90.0);
            }
        }
    }

    /// vape-trick clouds: rings, a ghost ball and a floor tornado
    fn draw_vape_proj(&self, c: &mut Ctx, p: &Proj) {
        if p.delay > 0.0 && p.t < p.delay { return; }
        let fade = clamp((p.life - p.t) / 0.4, 0.0, 1.0); let tt = self.cb.time;
        c.save(); c.translate(p.x, p.y); c.global_alpha(fade);
        match p.trick {
            "ring" => {
                let r = p.w / 2.0;
                c.line_width(9.0); c.stroke_style("rgba(245,235,255,0.85)");
                c.begin_path(); c.ellipse(0.0, 0.0, r * 0.45, r, 0.0, 0.0, TAU, false); c.stroke();
                c.line_width(3.0); c.stroke_style("rgba(255,43,214,0.6)"); c.stroke();
            }
            "ghost" => {
                for i in 0..7 {
                    let a = i as f32 * 0.9 + tt * 3.0; let r2 = 10.0 + (i % 3) as f32 * 6.0;
                    c.fill_style(if i % 2 == 1 { "rgba(240,228,250,0.75)" } else { "rgba(255,255,255,0.8)" });
                    c.begin_path(); c.circle(a.cos() * 12.0, a.sin() * 10.0, r2 + 8.0); c.fill();
                }
                c.fill_style("rgba(255,43,214,0.35)"); c.begin_path(); c.circle(0.0, 0.0, 18.0); c.fill();
            }
            "tornado" => {
                for i in 0..9 {
                    let fi = i as f32;
                    let (y, w, sw) = (80.0 - fi * 20.0, 14.0 + fi * 5.0, (tt * 14.0 + fi * 0.8).sin() * (6.0 + fi));
                    c.fill_style(rgba(240.0, 228.0, 250.0, 0.45 + 0.04 * fi));
                    c.begin_path(); c.ellipse(sw, y, w, 9.0, 0.0, 0.0, TAU, false); c.fill();
                }
                c.stroke_style("rgba(255,43,214,0.5)"); c.line_width(3.0);
                c.begin_path();
                for i in 0..=20 {
                    let fi = i as f32;
                    let (y, x) = (90.0 - fi * 9.0, (tt * 18.0 + fi * 0.7).sin() * (8.0 + fi * 2.0));
                    if i > 0 { c.line_to(x, y); } else { c.move_to(x, y); }
                }
                c.stroke();
            }
            _ => {}
        }
        c.restore();
    }

    fn draw_proj(&self, c: &mut Ctx, p: &Proj) {
        if p.kind == "vape" { self.draw_vape_proj(c, p); return; }
        c.save();
        c.translate(p.x, p.y);
        if p.kind == "proj" {
            let dir = if p.vx >= 0.0 { 1.0 } else { -1.0 };
            c.global_alpha(0.22); c.fill_style(p.color);
            for i in 1..=3 {
                let fi = i as f32;
                c.begin_path(); c.ellipse(-dir * fi * 18.0, 0.0, p.w * 0.35 / fi + 4.0, p.h * 0.3 / fi + 3.0, 0.0, 0.0, TAU, false); c.fill();
            }
            c.global_alpha(1.0);
        }
        self.draw_shape(c, p);
        c.restore();
    }

    fn draw_summon_mark(&self, c: &mut Ctx, p: &Proj) {
        let fl = self.floor_y;
        let prog = clamp((p.y - (fl - 820.0)) / 820.0, 0.0, 1.0);
        c.save();
        c.global_alpha(0.3 + 0.25 * (self.cb.time * 30.0).sin());
        c.fill_style(p.color);
        c.begin_path(); c.ellipse(p.x, fl + 2.0, 30.0 + 30.0 * prog, 8.0 + 4.0 * prog, 0.0, 0.0, TAU, false); c.fill();
        c.global_alpha(0.9);
        label(c, "!", p.x, fl - 22.0, 22.0, p.color, Some("#111"), 0.0);
        c.restore();
    }

    // ---------------------------------------------------------------- FX art
    fn draw_fx(&self, c: &mut Ctx, x: &Fx) {
        let p = x.t / x.life;
        match &x.k {
            FxK::Spark { block, color, big, rays } => {
                c.save(); c.translate(x.x, x.y);
                c.global_alpha(clamp(1.0 - p, 0.0, 1.0));
                if *block {
                    c.stroke_style(*color); c.line_width(5.0 * (1.0 - p) + 1.0);
                    c.begin_path(); c.circle(0.0, 0.0, (if *big { 26.0 } else { 16.0 }) + 44.0 * p); c.stroke();
                    c.fill_style("#ffffff"); c.begin_path(); c.circle(0.0, 0.0, 8.0 * (1.0 - p)); c.fill();
                } else {
                    let r = (if *big { 78.0 } else { 46.0 }) * (0.35 + 0.9 * (p * 2.2).min(1.0));
                    c.stroke_style(*color); c.line_width(if *big { 5.0 } else { 3.0 }); c.line_cap("round");
                    for &a in rays {
                        let (r0, r1) = (r * 0.45, r * (1.1 + 0.3 * (a * 5.0).sin()));
                        c.begin_path(); c.move_to(a.cos() * r0, a.sin() * r0); c.line_to(a.cos() * r1, a.sin() * r1); c.stroke();
                    }
                    star_path(c, 0.0, 0.0, r * 0.62, r * 0.62, if *big { 10 } else { 8 }, 0.45, rays.first().copied().unwrap_or(0.0));
                    c.fill_style(*color); c.fill();
                    star_path(c, 0.0, 0.0, r * 0.32, r * 0.32, 8, 0.5, 0.3);
                    c.fill_style("#ffffff"); c.fill();
                }
                c.restore();
            }
            FxK::Star { color, k, rot } => {
                let e = 1.0 - (1.0 - p).powi(3); let r = (60.0 + 150.0 * e) * k; let a = 1.0 - p;
                c.save(); c.translate(x.x, x.y); c.rotate(*rot);
                c.global_alpha(a);
                for i in 0..8 {
                    let ang = i as f32 * PI / 4.0;
                    let l = if i % 2 == 1 { r * 0.55 } else { r * 1.25 };
                    let w = (if i % 2 == 1 { 6.0 } else { 11.0 }) * (1.0 - p * 0.7) * k;
                    c.fill_style(if i % 2 == 1 { *color } else { css("#ffffff") });
                    c.begin_path();
                    c.move_to(ang.cos() * l, ang.sin() * l);
                    c.line_to((ang + PI / 2.0).cos() * w, (ang + PI / 2.0).sin() * w);
                    c.line_to((ang - PI / 2.0).cos() * w, (ang - PI / 2.0).sin() * w);
                    c.close_path(); c.fill();
                }
                c.global_alpha(a * 0.8); c.stroke_style(*color); c.line_width(4.0 * (1.0 - p));
                c.begin_path(); c.circle(0.0, 0.0, r * 0.8); c.stroke();
                c.restore();
            }
            FxK::Lines { color, seed } => {
                let a = 1.0 - p;
                c.save(); c.translate(x.x, x.y); c.line_cap("round");
                for i in 0..18 {
                    let ang = i as f32 / 18.0 * TAU + seed;
                    let r0 = 40.0 + 160.0 * p + ((i * 37) % 30) as f32; let r1 = r0 + 60.0 + ((i * 53) % 70) as f32;
                    c.global_alpha(a * if i % 3 != 0 { 0.55 } else { 0.9 });
                    c.stroke_style(if i % 3 != 0 { *color } else { css("#ffffff") }); c.line_width(if i % 3 != 0 { 3.0 } else { 5.0 });
                    c.begin_path(); c.move_to(ang.cos() * r0, ang.sin() * r0); c.line_to(ang.cos() * r1, ang.sin() * r1); c.stroke();
                }
                c.restore();
            }
            FxK::Burst { text, color, scale, rot } => {
                let s = if p < 0.1 { (p / 0.1) * 1.25 } else if p < 0.2 { 1.25 - ((p - 0.1) / 0.1) * 0.25 } else { 1.0 };
                let a = if p > 0.75 { 1.0 - (p - 0.75) / 0.25 } else { 1.0 };
                let size = (28.0 * scale).round();
                c.save();
                fd(c, size);
                let tw = c.measure(text);
                let (rx, ry) = (tw / 2.0 + size * 0.9, size * 1.15);
                let bx = clamp(x.x, self.cam.x + rx + 10.0, (self.cam.x + self.w - rx - 10.0).max(self.cam.x + rx + 10.0));
                c.global_alpha(clamp(a, 0.0, 1.0));
                c.translate(bx, x.y); c.rotate(*rot); c.scale(s.max(0.01), s.max(0.01));
                star_path(c, 5.0, 6.0, rx, ry, 18, 0.78, 0.0); c.fill_style("rgba(0,0,0,0.55)"); c.fill();
                star_path(c, 0.0, 0.0, rx, ry, 18, 0.78, 0.0); c.fill_style(*color); c.fill();
                c.line_width(4.0); c.stroke_style("#111"); c.stroke();
                star_path(c, 0.0, 0.0, rx * 0.86, ry * 0.8, 18, 0.85, 0.17); c.fill_style("rgba(255,255,255,0.22)"); c.fill();
                label(c, text, 0.0, 1.0, size, "#ffffff", Some("#111"), 0.0);
                c.restore();
            }
            FxK::Pop { text, color, rot } => {
                let sc = if p < 0.15 { 0.5 + (p / 0.15) * 0.7 } else { 1.2 - (p - 0.15) * 0.3 };
                c.save();
                c.global_alpha(clamp(if p > 0.7 { 1.0 - (p - 0.7) / 0.3 } else { 1.0 }, 0.0, 1.0));
                c.translate(x.x, x.y); c.rotate(*rot); c.scale(sc, sc);
                label(c, text, 0.0, 0.0, 24.0, *color, Some("#111"), 0.0);
                c.restore();
            }
            FxK::Ring { color, r } => {
                let rr = 20.0 + r * p;
                c.save();
                c.global_alpha(clamp(1.0 - p, 0.0, 1.0));
                c.stroke_style(*color); c.line_width(8.0 * (1.0 - p) + 2.0);
                c.begin_path(); c.ellipse(x.x, x.y, rr, rr * 0.16, 0.0, 0.0, TAU, false); c.stroke();
                c.restore();
            }
            FxK::Dust { r, .. } => {
                c.fill_style(rgba(205.0, 210.0, 214.0, 0.5 * (1.0 - p)));
                c.begin_path(); c.circle(x.x, x.y, r * (1.0 + p)); c.fill();
            }
            FxK::Ghost { .. } => self.draw_ghost(c, x),
        }
    }

    /// IMPACT FRAME: invert the world for a few frames with focus lines rushing at the hit
    fn draw_impact(&self, c: &mut Ctx) {
        if self.cb.imp_until <= self.t { return; }
        let (cx, w, h) = (self.cam.x, self.w, self.h);
        c.save();
        c.comp("difference"); c.fill_style("#ffffff");
        c.fill_rect(cx - 50.0, -200.0, w + 100.0, h + 400.0);
        c.comp("source-over"); c.fill_style("#000000");
        let r = (w * w + h * h).sqrt();
        for i in 0..30 {
            let ang = i as f32 / 30.0 * TAU + self.cb.imp_seed;
            let wd = 0.018 + ((i * 29) % 7) as f32 * 0.004; let r0 = 150.0 + ((i * 41) % 90) as f32;
            let (ix, iy) = (self.cb.imp_x, self.cb.imp_y);
            c.begin_path();
            c.move_to(ix + ang.cos() * r0, iy + ang.sin() * r0);
            c.line_to(ix + (ang - wd).cos() * r, iy + (ang - wd).sin() * r);
            c.line_to(ix + (ang + wd).cos() * r, iy + (ang + wd).sin() * r);
            c.close_path(); c.fill();
        }
        c.restore();
    }

    /// drug buff FX drawn under the fighter
    fn draw_buff_fx(&self, c: &mut Ctx, f: &Fighter) {
        let (t, k) = (self.cb.time, f.sz);
        // acid: rainbow afterimages
        if f.trail.len() > 3 {
            let mut i = 0;
            while i + 2 < f.trail.len() {
                let tr = f.trail[i];
                let hue = ((t * 240.0) + i as f32 * 40.0) % 360.0;
                draw_fighter(c, f.def, tr.pose, tr.pt, self.t, tr.x, tr.y, tr.sz, tr.facing,
                    &DrawOpts { alpha: 0.12 + i as f32 * 0.012, flash: 0.5, tint: tint_of(hue, 0.8), ..Default::default() });
                i += 3;
            }
        }
        // shrooms: drifting purple spores and a breathing glow
        if has_buff(f, "shrooms") {
            c.save();
            let r = 95.0 * k + (t * 3.0).sin() * 10.0;
            c.fill_style(rad(f.x, f.y - 115.0 * k, 10.0, f.x, f.y - 115.0 * k, r * 1.4).stop(0.0, "rgba(197,139,255,0.22)").stop(1.0, "rgba(197,139,255,0)"));
            c.begin_path(); c.circle(f.x, f.y - 115.0 * k, r * 1.4); c.fill();
            for i in 0..7 {
                let fi = i as f32;
                let a = t * (0.6 + fi * 0.13) + fi * 2.1;
                c.global_alpha(0.55 + 0.35 * (t * 4.0 + fi).sin());
                c.fill_style(if i % 2 == 1 { "#c58bff" } else { "#7fffd4" });
                c.begin_path(); c.circle(f.x + a.cos() * 70.0 * k, f.y - 120.0 * k + (a * 1.3).sin() * 100.0 * k, 4.0 + (i % 3) as f32); c.fill();
            }
            c.restore();
        }
        // Snoop's Fattiest Fatty: green power ring at the feet
        if has_buff(f, "fatty") {
            c.save();
            c.global_alpha(0.5 + 0.3 * (t * 8.0).sin());
            c.stroke_style("#39ff6a"); c.line_width(4.0);
            c.begin_path(); c.ellipse(f.x, self.floor_y + 3.0, 80.0 * k, 15.0 * k, 0.0, 0.0, TAU, false); c.stroke();
            c.restore();
        }
        // adderall: a tight orange focus ring
        if has_buff(f, "adderall") {
            c.save();
            c.global_alpha(0.35); c.stroke_style("#ff8c1a"); c.line_width(2.0); c.set_line_dash(&[10.0, 8.0]);
            c.line_dash_offset(-t * 40.0);
            c.begin_path(); c.ellipse(f.x, self.floor_y + 3.0, 58.0 * k, 10.0 * k, 0.0, 0.0, TAU, false); c.stroke();
            c.restore();
        }
    }

    /// HAYMAKER wind-up glow at the fist
    fn draw_charge(&self, c: &mut Ctx, f: &Fighter) {
        if f.state != "charge" { return; }
        let (cc, k) = (clamp(f.charge_t / CHARGE_MAX, 0.0, 1.0), f.sz);
        let (hx, hy) = (f.x + f.facing * 30.0 * k, f.y - 170.0 * k);
        let r = (18.0 + 40.0 * cc) * (1.0 + (self.cb.time * 40.0).sin() * 0.06);
        c.save();
        c.global_alpha(0.85);
        c.fill_style(rad(hx, hy, 2.0, hx, hy, r).stop(0.0, "#ffffff").stop(0.35, if cc >= 1.0 { "#ff5a5a" } else { "#ffb347" }).stop(1.0, "rgba(0,0,0,0)"));
        c.begin_path(); c.circle(hx, hy, r); c.fill();
        c.restore();
    }

    /// Both fighters, just their bodies: the layer the 3D stage lights.
    pub fn draw_bodies(&mut self, c: &mut Ctx) { for i in if self.cb.super_owner == Some(1) { [0, 1] } else { [1, 0] } { self.draw_body(c, i); } }
    fn draw_behind(&self, c: &mut Ctx, fi: usize) { let f = &self.fs[fi]; self.draw_power_aura(c, f); self.draw_aura(c, fi); self.draw_speed_lines(c, f); self.draw_buff_fx(c, f); }
    fn draw_over(&self, c: &mut Ctx, fi: usize) { let f = &self.fs[fi]; self.draw_slash(c, fi); self.draw_charge(c, f); self.draw_armor(c, f); self.draw_shield(c, f); }
    fn draw_body(&mut self, c: &mut Ctx, fi: usize) {
        let mut rig = std::mem::take(&mut self.rigs[fi]);
        self.draw_with_rig(c, fi, &mut rig);
        self.rigs[fi] = rig;
    }
    fn draw_with_rig(&self, c: &mut Ctx, fi: usize, rig: &mut crate::anim::Rig) {
        let f = &self.fs[fi];
        let (pn, pt) = f.pose(if self.fight_phase == "intro" { Some(self.phase_t) } else { None });
        let mut o = DrawOpts {
            flash: clamp(f.flash_t / 0.14, 0.0, 1.0) * 0.55,
            alpha: clamp(f.alpha, 0.0, 1.0) * if has_buff(f, "shrooms") { 0.82 + 0.12 * (self.cb.time * 5.0).sin() } else { 1.0 },
            green: if f.state == "greenout" { 1.0 } else { clamp((f.high - 50.0) / 50.0, 0.0, 1.0) * 0.22 },
            item: f.stash_item,
            trick: if f.state == "stash" { f.trick } else { None },
            shadow: false,
            tint: [0.0; 4],
        };
        // finisher transforms: squash, melt, inflate, sink...
        if let Some(x) = f.fx { o.alpha *= clamp(x.alpha, 0.0, 1.0); o.tint = x.tint; }
        if o.alpha > 0.02 {
            c.save();
            if let Some(x) = f.fx {
                if let Some(cy) = x.clip_y { c.begin_path(); c.rect(f.x - 600.0, -2000.0, 1200.0, 2000.0 + cy); c.clip(); }
                c.translate(f.x + x.dx, f.y + x.dy);
                if x.rot != 0.0 { c.rotate(x.rot); }
                c.scale(x.sx, x.sy);
                c.translate(-f.x, -f.y);
            }
            // freeze frames hold the pose while the one who was hit rattles
            let frozen = self.hitstop > 0.0 || self.paused;
            let dt = if frozen { 0.0 } else { self.dt.min(0.05) * self.slowmo };
            let rattle = if self.hitstop > 0.0 && !self.paused && matches!(f.state, "hit" | "launched" | "ko" | "blockstun") {
                (if (self.t * 60.0) as i32 % 2 == 0 { 1.0 } else { -1.0 }) * (2.0 + 26.0 * self.hitstop).min(6.0) } else { 0.0 };
            let look = self.fs.get(1 - fi).map(|o| { // glance up or down at an airborne opponent
                let (dx, dy) = (((o.x - f.x) * f.facing).max(60.0), (o.y - f.y) * 0.8); clamp((dy / dx).atan() * 0.55, -0.42, 0.3) }).unwrap_or(0.0);
            draw_rigged(c, f.def, rig, pn, pt, f.act_id, dt, self.t, f.x + rattle, f.y, f.sz, f.facing, look, &o);
            c.restore();
        }
    }

    fn draw_debug(&self, c: &mut Ctx) {
        for fi in 0..2 {
            let f = &self.fs[fi];
            let hb = f.hurtbox();
            c.stroke_style("rgba(57,255,106,0.9)"); c.line_width(2.0); c.stroke_rect(hb.x, hb.y, hb.w, hb.h);
            if let Some(h) = self.get_hit(fi) { c.fill_style("rgba(255,40,60,0.35)"); c.fill_rect(h.bx.x, h.bx.y, h.bx.w, h.bx.h); }
            c.fill_style("#fff"); fb(c, 12.0, false); c.text_align("center");
            let mode = f.ai.as_ref().map(|a| format!(" [{}]", a.mode)).unwrap_or_default();
            c.fill_text(&format!("{} {:.2}{}", f.state, f.state_t, mode), f.x, f.y + 20.0);
        }
        for p in &self.cb.projs { let r = p.rect(); c.stroke_style("rgba(255,40,60,0.9)"); c.stroke_rect(r.x, r.y, r.w, r.h); }
    }

    /// air combo backdrop: once a juggle reaches 3+ hits with the victim airborne, the stage dims and focus lines close in
    fn draw_air_focus(&mut self, c: &mut Ctx, ai: usize) {
        let vi = 1 - ai;
        let on = self.fs[ai].combo >= 3 && !self.fs[vi].on_ground && is_victim(self.fs[vi].state) && self.fs[vi].hp > 0.0;
        let a = &mut self.fs[ai];
        a.af_k = clamp(a.af_k + if on { 0.12 } else { -0.06 }, 0.0, 1.0);
        let k = a.af_k; if k <= 0.01 { return; }
        let v = &self.fs[vi];
        let (cx, cy, t) = (v.x, v.y - 120.0, self.cb.time);
        c.save();
        c.fill_style(rgba(6.0, 4.0, 14.0, 0.45 * k));
        c.fill_rect(self.cam.x - 400.0, -400.0, 2100.0, 1600.0);
        c.fill_style(rgba(255.0, 255.0, 255.0, 0.22 * k));
        for i in 0..48 {
            let fi = i as f32;
            let a = fi / 48.0 * TAU + (fi * 7.3).sin() * 0.05 + t * 0.2;
            let r0 = 180.0 + ((fi * 53.0 + t * 900.0) % 160.0); let w = 0.012 + (i % 3) as f32 * 0.006;
            c.begin_path();
            c.move_to(cx + a.cos() * r0, cy + a.sin() * r0);
            c.line_to(cx + (a - w).cos() * 1500.0, cy + (a - w).sin() * 1500.0);
            c.line_to(cx + (a + w).cos() * 1500.0, cy + (a + w).sin() * 1500.0);
            c.fill();
        }
        c.restore();
    }

    /// world layer (inside the camera transform)
    /// `lit`: the fighters already drawn and lit by the 3D stage, as a full-screen picture.
    pub fn combat_draw_world(&mut self, c: &mut Ctx, lit: Option<Img>) {
        if self.fs.len() < 2 { return; }
        c.save();
        // super dimming (behind fighters, over the stage)
        if self.cb.dim > 0.01 {
            c.fill_style(rgba(4.0, 5.0, 10.0, 0.62 * self.cb.dim));
            c.fill_rect(self.cam.x - 1000.0, -1000.0, self.w + 2000.0, self.h + 2000.0);
        }
        for p in &self.cb.projs { if p.kind == "summon" { self.draw_summon_mark(c, p); } }
        for x in &self.cb.fx { if matches!(x.k, FxK::Ring { .. } | FxK::Dust { .. }) { self.draw_fx(c, x); } }
        self.draw_air_focus(c, 0); self.draw_air_focus(c, 1);
        let k = if lit.is_some() { 0.24 } else { 0.42 }; // the 3D stage already casts real shadows
        self.draw_shadow(c, &self.fs[1], k); self.draw_shadow(c, &self.fs[0], k);
        for x in &self.cb.fx { if matches!(x.k, FxK::Ghost { .. }) { self.draw_fx(c, x); } }
        let order = if self.cb.super_owner == Some(1) { [0, 1] } else { [1, 0] };
        if let Some(img) = lit {
            for i in order { self.draw_behind(c, i); }
            c.save(); c.reset_transform(); c.draw_image_wh(img, 0.0, 0.0, self.w, self.h); c.restore();
            for i in order { self.draw_over(c, i); }
        } else { for i in order { self.draw_behind(c, i); self.draw_body(c, i); self.draw_over(c, i); } }
        self.draw_beam(c, &self.fs[1]); self.draw_beam(c, &self.fs[0]);
        for p in &self.cb.projs { self.draw_proj(c, p); }
        for x in &self.cb.fx { if matches!(x.k, FxK::Spark { .. } | FxK::Star { .. } | FxK::Lines { .. }) { self.draw_fx(c, x); } }
        for x in &self.cb.fx { if matches!(x.k, FxK::Pop { .. }) { self.draw_fx(c, x); } }
        for x in &self.cb.fx { if matches!(x.k, FxK::Burst { .. }) { self.draw_fx(c, x); } }
        if lit.is_none() { self.draw_impact(c); }
        if self.cb.debug { self.draw_debug(c); }
        c.restore();
    }

    /// screen-space layer (over the stage front, under the HUD): super cut-in, combo callouts, edge flash
    pub fn combat_draw_screen(&mut self, c: &mut Ctx) {
        let (w, h) = (self.w, self.h);
        let dt = self.dt.min(0.05);
        if self.cb.edge_t > 0.0 {
            self.cb.edge_t -= dt;
            let a = clamp(self.cb.edge_t / 0.35, 0.0, 1.0);
            let col = self.cb.edge_col.unwrap_or(Color::white());
            c.save(); c.global_alpha(0.55 * a); c.line_width(26.0 * a + 4.0); c.stroke_style(col); c.stroke_rect(0.0, 0.0, w, h); c.restore();
            if self.cb.edge_t <= 0.0 { self.cb.edge_col = None; }
        }
        if let Some(mut ci) = self.cb.cutin.take() {
            ci.t += dt;
            let (t, d) = (ci.t, 0.8);
            if t <= d {
                let side_p = self.fs.get(ci.f).map(|f| f.side == 'p').unwrap_or(true);
                let in_a = (t / 0.12).min(1.0); let out_a = ((d - t) / 0.14).min(1.0); let sl = (1.0 - in_a) * w;
                c.save();
                c.global_alpha(out_a);
                c.translate(if side_p { -sl } else { sl }, 0.0);
                c.begin_path(); c.move_to(0.0, 210.0); c.line_to(w, 150.0); c.line_to(w, 390.0); c.line_to(0.0, 450.0); c.close_path();
                c.fill_style("#0a0b12"); c.fill();
                c.save(); c.clip();
                c.global_alpha(0.55 * out_a); c.fill_style(lin(0.0, 150.0, 0.0, 450.0).stop(0.0, ci.color).stop(1.0, "#000")); c.fill_rect(0.0, 150.0, w, 300.0);
                c.global_alpha(0.5 * out_a); c.fill_style("#fff");
                for i in 0..26 {
                    let y = 160.0 + ((i * 37) % 280) as f32;
                    let span = w + 400.0;
                    let x = ((i as f32 * 211.0 + t * 3200.0 * if side_p { 1.0 } else { -1.0 }) % span + span) % span - 200.0;
                    c.fill_rect(x, y, 160.0 + (i % 4) as f32 * 60.0, 3.0);
                }
                c.global_alpha(out_a);
                if let Some(f) = self.fs.get(ci.f) { // a big close-up of the fighter's upper body
                    let px = if side_p { 330.0 } else { w - 330.0 };
                    draw_fighter(c, f.def, "super", 0.5, self.t, px, 760.0, 2.3, if side_p { 1.0 } else { -1.0 }, &DrawOpts::default());
                }
                c.restore();
                c.stroke_style(ci.color); c.line_width(6.0);
                c.begin_path(); c.move_to(0.0, 210.0); c.line_to(w, 150.0); c.stroke(); c.begin_path(); c.move_to(0.0, 450.0); c.line_to(w, 390.0); c.stroke();
                let tx = if side_p { w - 380.0 } else { 380.0 }; let s = 1.0 + (0.25 - t).max(0.0) * 2.0;
                c.translate(tx, 310.0); c.rotate(-0.05); c.scale(s, s);
                fd(c, 58.0);
                let nw = c.measure(&ci.name); if nw > 680.0 { fd(c, (58.0 * 680.0 / nw).floor()); }
                c.text_align("center"); c.text_baseline("middle");
                c.line_width(10.0); c.stroke_style("#000"); c.stroke_text(&ci.name, 0.0, 0.0);
                c.fill_style(ci.color); c.fill_text(&ci.name, 0.0, 0.0);
                fb(c, 15.0, true); c.fill_style("#fff");
                let nm = self.fs.get(ci.f).map(|f| f.def.name.to_uppercase()).unwrap_or_default();
                c.fill_text(&format!("{nm} — SUPER"), 0.0, 46.0);
                c.restore();
                self.cb.cutin = Some(ci);
            }
        }
        if let Some(mut ms) = self.cb.milestone.take() {
            ms.t += dt;
            if ms.t <= 1.1 {
                let pop = if ms.t < 0.12 { 1.8 - ms.t / 0.12 * 0.8 } else { 1.0 }; let a = ((1.1 - ms.t) / 0.3).min(1.0);
                let x = if ms.side == 'p' { 250.0 } else { w - 250.0 };
                c.save(); c.global_alpha(a); c.translate(x, 250.0); c.rotate(if ms.side == 'p' { -0.12 } else { 0.12 }); c.scale(pop, pop);
                fd(c, 56.0); c.text_align("center"); c.text_baseline("middle");
                c.line_width(12.0); c.stroke_style("#000"); c.stroke_text(ms.word, 0.0, 0.0);
                c.fill_style(lin(0.0, -30.0, 0.0, 30.0).stop(0.0, "#fff6a8").stop(1.0, if ms.n >= 15 { "#ff2bd6" } else { "#ff8a2a" }));
                c.fill_text(ms.word, 0.0, 0.0);
                fd(c, 22.0); c.line_width(6.0);
                let hits = format!("{} HITS", ms.n);
                c.stroke_text(&hits, 0.0, 44.0); c.fill_style("#fff"); c.fill_text(&hits, 0.0, 44.0);
                c.restore();
                self.cb.milestone = Some(ms);
            }
        }
    }
}
