// HIGH OFFICE — UI: menus, ladder, versus, results, fight HUD, announcements, pause. Port of js/ui.js.
// Glow text, neon logo and portraits are rendered once into off-screen images and cached.
use std::collections::HashMap;
use std::f32::consts::PI;

use femtovg::Color;

use crate::audio::sfx as play;
use crate::fighter::Fighter;
use crate::game::{Game, DIFFS};
use crate::gfx::*;
use crate::input::A;
use crate::roster::{self, draw_fighter, draw_portrait, Def, DrawOpts};
use crate::stage::{map_name, MAP_ORDER};
use crate::stash;

const W: f32 = 1280.0;
const H: f32 = 720.0;
const NIGHT: &str = "#0d0f14";
const C3: &str = "#555a63";
const YELLOW: &str = "#f5c400";
const GREEN: &str = "#39ff6a";
const MAGENTA: &str = "#ff2bd6";
const ORANGE: &str = "#ffb347";
const BLUE: &str = "#1f6feb";
const RED: &str = "#ff3b5c";
const GOLD: &str = "#ffd34d";

// ---------------------------------------------------------------- small utils
fn fd(px: f32) -> String { format!("{}px Bungee", px.round()) }
fn fb(px: f32, wt: u32) -> String { format!("{} {}px Arial", wt, px.round()) }
fn fbi(px: f32) -> String { format!("italic 400 {}px Arial", px.round()) }
fn ease_out_cubic(t: f32) -> f32 { 1.0 - (1.0 - t).powi(3) }
fn ease_in_out(t: f32) -> f32 { if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 } }
fn ease_out_back(t: f32) -> f32 { let c1 = 1.70158; let c3 = c1 + 1.0; 1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2) }
fn mix(a: &str, b: &str, t: f32) -> Color {
    let (x, y) = (css(a), css(b));
    Color::rgbf(lerp(x.r, y.r, t), lerp(x.g, y.g, t), lerp(x.b, y.b, t))
}
fn rgba_h(hex: &str, a: f32) -> Color { with_alpha(css(hex), a) }
fn flag_cols(def: Option<&Def>) -> Vec<&'static str> {
    match def { Some(d) if !d.flag.is_empty() => d.flag.clone(), _ => vec!["#3b3f47", C3] }
}
fn short_name(def: Option<&Def>) -> String { def.map(|d| if d.short.is_empty() { d.name } else { d.short }.to_uppercase()).unwrap_or_else(|| "???".into()) }
fn player_def() -> &'static Def { &roster::roster().player }

// ---------------------------------------------------------------- drawing primitives
fn rr(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    c.begin_path(); c.move_to(x + r, y);
    c.arc_to(x + w, y, x + w, y + h, r); c.arc_to(x + w, y + h, x, y + h, r);
    c.arc_to(x, y + h, x, y, r); c.arc_to(x, y, x + w, y, r); c.close_path();
}
fn slant(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, sk: f32) {
    c.begin_path(); c.move_to(x + sk, y); c.line_to(x + w, y); c.line_to(x + w - sk, y + h); c.line_to(x, y + h); c.close_path();
}
struct PanelO { skew: f32, top: &'static str, bottom: &'static str, accent: Vec<&'static str>, stroke: &'static str, lw: f32 }
impl Default for PanelO {
    fn default() -> Self { PanelO { skew: 14.0, top: "rgba(38,42,50,0.93)", bottom: "rgba(14,16,22,0.93)", accent: vec![], stroke: "rgba(255,255,255,0.14)", lw: 2.0 } }
}
fn panel(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, o: PanelO) {
    let sk = o.skew;
    slant(c, x, y, w, h, sk); c.fill_style(lin(0.0, y, 0.0, y + h).stop(0.0, o.top).stop(1.0, o.bottom)); c.fill();
    if !o.accent.is_empty() {
        c.save(); slant(c, x, y, w, h, sk); c.clip();
        let seg = w / o.accent.len() as f32;
        for (i, col) in o.accent.iter().enumerate() { c.fill_style(*col); c.fill_rect(x + i as f32 * seg, y, seg + 1.0, 5.0); }
        c.restore();
    }
    c.line_width(o.lw); c.stroke_style(o.stroke);
    slant(c, x, y, w, h, sk); c.stroke();
}
fn txt<S: IntoStyle>(c: &mut Ctx, s: &str, x: f32, y: f32, font: &str, fill: S, align: &str, stroke: Option<&str>, lw: f32) {
    c.font(font); c.text_align(align); c.text_baseline("middle");
    if let Some(st) = stroke { c.line_join("round"); c.line_width(lw); c.stroke_style(st); c.stroke_text(s, x, y); }
    c.fill_style(fill); c.fill_text(s, x, y);
}
fn fit_size(c: &mut Ctx, s: &str, max_w: f32, size: f32, min: f32, f: &dyn Fn(f32) -> String) -> f32 {
    let mut z = size; c.font(&f(z));
    while z > min && c.measure(s) > max_w { z -= 1.0; c.font(&f(z)); }
    z
}
fn fd_fn(z: f32) -> String { fd(z) }
fn fb6(z: f32) -> String { fb(z, 600) }
fn wrap(c: &Ctx, s: &str, max_w: f32) -> Vec<String> {
    let mut lines = vec![]; let mut cur = String::new();
    for w in s.split_whitespace() {
        let t = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if !cur.is_empty() && c.measure(&t) > max_w { lines.push(std::mem::replace(&mut cur, w.to_string())); } else { cur = t; }
    }
    if !cur.is_empty() { lines.push(cur); }
    lines
}
fn draw_flag(c: &mut Ctx, cols: &[&str], x: f32, y: f32, w: f32, h: f32, vertical: bool) {
    let n = cols.len().max(1) as f32;
    for (i, col) in cols.iter().enumerate() {
        c.fill_style(*col);
        if vertical { c.fill_rect(x + i as f32 * w / n, y, w / n + 0.5, h); } else { c.fill_rect(x, y + i as f32 * h / n, w, h / n + 0.5); }
    }
    c.stroke_style("rgba(0,0,0,0.5)"); c.line_width(1.0); c.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0);
}
fn shadow_ellipse(c: &mut Ctx, x: f32, y: f32, rx: f32, ry: f32, a: f32) {
    c.save(); c.fill_style(rgba(0.0, 0.0, 0.0, a)); c.begin_path(); c.ellipse(x, y, rx, ry, 0.0, 0.0, TAU, false); c.fill(); c.restore();
}
fn rays(c: &mut Ctx, x: f32, y: f32, r: f32, n: usize, rot: f32, col: &str, a: f32) {
    c.save(); c.translate(x, y); c.rotate(rot); c.mul_alpha(a);
    c.fill_style(rad(0.0, 0.0, 10.0, 0.0, 0.0, r).stop(0.0, rgba_h(col, 0.9)).stop(1.0, rgba_h(col, 0.0)));
    for i in 0..n {
        let a0 = i as f32 * TAU / n as f32; let a1 = a0 + TAU / n as f32 * 0.5;
        c.begin_path(); c.move_to(0.0, 0.0); c.line_to(a0.cos() * r, a0.sin() * r); c.line_to(a1.cos() * r, a1.sin() * r); c.close_path(); c.fill();
    }
    c.restore();
}
fn crown(c: &mut Ctx, x: f32, y: f32, s: f32) {
    c.save(); c.translate(x, y); c.scale(s, s);
    c.shadow_color(GOLD); c.shadow_blur(16.0);
    c.begin_path(); c.move_to(-30.0, 14.0); c.line_to(-34.0, -14.0); c.line_to(-16.0, 0.0); c.line_to(0.0, -22.0); c.line_to(16.0, 0.0);
    c.line_to(34.0, -14.0); c.line_to(30.0, 14.0); c.close_path();
    c.fill_style(lin(0.0, -22.0, 0.0, 14.0).stop(0.0, "#fff1a8").stop(1.0, "#d99a00")); c.fill(); c.shadow_blur(0.0);
    c.stroke_style("#7a5200"); c.line_width(2.0); c.stroke();
    c.fill_style(GREEN); c.begin_path(); c.circle(0.0, 4.0, 4.0); c.fill();
    c.fill_style(MAGENTA); c.begin_path(); c.circle(-18.0, 6.0, 3.0); c.fill(); c.begin_path(); c.circle(18.0, 6.0, 3.0); c.fill();
    c.restore();
}
fn fighter(c: &mut Ctx, def: Option<&Def>, pose: &str, x: f32, y: f32, scale: f32, facing: f32, o: DrawOpts, t: f32, time: f32) {
    let Some(d) = def else { return };
    c.save(); draw_fighter(c, d, pose, t, time, x, y, scale, facing, &o); c.restore();
}
fn item_icon(c: &mut Ctx, id: &str, x: f32, y: f32, size: f32, time: f32) { c.save(); stash::draw_item(c, id, x, y, size, time); c.restore(); }
fn keycap(c: &mut Ctx, label: &str, x: f32, y: f32, size: f32) -> f32 {
    c.font(&fd((size * 0.46).round()));
    let w = size.max(c.measure(label) + 16.0);
    c.fill_style("#5c616b"); rr(c, x, y - size / 2.0 + 3.0, w, size, 6.0); c.fill();
    c.fill_style(lin(0.0, y - size / 2.0, 0.0, y + size / 2.0).stop(0.0, "#f2f4f7").stop(1.0, "#b6bcc6"));
    rr(c, x, y - size / 2.0, w, size - 2.0, 6.0); c.fill();
    txt(c, label, x + w / 2.0, y - 1.0, &fd((size * 0.46).round()), "#15171d", "center", None, 0.0);
    w
}
fn key_row(c: &mut Ctx, tokens: &[&str], x: f32, y: f32, size: f32) -> f32 {
    let mut cx = x;
    for tk in tokens {
        if *tk == "/" || *tk == "+" || *tk == "or" {
            txt(c, tk, cx + 4.0, y, &fb(13.0, 600), "#9aa0aa", "left", None, 0.0);
            c.font(&fb(13.0, 600)); cx += c.measure(tk) + 10.0;
        } else if !tk.is_empty() { cx += keycap(c, tk, cx, y, size) + 6.0; }
    }
    cx - x
}
fn arrow_cap(c: &mut Ctx, x: f32, y: f32, s: f32, lit: bool, label: &str) {
    c.save();
    if lit { c.shadow_color(GREEN); c.shadow_blur(22.0); }
    c.fill_style(if lit { GREEN } else { "rgba(20,22,28,0.9)" });
    rr(c, x - s / 2.0, y - s / 2.0, s, s, 12.0); c.fill();
    c.shadow_blur(0.0);
    c.line_width(3.0); c.stroke_style(if lit { "#eaffef" } else { "rgba(255,255,255,0.5)" }); c.stroke();
    let fg = if lit { NIGHT } else { "#ffffff" };
    if label == "down" {
        c.fill_style(fg); c.begin_path();
        c.move_to(x - 8.0, y - s * 0.28); c.line_to(x + 8.0, y - s * 0.28); c.line_to(x + 8.0, y); c.line_to(x + 18.0, y);
        c.line_to(x, y + s * 0.3); c.line_to(x - 18.0, y); c.line_to(x - 8.0, y); c.close_path(); c.fill();
    } else { txt(c, label, x, y + 2.0, &fd((s * 0.5).round()), fg, "center", None, 0.0); }
    c.restore();
}
struct BubbleO<'a> { size: f32, alpha: f32, who: &'a str, accent: Option<&'a str>, tail: Option<(f32, f32)> }
impl Default for BubbleO<'_> { fn default() -> Self { BubbleO { size: 17.0, alpha: 1.0, who: "", accent: None, tail: None } } }
fn bubble(c: &mut Ctx, x: f32, y: f32, w: f32, text: &str, o: BubbleO) -> f32 {
    if text.is_empty() || o.alpha <= 0.0 { return 0.0; }
    let fsz = o.size;
    c.save();
    c.font(&fbi(fsz));
    let lines: Vec<String> = wrap(c, &format!("“{text}”"), w - 32.0).into_iter().take(4).collect();
    let lh = fsz * 1.3; let top = if o.who.is_empty() { 12.0 } else { 26.0 };
    let h = top + lines.len() as f32 * lh + 12.0;
    c.mul_alpha(o.alpha);
    c.fill_style("rgba(0,0,0,0.45)"); rr(c, x + 5.0, y + 6.0, w, h, 14.0); c.fill();
    c.fill_style("#f4f1e8"); rr(c, x, y, w, h, 14.0); c.fill();
    if let Some((tx, ty)) = o.tail {
        let bx = clamp(tx, x + 26.0, x + w - 26.0);
        let by = if ty > y + h { y + h - 2.0 } else { y + 2.0 };
        c.begin_path(); c.move_to(bx - 12.0, by); c.line_to(bx + 12.0, by); c.line_to(tx, ty); c.close_path(); c.fill();
    }
    if let Some(a) = o.accent { c.fill_style(a); c.fill_rect(x, y + 12.0, 5.0, h - 24.0); }
    if !o.who.is_empty() { txt(c, o.who, x + 16.0, y + 16.0, &fd(12.0), o.accent.unwrap_or(BLUE), "left", None, 0.0); }
    c.font(&fbi(fsz)); c.fill_style("#16181d"); c.text_align("left"); c.text_baseline("middle");
    for (i, ln) in lines.iter().enumerate() { c.fill_text(ln, x + 16.0, y + top + lh * 0.5 + i as f32 * lh + 1.0); }
    c.restore();
    h
}
fn stamp(c: &mut Ctx, text: &str, x: f32, y: f32, col: &str, scale: f32, alpha: f32) {
    c.save(); c.translate(x, y); c.rotate(-0.2); c.scale(scale, scale); c.mul_alpha(alpha);
    c.font(&fd(15.0));
    let w = c.measure(text) + 18.0;
    c.fill_style("rgba(0,0,0,0.45)"); c.fill_rect(-w / 2.0, -14.0, w, 28.0);
    c.stroke_style(col); c.line_width(3.0); c.stroke_rect(-w / 2.0, -14.0, w, 28.0);
    c.line_width(1.0); c.stroke_rect(-w / 2.0 + 4.0, -10.0, w - 8.0, 20.0);
    c.fill_style(col); c.text_align("center"); c.text_baseline("middle"); c.fill_text(text, 0.0, 1.0);
    c.restore();
}
fn chip(c: &mut Ctx, text: &str, x: f32, y: f32, col: &str, fg: &str) -> f32 {
    c.font(&fd(13.0));
    let w = c.measure(text) + 22.0;
    slant(c, x, y - 13.0, w, 26.0, 8.0); c.fill_style(col); c.fill();
    txt(c, text, x + w / 2.0, y + 1.0, &fd(13.0), fg, "center", None, 0.0);
    w
}
fn style_col(s: &str) -> &'static str { match s { "rushdown" => "#ff4d6d", "zoner" => "#5ad1ff", "grappler" => ORANGE, _ => GREEN } }

// ---------------------------------------------------------------- state
const LOGO_W: f32 = 860.0;
const LOGO_H: f32 = 440.0;
#[derive(Clone, Debug)]
pub struct Ann { pub text: String, pub sub: String, pub dur: f32, pub t: f32 }

#[derive(Clone, Copy, Default)]
struct Side { init: bool, shown: f32, trail: f32, hold: f32, flash: f32, combo: i32, combo_show: f32, combo_pop: f32, dmg: f32, style: f32, rank: usize, rank_t: f32 }
/// style points where each combo rank starts (see `combo_rank`)
const RANK_AT: [f32; 7] = [0.0, 45.0, 85.0, 130.0, 185.0, 250.0, 330.0];
fn mk_side() -> Side { Side { shown: 1.0, trail: 1.0, ..Default::default() } }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act { Title(usize), HowPage(usize), ToTitle, ToVersus, Defeat(usize), Pause(usize), Mute }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sel { Title(usize), Roster(usize), Defeat(usize), Pause(usize) }
#[derive(Clone, Copy, Debug)]
struct Hit { x: f32, y: f32, w: f32, h: f32, sel: Option<Sel>, act: Option<Act>, hover: bool }

