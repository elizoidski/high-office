// HIGH OFFICE — finishers: one per stash item. After you win the deciding round, pick a drug with ← → in the
// carousel and input ↓ ↓ E. Defaults to the last thing you used this match. Port of js/finishers.js.
// Victims are animated through Fighter::fx (FxT: squash, melt, spin, sink, fade, colour wash).
use std::f32::consts::PI;

use crate::audio::sfx;
use crate::fighter::FxT;
use crate::game::Game;
use crate::gfx::*;
use crate::input::A;
use crate::stash::{self, Buff};

const FLOOR: f32 = 600.0;

#[derive(Clone)]
struct Part { kind: &'static str, x: f32, y: f32, t: f32, life: f32, vx: f32, vy: f32, g: f32, rot: f32, vr: f32, size: f32, color: femtovg::Color, grow: f32 }
impl Part {
    fn new(kind: &'static str, x: f32, y: f32, life: f32, size: f32, color: femtovg::Color) -> Part {
        Part { kind, x, y, t: 0.0, life, vx: 0.0, vy: 0.0, g: 0.0, rot: 0.0, vr: 0.0, size, color, grow: 0.0 }
    }
    fn v(mut self, vx: f32, vy: f32) -> Part { self.vx = vx; self.vy = vy; self }
    fn g(mut self, g: f32) -> Part { self.g = g; self }
    fn vr(mut self, vr: f32) -> Part { self.vr = vr; self }
}

struct Cur { id: &'static str, t: f32, dir: f32, flags: Vec<&'static str>, rt: f32, pt: f32, zt: f32, vx: f32, vy: f32, announced: bool, vic: bool }
#[derive(Default)]
pub struct FinS { pub force: Option<&'static str>, sel: &'static str, primed: bool, last_move: f32, cur: Option<Cur>, parts: Vec<Part> }

/// title, subtitle (gets the loser's short name), length, and the drug trip shown on screen during it
fn meta(id: &str) -> (&'static str, &'static str, f32, Option<&'static str>) {
    match id {
        "joint" => ("SMOKE RING LASSO", "TIED UP IN SMOKE", 5.2, None),
        "bubbler" => ("BUBBLE TROUBLE", "POP GOES THE POLITICIAN", 5.0, None),
        "pipe" => ("TOASTED", "EXTRA CRISPY", 5.0, None),
        "cart" => ("CONCENTRATED BEAM", "DABBED INTO ORBIT", 5.0, None),
        "vape" => ("CLOUD CHASER", "WHERE DID THEY GO?", 5.0, None),
        "fatty" => ("THE FATTIEST", "FLATTENED LIKE A POLICY", 5.4, None),
        "acid" => ("MELTDOWN", "TASTE THE RAINBOW PUDDLE", 5.0, Some("acid")),
        "shrooms" => ("FUN-SIZED", "SHRUNK DOWN TO SIZE", 5.0, Some("shrooms")),
        "peyote" => ("SPIRIT STAMPEDE", "CARRIED OFF BY THE PACK", 5.0, Some("peyote")),
        "dmt" => ("BREAKTHROUGH", "SEE YOU ON THE OTHER SIDE", 5.0, Some("dmt")),
        "coke" => ("MACH SNIFF", "FIFTY HITS IN TWO SECONDS", 5.0, None),
        "ketamine" => ("K-HOLE", "LOST SOMEWHERE BELOW", 5.0, Some("ketamine")),
        "molly" => ("GROUP HUG", "THEY FLOATED AWAY HAPPY", 5.0, Some("molly")),
        "whippets" => ("BALLOON MODE", "POPPED", 5.0, None),
        "xanax" => ("NIGHT NIGHT", "NAPTIME IS MANDATORY", 5.2, None),
        "adderall" => ("FILED AND STAMPED", "BURIED IN PAPERWORK", 5.2, None),
        "brownie" => ("MUNCHIES", "WENT TO GET SNACKS", 5.2, None),
        "lean" => ("SLOW DRIP", "SIPPED TOO SLOW", 5.4, Some("lean")),
        "salvia" => ("REALITY FOLD", "FOLDED OUT OF EXISTENCE", 5.0, Some("salvia")),
        "ayahuasca" => ("ROOTED", "RETURNED TO THE EARTH", 5.0, Some("ayahuasca")),
        "poppers" => ("HEADRUSH", "BLOOD WENT STRAIGHT UP", 5.0, Some("poppers")),
        "bathsalts" => ("FERAL", "WENT FULL ANIMAL", 5.0, Some("bathsalts")),
        _ => ("GREENOUT!", "IS ON THE COUCH NOW", 5.0, None), // bong
    }
}
fn has_fin(id: &str) -> bool {
    matches!(id, "bong" | "joint" | "bubbler" | "pipe" | "cart" | "vape" | "fatty" | "acid" | "shrooms" | "peyote" | "dmt" | "coke" | "ketamine"
        | "molly" | "whippets" | "xanax" | "adderall" | "brownie" | "lean" | "salvia" | "ayahuasca" | "poppers" | "bathsalts")
}
fn ids() -> Vec<&'static str> { stash::ORDER.iter().copied().filter(|i| has_fin(i)).collect() }
fn ramp(t: f32, a: f32, b: f32) -> f32 { clamp((t - a) / (b - a), 0.0, 1.0) }
fn ease(u: f32) -> f32 { u * u * (3.0 - 2.0 * u) }
fn fd(c: &mut Ctx, sz: f32) { c.font(&format!("{sz}px Bungee")); }

impl Game {
    fn v(&mut self) -> &mut FxT { self.fs[1].fx.get_or_insert_with(FxT::default) }
    fn vv(&self) -> FxT { self.fs[1].fx.unwrap_or_default() }
    fn once(&mut self, k: &'static str) -> bool {
        let c = self.fin.cur.as_mut().unwrap();
        if c.flags.contains(&k) { false } else { c.flags.push(k); true }
    }
    fn did(&self, k: &str) -> bool { self.fin.cur.as_ref().map(|c| c.flags.contains(&k)).unwrap_or(false) }
    fn head(&self) -> (f32, f32) { let e = &self.fs[1]; let v = self.vv(); (e.x + v.dx, e.y + v.dy - 230.0 * v.sy) }
    fn part(&mut self, p: Part) { self.fin.parts.push(p); if self.fin.parts.len() > 500 { self.fin.parts.remove(0); } }
    fn trip(&mut self, id: &'static str, dur: f32) {
        let p = &mut self.fs[0];
        p.buffs.retain(|b| b.id != id);
        let mut b = Buff::new(id, dur); b.kicked = true;
        p.buffs.push(b);
    }

