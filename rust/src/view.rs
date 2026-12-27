// HIGH OFFICE — how a fight is shown: the moving camera, sparks, shockwaves and flashes of light, and the order the
// 3D stage, the fighters and their effects are put together. Drawing only: the simulation never reads any of this, so
// two PCs in a LAN match stay in step whatever their graphics can do. If the graphics driver cannot run the 3D stages,
// or the player turns them off, the original flat stages in stage.rs are used instead.
use crate::fighter::*;
use crate::game::Game;
use crate::gfx::*;
use crate::set3d::{Finish, Lamp, Fx as LampFx, Set3D, Shot, View};

#[derive(Clone, Copy, Debug)]
pub struct Mote { x: f32, y: f32, vx: f32, vy: f32, t: f32, life: f32, w: f32, col: [f32; 3], g: f32 }
#[derive(Clone, Copy, Debug)]
struct Wave { x: f32, y: f32, t: f32, k: f32 }

/// Everything about the picture that lasts longer than one frame.
pub struct Vis {
    pub set: Option<Box<Set3D>>, pub failed: bool, pub view: View, live: bool, key: u32,
    motes: Vec<Mote>, waves: Vec<Wave>, flash: Vec<(Lamp, f32)>, punch: f32, tilt: f32, rad: f32, rad_at: (f32, f32), ab: f32, inv: f32, pub hype: f32, sh: f32, pub real_dt: f32, tv_t: f32,
    /// a film director holding the camera instead (see reel.rs): the view and how soft the background is; black bars and fade to black
    pub direct: Option<(View, f32)>, pub bars: f32, pub fade: f32,
}
impl Default for Vis {
    fn default() -> Self { Vis { set: None, failed: false, view: View::default(), live: false, key: 0, motes: vec![], waves: vec![], flash: vec![], punch: 0.0, tilt: 0.0, rad: 0.0, rad_at: (640.0, 360.0), ab: 0.0, inv: 0.0, hype: 0.0, sh: 0.0, real_dt: 0.0, tv_t: 0.0, direct: None, bars: 0.0, fade: 0.0 } }
}
fn lin(c: femtovg::Color) -> [f32; 3] { [c.r.powf(2.2), c.g.powf(2.2), c.b.powf(2.2)] }
fn ease(cur: &mut f32, to: f32, rate: f32, dt: f32) { *cur += (to - *cur) * (1.0 - (-rate * dt).exp()); }

impl Game {
    /// Is the 3D picture on? Builds it the first time.
    pub fn set_ready(&mut self, c: &mut Ctx) -> bool {
        if self.settings.gfx == 3 || self.vis.failed { return false; }
        if self.vis.set.is_none() {
            match Set3D::new(c) { Ok(s) => self.vis.set = Some(Box::new(s)), Err(e) => { self.vis.failed = true; crate::plat::log(&format!("3D stages off: {e}")); c.rebind_target(); return false; } }
        }
        true
    }