struct Wisp { x: f32, y: f32, vx: f32, vy: f32, r: f32, gr: f32, a: f32, t: f32, life: f32, ph: f32 }
struct Conf { x: f32, y: f32, vx: f32, vy: f32, r: f32, vr: f32, w: f32, h: f32, c: &'static str, ph: f32 }
#[derive(Clone, Copy)]
struct Spr { img: Img, w: f32, h: f32, pad: f32 }

#[derive(Default)]
pub struct Ui {
    pub cur: Option<Ann>, pub queue: Vec<Ann>,
    pub prev_state: &'static str,
    title_sel: usize, defeat_sel: usize, pause_sel: usize, roster_sel: usize, pause_t: f32, how_page: usize,
    flow_done: bool, versus_done: bool,
    climb_from: f32, climb_pos: f32, climb_t: f32, lad_scroll: f32, climb_landed: bool, lad_from_victory: bool,
    pub mute_toast_t: f32,
    hud: [Side; 2],
    wisps: Vec<Wisp>, wisp_acc: f32, confetti: Vec<Conf>,
    hits: Vec<Hit>, pending: Option<Hit>, swallow: bool,
    glow_cache: HashMap<String, Spr>, neon_cache: HashMap<String, Spr>, frame_img: Option<Img>, glint: Option<Img>, ss: f32, puff: Option<Img>,
    portraits: HashMap<(&'static str, i32, i8, bool), Img>,
}

impl Ui {
    pub fn announce(&mut self, text: &str, sub: &str, dur: f32) {
        self.queue.push(Ann { text: text.to_string(), sub: sub.to_string(), dur: dur.max(0.5), t: 0.0 });
        if self.queue.len() > 4 { self.queue.remove(0); }
    }
    fn add_hit(&mut self, x: f32, y: f32, w: f32, h: f32, sel: Option<Sel>, act: Option<Act>, hover: bool) { self.hits.push(Hit { x, y, w, h, sel, act, hover }); }
    fn hit_at(&self, px: f32, py: f32) -> Option<Hit> {
        self.hits.iter().rev().find(|r| px >= r.x && px <= r.x + r.w && py >= r.y && py <= r.y + r.h).copied()
    }

    // ---- cached glow text
    fn glow_sprite(&mut self, c: &mut Ctx, text: &str, size: f32, color: &str, glow_col: &str, blur: f32, outline: bool) -> Spr {
        let key = format!("{text}|{size}|{color}|{glow_col}|{blur}|{outline}");
        if let Some(s) = self.glow_cache.get(&key) { return *s; }
        if self.glow_cache.len() > 260 { for (_, s) in self.glow_cache.drain() { c.delete_later(s.img); } }
        let ss = self.ss;
        c.font(&fd(size));
        let tw = c.measure(text).ceil();
        let pad = (blur * 1.5 + size * 0.12 + 6.0).ceil();
        let img = c.create_image(((tw + pad * 2.0) * ss).ceil() as u32, (((size * 1.3).ceil() + pad * 2.0) * ss).ceil() as u32);
        let (w, h) = (img.w as f32 / ss, img.h as f32 / ss);
        c.begin_offscreen(img, true);
        c.scale(ss, ss);
        c.font(&fd(size)); c.text_align("center"); c.text_baseline("middle"); c.line_join("round");
        let (cx, cy) = (w / 2.0, h / 2.0 + size * 0.03);
        if outline { c.line_width((size * 0.13).max(3.0)); c.stroke_style("rgba(0,0,0,0.75)"); c.stroke_text(text, cx, cy); }
        if blur > 0.0 {
            c.shadow_color(glow_col); c.shadow_blur(blur * ss); c.fill_style(glow_col); c.fill_text(text, cx, cy);
            c.shadow_blur(blur * 0.4 * ss); c.fill_text(text, cx, cy); c.shadow_blur(0.0);
        }
        // the shine is part of the letters' own colour, so it never tints the outline or the glow around them
        c.fill_style(lin(0.0, cy - size * 0.4, 0.0, cy + size * 0.1).stop(0.0, mix(color, "#ffffff", 0.45)).stop(1.0, css(color)));
        c.fill_text(text, cx, cy);
        c.end_offscreen();
        let s = Spr { img, w, h, pad };
        self.glow_cache.insert(key, s);
        s
    }
    fn glow(&mut self, c: &mut Ctx, text: &str, x: f32, y: f32, size: f32, color: &str, glow_col: &str, o: GlowO) {
        if o.alpha <= 0.0 { return; }
        self.sync_scale(c);
        let size = size.round();
        let s = self.glow_sprite(c, text, size, color, glow_col, o.blur.unwrap_or((size * 0.3).round()), o.outline);
        let sc = o.scale;
        let dx = match o.align { "left" => x - s.pad * sc, "right" => x - (s.w - s.pad) * sc, _ => x - s.w * sc / 2.0 };
        let dy = y - s.h * sc / 2.0;
        // at rest, sit exactly on the pixel grid so the letters stay crisp
        let (dx, dy) = if sc == 1.0 { (self.snap(dx), self.snap(dy)) } else { (dx, dy) };
        c.save(); c.mul_alpha(o.alpha);
        c.draw_image_wh(s.img, dx, dy, s.w * sc, s.h * sc);
        c.restore();
    }
    fn snap(&self, v: f32) -> f32 { (v * self.ss).round() / self.ss }
    /// Title sprites are drawn at the window's real resolution; a resized window gets fresh ones.
    fn sync_scale(&mut self, c: &mut Ctx) {
        let s = c.px_scale();
        if (s - self.ss).abs() < 0.001 { return; }
        self.ss = s;
        for (_, s) in self.glow_cache.drain().chain(self.neon_cache.drain()) { c.delete_later(s.img); }
        if let Some(i) = self.frame_img.take() { c.delete_later(i); }
    }
    fn neon_sprite(&mut self, c: &mut Ctx, text: &str, size: f32, col: &str) -> Spr {
        let key = format!("{text}|{size}|{col}");
        if let Some(s) = self.neon_cache.get(&key) { return *s; }
        let ss = self.ss;
        c.font(&fd(size));
        let tw = c.measure(text).ceil(); let pad = (size * 0.5).ceil();
        let img = c.create_image(((tw + pad * 2.0) * ss).ceil() as u32, (((size * 1.3).ceil() + pad * 2.0) * ss).ceil() as u32);
        let (w, h) = (img.w as f32 / ss, img.h as f32 / ss);
        c.begin_offscreen(img, true);
        c.scale(ss, ss);
        c.font(&fd(size)); c.text_align("center"); c.text_baseline("middle");
        let (cx, cy) = (w / 2.0, h / 2.0);
        c.fill_style(rgba_h(col, 0.2)); c.fill_text(text, cx, cy);
        c.neon_text(img, ss, text, cx, cy, size, col, (size * 0.05).max(3.0), &[size * 0.35, size * 0.15]);
        c.end_offscreen();
        let s = Spr { img, w, h, pad };
        self.neon_cache.insert(key, s);
        s
    }
    fn portrait_img(&mut self, c: &mut Ctx, def: &'static Def, size: f32, facing: f32, locked: bool) -> Img {
        let size = size.round().max(8.0) as i32;
        let key = (def.id, size, if facing < 0.0 { -1 } else { 1 }, locked);
        if let Some(i) = self.portraits.get(&key) { return *i; }
        let img = c.create_image(size as u32, size as u32);
        c.begin_offscreen(img, true);
        draw_portrait(c, def, 0.0, 0.0, size as f32, facing, 0.0);
        if locked {
            c.comp("source-atop"); c.fill_style("#07080c"); c.fill_rect(0.0, 0.0, size as f32, size as f32); c.comp("source-over");
        }
        c.end_offscreen();
        self.portraits.insert(key, img);
        img
    }
    fn portrait_at(&mut self, c: &mut Ctx, def: Option<&'static Def>, x: f32, y: f32, size: f32, facing: f32, locked: bool) {
        let Some(d) = def else { return };
        let img = self.portrait_img(c, d, size, facing, locked);
        c.draw_image_wh(img, x, y, size, size);
    }
    fn portrait_box(&mut self, c: &mut Ctx, def: Option<&'static Def>, x: f32, y: f32, size: f32, locked: bool, stroke: &str, lw: f32) {
        c.save();
        c.fill_style("#0b0c10"); c.fill_rect(x - 2.0, y - 2.0, size + 4.0, size + 4.0);
        c.begin_path(); c.rect(x, y, size, size); c.clip();
        if def.is_some() {
            c.global_alpha(if locked { 0.18 } else { 0.4 }); draw_flag(c, &flag_cols(def), x, y, size, size, false); c.global_alpha(1.0);
            c.fill_style(lin(0.0, y, 0.0, y + size).stop(0.0, "rgba(10,11,15,0.1)").stop(1.0, "rgba(10,11,15,0.75)"));
            c.fill_rect(x, y, size, size);
            self.portrait_at(c, def, x, y, size, 1.0, locked);
        }
        if locked || def.is_none() {
            txt(c, "?", x + size / 2.0, y + size / 2.0 + 2.0, &fd((size * 0.55).round()), "rgba(255,43,214,0.85)", "center", Some("rgba(0,0,0,0.8)"), 4.0);
        }
        c.restore();
        c.line_width(lw); c.stroke_style(stroke);
        c.stroke_rect(x - 1.0, y - 1.0, size + 2.0, size + 2.0);
    }
    fn puff_sprite(&mut self, c: &mut Ctx) -> Img {
        if let Some(i) = self.puff { return i; }
        let img = c.create_image(128, 128);
        c.begin_offscreen(img, true);
        for (bx, by, r, a) in [(64.0, 64.0, 56.0, 0.55), (44.0, 70.0, 34.0, 0.35), (84.0, 58.0, 36.0, 0.35), (60.0, 44.0, 30.0, 0.3), (72.0, 84.0, 30.0, 0.3)] {
            c.fill_style(rad(bx, by, 0.0, bx, by, r).stop(0.0, rgba(220.0, 230.0, 220.0, a)).stop(1.0, rgba(220.0, 230.0, 220.0, 0.0)));
            c.fill_rect(0.0, 0.0, 128.0, 128.0);
        }
        c.end_offscreen();
        self.puff = Some(img);
        img
    }
    fn add_wisp(&mut self, x: f32, y: f32, vx: f32, vy: f32, r: f32, gr: f32, a: f32, life: f32) {
        if self.wisps.len() > 70 { self.wisps.remove(0); }
        self.wisps.push(Wisp { x, y, vx, vy, r, gr, a, t: 0.0, life, ph: rnd() * TAU });
    }
    fn update_wisps(&mut self, dt: f32, st: &str) {
        let rate = match st { "title" => 0.2, "champion" => 0.12, _ => 0.4 };
        self.wisp_acc = (self.wisp_acc + dt).min(2.0);
        while self.wisp_acc > rate {
            self.wisp_acc -= rate;
            self.add_wisp(rnd() * W, H + 40.0, (rnd() - 0.5) * 20.0, -(18.0 + rnd() * 30.0), 50.0 + rnd() * 60.0, 10.0 + rnd() * 12.0, 0.14 + rnd() * 0.16, 8.0 + rnd() * 6.0);
        }
        if st == "title" && rnd() < dt * 2.4 {
            self.add_wisp(392.0 + rnd() * 24.0, 300.0 + rnd() * 24.0, 18.0 + rnd() * 26.0, -26.0 - rnd() * 22.0, 14.0, 26.0, 0.42, 4.0);
        }
        for w in self.wisps.iter_mut() {
            w.t += dt;
            w.x += (w.vx + (w.t * 0.8 + w.ph).sin() * 12.0) * dt;
            w.y += w.vy * dt; w.r += w.gr * dt;
        }
        self.wisps.retain(|w| w.t < w.life);
    }
    fn draw_wisps(&mut self, c: &mut Ctx) {
        let img = self.puff_sprite(c);
        c.save();
        for w in &self.wisps {
            c.global_alpha((w.a * (PI * (w.t / w.life)).sin()).max(0.0));
            c.draw_image_wh(img, w.x - w.r, w.y - w.r, w.r * 2.0, w.r * 2.0);
        }
        c.restore();
    }
    fn spawn_confetti(&mut self, n: usize, top: bool) {
        const COLS: [&str; 6] = [GREEN, MAGENTA, YELLOW, ORANGE, "#ffffff", BLUE];
        for _ in 0..n {
            self.confetti.push(Conf {
                x: rnd() * W, y: if top { -20.0 - rnd() * 60.0 } else { -20.0 - rnd() * H * 0.8 },
                vx: (rnd() - 0.5) * 60.0, vy: 70.0 + rnd() * 120.0, r: rnd() * TAU, vr: (rnd() - 0.5) * 8.0,
                w: 6.0 + rnd() * 8.0, h: 3.0 + rnd() * 5.0, c: COLS[(rnd() * 6.0) as usize % 6], ph: rnd() * TAU,
            });
        }
    }
    fn update_confetti(&mut self, dt: f32, keep: bool, now: f32) {
        for p in self.confetti.iter_mut() {
            p.y += p.vy * dt; p.x += (p.vx + (now * 2.0 + p.ph).sin() * 30.0) * dt; p.r += p.vr * dt;
            if p.y > H + 20.0 && keep { p.y = -20.0; p.x = rnd() * W; }
        }
        if !keep { self.confetti.retain(|p| p.y <= H + 20.0); }
    }
    fn draw_confetti(&self, c: &mut Ctx) {
        for p in &self.confetti {
            c.save(); c.translate(p.x, p.y); c.rotate(p.r);
            c.fill_style(p.c); c.fill_rect(-p.w / 2.0, -p.h / 2.0, p.w, p.h * (p.r * 1.3).cos().abs() + 1.0);
            c.restore();
        }
    }
    fn tick_ann(&mut self, dt: f32, finish_prompt: bool) {
        const SMOKE: &str = "SMOKE 'EM OUT!";
        if finish_prompt {
            self.queue.retain(|a| a.text != SMOKE);
            if self.cur.as_ref().map(|a| a.text == SMOKE).unwrap_or(false) { self.cur = None; }
        }
        if let Some(a) = self.cur.as_mut() {
            a.t += dt;
            if !self.queue.is_empty() && a.t > 0.35 && a.t < a.dur - 0.2 { a.t = a.dur - 0.2; }
            if a.t >= a.dur { self.cur = None; }
        }
        if self.cur.is_none() && !self.queue.is_empty() { self.cur = Some(self.queue.remove(0)); }
    }
    fn draw_ann(&mut self, c: &mut Ctx) {
        let Some(a) = self.cur.clone() else { return };
        if a.text.is_empty() { return; }
        let (t, d) = (a.t, a.dur);
        let tin = clamp(t / 0.28, 0.0, 1.0);
        let tout = clamp((d - t) / 0.25, 0.0, 1.0);
        let alpha = clamp(t / 0.06, 0.0, 1.0) * tout;
        let sc = lerp(2.3, 1.0, ease_out_back(tin)) * (1.0 + (1.0 - tout) * 0.35);
        let sh = if t < 0.4 { (1.0 - t / 0.4) * 9.0 } else { 0.0 };
        let (dx, dy) = ((rnd() * 2.0 - 1.0) * sh, (rnd() * 2.0 - 1.0) * sh);
        let up = a.text.to_uppercase();
        let (fill, glow) = if up.contains("K.O") { (RED, MAGENTA) } else if up.contains("GREEN") { (GREEN, GREEN) } else if up.contains("SPARK") { (ORANGE, MAGENTA) }
            else if up.contains("TIME") { ("#ffffff", BLUE) } else if up.contains("ROUND") { (YELLOW, ORANGE) } else if up.contains("SPOTLESS") { (MAGENTA, MAGENTA) } else { (YELLOW, MAGENTA) };
        let size = (124.0f32).min((1150.0 / (a.text.chars().count() as f32 * 0.86).max(4.0)).floor());
        let cy = 300.0;
        c.save();
        c.global_alpha(alpha * 0.7);
        let bw = W * ease_out_cubic(tin);
        c.fill_style(lin(W / 2.0 - bw / 2.0, 0.0, W / 2.0 + bw / 2.0, 0.0).stop(0.0, "rgba(0,0,0,0)").stop(0.5, "rgba(0,0,0,0.7)").stop(1.0, "rgba(0,0,0,0)"));
        let band_h = size * 1.4 + if a.sub.is_empty() { 0.0 } else { 44.0 };
        c.fill_rect(W / 2.0 - bw / 2.0, cy - size * 0.7, bw, band_h);
        c.fill_style(rgba_h(glow, 0.8));
        c.fill_rect(W / 2.0 - bw / 2.0, cy - size * 0.7, bw, 2.0); c.fill_rect(W / 2.0 - bw / 2.0, cy - size * 0.7 + band_h - 2.0, bw, 2.0);
        c.restore();
        self.glow(c, &a.text, W / 2.0 + dx, cy + dy, size, fill, glow, GlowO { scale: sc, alpha, ..Default::default() });
        if !a.sub.is_empty() {
            let sa = clamp((t - 0.12) / 0.2, 0.0, 1.0) * tout;
            c.save(); c.global_alpha(sa);
            let fs = fit_size(c, &a.sub, 900.0, 26.0, 14.0, &fd_fn);
            txt(c, &a.sub, W / 2.0, cy + size * 0.62 + 16.0, &fd(fs), "#ffffff", "center", Some("rgba(0,0,0,0.85)"), 5.0);
            c.restore();
        }
    }
}

struct GlowO { scale: f32, alpha: f32, blur: Option<f32>, align: &'static str, outline: bool }
impl Default for GlowO { fn default() -> Self { GlowO { scale: 1.0, alpha: 1.0, blur: None, align: "center", outline: true } } }
fn gblur(b: f32) -> GlowO { GlowO { blur: Some(b), ..Default::default() } }

// ---------------------------------------------------------------- how-to tables
const HOW_PAGES: [&str; 5] = ["CONTROLS", "TECHNIQUES", "STASH 1", "STASH 2", "STASH 3"];
const ITEM_IDS: [&str; 34] = ["joint", "bong", "bubbler", "pipe", "cart", "vape", "fatty", "acid", "shrooms", "peyote", "dmt", "adderall",
    "coke", "ketamine", "molly", "whippets", "xanax", "brownie", "lean", "salvia", "ayahuasca", "poppers", "bathsalts", "booze",
    "absinthe", "dabs", "cigar", "2cb", "toad", "dxm", "kratom", "kava", "nutmeg", "spice"];
type Row = (&'static [&'static str], &'static str);
const CONTROL_ROWS: [Row; 14] = [
    (&["A", "/", "D", "or", "←", "→"], "Move  (hold back = block)"),
    (&["W", "/", "SPACE", "or", "↑"], "Jump  (again in the air = double jump)"),
    (&["S", "or", "↓"], "Crouch"),
    (&["J", "/", "Z"], "Punch"),
    (&["K", "/", "X"], "Kick"),
    (&["L", "/", "SHIFT", "/", "C"], "Block (hold)  •  tap = PARRY"),
    (&["U", "/", "V"], "Special  (S + U = second special)"),
    (&["I", "/", "B"], "CONTACT HIGH super (full meter)"),
    (&["E", "/", "N"], "Use the stash item you’re standing on"),
    (&["O"], "Throw  (or J + K together)"),
    (&["T"], "Taunt  (+meter, but you’re wide open)"),
    (&["TAB", "/", "H"], "Move list: tag strings to pin them on screen"),
    (&["ESC", "/", "P"], "Pause"),
    (&["F11"], "Fullscreen"),
];
const TECH_LEFT: [Row; 12] = [
    (&["J", "J", "J", "J", "J"], "Jabs > GATLING FLURRY > DOUBLE PALM"),
    (&["J", "J", "K"], "String ender: launches them"),
    (&["K", "K", "K"], "TORNADO launch  •  K J K = HIGH ROLLER launch"),
    (&["→", "+", "J"], "Lunge jab  •  ← + J anti-air"),
    (&["→", "+", "K"], "Overhead axe kick (block high)"),
    (&["↓", "+", "J"], "Launcher uppercut → juggle"),
    (&["↓K", "↓K"], "Sweep (low), again = LOW RISE launch"),
    (&["AIR", "J", "/", "K"], "Jump-ins  •  ↓ + K = dive kick"),
    (&["→J", "→J", "→J", "/", "K"], "Spinning BACKFIST  /  RUSH DOWN wall bounce"),
    (&["AIR", "J", "J", "K", "K"], "AIR CHAIN  •  ↓ + J = SPIKE (ground bounce)"),
    (&["HIT", "U", "I"], "Hits cancel into specials, specials into SUPER"),
    (&["L", "+", "U"], "EX special: 34 meter, armoured, stronger"),
];
const TECH_RIGHT: [Row; 12] = [
    (&["→", "→", "/", "←", "←"], "Dash (keep holding → to RUN)  /  backdash"),
    (&["→", "→", "K", "/", "J"], "Dash: K = SLIDE, J = SHOULDER CHECK"),
    (&["HOLD", "J"], "HAYMAKER: full charge breaks guard"),
    (&["TAP", "L"], "PARRY right as a hit lands: stagger"),
    (&["HIT"], "COUNTER: hit their start-up for +20%"),
    (&["WALL"], "Launch into a wall: it BOUNCES back"),
    (&["LAUNCH", "↑"], "SUPER JUMP  •  ↑ on an air hit = jump cancel"),
    (&["AIR", "→", "→"], "AIR DASH  •  ↑ double jump  •  ←K MOONSAULT"),
    (&["HIT", "→", "→"], "DASH CANCEL a hit (15 meter)"),
    (&["DOWNED", "↓", "K"], "FLOOR POUND: hit them on the ground (1/combo)"),
    (&["←", "+", "O"], "Back throw: switch sides  •  tap O to escape"),
    (&["→", "+", "L"], "BREAKER while comboed (50 meter)"),
];

// ladder geometry
const RUNG_STEP: f32 = 92.0;
const RUNG_H: f32 = 76.0;
const RUNG_X: f32 = 166.0;
const RUNG_W: f32 = 338.0;
const LAD_CY: f32 = 400.0;
const SCROLL_MIN: f32 = 2.6;
const SCROLL_MAX: f32 = 16.4;

#[derive(Clone, Copy, PartialEq)]
enum TAct { NewRun, Continue, Lan, Garage, HowTo, Roster, Diff, Stage, Gfx }
struct TItem { label: String, act: TAct, cyc: bool }
fn stage_opts() -> Vec<&'static str> { let mut v = vec!["ladder", "random"]; v.extend(MAP_ORDER.iter().copied()); v }
fn stage_label(v: &str) -> String {
    match v { "ladder" => "ROTATE".into(), "random" => "RANDOM".into(), "cave" => "THE CAVE".into(), _ => map_name(v).0.to_string() }
}
const DEFEAT_ITEMS: [&str; 3] = ["RUN IT BACK", "BACK TO LADDER", "TITLE"];
const PAUSE_ITEMS: [&str; 2] = ["RESUME", "QUIT TO LADDER"];

impl Game {
    fn title_items(&self) -> Vec<TItem> {
        let mut v = vec![TItem { label: "CLIMB THE LADDER".into(), act: TAct::NewRun, cyc: false }];
        if self.best > 0 { v.push(TItem { label: format!("CONTINUE — RUNG {}", self.best + 1), act: TAct::Continue, cyc: false }); }
        #[cfg(not(target_arch = "wasm32"))] // a web page cannot open the UDP socket LAN play needs
        v.push(TItem { label: "LAN 2-PLAYER".into(), act: TAct::Lan, cyc: false });
        v.push(TItem { label: "THE GARAGE (CHILL)".into(), act: TAct::Garage, cyc: false });
        v.push(TItem { label: "HOW TO PLAY".into(), act: TAct::HowTo, cyc: false });
        v.push(TItem { label: "THE ROSTER".into(), act: TAct::Roster, cyc: false });
        v.push(TItem { label: format!("DIFFICULTY: {}", self.settings.difficulty.to_uppercase()), act: TAct::Diff, cyc: true });
        v.push(TItem { label: format!("GRAPHICS: {}", ["AUTO 3D", "FULL 3D", "LIGHT 3D", "CLASSIC FLAT"][self.settings.gfx.min(3) as usize]), act: TAct::Gfx, cyc: true });
        v.push(TItem { label: format!("STAGE: {}", stage_label(&self.settings.stage)), act: TAct::Stage, cyc: true });
        v
    }
    fn cycle_setting(&mut self, act: TAct, d: i32) {
        match act {
            TAct::Diff => {
                let i = DIFFS.iter().position(|x| *x == self.settings.difficulty).unwrap_or(1) as i32;
                self.settings.difficulty = DIFFS[(i + d).rem_euclid(DIFFS.len() as i32) as usize];
            }
            TAct::Stage => {
                let l = stage_opts();
                let i = l.iter().position(|x| *x == self.settings.stage).unwrap_or(0) as i32;
                self.settings.stage = l[(i + d).rem_euclid(l.len() as i32) as usize].to_string();
            }
            TAct::Gfx => { self.settings.gfx = (self.settings.gfx as i32 + d).rem_euclid(4) as u8; if self.settings.gfx != 3 { self.vis.failed = false; } }
            _ => return,
        }
        self.save();
    }
    fn run_title(&mut self, act: TAct) {
        match act {
            TAct::NewRun => self.new_run(),
            TAct::Continue => self.continue_run(),
            TAct::Lan => self.net_open(),
            TAct::Garage => self.open_garage = true,
            TAct::HowTo => self.to_howto(),
            TAct::Roster => self.to_roster(),
            TAct::Diff | TAct::Stage | TAct::Gfx => self.cycle_setting(act, 1),
        }
    }
    fn run_act(&mut self, a: Act) {
        match a {
            Act::Title(i) => { let items = self.title_items(); if let Some(it) = items.get(i) { self.run_title(it.act); } }
            Act::HowPage(i) => self.ui.how_page = i,
            Act::ToTitle => self.to_title(),
            Act::ToVersus => self.to_versus(),
            Act::Defeat(i) => match i { 0 => self.retry(), 1 => self.to_ladder(), _ => self.to_title() },
            Act::Pause(i) => if i == 0 { self.toggle_pause() } else { self.quit_fight() },
            Act::Mute => self.toggle_mute(),
        }
    }
    fn run_sel(&mut self, s: Sel) {
        let u = &mut self.ui;
        let (slot, i) = match s { Sel::Title(i) => (&mut u.title_sel, i), Sel::Roster(i) => (&mut u.roster_sel, i), Sel::Defeat(i) => (&mut u.defeat_sel, i), Sel::Pause(i) => (&mut u.pause_sel, i) };
        if *slot != i { *slot = i; play("select"); }
    }
    pub fn toggle_mute(&mut self) {
        self.settings.muted = !self.settings.muted;
        crate::audio::set_muted(self.settings.muted);
        self.ui.mute_toast_t = 1.2;
        self.save();
    }