    // ---------------------------------------------------------------- picker + flow (called by core)
    pub fn fin_reset(&mut self) { self.fin.primed = false; self.fin.cur = None; }
    fn cycle(&mut self, d: i32) {
        let l = ids(); let i = l.iter().position(|x| *x == self.fin.sel).unwrap_or(0) as i32;
        self.fin.sel = l[((i + d).rem_euclid(l.len() as i32)) as usize];
    }
    /// during finishPrompt: Some("start"), Some("timeout") or None
    pub fn fin_prompt(&mut self) -> Option<&'static str> {
        if !self.fin.primed {
            self.fin.primed = true; self.fin.last_move = 0.0;
            let last = self.fs[0].last_item;
            self.fin.sel = match last { Some(l) if has_fin(l) => l, _ => "bong" };
        }
        if let Some(f) = self.fin.force { // automated test hook (--fin)
            if has_fin(f) { self.fin.sel = f; }
            if self.phase_t > 0.6 { return Some("start"); }
            return None;
        }
        if self.input.pressed(A::Left) { self.cycle(-1); self.fin.last_move = self.phase_t; sfx("select"); }
        if self.input.pressed(A::Right) { self.cycle(1); self.fin.last_move = self.phase_t; sfx("select"); }
        let t = self.t;
        if self.input.seq(&[A::Down, A::Down, A::Stash], 1.6, t) { return Some("start"); }
        if self.phase_t > 4.2 && self.phase_t - self.fin.last_move > 3.0 { return Some("timeout"); }
        None
    }
    pub fn fin_start(&mut self) {
        let id = if has_fin(self.fin.sel) { self.fin.sel } else { "bong" };
        let dir = if self.fs[1].x >= self.fs[0].x { 1.0 } else { -1.0 };
        self.fin.cur = Some(Cur { id, t: 0.0, dir, flags: vec![], rt: 0.0, pt: 0.0, zt: 0.0, vx: 0.0, vy: 0.0, announced: false, vic: false });
        self.fin.parts.clear();
        self.fs[1].fx = Some(FxT::default()); self.fs[0].fx = None;
        self.fs[0].set_state("stash");
        self.fs[0].stash_item = Some(id); self.fs[0].facing = dir;
        let (_, _, end, trip) = meta(id);
        if let Some(tr) = trip { self.trip(tr, end + 1.0); }
        sfx(if ["acid", "shrooms", "peyote", "dmt", "salvia"].contains(&id) { "trip" }
            else if ["molly", "xanax", "adderall", "brownie", "lean", "ayahuasca"].contains(&id) { "gulp" } else { "inhale" });
        self.cam.zoom_target = 1.12;
    }
    pub fn fin_active(&self) -> bool { self.fin.cur.is_some() }

    /// returns true when the finisher is over
    pub fn fin_update(&mut self, dt: f32) -> bool {
        let Some(c) = self.fin.cur.as_mut() else { return true };
        c.t += dt;
        let (id, t, dir) = (c.id, c.t, c.dir);
        let (title, sub, end, _) = meta(id);
        self.fin_step(id, t, dt, dir, end);
        if t > 0.8 && self.fs[0].state == "stash" && id != "coke" { self.fs[0].set_state("idle"); }
        let c = self.fin.cur.as_mut().unwrap();
        if t > 1.45 && !c.announced {
            c.announced = true;
            let short = self.opponent.map(|o| o.short).unwrap_or("THEY");
            let sub = if id == "bong" { format!("{short} {sub}") } else { sub.to_string() };
            self.announce(title, &sub, 2.4);
            if id != "bong" { sfx("greenout"); }
        }
        let c = self.fin.cur.as_mut().unwrap();
        if t > end - 1.6 && !c.vic { c.vic = true; self.fs[0].set_state("victory"); self.fs[0].fx = None; self.cam.zoom_target = 1.0; }
        // particles
        for q in self.fin.parts.iter_mut() {
            q.t += dt; q.vy += q.g * dt; q.x += q.vx * dt; q.y += q.vy * dt; q.rot += q.vr * dt;
            if q.grow != 0.0 { q.size += q.grow * dt; }
            if q.kind == "paper" && q.y > FLOOR - 10.0 { q.y = FLOOR - 10.0; q.vy = 0.0; q.vx = 0.0; q.vr = 0.0; }
        }
        self.fin.parts.retain(|q| q.t < q.life);
        if t >= end { self.slowmo = 1.0; self.fs[0].fx = None; self.fin.cur = None; self.fin.primed = false; return true; }
        false
    }