    // ---------------------------------------------------------------- the camera
    /// Where the camera wants to be for this moment of the fight.
    fn fight_view(&self) -> (View, f32) {
        let (a, b) = (&self.fs[0], &self.fs[1]);
        let gap = (a.x - b.x).abs(); let mut z = clamp(1280.0 / (gap + 600.0), 1.0, 1.24); let mut cx = self.cam.x + 640.0; let mut rate = 7.0; let mut roll = 0.0;
        let mid = (a.x + b.x) / 2.0; let base = 236.0; let mut foot = base;
        cx += (mid - cx) * clamp((z - 1.0) * 3.0, 0.0, 0.7);
        let head = |f: &Fighter| f.y - 235.0 * f.sz;
        match self.fight_phase {
            "intro" => { // each side gets a look, then pull back
                let t = self.phase_t; rate = 5.5;
                if t < 0.75 { z = 1.75; cx = a.x + 70.0; foot = 300.0; roll = -0.02; rate = 9.0; } else if t < 1.45 { z = 1.75; cx = b.x - 70.0; foot = 300.0; roll = 0.02; rate = 9.0; }
            }
            "roundEnd" if self.phase_t < 1.5 && self.timer > 0.0 => { let l = &self.fs[1 - self.round_winner.min(1)]; z = 1.4; cx = l.x * 0.6 + mid * 0.4; roll = 0.035 * l.facing; foot = 262.0; rate = 6.0; }
            "over" => { let w = if self.last_result.map(|r| r.won || (r.versus && r.winner == 1)).unwrap_or(true) { a } else { b }; z = 1.32 + 0.05 * self.phase_t.min(3.0); cx = w.x + w.facing * 40.0; foot = 275.0; rate = 2.2; }
            _ => {}
        }
        if let (Some(o), true) = (self.cb.super_owner, self.cb.freeze_t > 0.0) { let f = &self.fs[o.min(1)]; z = 1.7; cx = f.x + f.facing * 90.0; foot = 285.0; roll = -0.05 * f.facing; rate = 14.0; }
        else { z *= self.cam.zoom.max(1.0); }
        // keep both heads in the picture, pulling back rather than losing anybody's feet
        let top = head(a).min(head(b)); let need = 600.0 - top + 46.0;
        if self.cb.freeze_t <= 0.0 && self.fight_phase != "intro" { z = z.min(660.0 / need.max(1.0)).max(0.84); }
        let mut cy = 600.0 - foot / z; let over = (cy - 360.0 / z) - (top - 34.0); if over > 0.0 { cy = (cy - over).max(600.0 - 332.0 / z); }
        let half = 640.0 / z; if half * 2.0 < 2160.0 { cx = clamp(cx, half - 80.0, 2080.0 - half); } else { cx = 1000.0; }
        (View { cx, cy, z, roll, d: 9.0, ey: 1.9, yaw: 0.0 }, rate)
    }
    fn step_view(&mut self, dt: f32) -> View {
        let (to, rate) = self.fight_view(); let v = &mut self.vis; let first = !v.live || v.key != self.fight_seq; v.live = true; v.key = self.fight_seq;
        if first { v.view = to; v.motes.clear(); v.waves.clear(); v.flash.clear(); v.hype = 0.0; }
        let w = &mut v.view;
        ease(&mut w.cx, to.cx, rate, dt); ease(&mut w.cy, to.cy, rate * 1.15, dt); ease(&mut w.z, to.z, rate * 0.8, dt); ease(&mut w.roll, to.roll, rate, dt);
        let mut o = v.direct.map(|d| d.0).unwrap_or(*w); let t = self.t;
        o.z *= 1.0 + v.punch; o.roll += v.tilt;
        // shake: two smooth wobbles that never line up, plus a little roll
        let s = v.sh; o.cx += ((t * 71.0).sin() * 0.7 + (t * 113.0).sin() * 0.5) * s; o.cy += ((t * 89.0).sin() * 0.6 + (t * 131.0).cos() * 0.4) * s * 0.75; o.roll += (t * 97.0).sin() * s * 0.0009;
        if v.direct.is_some() { return o; }
        o.cx += (t * 0.31).sin() * 5.0; o.cy += (t * 0.43).sin() * 2.5; // breathing, like a hand-held camera
        o.d = 9.0 / o.z.max(0.5).powf(0.45); o.ey = clamp(1.85 + (356.0 - o.cy) / 100.0 * 0.55, 1.15, 4.6); o.yaw = (o.cx - 1000.0) * 0.00003 + (t * 0.17).sin() * 0.004;
        o
    }