    pub fn focus_lost(&mut self) { if self.state == "garage" { if let Some(g) = self.garage.as_mut() { g.pause(); } } }

    // ---------------------------------------------------------------- pointer
    pub fn pointer_move(&mut self, x: f32, y: f32) {
        if self.state == "garage" { if let Some(g) = self.garage.as_mut() { g.pointer(x, y, false); } return; }
        if self.net_locked() { return; } // LAN match: both PCs must see the same inputs, so buttons only
        if self.state == "lan" { self.net_pointer(x, y, false); return; }
        if let Some(h) = self.ui.hit_at(x, y) { if h.hover { if let Some(s) = h.sel { self.run_sel(s); } } }
    }
    pub fn pointer_down(&mut self, x: f32, y: f32) {
        if self.state == "garage" { if let Some(g) = self.garage.as_mut() { g.pointer(x, y, true); } return; }
        if self.net_locked() { return; }
        if self.state == "lan" { self.net_pointer(x, y, true); return; }
        if self.cheats.open { return; }
        if self.movelist_pointer(x, y) { return; }
        let h = self.ui.hit_at(x, y);
        if self.state == "fight" {
            if self.paused { if let Some(h) = h { if let Some(s) = h.sel { self.run_sel(s); } self.ui.pending = Some(h); } }
            return;
        }
        self.input.tap(A::Confirm);
        self.ui.swallow = true;
        if let Some(h) = h { if let Some(s) = h.sel { self.run_sel(s); } self.ui.pending = Some(h); }
        else if matches!(self.state, "howto" | "ladder" | "versus" | "victory" | "champion") { self.ui.swallow = false; }
    }

