// HIGH OFFICE — THE GARAGE (chill mode): first-person loop (port of js/garage/main.js).
// Movement + collision, interaction, the trip model, rendering (scene → post FX → canvas), HUD, trip journal,
// menu, blackouts and memory gaps. The place itself is in room.rs and is drawn by the 3D stage renderer (set3d);
// what you can do in it is in fun.rs. The HUD is drawn with the 2D canvas on top.
pub mod arcade;
pub mod book;
pub mod critters;
pub mod drive;
pub mod engine;
pub mod fun;
pub mod pals;
pub mod pool;
pub mod room;
pub mod trips;
pub mod world;

use std::collections::HashSet;
use std::f32::consts::TAU;

use glow::HasContext;

use crate::audio;
use crate::gfx::{rad, rnd, Ctx, Img};
use crate::input::{Input, A};
use crate::plat::{self, KeyCode};
use crate::set3d::{Finish, Moving, Pic, RoomShot, Set3D, V3};
use critters::{Critters, Eye};
use engine::*;
use fun::{Act, Cam, Fun, Pad, Told};
use trips::{drugs, Chans, Ev, Trips};
use world::{Kind, Seat, World};

const W: f32 = 1280.0; const H: f32 = 720.0;
const FD: &str = "Bungee"; const FB: &str = "Arial";
fn clamp(v: f32, a: f32, b: f32) -> f32 { if v < a { a } else if v > b { b } else { v } }
fn pick_of<T: Copy>(l: &[T]) -> T { l[((rnd() * l.len() as f32) as usize).min(l.len() - 1)] }

pub struct Settings { pub vis: f32, pub safe: bool, pub sens: f32 }
struct Player { x: f32, z: f32, yaw: f32, pitch: f32, t_yaw: f32, t_pitch: f32, seat: Option<Seat>, eye: f32, bob: f32, vx: f32, vz: f32 }
impl Default for Player { fn default() -> Self { Player { x: 5.0, z: 4.9, yaw: -0.82, pitch: -0.10, t_yaw: -0.82, t_pitch: -0.10, seat: None, eye: 1.65, bob: 0.0, vx: 0.0, vz: 0.0 } } }
struct Toast { msg: String, col: String, t: f32, dur: f32 }
struct Puff { x: f32, y: f32, vx: f32, vy: f32, r: f32, t: f32, life: f32 }
struct Held { id: &'static str, t: f32, smoke: bool, puffed: bool }
struct Black { t: f32, why: &'static str, woke: bool }
struct Thought { text: &'static str, col: String, t: f32 }
struct Buf { t: Target, img: Img }

pub struct Garage {
    gl: Gl, post: Prog, vao: glow::VertexArray,
    world: World, crit: Critters, trips: Trips, ch: Chans,
    bufs: Option<[Buf; 2]>, shown: usize, size: (u32, u32),
    set: Settings, p: Player, t: f32, wt: f32, pub started: bool, pub menu: bool, sel: usize, menu_hits: Vec<(f32, f32, f32, f32)>,
    target: Option<usize>, held: Option<Held>, toasts: Vec<Toast>, later: Vec<(f32, &'static str, &'static str, f32)>, cool: f32, tv: usize,
    journal: bool, black: Option<Black>, gap: f32, puffs: Vec<Puff>, said: HashSet<&'static str>, thought: Option<Thought>, think_t: f32,
    freeze: f32, frame_n: u32, scr: i32, station: usize, muted: bool, exit: bool, pin_journal: bool, j_page: usize, j_pages: usize,
    /// light switch setting, and the garage door: how far up it is and where it is going
    mood: usize, door: f32, door_to: f32,
    /// the things to do, this frame's controls for them, whether the button has been let go since one began, and what the whiteboard shows
    fun: Fun, pad: Pad, armed: bool, board: u32, view: Cam, hyd: f32,
}
/// Pictures standing in the room this frame.
#[derive(Default)]
pub struct Pics { pub mb: MB, pub v: Vec<Pic> }
impl Pics {
    pub fn add(&mut self, tex: glow::Texture, emis: f32, cut: f32, alpha: f32, f: impl FnOnce(&mut MB)) {
        let from = self.mb.d.len(); f(&mut self.mb); let to = self.mb.d.len();
        if let Some(l) = self.v.last_mut() { if l.tex == tex && l.emis == emis && l.cut == cut && l.alpha == alpha && l.to == from { l.to = to; return; } }
        self.v.push(Pic { tex, emis, cut, alpha, from, to });
    }
    /// A picture standing at `p` (its foot) that turns to face the camera at `e`.
    pub fn stand(&mut self, tex: glow::Texture, p: V3, w: f32, h: f32, e: V3, col: [f32; 4], emis: f32) {
        let a = (e[0] - p[0]).atan2(e[2] - p[2]); let (s, k) = a.sin_cos(); let q = |x: f32, y: f32| [p[0] + k * x * w, p[1] + y * h, p[2] - s * x * w];
        self.add(tex, emis, 0.4, 1.0, |m| { m.quad(q(-0.5, 0.0), q(0.5, 0.0), q(0.5, 1.0), q(-0.5, 1.0), col); });
    }
}

fn load_settings() -> Settings {
    let mut s = Settings { vis: 1.0, safe: false, sens: 1.0 };
    if crate::game::test_mode() { return s; }
    if let Some(t) = plat::load("garage.txt") {
        for l in t.lines() {
            if let Some((k, v)) = l.split_once('=') {
                match k.trim() { "vis" => s.vis = v.trim().parse().unwrap_or(1.0), "safe" => s.safe = v.trim() == "1", "sens" => s.sens = v.trim().parse().unwrap_or(1.0), _ => {} }
            }
        }
    }
    s
}
fn name_of(id: &str) -> String { match id { "caffeine" => "Caffeine".into(), "alcohol" => "Alcohol".into(), _ => crate::stash::find_item(id).map(|i| i.name.to_string()).unwrap_or_else(|| id.to_string()) } }
fn color_of(id: &str) -> String { match id { "caffeine" => "#c98a4b".into(), "alcohol" => "#e0b33a".into(), _ => crate::stash::find_item(id).map(|i| i.color.to_string()).unwrap_or_else(|| "#ffffff".into()) } }

impl Garage {
    pub fn new(c: &mut Ctx) -> Result<Garage, String> {
        let gl = c.gl.clone().ok_or("no GL context")?;
        let post = compile(&gl, QUAD_VS, trips::POST_FS, trips::POST_U).map_err(|e| format!("post shader: {e}"))?;
        let world = world::build(c, &gl);
        let crit = Critters::new(c, &gl, room::AQ);
        let vao = unsafe { gl.create_vertex_array()? };
        c.rebind_target();
        Ok(Garage {
            gl, post, vao, world, crit, trips: Trips::default(), ch: Chans::default(), bufs: None, shown: 0, size: (0, 0),
            set: load_settings(), p: Player::default(), t: 0.0, wt: 0.0, started: false, menu: true, sel: 0, menu_hits: vec![],
            target: None, held: None, toasts: vec![], later: vec![], cool: 0.0, tv: 0, journal: false, black: None, gap: 0.0, puffs: vec![],
            said: HashSet::new(), thought: None, think_t: 6.0, freeze: 0.0, frame_n: 0, scr: -1, station: 0, muted: false, exit: false, pin_journal: false, j_page: 0, j_pages: 1, mood: 0, door: 1.0, door_to: 1.0,
            fun: Fun::load(), pad: Pad::default(), armed: true, board: u32::MAX, view: Cam { e: [0.0; 3], yaw: 0.0, pitch: 0.0, fov: 70.0 }, hyd: 0.0,
        })
    }
    /// Come in (fresh or again): the trip model and player reset, the world stays loaded.
    pub fn open(&mut self) {
        self.trips = Trips::default(); self.ch = Chans::default(); self.p = Player::default(); self.said.clear();
        self.toasts.clear(); self.later.clear(); self.puffs.clear(); self.held = None; self.black = None; self.thought = None;
        self.gap = 0.0; self.freeze = 0.0; self.think_t = 6.0; self.started = false; self.menu = true; self.sel = 0; self.exit = false;
        self.fun.stop(&mut Told::default()); self.fun.pals.tex = self.world.pals.iter().map(|p| p.tex).collect();
        audio::garage_beat(self.fun.mixer.beat); audio::garage_enter(self.station);
    }
    pub fn leave(&mut self) { self.fun.stop(&mut Told::default()); self.fun.book.flush(); audio::garage_exit(); }
    pub fn wants_lock(&self) -> bool { !self.menu }
    fn save(&self) {
        if crate::game::test_mode() { return; }
        plat::store("garage.txt", &format!("vis={}\nsafe={}\nsens={}\n", self.set.vis, if self.set.safe { 1 } else { 0 }, self.set.sens));
    }