    /// Turn what just happened in the fight into light, sparks and lens effects.
    fn step_vis(&mut self, dt: f32) {
        let hits = std::mem::take(&mut self.cb.hits); let now = self.t; let fl = self.floor_y; let v = &mut self.vis;
        let frozen = self.hitstop > 0.0; let sdt = if self.paused { 0.0 } else if frozen { dt * 0.12 } else { dt * self.slowmo };
        for h in hits {
            let col = lin(h.col); let k = h.pow;
            if h.kind == 2 { v.waves.push(Wave { x: h.x, y: h.y, t: 0.0, k: 1.5 }); v.rad = v.rad.max(1.0); v.rad_at = (h.x, h.y); v.ab = v.ab.max(0.014); v.punch = v.punch.max(0.07); v.inv = if self.cb.impact_frames { 0.07 } else { 0.0 }; continue; }
            let block = h.kind == 1;
            v.flash.push((Lamp { p: [h.x / 100.0, (fl - h.y) / 100.0, 1.1], r: 4.0 + 5.0 * k, c: if block { [0.5, 0.75, 1.0] } else { [0.4 + col[0] * 0.6, 0.35 + col[1] * 0.6, 0.25 + col[2] * 0.6] }, k: 2.0 + 4.5 * k, fx: LampFx::Steady, ph: 0.0 }, 0.0));
            if k > 0.6 { v.waves.push(Wave { x: h.x, y: h.y, t: 0.0, k: 0.45 + 0.6 * k }); v.rad = v.rad.max(0.4 * k); v.rad_at = (h.x, h.y); v.ab = v.ab.max(0.006 * k); v.tilt = (if h.x > v.view.cx { 1.0 } else { -1.0 }) * 0.012 * k; }
            v.punch = v.punch.max(0.012 + 0.03 * k); v.hype = (v.hype + 0.05 + 0.12 * k).min(1.0);
            let n = if block { 9 } else { (10.0 + 26.0 * k) as i32 };
            for i in 0..n {
                let a = rnd() * TAU; let sp = (240.0 + 820.0 * rnd() * (0.45 + k)) * if block { 0.6 } else { 1.0 }; let hot = i % 3 == 0;
                v.motes.push(Mote { x: h.x, y: h.y, vx: a.cos() * sp, vy: a.sin() * sp - 170.0, t: 0.0, life: 0.22 + 0.5 * rnd() * (0.6 + 0.6 * k), w: 1.6 + 2.6 * rnd(), g: 1500.0, col: if hot { [1.0, 1.0, 0.92] } else if block { [0.55, 0.8, 1.0] } else { [h.col.r, h.col.g, h.col.b] } });
            }
        }
        if v.motes.len() > 420 { let n = v.motes.len() - 420; v.motes.drain(..n); }
        for m in &mut v.motes { m.t += sdt; m.vy += m.g * sdt; m.vx *= 1.0 - 1.8 * sdt; m.x += m.vx * sdt; m.y += m.vy * sdt; if m.y > fl && m.vy > 0.0 { m.y = fl; m.vy *= -0.42; m.vx *= 0.6; } }
        v.motes.retain(|m| m.t < m.life);
        for w in &mut v.waves { w.t += sdt.max(dt * 0.3); } v.waves.retain(|w| w.t < 0.5); while v.waves.len() > 4 { v.waves.remove(0); }
        for f in &mut v.flash { f.1 += dt; } v.flash.retain(|f| f.1 < 0.3); while v.flash.len() > 3 { v.flash.remove(0); }
        ease(&mut v.punch, 0.0, 9.0, dt); ease(&mut v.tilt, 0.0, 8.0, dt); ease(&mut v.rad, 0.0, 9.0, dt); ease(&mut v.ab, 0.0, 7.0, dt); v.inv = (v.inv - dt).max(0.0); v.hype = (v.hype - dt * 0.16).max(0.0);
        let big = self.fs.iter().map(|f| f.combo).max().unwrap_or(0); if big >= 4 { v.hype = v.hype.max((big as f32 * 0.09).min(1.0)); } if matches!(self.fight_phase, "over" | "finisher" | "finishPrompt") { v.hype = 1.0; }
        v.sh = self.cam.shake * 0.8; let _ = now;
    }
    /// Projectiles, beams and burning hands light the set too.
    fn fight_lamps(&self) -> Vec<Lamp> {
        let fl = self.floor_y; let mut o: Vec<Lamp> = vec![]; let v = &self.vis;
        for (l, t) in &v.flash { let mut l = *l; let k = 1.0 - t / 0.3; l.k *= k * k; o.push(l); }
        for p in self.cb.projs.iter().filter(|p| p.delay <= 0.0 && !p.dead).take(2) { o.push(Lamp { p: [p.x / 100.0, (fl - p.y) / 100.0, 0.7], r: 5.5, c: lin(css(p.color)), k: 3.2, fx: LampFx::Steady, ph: 0.0 }); }
        for f in &self.fs {
            let (x, y) = (f.x / 100.0, (fl - f.y) / 100.0);
            if let (Some(s), "special") = (&f.sp, f.state) { if s.kind == "beam" && s.t > 0.2 && s.t < 0.95 { o.push(Lamp { p: [x + f.facing * 2.6, y + 1.6, 0.8], r: 8.0, c: lin(css(s.d.color)), k: 6.0, fx: LampFx::Steady, ph: 0.0 }); } }
            if f.state == "super" || (f.meter >= 100.0 && f.hp > 0.0) { let c = if f.super_def.color.is_empty() { "#7fe9ff" } else { f.super_def.color }; o.push(Lamp { p: [x - f.facing * 0.4, y + 1.2, -0.9], r: 5.0, c: lin(css(c)), k: if f.state == "super" { 7.0 } else { 2.0 + 0.6 * (self.t * 9.0).sin() }, fx: LampFx::Steady, ph: 0.0 }); }
        }
        o.truncate(6); o
    }
    fn draw_motes(&self, c: &mut Ctx) {
        if self.vis.motes.is_empty() { return; }
        c.save(); c.comp("lighter"); c.line_cap("round");
        for m in &self.vis.motes {
            let k = 1.0 - m.t / m.life; let l = 0.022 + 0.02 * k; let col = rgba(m.col[0] * 255.0, m.col[1] * 255.0, m.col[2] * 255.0, k);
            c.stroke_style(col); c.line_width(m.w * (0.4 + 0.6 * k)); c.begin_path(); c.move_to(m.x, m.y); c.line_to(m.x - m.vx * l, m.y - m.vy * l); c.stroke();
        }
        c.restore();
    }
    pub fn finish_fx(&self, v: &View) -> Finish {
        let s = &self.vis; let mut f = Finish { t: self.t, ab: s.ab, rad: if s.rad > 0.02 { s.rad } else { 0.0 }, inv: if s.inv > 0.0 { 1.0 } else { 0.0 }, bars: s.bars, fade: s.fade, ..Default::default() };
        let (x, y) = v.to_screen(s.rad_at.0, s.rad_at.1); f.ctr = (x / 1280.0, y / 720.0);
        for (i, w) in s.waves.iter().enumerate().take(4) { let (x, y) = v.to_screen(w.x, w.y); let p = w.t / 0.5; f.waves[i] = [x / 1280.0, y / 720.0, 0.02 + p.powf(0.7) * 0.62 * w.k.min(1.4), (1.0 - p) * (1.0 - p) * w.k]; }
        f
    }