    // ---------------------------------------------------------------- update
    fn on_enter(&mut self, st: &'static str, prev: &'static str) {
        if prev == "fight" && st != "fight" { self.ui.cur = None; self.ui.queue.clear(); }
        let idx = self.ladder_index;
        let u = &mut self.ui;
        match st {
            "title" => u.title_sel = 0,
            "howto" => u.how_page = 0,
            "roster" => u.roster_sel = 0,
            "ladder" => {
                u.lad_from_victory = prev == "victory" && idx > 0;
                u.climb_from = if u.lad_from_victory { idx as f32 - 1.0 } else { idx as f32 };
                u.climb_pos = u.climb_from; u.climb_t = 0.0; u.climb_landed = !u.lad_from_victory;
                u.lad_scroll = clamp(u.climb_from, SCROLL_MIN, SCROLL_MAX);
            }
            "versus" => u.versus_done = false,
            "fight" => { u.hud = [mk_side(), mk_side()]; u.pause_t = 0.0; u.pause_sel = 0; }
            "victory" => {
                u.flow_done = false;
                if self.last_result.map(|r| r.greenout).unwrap_or(false) && !self.greened.contains(&idx) { self.greened.push(idx); self.save(); }
            }
            "defeat" => u.defeat_sel = 0,
            "champion" => { u.flow_done = false; u.confetti.clear(); u.spawn_confetti(140, false); play("cheer"); }
            _ => {}
        }
    }
    fn update_hud(&mut self, dt: f32) {
        for side in 0..2 {
            let Some(f) = self.fs.get(side) else { continue };
            let h = &mut self.ui.hud[side];
            let mx = if f.max_hp > 0.0 { f.max_hp } else { 1000.0 };
            let frac = clamp(f.hp / mx, 0.0, 1.0);
            if !h.init { h.init = true; h.shown = frac; h.trail = frac; h.hold = 0.0; }
            if frac < h.shown - 0.0001 { h.hold = 0.6; h.flash = 1.0; }
            h.shown = frac;
            if frac >= h.trail { h.trail = frac; } else if h.hold > 0.0 { h.hold -= dt; } else { h.trail = frac.max(h.trail - dt * 0.5); }
            h.flash = (h.flash - dt * 4.0).max(0.0);
            let cb = f.combo;
            if cb >= 2 { if cb != h.combo { h.combo_pop = 1.0; } h.combo = cb; h.combo_show = 1.5; h.dmg = f.combo_dmg; h.style = f.style;
                let r = RANK_AT.iter().filter(|s| f.style >= **s).count(); if r > h.rank { h.rank_t = 1.0; } h.rank = r; } else { h.combo_show = (h.combo_show - dt).max(0.0); if h.combo_show <= 0.0 { h.rank = 0; } }
            h.rank_t = (h.rank_t - dt * 2.6).max(0.0);
            h.combo_pop = (h.combo_pop - dt * 4.0).max(0.0);
        }
    }
    pub fn ui_update(&mut self, dt: f32) {
        if self.cheats_update() { return; }
        if self.state != self.ui.prev_state {
            let pr = self.ui.prev_state;
            self.ui.prev_state = self.state;
            self.on_enter(self.state, pr);
        }
        self.ui.mute_toast_t = (self.ui.mute_toast_t - dt).max(0.0);
        if !self.paused { let fp = self.state == "fight" && self.fight_phase == "finishPrompt"; self.ui.tick_ann(dt, fp); }
        if self.state != "fight" { let st = self.state; self.ui.update_wisps(dt, st); }
        if !self.ui.confetti.is_empty() { let (k, t) = (self.state == "champion", self.t); self.ui.update_confetti(dt, k, t); }
        if self.movelist_update() { return; }

        let p = |g: &Game, a: A| g.input.pressed(a);
        let mut conf = p(self, A::Confirm);
        let back = p(self, A::Back);
        if self.ui.swallow { conf = false; self.ui.swallow = false; }
        if let Some(h) = self.ui.pending.take() {
            if let Some(a) = h.act { if self.state != "fight" || self.paused { play("confirm"); self.run_act(a); return; } }
        }
        let st = self.state_t;
        match self.state {
            "title" => {
                // before the menu is out, any button brings it out
                if let Some(r) = self.reel.as_mut() { if self.vis.set.is_some() && self.settings.gfx != 3 {
                    if self.input.any_pressed() || self.ui.pending.is_some() { r.idle = 0.0; if !r.menu_on { r.menu_on = true; r.boot = r.boot.max(5.5); r.slam = true; self.ui.pending = None; play("confirm"); return; } }
                    if !r.menu_on { return; }
                } }
                let items = self.title_items();
                let n = items.len();
                if self.ui.title_sel >= n { self.ui.title_sel = 0; }
                if p(self, A::Up) { self.ui.title_sel = (self.ui.title_sel + n - 1) % n; play("select"); }
                if p(self, A::Down) { self.ui.title_sel = (self.ui.title_sel + 1) % n; play("select"); }
                let it = &items[self.ui.title_sel];
                let cyc = it.cyc;
                if cyc && (p(self, A::Left) || p(self, A::Right)) { let d = if p(self, A::Left) { -1 } else { 1 }; self.cycle_setting(it.act, d); play("select"); }
                else if conf && st > 0.2 { play("confirm"); self.run_title(it.act); }
            }
            "howto" => {
                let n = HOW_PAGES.len();
                if p(self, A::Left) { self.ui.how_page = (self.ui.how_page + n - 1) % n; play("select"); }
                if p(self, A::Right) { self.ui.how_page = (self.ui.how_page + 1) % n; play("select"); }
                if (conf || back) && st > 0.2 { play("back"); self.to_title(); }
            }
            "roster" => {
                let n = 21;
                let u = &mut self.ui;
                if self.input.pressed(A::Left) { u.roster_sel = (u.roster_sel + n - 1) % n; play("select"); }
                if self.input.pressed(A::Right) { u.roster_sel = (u.roster_sel + 1) % n; play("select"); }
                if self.input.pressed(A::Up) && u.roster_sel >= 7 { u.roster_sel -= 7; play("select"); }
                if self.input.pressed(A::Down) && u.roster_sel + 7 < n { u.roster_sel += 7; play("select"); }
                if back && st > 0.2 { play("back"); self.to_title(); }
            }
            "ladder" => {
                let idx = self.ladder_index as f32;
                let u = &mut self.ui;
                u.climb_t += dt;
                let k = ease_in_out(clamp((u.climb_t - 0.35) / 0.9, 0.0, 1.0));
                u.climb_pos = lerp(u.climb_from, idx, k);
                if !u.climb_landed && k >= 1.0 { u.climb_landed = true; play("land"); }
                u.lad_scroll += (clamp(u.climb_pos, SCROLL_MIN, SCROLL_MAX) - u.lad_scroll) * (dt * 8.0).min(1.0);
                if conf && st > 0.3 { play("confirm"); self.to_versus(); }
                else if back && st > 0.2 { play("back"); self.to_title(); }
            }
            "versus" => {
                if !self.ui.versus_done && (st > 3.2 || (conf && st > 0.5)) {
                    self.ui.versus_done = true; self.ui.hud = [mk_side(), mk_side()];
                    self.start_fight();
                } else if !self.ui.versus_done && back && st > 0.2 { play("back"); self.to_ladder(); }
            }
            "victory" => if !self.ui.flow_done && conf && st > 0.9 { self.ui.flow_done = true; play("confirm"); self.after_victory(); },
            "defeat" => {
                if p(self, A::Up) { self.ui.defeat_sel = (self.ui.defeat_sel + 2) % 3; play("select"); }
                if p(self, A::Down) { self.ui.defeat_sel = (self.ui.defeat_sel + 1) % 3; play("select"); }
                if conf && st > 0.6 { play("confirm"); let i = self.ui.defeat_sel; self.run_act(Act::Defeat(i)); }
                else if back && st > 0.6 { play("back"); self.to_ladder(); }
            }
            "champion" => if !self.ui.flow_done && conf && st > 2.0 { self.ui.flow_done = true; play("confirm"); self.to_title(); },
            "fight" => {
                if self.paused {
                    if self.ui.pause_t == 0.0 { self.ui.pause_sel = 0; }
                    self.ui.pause_t += dt;
                    if p(self, A::Up) || p(self, A::Down) { self.ui.pause_sel = 1 - self.ui.pause_sel; play("select"); }
                    if conf && self.ui.pause_t > 0.15 && !p(self, A::Pause) { let i = self.ui.pause_sel; self.run_act(Act::Pause(i)); }
                } else {
                    self.ui.pause_t = 0.0;
                    self.update_hud(dt);
                }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- shared chrome
    fn backdrop(&mut self, c: &mut Ctx, dark: f32) {
        c.save(); self.stage_draw_menu_backdrop(c); c.restore();
        if dark > 0.0 { c.fill_style(rgba(8.0, 9.0, 13.0, dark)); c.fill_rect(0.0, 0.0, W, H); }
        c.fill_style(rad(W / 2.0, H / 2.0, H * 0.32, W / 2.0, H / 2.0, H * 0.98).stop(0.0, "rgba(0,0,0,0)").stop(1.0, "rgba(0,0,0,0.65)"));
        c.fill_rect(0.0, 0.0, W, H);
    }
    fn header(&mut self, c: &mut Ctx, title: &str, sub: &str) {
        self.ui.glow(c, title, 48.0, 52.0, 40.0, YELLOW, ORANGE, GlowO { align: "left", blur: Some(12.0), ..Default::default() });
        if !sub.is_empty() { txt(c, sub, 52.0, 88.0, &fb(15.0, 600), "#aeb4bd", "left", None, 0.0); }
    }
    fn menu_item(&self, c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, label: &str, sel: bool, alpha: f32, size: f32) {
        c.save(); c.mul_alpha(alpha);
        let sk = 14.0;
        let fs = fit_size(c, label, w - 40.0, size, 12.0, &fd_fn);
        if sel {
            let pulse = 0.5 + 0.5 * (self.t * 6.0).sin();
            c.save(); c.shadow_color(YELLOW); c.shadow_blur(14.0 + pulse * 12.0);
            slant(c, x, y, w, h, sk); c.fill_style(YELLOW); c.fill(); c.restore();
            slant(c, x, y, w, h, sk); c.fill_style(lin(0.0, y, 0.0, y + h).stop(0.0, "#ffe56b").stop(1.0, "#dca300")); c.fill();
            c.fill_style("rgba(255,255,255,0.35)"); c.fill_rect(x + sk, y + 3.0, w - sk * 2.0, 3.0);
            let cx = x - 18.0 + (self.t * 8.0).sin() * 4.0;
            if w > 165.0 { c.fill_style(MAGENTA); c.begin_path(); c.move_to(cx - 10.0, y + h / 2.0 - 11.0); c.line_to(cx + 6.0, y + h / 2.0); c.line_to(cx - 10.0, y + h / 2.0 + 11.0); c.close_path(); c.fill(); }
            txt(c, label, x + w / 2.0, y + h / 2.0 + 1.0, &fd(fs), "#12141a", "center", None, 0.0);
        } else {
            slant(c, x, y, w, h, sk); c.fill_style("rgba(18,20,26,0.84)"); c.fill();
            c.line_width(2.0); c.stroke_style("rgba(255,255,255,0.18)"); c.stroke();
            txt(c, label, x + w / 2.0, y + h / 2.0 + 1.0, &fd(fs), "#e9ecf1", "center", Some("rgba(0,0,0,0.6)"), 3.0);
        }
        c.restore();
    }
    fn draw_mute_hint(&mut self, c: &mut Ctx) {
        let muted = self.settings.muted;
        let label = format!("M: SOUND {}", if muted { "OFF" } else { "ON" });
        c.font(&fd(13.0));
        let w = c.measure(&label) + 40.0;
        let (x, y) = (W - w - 16.0, H - 34.0);
        c.fill_style("rgba(10,11,15,0.6)"); rr(c, x, y, w, 24.0, 12.0); c.fill();
        c.fill_style(if muted { "#8a8f98" } else { GREEN });
        c.begin_path(); c.move_to(x + 10.0, y + 9.0); c.line_to(x + 14.0, y + 9.0); c.line_to(x + 19.0, y + 5.0); c.line_to(x + 19.0, y + 19.0); c.line_to(x + 14.0, y + 15.0); c.line_to(x + 10.0, y + 15.0); c.close_path(); c.fill();
        if muted { c.stroke_style(RED); c.line_width(2.0); c.begin_path(); c.move_to(x + 8.0, y + 4.0); c.line_to(x + 22.0, y + 20.0); c.stroke(); }
        txt(c, &label, x + 28.0, y + 13.0, &fd(13.0), if muted { "#8a8f98" } else { "#e9ecf1" }, "left", None, 0.0);
        self.ui.add_hit(x, y, w, 24.0, None, Some(Act::Mute), false);
    }
    fn draw_toast(&self, c: &mut Ctx) {
        if self.ui.mute_toast_t <= 0.0 { return; }
        c.save(); c.global_alpha(clamp(self.ui.mute_toast_t / 0.3, 0.0, 1.0));
        let muted = self.settings.muted;
        c.fill_style("rgba(10,11,15,0.8)"); rr(c, W / 2.0 - 110.0, 150.0, 220.0, 40.0, 20.0); c.fill();
        txt(c, if muted { "SOUND OFF" } else { "SOUND ON" }, W / 2.0, 171.0, &fd(18.0), if muted { "#aeb4bd" } else { GREEN }, "center", None, 0.0);
        c.restore();
    }
    fn draw_wipe(&self, c: &mut Ctx) {
        let t = self.state_t;
        if t > 0.4 { return; }
        let p = ease_in_out(clamp(t / 0.4, 0.0, 1.0));
        let x0 = -260.0 + p * (W + 700.0);
        c.save();
        c.fill_style(NIGHT);
        c.begin_path(); c.move_to(x0, 0.0); c.line_to(W + 500.0, 0.0); c.line_to(W + 500.0, H); c.line_to(x0 - 240.0, H); c.close_path(); c.fill();
        c.fill_style(MAGENTA);
        c.begin_path(); c.move_to(x0 - 14.0, 0.0); c.line_to(x0, 0.0); c.line_to(x0 - 240.0, H); c.line_to(x0 - 254.0, H); c.close_path(); c.fill();
        c.fill_style(YELLOW);
        c.begin_path(); c.move_to(x0 - 30.0, 0.0); c.line_to(x0 - 22.0, 0.0); c.line_to(x0 - 262.0, H); c.line_to(x0 - 270.0, H); c.close_path(); c.fill();
        c.restore();
    }

    // ---------------------------------------------------------------- TITLE
    /// The name of the game in thick 3D letters, painted once at the window's resolution.
    fn logo_art(&mut self, c: &mut Ctx) -> Img {
        self.ui.sync_scale(c);
        if let Some(i) = self.ui.frame_img { return i; }
        let ss = self.ui.ss; let img = c.create_image((LOGO_W * ss).ceil() as u32, (LOGO_H * ss).ceil() as u32);
        c.begin_offscreen(img, true); c.scale(ss, ss); c.translate(LOGO_W / 2.0, LOGO_H / 2.0); c.rotate(-0.055); c.translate(-LOGO_W / 2.0, -LOGO_H / 2.0);
        c.text_align("center"); c.text_baseline("middle"); c.line_join("round");
        for (word, size, y, side0, side1, rim, face) in [("OFFICE", 118.0, 304.0, "#7a0f6a", "#22031f", "#ffe3fa", ["#ffd9f6", "#ff4fdc", "#c4149f", "#ff7be8"]), ("HIGH", 196.0, 146.0, "#0f7a3e", "#02200f", "#f3ffe6", ["#f2ffd0", "#5dff7f", "#12b551", "#8dffa0"])] {
            c.font(&fd(size)); let cx = LOGO_W / 2.0; let deep = (size * 0.17) as i32;
            c.shadow_color("rgba(0,0,0,0.85)"); c.shadow_blur(26.0 * ss); c.fill_style("#000000"); c.fill_text(word, cx + 10.0, y + deep as f32 + 12.0); c.shadow_blur(0.0);
            for i in (0..=deep).rev() { let k = i as f32 / deep as f32; let col = mix(side0, side1, k); c.stroke_style(col); c.fill_style(col); c.line_width(size * 0.085); let (x, yy) = (cx + i as f32 * 0.42, y + i as f32); c.stroke_text(word, x, yy); }
            c.stroke_style(rim); c.line_width(size * 0.085); c.stroke_text(word, cx, y);
            c.stroke_style(mix(side1, "#000000", 0.3)); c.line_width(size * 0.035); c.stroke_text(word, cx, y);
            c.fill_style(lin(0.0, y - size * 0.40, 0.0, y + size * 0.40).stop(0.0, face[0]).stop(0.48, face[1]).stop(0.52, face[2]).stop(1.0, face[3])); c.fill_text(word, cx, y);
        }
        c.end_offscreen(); self.ui.frame_img = Some(img); img
    }
    /// The logo, `s` times its full size, with a glow behind it and a glint running across.
    fn draw_logo(&mut self, c: &mut Ctx, cx: f32, cy: f32, s: f32, a: f32) {
        let t = self.t; let art = self.logo_art(c); let (w, h) = (LOGO_W * s, LOGO_H * s);
        c.save(); c.comp("lighter"); let p = 0.5 + 0.5 * (t * 1.7).sin();
        for (dy, r, col) in [(-0.14, 0.62, "rgba(40,255,110,"), (0.22, 0.50, "rgba(255,40,210,")] { let y = cy + dy * h; let r = r * w; c.global_alpha(a); c.save(); c.translate(cx, y); c.scale(1.0, 0.42);
            c.fill_style(rad(0.0, 0.0, 0.0, 0.0, 0.0, r).stop(0.0, format!("{col}{:.3})", 0.20 + 0.07 * p).as_str()).stop(1.0, format!("{col}0)").as_str())); c.fill_rect(-r, -r, r * 2.0, r * 2.0); c.restore(); }
        c.restore();
        c.save(); c.global_alpha(a); c.draw_image_wh(art, cx - w / 2.0, cy - h / 2.0, w, h); c.restore();
        // the glint: a white band kept inside the letters
        let g = (t % 5.2) / 0.9; if g < 1.0 {
            let ss = self.ui.ss; let lay = match self.ui.glint { Some(i) if i.w == art.w && i.h == art.h => i, old => { if let Some(o) = old { c.delete_later(o); } let i = c.create_image(art.w, art.h); self.ui.glint = Some(i); i } };
            c.begin_offscreen(lay, true); c.scale(ss, ss); c.draw_image_wh(art, 0.0, 0.0, LOGO_W, LOGO_H); c.comp("source-in"); let x = -160.0 + g * (LOGO_W + 320.0);
            c.fill_style(lin(x - 90.0, 0.0, x + 90.0, 60.0).stop(0.0, "rgba(255,255,255,0)").stop(0.5, "rgba(255,255,255,0.85)").stop(1.0, "rgba(255,255,255,0)")); c.fill_rect(0.0, 0.0, LOGO_W, LOGO_H); c.end_offscreen();
            c.save(); c.comp("lighter"); c.global_alpha(a); c.draw_image_wh(lay, cx - w / 2.0, cy - h / 2.0, w, h); c.restore();
        }
    }
    fn draw_title(&mut self, c: &mut Ctx) {
        let film = self.draw_reel(c); if !film { self.backdrop(c, 0.3); }
        let (boot, m, at) = self.reel.as_ref().filter(|_| film).map(|r| (r.boot, r.menu, r.attract)).unwrap_or((99.0, 1.0, 0.0));
        // the menu side of the picture is darkened so the words read over any scene
        if m > 0.01 { c.save(); c.global_alpha(m); c.fill_style(lin(480.0, 0.0, W, 0.0).stop(0.0, "rgba(5,6,10,0)").stop(0.42, "rgba(5,6,10,0.62)").stop(1.0, "rgba(5,6,10,0.86)")); c.fill_rect(480.0, 0.0, W - 480.0, H); c.restore(); }
        if !film { self.ui.draw_wisps(c); }
        // who is fighting, and where
        if let Some((a, b, stage, t)) = self.reel.as_ref().filter(|_| film).map(|r| r.names()) {
            let k = ease_out_cubic(clamp((t - 0.5) / 0.5, 0.0, 1.0)); let x = 44.0 - (1.0 - k) * 260.0; let y = 600.0;
            c.save(); c.global_alpha(k * if boot < 5.4 { clamp((boot - 3.6) / 0.6, 0.0, 1.0) } else { 1.0 });
            let line = format!("{a}  VS  {b}"); c.font(&fd(21.0)); let w = c.measure(&line) + 46.0; let place = stage_label(stage); c.font(&fd(12.0)); let w2 = c.measure(&place) + 40.0;
            slant(c, x, y, w, 36.0, 12.0); c.fill_style("rgba(8,9,14,0.82)"); c.fill(); slant(c, x, y, 16.0, 36.0, 12.0); c.fill_style(GREEN); c.fill();
            txt(c, &line, x + 26.0, y + 19.0, &fd(21.0), "#ffffff", "left", None, 0.0);
            slant(c, x - 8.0, y + 40.0, w2, 20.0, 7.0); c.fill_style(MAGENTA); c.fill(); txt(c, &place, x + 10.0, y + 50.5, &fd(12.0), "#ffffff", "left", None, 0.0);
            c.restore();
        }
        // the first seconds: a film credit, then the title lands
        const SLAM: f32 = 2.75;
        if boot < SLAM && film { let k = clamp((boot - 0.7) / 0.4, 0.0, 1.0) * clamp((SLAM - 0.35 - boot) / 0.3, 0.0, 1.0); c.save(); c.global_alpha(k); txt(c, "THE G20 REGRETS TO PRESENT", 640.0, 640.0, &fd(20.0), "#f4f1e6", "center", Some("rgba(0,0,0,0.8)"), 5.0); c.restore(); }
        if boot >= SLAM {
            if film { if let Some(r) = self.reel.as_mut() { if !r.slam { r.slam = true; self.reel_jolt(); if boot < 90.0 { play("ko"); } } } }
            let k = clamp((boot - SLAM) / 0.22, 0.0, 1.0); let e = ease_in_out(m); let settle = 1.0 + 0.05 * (-(boot - SLAM).max(0.0) * 5.0).exp() * ((boot - SLAM) * 26.0).cos();
            let s = lerp(1.0, 0.60, e) * (1.0 + (1.0 - k).powi(2) * 2.4) * settle;
            let (hx, hy, hs) = (lerp(640.0, 1106.0, at), lerp(318.0, 590.0, at), lerp(1.0, 0.36, at)); // where it rests with no menu out
            self.draw_logo(c, lerp(hx, 902.0, e), lerp(hy, 158.0, e), s * lerp(hs, 1.0, e), k);
            if m < 0.98 && boot > SLAM + 0.9 && (self.t * 4.0).sin() > -0.4 { c.save(); c.global_alpha(1.0 - m); txt(c, "PRESS ANY BUTTON", 640.0, lerp(580.0, 632.0, at), &fd(24.0), YELLOW, "center", Some("rgba(0,0,0,0.85)"), 6.0); c.restore(); }
        }
        if m < 0.02 { return; }
        let items = self.title_items();
        if self.ui.title_sel >= items.len() { self.ui.title_sel = 0; }
        // the menu fits between the title (ends at y 300) and the footer lines (start at y 662)
        let top = 306.0;
        let step = ((650.0 - top) / items.len() as f32).min(46.0); let ih = step - 5.0;
        for (i, it) in items.iter().enumerate() {
            let y = top + i as f32 * step;
            let a = ease_out_cubic(clamp(m * 1.7 - 0.07 * i as f32, 0.0, 1.0));
            let (x, sel) = (702.0 + (1.0 - a) * 150.0, i == self.ui.title_sel);
            let fs = if it.cyc { fit_size(c, &it.label, 290.0, 17.0, 10.0, &fd_fn) } else { 21.0 };
            self.menu_item(c, x, y, 400.0, ih, &it.label, sel, a, fs);
            if it.cyc { // left/right arrows at the two ends of the button
                c.save(); c.mul_alpha(a); c.fill_style(if sel { "#12141a" } else { ORANGE });
                let m = y + ih / 2.0;
                for (ax, d) in [(x + 38.0, -1.0), (x + 362.0, 1.0)] { c.begin_path(); c.move_to(ax + 6.0 * d, m); c.line_to(ax - 5.0 * d, m - 7.0); c.line_to(ax - 5.0 * d, m + 7.0); c.close_path(); c.fill(); }
                c.restore();
            }
            if m > 0.4 { self.ui.add_hit(702.0, y, 400.0, ih, Some(Sel::Title(i)), Some(Act::Title(i)), true); }
        }
        c.save(); c.global_alpha(m);
        let foot = if self.best > 0 { format!("BEST CLIMB: RUNG {} / 20    •    ↑ ↓ SELECT    ENTER CONFIRM", self.best + 1) } else { "↑ ↓ SELECT    ENTER / CLICK CONFIRM".to_string() };
        txt(c, &foot, 902.0, 662.0, &fb(13.0, 600), "#b9bec8", "center", None, 0.0);
        txt(c, "A parody. Cartoon slapstick only — nobody gets hurt, everybody just naps.", 44.0, H - 19.0, &fb(12.0, 400), "rgba(210,214,222,0.8)", "left", None, 0.0);
        c.restore();
    }

    // ---------------------------------------------------------------- HOW TO PLAY
    fn tech_panel(&self, c: &mut Ctx, x: f32, title: &str, rows: &[Row], col: &'static str) {
        panel(c, x, 110.0, 590.0, 506.0, PanelO { skew: 18.0, accent: vec![col], ..Default::default() });
        txt(c, title, x + 32.0, 140.0, &fd(18.0), col, "left", None, 0.0);
        for (i, (toks, desc)) in rows.iter().enumerate() {
            let y = 178.0 + i as f32 * 35.0;
            key_row(c, toks, x + 32.0, y, 22.0);
            let nw = desc.starts_with("NEW  ");
            if nw { txt(c, "NEW", x + 200.0, y, &fd(12.0), MAGENTA, "left", None, 0.0); }
            let (s, tx) = if nw { (&desc[5..], x + 240.0) } else { (*desc, x + 200.0) };
            let fs = fit_size(c, s, x + 576.0 - 18.0 * (y - 110.0) / 506.0 - tx, 14.0, 9.0, &fb6);
            txt(c, s, tx, y, &fb(fs, 600), "#e7e9ee", "left", None, 0.0);
        }
    }
    fn draw_howto(&mut self, c: &mut Ctx) {
        self.backdrop(c, 0.66);
        self.header(c, "HOW TO PLAY", "");
        for (i, nm) in HOW_PAGES.iter().enumerate() {
            let x = 428.0 + i as f32 * 168.0;
            self.menu_item(c, x, 34.0, 160.0, 40.0, nm, i == self.ui.how_page, 1.0, 14.0);
            self.ui.add_hit(x, 34.0, 160.0, 40.0, None, Some(Act::HowPage(i)), false);
        }
        let page = self.ui.how_page;
        let t = self.t;
        if page == 1 {
            self.tech_panel(c, 40.0, "STRINGS & NORMALS", &TECH_LEFT, GREEN);
            self.tech_panel(c, 650.0, "ADVANCED", &TECH_RIGHT, MAGENTA);
        } else if page >= 2 {
            panel(c, 40.0, 110.0, 1200.0, 506.0, PanelO { skew: 18.0, accent: vec![ORANGE], ..Default::default() });
            txt(c, "THE STASH: POWER-UPS DROP FROM THE CEILING. STAND ON ONE AND PRESS E.", 72.0, 140.0, &fd(15.0), ORANGE, "left", None, 0.0);
            let start = (page - 2) * 12;
            for (i, id) in ITEM_IDS.iter().enumerate().skip(start).take(12) {
                let i = i - start;
                let (col, row) = (i % 4, i / 4);
                let (x, y) = (74.0 + col as f32 * 288.0, 162.0 + row as f32 * 146.0);
                let inf = stash::item(id);
                c.fill_style(rgba_h(inf.color, 0.14)); c.begin_path(); c.circle(x + 34.0, y + 40.0, 34.0); c.fill();
                c.stroke_style(rgba_h(inf.color, 0.6)); c.line_width(2.0); c.stroke();
                item_icon(c, id, x + 34.0, y + 40.0, 54.0, t);
                let nm = inf.name.to_uppercase();
                let fz = fit_size(c, &nm, 200.0, 15.0, 9.0, &fd_fn);
                txt(c, &nm, x + 78.0, y + 14.0, &fd(fz), inf.color, "left", Some("rgba(0,0,0,0.6)"), 3.0);
                c.font(&fb(13.0, 400));
                for (k, ln) in wrap(c, inf.desc, 200.0).iter().take(6).enumerate() { txt(c, ln, x + 78.0, y + 34.0 + k as f32 * 16.0, &fb(13.0, 400), "#d6d9de", "left", None, 0.0); }
            }
        } else {
            panel(c, 40.0, 110.0, 590.0, 506.0, PanelO { skew: 18.0, accent: vec![GREEN], ..Default::default() });
            txt(c, "CONTROLS", 72.0, 140.0, &fd(20.0), GREEN, "left", None, 0.0);
            for (i, (toks, desc)) in CONTROL_ROWS.iter().enumerate() {
                let y = 172.0 + i as f32 * 29.0;
                key_row(c, toks, 72.0, y, 24.0);
                let fs = fit_size(c, desc, 616.0 - 18.0 * (y - 110.0) / 506.0 - 290.0, 15.0, 9.0, &fb6);
                txt(c, desc, 290.0, y, &fb(fs, 600), "#e7e9ee", "left", None, 0.0);
            }
            txt(c, "GAMEPAD SUPPORTED  •  M = SOUND", 72.0, 598.0, &fb(13.0, 600), "#9aa0aa", "left", None, 0.0);
            panel(c, 660.0, 110.0, 580.0, 160.0, PanelO { skew: 18.0, accent: vec![BLUE], ..Default::default() });
            txt(c, "GAMEPAD", 690.0, 140.0, &fd(15.0), "#7fb4ff", "left", None, 0.0);
            for (k, ln) in ["A kick  •  X punch  •  Y special  •  B / LT block", "RB super  •  LB stash  •  RT throw  •  L3 taunt",
                "D-pad / left stick move  •  START pause  •  BACK move list"].iter().enumerate() {
                txt(c, ln, 690.0, 172.0 + k as f32 * 26.0, &fb(14.0, 600), "#e7e9ee", "left", None, 0.0);
            }
            panel(c, 660.0, 284.0, 580.0, 160.0, PanelO { skew: 18.0, accent: vec![RED], ..Default::default() });
            txt(c, "HIGH GAUGE", 690.0, 312.0, &fd(14.0), GREEN, "left", None, 0.0);
            let hv = (t * 0.25) % 1.15; let hval = clamp(hv, 0.0, 1.0);
            let (gx, gy, gw, gh) = (690.0, 330.0, 200.0, 14.0);
            slant(c, gx, gy, gw, gh, 6.0); c.fill_style("#0b0c10"); c.fill();
            c.save(); slant(c, gx, gy, gw, gh, 6.0); c.clip();
            let red = if hval > 0.85 { 0.5 + 0.5 * (t * 16.0).sin() } else { 0.0 };
            c.fill_style(mix(GREEN, "#ff3b3b", if hval > 0.85 { red } else if hval > 0.7 { (hval - 0.7) / 0.3 * 0.6 } else { 0.0 }));
            c.fill_rect(gx, gy, gw * hval, gh);
            c.restore();
            slant(c, gx, gy, gw, gh, 6.0); c.stroke_style("rgba(255,255,255,0.5)"); c.line_width(1.5); c.stroke();
            if hv >= 1.0 { txt(c, "GREENED OUT!", gx + gw / 2.0, gy + 30.0, &fd(12.0), GREEN, "center", None, 0.0); }
            c.font(&fb(13.0, 600));
            let lines = wrap(c, "Every item raises your HIGH. Hit 100 and you are GREENED OUT: dizzy for 2 seconds, wide open. Psychedelics hit hard; Adderall barely moves it.", 320.0);
            for (k, ln) in lines.iter().take(5).enumerate() { txt(c, ln, 908.0, 318.0 + k as f32 * 18.0, &fb(13.0, 600), "#e7e9ee", "left", None, 0.0); }
            panel(c, 660.0, 458.0, 580.0, 158.0, PanelO { skew: 18.0, accent: vec![MAGENTA], ..Default::default() });
            txt(c, "FINISHERS", 690.0, 486.0, &fd(14.0), MAGENTA, "left", None, 0.0);
            let lead = "Win the deciding round, pick a drug with ← → and input";
            txt(c, lead, 690.0, 522.0, &fb(14.0, 600), "#e7e9ee", "left", None, 0.0);
            c.font(&fb(14.0, 600));
            let kx = 690.0 + c.measure(lead) + 10.0;
            key_row(c, &["↓", "↓", "E"], kx, 522.0, 26.0);
            txt(c, "Every item has its own finisher. Alcohol is the only thing that blacks you out.", 690.0, 558.0, &fb(14.0, 600), "#e7e9ee", "left", None, 0.0);
        }
        self.menu_item(c, 40.0, 640.0, 200.0, 46.0, "BACK", true, 1.0, 20.0);
        self.ui.add_hit(40.0, 640.0, 200.0, 46.0, None, Some(Act::ToTitle), false);
        txt(c, "← → PAGES   •   ENTER / ESC — BACK", 262.0, 663.0, &fb(13.0, 600), "#8a8f98", "left", None, 0.0);
    }

    // ---------------------------------------------------------------- ROSTER
    fn draw_roster(&mut self, c: &mut Ctx) {
        self.backdrop(c, 0.66);
        self.header(c, "THE ROSTER", "THE 20 MOST POWERFUL PEOPLE ON EARTH. ONE MAN CAVE. ONE MAYOR.");
        let lad = roster::ladder();
        let def_at = |i: usize| -> Option<&'static Def> { if i == 0 { Some(player_def()) } else { lad.get(i - 1) } };
        if self.ui.roster_sel > 20 { self.ui.roster_sel = 0; }
        let t = self.t;
        for i in 0..21 {
            let def = def_at(i);
            let (col, row) = (i % 7, i / 7);
            let (s, x, y) = (112.0, 40.0 + col as f32 * 120.0, 112.0 + row as f32 * 152.0);
            let locked = i > 0 && (i - 1) > self.best;
            let sel = i == self.ui.roster_sel;
            let a = ease_out_cubic(clamp((self.state_t - i as f32 * 0.02) / 0.3, 0.0, 1.0));
            c.save(); c.global_alpha(a); c.translate(0.0, (1.0 - a) * 20.0);
            self.ui.portrait_box(c, def, x, y, s, locked || def.is_none(), if sel { MAGENTA } else { "rgba(255,255,255,0.16)" }, if sel { 3.0 } else { 2.0 });
            c.fill_style(if sel { MAGENTA } else { "#15171d" }); c.fill_rect(x - 2.0, y + s, s + 4.0, 26.0);
            let nm = short_name(def);
            let fz = fit_size(c, &nm, s - 8.0, 13.0, 8.0, &fd_fn);
            txt(c, &nm, x + s / 2.0, y + s + 13.0, &fd(fz), if sel { NIGHT } else if locked { "#8a8f98" } else { "#ffffff" }, "center", None, 0.0);
            let badge = if i == 0 { "YOU".to_string() } else { format!("#{i}") };
            c.font(&fd(11.0));
            let bw = c.measure(&badge) + 10.0;
            c.fill_style(if i == 0 { BLUE } else { "rgba(0,0,0,0.7)" }); c.fill_rect(x, y, bw, 18.0);
            txt(c, &badge, x + 5.0, y + 10.0, &fd(11.0), "#fff", "left", None, 0.0);
            if sel {
                c.save(); c.shadow_color(MAGENTA); c.shadow_blur(16.0 + 6.0 * (t * 6.0).sin());
                c.stroke_style(MAGENTA); c.line_width(3.0); c.stroke_rect(x - 3.0, y - 3.0, s + 6.0, s + 31.0); c.restore();
            }
            c.restore();
            self.ui.add_hit(x, y, s, s + 26.0, Some(Sel::Roster(i)), None, true);
        }
        let rs = self.ui.roster_sel;
        let def = def_at(rs);
        let locked = rs > 0 && (rs - 1) > self.best;
        let (px, pw) = (896.0, 356.0);
        panel(c, px, 100.0, pw, 590.0, PanelO { accent: flag_cols(def), ..Default::default() });
        let Some(d) = def else { return };
        let cx = px + pw / 2.0;
        self.ui.portrait_box(c, def, cx - 90.0, 120.0, 180.0, locked, YELLOW, 2.0);
        let mut y = 326.0;
        let nm = d.name.to_uppercase();
        let nfs = fit_size(c, &nm, pw - 30.0, 24.0, 12.0, &fd_fn);
        txt(c, &nm, cx, y, &fd(nfs), "#ffffff", "center", Some("rgba(0,0,0,0.7)"), 4.0);
        y += 26.0;
        c.font(&fb(15.0, 600));
        for ln in wrap(c, d.title, pw - 40.0).iter().take(2) { txt(c, ln, cx, y, &fb(15.0, 600), "#cfd3da", "center", None, 0.0); y += 19.0; }
        y += 6.0;
        draw_flag(c, &flag_cols(def), cx - 60.0, y, 120.0, 22.0, false);
        y += 36.0;
        txt(c, d.country, cx, y, &fb(14.0, 600), "#aeb4bd", "center", None, 0.0);
        y += 26.0;
        c.font(&fbi(15.0));
        let bio = if locked { format!("LOCKED — reach rung {rs} on the ladder to scout this one.") } else { d.bio.to_string() };
        for ln in wrap(c, &bio, pw - 40.0).iter().take(4) { txt(c, ln, cx, y, &fbi(15.0), if locked { "#ff8bd8" } else { "#e8e3d0" }, "center", None, 0.0); y += 20.0; }
        y += 10.0;
        if !locked {
            let st = if d.style.is_empty() { "BALANCED".to_string() } else { d.style.to_uppercase() };
            c.font(&fd(13.0));
            let cw = c.measure(&st) + 22.0;
            chip(c, &st, cx - cw / 2.0, y, style_col(d.style), NIGHT);
            y += 30.0;
            let moves = [("U", d.specials.first().map(|s| s.name)), ("S+U", d.specials.get(1).map(|s| s.name)), ("I", Some(d.sup.name))];
            for (k, m) in moves {
                let Some(m) = m.filter(|m| !m.is_empty()) else { continue };
                let kw = keycap(c, k, px + 22.0, y, 22.0);
                let fz = fit_size(c, m, pw - 60.0 - kw, 14.0, 9.0, &fb6);
                txt(c, m, px + 30.0 + kw, y, &fb(fz, 600), "#e7e9ee", "left", None, 0.0);
                y += 28.0;
            }
            if !d.favorite.is_empty() && y < 668.0 {
                item_icon(c, d.favorite, px + 36.0, y + 6.0, 26.0, t);
                txt(c, &format!("FAVORITE STASH: {}", stash::item(d.favorite).name.to_uppercase()), px + 56.0, y + 6.0, &fd(11.0), ORANGE, "left", None, 0.0);
            }
        }
        self.menu_item(c, 40.0, 610.0, 200.0, 46.0, "BACK", true, 1.0, 20.0);
        self.ui.add_hit(40.0, 610.0, 200.0, 46.0, None, Some(Act::ToTitle), false);
        txt(c, "← → ↑ ↓ / CLICK BROWSE    ESC BACK", 262.0, 633.0, &fb(13.0, 600), "#8a8f98", "left", None, 0.0);
    }

    // ---------------------------------------------------------------- LADDER
    fn rung_y(&self, i: f32) -> f32 { LAD_CY - (i - self.ui.lad_scroll) * RUNG_STEP }
    fn draw_rung(&mut self, c: &mut Ctx, def: &'static Def, i: usize, cy: f32) {
        let idx = self.ladder_index;
        let (cur, beaten, boss) = (i == idx, i < idx, i == 19);
        let locked = i > self.best.max(idx) && !boss;
        let (x, y) = (RUNG_X, cy - RUNG_H / 2.0);
        c.fill_style("#4a4f58"); c.fill_rect(150.0, cy - 6.0, 370.0, 12.0);
        c.fill_style("rgba(255,255,255,0.15)"); c.fill_rect(150.0, cy - 6.0, 370.0, 3.0);
        if cur {
            c.save(); c.shadow_color(YELLOW); c.shadow_blur(18.0 + 8.0 * (self.t * 5.0).sin());
            slant(c, x, y, RUNG_W, RUNG_H, 14.0); c.fill_style(YELLOW); c.fill(); c.restore();
        }
        panel(c, x, y, RUNG_W, RUNG_H, PanelO {
            skew: 14.0,
            top: if cur { "rgba(70,60,20,0.97)" } else if boss { "rgba(60,46,10,0.95)" } else { "rgba(34,37,44,0.95)" },
            bottom: if cur { "rgba(30,26,8,0.97)" } else { "rgba(14,16,22,0.95)" },
            stroke: if cur { YELLOW } else if boss { GOLD } else { "rgba(255,255,255,0.16)" }, lw: if cur || boss { 3.0 } else { 2.0 }, accent: vec![],
        });
        txt(c, &format!("#{}", i + 1), x + 32.0, cy, &fd(19.0), if cur { YELLOW } else if boss { GOLD } else { "#9aa0aa" }, "center", None, 0.0);
        self.ui.portrait_box(c, Some(def), x + 56.0, cy - 31.0, 62.0, locked, if cur { YELLOW } else { "rgba(255,255,255,0.2)" }, 2.0);
        let nm = short_name(Some(def));
        let fz = fit_size(c, &nm, 170.0, 19.0, 10.0, &fd_fn);
        txt(c, &nm, x + 130.0, cy - 10.0, &fd(fz), if locked { "#8a8f98" } else { "#ffffff" }, "left", Some("rgba(0,0,0,0.6)"), 3.0);
        let tz = fit_size(c, def.title, 190.0, 12.0, 8.0, &fb6);
        txt(c, def.title, x + 130.0, cy + 14.0, &fb(tz, 600), if locked { "#6b707a" } else { "#b9bec7" }, "left", None, 0.0);
        if boss {
            c.font(&fd(11.0));
            let bw = c.measure("FINAL BOSS") + 16.0;
            slant(c, x + RUNG_W - bw - 12.0, y - 10.0, bw, 20.0, 6.0); c.fill_style(MAGENTA); c.fill();
            txt(c, "FINAL BOSS", x + RUNG_W - 12.0 - bw / 2.0 - 3.0, y, &fd(11.0), "#fff", "center", None, 0.0);
        }
        if beaten {
            c.fill_style("rgba(0,0,0,0.38)"); slant(c, x, y, RUNG_W, RUNG_H, 14.0); c.fill();
            let fresh = self.ui.lad_from_victory && i + 1 == idx;
            let st = if fresh { clamp((self.ui.climb_t - 1.1) / 0.25, 0.0, 1.0) } else { 1.0 };
            if st > 0.0 {
                let g = self.greened.contains(&i);
                stamp(c, if g { "GREENED" } else { "BEAT" }, x + RUNG_W - 66.0, cy, if g { GREEN } else { "#ff4d6d" }, lerp(2.6, 1.0, ease_out_cubic(st)), st);
            }
        }
    }
    fn draw_ladder(&mut self, c: &mut Ctx) {
        self.backdrop(c, 0.55);
        self.header(c, "THE LADDER", "BEAT ALL 20. THE TOP FLOOR HAS THE GOOD COUCH.");
        let lad = roster::ladder();
        let idx = self.ladder_index;
        c.save();
        c.begin_path(); c.rect(20.0, 100.0, 570.0, H - 100.0); c.clip();
        for rx in [150.0, 520.0] {
            c.fill_style(lin(rx - 9.0, 0.0, rx + 9.0, 0.0).stop(0.0, "#2a2d33").stop(0.45, "#9aa0aa").stop(1.0, "#2a2d33"));
            c.fill_rect(rx - 9.0, 100.0, 18.0, H);
        }
        let top_y = self.rung_y(19.0) - 86.0;
        if top_y > 60.0 {
            c.fill_style("rgba(13,15,20,0.9)"); c.fill_rect(140.0, 100.0, 390.0, (top_y - 60.0).max(0.0));
            crown(c, 335.0, top_y - 4.0, 1.1);
            self.ui.glow(c, "THE TOP FLOOR", 335.0, top_y + 36.0, 22.0, GOLD, ORANGE, gblur(10.0));
        }
        for (i, d) in lad.iter().enumerate() {
            let y = self.rung_y(i as f32);
            if !(40.0..=H + 60.0).contains(&y) { continue; }
            self.draw_rung(c, d, i, y);
        }
        let pd = player_def();
        let hop = if self.ui.climb_landed { 0.0 } else { (self.ui.climb_t * 9.0).sin().abs() * 10.0 };
        let cyy = LAD_CY - (self.ui.climb_pos - self.ui.lad_scroll) * RUNG_STEP - hop + (self.t * 3.0).sin() * 3.0;
        c.save(); c.shadow_color(BLUE); c.shadow_blur(18.0);
        c.fill_style(BLUE); c.begin_path(); c.circle(80.0, cyy, 44.0); c.fill();
        c.restore();
        c.save(); c.begin_path(); c.circle(80.0, cyy, 40.0); c.clip();
        c.fill_style("#0b0c10"); c.fill_rect(40.0, cyy - 40.0, 80.0, 80.0);
        self.ui.portrait_at(c, Some(pd), 40.0, cyy - 40.0, 80.0, 1.0, false);
        c.restore();
        c.fill_style(BLUE); c.begin_path(); c.move_to(124.0, cyy - 10.0); c.line_to(142.0, cyy); c.line_to(124.0, cyy + 10.0); c.close_path(); c.fill();
        chip(c, "YOU", 56.0, cyy + 54.0, BLUE, "#fff");
        c.restore();
        c.fill_style(lin(0.0, 100.0, 0.0, 150.0).stop(0.0, "rgba(8,9,13,0.9)").stop(1.0, "rgba(8,9,13,0)")); c.fill_rect(20.0, 100.0, 570.0, 50.0);
        c.fill_style(lin(0.0, H - 60.0, 0.0, H).stop(0.0, "rgba(8,9,13,0)").stop(1.0, "rgba(8,9,13,0.9)")); c.fill_rect(20.0, H - 60.0, 570.0, 60.0);

        let def = lad.get(idx).or(self.opponent);
        self.draw_ladder_info(c, def, idx);
        let ba = clamp((self.state_t - 0.2) / 0.3, 0.0, 1.0);
        self.menu_item(c, 640.0, 656.0, 260.0, 46.0, "FIGHT ▶", true, ba, 22.0);
        self.ui.add_hit(640.0, 656.0, 260.0, 46.0, None, Some(Act::ToVersus), false);
        self.menu_item(c, 920.0, 656.0, 150.0, 46.0, "BACK", false, ba, 18.0);
        self.ui.add_hit(920.0, 656.0, 150.0, 46.0, None, Some(Act::ToTitle), false);
        txt(c, "ENTER — FIGHT   ESC — TITLE", 1086.0, 666.0, &fb(12.0, 600), "#8a8f98", "left", None, 0.0);
    }
    fn draw_ladder_info(&mut self, c: &mut Ctx, def: Option<&'static Def>, idx: usize) {
        let x0 = 630.0;
        let a = ease_out_cubic(clamp(self.state_t / 0.4, 0.0, 1.0));
        c.save(); c.global_alpha(a); c.translate((1.0 - a) * 60.0, 0.0);
        panel(c, 600.0, 100.0, 650.0, 540.0, PanelO { skew: 20.0, accent: flag_cols(def), ..Default::default() });
        let Some(d) = def else { c.restore(); return };
        let fc = flag_cols(def)[0];
        c.fill_style(rad(1128.0, 600.0, 10.0, 1128.0, 520.0, 240.0).stop(0.0, rgba_h(fc, 0.35)).stop(1.0, "rgba(0,0,0,0)"));
        c.fill_rect(980.0, 280.0, 270.0, 360.0);
        shadow_ellipse(c, 1128.0, 628.0, 80.0, 12.0, 0.5);
        fighter(c, def, "idle", 1128.0, 628.0, 1.2, -1.0, DrawOpts::default(), self.t % 1.0, self.t);
        bubble(c, 1004.0, 112.0, 232.0, d.quotes.intro, BubbleO { size: 14.0, tail: Some((1110.0, 300.0)), ..Default::default() });
        txt(c, &format!("RUNG {} OF 20", idx + 1), x0, 134.0, &fd(18.0), ORANGE, "left", None, 0.0);
        if idx == 19 { chip(c, "FINAL BOSS", x0 + 196.0, 134.0, MAGENTA, "#fff"); }
        let nm = d.name.to_uppercase();
        let nfs = fit_size(c, &nm, 360.0, 34.0, 14.0, &fd_fn);
        txt(c, &nm, x0, 176.0, &fd(nfs), "#ffffff", "left", Some("rgba(0,0,0,0.7)"), 5.0);
        let tz = fit_size(c, d.title, 360.0, 17.0, 10.0, &fb6);
        txt(c, d.title, x0, 210.0, &fb(tz, 600), "#cfd3da", "left", None, 0.0);
        draw_flag(c, &flag_cols(def), x0, 230.0, 64.0, 24.0, false);
        txt(c, d.country, x0 + 76.0, 243.0, &fb(15.0, 600), "#aeb4bd", "left", None, 0.0);
        c.font(&fbi(16.0));
        for (i, ln) in wrap(c, d.bio, 360.0).iter().take(3).enumerate() { txt(c, ln, x0, 284.0 + i as f32 * 22.0, &fbi(16.0), "#e8e3d0", "left", None, 0.0); }
        txt(c, "STYLE", x0, 366.0, &fd(12.0), "#8a8f98", "left", None, 0.0);
        let st = if d.style.is_empty() { "BALANCED".to_string() } else { d.style.to_uppercase() };
        chip(c, &st, x0 + 76.0, 366.0, style_col(d.style), NIGHT);
        txt(c, "THREAT", x0, 400.0, &fd(12.0), "#8a8f98", "left", None, 0.0);
        let filled = (idx + 2) / 2;
        for k in 0..10 {
            let px = x0 + 80.0 + k as f32 * 28.0;
            slant(c, px, 393.0, 24.0, 14.0, 5.0);
            if k < filled { c.fill_style(mix(GREEN, "#ff3b3b", k as f32 / 9.0)); } else { c.fill_style("rgba(255,255,255,0.08)"); }
            c.fill();
            c.stroke_style("rgba(255,255,255,0.25)"); c.line_width(1.0); c.stroke();
        }
        for (i, (lab, v)) in [("HP", d.stats.hp), ("POWER", d.stats.power), ("SPEED", d.stats.speed)].iter().enumerate() {
            let y = 432.0 + i as f32 * 26.0;
            txt(c, lab, x0, y, &fd(12.0), "#8a8f98", "left", None, 0.0);
            c.fill_style("rgba(255,255,255,0.08)"); c.fill_rect(x0 + 80.0, y - 6.0, 270.0, 12.0);
            let f = clamp((v - 0.7) / 0.7, 0.06, 1.0);
            c.fill_style(lin(x0 + 80.0, 0.0, x0 + 350.0, 0.0).stop(0.0, BLUE).stop(1.0, MAGENTA));
            c.fill_rect(x0 + 80.0, y - 6.0, 270.0 * f, 12.0);
        }
        let moves = [("U", d.specials.first().map(|s| s.name)), ("S+U", d.specials.get(1).map(|s| s.name)), ("I", Some(d.sup.name))];
        let mut y = 524.0;
        for (k, m) in moves {
            let Some(m) = m.filter(|m| !m.is_empty()) else { continue };
            let kw = keycap(c, k, x0, y, 22.0);
            let fz = fit_size(c, m, 330.0 - kw, 15.0, 9.0, &fb6);
            txt(c, m, x0 + kw + 10.0, y, &fb(fz, 600), "#e7e9ee", "left", None, 0.0);
            y += 30.0;
        }
        if !d.favorite.is_empty() {
            item_icon(c, d.favorite, x0 + 12.0, 616.0, 24.0, self.t);
            txt(c, &format!("FAVORITE STASH: {}", stash::item(d.favorite).name.to_uppercase()), x0 + 30.0, 616.0, &fd(11.0), ORANGE, "left", None, 0.0);
        }
        c.restore();
    }

    // ---------------------------------------------------------------- VERSUS
    fn draw_versus(&mut self, c: &mut Ctx) {
        let pd = Some(player_def()); let od = self.opponent;
        let t = self.state_t;
        let a = ease_out_cubic(clamp(t / 0.45, 0.0, 1.0));
        c.fill_style(NIGHT); c.fill_rect(0.0, 0.0, W, H);
        let off = (1.0 - a) * 760.0;
        let halves: [(Option<&'static Def>, [(f32, f32); 4], f32, f32, f32); 2] = [
            (pd, [(0.0, 0.0), (720.0, 0.0), (560.0, H), (0.0, H)], -off, 300.0, 1.0),
            (od, [(720.0, 0.0), (W, 0.0), (W, H), (560.0, H)], off, 980.0, -1.0),
        ];
        for (k, (def, poly, dx, fx, face)) in halves.iter().enumerate() {
            c.save(); c.translate(*dx, 0.0);
            c.begin_path(); for (i, p) in poly.iter().enumerate() { if i == 0 { c.move_to(p.0, p.1); } else { c.line_to(p.0, p.1); } } c.close_path(); c.clip();
            let bx = if k == 0 { 0.0 } else { 560.0 };
            draw_flag(c, &flag_cols(*def), bx, 0.0, 720.0, H, false);
            c.fill_style(lin(0.0, 0.0, 0.0, H).stop(0.0, "rgba(8,9,13,0.55)").stop(0.6, "rgba(8,9,13,0.7)").stop(1.0, "rgba(8,9,13,0.92)"));
            c.fill_rect(bx, 0.0, 720.0, H);
            c.stroke_style("rgba(255,255,255,0.07)"); c.line_width(3.0);
            for i in 0..16 {
                let sp = if k == 1 { -420.0 } else { 420.0 };
                let ly = ((i as f32 * 53.0 + self.t * sp) % (H + 80.0) + H + 80.0) % (H + 80.0) - 40.0;
                c.begin_path(); c.move_to(bx, ly); c.line_to(bx + 720.0, ly - 60.0); c.stroke();
            }
            c.fill_style(rad(*fx, 560.0, 20.0, *fx, 460.0, 360.0).stop(0.0, "rgba(255,255,255,0.18)").stop(1.0, "rgba(255,255,255,0)"));
            c.fill_rect(bx, 0.0, 720.0, H);
            shadow_ellipse(c, *fx, 650.0, 130.0, 18.0, 0.55);
            fighter(c, *def, "intro", *fx, 650.0, 1.85, *face, DrawOpts::default(), clamp(t / 1.6, 0.0, 1.0), self.t);
            c.restore();
        }
        c.save(); c.shadow_color("#ffffff"); c.shadow_blur(20.0); c.stroke_style("#ffffff"); c.line_width(5.0 * a);
        c.begin_path(); c.move_to(720.0, 0.0); c.line_to(560.0, H); c.stroke(); c.restore();
        slant(c, W / 2.0 - 170.0, 14.0, 340.0, 40.0, 14.0); c.fill_style("rgba(13,15,20,0.9)"); c.fill();
        c.stroke_style(YELLOW); c.line_width(2.0); c.stroke();
        let top = if self.versus { "LAN MATCH".to_string() } else { format!("RUNG {} OF 20", self.ladder_index + 1) };
        txt(c, &top, W / 2.0, 35.0, &fd(20.0), YELLOW, "center", None, 0.0);
        for (def, left) in [(pd, true), (od, false)] {
            let Some(d) = def else { continue };
            let (x, w) = (if left { -20.0 } else { 720.0 }, 580.0);
            c.save(); c.translate(if left { -off } else { off }, 0.0);
            slant(c, x, 600.0, w, 84.0, 24.0);
            let col = if left { BLUE } else { flag_cols(def)[0] };
            let (o0, o1): (f32, f32) = if left { (0.0, 1.0) } else { (1.0, 0.0) };
            c.fill_style(lin(x, 0.0, x + w, 0.0).stop(o0.min(o1), if left { rgba_h(col, 0.95) } else { rgba(13.0, 15.0, 20.0, 0.95) }).stop(o0.max(o1), if left { rgba(13.0, 15.0, 20.0, 0.95) } else { rgba_h(col, 0.95) }));
            c.fill();
            c.stroke_style("rgba(255,255,255,0.5)"); c.line_width(2.0); c.stroke();
            let nm = d.name.to_uppercase();
            let fs = fit_size(c, &nm, 500.0, 34.0, 14.0, &fd_fn);
            let tx = if left { 40.0 } else { W - 40.0 };
            let al = if left { "left" } else { "right" };
            txt(c, &nm, tx, 632.0, &fd(fs), "#ffffff", al, Some("rgba(0,0,0,0.7)"), 5.0);
            let tz = fit_size(c, d.title, 500.0, 16.0, 10.0, &fb6);
            txt(c, d.title, tx, 664.0, &fb(tz, 600), "#e6e9ef", al, None, 0.0);
            c.restore();
        }
        let qa = clamp((t - 0.8) / 0.3, 0.0, 1.0);
        if qa > 0.0 {
            if let Some(p) = pd { bubble(c, 40.0, 72.0, 440.0, p.quotes.intro, BubbleO { alpha: qa, who: &short_name(pd), accent: Some(BLUE), tail: Some((300.0, 220.0)), ..Default::default() }); }
            if let Some(o) = od {
                let fc = flag_cols(od)[0];
                let acc = if fc.eq_ignore_ascii_case("#ffffff") { MAGENTA } else { fc };
                bubble(c, W - 480.0, 72.0, 440.0, o.quotes.intro, BubbleO { alpha: qa, who: &short_name(od), accent: Some(acc), tail: Some((980.0, 220.0)), ..Default::default() });
            }
        }
        let vt = clamp((t - 0.4) / 0.3, 0.0, 1.0);
        if vt > 0.0 {
            let s = lerp(3.0, 1.0, ease_out_back(vt)); let pulse = 1.0 + (self.t * 6.0).sin() * 0.03;
            self.ui.glow(c, "VS", 640.0, 380.0, 150.0, YELLOW, MAGENTA, GlowO { scale: s * pulse, blur: Some(40.0), ..Default::default() });
        }
        let fl = t - 0.7;
        if fl > 0.0 && fl < 0.18 { c.fill_style(rgba(255.0, 255.0, 255.0, 0.6 * (1.0 - fl / 0.18))); c.fill_rect(0.0, 0.0, W, H); }
        if !self.versus {
            let pr = clamp(t / 3.2, 0.0, 1.0);
            c.fill_style("rgba(0,0,0,0.6)"); c.fill_rect(W / 2.0 - 150.0, 700.0, 300.0, 6.0);
            c.fill_style(GREEN); c.fill_rect(W / 2.0 - 150.0, 700.0, 300.0 * pr, 6.0);
            if t > 0.6 && (self.t * 6.0).sin() > -0.3 { txt(c, "ENTER / CLICK TO FIGHT", W / 2.0, 588.0, &fd(14.0), "#ffffff", "center", Some("rgba(0,0,0,0.8)"), 4.0); }
        }
    }

    // ---------------------------------------------------------------- VICTORY / DEFEAT / CHAMPION
    fn draw_victory(&mut self, c: &mut Ctx) {
        self.backdrop(c, 0.45);
        let od = self.opponent; let pd = Some(player_def());
        let res = self.last_result.unwrap_or_default();
        let t = self.state_t;
        rays(c, 330.0, 420.0, 520.0, 18, self.t * 0.15, GOLD, 0.28);
        self.ui.draw_wisps(c);
        shadow_ellipse(c, 330.0, 690.0, 130.0, 18.0, 0.5);
        fighter(c, pd, "victory", 330.0, 690.0, 1.75, 1.0, DrawOpts::default(), (self.t % 1.5) / 1.5, self.t);
        shadow_ellipse(c, 1000.0, 690.0, 150.0, 16.0, 0.4);
        fighter(c, od, if res.greenout { "greenout" } else { "ko" }, 1000.0, 690.0, 1.25, -1.0, DrawOpts { green: if res.greenout { 0.6 } else { 0.0 }, ..Default::default() }, 1.0, self.t);
        let ya = clamp(t / 0.35, 0.0, 1.0);
        self.ui.glow(c, "YOU WIN", 640.0, 100.0, 104.0, YELLOW, ORANGE, GlowO { scale: lerp(2.4, 1.0, ease_out_back(ya)), alpha: ya, blur: Some(30.0), ..Default::default() });
        let mut badges = vec![];
        if res.greenout { badges.push(("GREENOUT", GREEN)); }
        if res.spotless { badges.push(("SPOTLESS SESH", MAGENTA)); }
        let mut bx = 640.0 - (badges.len() as f32 - 1.0) * 130.0;
        for (i, (lab, col)) in badges.iter().enumerate() {
            let bt = clamp((t - 0.45 - i as f32 * 0.25) / 0.22, 0.0, 1.0);
            if bt > 0.0 {
                let s = lerp(2.2, 1.0, ease_out_cubic(bt));
                c.save(); c.translate(bx, 182.0); c.rotate(-0.06); c.scale(s, s); c.global_alpha(bt);
                c.font(&fd(22.0));
                let w = c.measure(lab) + 40.0;
                c.shadow_color(*col); c.shadow_blur(18.0);
                slant(c, -w / 2.0, -22.0, w, 44.0, 12.0); c.fill_style("rgba(10,11,15,0.9)"); c.fill();
                c.shadow_blur(0.0); c.stroke_style(*col); c.line_width(3.0); c.stroke();
                txt(c, lab, 0.0, 1.0, &fd(22.0), *col, "center", None, 0.0);
                c.restore();
            }
            bx += 260.0;
        }
        let qa = clamp((t - 0.6) / 0.3, 0.0, 1.0);
        bubble(c, 460.0, 250.0, 420.0, player_def().quotes.win, BubbleO { alpha: qa, who: &short_name(pd), accent: Some(BLUE), tail: Some((400.0, 300.0)), ..Default::default() });
        if let Some(o) = od { bubble(c, 790.0, 400.0, 440.0, o.quotes.lose, BubbleO { alpha: clamp((t - 0.9) / 0.3, 0.0, 1.0), who: &short_name(od), accent: Some(MAGENTA), tail: Some((990.0, 560.0)), ..Default::default() }); }
        let na = clamp((t - 1.0) / 0.3, 0.0, 1.0);
        c.save(); c.global_alpha(na);
        panel(c, 470.0, 560.0, 340.0, 92.0, PanelO { skew: 16.0, accent: vec![YELLOW], ..Default::default() });
        if self.ladder_index >= 19 {
            crown(c, 520.0, 606.0, 0.8);
            txt(c, "NEXT: THE CROWN", 556.0, 594.0, &fd(20.0), GOLD, "left", None, 0.0);
            txt(c, "One more confirm to claim the mancave", 556.0, 622.0, &fb(13.0, 600), "#cfd3da", "left", None, 0.0);
        } else {
            let nd = roster::ladder().get(self.ladder_index + 1);
            if nd.is_some() { self.ui.portrait_box(c, nd, 490.0, 572.0, 68.0, false, YELLOW, 2.0); }
            let nn = format!("NEXT: {}", short_name(nd));
            let fz = fit_size(c, &nn, 220.0, 20.0, 11.0, &fd_fn);
            txt(c, &nn, 574.0, 596.0, &fd(fz), "#ffffff", "left", None, 0.0);
            txt(c, &format!("RUNG {} OF 20", self.ladder_index + 2), 574.0, 624.0, &fb(13.0, 600), ORANGE, "left", None, 0.0);
        }
        c.restore();
        if t > 0.9 && (self.t * 6.0).sin() > -0.3 { txt(c, "ENTER / CLICK — KEEP CLIMBING", 640.0, 680.0, &fd(15.0), "#ffffff", "center", Some("rgba(0,0,0,0.8)"), 4.0); }
    }
    fn draw_defeat(&mut self, c: &mut Ctx) {
        self.backdrop(c, 0.55);
        c.fill_style("rgba(120,0,40,0.18)"); c.fill_rect(0.0, 0.0, W, H);
        let od = self.opponent; let pd = Some(player_def());
        let t = self.state_t;
        shadow_ellipse(c, 960.0, 682.0, 130.0, 18.0, 0.5);
        fighter(c, od, "victory", 960.0, 682.0, 1.7, -1.0, DrawOpts::default(), (self.t % 1.5) / 1.5, self.t);
        shadow_ellipse(c, 330.0, 682.0, 150.0, 14.0, 0.4);
        fighter(c, pd, "ko", 330.0, 682.0, 1.35, 1.0, DrawOpts { alpha: 0.95, ..Default::default() }, 1.0, self.t);
        let ha = clamp(t / 0.35, 0.0, 1.0);
        self.ui.glow(c, "YOU GOT SMOKED", 640.0, 86.0, 80.0, RED, MAGENTA, GlowO { scale: lerp(2.0, 1.0, ease_out_back(ha)), alpha: ha, blur: Some(26.0), ..Default::default() });
        if let Some(o) = od {
            txt(c, &format!("{} HOLDS RUNG {}", o.name.to_uppercase(), self.ladder_index + 1), 640.0, 146.0, &fd(16.0), "#e6e9ef", "center", Some("rgba(0,0,0,0.7)"), 4.0);
            bubble(c, 700.0, 182.0, 520.0, o.quotes.win, BubbleO { alpha: clamp((t - 0.4) / 0.3, 0.0, 1.0), who: &short_name(od), accent: Some(MAGENTA), tail: Some((940.0, 300.0)), ..Default::default() });
        }
        if self.ui.defeat_sel > 2 { self.ui.defeat_sel = 0; }
        for (i, lab) in DEFEAT_ITEMS.iter().enumerate() {
            let y = 290.0 + i as f32 * 66.0;
            let a = ease_out_cubic(clamp((t - 0.3 - i as f32 * 0.08) / 0.3, 0.0, 1.0));
            self.menu_item(c, 110.0 - (1.0 - a) * 80.0, y, 400.0, 52.0, lab, i == self.ui.defeat_sel, a, 22.0);
            self.ui.add_hit(110.0, y, 400.0, 52.0, Some(Sel::Defeat(i)), Some(Act::Defeat(i)), true);
        }
    }
    fn draw_champion(&mut self, c: &mut Ctx) {
        self.backdrop(c, 0.4);
        let t = self.state_t;
        rays(c, 640.0, 380.0, 760.0, 24, self.t * 0.12, GOLD, 0.35);
        self.ui.draw_wisps(c);
        let lad = roster::ladder();
        for row in 0..2 {
            for (k, d) in lad.iter().enumerate().take(20) {
                let left = k < 10; let j = k % 10;
                if (if j < 5 { 0 } else { 1 }) != row { continue; }
                let off = 70.0 + (j % 5) as f32 * 104.0 + row as f32 * 46.0;
                let x = if left { off } else { W - off };
                let (y, sc) = if row == 0 { (520.0, 0.42) } else { (662.0, 0.5) };
                fighter(c, Some(d), "greenout", x, y, sc, if left { 1.0 } else { -1.0 }, DrawOpts { green: 0.5, shadow: true, ..Default::default() }, 1.0, self.t);
            }
        }
        let pa = ease_out_cubic(clamp(t / 0.6, 0.0, 1.0));
        shadow_ellipse(c, 640.0, 662.0, 140.0, 18.0, 0.5);
        fighter(c, Some(player_def()), "victory", 640.0, 662.0 + (1.0 - pa) * 40.0, 1.7, 1.0, DrawOpts { alpha: pa, ..Default::default() }, (self.t % 1.5) / 1.5, self.t);
        crown(c, 640.0, 662.0 - 1.7 * 230.0 - 30.0 + (self.t * 3.0).sin() * 5.0, 1.2);
        self.ui.draw_confetti(c);
        let ta = clamp(t / 0.4, 0.0, 1.0);
        self.ui.glow(c, "MAYOR OF THE MANCAVE", 640.0, 74.0, 58.0, GOLD, ORANGE, GlowO { scale: lerp(2.0, 1.0, ease_out_back(ta)), alpha: ta, blur: Some(24.0), ..Default::default() });
        txt(c, "ALL 20 LEADERS GREENED OUT. THE LADDER IS YOURS.", 640.0, 128.0, &fd(18.0), "#ffffff", "center", Some("rgba(0,0,0,0.8)"), 5.0);
        if t > 2.0 && (self.t * 5.0).sin() > -0.3 { txt(c, "ENTER / CLICK — BACK TO TITLE", 640.0, 162.0, &fd(14.0), GREEN, "center", Some("rgba(0,0,0,0.8)"), 4.0); }
        txt(c, "HIGH OFFICE — a parody fighting game. No leaders were harmed; they are all just napping.", 640.0, H - 10.0, &fb(12.0, 600), "rgba(230,233,239,0.75)", "center", Some("rgba(0,0,0,0.7)"), 3.0);
    }

    // ---------------------------------------------------------------- HUD
    fn health_bar(&self, c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, sk: f32, frac: f32, trail: f32) {
        slant(c, x - 4.0, y - 4.0, w + 8.0, h + 8.0, sk + 2.0); c.fill_style("#0b0c10"); c.fill();
        c.save();
        slant(c, x, y, w, h, sk); c.fill_style("#2a0c12"); c.fill(); c.clip();
        let (fx, tx) = (x + w * (1.0 - frac), x + w * (1.0 - trail));
        if trail > frac { c.fill_style("#fff0b3"); c.fill_rect(tx, y, fx - tx, h); }
        if frac < 0.25 {
            let p = 0.5 + 0.5 * (self.t * 10.0).sin();
            c.fill_style(lin(0.0, y, 0.0, y + h).stop(0.0, mix("#ffb37a", "#ff8a5c", p)).stop(1.0, mix("#d83a1c", "#a3160a", p)));
        } else {
            c.fill_style(lin(0.0, y, 0.0, y + h).stop(0.0, "#fff27a").stop(0.5, YELLOW).stop(1.0, "#c98d00"));
        }
        c.fill_rect(fx, y, x + w - fx + sk, h);
        c.fill_style("rgba(255,255,255,0.22)"); c.fill_rect(x, y + 3.0, w, h * 0.26);
        c.fill_style("rgba(0,0,0,0.22)");
        for k in 1..10 { c.fill_rect(x + w * k as f32 / 10.0 - 1.0, y, 2.0, h); }
        c.restore();
        slant(c, x, y, w, h, sk); c.stroke_style("rgba(255,255,255,0.7)"); c.line_width(2.0); c.stroke();
    }
    fn high_gauge(&self, c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, high: f32) {
        let v = clamp(high / 100.0, 0.0, 1.0);
        slant(c, x - 2.0, y - 2.0, w + 4.0, h + 4.0, 7.0); c.fill_style("#0b0c10"); c.fill();
        c.save(); slant(c, x, y, w, h, 6.0); c.clip();
        c.fill_style("rgba(255,59,59,0.22)"); c.fill_rect(x + w * 0.85, y, w * 0.15, h);
        let col = if v >= 0.85 { mix(GREEN, "#ff3b3b", 0.5 + 0.5 * (self.t * 16.0).sin()) } else if v >= 0.7 { mix(GREEN, ORANGE, (v - 0.7) / 0.15) } else { css(GREEN) };
        c.fill_style(col); c.fill_rect(x, y, w * v, h);
        c.fill_style("rgba(255,255,255,0.25)"); c.fill_rect(x, y + 1.0, w * v, h * 0.3);
        c.restore();
        slant(c, x, y, w, h, 6.0); c.stroke_style(if v >= 0.85 { "#ff8080" } else { "rgba(255,255,255,0.45)" }); c.line_width(1.5); c.stroke();
    }
    fn meter_bar(&self, c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, sk: f32, v: f32) {
        let full = v >= 1.0;
        if full {
            c.save(); c.shadow_color(if (self.t * 8.0).sin() > 0.0 { MAGENTA } else { GREEN }); c.shadow_blur(20.0 + 10.0 * (self.t * 6.0).sin());
            slant(c, x, y, w, h, sk); c.fill_style(MAGENTA); c.fill(); c.restore();
        }
        slant(c, x - 3.0, y - 3.0, w + 6.0, h + 6.0, sk + 2.0); c.fill_style("#0b0c10"); c.fill();
        c.save(); slant(c, x, y, w, h, sk); c.clip();
        c.fill_style("rgba(255,255,255,0.05)"); c.fill_rect(x, y, w, h);
        c.fill_style(lin(x, 0.0, x + w, 0.0).stop(0.0, GREEN).stop(1.0, MAGENTA));
        c.fill_rect(x, y, w * v + if full { sk } else { 0.0 }, h);
        if full {
            let sx = x + ((self.t * 420.0) % (w + 200.0)) - 100.0;
            c.fill_style("rgba(255,255,255,0.4)");
            c.begin_path(); c.move_to(sx, y); c.line_to(sx + 30.0, y); c.line_to(sx + 10.0, y + h); c.line_to(sx - 20.0, y + h); c.close_path(); c.fill();
        }
        c.fill_style("rgba(0,0,0,0.35)");
        for k in 1..4 { c.fill_rect(x + w * k as f32 / 4.0 - 1.0, y, 2.0, h); }
        c.fill_style("rgba(255,255,255,0.2)"); c.fill_rect(x, y + 2.0, w, h * 0.25);
        c.restore();
        slant(c, x, y, w, h, sk); c.stroke_style(if full { "#ffffff" } else { "rgba(255,255,255,0.5)" }); c.line_width(2.0); c.stroke();
    }
    fn side_hud(&mut self, c: &mut Ctx, side: usize) {
        let f: &Fighter = &self.fs[side];
        let (def, hp_shown, trail, flash) = (f.def, self.ui.hud[side].shown, self.ui.hud[side].trail, self.ui.hud[side].flash);
        let (stun, high, meter) = (f.stun_t, f.high, f.meter);
        let bl: Vec<(&'static str, f32)> = f.buffs.iter().take(6).map(|b| (b.id, if b.match_long || b.dur <= 0.0 { 1.0 } else { clamp(1.0 - b.t / b.dur, 0.0, 1.0) })).collect();
        let mir = side == 1;
        let xf = |x: f32| if mir { W - x } else { x };
        let al = if mir { "right" } else { "left" };
        let fc = flag_cols(Some(def));
        c.save();
        if mir { c.translate(W, 0.0); c.scale(-1.0, 1.0); }
        slant(c, 12.0, 10.0, 110.0, 106.0, 12.0); c.fill_style("#0b0c10"); c.fill();
        c.save(); slant(c, 16.0, 14.0, 102.0, 98.0, 10.0); c.clip();
        c.global_alpha(0.45); draw_flag(c, &fc, 10.0, 14.0, 110.0, 98.0, false); c.global_alpha(1.0);
        self.ui.portrait_at(c, Some(def), 16.0, 14.0, 100.0, 1.0, false);
        if flash > 0.0 { c.fill_style(rgba(255.0, 255.0, 255.0, flash * 0.7)); c.fill_rect(10.0, 10.0, 112.0, 104.0); }
        if stun > 0.0 && self.fight_phase == "fight" { c.fill_style(rgba(57.0, 255.0, 106.0, 0.25 + 0.15 * (self.t * 10.0).sin())); c.fill_rect(10.0, 10.0, 112.0, 104.0); }
        c.restore();
        slant(c, 16.0, 14.0, 102.0, 98.0, 10.0); c.stroke_style(fc[0]); c.line_width(3.0); c.stroke();
        self.health_bar(c, 126.0, 24.0, 460.0, 36.0, 16.0, hp_shown, trail);
        self.high_gauge(c, 136.0, 68.0, 250.0, 11.0, high);
        let wins = self.wins[side];
        for k in 0..2 {
            let (px, py) = (566.0 - k as f32 * 26.0, 80.0);
            c.begin_path(); c.circle(px, py, 8.0);
            if wins > k { c.save(); c.shadow_color(GREEN); c.shadow_blur(12.0); c.fill_style(GREEN); c.fill(); c.restore(); }
            else { c.fill_style("rgba(10,11,15,0.85)"); c.fill(); }
            c.stroke_style("rgba(255,255,255,0.7)"); c.line_width(2.0); c.stroke();
        }
        self.meter_bar(c, 36.0, 668.0, 400.0, 22.0, 12.0, clamp(meter / 100.0, 0.0, 1.0));
        c.restore();
        draw_flag(c, &fc, if mir { W - 126.0 - 34.0 } else { 126.0 }, 90.0, 34.0, 18.0, false);
        let nm = short_name(Some(def));
        let fz = fit_size(c, &nm, 300.0, 22.0, 12.0, &fd_fn);
        txt(c, &nm, xf(170.0), 99.0, &fd(fz), "#ffffff", al, Some("rgba(0,0,0,0.85)"), 5.0);
        txt(c, "HIGH", xf(394.0), 74.0, &fd(11.0), if high >= 85.0 { "#ff8080" } else { GREEN }, al, Some("rgba(0,0,0,0.8)"), 3.0);
        if high >= 85.0 && (self.t * 12.0).sin() > 0.0 { txt(c, "TOO HIGH!", xf(440.0), 74.0, &fd(11.0), "#ff5a5a", al, Some("rgba(0,0,0,0.8)"), 3.0); }
        let full = meter >= 100.0;
        txt(c, "CONTACT HIGH", xf(48.0), 652.0, &fd(14.0), if full { MAGENTA } else { "#e6e9ef" }, al, Some("rgba(0,0,0,0.85)"), 4.0);
        if full && (self.t * 8.0).sin() > -0.4 {
            txt(c, if side == 0 { "READY! PRESS I" } else { "READY!" }, xf(436.0), 652.0, &fd(14.0), GREEN, if mir { "left" } else { "right" }, Some("rgba(0,0,0,0.85)"), 4.0);
        }
        for (k, (id, frac)) in bl.iter().enumerate() {
            let (bx, by) = (xf(146.0 + k as f32 * 40.0), 138.0);
            c.save();
            c.fill_style("rgba(10,11,15,0.75)"); c.begin_path(); c.circle(bx, by, 17.0); c.fill();
            c.stroke_style(rgba_h(stash::item(id).color, 0.9)); c.line_width(3.0);
            c.begin_path(); c.arc(bx, by, 17.0, -PI / 2.0, -PI / 2.0 + TAU * frac); c.stroke();
            c.restore();
            item_icon(c, id, bx, by, 24.0, self.t);
        }
    }
    fn combo_hud(&mut self, c: &mut Ctx, side: usize) {
        let h = self.ui.hud[side];
        if h.combo_show <= 0.0 || h.combo < 2 { return; }
        let out = 1.0 - clamp(h.combo_show / 0.28, 0.0, 1.0); let a = 1.0 - out;
        let dir = if side == 0 { 1.0 } else { -1.0 }; let left = side == 0;
        let x = if left { 34.0 } else { W - 34.0 } - dir * out * out * 120.0; let y = 168.0;
        let at = |dx: f32| x + dir * dx; let al = if left { "left" } else { "right" };
        let (rk, call, col) = crate::fighter::combo_rank(h.style); let live = h.combo_show > 1.2;
        let r = h.rank.clamp(1, 7); let next = if r < 7 { clamp((h.style - RANK_AT[r - 1]) / (RANK_AT[r] - RANK_AT[r - 1]), 0.0, 1.0) } else { 1.0 };
        c.save(); c.mul_alpha(a);
        // backing plate, fading out towards the middle of the screen
        c.fill_style(lin(at(-40.0), 0.0, at(300.0), 0.0).stop(0.0, "rgba(6,7,12,0.82)").stop(0.65, "rgba(6,7,12,0.5)").stop(1.0, "rgba(6,7,12,0)"));
        c.begin_path(); c.move_to(at(-40.0), y); c.line_to(at(300.0), y); c.line_to(at(276.0), y + 108.0); c.line_to(at(-40.0), y + 108.0); c.close_path(); c.fill();
        c.fill_style(col); c.begin_path(); c.move_to(at(-12.0), y); c.line_to(at(-5.0), y); c.line_to(at(-5.0), y + 108.0); c.line_to(at(-12.0), y + 108.0); c.close_path(); c.fill();
        c.restore();
        // hits
        let num = h.combo.to_string(); let fs = 74.0; let s = 1.0 + h.combo_pop * h.combo_pop * 0.45;
        c.font(&fd(fs)); let nw = c.measure(&num);
        c.font(&fd(26.0)); let hw = c.measure("HITS"); let (nx, hx) = if left { (6.0, 16.0 + nw) } else { (16.0 + hw, 6.0) };
        self.ui.glow(c, &num, at(nx), y + 42.0, fs, "#ffffff", col, GlowO { align: al, scale: s, alpha: a, blur: Some(14.0), ..Default::default() });
        self.ui.glow(c, "HITS", at(hx), y + 54.0, 26.0, YELLOW, ORANGE, GlowO { align: al, alpha: a, blur: Some(6.0), ..Default::default() });
        // rank letter, slamming in when it goes up
        let rs = 1.0 + h.rank_t * h.rank_t * 1.3; let rx = at(196.0 + if nw > 90.0 { nw - 90.0 } else { 0.0 });
        self.ui.glow(c, rk, rx + dir * 26.0, y + 40.0, if rk.len() > 1 { 46.0 } else { 58.0 }, col, col, GlowO { scale: rs, alpha: a, blur: Some(18.0), ..Default::default() });
        c.save(); c.mul_alpha(a);
        // progress to the next rank, damage, call-out
        let (bw, by) = (170.0, y + 80.0); let bar = |c: &mut Ctx, k: f32| { let (x0, x1) = (at(6.0), at(6.0 + bw * k)); c.begin_path(); c.move_to(x0, by); c.line_to(x1, by); c.line_to(x1 - dir * 4.0, by + 7.0); c.line_to(x0, by + 7.0); c.close_path(); c.fill(); };
        c.fill_style("rgba(255,255,255,0.16)"); bar(c, 1.0); c.fill_style(lin(at(6.0), 0.0, at(6.0 + bw), 0.0).stop(0.0, col).stop(1.0, "#ffffff")); if next > 0.02 { bar(c, next); }
        txt(c, &format!("{} DAMAGE", h.dmg.round() as i32), at(6.0), y + 98.0, &fd(13.0), "#e9ecf1", al, Some("rgba(0,0,0,0.8)"), 3.0);
        txt(c, call, rx + dir * 26.0, y + 82.0, &fd(if live { 14.0 } else { 16.0 }), col, "center", Some("rgba(0,0,0,0.85)"), 4.0);
        c.restore();
    }
    fn timer_hud(&self, c: &mut Ctx) {
        let t = self.timer.max(0.0).ceil() as i32;
        c.begin_path();
        c.move_to(606.0, 12.0); c.line_to(674.0, 12.0); c.line_to(692.0, 55.0); c.line_to(674.0, 98.0); c.line_to(606.0, 98.0); c.line_to(588.0, 55.0); c.close_path();
        c.fill_style(lin(0.0, 12.0, 0.0, 98.0).stop(0.0, "#2b2f37").stop(1.0, "#0b0c10")); c.fill();
        c.stroke_style(YELLOW); c.line_width(2.5); c.stroke();
        let low = t <= 10 && self.fight_phase == "fight";
        let col = if low && (self.t * 10.0).sin() > 0.0 { "#ff4d4d" } else { "#ffffff" };
        txt(c, &t.to_string(), 640.0, 58.0, &fd(44.0), col, "center", Some("#000000"), 6.0);
        txt(c, &format!("ROUND {}", self.round.max(1)), 640.0, 114.0, &fd(13.0), ORANGE, "center", Some("rgba(0,0,0,0.85)"), 4.0);
    }
    fn seq_progress(&self) -> usize {
        let seq = [A::Down, A::Down, A::Stash];
        let start = self.t - self.phase_t - 0.05;
        let mut k = 0;
        for e in &self.input.history {
            if e.t < start { continue; }
            if e.a == seq[k] { k += 1; if k >= 3 { break; } }
        }
        k
    }
    fn finish_prompt(&mut self, c: &mut Ctx) {
        let t = self.phase_t;
        let pulse = 0.5 + 0.5 * (self.t * 10.0).sin();
        c.fill_style(rad(W / 2.0, H / 2.0, H * 0.3, W / 2.0, H / 2.0, H).stop(0.0, "rgba(57,255,106,0)").stop(1.0, rgba(57.0, 255.0, 106.0, 0.12 + pulse * 0.1)));
        c.fill_rect(0.0, 0.0, W, H);
        let pop = if t < 0.3 { (1.0 - t / 0.3) * 1.2 } else { 0.0 };
        self.ui.glow(c, "SMOKE 'EM OUT!", 640.0, 228.0, 84.0, GREEN, MAGENTA, GlowO { scale: 1.0 + pulse * 0.06 + pop, blur: Some(24.0), ..Default::default() });
        let k = self.seq_progress();
        for (i, lab) in ["down", "down", "E"].iter().enumerate() { arrow_cap(c, 640.0 + (i as f32 - 1.0) * 112.0, 340.0, 84.0, i < k, lab); }
        let frac = clamp(1.0 - t / 4.2, 0.0, 1.0);
        let (bw, bx, by) = (520.0, 640.0 - 260.0, 404.0);
        c.fill_style("rgba(10,11,15,0.85)"); rr(c, bx - 4.0, by - 4.0, bw + 8.0, 22.0, 11.0); c.fill();
        c.fill_style(if frac < 0.3 { if pulse > 0.5 { "#ff3b3b" } else { ORANGE } } else { GREEN });
        rr(c, 640.0 - bw * frac / 2.0, by, (bw * frac).max(2.0), 14.0, 7.0); c.fill();
        txt(c, "PRESS  ↓  ↓  E  BEFORE THE TIMER BURNS OUT", 640.0, 446.0, &fb(16.0, 800), "#ffffff", "center", Some("rgba(0,0,0,0.85)"), 4.0);
    }
    fn draw_pause(&mut self, c: &mut Ctx) {
        c.fill_style("rgba(5,6,10,0.74)"); c.fill_rect(0.0, 0.0, W, H);
        panel(c, 380.0, 170.0, 520.0, 400.0, PanelO { skew: 22.0, accent: vec![GREEN, MAGENTA, YELLOW], ..Default::default() });
        self.ui.glow(c, "PAUSED", 640.0, 236.0, 70.0, YELLOW, ORANGE, gblur(20.0));
        for (i, lab) in PAUSE_ITEMS.iter().enumerate() {
            let y = 300.0 + i as f32 * 66.0;
            let lab = if i == 1 && self.versus { "LEAVE MATCH" } else { lab };
            self.menu_item(c, 450.0, y, 380.0, 52.0, lab, i == self.ui.pause_sel, 1.0, 22.0);
            self.ui.add_hit(450.0, y, 380.0, 52.0, Some(Sel::Pause(i)), Some(Act::Pause(i)), true);
        }
        txt(c, "J PUNCH  K KICK  L BLOCK  U SPECIAL  I SUPER  E STASH  O THROW", 640.0, 450.0, &fb(14.0, 600), "#cfd3da", "center", None, 0.0);
        txt(c, "TAP L = PARRY  •  HOLD J = HAYMAKER  •  →→ K = SLIDE  •  ↑↑ = DOUBLE JUMP", 640.0, 470.0, &fb(13.0, 600), ORANGE, "center", None, 0.0);
        txt(c, "FINISHER: ↓ ↓ E AFTER THE DECIDING ROUND", 640.0, 488.0, &fb(14.0, 600), GREEN, "center", None, 0.0);
        txt(c, "TAB — MOVE LIST & TAGGED STRINGS", 640.0, 509.0, &fb(13.0, 600), YELLOW, "center", None, 0.0);
        txt(c, &format!("ESC / P — RESUME   •   M — SOUND {}", if self.settings.muted { "OFF" } else { "ON" }), 640.0, 530.0, &fb(13.0, 600), "#8a8f98", "center", None, 0.0);
    }

    pub fn ui_draw_hud(&mut self, c: &mut Ctx) {
        self.ui.hits.clear();
        c.save();
        c.global_alpha(1.0); c.comp("source-over"); c.shadow_blur(0.0);
        if self.fs.len() == 2 {
            self.side_hud(c, 0); self.side_hud(c, 1);
            self.timer_hud(c);
            self.combo_hud(c, 0); self.combo_hud(c, 1);
        }
        if self.fight_phase == "finishPrompt" { self.finish_prompt(c); }
        self.movelist_draw_pins(c);
        self.ui.draw_ann(c);
        if self.paused { self.draw_pause(c); }
        self.movelist_draw(c);
        self.cheats_draw_hud_tag(c);
        self.cheats_draw(c);
        self.draw_toast(c);
        self.draw_wipe(c);
        c.restore();
    }
    pub fn ui_draw_screen(&mut self, c: &mut Ctx) {
        self.ui.hits.clear();
        c.save();
        match self.state {
            "title" => self.draw_title(c),
            "howto" => self.draw_howto(c),
            "roster" => self.draw_roster(c),
            "ladder" => self.draw_ladder(c),
            "versus" => self.draw_versus(c),
            "victory" => self.draw_victory(c),
            "defeat" => self.draw_defeat(c),
            "champion" => self.draw_champion(c),
            _ => self.backdrop(c, 0.5),
        }
        c.restore();
        c.save();
        if self.state != "versus" { self.draw_mute_hint(c); }
        self.ui.draw_ann(c);
        self.movelist_draw(c);
        self.cheats_draw(c);
        self.draw_toast(c);
        self.draw_wipe(c);
        c.restore();
    }
}