    // ---------------------------------------------------------------- messages
    fn toast(&mut self, msg: impl Into<String>, col: impl Into<String>, dur: f32) {
        self.toasts.push(Toast { msg: msg.into(), col: col.into(), t: 0.0, dur });
        if self.toasts.len() > 4 { self.toasts.remove(0); }
    }
    fn say_once(&mut self, k: &'static str, msg: &str, col: &str) { if self.said.insert(k) { self.toast(msg, col, 5.0); } }
    fn sober(&mut self) { self.trips.sober(); self.said.clear(); self.toast("Sobered up. Fresh start.", "#9fe3ff", 4.0); }
    fn cycle_vis(&mut self) { self.set.vis = if self.set.vis > 0.9 { 0.6 } else if self.set.vis > 0.5 { 0.3 } else { 1.0 }; self.save(); }

    // ---------------------------------------------------------------- interaction
    fn forward(&self) -> [f32; 3] { let cp = self.p.pitch.cos(); [self.p.yaw.sin() * cp, self.p.pitch.sin(), -self.p.yaw.cos() * cp] }
    fn eye_pos(&self) -> [f32; 3] { [self.p.x, self.p.eye, self.p.z] }
    fn pick(&self) -> Option<usize> {
        let e = self.eye_pos(); let f = self.forward(); let mut best = None; let mut bt = 2.7f32;
        for (i, it) in self.world.interact.iter().enumerate() {
            if self.p.seat.is_some() && it.kind == Kind::Seat || it.kind == Kind::Tv && e[2] < -2.5 { continue; } // already sitting: reach past the cushions
            let (vx, vy, vz) = (it.x - e[0], it.y - e[1], it.z - e[2]); let tp = vx * f[0] + vy * f[1] + vz * f[2];
            if tp < 0.15 || tp > bt { continue; }
            let (px, py, pz) = (vx - f[0] * tp, vy - f[1] * tp, vz - f[2] * tp);
            if (px * px + py * py + pz * pz).sqrt() < it.r { best = Some(i); bt = tp; }
        }
        best
    }
    fn sit(&mut self, s: Seat) {
        self.p.seat = Some(s); self.p.x = s.x; self.p.z = s.z; self.p.yaw = s.yaw; self.p.t_yaw = s.yaw; self.p.t_pitch = -0.12;
        self.toast(if s.low { "You sink into the beanbag. You live here now." } else { "You sink into the couch." }, "#ffd9a0", 4.0);
    }
    fn stand(&mut self) { if let Some(s) = self.p.seat.take() { self.p.x = s.x + s.yaw.sin() * 0.75; self.p.z = s.z - s.yaw.cos() * 0.75; } }
    fn use_it(&mut self) {
        if self.cool > 0.0 || self.black.is_some() { return; }
        let Some(ti) = self.target else { if self.p.seat.is_some() { self.stand(); } return };
        let it = self.world.interact[ti].clone();
        self.cool = 0.6;
        match it.kind {
            Kind::Drug => {
                let Some(d) = self.trips.use_drug(it.id) else { return };
                audio::garage_sfx(d.sfx);
                self.held = Some(Held { id: it.id, t: 0.0, smoke: matches!(d.sfx, "smoke" | "bong" | "vape"), puffed: false });
                let msg = format!("{}: {}  •  {}", d.verb, name_of(it.id), d.real); let col = color_of(it.id);
                self.toast(msg, col, 5.0);
                if d.d >= 20.0 { self.later.push((2.6, "Nothing yet... it takes a while to kick in.", "#9aa3ad", 4.0)); }
                if self.trips.count(it.id) == 3 { self.toast("That's three. Stacking doses stacks the effects AND the risks.", "#ffb347", 5.0); }
            }
            Kind::Snack | Kind::Drink => {
                let Some(c) = self.trips.consume(it.id) else { return };
                audio::garage_sfx(c.sfx);
                self.held = Some(Held { id: it.id, t: 0.0, smoke: false, puffed: false });
                let extra = if it.kind == Kind::Snack { if self.trips.body.munch < 0.15 { "  •  that hit the spot" } else { "" } }
                    else if c.dose == Some("alcohol") { "  •  alcohol stacks with downers" } else if c.dose == Some("caffeine") { "  •  caffeine kicks in soon" } else { "" };
                self.toast(format!("{}: {}{}", c.verb, c.name, extra), "#ffe6a0", 4.0);
                if it.id == "absinthe" { self.later.push((9.0, "(The \"green fairy\" is a 19th-century myth. Absinthe is just very strong alcohol: that one counts double.)", "#9be15d", 6.0)); }
            }
            Kind::Tank => {
                audio::garage_sfx(if it.act == "tap" { "tap" } else { "flakes" });
                let m = if it.act == "tap" { self.crit.tap() } else { self.crit.feed() };
                self.toast(m, "#7fe3ff", 4.0);
            }
            Kind::Seat => if let Some(s) = it.seat { self.sit(s); },
            Kind::Tv => { self.tv = (self.tv + 1) % world::TV_CH.len(); audio::garage_sfx("tv"); self.toast(format!("TV: {}", world::TV_CH[self.tv]), "#ffffff", 4.0); }
            Kind::Juke => { self.station = (self.station + 1) % audio::STATIONS.len(); audio::garage_station(self.station); self.toast(format!("Jukebox: {}", audio::STATIONS[self.station]), "#ff9fe6", 4.0); }
            Kind::Act => self.start(it.act),
        }
    }
    fn start(&mut self, act: &'static str) {
        match act {
            "fight" => self.exit = true,
            "lights" => { self.mood = (self.mood + 1) % 4; audio::garage_sfx("click"); self.toast(format!("Lights: {}", room::MOODS[self.mood]), "#ffe6a0", 3.0); if self.mood == 1 { self.say_once("party", "Word gets around fast. Expect company.", "#ff9fe6"); } }
            "door" => { self.door_to = 1.0 - self.door_to; audio::garage_sfx("shutter"); }
            _ => {
                let mut told = Told::default(); if self.fun.start(act, &mut told, self.t) { self.p.seat = None; self.armed = false; self.toasts.retain(|q| q.t > 0.2); }
                self.hear(told);
            }
        }
    }
    /// Do what an activity asks for.
    fn hear(&mut self, told: Told) {
        for (m, col, d) in told.say { self.toast(m, col, d); }
        if told.open_door && self.door_to < 1.0 { self.door_to = 1.0; audio::garage_sfx("shutter"); }
        if let Some(s) = told.station { if self.station != s { self.station = s; audio::garage_station(s); } }
        if let Some((x, z, yaw)) = told.stand { self.p.x = x; self.p.z = z; self.p.yaw = yaw; self.p.t_yaw = yaw; self.p.t_pitch = -0.1; self.p.pitch = -0.1; self.collide(); }
    }
    fn quit_act(&mut self) { let mut told = Told::default(); self.fun.stop(&mut told); self.hear(told); audio::garage_sfx("click"); }
    /// Things that move about keep their "press E" spot with them.
    fn sync(&mut self) {
        let car = self.fun.drive.car.p; let rc = self.fun.drive.rc.p; let dog = self.fun.pals.dog.p; let ball = self.fun.pals.dog.ball(); let off = self.fun.drive.off;
        for it in &mut self.world.interact {
            if it.kind != Kind::Act { continue; }
            match it.act { "car" => { it.x = car[0]; it.z = car[2]; it.verb = if off { "Drive" } else { "Uncover" }; } "rc" => { it.x = rc[0]; it.z = rc[2]; it.y = rc[1] + 0.2; } "dog" => { it.x = dog[0]; it.z = dog[2]; it.y = 0.32; } "toy" => { let b = ball.unwrap_or([0.0, -50.0, 0.0]); it.x = b[0]; it.y = b[1]; it.z = b[2]; } _ => {} }
        }
    }
    /// Everything solid right now: the furniture, the door when it is down, and the parked car.
    fn solid(&self, car: bool) -> Vec<world::Collider> {
        let mut v = self.world.colliders.clone(); if self.door < 0.6 { v.push(world::Collider { x0: room::DOOR.0, z0: -room::RD - 0.1, x1: room::DOOR.1, z1: -room::RD + 0.12 }); }
        if car { for (x, z, r) in self.fun.drive.car_box() { let q = r * 0.62; v.push(world::Collider { x0: x - q, z0: z - q, x1: x + q, z1: z + q }); } } v
    }
    fn collide(&mut self) {
        let r = 0.28; let solid = self.solid(true); let p = &mut self.p;
        p.z = clamp(p.z, -28.6, room::RD - 0.32); let lx = if p.z < -room::RD { 33.0 } else { room::RW - 0.3 }; p.x = clamp(p.x, -lx, lx);
        for c in &solid {
            let (qx, qz) = (clamp(p.x, c.x0, c.x1), clamp(p.z, c.z0, c.z1)); let (dx, dz) = (p.x - qx, p.z - qz); let d = (dx * dx + dz * dz).sqrt();
            if d < r {
                if d > 1e-4 { p.x = qx + dx / d * r; p.z = qz + dz / d * r; }
                else { // inside: push out the shortest way
                    let o = [(c.x0 - r - p.x, 0.0), (c.x1 + r - p.x, 0.0), (0.0, c.z0 - r - p.z), (0.0, c.z1 + r - p.z)];
                    let b = o.iter().min_by(|a, b| (a.0 + a.1 as f32).abs().total_cmp(&(b.0 + b.1 as f32).abs())).copied().unwrap_or((0.0, 0.0));
                    p.x += b.0; p.z += b.1;
                }
            }
        }
    }

    // ---------------------------------------------------------------- update
    fn update(&mut self, dt: f32, mv: (f32, f32), sprint: bool) -> Chans {
        self.door += clamp(self.door_to - self.door, -dt * 0.42, dt * 0.42);
        self.t += dt; self.cool = (self.cool - dt).max(0.0);
        self.trips.seated = self.p.seat.is_some();
        let ch = self.trips.update(dt);
        let g = |k: &str| ch.g(k);
        self.wt += dt * (1.0 - g("slow") * 0.45).max(0.5);
        let locked = !self.menu && !self.fun.busy();
        // look (lag = ketamine, benzos, nitrous... the camera trails your hand)
        let lag = g("lag"); let f = 1.0 - (-dt * 28.0 / (1.0 + 9.0 * lag)).exp();
        // spice: every so often you lock up, staring at nothing, and can't move or look away
        self.freeze = (self.freeze - dt).max(0.0);
        if g("freeze") > 0.3 && self.freeze <= 0.0 && self.black.is_none() && rnd() < dt * 0.07 * g("freeze") {
            self.freeze = 2.5 + rnd() * 1.5; self.toast("You've been staring at the same spot. For how long?", "#9be15d", 4.0);
        }
        if self.freeze > 0.0 { self.p.t_yaw = self.p.yaw; self.p.t_pitch = self.p.pitch; }
        self.p.yaw += (self.p.t_yaw - self.p.yaw) * f; self.p.pitch += (self.p.t_pitch - self.p.pitch) * f;
        // move
        let speed_mul = clamp(1.0 + g("speed") - g("body") * 0.3, 0.3, 1.7);
        let (mut mx, mut mz) = mv;
        if locked && self.black.is_none() && (mx != 0.0 || mz != 0.0) && self.p.seat.is_some() { self.stand(); }
        if !locked || self.black.is_some() || self.p.seat.is_some() || self.freeze > 0.0 { mx = 0.0; mz = 0.0; }
        let sp = if sprint { 4.0 } else { 2.5 } * speed_mul;
        let (sx, sz) = (self.p.yaw.cos(), self.p.yaw.sin()); let (fx, fz) = (self.p.yaw.sin(), -self.p.yaw.cos());
        let (tx, tz) = (fx * mz + sx * mx, fz * mz + sz * mx); let tl = (tx * tx + tz * tz).sqrt();
        let mag = tl.min(1.0); let (tx, tz) = if tl > 1e-4 { (tx / tl * sp * mag, tz / tl * sp * mag) } else { (0.0, 0.0) };
        let acc = 1.0 - (-dt * 10.0 / (1.0 + 2.0 * lag + g("body"))).exp();
        self.p.vx += (tx - self.p.vx) * acc; self.p.vz += (tz - self.p.vz) * acc;
        if self.p.seat.is_none() { self.p.x += self.p.vx * dt; self.p.z += self.p.vz * dt; self.collide(); }
        let moving = (self.p.vx * self.p.vx + self.p.vz * self.p.vz).sqrt();
        self.p.bob += dt * moving * 2.4;
        let eye_t = match self.p.seat { Some(s) => if s.low { 0.78 } else { 1.12 }, None => 1.65 - g("body") * 0.08 - clamp(g("nod"), 0.0, 1.0) * 0.06 };
        self.p.eye += (eye_t - self.p.eye) * (dt * 5.0).min(1.0);
        // interaction target
        self.target = if locked && self.black.is_none() { self.pick() } else { None };
        let mut puff = false;
        if let Some(h) = &mut self.held {
            h.t += dt;
            if h.smoke && h.t > 2.3 && !h.puffed { h.puffed = true; puff = true; }
            if h.t > 2.6 { self.held = None; }
        }
        if puff {
            for _ in 0..26 {
                self.puffs.push(Puff { x: 0.5 + (rnd() - 0.5) * 0.2, y: 0.95, vx: (rnd() - 0.5) * 0.12, vy: -0.12 - rnd() * 0.15, r: 0.04 + rnd() * 0.06, t: 0.0, life: 2.5 + rnd() * 1.5 });
            }
        }
        for p in &mut self.puffs { p.t += dt; p.x += p.vx * dt; p.y += p.vy * dt; p.r += dt * 0.08; p.vy *= 0.99; }
        self.puffs.retain(|p| p.t < p.life);
        for q in &mut self.toasts { q.t += dt; }
        self.toasts.retain(|q| q.t < q.dur);
        let mut due = vec![];
        self.later.retain_mut(|l| { l.0 -= dt; if l.0 <= 0.0 { due.push((l.1, l.2, l.3)); false } else { true } });
        for (m, col, d) in due { self.toast(m, col, d); }
        // events from the model
        let evs = std::mem::take(&mut self.trips.events);
        if self.black.is_none() {
            for ev in evs {
                match ev {
                    Ev::Warn(m) => self.toast(m, "#ffb347", 6.0),
                    Ev::Blackout(why) => { if self.black.is_none() { self.black = Some(Black { t: 0.0, why, woke: false }); audio::garage_sfx("blackout"); } }
                }
            }
        }
        if let Some(b) = &mut self.black {
            b.t += dt;
            let (t, woke) = (b.t, b.woke);
            if t > 6.0 && !woke {
                b.woke = true;
                self.trips.sober(); self.said.clear(); self.p.seat = None;
                if let Some(s) = self.world.interact.iter().find_map(|i| i.seat) { self.sit(s); }
                audio::garage_sfx("wake");
            }
            if t > 7.5 { self.black = None; self.toast("You came to on the couch with no idea how you got there. Drink some water.", "#9fe3ff", 6.0); }
        }
        // heavy drinking: chunks of the night just vanish before the full blackout
        self.gap = (self.gap - dt).max(0.0);
        let drunk = g("alcohol");
        if drunk > 2.6 && self.black.is_none() && self.gap <= 0.0 && rnd() < dt * 0.05 * (drunk - 2.4) {
            self.gap = 1.4; self.trips.skip(20.0); self.p.t_yaw += (rnd() - 0.5) * 1.5; self.toast("...wait. How long have you been standing here?", "#e0b33a", 4.0);
        }
        let once: [(&'static str, bool, &str, &str); 9] = [
            ("khole", g("khole") > 0.2, "You are somewhere very far from your body.", "#8fd3ff"),
            ("bt", g("breakthrough") > 0.15, "You broke through.", "#ffc2f2"),
            ("fold", g("fold") > 0.5, "The room is turning like the pages of a book.", "#3fd99a"),
            ("shadow", g("shadow") > 0.45, "Was someone just standing by the wall?", "#ff8a8a"),
            ("wah", g("wah") > 0.5, "wah... wah... wah... wah...", "#c9d6e6"),
            ("white", g("white") > 0.6, "There is no garage. There is no you. There is only white.", "#ffffff"),
            ("numb", g("numb") > 0.5, "Your lips and tongue have gone pleasantly numb.", "#c9a86a"),
            ("stutter", g("stutter") > 0.4, "Everything is moving like a flipbook. Your walk has gone robotic.", "#ff4d6d"),
            ("chroma", g("chroma") > 0.4, "Everything has a rainbow outline now.", "#ff9de2"),
        ];
        for (k, on, m, col) in once { if on { self.say_once(k, m, col); } }
        if g("giggle") > 0.35 && rnd() < dt * 0.06 * g("giggle") { audio::garage_sfx("giggle"); }
        // inner monologue
        self.think_t -= dt;
        if self.think_t <= 0.0 && self.black.is_none() {
            self.think_t = 9.0 + rnd() * 7.0;
            if let Some((id, text)) = self.trips.thought() {
                if self.thought.as_ref().map(|t| t.text != text).unwrap_or(true) { self.thought = Some(Thought { text, col: color_of(id), t: 0.0 }); }
            }
        }
        if let Some(t) = &mut self.thought { t.t += dt; if t.t > 6.0 { self.thought = None; } }
        // whatever you are up to, and everything that goes on anyway
        if dt > 0.0 {
            let you = self.you(); let walls = self.solid(self.fun.act != Act::Car); let mut pad = std::mem::take(&mut self.pad);
            if !self.armed { if !pad.held { self.armed = true; } pad.held = false; pad.click = false; }
            let told = self.fun.step(&pad, &you, &walls, self.mood, self.door, clamp(g("alcohol"), 0.0, 3.0) * 0.4, self.t, dt); self.hear(told); self.sync();
        }
        // fish, kelp and whatever else you're seeing
        let e = Eye { t: self.t, eye: self.eye_pos(), fwd: self.forward(), yaw: self.p.yaw };
        for (m, col) in self.crit.update(dt, &ch, &e) { self.toast(m, col, 6.0); }
        audio::garage_fx(g("muffle"), g("wah"), g("reverb"), g("slow"), g("music"), g("pulse"), self.trips.body.hr);
        self.ch = ch;
        ch
    }

    // ---------------------------------------------------------------- render
    fn ensure_targets(&mut self, c: &mut Ctx) {
        let (w, h) = c.frame_px();
        if self.size == (w, h) && self.bufs.is_some() { return; }
        self.free_targets(c);
        let gl = self.gl.clone();
        let mut mk = || -> Option<Buf> { let t = target(&gl, w, h, false)?; let img = c.wrap_native(t.tex, w, h)?; Some(Buf { t, img }) };
        if let (Some(a), Some(b)) = (mk(), mk()) { self.bufs = Some([a, b]); }
        self.size = (w, h); self.shown = 0;
        c.rebind_target();
    }
    fn free_targets(&mut self, c: &mut Ctx) { if let Some(b) = self.bufs.take() { for x in b { c.delete_image(x.img); free_target(&self.gl, &x.t); } } }
    /// Where your own eyes are.
    fn you(&self) -> Cam {
        let seated = self.p.seat.is_some();
        Cam { e: [self.p.x, self.p.eye + if seated { 0.0 } else { (self.p.bob * 2.0).sin().abs() * 0.035 }, self.p.z], yaw: self.p.yaw, pitch: self.p.pitch, fov: 70.0 }
    }
    fn render(&mut self, c: &mut Ctx, ch: &Chans, set: &mut Set3D) {
        self.ensure_targets(c);
        let g = |k: &str| ch.g(k); let (t, wt) = (self.t, self.wt); let vis = self.set.vis;
        // the screens are canvases the 2D renderer draws into (30 fps)
        let fr = (t * 30.0) as i32;
        if fr != self.scr {
            self.scr = fr; let psy = clamp((g("warp") + g("geoL") + g("geoO") + g("kal") + g("chroma")) * vis, 0.0, 2.0); let w = &self.world;
            c.begin_offscreen(w.tv.img, false); world::draw_tv(c, self.tv, wt, psy); c.end_offscreen();
            c.begin_offscreen(w.arc[0].img, false); world::draw_arcade(c, wt); c.end_offscreen();
            // the two cabinets take turns unless someone is close enough to care
            let near = self.fun.act == Act::Road || self.fun.act == Act::Bricks || (self.p.x - 4.7).hypot(self.p.z - 7.0) < 3.5; let k = world::ARC.0 / 320.0; let (b1, b2) = (self.fun.book.best("road"), self.fun.book.best("bricks"));
            if near || fr % 4 == 0 { c.begin_offscreen(w.arc[1].img, false); c.save(); c.scale(k, k); self.fun.arcade.road.draw(c, b1); c.restore(); c.end_offscreen(); }
            if near || fr % 4 == 2 { c.begin_offscreen(w.arc[2].img, false); c.save(); c.scale(k, k); self.fun.arcade.bricks.draw(c, b2); c.restore(); c.end_offscreen(); }
        }
        if self.board != self.fun.book.done { self.board = self.fun.book.done; c.begin_offscreen(self.world.board.img, false); self.fun.book.draw_board(c, world::BOARD_PX.0, world::BOARD_PX.1); c.end_offscreen(); }
        let you = self.you(); let cam = self.fun.cam(you, t); self.view = cam; self.fun.pals.paint(c, &self.world.pals, &cam);
        // camera
        let (e, yaw, pitch, fov) = (cam.e, cam.yaw, cam.pitch, cam.fov); let own = !self.fun.busy(); let fov = (fov + clamp(g("fov"), 0.0, 1.5) * 14.0 + clamp(g("speed"), 0.0, 1.0) * 4.0).to_radians();
        let rl = g("roll") + g("nausea") * 0.5; let seated = self.p.seat.is_some(); let cp = pitch.cos(); let f = [yaw.sin() * cp, pitch.sin(), -yaw.cos() * cp];
        let roll = rl * 0.09 * (t * 0.8).sin() + rl * 0.04 * (t * 1.9).sin() + if seated || !own { 0.0 } else { (self.p.bob * 2.0).sin() * 0.004 };
        let (rx, rz) = (yaw.cos(), yaw.sin()); let up0 = [-f[0] * f[1], 1.0 - f[1] * f[1], -f[2] * f[1]]; let ul = (up0[0] * up0[0] + up0[1] * up0[1] + up0[2] * up0[2]).sqrt().max(1e-6);
        let (cr, sr) = (roll.cos(), roll.sin()); let up = [up0[0] / ul * cr + rx * sr, up0[1] / ul * cr, up0[2] / ul * cr + rz * sr];
        let right = [f[1] * up[2] - f[2] * up[1], f[2] * up[0] - f[0] * up[2], f[0] * up[1] - f[1] * up[0]];
        let (w, h) = (self.size.0 as f32, self.size.1 as f32); const NEAR: f32 = 0.05; let pm = persp(fov, w / h, NEAR, 260.0);
        let vp = mul(&pm, &look(e, [e[0] + f[0], e[1] + f[1], e[2] + f[2]], up));
        // lamps
        const LAVA: [V3; 4] = [[1.0, 0.25, 0.10], [1.0, 0.10, 0.45], [0.45, 0.15, 1.0], [0.10, 0.65, 1.0]]; const TVC: [V3; 4] = [[0.15, 0.38, 1.0], [0.70, 0.70, 1.0], [0.30, 1.0, 0.42], [0.70, 0.70, 0.75]];
        let lava = { let a = (wt * 0.07) % 4.0; let i = a as usize % 4; let u = a.fract(); let (p, q) = (LAVA[i], LAVA[(i + 1) % 4]); [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u, p[2] + (q[2] - p[2]) * u] };
        let flick = 0.75 + 0.25 * (wt * 7.0).sin() * (wt * 2.3).sin(); let tvc = TVC[self.tv].map(|v| v * flick);
        let mut lamps = room::lamps(self.mood, wt, tvc, lava, self.station < 3); let breathe = g("bloom") * 0.25; if breathe > 0.0 { for (i, l) in lamps.iter_mut().enumerate() { l.k *= 1.0 + breathe * (wt * 1.3 + i as f32).sin(); } }
        // everything that moves
        let mut mv = Moving::default(); let mut pics = Pics::default(); let mut parts: Vec<(&'static str, M4)> = vec![];
        self.place(&mut mv, &mut pics, &mut parts, e, f, lava);
        let mut mood = room::mood(self.mood, self.door); if e[2] < -room::RD { mood.part.0 = 0.0; }
        let beat = { let (at, rate) = audio::garage_pos(); if rate > 0.0 { (1.0 - (at.rem_euclid(4.0) / 4.0) * 1.6).max(0.0).powi(2) } else { 0.0 } };
        let shot = RoomShot { stage: "garage", t: wt, beat, vp, eye: e, basis: [right, up, [-f[0], -f[1], -f[2]]], focal: (pm[0], pm[5]), near: NEAR, mood, lamps: &lamps, mv: &mv, pic_mb: &pics.mb, pics: &pics.v, parts: &parts, drift: clamp(g("drift") * vis, 0.0, 1.0), blur: 0.0, dust: [e[0] - 8.0, e[0] + 8.0, e[2] - 8.0, e[2] + 8.0] };
        let Some((scene, ..)) = set.room(c, &shot) else { return };
        let Some(bufs) = &self.bufs else { return };
        let gl = &self.gl; let next = 1 - self.shown;
        unsafe {
            // trip effects into the buffer we aren't showing; the one we were showing is the "previous frame" for tracers
            gl.disable(glow::BLEND); gl.disable(glow::DEPTH_TEST); gl.disable(glow::CULL_FACE); gl.disable(glow::SCISSOR_TEST); gl.color_mask(true, true, true, true);
            let po = &self.post; let pu = |k: &str| po.u(k);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(bufs[next].t.fb)); gl.viewport(0, 0, w as i32, h as i32);
            gl.use_program(Some(po.p));
            let (us, tint) = trips::uniforms(ch, t, vis, self.set.safe);
            for (k, v) in &us { gl.uniform_1_f32(pu(k), *v); }
            gl.uniform_3_f32(pu("uTint"), tint[0], tint[1], tint[2]);
            gl.uniform_2_f32(pu("uRes"), w, h); gl.uniform_1_f32(pu("uT"), t); gl.uniform_1_f32(pu("uHR"), self.trips.body.hr);
            let mut dark = 0.0f32;
            if let Some(b) = &self.black { dark = if b.t < 1.5 { b.t / 1.5 } else if b.t < 6.0 { 1.0 } else { 1.0 - (b.t - 6.0) / 1.5 }; }
            if self.gap > 0.0 { dark = dark.max(if self.gap > 1.0 { (1.4 - self.gap) / 0.4 } else { self.gap }); }
            gl.uniform_1_f32(pu("uDark"), clamp(dark, 0.0, 1.0));
            gl.active_texture(glow::TEXTURE1); gl.bind_texture(glow::TEXTURE_2D, Some(bufs[self.shown].t.tex)); gl.uniform_1_i32(pu("uPrev"), 1);
            gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, Some(scene)); gl.uniform_1_i32(pu("uScene"), 0);
            gl.bind_vertex_array(Some(self.vao)); gl.draw_arrays(glow::TRIANGLES, 0, 3);
            // hand GL back to femtovg
            gl.bind_vertex_array(None); gl.use_program(None);
            gl.active_texture(glow::TEXTURE1); gl.bind_texture(glow::TEXTURE_2D, None); gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
        self.shown = next;
        c.rebind_target();
    }
    /// Put every moving thing in its place for this frame. `e`, `f` = the camera and the way it looks.
    fn place(&self, mv: &mut Moving, pics: &mut Pics, parts: &mut Vec<(&'static str, M4)>, e: V3, f: V3, lava: V3) {
        use crate::set3d::sets::*;
        let (t, wt) = (self.t, self.wt); let w = &self.world;
        // the roll-up door: five sections on a track that bends back under the ceiling
        let (dl, dr, dh) = room::DOOR; let ph = dh / 5.0; const R: f32 = 0.35; let l1 = dh - R; let arc = R * std::f32::consts::FRAC_PI_2;
        let track = |s: f32| if s < l1 { (s, 0.0) } else if s < l1 + arc { let a = (s - l1) / R; (l1 + R * a.sin(), R * (1.0 - a.cos())) } else { (dh, R + s - l1 - arc) };
        for i in 0..5 { let s = i as f32 * ph + self.door * dh; let (a, b) = (track(s), track(s + ph)); parts.push(("panel", room::pose([(dl + dr) / 2.0, a.0, -room::RD + 0.05 + a.1], 0.0, (b.1 - a.1).atan2(b.0 - a.0), 0.0))); }
        // screens
        let screen = |m: &mut MB, x: f32, y: f32, z: f32, w: f32, h: f32, lean: f32, s: f32| { m.quad([x - s * w / 2.0, y - h / 2.0, z - lean], [x + s * w / 2.0, y - h / 2.0, z - lean], [x + s * w / 2.0, y + h / 2.0, z + lean], [x - s * w / 2.0, y + h / 2.0, z + lean], WHITE); };
        pics.add(w.tv.tex, 1.7, 0.0, 1.0, |m| screen(m, 0.0, 1.4, -2.445, 2.36, 1.33, 0.0, 1.0)); room::orb(&mut mv.glow, [0.0, 1.4, -2.2], 1.6, [0.25, 0.4, 1.0], 0.10);
        for (i, x) in room::CABS.into_iter().enumerate() { pics.add(w.arc[i].tex, 1.8, 0.0, 1.0, |m| screen(m, x, 1.385, 7.495, 0.68, 0.51, 0.045, -1.0)); }
        pics.add(w.board.tex, 0.12, 0.0, 1.0, |m| { let (p, bw, bh) = room::BOARD; m.quad([p[0], p[1] - bh / 2.0, p[2] + bw / 2.0], [p[0], p[1] - bh / 2.0, p[2] - bw / 2.0], [p[0], p[1] + bh / 2.0, p[2] - bw / 2.0], [p[0], p[1] + bh / 2.0, p[2] + bw / 2.0], WHITE); });
        // the lava lamp
        let s = mv.o.d.len(); let lc = [lava[0].powf(0.45), lava[1].powf(0.45), lava[2].powf(0.45), 1.0];
        for i in 0..5 { let a = wt * (0.21 + 0.05 * i as f32) + i as f32 * 1.7; let y = 0.86 + 0.13 * a.sin(); let r = 0.028 + 0.012 * (a * 1.3).cos(); mv.o.sphere(2.75 + 0.014 * (a * 0.7).cos(), y, 3.0 + 0.014 * (a * 0.9).sin(), r, r * (1.1 + 0.3 * (a * 2.0).cos()), r, 8, lc); } stamp(&mut mv.o, s, EMIT, 2.4);
        let s = mv.glass.d.len(); tube(&mut mv.glass, 2.75, 0.69, 3.0, 0.062, 0.043, 0.34, 18, [lc[0], lc[1], lc[2], 0.32], false); stamp(&mut mv.glass, s, EMIT, 1.1); room::orb(&mut mv.glow, [2.75, 0.86, 3.0], 0.5, lava, 0.4);
        // the stash and the snacks: the one you look at lights up, food glows when the munchies hit
        let munch = self.trips.body.munch; let hot_bb = self.target.and_then(|i| w.interact[i].bb);
        for (i, b) in w.billboards.iter().enumerate() {
            let hot = hot_bb == Some(i); let glowy = b.kind == Kind::Snack && munch > 0.5; let lift = if hot { 0.02 + (t * 6.0).sin() * 0.01 } else { 0.0 };
            let em = if hot { 1.1 } else if glowy { 0.6 + 0.2 * (t * 4.0).sin() } else { 0.22 }; pics.stand(b.tex, [b.x, b.y + lift, b.z], b.h, b.h, e, WHITE, em); room::blob(&mut mv.glass, b.x, b.y + 0.004, b.z, b.h * 0.42, 0.45);
        }
        // fish, kelp, bubbles and hallucinations
        for s in self.crit.sprites(&Eye { t, eye: e, fwd: f, yaw: self.p.yaw }) { pics.stand(s.tex, [s.x, s.y - s.h / 2.0, s.z], if s.flip { -s.w } else { s.w }, s.h, e, [s.tint[0], s.tint[1], s.tint[2], 1.0], if s.emis { 0.9 } else { 0.3 }); }
        // the fire
        let (x, y, z) = (room::FIRE[0], room::FIRE[1], room::FIRE[2]);
        for i in 0..16 { let k = i as f32; let l = (wt * 1.35 + k * 0.0625).fract(); let a = k * 2.4; let r = 0.17 * (1.0 - l); let p = [x + a.sin() * r + (wt * 3.0 + k * 5.0).sin() * 0.05, y + l * 0.95, z + a.cos() * r + (wt * 2.6 + k * 3.0).cos() * 0.05]; room::orb(&mut mv.glow, p, 0.30 * (1.0 - l * 0.75), [1.0, 0.55 - 0.42 * l, 0.10 * (1.0 - l)], 1.5 * (1.0 - l) * (l * 8.0).min(1.0)); }
        for i in 0..12 { let k = i as f32; let l = (wt * (0.33 + 0.05 * (k * 1.7).sin()) + k * 0.31).fract(); room::orb(&mut mv.glow, [x + (k * 4.0 + l * 6.0).sin() * 0.35 * (0.3 + l), y + 0.2 + l * 2.8, z + (k * 2.0 + l * 5.0).cos() * 0.3], 0.028, [1.0, 0.45, 0.10], (1.0 - l) * 2.2); } room::orb(&mut mv.glow, [x, y + 0.4, z], 1.7, [1.0, 0.36, 0.08], 0.34);
        // popcorn in the machine, bubbles in the jukebox, fireflies over the lawn
        let s = mv.o.d.len(); for i in 0..10 { let k = i as f32; let l = (wt * 0.9 + k * 0.1).fract(); mv.o.sphere(-6.7 + (k * 3.7).sin() * 0.17, 1.12 + 1.2 * l * (1.0 - l), -7.68 + (k * 2.3).cos() * 0.1, 0.019, 0.015, 0.019, 5, hx("#fff3cf")); } stamp(&mut mv.o, s, CLOTH, 0.0);
        for i in 0..14 { let k = i as f32; let l = (wt * 0.22 + k * 0.071).fract(); room::orb(&mut mv.glow, [-9.0 + if i % 2 == 0 { -0.47 } else { 0.47 }, 0.2 + l * 0.95, 7.38], 0.03, [1.0, 0.8, 0.6], 1.2); }
        for i in 0..22 { let k = i as f32; let on = (wt * 0.9 + k * 1.9).sin(); if on < 0.2 { continue; } let side = if i % 2 == 0 { 7.6 } else { -7.8 }; room::orb(&mut mv.glow, [side + (wt * 0.13 + k * 2.1).sin() * 2.6, 0.5 + 0.5 * (wt * 0.31 + k).sin().abs() + 0.3, -13.6 + (wt * 0.11 + k * 1.3).cos() * 4.6], 0.05, [0.72, 1.0, 0.25], on * 1.8); }
        self.fun.draw(mv, pics, parts, e, t, self.mood); self.fun.pals.dog.in_hand(parts, &self.view, t);
        // pumping speakers and the mirror ball come out for a party
        if self.mood % 4 == 1 {
            let (bx, by, bz) = (0.0f32, 3.15f32, 5.0f32); let s = mv.o.d.len(); mv.o.sphere(0.0, 0.0, 0.0, 0.3, 0.3, 0.3, 18, hx("#e4e8f2")); xf(&mut mv.o, s, &room::pose([bx, by, bz], wt * 0.6, 0.0, 0.0)); stamp(&mut mv.o, s, TILE, 0.06); let s = mv.o.d.len(); rod(&mut mv.o, [bx, by + 0.3, bz], [bx, room::RH, bz], 0.012, 5, hx("#888888")); stamp(&mut mv.o, s, METAL, 0.2);
            for i in 0..56 { let k = i as f32; let a = wt * 0.6 + k * 2.399; let el = (k * 0.618).fract() * 1.35 - 0.2; let (dx, dy, dz) = (a.sin() * el.cos(), -el.sin(), a.cos() * el.cos()); let mut l = 30.0f32; for (o, d, lim) in [(bx, dx, room::RW), (bz, dz, room::RD)] { if d.abs() > 1e-3 { l = l.min((lim * d.signum() - o) / d); } } if dy < -1e-3 { l = l.min(-by / dy); } let c = [[1.0f32, 0.2, 0.7], [0.2, 0.8, 1.0], [0.4, 1.0, 0.3], [1.0, 0.7, 0.2]][i % 4]; room::orb(&mut mv.glow, [bx + dx * l * 0.985, (by + dy * l * 0.985).max(0.03), bz + dz * l * 0.985], 0.10 + l * 0.012, c, 0.8); }
            for i in 0..5 { let k = i as f32; let a = (wt * (0.8 + 0.1 * k) + k * 1.3).sin(); let b = (wt * 0.6 + k * 2.0).cos(); let c = [[1.0f32, 0.1, 0.6], [0.1, 0.7, 1.0], [0.3, 1.0, 0.2], [1.0, 0.6, 0.1], [0.6, 0.2, 1.0]][i]; cone(&mut mv.beam, [-3.2 + k * 1.6, 3.7, 6.6], [-3.2 + k * 1.6 + a * 3.0, 0.0, 4.4 + b * 2.0], 0.05, 0.75, c, 0.30); }
        }
    }

    // ---------------------------------------------------------------- HUD
    fn txt(c: &mut Ctx, s: &str, x: f32, y: f32, font: &str, col: &str, align: &str, shadow: bool) {
        c.font(font); c.text_align(align); c.text_baseline("alphabetic");
        if shadow { c.fill_style("rgba(0,0,0,0.75)"); c.fill_text(s, x + 2.0, y + 2.0); }
        c.fill_style(col); c.fill_text(s, x, y);
    }
    fn wrap(c: &Ctx, s: &str, max_w: f32) -> Vec<String> {
        let mut out = vec![]; let mut line = String::new();
        for w in s.split(' ') { let t = if line.is_empty() { w.to_string() } else { format!("{line} {w}") }; if c.measure(&t) > max_w && !line.is_empty() { out.push(line); line = w.to_string(); } else { line = t; } }
        if !line.is_empty() { out.push(line); }
        out
    }
    fn draw_hud(&mut self, c: &mut Ctx, ch: &Chans) {
        if !self.started { return; }
        let f = |n: f32, fam: &str| format!("{}px {}", n.round(), fam);
        let g = |k: &str| ch.g(k);
        // smoke puffs (exhale)
        for p in &self.puffs {
            let a = (1.0 - p.t / p.life) * 0.35; let (x, y, r) = (p.x * W, p.y * H, p.r * H);
            c.fill_style(rad(x, y, 0.0, x, y, r).stop(0.0, &format!("rgba(230,235,230,{a})")).stop(1.0, "rgba(230,235,230,0)"));
            c.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
        }
        // held item
        if let Some(h) = &self.held {
            let u = h.t; let up = if u < 0.35 { u / 0.35 } else if u > 2.1 { 1.0 - (u - 2.1) / 0.5 } else { 1.0 };
            c.save(); c.translate(W * 0.78, H * (1.12 - 0.3 * up)); c.rotate(-0.25 + (u * 3.0).sin() * 0.04); world::draw_icon(c, h.id, 0.0, 0.0, H * 0.3, self.t); c.restore();
        }
        // the trip journal takes over the screen: nothing else is written behind or on top of it
        if self.journal && !self.menu && self.black.is_none() { self.draw_journal(c); return; }
        let (cx, cy) = (W / 2.0, H / 2.0); let busy = self.fun.busy();
        // what the guests are saying
        if !matches!(self.fun.act, Act::Beat | Act::Scope | Act::Road | Act::Bricks | Act::Board) && self.black.is_none() {
            let v = self.view; let k = (v.fov.to_radians() / 2.0).tan(); let (s, q) = v.yaw.sin_cos(); let (ps, pc) = v.pitch.sin_cos();
            let see = |p: V3| { let d = [p[0] - v.e[0], p[1] - v.e[1], p[2] - v.e[2]]; let f = (d[0] * s - d[2] * q) * pc + d[1] * ps; if f < 0.4 { return None; } let x = d[0] * q + d[2] * s; let y = d[1] * pc - (d[0] * s - d[2] * q) * ps; Some((W / 2.0 + x / f / k * H / 2.0, H / 2.0 - y / f / k * H / 2.0, f)) };
            self.fun.pals.talk(c, &see);
        }
        self.fun.hud(c, self.t);
        // crosshair + target prompt
        if !busy {
        c.fill_style(if self.target.is_some() { "#ffffff" } else { "rgba(255,255,255,0.55)" }); c.begin_path(); c.arc(cx, cy, if self.target.is_some() { 3.5 } else { 2.2 }, 0.0, TAU); c.fill();
        if let (Some(ti), None) = (self.target, &self.black) {
            let it = &self.world.interact[ti]; let mut verb = if it.verb.is_empty() { "Use" } else { it.verb }; let mut sub = "";
            if it.kind == Kind::Drug { if let Some(d) = trips::drug(it.id) { verb = d.verb; sub = d.real; } }
            if it.kind == Kind::Snack || it.kind == Kind::Drink { if let Some(d) = trips::consume_def(it.id) { verb = d.verb; } }
            let col = if it.kind == Kind::Drug { color_of(it.id) } else { "#ffffff".into() };
            Self::txt(c, &format!("[E]  {} {}", verb, it.label), cx, cy + 46.0, &f(20.0, FD), &col, "center", true);
            if !sub.is_empty() { Self::txt(c, sub, cx, cy + 68.0, &f(13.0, FB), "#c8ccd4", "center", true); }
        } else if self.p.seat.is_some() && !self.menu { Self::txt(c, "Move or press E to get up", cx, H - 30.0, &f(13.0, FB), "rgba(255,255,255,0.6)", "center", true); }
        if self.fun.pals.dog.hand { fun::hint(c, "CLICK OR E: THROW THE BALL"); }
        }
        // active substances (top-left)
        let act = self.trips.active();
        let mut y = 26.0;
        if !act.is_empty() { Self::txt(c, "IN YOUR SYSTEM", 22.0, y, &f(12.0, FD), "#b8ffcc", "left", true); y += 10.0; }
        for a in &act {
            let d = &drugs()[a.di];
            c.fill_style("rgba(8,9,14,0.62)"); c.fill_rect(16.0, y, 280.0, 44.0);
            world::draw_icon(c, a.id, 38.0, y + 22.0, 34.0, self.t);
            let label = if a.n > 1 { format!("{}  x{}", name_of(a.id), a.n) } else { name_of(a.id) };
            c.font(&f(14.0, FD)); c.text_align("left"); c.text_baseline("alphabetic"); c.fill_style(&color_of(a.id)); c.fill_text_max(&label, 62.0, y + 18.0, 160.0); // leave room for the phase
            let pc = match a.phase { "waiting" => "#9aa3ad", "come-up" => "#ffd34d", "peak" => "#ff2bd6", "comedown" => "#4db6ff", _ => "#8d93a0" };
            Self::txt(c, &a.phase.to_uppercase(), 284.0, y + 18.0, &f(11.0, FB), pc, "right", false);
            // timeline bar with the come-up / peak / comedown segments
            let (bx, bw, by) = (62.0, 222.0, y + 27.0); let tot = d.total();
            let mut sx = bx;
            for (len, col) in [(d.d, "#3a3e4a"), (d.r, "#ffd34d"), (d.h, "#ff2bd6"), (d.f, "#4db6ff"), (d.a, "#555b68")] { let w = len / tot * bw; c.fill_style(col); c.global_alpha(0.55); c.fill_rect(sx, by, w, 6.0); sx += w; }
            c.global_alpha(1.0); c.fill_style("#fff"); c.fill_rect(bx + clamp(a.t / tot, 0.0, 1.0) * bw - 1.5, by - 3.0, 3.0, 12.0);
            y += 50.0;
        }
        // vitals (bottom-left): only while something is going on in there
        let b = self.trips.body; let (vx, vy) = (22.0, H - 118.0); let show = !busy && (!act.is_empty() || b.hyd < 0.3 || self.trips.risk > 0.05 || b.hr > 110.0); if show {
        c.fill_style("rgba(8,9,14,0.6)"); c.fill_rect(16.0, vy - 22.0, 230.0, 112.0);
        let beat = (-((self.t * b.hr / 60.0) % 1.0) * 9.0).exp();
        Self::txt(c, "♥", vx, vy, &f(18.0 + 5.0 * beat, FB), if b.hr > 150.0 { "#ff3b3b" } else { "#ff7a8a" }, "left", false);
        Self::txt(c, &format!("{} BPM", b.hr.round()), vx + 28.0, vy, &f(15.0, FD), if b.hr > 150.0 { "#ff3b3b" } else { "#ffffff" }, "left", false);
        Self::txt(c, &format!("{:.1} °C", b.temp), vx + 140.0, vy, &f(15.0, FD), if b.temp > 39.2 { "#ff6a3d" } else if b.temp > 38.0 { "#ffb347" } else { "#ffffff" }, "left", false);
        let bar = |c: &mut Ctx, lbl: &str, v: f32, col: &str, yy: f32| { Self::txt(c, lbl, vx, yy, &f(11.0, FB), "#aeb4bf", "left", false); c.fill_style("#23262f"); c.fill_rect(vx + 82.0, yy - 9.0, 130.0, 9.0); c.fill_style(col); c.fill_rect(vx + 82.0, yy - 9.0, 130.0 * clamp(v, 0.0, 1.0), 9.0); };
        bar(c, "HYDRATION", b.hyd, if b.hyd < 0.25 { "#ff6a3d" } else { "#4db6ff" }, vy + 26.0);
        bar(c, "MUNCHIES", b.munch, "#ffd34d", vy + 46.0);
        bar(c, "BREATHING", 1.0 - self.trips.risk * 0.8, if self.trips.risk > 0.3 { "#ff3b3b" } else { "#39ff6a" }, vy + 66.0);
        }
        if !busy {
        // top-right: station + clock
        Self::txt(c, &format!("♪ {}{}", audio::STATIONS[self.station], if self.muted { " (muted)" } else { "" }), W - 22.0, 30.0, &f(13.0, FD), "#ff9fe6", "right", true);
        if act.is_empty() { Self::txt(c, &format!("TROPHIES {}/15   •   LIGHTERS {}/10", self.fun.book.count(), self.fun.book.lighters.count_ones()), W - 22.0, 50.0, &f(12.0, FB), "#c9b06a", "right", true); } else { Self::txt(c, "1 h ≈ 1 min   •   hold TAB for the trip journal", W - 22.0, 50.0, &f(12.0, FB), "#8d93a0", "right", true); }
        // adderall: suddenly very organised
        if g("focus") > 0.4 {
            let tasks = ["alphabetize the stash", "reorganize the snack shelf by colour", "clean the pool cues", "write a 5-year plan for the garage", "start a podcast?"];
            let n = tasks.len().min(1 + (g("focus") * 4.0) as usize);
            Self::txt(c, "TO-DO (urgent)", W - 22.0, 90.0, &f(13.0, FD), "#9fe3ff", "right", true);
            for i in 0..n { Self::txt(c, &format!("{} {}", if i + 1 < n { "☑" } else { "☐" }, tasks[i]), W - 22.0, 112.0 + i as f32 * 20.0, &f(13.0, FB), "#dfe9ff", "right", true); }
        }
        }
        // inner monologue bubble
        if let (Some(q), None) = (&self.thought, &self.black) {
            let a = clamp((q.t * 3.0).min((6.0 - q.t) * 2.0), 0.0, 1.0); let msg = format!("“{}”", q.text); let font = "italic 600 17px Arial";
            c.font(font); let tw = c.measure(&msg) + 44.0; let by = 92.0;
            c.global_alpha(a * 0.85); c.fill_style("rgba(12,12,20,0.75)");
            c.begin_path(); c.ellipse(cx, by, tw / 2.0, 26.0, 0.0, 0.0, TAU, false); c.fill();
            for (dx, dy, r) in [(22.0, 34.0, 7.0), (34.0, 46.0, 4.0)] { c.begin_path(); c.arc(cx - tw * 0.25 - dx, by + dy, r, 0.0, TAU); c.fill(); }
            c.global_alpha(a); Self::txt(c, &msg, cx, by + 6.0, font, &q.col, "center", false); c.global_alpha(1.0);
        }
        // toasts
        let nt = self.toasts.len();
        for (i, q) in self.toasts.iter().enumerate() {
            let a = (q.t * 4.0).min((q.dur - q.t) * 2.0).clamp(0.0, 1.0); let yy = H - (if busy { 104.0 } else { 150.0 } + (nt - 1 - i) as f32 * 30.0);
            c.global_alpha(a); Self::txt(c, &q.msg, cx, yy, &f(16.0, FB), &q.col, "center", true); c.global_alpha(1.0);
        }
        // blackout text
        if let Some(b) = &self.black {
            let a = clamp((b.t - 1.2) * 2.0, 0.0, 1.0) * clamp((6.2 - b.t) * 2.0, 0.0, 1.0);
            c.global_alpha(a); Self::txt(c, "YOU BLACKED OUT", cx, cy - 20.0, &f(34.0, FD), "#ff6a6a", "center", true);
            c.font(&f(16.0, FB)); for (i, l) in Self::wrap(c, b.why, 640.0).iter().enumerate() { Self::txt(c, l, cx, cy + 18.0 + i as f32 * 24.0, &f(16.0, FB), "#e4e6ea", "center", true); }
            c.global_alpha(1.0);
        }
    }
    /// Every entry is measured with its full text first, then stacked into one or two columns and, if it still
    /// does not fit, onto more pages (E or click turns them).
    fn draw_journal(&mut self, c: &mut Ctx) {
        const HEAD: f32 = 66.0; const GAP: f32 = 22.0; const ICON: f32 = 72.0; const PAD: f32 = 26.0; const Y0: f32 = 34.0;
        let f = |n: f32, fam: &str| format!("{}px {}", n.round(), fam);
        struct Entry { id: &'static str, title: String, col: String, phase: &'static str, pcol: &'static str, real: String, desc: Vec<String>, risk: Vec<String>, h: f32 }
        let build = |c: &mut Ctx, text_w: f32| -> Vec<Entry> {
            self.trips.active().iter().map(|a| {
                let d = &drugs()[a.di];
                c.font(&f(15.0, FB)); let desc = Self::wrap(c, &d.desc, text_w);
                c.font(&f(14.0, FB)); let risk = if d.risk.is_empty() { vec![] } else { Self::wrap(c, d.risk, text_w - 22.0) };
                let s = d.total().round() as u32;
                let pcol = match a.phase { "waiting" => "#9aa3ad", "come-up" => "#ffd34d", "peak" => "#ff6be0", "comedown" => "#4db6ff", _ => "#aeb4bf" };
                let h = 44.0 + desc.len() as f32 * 20.0 + if risk.is_empty() { 0.0 } else { 4.0 + risk.len() as f32 * 19.0 };
                Entry { id: a.id, title: if a.n > 1 { format!("{}  x{}", name_of(a.id), a.n) } else { name_of(a.id) }, col: color_of(a.id), phase: a.phase, pcol,
                    real: format!("{}  ·  In here: {}:{:02}", d.real, s / 60, s % 60), desc, risk, h: h.max(62.0) }
            }).collect()
        };
        c.fill_style("rgba(4,5,9,0.72)"); c.fill_rect(0.0, 0.0, W, H);
        let avail = H - Y0 * 2.0 - HEAD - PAD;
        let (mut w, mut cols) = (900.0, 1);
        let mut list = build(c, w - PAD * 2.0 - ICON);
        if list.iter().map(|e| e.h + GAP).sum::<f32>() - GAP > avail { w = 1200.0; cols = 2; list = build(c, (w - PAD * 3.0) / 2.0 - ICON); }
        // (page, column, y) for each entry
        let mut place = vec![]; let (mut pg, mut col, mut y, mut tall) = (0usize, 0usize, 0.0f32, 0.0f32);
        for e in &list {
            if y > 0.0 && y + e.h > avail { y = 0.0; col += 1; if col == cols { col = 0; pg += 1; } }
            place.push((pg, col, y)); tall = tall.max(y + e.h); y += e.h + GAP;
        }
        self.j_pages = pg + 1;
        let page = self.j_page % self.j_pages;
        let (x, h) = ((W - w) / 2.0, if list.is_empty() { 120.0 } else { HEAD + tall + PAD });
        let y0 = if list.is_empty() { 120.0 } else { ((H - h) / 2.0).max(Y0) };
        c.fill_style("#0c0e15"); c.fill_rect(x, y0, w, h); c.stroke_style("rgba(184,255,204,0.28)"); c.line_width(1.0); c.stroke_rect(x + 0.5, y0 + 0.5, w - 1.0, h - 1.0);
        Self::txt(c, "TRIP JOURNAL", x + PAD, y0 + 42.0, &f(26.0, FD), "#b8ffcc", "left", false);
        let hint = if self.j_pages > 1 { format!("PAGE {} OF {}   •   E or click: next page", page + 1, self.j_pages) } else { "1 h ≈ 1 min in here".to_string() };
        Self::txt(c, &hint, x + w - PAD, y0 + 40.0, &f(14.0, FB), "#aeb4bf", "right", false);
        if list.is_empty() { Self::txt(c, "Nothing in your system. The stash is on the coffee table, the bar and the shelf; snacks and drinks are in the back.", x + PAD, y0 + 84.0, &f(15.0, FB), "#d6dae1", "left", false); return; }
        let cw = (w - PAD * (cols as f32 + 1.0)) / cols as f32;
        for (e, (p, col, y)) in list.iter().zip(place) {
            if p != page { continue; }
            let (ex, ey) = (x + PAD + col as f32 * (cw + PAD), y0 + HEAD + y); let tx = ex + ICON;
            world::draw_icon(c, e.id, ex + 28.0, ey + 30.0, 52.0, self.t);
            Self::txt(c, &e.title, tx, ey + 16.0, &f(18.0, FD), &e.col, "left", false);
            let nw = c.measure(&e.title);
            Self::txt(c, &e.phase.to_uppercase(), tx + nw + 14.0, ey + 16.0, &f(14.0, FD), e.pcol, "left", false);
            Self::txt(c, &e.real, tx, ey + 36.0, &f(13.0, FB), "#aeb4bf", "left", false);
            let mut ty = ey + 58.0;
            for l in &e.desc { Self::txt(c, l, tx, ty, &f(15.0, FB), "#eceef2", "left", false); ty += 20.0; }
            ty += 4.0;
            for (i, l) in e.risk.iter().enumerate() {
                if i == 0 { Self::txt(c, "⚠", tx, ty, &f(14.0, FB), "#ffb347", "left", false); }
                Self::txt(c, l, tx + 22.0, ty, &f(14.0, FB), "#ffb347", "left", false); ty += 19.0;
            }
        }
    }

    // ---------------------------------------------------------------- menu
    fn menu_items(&self) -> [String; 6] {
        [if self.started { "BACK TO CHILLING".into() } else { "ENTER THE GARAGE".into() }, format!("Visuals: {}%", (self.set.vis * 100.0).round()),
            format!("Reduced flashing: {}", if self.set.safe { "on" } else { "off" }), format!("Mouse: {}", if self.set.sens < 0.8 { "slow" } else if self.set.sens > 1.2 { "fast" } else { "normal" }),
            "Sober up".into(), "BACK TO THE FIGHTS".into()]
    }
    fn menu_act(&mut self, i: usize) {
        audio::sfx("confirm");
        match i {
            0 => self.enter(),
            1 => self.cycle_vis(),
            2 => { self.set.safe = !self.set.safe; self.save(); }
            3 => { self.set.sens = if self.set.sens < 0.8 { 1.0 } else if self.set.sens < 1.2 { 1.5 } else { 0.6 }; self.save(); }
            4 => self.sober(),
            _ => self.exit = true,
        }
    }
    fn enter(&mut self) {
        self.menu = false;
        if !self.started { self.started = true; self.toast("Welcome to the garage. The stash is on the coffee table, the aquarium bar and the shelf.", "#b8ffcc", 6.0); self.later.push((6.5, "There are 15 things to do in here. The list is on the whiteboard by the pool table.", "#ffd34d", 7.0)); }
    }
    fn draw_menu(&mut self, c: &mut Ctx) {
        c.fill_style("rgba(6,7,12,0.72)"); c.fill_rect(0.0, 0.0, W, H);
        let cx = W / 2.0;
        c.shadow_color("#39ff6a"); c.shadow_blur(24.0); Self::txt(c, "THE GARAGE", cx, 170.0, "64px Bungee", "#d8ffe4", "center", false); c.shadow_blur(0.0);
        Self::txt(c, if self.started { "PAUSED • THE GARAGE" } else { "POOL • DARTS • HOOPS • ARCADE • A CAR • A DOG • NO FIGHTING, JUST VIBES" }, cx, 204.0, "15px Arial", "#9aa3ad", "center", false);
        let items = self.menu_items(); self.menu_hits.clear();
        for (i, s) in items.iter().enumerate() {
            let (w, h) = if i == 0 || i == 5 { (380.0, 48.0) } else { (300.0, 36.0) }; let x = cx - w / 2.0; let y = 240.0 + i as f32 * 52.0 + if i > 0 { 8.0 } else { 0.0 } + if i == 5 { 8.0 } else { 0.0 };
            let on = i == self.sel;
            c.begin_path(); c.round_rect(x, y, w, h, 8.0); c.close_path();
            c.fill_style(if on { "rgba(57,255,106,0.22)" } else { "rgba(255,255,255,0.06)" }); c.fill(); c.stroke_style(if on { "#39ff6a" } else { "rgba(255,255,255,0.14)" }); c.line_width(if on { 2.0 } else { 1.0 }); c.stroke();
            Self::txt(c, s, cx, y + h / 2.0 + 6.0, if i == 0 || i == 5 { "18px Bungee" } else { "600 15px Arial" }, if on { "#ffffff" } else { "#c8ccd4" }, "center", false);
            self.menu_hits.push((x, y, w, h));
        }
        for (i, l) in ["WASD / arrows: walk  •  SHIFT: sprint  •  mouse: look  •  E or click: use  •  hold and let go: aim and throw  •  Q: stop what you are doing", "TAB: trip journal  •  R: sober up  •  V: visual intensity  •  M: mute  •  ESC: this menu",
            "Effects, timings and risks are based on commonly reported real-world info. Not medical advice."].iter().enumerate() {
            Self::txt(c, l, cx, 610.0 + i as f32 * 24.0, "14px Arial", if i == 2 { "#8d93a0" } else { "#aeb4bf" }, "center", false);
        }
    }
    pub fn pointer(&mut self, x: f32, y: f32, click: bool) {
        if !self.menu { return; }
        for (i, (bx, by, bw, bh)) in self.menu_hits.clone().into_iter().enumerate() {
            if x >= bx && x <= bx + bw && y >= by && y <= by + bh { if self.sel != i && !click { self.sel = i; } if click { self.sel = i; self.menu_act(i); } return; }
        }
    }

    // ---------------------------------------------------------------- frame. Returns true when you leave.
    pub fn frame(&mut self, c: &mut Ctx, dt: f32, inp: &Input, muted: bool, set: &mut Set3D) -> bool {
        if muted != self.muted { if self.frame_n > 0 { self.toast(if muted { "Sound off" } else { "Sound on" }, "#ffffff", 4.0); } self.muted = muted; }
        if self.menu {
            if inp.pressed(A::Up) { self.sel = (self.sel + 5) % 6; audio::sfx("select"); }
            if inp.pressed(A::Down) { self.sel = (self.sel + 1) % 6; audio::sfx("select"); }
            if inp.pressed(A::Confirm) || inp.pressed(A::Stash) || inp.pressed(A::Punch) { let i = self.sel; self.menu_act(i); }
            else if (inp.pressed(A::Left) || inp.pressed(A::Right)) && (1..=3).contains(&self.sel) { let i = self.sel; self.menu_act(i); }
            else if inp.pressed(A::Back) || inp.pressed(A::Pause) { if self.started { self.menu = false; } else { self.exit = true; } }
            self.journal = false;
        } else {
            let k = 0.0022 * self.set.sens; let ax = |neg: A, pos: A| (inp.down(pos) as i32 - inp.down(neg) as i32) as f32; let tap = |neg: A, pos: A| inp.pressed(pos) as i32 - inp.pressed(neg) as i32;
            let click = inp.pressed(A::Stash) || inp.pressed(A::Confirm) || inp.mouse_click; let look = (inp.mouse.0 * k + inp.pad_look.0 * dt * 2.6 * self.set.sens, inp.mouse.1 * k + inp.pad_look.1 * dt * 2.0 * self.set.sens);
            if inp.keys.contains(&KeyCode::KeyR) && !self.fun.busy() { self.sober(); }
            if inp.keys.contains(&KeyCode::KeyV) { self.cycle_vis(); let v = (self.set.vis * 100.0).round(); self.toast(format!("Visual intensity {v}%"), "#ffffff", 4.0); }
            self.pad = Pad::default();
            if self.fun.busy() {
                if inp.pressed(A::Back) || inp.pressed(A::Pause) || inp.keys.contains(&KeyCode::KeyQ) { self.quit_act(); }
                else { self.pad = Pad { look, mv: (clamp(ax(A::Left, A::Right) + inp.pad_move.0, -1.0, 1.0), clamp(ax(A::Down, A::Up) + inp.pad_move.1, -1.0, 1.0)), click, held: click || inp.mouse_held || inp.down(A::Stash) || inp.down(A::Confirm), brake: inp.down(A::Block), step: (tap(A::Left, A::Right), tap(A::Down, A::Up)), keys: inp.keys.clone() }; }
            }
            else if inp.pressed(A::Back) || inp.pressed(A::Pause) { self.menu = true; self.sel = 0; }
            else {
                if click { if self.journal { self.j_page += 1; } else if self.fun.pals.dog.hand && !self.target.is_some_and(|i| self.world.interact[i].kind != Kind::Act || self.world.interact[i].act != "dog") { let y = self.you(); self.fun.pals.dog.throw(&y); self.cool = 0.4; } else { self.use_it(); } }
                self.p.t_yaw += look.0; self.p.t_pitch = clamp(self.p.t_pitch - look.1, -1.45, 1.45);
            }
            self.journal = (inp.down(A::Moves) && !self.fun.busy()) || self.pin_journal;
            if !self.journal { self.j_page = 0; }
        }
        if self.exit { self.exit = false; self.leave(); return true; }
        let ax = |neg: A, pos: A| (inp.down(pos) as i32 - inp.down(neg) as i32) as f32;
        let mv = if self.menu || self.fun.busy() { (0.0, 0.0) } else { (clamp(ax(A::Left, A::Right) + inp.pad_move.0, -1.0, 1.0), clamp(ax(A::Down, A::Up) + inp.pad_move.1, -1.0, 1.0)) };
        // paused while the menu is open (after you've started); before that the room just sits there
        let ch = if !self.menu { self.update(dt, mv, inp.down(A::Block)) } else if !self.started { self.update(0.0, (0.0, 0.0), false) } else { self.ch };
        // DXM: vision drops frames like a flipbook (the last picture just stays on screen)
        self.frame_n += 1;
        let stut = (clamp(ch.g("stutter") * self.set.vis, 0.0, 1.2) * 5.0).round() as u32;
        if stut < 1 || self.frame_n % (stut + 1) == 0 || self.bufs.is_none() { self.render(c, &ch, set); }
        if let Some(b) = &self.bufs { let img = b[self.shown].img; c.draw_image_wh(img, 0.0, 0.0, W, H); }
        // glow, film grain and colour over the whole picture
        let fin = Finish { t: self.t, vig: 0.12, bloom: 0.75, ..Default::default() }; if let Some(img) = set.finish(c, &fin) { c.draw_image_wh(img, 0.0, 0.0, W, H); }
        self.draw_hud(c, &ch);
        if self.menu { self.draw_menu(c); }
        false
    }

    /// Scripted test steps, e.g. "enter;look 0 1.5 0 -0.2;use acid;step 100;journal".
    pub fn script(&mut self, s: &str) {
        for cmd in s.split(';') {
            let p: Vec<&str> = cmd.split_whitespace().collect();
            let n = |i: usize| p.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
            match p.first().copied().unwrap_or("") {
                "enter" => self.enter(),
                "menu" => self.menu = true,
                "look" => { let q = &mut self.p; q.x = n(1); q.z = n(2); q.yaw = n(3); q.t_yaw = n(3); q.pitch = n(4); q.t_pitch = n(4); q.seat = None; }
                "use" => if let Some(id) = p.get(1) {
                    if let Some(i) = self.world.interact.iter().position(|it| it.id == *id || (it.id.is_empty() && it.label.contains(*id))) { self.target = Some(i); self.cool = 0.0; self.use_it(); }
                },
                "step" => { let steps = (n(1) * 60.0).round() as i32; for _ in 0..steps { self.update(1.0 / 60.0, (0.0, 0.0), false); let y = self.you(); self.fun.cam(y, self.t); } }
                "do" => if let Some(a) = p.get(1) { if let Some(i) = self.world.interact.iter().position(|it| it.act == *a) { self.target = Some(i); self.cool = 0.0; self.use_it(); } },
                "lights" => self.mood = n(1) as usize % 4, "tv" => self.tv = n(1) as usize % 4, "door" => { self.door = n(1); self.door_to = n(1); }
                // hold <seconds> [side forward lookx looky]: press and hold with the stick over, then let go
                "hold" | "go" => { let held = p[0] == "hold"; for i in 0..(n(1) * 60.0).round() as i32 { self.armed = true; self.pad = Pad { held, click: held && i == 0, mv: (n(2), n(3)), look: (n(4) / 60.0, n(5) / 60.0), ..Default::default() }; self.update(1.0 / 60.0, (0.0, 0.0), false); let y = self.you(); self.fun.cam(y, self.t); } self.pad = Pad::default(); self.update(1.0 / 60.0, (0.0, 0.0), false); }
                "win" => { let k = n(1) as u32; self.fun.book.done = (1 << k.min(15)) - 1; self.fun.book.lighters = (1 << k.min(10)) - 1; }
                "journal" => { self.pin_journal = true; self.j_page = n(1) as usize; } // "journal 1" opens the second page
                "sit" => if let Some(s) = self.world.interact.iter().filter_map(|i| i.seat).nth(n(1) as usize) { self.sit(s); },
                _ => {}
            }
        }
    }
    /// Alt-tabbed away: open the menu so nothing happens behind your back.
    pub fn pause(&mut self) { if self.started { self.menu = true; self.sel = 0; } }
    pub fn free(&mut self, c: &mut Ctx) {
        self.free_targets(c); self.crit.free(c); let gl = self.gl.clone(); self.world.free(c);
        unsafe { gl.delete_vertex_array(self.vao); gl.delete_program(self.post.p); }
    }
}