    /// The live screens in the cave.
    pub fn draw_tvs(&mut self, c: &mut Ctx, set: &Set3D) {
        if self.t - self.vis.tv_t < 0.05 && self.t >= self.vis.tv_t { return; } self.vis.tv_t = self.t;
        c.begin_offscreen(set.tv, false);
        for i in 0..8 { c.save(); c.translate((i % 4) as f32 * 128.0, (i / 4) as f32 * 96.0); c.scale(128.0 / 76.0, 96.0 / 45.0); self.draw_tv(c, 0.0, 0.0, 76.0, 45.0, i, self.t); c.restore(); }
        c.end_offscreen();
    }

    /// A whole fight frame under the score display. False = the caller should draw it the old way.
    pub fn draw_fight_3d(&mut self, c: &mut Ctx) -> bool {
        if !self.set_ready(c) { return false; }
        let Some(mut set) = self.vis.set.take() else { return false };
        let dt = self.dt.min(0.05); self.step_vis(dt); let v = self.step_view(if self.paused { 0.0 } else { dt });
        set.pace(self.vis.real_dt); set.quality(self.settings.gfx);
        let ok = self.compose(c, &mut set, &v); self.vis.set = Some(set);
        if !ok { self.vis.failed = true; }
        ok
    }
    fn compose(&mut self, c: &mut Ctx, set: &mut Set3D, v: &View) -> bool {
        let Some(layer) = set.actor_layer(c) else { return false };
        let stage = self.stage_current(); if stage == "cave" { self.draw_tvs(c, set); }
        c.begin_offscreen(layer, true); c.scale(layer.w as f32 / 1280.0, layer.h as f32 / 720.0); v.apply(c); self.draw_bodies(c); c.end_offscreen();
        let lamps = self.fight_lamps();
        let shot = Shot { stage, view: *v, t: self.t, dt: self.dt, hype: self.vis.hype, dim: 0.0, blur: self.vis.direct.map(|d| d.1).unwrap_or(0.55), flashes: &lamps, actors: true, fans: true };
        let Some((bg, lit)) = set.render(c, &shot) else { return false };
        c.draw_image_wh(bg, 0.0, 0.0, 1280.0, 720.0);
        c.save(); v.apply(c);
        self.stash_draw_world_back(c); self.combat_draw_world(c, Some(lit)); self.draw_motes(c); self.fin_draw_world(c); self.stash_draw_world_front(c);
        c.restore();
        let fin = self.finish_fx(v);
        if let Some(p) = set.finish(c, &fin) { c.draw_image_wh(p, 0.0, 0.0, 1280.0, 720.0); }
        true
    }
}