    fn fin_step(&mut self, id: &'static str, t: f32, dt: f32, dir: f32, end: f32) {
        let now = self.t;
        match id {
            "bong" => {
                if t > 0.7 && self.once("hb") { let x = self.fs[1].x; self.hotbox(Some(x), Some(FLOOR - 100.0)); sfx("inhale"); }
                if t > 1.9 && self.once("go") { self.fs[1].set_state("greenout"); self.fs[1].stun_t = 99.0; sfx("greenout"); self.shake(10.0); }
            }
            "joint" => {
                let c = self.fin.cur.as_mut().unwrap(); c.rt -= dt;
                if t > 0.8 && t < 2.0 && c.rt <= 0.0 {
                    c.rt = 0.22;
                    let (px, py) = (self.fs[0].x, self.fs[0].y);
                    let mut p = Part::new("ring", px + dir * 30.0, py - 205.0, 0.7, 14.0, css("rgba(235,240,235,0.9)")).v(dir * 520.0, 0.0);
                    p.grow = 40.0; self.part(p);
                }
                if t < 3.2 { let v = self.v(); v.dy = -(140.0f32).min((t - 1.2).max(0.0) * 120.0); v.rot = (t * 3.0).sin() * 0.15; }
                else {
                    let v = self.v(); v.dy = (v.dy + 900.0 * dt).min(0.0); v.rot = 0.0;
                    if self.once("drop") { self.fs[1].set_state("greenout"); self.fs[1].stun_t = 99.0; sfx("land"); self.shake(8.0); }
                }
            }
            "bubbler" => {
                if t > 1.8 && t < 3.6 { self.v().dy = -(t - 1.8).powi(2) * 150.0; }
                if t > 3.6 && self.once("pop") {
                    self.v().alpha = 0.0; sfx("bubble"); self.shake(8.0);
                    let h = self.head();
                    self.cb.impact(h.0, h.1 + 110.0, 70.0, now);
                    for _ in 0..26 { let a = rnd() * TAU; let s = 6.0 + rnd() * 12.0; self.part(Part::new("bubble", h.0, h.1 + 110.0, 0.9, s, css("#9fe3ff")).v(a.cos() * 320.0, a.sin() * 320.0)); }
                }
            }
            "pipe" => {
                let h = self.head();
                if t > 0.8 && t < 2.4 && rnd() < 0.6 {
                    let col = if rnd() < 0.5 { "#ffb347" } else { "#ff5a1f" };
                    self.part(Part::new("spark", h.0 + (rnd() - 0.5) * 140.0, h.1 - 60.0, 0.8, 4.0, css(col)).v(0.0, 260.0));
                }
                let k = ramp(t, 1.0, 2.4);
                let u = ramp(t, 2.6, 3.6);
                let ex = self.fs[1].x;
                let v = self.v();
                v.tint = [70.0, 70.0, 70.0, 0.85 * k]; // charred grey
                v.sy = 1.0 - 0.92 * ease(u); v.sx = 1.0 + 0.3 * u;
                let sy = v.sy;
                if u > 0.0 && u < 1.0 && rnd() < 0.8 {
                    self.part(Part::new("dot", ex + (rnd() - 0.5) * 90.0, FLOOR - 200.0 * sy * rnd(), 0.8, 4.0, css("#6b6b6b")).v((rnd() - 0.5) * 80.0, 120.0).g(300.0));
                }
                if u >= 1.0 && self.once("ash") { sfx("land"); self.shake(6.0); }
            }
            "cart" => {
                if t > 1.4 && self.once("fire") { let (px, py) = (self.fs[0].x, self.fs[0].y); self.cb.impact(px + dir * 80.0, py - 170.0, 90.0, now); sfx("super"); self.shake(14.0); }
                if t > 1.5 { let u = t - 1.5; let v = self.v(); v.dx = dir * u * u * 900.0; v.dy = -u * 120.0; v.rot = dir * u * 5.0; v.alpha = 1.0 - ramp(t, 2.6, 3.1); }
            }
            "vape" => {
                let c = self.fin.cur.as_mut().unwrap(); c.pt -= dt;
                if t > 0.8 && t < 2.2 && c.pt <= 0.0 {
                    c.pt = 0.08;
                    let ex = self.fs[1].x;
                    self.stash.puff(ex + (rnd() - 0.5) * 400.0, FLOOR - 60.0 - rnd() * 300.0, 10, "rgb(240,200,250)");
                }
                if t > 2.4 { self.v().alpha = 0.0; }
            }
            "fatty" => {
                let g = ease(ramp(t, 0.8, 1.8));
                let pf = self.fs[0].fx.get_or_insert_with(FxT::default);
                pf.sx = 1.0 + 1.1 * g; pf.sy = pf.sx;
                if t > 1.8 && t < 2.3 {
                    let ex = self.fs[1].x; let p = &mut self.fs[0];
                    p.x += (ex - dir * 40.0 - p.x) * 0.2;
                    p.fx.as_mut().unwrap().dy = -(ramp(t, 1.8, 2.3) * PI).sin() * 220.0;
                }
                if t > 2.3 && self.once("stomp") {
                    if let Some(pf) = self.fs[0].fx.as_mut() { pf.dy = 0.0; }
                    let v = self.v(); v.sy = 0.12; v.sx = 1.7;
                    let ex = self.fs[1].x;
                    self.cb.impact(ex, FLOOR - 40.0, 110.0, now); self.cb.ring(ex, FLOOR, "#39ff6a", 320.0); self.cb.dust(ex, FLOOR, 16);
                    self.shake(22.0); sfx("heavy");
                }
                if t > end - 0.2 { self.fs[0].fx = None; }
            }
            "acid" => {
                let u = ease(ramp(t, 0.9, 3.6));
                let ex = self.fs[1].x;
                let k = hsl((t * 400.0) % 360.0, 100.0, 60.0);
                let v = self.v();
                v.tint = [k.r * 255.0, k.g * 255.0, k.b * 255.0, 0.75];
                v.sy = 1.0 - 0.9 * u; v.sx = 1.0 + 0.9 * u;
                let (sx, sy) = (v.sx, v.sy);
                if u > 0.0 && u < 1.0 && rnd() < 0.7 {
                    self.part(Part::new("drip", ex + (rnd() - 0.5) * 120.0 * sx, FLOOR - 200.0 * sy, 0.6, 7.0, hsl(rnd() * 360.0, 100.0, 60.0)).v(0.0, 80.0).g(500.0));
                }
            }
            "shrooms" => {
                let u = ease(ramp(t, 0.8, 2.4));
                { let v = self.v(); v.sx = 1.0 - 0.72 * u; v.sy = v.sx; }
                if t > 2.6 {
                    self.fs[1].facing = -dir;
                    let v = self.v(); v.dx += -dir * 130.0 * dt; v.dy = -(t * 12.0).sin().abs() * 8.0; v.alpha = 1.0 - ramp(t, 4.2, 4.8);
                }
            }
            "peyote" => {
                if t > 1.0 && self.once("howl") { sfx("special"); }
                if t > 1.55 {
                    let u = t - 1.55;
                    { let v = self.v(); v.dx = dir * u * 820.0; v.dy = -((u * 1.4).min(1.0) * PI).sin() * 140.0 - u * 40.0; v.rot = dir * u * 7.0; v.alpha = 1.0 - ramp(t, 2.8, 3.3); }
                    if self.once("hit") { let ex = self.fs[1].x; self.cb.impact(ex, FLOOR - 120.0, 70.0, now); self.shake(10.0); }
                }
            }
            "dmt" => {
                let u = ease(ramp(t, 1.6, 3.4));
                let ey = self.fs[1].y;
                { let v = self.v(); v.dy = -u * (ey - 250.0 - 60.0); v.rot = u * 7.0; v.sx = 1.0 - 0.85 * u; v.sy = v.sx; }
                if t > 3.4 && self.once("gone") { self.v().alpha = 0.0; let ex = self.fs[1].x; self.cb.impact(ex, 250.0, 90.0, now); sfx("super"); self.shake(10.0); }
            }
            "coke" => {
                let c = self.fin.cur.as_mut().unwrap(); c.zt -= dt;
                if t > 0.8 && t < 2.6 && c.zt <= 0.0 {
                    c.zt = 0.11;
                    let side = if rnd() < 0.5 { -1.0 } else { 1.0 };
                    let ex = self.fs[1].x;
                    { let p = &mut self.fs[0]; p.x = ex + side * (70.0 + rnd() * 60.0); p.facing = -side; p.y = FLOOR - rnd() * 120.0; p.ghost_t = 0.25; }
                    let mv = ["flurry", "roundhouse", "fpunch2", "rushfin", "tornado", "airspin"][(rnd() * 6.0) as usize % 6];
                    self.start_attack(0, mv, 0);
                    self.cb.star(ex + (rnd() - 0.5) * 60.0, FLOOR - 120.0 - rnd() * 100.0, "#eef3ff", 0.8);
                    self.v().dx = (rnd() - 0.5) * 16.0; sfx("hit");
                }
                if (t > 1.4 && self.once("i1")) || (t > 2.0 && self.once("i2")) { let ex = self.fs[1].x; self.cb.impact(ex, FLOOR - 130.0, 60.0, now); self.shake(10.0); }
                if t > 2.6 {
                    if self.once("launch") {
                        let ex = self.fs[1].x;
                        { let p = &mut self.fs[0]; p.x = ex - dir * 110.0; p.y = FLOOR; p.facing = dir; }
                        self.cb.impact(ex, FLOOR - 130.0, 110.0, now); sfx("heavy"); self.shake(20.0);
                    }
                    let u = t - 2.6; let v = self.v(); v.dy = -u * 1100.0; v.rot = u * 10.0; v.alpha = 1.0 - ramp(t, 3.1, 3.4);
                }
            }
            "ketamine" => {
                let u = ramp(t, 1.6, 3.4);
                { let v = self.v(); v.clip_y = Some(FLOOR + 4.0); v.dy = u * u * 280.0; }
                if u >= 1.0 && self.once("gone") { self.v().alpha = 0.0; sfx("land"); }
            }
            "molly" => {
                if t > 0.8 && t < 1.6 { let ex = self.fs[1].x; let p = &mut self.fs[0]; p.x += (ex - dir * 75.0 - p.x) * 0.12; }
                if t > 1.6 && self.once("hug") {
                    sfx("confirm");
                    let ex = self.fs[1].x;
                    for _ in 0..30 { let a = rnd() * TAU; let s = 10.0 + rnd() * 10.0; self.part(Part::new("heart", ex - dir * 30.0, FLOOR - 150.0, 1.2, s, css("#ff7ab8")).v(a.cos() * 260.0, a.sin() * 260.0 - 80.0)); }
                }
                if t > 2.0 {
                    let u = t - 2.0;
                    { let v = self.v(); v.dy = -u * u * 70.0; v.dx = (u * 2.0).sin() * 30.0; v.alpha = 1.0 - ramp(t, 3.8, 4.4); }
                    if rnd() < 0.4 { let h = self.head(); self.part(Part::new("heart", h.0 + (rnd() - 0.5) * 80.0, h.1 + 220.0, 1.0, 9.0, css("#ff9fcb")).v(0.0, -60.0)); }
                }
            }
            "whippets" => {
                if t < 3.0 {
                    let u = ease(ramp(t, 0.8, 2.2));
                    let v = self.v(); v.sx = 1.0 + 0.9 * u + (t * 11.0).sin() * 0.05 * u; v.sy = 1.0 + 0.7 * u; v.dy = if t > 2.2 { -(t - 2.2) * 300.0 } else { 0.0 };
                }
                if t > 3.0 && self.once("pop") {
                    let h = self.head();
                    self.cb.impact(h.0, h.1 + 120.0, 80.0, now); self.cb.star(h.0, h.1 + 120.0, "#c9d6e6", 1.3); sfx("heavy"); self.shake(12.0);
                    { let v = self.v(); v.sx = 0.75; v.sy = 0.75; }
                    let c = self.fin.cur.as_mut().unwrap(); c.vx = dir * 600.0; c.vy = -500.0;
                }
                if t > 3.0 {
                    let c = self.fin.cur.as_mut().unwrap();
                    c.vx += (rnd() - 0.5) * 6000.0 * dt; c.vy += (rnd() - 0.5) * 6000.0 * dt;
                    let (vx, vy) = (c.vx, c.vy);
                    let v = self.v();
                    v.dx += vx * dt; v.dy += vy * dt; v.rot += 14.0 * dt;
                    v.sx = (v.sx - 0.4 * dt).max(0.2); v.sy = v.sx; v.alpha = 1.0 - ramp(t, 3.8, 4.3);
                }
            }
            "xanax" => {
                let u = ease(ramp(t, 1.0, 1.8));
                let ef = self.fs[1].facing;
                { let v = self.v(); v.rot = ef * -PI / 2.0 * u * 0.94; v.dy = -22.0 * u; }
                if u >= 1.0 && self.once("thud") { sfx("land"); self.shake(5.0); }
                let c = self.fin.cur.as_mut().unwrap(); c.zt -= dt;
                if t > 1.8 && c.zt <= 0.0 {
                    c.zt = 0.45;
                    let ex = self.fs[1].x;
                    self.part(Part::new("z", ex - ef * 120.0, FLOOR - 70.0, 1.6, 26.0, css("#bfe6ff")).v(20.0, -60.0));
                }
            }
            "adderall" => {
                if t > 0.8 && t < 3.0 && rnd() < 0.9 {
                    let ex = self.fs[1].x;
                    self.part(Part::new("paper", ex + (rnd() - 0.5) * 260.0, -40.0, 1.8, 26.0, css("#ffffff")).v((rnd() - 0.5) * 60.0, 200.0 + rnd() * 200.0).vr((rnd() - 0.5) * 8.0));
                }
                if t > 3.2 && self.once("stamp") { let ex = self.fs[1].x; self.cb.impact(ex, FLOOR - 150.0, 90.0, now); sfx("heavy"); self.shake(16.0); }
            }
            "brownie" => {
                if t > 2.2 && self.once("growl") { self.shake(6.0); sfx("cough"); }
                if t > 2.5 {
                    self.fs[1].facing = -dir;
                    let u = t - 2.5;
                    let (dx, ex) = { let v = self.v(); v.dx = -dir * u * u * 500.0; v.dy = -(t * 14.0).sin().abs() * 10.0; v.alpha = 1.0 - ramp(t, 4.2, 4.7); (v.dx, 0.0) };
                    let ex = ex + self.fs[1].x;
                    if rnd() < 0.5 { self.part(Part::new("dot", ex + dx, FLOOR - 120.0, 0.6, 5.0, css("#7a4a24")).v(dir * 40.0, -40.0).g(600.0)); }
                }
            }
            "lean" => {
                let u = ease(ramp(t, 1.2, 4.2));
                self.slowmo = if t < end - 0.3 { 0.55 } else { 1.0 };
                let ex = self.fs[1].x;
                let v = self.v();
                v.tint = [150.0, 60.0, 230.0, 0.5 + 0.4 * ramp(t, 0.9, 1.6)];
                v.sy = 1.0 - 0.94 * u; v.sx = 1.0 + 0.6 * u;
                let (sx, sy) = (v.sx, v.sy);
                if u > 0.0 && u < 1.0 && rnd() < 0.5 { self.part(Part::new("drip", ex + (rnd() - 0.5) * 110.0 * sx, FLOOR - 200.0 * sy, 0.9, 8.0, css("#b04dff")).v(0.0, 30.0).g(260.0)); }
            }
            "salvia" => {
                let u = ramp(t, 1.0, 2.4);
                let w = ease(ramp(t, 2.4, 3.2));
                {
                    let v = self.v();
                    v.sx = (u * PI * 2.0).cos(); v.rot = (u * PI).sin() * 0.3;
                    if w > 0.0 { v.sx = (1.0 - w) * 0.9; v.sy = 1.0 - w; v.dy = -120.0 * w; }
                }
                if w >= 1.0 && self.once("gone") { self.v().alpha = 0.0; let ex = self.fs[1].x; self.cb.impact(ex, FLOOR - 120.0, 80.0, now); sfx("special"); self.shake(9.0); }
            }
            "ayahuasca" => {
                let u = ramp(t, 2.2, 4.0);
                { let v = self.v(); v.clip_y = Some(FLOOR + 4.0); v.dy = u * u * 300.0; }
                if u > 0.0 && rnd() < 0.5 {
                    let ex = self.fs[1].x;
                    self.part(Part::new("leaf", ex + (rnd() - 0.5) * 160.0, FLOOR - rnd() * 200.0, 1.2, 9.0, css("#5fcf5f")).v((rnd() - 0.5) * 120.0, -60.0).g(120.0).vr(4.0));
                }
                if u >= 1.0 && self.once("gone") { self.v().alpha = 0.0; }
            }
            "poppers" => {
                let mut beat: f32 = 0.0;
                for (i, b) in [1.0, 1.6, 2.2].iter().enumerate() {
                    let d = t - b;
                    if (0.0..0.3).contains(&d) { beat = beat.max(1.0 - d / 0.3); }
                    let key = ["b0", "b1", "b2"][i];
                    if d >= 0.0 && self.once(key) { let h = self.head(); self.cb.ring(h.0, h.1 + 60.0, "#ff3b3b", 160.0 + i as f32 * 60.0); sfx("hit"); self.shake(4.0 + i as f32 * 3.0); }
                }
                if t < 2.6 { let v = self.v(); v.sx = 1.0 + 0.22 * beat; v.sy = v.sx; }
                let u = ease(ramp(t, 2.6, 3.2));
                if u > 0.0 {
                    let ef = self.fs[1].facing;
                    { let v = self.v(); v.sx = 1.0; v.sy = 1.0; v.rot = ef * PI / 2.0 * 0.94 * u; v.dy = -22.0 * u; }
                    if u >= 1.0 && self.once("faint") { sfx("land"); self.shake(7.0); }
                }
            }
            "bathsalts" => {
                self.fs[0].x += (rnd() - 0.5) * 6.0;
                for (i, b) in [1.0, 1.4, 1.8].iter().enumerate() {
                    let key = ["s0", "s1", "s2"][i];
                    if t > *b && self.once(key) {
                        let ex = self.fs[1].x;
                        self.cb.impact(ex, FLOOR - 150.0, 55.0, now); self.cb.star(ex, FLOOR - 150.0, "#ff6a00", 1.0); sfx("heavy"); self.shake(12.0);
                        self.v().dx = dir * (8.0 + i as f32 * 10.0);
                        self.start_attack(0, if i == 1 { "roundhouse" } else { "flurry" }, 0);
                    }
                }
                if t > 2.2 { let u = t - 2.2; let v = self.v(); v.dx = dir * u * 900.0; v.dy = -((u * 1.3).min(1.0) * PI).sin() * 260.0 + u * 40.0; v.rot = dir * u * 9.0; v.alpha = 1.0 - ramp(t, 3.0, 3.5); }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- drawing
    pub fn fin_draw_world(&mut self, c: &mut Ctx) {
        let Some(cur) = self.fin.cur.as_ref() else { return };
        let (id, t, dir) = (cur.id, cur.t, cur.dir);
        let (px, py, ex) = (self.fs[0].x, self.fs[0].y, self.fs[1].x);
        let v = self.vv(); let h = self.head();
        c.save();
        match id {
            "joint" => if (1.2..=3.2).contains(&t) {
                c.global_alpha(0.85 * ramp(t, 1.2, 1.5)); c.stroke_style("#eef3ee"); c.line_width(16.0);
                c.begin_path(); c.ellipse(h.0, h.1 + 120.0, 95.0, 34.0, (t * 2.0).sin() * 0.2, 0.0, TAU, false); c.stroke();
            },
            "bubbler" => if t >= 1.0 && !self.did("pop") {
                let r = 150.0 * ease(ramp(t, 1.0, 1.6)) + (t * 9.0).sin() * 4.0;
                let (bx, by) = (h.0, h.1 + 110.0);
                c.fill_style(rad(bx - r * 0.3, by - r * 0.3, r * 0.1, bx, by, r.max(1.0)).stop(0.0, "rgba(255,255,255,0.25)").stop(0.8, "rgba(120,210,255,0.12)").stop(1.0, "rgba(160,230,255,0.55)"));
                c.begin_path(); c.circle(bx, by, r.max(0.0)); c.fill();
                c.stroke_style("rgba(220,245,255,0.8)"); c.line_width(3.0); c.stroke();
                c.fill_style("rgba(255,255,255,0.7)"); c.begin_path(); c.ellipse(bx - r * 0.45, by - r * 0.45, r * 0.16, r * 0.08, -0.7, 0.0, TAU, false); c.fill();
            },
            "cart" => {
                let (hx, hy) = (px + dir * 60.0, py - 170.0);
                if t > 0.8 && t < 1.5 {
                    let r = 20.0 + 50.0 * ramp(t, 0.8, 1.4) + (t * 40.0).sin() * 5.0;
                    c.comp("lighter");
                    c.fill_style(rad(hx, hy, 2.0, hx, hy, r).stop(0.0, "#fff8d0").stop(1.0, "rgba(255,211,77,0)"));
                    c.begin_path(); c.circle(hx, hy, r); c.fill(); c.comp("source-over");
                }
                if t > 1.4 && t < 2.9 {
                    let a = 1.0 - ramp(t, 2.4, 2.9); let th = 70.0 + (t * 50.0).sin() * 8.0;
                    c.comp("lighter"); c.global_alpha(a);
                    let (x0, x1) = (hx, hx + dir * 2400.0);
                    c.fill_style(lin(0.0, hy - th, 0.0, hy + th).stop(0.0, "rgba(255,211,77,0)").stop(0.35, "rgba(255,211,77,0.9)").stop(0.5, "#ffffff").stop(0.65, "rgba(255,211,77,0.9)").stop(1.0, "rgba(255,211,77,0)"));
                    c.fill_rect(x0.min(x1), hy - th, (x1 - x0).abs(), th * 2.0);
                }
            }
            "vape" => if t >= 2.8 {
                c.global_alpha(ramp(t, 2.8, 3.2)); c.fill_style("#ff2bd6"); fd(c, 90.0);
                c.text_align("center"); c.text_baseline("alphabetic"); c.fill_text("?", ex, FLOOR - 40.0 + (t * 4.0).sin() * 6.0);
            },
            "acid" => {
                let u = ease(ramp(t, 0.9, 3.6));
                if u > 0.0 {
                    let mut g = lin(ex - 200.0, 0.0, ex + 200.0, 0.0);
                    for i in 0..=6 { g.add_stop(i as f32 / 6.0, hsl((i as f32 * 60.0 + t * 200.0) % 360.0, 100.0, 55.0)); }
                    c.global_alpha(0.75); c.fill_style(g);
                    c.begin_path(); c.ellipse(ex, FLOOR + 4.0, 40.0 + 190.0 * u, 10.0 + 16.0 * u, 0.0, 0.0, TAU, false); c.fill();
                }
            }
            "shrooms" => {
                let u = ease(ramp(t, 1.4, 2.4));
                if u > 0.0 {
                    let s = (0.4 + 0.6 * u) * (v.sx * 1.6).max(0.5);
                    c.translate(h.0, h.1 + 6.0); c.scale(s, s); c.global_alpha(v.alpha);
                    c.fill_style("#e0303a"); c.begin_path(); c.ellipse(0.0, 0.0, 60.0, 34.0, 0.0, PI, TAU, false); c.fill();
                    c.stroke_style("#12151c"); c.line_width(4.0); c.stroke();
                    c.fill_style("#fff");
                    for (dx, dy, r) in [(-30.0, -14.0, 9.0), (6.0, -24.0, 11.0), (32.0, -10.0, 7.0)] { c.begin_path(); c.circle(dx, dy, r); c.fill(); }
                }
            }
            "peyote" => if (1.0..=3.4).contains(&t) {
                for i in 0..7 {
                    let fi = i as f32;
                    let x = px - dir * 700.0 + dir * (t - 1.0 - fi * 0.09) * 1100.0;
                    let y = FLOOR - 30.0 - (i % 3) as f32 * 24.0 - (t * 14.0 + fi).sin().abs() * 18.0;
                    coyote(c, x, y, dir, 0.55 + (i % 2) as f32 * 0.15, t + fi);
                }
            },
            "dmt" => {
                let r = 170.0 * ease(ramp(t, 0.8, 1.6)) * (1.0 - ramp(t, 3.6, 4.2));
                if r > 1.0 {
                    c.translate(ex, 250.0); c.comp("lighter");
                    for k in 0..4 {
                        c.save(); c.rotate(t * if k % 2 == 1 { -1.6 } else { 1.1 });
                        c.stroke_style(hsl((t * 120.0 + k as f32 * 70.0) % 360.0, 95.0, 65.0)); c.line_width(4.0); c.global_alpha(0.8);
                        let rr = r * (1.0 - k as f32 * 0.2);
                        c.begin_path();
                        for i in 0..=12 { let a = i as f32 / 12.0 * TAU; let q = if i % 2 == 1 { rr * 0.55 } else { rr }; if i == 0 { c.move_to(a.cos() * q, a.sin() * q); } else { c.line_to(a.cos() * q, a.sin() * q); } }
                        c.stroke();
                        c.restore();
                    }
                    c.fill_style(rad(0.0, 0.0, 4.0, 0.0, 0.0, r * 0.6).stop(0.0, "#ffffff").stop(1.0, "rgba(166,120,255,0)"));
                    c.begin_path(); c.circle(0.0, 0.0, r * 0.6); c.fill();
                }
            }
            "coke" => if (3.3..=4.6).contains(&t) {
                let a = (ramp(t, 3.3, 4.6) * PI).sin();
                c.fill_style("#ffffff"); c.global_alpha(a); c.translate(ex, 90.0); c.rotate(t * 3.0);
                for _ in 0..4 { c.rotate(PI / 2.0); c.begin_path(); c.move_to(0.0, -34.0); c.line_to(5.0, 0.0); c.line_to(-5.0, 0.0); c.close_path(); c.fill(); }
            },
            "ketamine" => {
                let w = 120.0 * ease(ramp(t, 0.8, 1.6)) * (1.0 - ramp(t, 3.6, 4.2));
                if w > 1.0 {
                    c.fill_style("#04060c"); c.begin_path(); c.ellipse(ex, FLOOR + 2.0, w, w * 0.22, 0.0, 0.0, TAU, false); c.fill();
                    c.stroke_style("rgba(143,211,255,0.8)"); c.line_width(4.0); c.stroke();
                }
            }
            "adderall" => {
                let hgt = 280.0 * ease(ramp(t, 1.1, 3.0));
                let (mut y, mut i) = (0.0, 0);
                while y < hgt {
                    c.fill_style(if i % 5 != 0 { "#f4f4f0" } else { "#e2e2da" }); c.stroke_style("rgba(0,0,0,0.15)"); c.line_width(1.0);
                    let w = 170.0 - y * 0.12; let off = (i as f32 * 2.3).sin() * 10.0;
                    c.fill_rect(ex - w / 2.0 + off, FLOOR - y - 7.0, w, 7.0); c.stroke_rect(ex - w / 2.0 + off, FLOOR - y - 7.0, w, 7.0);
                    y += 7.0; i += 1;
                }
            }
            "brownie" => {
                fd(c, 40.0); c.text_align("center"); c.text_baseline("alphabetic");
                if t > 0.9 && t < 2.2 { c.fill_style("#c98a4b"); c.fill_text(&".".repeat(1 + ((t * 3.0) as usize) % 3), h.0, h.1 - 20.0); }
                if t > 2.2 && t < 3.2 { c.fill_style("#ffd34d"); c.fill_text("*GRRRUMBLE*", h.0, h.1 - 20.0 + (t * 40.0).sin() * 3.0); }
            }
            "lean" => {
                let u = ease(ramp(t, 1.2, 4.2));
                if u > 0.0 { c.global_alpha(0.85); c.fill_style("#7a1fc4"); c.begin_path(); c.ellipse(ex, FLOOR + 4.0, 30.0 + 170.0 * u, 8.0 + 14.0 * u, 0.0, 0.0, TAU, false); c.fill(); }
            }
            "ayahuasca" => {
                let g = ease(ramp(t, 0.8, 2.2)) * (1.0 - ramp(t, 4.0, 4.6));
                if g > 0.0 {
                    c.line_cap("round");
                    for i in 0..7 {
                        let fi = i as f32;
                        let x0 = ex + (fi - 3.0) * 32.0; let top = FLOOR - 280.0 * g * (0.7 + 0.3 * ((i * 37) % 10) as f32 / 10.0);
                        c.stroke_style(if i % 2 == 1 { "#2e7d32" } else { "#43a047" }); c.line_width(12.0);
                        let tipx = ex + (fi * 1.3 + t * 2.0).sin() * 40.0;
                        c.begin_path(); c.move_to(x0, FLOOR);
                        c.bezier_to(x0 + 60.0 * (fi + t).sin(), FLOOR - 90.0 * g, x0 - 60.0 * (fi * 2.0 + t).cos(), top + 80.0, tipx, top);
                        c.stroke();
                        c.fill_style("#6fd46f"); c.begin_path(); c.ellipse(tipx, top, 14.0, 7.0, fi, 0.0, TAU, false); c.fill();
                    }
                }
            }
            _ => {}
        }
        c.restore();
        // particles
        for q in &self.fin.parts {
            let a = 1.0 - q.t / q.life; let s = q.size;
            c.save(); c.global_alpha(a.max(0.0)); c.translate(q.x, q.y); c.rotate(q.rot);
            match q.kind {
                "heart" => {
                    c.fill_style(q.color); c.begin_path(); c.move_to(0.0, s * 0.6);
                    c.bezier_to(-s, -s * 0.2, -s * 0.5, -s, 0.0, -s * 0.35); c.bezier_to(s * 0.5, -s, s, -s * 0.2, 0.0, s * 0.6); c.fill();
                }
                "ring" => { c.stroke_style(q.color); c.line_width(6.0); c.begin_path(); c.ellipse(0.0, 0.0, s, s * 0.45, 0.0, 0.0, TAU, false); c.stroke(); }
                "bubble" => { c.stroke_style(q.color); c.line_width(2.0); c.begin_path(); c.circle(0.0, 0.0, s); c.stroke(); }
                "paper" => {
                    c.fill_style(q.color); c.fill_rect(-s / 2.0, -s * 0.65, s, s * 1.3);
                    c.fill_style("rgba(0,0,0,0.25)"); for k in 0..4 { c.fill_rect(-s * 0.35, -s * 0.45 + k as f32 * 7.0, s * 0.7, 2.0); }
                }
                "z" => { c.fill_style(q.color); fd(c, s); c.text_align("center"); c.text_baseline("alphabetic"); c.fill_text("Z", 0.0, 0.0); }
                "leaf" => { c.fill_style(q.color); c.begin_path(); c.ellipse(0.0, 0.0, s, s * 0.45, 0.0, 0.0, TAU, false); c.fill(); }
                "drip" => {
                    c.fill_style(q.color); c.begin_path(); c.circle(0.0, 0.0, s * 0.5); c.fill();
                    c.begin_path(); c.move_to(-s * 0.5, 0.0); c.line_to(0.0, -s * 1.2); c.line_to(s * 0.5, 0.0); c.close_path(); c.fill();
                }
                "spark" => { c.stroke_style(q.color); c.line_width(3.0); c.begin_path(); c.move_to(0.0, 0.0); c.line_to(-q.vx * 0.03, -q.vy * 0.03); c.stroke(); }
                _ => { c.fill_style(q.color); c.fill_rect(-s / 2.0, -s / 2.0, s, s); }
            }
            c.restore();
        }
    }

    pub fn fin_draw_screen(&mut self, c: &mut Ctx) {
        if let Some(cur) = self.fin.cur.as_ref() {
            let (id, t) = (cur.id, cur.t);
            c.save();
            match id {
                "vape" => {
                    let a = if t < 2.6 { 0.95 * ramp(t, 1.2, 2.1) } else { 0.95 * (1.0 - ramp(t, 2.6, 3.5)) };
                    if a > 0.0 {
                        c.fill_style(rad(640.0, 400.0, 60.0, 640.0, 400.0, 760.0).stop(0.0, rgba(255.0, 235.0, 252.0, a)).stop(1.0, rgba(240.0, 190.0, 250.0, a * 0.9)));
                        c.fill_rect(0.0, 0.0, 1280.0, 720.0);
                    }
                }
                "adderall" => if t >= 3.2 {
                    let a = ramp(t, 3.2, 3.35); let s = 1.0 + (1.0 - a) * 2.0;
                    c.translate(640.0, 330.0); c.rotate(-0.18); c.scale(s, s); c.global_alpha(0.9 * a * (1.0 - ramp(t, 4.6, 5.1)));
                    c.stroke_style("#d0142c"); c.line_width(10.0); c.stroke_rect(-250.0, -60.0, 500.0, 120.0);
                    c.fill_style("#d0142c"); fd(c, 84.0); c.text_align("center"); c.text_baseline("middle");
                    c.fill_text("APPROVED", 0.0, 6.0);
                },
                "bathsalts" => {
                    for (i, b) in [1.0, 1.4, 1.8].iter().enumerate() {
                        let d = t - b; if !(0.0..=0.9).contains(&d) { continue; }
                        let a = 1.0 - d / 0.9; let grow = (d * 8.0).min(1.0);
                        c.save(); c.translate(640.0, 360.0); c.rotate(if i == 1 { 0.75 } else { -0.6 + i as f32 * 0.2 });
                        for k in -1..=1 {
                            let k = k as f32;
                            c.fill_style(rgba(255.0, 40.0, 0.0, 0.85 * a));
                            c.begin_path(); c.move_to(-520.0 * grow, k * 46.0); c.line_to(0.0, k * 46.0 - 12.0); c.line_to(520.0 * grow, k * 46.0); c.line_to(0.0, k * 46.0 + 12.0); c.close_path(); c.fill();
                        }
                        c.restore();
                    }
                }
                _ => {}
            }
            c.restore();
            return;
        }
        if self.state != "fight" || self.fight_phase != "finishPrompt" { return; }
        // ---- picker carousel
        let l = ids(); let i0 = l.iter().position(|x| *x == self.fin.sel).unwrap_or(0) as i32;
        c.save();
        c.fill_style(lin(0.0, 520.0, 0.0, 720.0).stop(0.0, "rgba(5,6,10,0)").stop(0.35, "rgba(5,6,10,0.8)").stop(1.0, "rgba(5,6,10,0.92)"));
        c.fill_rect(0.0, 520.0, 1280.0, 200.0);
        for d in -4i32..=4 {
            let id = l[((i0 + d).rem_euclid(l.len() as i32)) as usize];
            let it = stash::item(id);
            let x = 640.0 + d as f32 * 118.0; let big = d == 0;
            let sz = if big { 92.0 } else { 56.0 - d.abs() as f32 * 4.0 };
            c.global_alpha(if big { 1.0 } else { 0.75 - d.abs() as f32 * 0.13 });
            c.fill_style(rgba(it.rgb.0, it.rgb.1, it.rgb.2, if big { 0.28 } else { 0.12 }));
            c.begin_path(); c.circle(x, 612.0, sz * 0.62); c.fill();
            if big { c.stroke_style(it.color); c.line_width(3.0); c.stroke(); }
            stash::draw_item(c, id, x, 612.0, sz, self.t);
        }
        c.global_alpha(1.0); c.text_align("center"); c.text_baseline("middle");
        let it = stash::item(self.fin.sel);
        let (title, _, _, _) = meta(self.fin.sel);
        fd(c, 30.0); c.fill_style(it.color); c.fill_text(title, 640.0, 540.0);
        c.font("600 13px Arial"); c.fill_style("#cfd3da");
        let nm = it.short.unwrap_or(it.name).to_uppercase();
        c.fill_text(&format!("{nm} FINISHER   •   ← → PICK   •   ↓ ↓ E TO FINISH THEM"), 640.0, 690.0);
        c.restore();
    }
}

fn coyote(c: &mut Ctx, x: f32, y: f32, dir: f32, s: f32, t: f32) {
    c.save(); c.translate(x, y); c.scale(dir * s, s); c.comp("lighter");
    c.fill_style("rgba(255,162,77,0.75)"); c.stroke_style("rgba(255,230,180,0.9)"); c.line_width(3.0);
    c.begin_path(); c.ellipse(0.0, -40.0, 70.0, 26.0, 0.0, 0.0, TAU, false); c.fill();
    c.begin_path(); c.move_to(55.0, -55.0); c.line_to(110.0, -62.0); c.line_to(70.0, -30.0); c.close_path(); c.fill();
    c.begin_path(); c.move_to(70.0, -62.0); c.line_to(80.0, -90.0); c.line_to(90.0, -60.0); c.close_path(); c.fill();
    c.begin_path(); c.move_to(-65.0, -48.0); c.quad_to(-120.0, -70.0, -125.0, -30.0); c.quad_to(-100.0, -45.0, -65.0, -35.0); c.fill();
    let k = (t * 18.0).sin() * 18.0;
    c.line_width(9.0); c.stroke_style("rgba(255,162,77,0.8)");
    for (lx, lk) in [(-40.0, k), (-20.0, -k), (30.0, -k), (50.0, k)] { c.begin_path(); c.move_to(lx, -25.0); c.line_to(lx + lk, 0.0); c.stroke(); }
    c.restore();
}
