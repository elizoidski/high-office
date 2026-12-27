// HIGH OFFICE — combat: the fighter state machine, normals, chains, juggles, blocking, the 9 generic
// special types, the "Contact High" super, throws, projectiles, hit resolution and the AI controller.
// Port of js/combat.js. Fighters live in Game::fs (0 = player / P1, 1 = enemy / P2); every function
// takes a fighter index and reaches the opponent as 1 - fi.
use crate::audio::sfx;
use crate::fighter::*;
use crate::game::Game;
use crate::gfx::*;
use crate::input::A;
use crate::stash;

macro_rules! shake { ($g:expr, $px:expr) => {{ let px: f32 = $px; $g.cam.shake = $g.cam.shake.max(px); }} }
macro_rules! hitstop { ($g:expr, $s:expr) => {{ let s: f32 = $s; $g.hitstop = $g.hitstop.max(s.min(0.25)); }} }
fn ai_hit(f: &mut Fighter) { if let Some(ai) = f.ai.as_mut() { ai.on_hit(); } }
fn near_wall(v: &Fighter, dir: f32, aw: f32) -> bool { if dir > 0.0 { v.x > aw - EDGE - 40.0 } else { v.x < EDGE + 40.0 } }
pub fn can_be_hit(v: &Fighter, p: Option<&HitP>) -> bool {
    let otg = p.map(|p| p.otg).unwrap_or(false) && v.state == "down" && !v.otg_used;
    v.hp > 0.0 && v.invul_t <= 0.0 && (!is_nohit(v.state) || otg) && !(v.state == "launched" && v.juggle >= JUGGLE_MAX)
}
fn sp_n(i: usize) -> &'static str { if i == 1 { "sp1" } else { "sp0" } }

pub struct MeleeHit { pub bx: Rect, pub params: HitP, pub atk: bool, pub rid: u64 }

impl Game {
    fn intro_t(&self) -> Option<f32> { if self.fight_phase == "intro" { Some(self.phase_t) } else { None } }
    pub fn end_super_fx(&mut self) {
        self.cb.dim_target = 0.0; self.cb.freeze_t = 0.0; self.cb.super_owner = None;
        self.cam.zoom_target = 1.0;
    }
    fn set_st(&mut self, fi: usize, name: &'static str) { self.fs[fi].set_state(name); }

    // ---------------------------------------------------------------- input
    pub fn cdown(&self, fi: usize, a: A) -> bool {
        let f = &self.fs[fi];
        match f.ctrl {
            Ctrl::Local => self.input.down(a),
            Ctrl::Peer => self.remote.down(a),
            Ctrl::Ai => f.ai.as_ref().map(|ai| ai.held[a as usize]).unwrap_or(false),
            Ctrl::None => false,
        }
    }
    fn fk(&self, fi: usize) -> A { if self.fs[fi].facing > 0.0 { A::Right } else { A::Left } }
    fn bk(&self, fi: usize) -> A { if self.fs[fi].facing > 0.0 { A::Left } else { A::Right } }
    fn away_key(&self, fi: usize) -> A { if self.fs[1 - fi].x >= self.fs[fi].x { A::Left } else { A::Right } }
    fn toward_key(&self, fi: usize) -> A { if self.away_key(fi) == A::Left { A::Right } else { A::Left } }
    fn mv(&self, fi: usize) -> f32 { (if self.cdown(fi, A::Right) { 1.0 } else { 0.0 }) - (if self.cdown(fi, A::Left) { 1.0 } else { 0.0 }) }
    fn peek(&mut self, fi: usize, b: B) -> Option<BufE> { let t = self.t; self.fs[fi].peek(b, t) }
    fn consume(&mut self, fi: usize, b: B) -> Option<BufE> { let t = self.t; self.fs[fi].consume(b, t) }

    /// Reads new presses into the buffer (the local/peer controllers keep a timestamped history so presses
    /// made during hitstop frames are not lost).
    fn read_input(&mut self, fi: usize, on: bool, dt: f32) {
        if self.fs[fi].ctrl == Ctrl::Ai { self.ai_think(fi, dt, on); }
        let ctrl = self.fs[fi].ctrl;
        let now = self.t;
        let input_on = on && ctrl != Ctrl::None && self.fs[fi].hp > 0.0;
        self.fs[fi].input_on = input_on;
        if !input_on { let f = &mut self.fs[fi]; f.buf = [None; NB]; f.last_hist_t = now; return; }
        let (fk, bk) = (self.fk(fi), self.bk(fi));
        let snap = BufE { t: now, dn: self.cdown(fi, A::Down), fw: self.cdown(fi, fk), bk: self.cdown(fi, bk), blk: self.cdown(fi, A::Block) };
        match ctrl {
            Ctrl::Local | Ctrl::Peer => {
                let hist: Vec<crate::input::Press> = {
                    let h = if ctrl == Ctrl::Local { &self.input.history } else { &self.remote.history };
                    let lt = self.fs[fi].last_hist_t;
                    h.iter().filter(|p| p.t > lt).copied().collect()
                };
                let f = &mut self.fs[fi];
                let mut max_t = f.last_hist_t;
                for ev in hist {
                    if ev.t > max_t { max_t = ev.t; }
                    // directions as they were when the button went down (or still are)
                    let at = BufE { t: now, dn: snap.dn || ev.with(A::Down), fw: ev.with(fk) && !ev.with(bk), bk: ev.with(bk) && !ev.with(fk), blk: snap.blk || ev.with(A::Block) };
                    if let Some(b) = buf_of(ev.a) { f.buf[b as usize] = Some(at); }
                    if ev.a == A::Block {
                        if ev.t - f.block_tap_t < 0.4 { f.parry_lock = ev.t + 0.4; }
                        f.block_tap_t = ev.t;
                    }
                    if ev.a == A::Left || ev.a == A::Right {
                        match f.last_tap {
                            Some((a, t)) if a == ev.a && ev.t - t < 0.26 => {
                                f.buf[if ev.a == fk { B::DashF } else { B::DashB } as usize] = Some(snap);
                                f.last_tap = None;
                            }
                            _ => f.last_tap = Some((ev.a, ev.t)),
                        }
                    }
                }
                f.last_hist_t = max_t;
            }
            Ctrl::Ai => {
                let press = self.fs[fi].ai.as_ref().map(|a| a.press).unwrap_or_default();
                let f = &mut self.fs[fi];
                for (i, &p) in press.iter().enumerate() {
                    if p { if let Some(b) = buf_of(A::from_index(i)) { f.buf[b as usize] = Some(snap); } }
                }
            }
            Ctrl::None => {}
        }
    }

    /// which normal a button press becomes, from the directions held when it was pressed
    fn normal_for(&self, fi: usize, punch: bool, b: Option<BufE>) -> &'static str {
        let f = &self.fs[fi];
        let o = &self.fs[1 - fi];
        if !f.on_ground { return if punch { "airp" } else if b.map(|b| b.dn).unwrap_or(false) { "dive" } else { "air" }; }
        if let Some(b) = b {
            if b.dn {
                if punch { return "heavy"; }
                return if o.state == "down" && !o.otg_used && (o.x - f.x).abs() < 200.0 { "stomp" } else { "sweep" };
            }
            if f.run && b.fw { return if punch { "shoulder" } else { "slide" }; } // straight out of a run
            if b.fw { return if punch { "fpunch" } else { "axe" }; }
            if b.bk { return if punch { "bpunch" } else { "roundhouse" }; }
        }
        if punch { "punch" } else { "kick" }
    }

    // ---------------------------------------------------------------- state machine
    fn step(&mut self, fi: usize, dt: f32) {
        let m = cmods(&self.fs[fi]);
        let peyote = has_buff(&self.fs[fi], "peyote");
        let acid = has_buff(&self.fs[fi], "acid");
        let (mut spirit, mut ghost) = (false, false);
        {
            let f = &mut self.fs[fi];
            f.sdt = dt;
            f.state_t += if is_atk_state(f.state) { dt * m.atk } else { dt };
            f.sz += (m.size - f.sz) * (dt * 5.0).min(1.0);
            f.invul_t = (f.invul_t - dt).max(0.0);
            f.flash_t = (f.flash_t - dt).max(0.0);
            f.shield_t = (f.shield_t - dt).max(0.0);
            f.cd_proj = (f.cd_proj - dt).max(0.0);
            f.cd_sum = (f.cd_sum - dt).max(0.0);
            f.cd_shield = (f.cd_shield - dt).max(0.0);
            f.stun_t = (f.stun_t - dt).max(0.0);
            if peyote && f.input_on && f.hp > 0.0 {
                f.spirit_t -= dt;
                if f.spirit_t <= 0.0 { f.spirit_t = 2.3; spirit = true; }
            } else { f.spirit_t = 0.6; }
            if f.ghost_t > 0.0 {
                f.ghost_t -= dt; f.ghost_e -= dt;
                if f.ghost_e <= 0.0 { f.ghost_e = 0.035; ghost = true; }
            }
            f.sj_t = (f.sj_t - dt).max(0.0);
        }
        if spirit { self.spawn_spirit(fi); }
        if ghost { self.ghost(fi); }
        if acid {
            let (pn, pt) = self.fs[fi].pose(self.intro_t());
            let f = &mut self.fs[fi];
            f.trail.push_back(TrailE { x: f.x, y: f.y, pose: pn, pt, facing: f.facing, sz: f.sz });
            if f.trail.len() > 12 { f.trail.pop_front(); }
        } else { self.fs[fi].trail.clear(); }
        if self.fs[fi].held_by {
            let hs = self.fs[1 - fi].state;
            let f = &mut self.fs[fi];
            if f.state != "hit" || !(hs == "special" || hs == "super" || hs == "throw") || f.state_t > 4.0 {
                f.held_by = false;
                if f.state == "hit" { f.hitstun = f.hitstun.min(f.state_t + 0.2); }
            } else { f.vx = 0.0; f.vy = 0.0; f.kbx = 0.0; return; }
        }
        let st = self.fs[fi].state;
        let floor = self.floor_y;
        match st {
            "idle" | "walk" | "crouch" | "block" | "crouchBlock" => self.do_free(fi),
            "jump" => self.do_air_free(fi, dt),
            "land" => { let f = &self.fs[fi]; if f.state_t >= f.land_t || (f.input_on && f.state_t >= f.land_t * 0.4 && self.cdown(fi, A::Block)) { self.to_idle(fi); } }
            "airdash" => self.do_air_dash(fi),
            "charge" => self.do_charge(fi, dt),
            "special" => self.do_special(fi, dt),
            "super" => self.do_super(fi, dt),
            "dash" | "backdash" => self.do_dash(fi),
            "throw" => self.do_throw(fi),
            "taunt" => {
                self.fs[fi].vx = 0.0;
                if self.fs[fi].state_t >= 1.0 {
                    add_meter(&mut self.fs[fi], 12.0);
                    let (x, y) = (self.fs[fi].x, self.fs[fi].y);
                    self.cb.pop(x, y - 260.0, "+METER", "#ff2bd6");
                    self.to_idle(fi);
                }
            }
            "roll" => {
                let f = &mut self.fs[fi];
                f.vx = f.roll_dir * 640.0;
                if f.state_t >= 0.32 { f.vx = 0.0; self.to_idle(fi); }
            }
            "stash" => {
                let f = &mut self.fs[fi];
                f.vx = 0.0;
                if f.state_t >= (if f.use_t > 0.0 { f.use_t } else { 0.6 }) { f.trick = None; self.to_idle(fi); }
            }
            "hit" => { if !self.try_breaker(fi) && self.fs[fi].state_t >= self.fs[fi].hitstun { self.to_idle(fi); } }
            "blockstun" => { if self.fs[fi].state_t >= self.fs[fi].hitstun { self.to_idle(fi); } }
            "launched" => { self.try_breaker(fi); }
            "down" => {
                let f = &self.fs[fi];
                let mut done = false;
                if f.input_on && f.state_t >= 0.25 && f.hp > 0.0 {
                    let mv = self.mv(fi);
                    if mv != 0.0 {
                        self.set_st(fi, "roll");
                        let f = &mut self.fs[fi];
                        f.roll_dir = mv; f.invul_t = 0.42;
                        let x = f.x;
                        sfx("whiff"); self.cb.dust(x, floor, 4);
                        done = true;
                    } else if self.consume(fi, B::Up).is_some() {
                        self.set_st(fi, "wakeup"); self.fs[fi].invul_t = 0.35; done = true;
                    }
                }
                if !done && self.fs[fi].state_t >= 0.75 { self.set_st(fi, "wakeup"); self.fs[fi].invul_t = 0.35; }
            }
            "wakeup" => { if self.fs[fi].state_t >= 0.22 { self.to_idle(fi); } }
            "dizzy" | "stunned" => {
                self.fs[fi].vx = 0.0;
                if self.fs[fi].stun_t <= 0.0 { if self.fs[fi].hp > 0.0 { self.to_idle(fi); } else { self.set_st(fi, "ko"); } }
            }
            "ko" | "greenout" | "victory" | "intro" | "sit" => { if self.fs[fi].on_ground { self.fs[fi].vx = 0.0; } }
            s if is_atk_state(s) => self.do_attack(fi, dt),
            _ => { if self.fs[fi].state_t > 0.8 { self.to_idle(fi); } }
        }
        self.physics(fi, dt);
    }

    fn physics(&mut self, fi: usize, dt: f32) {
        let (floor, aw) = (self.floor_y, self.arena_w);
        let mut bounce = false;
        {
            let f = &mut self.fs[fi];
            if !f.on_ground { f.vy += (if f.state == "launched" || f.state == "ko" { GRAV_LAUNCH } else { GRAV }) * dt; }
            f.x += (f.vx + f.kbx) * dt;
            f.y += f.vy * dt;
            // WALL BOUNCE: a hard launch into the wall pops them back out for a follow-up juggle (once per launch)
            if f.state == "launched" && !f.wb && f.vx.abs() >= 200.0 && f.hp > 0.0
                && ((f.vx < 0.0 && f.x <= EDGE + 4.0) || (f.vx > 0.0 && f.x >= aw - EDGE - 4.0)) {
                f.wb = true;
                f.x = clamp(f.x, EDGE + 5.0, aw - EDGE - 5.0);
                f.vx = -f.vx * 0.42; f.vy = f.vy.min(-560.0);
                bounce = true;
            }
        }
        if bounce {
            let (x, y) = (self.fs[fi].x, self.fs[fi].y);
            let now = self.t;
            self.cb.pop(x, y - 240.0, "WALL BOUNCE!", "#ffb347"); self.cb.impact(x, y - 120.0, 70.0, now); self.cb.star(x, y - 120.0, "#ffb347", 1.0);
            self.cb.dust(x, y - 120.0, 6); shake!(self, 9.0); hitstop!(self, 0.07); sfx("heavy");
        }
        let landed = {
            let f = &mut self.fs[fi];
            if f.y >= floor {
                f.y = floor;
                if !f.on_ground { f.on_ground = true; f.vy = 0.0; true } else { f.vy = 0.0; false }
            } else { f.on_ground = false; false }
        };
        if landed { self.on_land(fi); }
        let f = &mut self.fs[fi];
        if f.kbx != 0.0 {
            f.kbx *= (-(if f.on_ground { 9.0 } else { 2.5 }) * dt).exp();
            if f.kbx.abs() < 6.0 { f.kbx = 0.0; }
        }
    }

    fn on_land(&mut self, fi: usize) {
        let floor = self.floor_y;
        let st = self.fs[fi].state;
        { let f = &mut self.fs[fi]; f.adash = false; f.jump_tag = None; }
        let x = self.fs[fi].x;
        if st == "jump" || st == "airdash" || atk(st).map(|d| d.aerial).unwrap_or(false) {
            self.set_st(fi, "land");
            self.fs[fi].land_t = if st == "dive" { 0.16 } else if st == "jump" { 0.035 } else { 0.07 };
            sfx("land"); self.cb.dust(x, floor, 3);
        } else if st == "launched" && self.fs[fi].gb_pending {
            // GROUND BOUNCE (from an air spike): pop back up for one more juggle
            let f = &mut self.fs[fi];
            f.gb_pending = false; f.gb = true;
            f.on_ground = false; f.y = floor - 1.0; f.vy = -950.0; f.vx *= 0.2;
            let y = f.y;
            self.cb.pop(x, y - 230.0, "GROUND BOUNCE!", "#ff9d2e");
            self.cb.ring(x, floor + 2.0, "#ff9d2e", 220.0); self.cb.dust(x, floor, 12); shake!(self, 12.0); hitstop!(self, 0.08); sfx("heavy");
            let now = self.t;
            self.cb.impact(x, floor - 60.0, 80.0, now);
        } else if st == "launched" {
            let vx = self.fs[fi].vx;
            self.fs[fi].gb = false; self.fs[fi].roll_dir = 0.0;
            self.set_st(fi, "down");
            let f = &mut self.fs[fi];
            f.juggle = 0; f.kbx = vx * 0.4; f.wb = false;
            sfx("land"); shake!(self, 5.0); self.cb.dust(x, floor, 7);
        } else if st == "ko" {
            let f = &mut self.fs[fi];
            f.vx = 0.0; f.kbx = f.facing * -120.0; f.land_t = f.state_t.max(0.11);
            sfx("land"); shake!(self, 7.0); self.cb.dust(x, floor, 9);
        } else if st == "special" && self.fs[fi].sp.as_ref().map(|s| s.kind == "uppercut" || s.kind == "slam").unwrap_or(false) {
            self.sp_land(fi);
        } else { self.fs[fi].vx = 0.0; }
    }

    fn to_idle(&mut self, fi: usize) {
        { let f = &mut self.fs[fi]; f.sp = None; f.atk = None; f.sup = None; }
        if !self.fs[fi].on_ground { self.set_st(fi, "jump"); self.fs[fi].air_used = true; return; }
        self.set_st(fi, "idle");
        self.do_free(fi);
    }

    fn do_free(&mut self, fi: usize) {
        if !self.fs[fi].on_ground { self.set_st(fi, "jump"); self.fs[fi].air_used = true; return; }
        if self.fs[fi].hp <= 0.0 { self.set_st(fi, "ko"); return; }
        if self.fs[fi].stun_t > 0.0 { self.set_st(fi, "dizzy"); return; }
        if !self.fs[fi].input_on { if self.fs[fi].state != "idle" { self.set_st(fi, "idle"); } let f = &mut self.fs[fi]; f.vx = 0.0; f.run = false; return; }
        if self.try_actions(fi) { return; }
        let dn = self.cdown(fi, A::Down);
        if self.cdown(fi, A::Block) {
            let w = if dn { "crouchBlock" } else { "block" };
            if self.fs[fi].state != w { self.set_st(fi, w); }
            self.fs[fi].vx = 0.0; return;
        }
        if self.cdown(fi, A::Up) || self.consume(fi, B::Up).is_some() { self.do_jump(fi); return; }
        if dn { if self.fs[fi].state != "crouch" { self.set_st(fi, "crouch"); } self.fs[fi].vx = 0.0; return; }
        let mv = self.mv(fi);
        let sp = cmods(&self.fs[fi]).speed;
        let (v0, dt) = (self.fs[fi].vx, self.fs[fi].sdt);
        if mv != 0.0 {
            if self.fs[fi].state != "walk" { self.set_st(fi, "walk"); }
            let f = &mut self.fs[fi];
            let fwd = mv == f.facing;
            f.walk_dir = if fwd { 1.0 } else { -1.0 };
            if !fwd { f.run = false; }
            let top = WALK * f.stats.speed * sp * if !fwd { 0.78 } else if f.run { RUN } else { 1.0 };
            // steps off at two thirds speed and is at full speed a few frames later; turning round is instant
            let v = if v0 * mv > 0.0 { v0.abs() } else { 0.0 };
            f.vx = mv * if v > top { (v - 5200.0 * dt).max(top) } else { (v.max(top * 0.66) + 2600.0 * dt).min(top) };
        } else {
            if self.fs[fi].state != "idle" { self.set_st(fi, "idle"); }
            let f = &mut self.fs[fi];
            f.run = false;
            f.vx = if v0.abs() < 40.0 { 0.0 } else { v0 * (-24.0 * dt).exp() }; // a short slide to a stop
        }
    }

    fn try_actions(&mut self, fi: usize) -> bool {
        if self.consume(fi, B::Super).is_some() && self.fs[fi].meter >= 100.0 && self.start_super(fi) { return true; }
        if let Some(b) = self.consume(fi, B::Special) { if self.start_special(fi, if b.dn { 1 } else { 0 }, b.blk) { return true; } }
        if let Some(b) = self.consume(fi, B::Stash) { if self.try_stash(fi) || self.try_vape_trick(fi, b) { return true; } }
        if let Some(b) = self.consume(fi, B::Throw) {
            let back = b.bk || self.cdown(fi, self.away_key(fi));
            self.start_throw(fi, back); return true;
        }
        if let (Some(p), Some(k)) = (self.peek(fi, B::Punch), self.peek(fi, B::Kick)) { // J + K together = throw
            let bk = p.bk || k.bk;
            self.consume(fi, B::Punch); self.consume(fi, B::Kick); self.start_throw(fi, bk); return true;
        }
        if self.consume(fi, B::DashF).is_some() { self.start_dash(fi, false); return true; }
        if self.consume(fi, B::DashB).is_some() { self.start_dash(fi, true); return true; }
        if let Some(b) = self.consume(fi, B::Punch) { let m = self.normal_for(fi, true, Some(b)); self.start_attack(fi, m, 0); return true; }
        if let Some(b) = self.consume(fi, B::Kick) { let m = self.normal_for(fi, false, Some(b)); self.start_attack(fi, m, 0); return true; }
        if self.consume(fi, B::Taunt).is_some() { self.start_taunt(fi); return true; }
        false
    }

    fn do_air_free(&mut self, fi: usize, dt: f32) {
        if self.fs[fi].on_ground { self.to_idle(fi); return; }
        if !self.fs[fi].input_on { return; }
        // air control: steer a little while airborne
        let mv = self.mv(fi);
        if mv != 0.0 && dt > 0.0 {
            let sp = cmods(&self.fs[fi]).speed;
            let f = &mut self.fs[fi];
            let cap = JUMP_VX * f.stats.speed * sp.min(1.3) * 1.05;
            f.vx = clamp(f.vx + mv * 1500.0 * dt, -cap, cap);
        }
        if self.fs[fi].vy > 0.0 && self.cdown(fi, A::Down) { self.fs[fi].vy += 1700.0 * dt; } // hold down to drop faster
        // AIR DASH: double-tap forward/back in the air (once per jump)
        if !self.fs[fi].adash && self.fs[fi].state_t > 0.05 {
            let fd = self.consume(fi, B::DashF);
            let bd = if fd.is_some() { None } else { self.consume(fi, B::DashB) };
            if fd.is_some() || bd.is_some() {
                self.set_st(fi, "airdash");
                let act = self.cb.next_act();
                let f = &mut self.fs[fi];
                f.adash = true; f.ad_back = bd.is_some(); f.act_id = act;
                f.ghost_t = 0.24;
                let (x, y) = (f.x, f.y);
                self.cb.ring(x, y - 110.0, "#bfe6ff", 70.0); sfx("whiff");
                return;
            }
        }
        // double jump: press jump again (once per jump, before any air attack)
        if !self.fs[fi].dj && !self.fs[fi].air_used && self.fs[fi].state_t > 0.1 && self.consume(fi, B::Up).is_some() {
            let jid = self.cb.next_jmp();
            let f = &mut self.fs[fi];
            f.dj = true; f.vy = JUMP_V * 0.82;
            if mv != 0.0 { f.vx = mv * JUMP_VX * f.stats.speed; }
            f.jump_id = jid; f.state_t = 0.0;
            let (x, y) = (f.x, f.y);
            self.cb.ring(x, y + 4.0, "#bfe6ff", 90.0); sfx("jump");
            return;
        }
        if self.fs[fi].air_used { return; }
        if self.consume(fi, B::Punch).is_some() { self.start_attack(fi, "airp", 0); return; }
        if let Some(b) = self.consume(fi, B::Kick) {
            let m = if b.dn || self.cdown(fi, A::Down) { "dive" } else if b.bk || self.cdown(fi, self.away_key(fi)) { "moonsault" } else { "air" };
            self.start_attack(fi, m, 0);
        }
    }

    // ---------------------------------------------------------------- movement techniques
    fn start_dash(&mut self, fi: usize, back: bool) {
        self.set_st(fi, if back { "backdash" } else { "dash" });
        let act = self.cb.next_act();
        let f = &mut self.fs[fi];
        f.act_id = act;
        if back { f.invul_t = f.invul_t.max(0.12); }
        let x = f.x;
        self.cb.dust(x, self.floor_y, 4); sfx("whiff");
    }
    fn do_dash(&mut self, fi: usize) {
        let sp = cmods(&self.fs[fi]).speed;
        let (back, t) = (self.fs[fi].state == "backdash", self.fs[fi].state_t);
        let dur = if back { 0.26 } else { 0.22 };
        {
            let f = &mut self.fs[fi];
            let s = WALK * f.stats.speed * sp;
            f.vx = if t < dur { (if back { -1.0 } else { 1.0 }) * f.facing * (if back { 2.7 } else { 3.2 }) * s * (1.0 - (t / dur) * 0.5) } else { 0.0 };
        }
        let on = self.fs[fi].input_on;
        if !back && t >= 0.04 && on {
            if let Some(pb) = self.peek(fi, B::Punch) {
                if !pb.dn { self.consume(fi, B::Punch); self.start_attack(fi, "shoulder", 0); self.fs[fi].ghost_t = 0.2; return; } // dash + J = SHOULDER CHECK
            }
            if self.consume(fi, B::Kick).is_some() { // dash + K = baseball slide
                self.start_attack(fi, "slide", 0);
                let x = self.fs[fi].x; self.cb.dust(x, self.floor_y, 6); return;
            }
        }
        if !back && t >= 0.07 && on && self.try_actions(fi) { return; } // dash straight into an attack
        // keep holding forward and the dash turns into a run
        if !back && on && t >= dur * 0.8 && self.mv(fi) == self.fs[fi].facing && !self.cdown(fi, A::Block) && !self.cdown(fi, A::Down) {
            let v = self.fs[fi].vx;
            self.set_st(fi, "walk");
            let f = &mut self.fs[fi];
            f.run = true; f.walk_dir = 1.0; f.vx = v;
            return;
        }
        if t >= dur + 0.03 || (back && t >= dur * 0.8 && on && self.cdown(fi, A::Block)) { self.to_idle(fi); }
    }
    fn start_taunt(&mut self, fi: usize) {
        self.set_st(fi, "taunt");
        let act = self.cb.next_act();
        self.fs[fi].act_id = act;
        let f = &self.fs[fi];
        let txt = TAUNTS[(rnd() * TAUNTS.len() as f32) as usize % TAUNTS.len()];
        let col = if f.side == 'p' { "#1f6feb" } else { "#ff2bd6" };
        let (x, y) = (f.x, f.y);
        self.cb.burst(x, y - 290.0, txt, col, 0.8, 1.0);
    }

    // ---------------------------------------------------------------- throws (J+K / O), techable
    fn can_throw(&self, fi: usize) -> bool {
        let (f, o) = (&self.fs[fi], &self.fs[1 - fi]);
        self.fight_phase == "fight" && o.hp > 0.0 && o.on_ground && o.invul_t <= 0.0 && !o.held_by && !is_nohit(o.state)
            && o.state != "launched" && o.state != "roll" && (o.x - f.x).abs() < 125.0 * f.sz && (o.x - f.x) * f.facing > -10.0
    }
    fn start_throw(&mut self, fi: usize, back: bool) {
        self.set_st(fi, "throw");
        let act = self.cb.next_act();
        let f = &mut self.fs[fi];
        f.thr = Some(Thr { grabbed: false, back, thrown: false, g_t: 0.0 });
        f.act_id = act; f.last_connect = false;
        f.thr_pose = "reach"; f.thr_pose_t = 0.0;
    }
    fn do_throw(&mut self, fi: usize) {
        let oi = 1 - fi;
        let Some(mut s) = self.fs[fi].thr.take() else { self.to_idle(fi); return };
        let t = self.fs[fi].state_t;
        self.fs[fi].vx = 0.0;
        let (floor, aw) = (self.floor_y, self.arena_w);
        if !s.grabbed {
            self.fs[fi].thr_pose = "reach"; self.fs[fi].thr_pose_t = if t < 0.16 { t / 0.16 * 0.6 } else { 0.6 + (t - 0.16) / 0.34 * 0.4 };
            if (0.08..0.16).contains(&t) && self.can_throw(fi) {
                s.grabbed = true; s.g_t = t; self.fs[fi].last_connect = true;
                self.set_st(oi, "hit");
                let o = &mut self.fs[oi];
                o.hitstun = 9.0; o.held_by = true; o.vx = 0.0; o.vy = 0.0; o.kbx = 0.0;
                if let Some(ai) = o.ai.as_mut() { ai.plan = None; ai.mode = "neutral"; } // onThrown
                let (x, y) = (o.x, o.y);
                self.cb.pop(x, y - 250.0, "GRABBED!", "#ffd34d"); sfx("hit");
            }
            if !s.grabbed && t >= 0.5 { self.to_idle(fi); return; }
            self.fs[fi].thr = Some(s);
            return;
        }
        let gt = t - s.g_t;
        if self.fs[oi].held_by {
            {
                let (f, o) = pair(&mut self.fs, fi);
                o.x = clamp(f.x + f.facing * 70.0 * f.sz, EDGE, aw - EDGE); o.y = floor; o.on_ground = true; o.facing = -f.facing;
            }
            // tech: the victim presses throw (or J+K) in time
            let tech = gt < 0.35 && (self.peek(oi, B::Throw).is_some() || (self.peek(oi, B::Punch).is_some() && self.peek(oi, B::Kick).is_some()));
            if tech {
                self.consume(oi, B::Throw); self.consume(oi, B::Punch); self.consume(oi, B::Kick);
                self.fs[oi].held_by = false;
                let dir = if self.fs[oi].x >= self.fs[fi].x { 1.0 } else { -1.0 };
                self.set_st(oi, "hit"); self.fs[oi].hitstun = 0.22; self.fs[oi].kbx = dir * 420.0;
                self.set_st(fi, "hit"); self.fs[fi].hitstun = 0.22; self.fs[fi].kbx = -dir * 420.0;
                let (mx, y) = ((self.fs[fi].x + self.fs[oi].x) / 2.0, self.fs[fi].y);
                self.cb.spark(mx, y - 160.0, true, "#bfe6ff", true);
                self.cb.pop(mx, y - 270.0, "THROW ESCAPED", "#bfe6ff");
                sfx("block"); hitstop!(self, 0.06);
                return;
            }
        }
        if gt < 0.35 { self.fs[fi].thr_pose = "lift"; self.fs[fi].thr_pose_t = clamp(gt / 0.33, 0.0, 1.0); }
        else { self.fs[fi].thr_pose = "toss"; self.fs[fi].thr_pose_t = clamp((gt - 0.35) / 0.3, 0.0, 1.0); }
        if !s.thrown && gt >= 0.35 {
            s.thrown = true;
            if self.fs[oi].held_by {
                self.fs[oi].held_by = false;
                let mut dir = self.fs[fi].facing;
                if s.back { // toss them over your shoulder: switch sides
                    let (f, o) = pair(&mut self.fs, fi);
                    o.x = clamp(f.x - f.facing * 80.0, EDGE, aw - EDGE); dir = -f.facing;
                    let (x, y) = (f.x, f.y);
                    self.cb.burst(x, y - 280.0, "SWITCH!", "#ffd34d", 0.7, 0.7);
                }
                let (ox, oy) = (self.fs[oi].x, self.fs[oi].y);
                self.fs[fi].thr = Some(s.clone());
                self.apply_hit(fi, oi, HitP { dmg: 100.0, lvl: "unblockable", hs: 0.5, bs: 0.2, kb: 380.0, knock: -620.0, str_: 0.95,
                    unarmorable: true, color: Some("#ffd34d"), ..Default::default() }, (Some(ox), Some(oy - 130.0), Some(dir)));
                if self.fs[fi].state != "throw" { return; }
                self.fs[fi].thr = None;
            }
        }
        if s.thrown && gt >= 0.65 { self.to_idle(fi); return; }
        self.fs[fi].thr = Some(s);
    }

    // ---------------------------------------------------------------- combo breaker: forward + block while being comboed
    fn try_breaker(&mut self, fi: usize) -> bool {
        let oi = 1 - fi;
        {
            let f = &self.fs[fi];
            if !f.input_on || f.held_by || f.hp <= 0.0 || f.meter < BREAK_COST { return false; }
            let o = &self.fs[oi];
            if o.combo < 2 || self.cb.super_owner == Some(oi) { return false; }
        }
        let Some(b) = self.peek(fi, B::Block) else { return false };
        let fk = self.fk(fi);
        if !(b.fw || self.cdown(fi, fk) || self.cdown(fi, self.toward_key(fi))) { return false; }
        self.consume(fi, B::Block);
        self.fs[fi].meter -= BREAK_COST;
        let dir = if self.fs[oi].x >= self.fs[fi].x { 1.0 } else { -1.0 };
        self.set_st(oi, "hit");
        { let o = &mut self.fs[oi]; o.hitstun = 0.55; o.kbx = dir * 700.0; o.flash_t = 0.14; o.combo = 0; ai_hit(o); }
        self.fs[fi].juggle = 0;
        if self.fs[fi].on_ground { self.set_st(fi, "idle"); }
        else { self.set_st(fi, "jump"); let f = &mut self.fs[fi]; f.air_used = true; f.vy = f.vy.min(-300.0); f.vx = -dir * 150.0; }
        self.fs[fi].invul_t = 0.4;
        let (mx, y, x) = ((self.fs[fi].x + self.fs[oi].x) / 2.0, self.fs[fi].y, self.fs[fi].x);
        self.cb.burst(mx, y - 270.0, "BREAKER!", "#4fc3ff", 1.2, 1.0);
        self.cb.ring(x, self.floor_y + 2.0, "#4fc3ff", 300.0);
        shake!(self, 10.0); hitstop!(self, 0.12); sfx("super");
        true
    }

    fn do_jump(&mut self, fi: usize) {
        // jumping after someone you just launched is always the big chase jump, whenever you press it
        let (gap, chase) = { let (f, o) = (&self.fs[fi], &self.fs[1 - fi]); ((o.x - f.x) * f.facing, f.last_connect && f.combo > 0 && o.state == "launched") };
        if chase && (-60.0..300.0).contains(&gap) { self.super_jump(fi); return; }
        let mv = self.mv(fi);
        let sp = cmods(&self.fs[fi]).speed;
        self.set_st(fi, "jump");
        let jid = self.cb.next_jmp();
        let floor = self.floor_y;
        let f = &mut self.fs[fi];
        f.on_ground = false; f.y = floor - 1.0;
        f.vy = JUMP_V;
        f.vx = mv * JUMP_VX * f.stats.speed * sp.min(1.3) * if f.run { 1.35 } else { 1.0 };
        f.run = false; f.air_n = 0; f.used = 0;
        f.air_used = false; f.dj = false; f.adash = false; f.jump_tag = None; f.jump_id = jid;
        f.buf[B::Up as usize] = None;
        let x = f.x;
        sfx("jump"); self.cb.dust(x, floor, 3);
    }

    /// SUPER JUMP: cancel a connected launcher (or string ender) with up to chase them into the air
    fn super_jump(&mut self, fi: usize) {
        self.set_st(fi, "jump");
        let floor = self.floor_y;
        let mut vy = JUMP_V * 1.17;
        let o = &self.fs[1 - fi];
        if o.state == "launched" {
            let peak = if o.vy < 0.0 { o.y - (o.vy * o.vy) / (2.0 * GRAV_LAUNCH) } else { o.y };
            let h = clamp(floor - peak + 25.0, 120.0, 420.0);
            vy = clamp(-(2.0 * GRAV * h).sqrt(), JUMP_V * 1.25, JUMP_V * 0.8);
        }
        let (jid, act) = (self.cb.next_jmp(), self.cb.next_act());
        let f = &mut self.fs[fi];
        f.on_ground = false; f.y = floor - 1.0;
        f.vy = vy; f.vx = f.facing * 150.0;
        f.air_used = false; f.dj = false; f.adash = false; f.chain = 0; f.air_n = 0; f.used = 0;
        f.jump_tag = Some("sjump"); f.jump_id = jid; f.act_id = act;
        f.ghost_t = 0.4; f.sj_t = 0.45;
        let (x, y) = (f.x, f.y);
        self.cb.ring(x, floor + 2.0, "#ffffff", 160.0); self.cb.dust(x, floor, 8);
        self.cb.pop(x, y - 280.0, "SUPER JUMP", "#7fe9ff"); sfx("jump"); shake!(self, 4.0);
    }
    fn do_air_dash(&mut self, fi: usize) {
        let t = self.fs[fi].state_t;
        if self.fs[fi].on_ground { self.to_idle(fi); return; }
        if t < 0.2 { let f = &mut self.fs[fi]; f.vy = 0.0; f.vx = (if f.ad_back { -1.0 } else { 1.0 }) * f.facing * 880.0 * (1.0 - t * 2.2); }
        if t >= 0.06 && self.fs[fi].input_on {
            if let Some(b) = self.consume(fi, B::Punch) { let m = if b.dn || self.cdown(fi, A::Down) { "spike" } else { "airp" }; self.start_attack(fi, m, 0); return; }
            if let Some(b) = self.consume(fi, B::Kick) { let m = if b.dn || self.cdown(fi, A::Down) { "dive" } else { "air" }; self.start_attack(fi, m, 0); return; }
        }
        if t >= 0.24 { self.set_st(fi, "jump"); let f = &mut self.fs[fi]; f.vx *= 0.45; f.air_used = false; f.air_n = 0; }
    }

    // ---------------------------------------------------------------- normals
    pub fn start_attack(&mut self, fi: usize, name: &'static str, chain: i32) {
        let Some(d) = atk(name) else { return };
        let chained = self.fs[fi].last_connect && self.fs[fi].combo > 0;
        let from = self.fs[fi].state;
        self.set_st(fi, name);
        let act = self.cb.next_act();
        let (f, o) = pair(&mut self.fs, fi);
        if !is_atk_state(from) { f.used = 0; }
        f.used |= move_bit(name);
        f.run = false; f.lunge = 0.0;
        // slide into range: a follow-up sticks to someone who is already being hit, an opener only covers the last few inches
        let gap = (o.x - f.x) * f.facing;
        if !d.aerial && f.on_ground && o.hp > 0.0 && gap > 0.0 {
            let short = gap - (d.bx[0] + d.bx[2] * 0.62 + 30.0) * f.sz;
            if short > 0.0 {
                if chained && is_victim(o.state) && short < 260.0 { f.lunge = (short / d.s).min(1500.0); }
                else if short < 70.0 && is_free(o.state) { f.lunge = (short / d.s).min(420.0); }
            }
        }
        // in the air a follow-up drifts to the target's height and side so the chain keeps meeting them
        if d.aerial && chained && !o.on_ground && !matches!(name, "dive" | "spike") && gap.abs() < 300.0 {
            f.vx = f.facing * clamp((gap - 75.0) / 0.14, -260.0, 620.0);
            f.vy += clamp((o.y + 10.0 - f.y) * 5.0, -260.0, 260.0);
        }
        f.atk = Some(AtkS { name, d, total: d.total(), hit: false, connected: false, ender: false, whoosh: false, charge: 0.0, mh: 1, mh_t: 0.0, id: act });
        f.chain = if name == "punch" { if chain > 0 { chain } else { 1 } } else { 0 };
        f.act_id = act; f.last_connect = false;
        if d.aerial { f.air_used = true; f.air_n += 1; }
        if name == "dive" { f.vy = 1250.0; f.vx = f.facing * 620.0; sfx("whiff"); }
    }

    fn do_attack(&mut self, fi: usize, dt: f32) {
        let Some(a) = self.fs[fi].atk.clone() else { self.to_idle(fi); return };
        let d = a.d; let t = self.fs[fi].state_t;
        {
            let f = &mut self.fs[fi];
            if !d.aerial && f.on_ground {
                let step = if t < d.s + d.a { d.step } else { d.step * 0.35 * (1.0 - (t - d.s - d.a) / d.r.max(0.05) * 1.6).max(0.0) }; // the step eases out instead of stopping dead
                f.vx = f.facing * if t < d.s { step.max(f.lunge) } else { step };
            }
            let at = f.atk.as_mut().unwrap();
            if !at.whoosh && t >= d.s {
                at.whoosh = true; sfx("whiff");
                if at.name == "moonsault" { f.vy = f.vy.min(-380.0); }
            }
            let at = f.atk.as_mut().unwrap();
            if d.multi > 0.0 && at.hit && at.connected && t < d.s + d.a && at.mh < d.hits { // multi-hit: re-arm the hitbox
                at.mh_t += dt;
                if at.mh_t >= d.multi { at.mh_t = 0.0; at.mh += 1; at.hit = false; }
            }
        }
        let st = self.fs[fi].state;
        let on = self.fs[fi].input_on;
        // J + K pressed together (within the first frames of the jab / kick) turns into a throw
        if (st == "punch" || st == "kick") && t < 0.09 && !a.connected && self.fs[fi].chain <= 1 && self.fs[fi].on_ground && on {
            let other = if st == "punch" { B::Kick } else { B::Punch };
            if self.peek(fi, other).is_some() {
                self.consume(fi, other);
                let back = self.cdown(fi, self.away_key(fi));
                self.start_throw(fi, back); return;
            }
        }
        let connected = self.fs[fi].atk.as_ref().map(|a| a.connected).unwrap_or(false);
        if connected && t >= d.s && on && self.try_cancel(fi) { return; }
        // button strings carry on after a miss too, once the swing is over
        if !connected && !d.aerial && t >= d.s + d.a && on && self.try_flow(fi) { return; }
        // the tail of the recovery can be left early by blocking, dashing or jumping (sooner if the attack landed)
        if on && !d.aerial && self.fs[fi].on_ground && t >= d.s + d.a + d.r * if connected { 0.4 } else { 0.62 } {
            let held_p = st == "punch" && self.cdown(fi, A::Punch);
            if self.cdown(fi, A::Block) || self.peek(fi, B::DashF).is_some() || self.peek(fi, B::DashB).is_some() || (self.peek(fi, B::Up).is_some() && !held_p) {
                self.fs[fi].chain = 0;
                self.to_idle(fi);
                return;
            }
        }
        // still holding the punch button when a lone jab ends -> wind up a HAYMAKER
        if st == "punch" && self.fs[fi].chain <= 1 && self.fs[fi].on_ground && on && t >= a.total - 0.02 && self.cdown(fi, A::Punch) {
            self.set_st(fi, "charge");
            let act = self.cb.next_act();
            let f = &mut self.fs[fi]; f.charge_t = 0.0; f.act_id = act;
            return;
        }
        if t >= a.total {
            if d.aerial && !self.fs[fi].on_ground { self.set_st(fi, "jump"); let f = &mut self.fs[fi]; f.air_used = f.air_n >= 2; return; }
            self.fs[fi].chain = 0;
            self.to_idle(fi);
        }
    }

    /// cancel windows: only after the attack connected (hit or block), from first active frame to the end
    fn try_cancel(&mut self, fi: usize) -> bool {
        let Some(a) = self.fs[fi].atk.clone() else { return false };
        let cl = a.d;
        if cl.can("super") && self.fs[fi].meter >= 100.0 && self.peek(fi, B::Super).is_some() {
            self.consume(fi, B::Super);
            if self.start_super(fi) { return true; }
        }
        if cl.can("special") {
            if let Some(b) = self.peek(fi, B::Special) {
                let i = if b.dn { 1 } else { 0 };
                if self.can_special(fi, i) { self.consume(fi, B::Special); if self.start_special(fi, i, b.blk) { return true; } }
            }
        }
        // ---- in the air: chain J > J > K > K/spike, or jump-cancel (up) once per jump to restart the chain
        if a.d.aerial && !self.fs[fi].on_ground {
            if !self.fs[fi].dj && self.peek(fi, B::Up).is_some() {
                self.consume(fi, B::Up);
                self.set_st(fi, "jump");
                let (jid, act) = (self.cb.next_jmp(), self.cb.next_act());
                let f = &mut self.fs[fi];
                f.dj = true; f.air_used = false; f.air_n = 0; f.used = 0;
                f.vy = JUMP_V * 0.8; f.vx = f.facing * 160.0;
                f.jump_tag = Some("airjump"); f.jump_id = jid; f.act_id = act; f.ghost_t = 0.2;
                let (x, y) = (f.x, f.y);
                self.cb.ring(x, y + 4.0, "#bfe6ff", 90.0); self.afterimage(fi, 3); sfx("jump");
                return true;
            }
            if let Some(b) = self.peek(fi, B::Punch) {
                let m = if b.dn || self.cdown(fi, A::Down) { "spike" } else { "airp2" };
                if cl.can(m) && self.fresh(fi, m) { self.consume(fi, B::Punch); self.start_attack(fi, m, 0); return true; }
            }
            if let Some(b) = self.peek(fi, B::Kick) {
                let m = if b.bk || self.cdown(fi, self.away_key(fi)) { "moonsault" } else if a.name == "air" || !self.fresh(fi, "air") { "airspin" } else { "air" };
                if (cl.can(m) || (m == "airspin" && a.name == "airp2")) && self.fresh(fi, m) { self.consume(fi, B::Kick); self.start_attack(fi, m, 0); return true; }
            }
            return false;
        }
        // ---- launcher / string ender + up: SUPER JUMP after them for an air combo
        if (a.d.launch != 0.0 || a.ender) && self.fs[fi].on_ground && self.fs[1 - fi].state == "launched"
            && (self.peek(fi, B::Up).is_some() || self.cdown(fi, A::Up)) && self.fs[fi].state_t >= a.d.s + a.d.a * 0.5 {
            self.consume(fi, B::Up); self.super_jump(fi); return true;
        }
        // ---- the string itself, or a dash cancel: double-tap forward on hit (15 meter) to close in and keep going
        if a.d.multi > 0.0 && (a.mh < a.d.hits || !a.hit) && self.fs[fi].state_t < a.d.s + a.d.a { return false; } // let a flurry finish its hits
        let mut next = None;
        if let Some(b) = self.peek(fi, B::Punch) { next = self.string_next(fi, a.name, a.ender, true, b).filter(|m| cl.can(m)).map(|m| (m, B::Punch)); }
        if next.is_none() { if let Some(b) = self.peek(fi, B::Kick) { next = self.string_next(fi, a.name, a.ender, false, b).filter(|m| cl.can(m)).map(|m| (m, B::Kick)); } }
        if let Some((m, b)) = next { self.consume(fi, B::DashF); self.go_string(fi, a.name, m, b); return true; } // →J →J is a string, not a dash
        if self.fs[fi].on_ground && self.peek(fi, B::DashF).is_some() && self.dash_cancel(fi, DASH_CANCEL) { return true; }
        false
    }

    /// Each move can appear once in a string, so strings branch and build instead of looping.
    fn fresh(&self, fi: usize, m: &str) -> bool { self.fs[fi].used & move_bit(m) == 0 }

    /// The move a button press continues the current string with (None = that button goes nowhere from here).
    fn string_next(&self, fi: usize, from: &'static str, ender: bool, punch: bool, b: BufE) -> Option<&'static str> {
        if ender { return if b.dn && punch { Some("heavy").filter(|m| self.fresh(fi, m)) } else { None }; }
        let chain = self.fs[fi].chain;
        let base = self.normal_for(fi, punch, Some(b));
        if b.dn { // down keeps its own meaning everywhere: launcher and sweep
            let m = if base == "sweep" && from == "sweep" { "lowrise" } else { base };
            return Some(m).filter(|m| self.fresh(fi, m));
        }
        let m = match (from, punch) {
            ("punch", true) if base == "punch" => { return Some(if chain < 3 { "punch" } else { "flurry" }); } // J J J, 4th jab: FLURRY
            ("flurry", true) => "cannon",                      // ... and once more: DOUBLE PALM into the wall
            ("fpunch", true) => if b.bk { "punch" } else { "fpunch2" }, // rush string, forward held or not
            ("fpunch2", true) => "backfist",
            ("fpunch2", false) => if b.bk { "roundhouse" } else { "rushfin" },
            ("kick", true) if base == "punch" => "elbow",      // K J elbow, K again: rising knee
            ("elbow", false) => if base == "roundhouse" { "roundhouse" } else { "knee" },
            ("elbow", true) => "heavy",
            ("kick", false) => if base == "axe" { "axe" } else { "roundhouse" }, // K K spinning roundhouse
            ("roundhouse", false) => "tornado",                // K K K tornado
            _ => base,
        };
        if self.fresh(fi, m) { return Some(m); }
        // already used: fall through to the next step up so the button still does something
        let up: &[&'static str] = if punch { &["fpunch", "fpunch2", "heavy"] } else { &["roundhouse", "axe"] };
        up.iter().copied().find(|m| *m != from && self.fresh(fi, m))
    }
    fn go_string(&mut self, fi: usize, from: &'static str, m: &'static str, b: B) {
        self.consume(fi, b);
        let chain = self.fs[fi].chain;
        let ender = m == "kick" && from == "punch" && chain >= 2; // punch, punch, kick string ender
        self.start_attack(fi, m, if m == "punch" && from == "punch" { chain + 1 } else { 0 });
        if let Some(at) = self.fs[fi].atk.as_mut() { at.ender = ender; }
    }
    /// A string that missed: only its own next button works, and only once the swing has passed.
    fn try_flow(&mut self, fi: usize) -> bool {
        let Some(a) = self.fs[fi].atk.clone() else { return false };
        for (b, punch) in [(B::Punch, true), (B::Kick, false)] {
            let Some(e) = self.peek(fi, b) else { continue };
            let Some(m) = self.string_next(fi, a.name, a.ender, punch, e) else { continue };
            if flows_on_whiff(a.name, m) { self.go_string(fi, a.name, m, b); return true; }
        }
        false
    }
    fn dash_cancel(&mut self, fi: usize, cost: f32) -> bool {
        let f = &mut self.fs[fi];
        if f.meter < cost || f.dcs >= DASH_CANCELS { return false; }
        f.meter -= cost; f.dcs += 1; f.used = 0;
        let (x, y) = (f.x, f.y);
        self.consume(fi, B::DashF);
        self.cb.pop(x, y - 270.0, "DASH CANCEL", "#7fe9ff"); self.afterimage(fi, 4);
        self.start_dash(fi, false);
        true
    }

    /// HAYMAKER wind-up: release punch to throw it. Damage scales with charge; a full charge breaks guard.
    fn do_charge(&mut self, fi: usize, dt: f32) {
        self.fs[fi].vx = 0.0;
        if !self.fs[fi].input_on { self.to_idle(fi); return; }
        let was = self.fs[fi].charge_t;
        self.fs[fi].charge_t = (self.fs[fi].charge_t + dt).min(CHARGE_MAX);
        if was < CHARGE_MAX && self.fs[fi].charge_t >= CHARGE_MAX {
            let f = &self.fs[fi];
            let (x, y) = (f.x + f.facing * 40.0, f.y);
            self.cb.pop(x, y - 270.0, "MAX!", "#ff5a5a"); sfx("special"); shake!(self, 3.0);
        }
        if self.cdown(fi, A::Punch) && self.fs[fi].state_t < 2.2 { return; } // keep winding (auto-release after 2.2s)
        if self.fs[fi].charge_t < CHARGE_MIN { self.to_idle(fi); return; }
        let c = clamp((self.fs[fi].charge_t - CHARGE_MIN) / (CHARGE_MAX - CHARGE_MIN), 0.0, 1.0);
        self.start_attack(fi, "haymaker", 0);
        if let Some(a) = self.fs[fi].atk.as_mut() { a.charge = c; }
        let f = &self.fs[fi];
        let (x, y) = (f.x + f.facing * 30.0, f.y);
        self.cb.burst(x, y - 285.0, if c >= 1.0 { "HAYMAKER!!" } else { "HAYMAKER" }, if c >= 1.0 { "#ff5a5a" } else { "#ffb347" }, 0.8 + 0.3 * c, 0.7);
    }

    pub fn get_hit(&self, fi: usize) -> Option<MeleeHit> {
        let f = &self.fs[fi];
        if is_atk_state(f.state) {
            if let Some(a) = &f.atk {
                if !a.hit {
                    let d = a.d; let t = f.state_t;
                    if t >= d.s && t < d.s + d.a { return Some(MeleeHit { bx: f.rect_from(d.bx), params: f.atk_params()?, atk: true, rid: a.id }); }
                }
            }
        } else if f.state == "special" {
            if let Some(s) = &f.sp {
                if let (Some(bd), Some(p), false) = (s.box_def, s.params, s.hit) { return Some(MeleeHit { bx: f.rect_from(bd), params: p, atk: false, rid: s.id }); }
            }
        }
        None
    }

    fn auto_face(&mut self, fi: usize) {
        let ox = self.fs[1 - fi].x;
        let f = &mut self.fs[fi];
        if !f.on_ground || !is_face(f.state) { return; }
        let d = ox - f.x;
        if d.abs() > 3.0 { f.facing = if d > 0.0 { 1.0 } else { -1.0 }; }
    }

    // ---------------------------------------------------------------- defence queries
    fn is_crouch_block(&self, fi: usize) -> bool {
        let f = &self.fs[fi];
        if f.input_on && f.ctrl != Ctrl::None { return self.cdown(fi, A::Down); }
        f.state == "crouchBlock" || f.low_block
    }
    fn can_block(&self, fi: usize, lvl: &str) -> bool {
        let f = &self.fs[fi];
        if lvl == "unblockable" || !f.on_ground || f.stun_t > 0.0 || f.hp <= 0.0 { return false; }
        if cmods(f).no_block { return false; } // bath salts
        let blk = if f.state == "block" || f.state == "crouchBlock" || f.state == "blockstun" { true }
            // hold L/Shift to block, or simply hold away from the opponent
            else { is_free(f.state) && f.input_on && (self.cdown(fi, A::Block) || self.cdown(fi, self.away_key(fi))) };
        if !blk { return false; }
        let crouch = self.is_crouch_block(fi);
        if lvl == "low" && !crouch { return false; }
        if lvl == "overhead" && crouch { return false; }
        true
    }
    /// parry window: the player tapped block within PARRY_WIN of the hit; skilled AI sometimes parries a blocked hit
    fn can_parry(&self, fi: usize, lvl: &str) -> bool {
        let f = &self.fs[fi];
        if !f.on_ground || f.stun_t > 0.0 || f.hp <= 0.0 || f.held_by { return false; }
        if !(is_free(f.state) || f.state == "blockstun") { return false; }
        if f.ctrl == Ctrl::Ai {
            let k = f.ai.as_ref().map(|a| a.k).unwrap_or(0.0);
            return k > 0.3 && self.can_block(fi, lvl) && rnd() < 0.16 * k;
        }
        self.t - f.block_tap_t <= PARRY_WIN * cmods(f).parry && self.t >= f.parry_lock
    }

    fn try_stash(&mut self, fi: usize) -> bool {
        if !self.fs[fi].on_ground { return false; }
        let prev = self.fs[fi].stash_item;
        if let Some(n) = self.stash_nearest(fi) { self.fs[fi].stash_item = Some(n.id); }
        if !self.stash_try_use(fi) { self.fs[fi].stash_item = prev; return false; }
        self.set_st(fi, "stash");
        let f = &mut self.fs[fi];
        f.vx = 0.0; f.trick = None;
        f.use_t = stash::use_time(f.stash_item.unwrap_or("joint"));
        true
    }

    // ---------------------------------------------------------------- vape tricks (nic vape juice)
    // E with no pickup in reach: neutral = O-RINGS, toward = GHOST (snaps back), down = TORNADO (launcher),
    // away = FRENCH INHALE (pulls the cloud back in for meter). Different tricks back-to-back chain into a combo.
    fn try_vape_trick(&mut self, fi: usize, b: BufE) -> bool {
        if !self.fs[fi].on_ground || self.fs[fi].vape_juice <= 0 { return false; }
        let id: &'static str = if b.dn { "tornado" } else if b.fw { "ghost" } else if b.bk { "french" } else { "rings" };
        let (name, time) = match id { "ghost" => ("GHOST", 0.5), "tornado" => ("TORNADO", 0.55), "french" => ("FRENCH INHALE", 0.6), _ => ("O-RINGS", 0.45) };
        let now = self.cb.time;
        self.set_st(fi, "stash");
        let floor = self.floor_y;
        let (mult, x, y, facing, chain) = {
            let f = &mut self.fs[fi];
            let chained = f.last_trick.map(|l| l != id).unwrap_or(false) && now - f.last_trick_t < TRICK_WINDOW;
            f.trick_chain = if chained { f.trick_chain.max(1) + 1 } else { 1 };
            f.last_trick = Some(id); f.last_trick_t = now;
            f.vape_juice -= 1;
            f.stash_item = Some("vape"); f.trick = Some(id); f.use_t = time;
            f.vx = 0.0;
            (1.0 + 0.25 * (f.trick_chain - 1) as f32, f.x, f.y, f.facing, f.trick_chain)
        };
        let col = "#ff2bd6";
        let (mx, my) = (x + facing * 40.0, y - 190.0);
        let push = |g: &mut Game, mut p: Proj| { g.cb.pid += 1; p.id = g.cb.pid; g.cb.projs.push(p); };
        let base = |x: f32, y: f32| { let mut p = Proj::new("vape", fi, x, y, col); p.life = 2.4; p.dir = facing; p };
        match id {
            "rings" => for i in 0..3 {
                let mut p = base(mx - facing * i as f32 * 50.0, my);
                p.trick = "ring"; p.vx = facing * (430.0 + i as f32 * 40.0); p.w = 54.0; p.h = 54.0;
                p.dmg = (22.0 * mult).round(); p.delay = i as f32 * 0.12; p.life = 2.6;
                push(self, p);
            },
            "ghost" => {
                let mut p = base(mx, my);
                p.trick = "ghost"; p.vx = facing * 980.0; p.ax = -facing * 2300.0; p.w = 64.0; p.h = 56.0; p.dmg = (46.0 * mult).round();
                p.life = 1.1; p.back = true;
                push(self, p);
            }
            "tornado" => {
                let mut p = base(x + facing * 70.0, floor - 90.0);
                p.trick = "tornado"; p.vx = facing * 300.0; p.w = 70.0; p.h = 180.0; p.dmg = (54.0 * mult).round(); p.life = 1.6;
                p.hit = Some(HitOv { knock: -640.0, lvl: "low", hs: 0.5, kb: 120.0 });
                push(self, p);
            }
            _ => {
                add_meter(&mut self.fs[fi], (18.0 * mult).round());
                self.cb.pop(x, y - 300.0, "+METER", col);
            }
        }
        let label = if chain > 1 { format!("{name}  x{chain}") } else { name.to_string() };
        self.cb.pop(x, y - 270.0, &label, col);
        if chain >= 3 { // CLOUD CHASER: three different tricks in a row refunds juice and fills meter
            self.fs[fi].vape_juice += 1; add_meter(&mut self.fs[fi], 20.0);
            self.announce("CLOUD CHASER!", &format!("VAPE COMBO x{chain}"), 1.1);
        }
        sfx("special");
        true
    }

    // ================================================================ specials (generic, data-driven)
    fn has_own(&self, fi: usize, kind: &str) -> bool { self.cb.projs.iter().any(|p| !p.dead && p.owner == fi && p.kind == kind) }
    pub fn can_special(&self, fi: usize, i: usize) -> bool {
        let f = &self.fs[fi];
        let Some(d) = f.specials.get(i) else { return false };
        match d.kind {
            "projectile" => f.cd_proj <= 0.0 && !self.has_own(fi, "proj"),
            "summon" => f.cd_sum <= 0.0 && !self.has_own(fi, "summon"),
            "shield" => f.cd_shield <= 0.0 && f.shield_t <= 0.0,
            _ => true,
        }
    }
    /// ex = hold block while pressing special: costs 34 meter for a stronger, armoured version
    fn start_special(&mut self, fi: usize, i: usize, ex: bool) -> bool {
        if !self.fs[fi].on_ground || !self.can_special(fi, i) { return false; }
        let base = self.fs[fi].specials[i].clone();
        let ex = ex && self.fs[fi].meter >= EX_COST;
        let mut d = base.clone();
        if ex { d.dmg = (base.dmg * 1.4).round(); d.speed = base.speed * 1.25; self.fs[fi].meter -= EX_COST; }
        self.set_st(fi, "special");
        let act = self.cb.next_act();
        let boss = self.fs[fi].boss;
        let f = &mut self.fs[fi];
        f.sp = Some(SpS { d: d.clone(), kind: d.kind, t: 0.0, hit: false, fired: false, box_def: None, params: None, ex,
            armor: ex || (boss && matches!(d.kind, "dash" | "slam" | "uppercut")), stop_t: None, blocked: false, dashing: false, jumped: false,
            landed: false, land_t: 0.0, diving: false, moved: false, beam_on: false, tick: -1, grabbed: false, g_t: 0.0, thrown: false, id: act });
        f.act_id = act; f.last_connect = false;
        f.sp_pose = "special"; f.sp_pose_t = 0.0;
        if d.kind == "shield" { f.shield_t = if ex { 2.2 } else { 1.2 }; f.cd_shield = 3.2; f.shield_color = d.color; f.shield_label = d.label.clone(); }
        if d.kind == "uppercut" { f.invul_t = f.invul_t.max(if ex { 0.3 } else { 0.16 }); }
        let title = if !d.name.is_empty() && d.name.chars().count() <= 18 { d.name.to_uppercase() } else { d.label.clone() };
        let (x, y) = (f.x + f.facing * 20.0, f.y);
        self.cb.burst(x, y - 275.0, &format!("{}{}", if ex { "EX " } else { "" }, title), if ex { "#ffd34d" } else { d.color }, if ex { 1.05 } else { 0.9 }, 1.0);
        sfx(if ex { "super" } else { "special" });
        true
    }
    fn do_special(&mut self, fi: usize, dt: f32) {
        let Some(mut s) = self.fs[fi].sp.take() else { self.to_idle(fi); return };
        s.t = self.fs[fi].state_t;
        if s.t > 3.0 { self.end_special(fi); return; } // safety valve
        let end = match s.kind {
            "dash" => self.sp_dash(fi, &mut s),
            "uppercut" => self.sp_uppercut(fi, &mut s),
            "slam" => self.sp_slam(fi, &mut s),
            "teleport" => self.sp_teleport(fi, &mut s),
            "beam" => self.sp_beam(fi, &mut s),
            "shield" => { let f = &mut self.fs[fi]; f.vx = 0.0; f.sp_pose = "guardup"; f.sp_pose_t = clamp(s.t / 0.3, 0.0, 1.0); s.t >= 0.3 }
            "grab" => self.sp_grab(fi, &mut s),
            "summon" => {
                { let f = &mut self.fs[fi]; f.vx = 0.0; f.sp_pose = "summon"; f.sp_pose_t = clamp(s.t / 0.55, 0.0, 1.0); }
                if !s.fired && s.t >= 0.3 { s.fired = true; self.spawn_summon(fi, &s.d); self.fs[fi].cd_sum = 1.5; }
                s.t >= 0.6
            }
            _ => { // projectile
                { let f = &mut self.fs[fi]; f.vx = 0.0; f.sp_pose = "throwout"; f.sp_pose_t = if s.t < 0.2 { s.t / 0.2 * 0.48 } else { 0.48 + (s.t - 0.2) / 0.28 * 0.52 }; }
                if !s.fired && s.t >= 0.2 { s.fired = true; self.spawn_proj(fi, &s.d); self.fs[fi].cd_proj = 1.2; }
                s.t >= 0.48
            }
        };
        let _ = dt;
        // a special that lands (or a projectile that is away) can go straight into the super, or be dash-cancelled for 25 meter
        let busy = s.grabbed && !s.thrown;
        if self.fs[fi].state == "special" && self.fs[fi].on_ground && self.fs[fi].input_on && !busy && !s.blocked && (s.hit || s.fired) {
            if self.fs[fi].meter >= 100.0 && self.peek(fi, B::Super).is_some() {
                self.consume(fi, B::Super); self.fs[fi].alpha = 1.0;
                if self.start_super(fi) {
                    let (x, y) = (self.fs[fi].x, self.fs[fi].y);
                    self.cb.pop(x, y - 250.0, "SUPER CANCEL", "#ffd34d");
                    return;
                }
            }
            if s.hit && self.peek(fi, B::DashF).is_some() && self.dash_cancel(fi, DASH_CANCEL + 10.0) { return; }
        }
        if end || self.fs[fi].state != "special" { if self.fs[fi].state == "special" { self.end_special(fi); } return; }
        self.fs[fi].sp = Some(s);
    }
    fn end_special(&mut self, fi: usize) { self.fs[fi].sp = None; self.fs[fi].alpha = 1.0; self.to_idle(fi); }

    fn sp_dash(&mut self, fi: usize, s: &mut SpS) -> bool {
        let t = s.t;
        let f = &mut self.fs[fi];
        if t < 0.12 { f.vx = 0.0; f.sp_pose = "rushdown"; f.sp_pose_t = (t / 0.12) * 0.12; return false; }
        if s.stop_t.is_none() && t < 0.4 {
            f.vx = f.facing * 1450.0; f.sp_pose = "rushdown"; f.sp_pose_t = 0.36 + (t - 0.12) * 0.6; s.dashing = true;
            s.box_def = Some([0.0, -205.0, 115.0, 150.0]);
            s.params = Some(HitP { dmg: s.d.dmg, lvl: "mid", hs: 0.45, bs: 0.22, kb: 380.0, str_: 0.8, color: Some(s.d.color), ..Default::default() });
            return false;
        }
        s.dashing = false; s.box_def = None; f.vx = 0.0;
        let stop = *s.stop_t.get_or_insert(0.4);
        f.sp_pose = "rushdown"; f.sp_pose_t = clamp(0.6 + (t - stop) * 1.4, 0.0, 1.0);
        t >= stop + if s.blocked { 0.42 } else if s.hit { 0.22 } else { 0.3 }
    }
    fn sp_uppercut(&mut self, fi: usize, s: &mut SpS) -> bool {
        let t = s.t; let floor = self.floor_y;
        let f = &mut self.fs[fi];
        f.sp_pose = "rocketup";
        if !s.jumped {
            f.vx = 0.0; f.sp_pose_t = 0.04;
            if t >= 0.05 { s.jumped = true; f.on_ground = false; f.y = floor - 1.0; f.vy = -1150.0; f.vx = f.facing * 140.0; sfx("whiff"); }
            return false;
        }
        if s.landed { s.box_def = None; f.sp_pose = "land"; f.sp_pose_t = clamp((s.t - s.land_t) / 0.22, 0.0, 1.0); return s.t - s.land_t >= 0.22; }
        f.sp_pose_t = clamp(0.3 + (t - 0.05) * 1.1, 0.0, 0.8);
        s.box_def = if !s.hit && f.vy < 100.0 { Some([0.0, -270.0, 95.0, 240.0]) } else { None };
        s.params = Some(HitP { dmg: s.d.dmg, lvl: "mid", hs: 0.5, bs: 0.24, kb: 140.0, launch: -1100.0, str_: 0.9, color: Some(s.d.color), ..Default::default() });
        false
    }
    fn sp_slam(&mut self, fi: usize, s: &mut SpS) -> bool {
        let t = s.t; let floor = self.floor_y;
        let f = &mut self.fs[fi];
        if !s.jumped {
            f.vx = 0.0; f.sp_pose = "leap"; f.sp_pose_t = 0.05;
            if t >= 0.1 { s.jumped = true; f.on_ground = false; f.y = floor - 1.0; f.vy = -900.0; f.vx = f.facing * 300.0; sfx("jump"); }
            return false;
        }
        if s.landed { s.box_def = None; f.sp_pose = "meteorland"; f.sp_pose_t = clamp((t - s.land_t) / 0.3, 0.0, 1.0); return t - s.land_t >= 0.3; }
        if !s.diving {
            f.sp_pose = "leap"; f.sp_pose_t = clamp(0.3 + (t - 0.1) * 2.0, 0.0, 1.0);
            if f.vy >= -50.0 || t > 0.5 { s.diving = true; f.vy = 1900.0; f.vx = f.facing * 120.0; }
            return false;
        }
        f.sp_pose = "meteor"; f.sp_pose_t = clamp((t - 0.35) * 5.0, 0.0, 1.0);
        s.box_def = if s.hit { None } else { Some([-30.0, -120.0, 130.0, 120.0]) };
        s.params = Some(HitP { dmg: (s.d.dmg * 0.7).round(), lvl: "overhead", hs: 0.4, bs: 0.2, kb: 200.0, knock: -380.0, str_: 0.8, color: Some(s.d.color), ..Default::default() });
        false
    }
    fn sp_teleport(&mut self, fi: usize, s: &mut SpS) -> bool {
        let t = s.t; let (floor, aw) = (self.floor_y, self.arena_w);
        self.fs[fi].vx = 0.0;
        if t < 0.2 {
            let f = &mut self.fs[fi];
            f.alpha = 1.0 - t / 0.2; f.invul_t = f.invul_t.max(0.05); f.sp_pose = "roll"; f.sp_pose_t = (t / 0.2) * 0.5; return false;
        }
        if !s.moved {
            s.moved = true;
            let (x, y) = (self.fs[fi].x, self.fs[fi].y);
            self.stash.puff(x, y - 110.0, 8, s.d.color);
            let ox = self.fs[1 - fi].x;
            let f = &mut self.fs[fi];
            let side = if ox >= f.x { 1.0 } else { -1.0 };
            let mut nx = clamp(ox + side * 95.0, EDGE, aw - EDGE);
            if (nx - ox).abs() < 60.0 { nx = clamp(ox - side * 95.0, EDGE, aw - EDGE); } // wall: appear in front
            f.x = nx; f.facing = if ox >= f.x { 1.0 } else { -1.0 };
            f.y = floor; f.vy = 0.0; f.on_ground = true;
            let x = f.x;
            self.stash.puff(x, floor - 110.0, 8, s.d.color); sfx("whiff");
        }
        let f = &mut self.fs[fi];
        if t < 0.28 { f.alpha = (t - 0.2) / 0.08; f.invul_t = f.invul_t.max(0.02); f.sp_pose = "backfist"; f.sp_pose_t = 0.15 + (t - 0.2) / 0.08 * 0.17; return false; }
        f.alpha = 1.0; f.sp_pose = "backfist"; f.sp_pose_t = if t < 0.38 { 0.33 + (t - 0.28) * 2.7 } else { 0.6 + (t - 0.38) / 0.3 * 0.4 };
        s.box_def = if !s.hit && t < 0.38 { Some([10.0, -190.0, 115.0, 120.0]) } else { None };
        s.params = Some(HitP { dmg: s.d.dmg, lvl: "mid", hs: 0.45, bs: 0.2, kb: 300.0, str_: 0.75, color: Some(s.d.color), ..Default::default() });
        t >= 0.68
    }
    fn sp_beam(&mut self, fi: usize, s: &mut SpS) -> bool {
        let t = s.t;
        let f = &mut self.fs[fi];
        f.vx = 0.0; f.sp_pose = "beam";
        if t < 0.25 { f.sp_pose_t = (t / 0.25) * 0.5; return false; }
        if t < 0.85 {
            f.sp_pose_t = 0.58 + (t - 0.25) / 0.6 * 0.27; s.beam_on = true;
            let tick = ((t - 0.25) / 0.12).floor() as i32;
            if tick != s.tick { s.tick = tick; s.hit = false; }
            s.box_def = if s.hit { None } else { Some([55.0, -190.0, 450.0, 50.0]) };
            s.params = Some(HitP { dmg: (s.d.dmg / 5.0).round().max(6.0), lvl: "mid", hs: 0.22, bs: 0.14, kb: 70.0, str_: 0.35, color: Some(s.d.color), ..Default::default() });
            return false;
        }
        s.beam_on = false; s.box_def = None; f.sp_pose_t = 0.85 + (t - 0.85) * 0.5;
        t >= 1.15
    }
    fn can_grab(&self, fi: usize) -> bool {
        let (f, o) = (&self.fs[fi], &self.fs[1 - fi]);
        self.fight_phase == "fight" && o.hp > 0.0 && o.on_ground && o.invul_t <= 0.0 && !o.held_by && !is_nohit(o.state)
            && o.state != "launched" && (o.x - f.x).abs() < 135.0 && (o.x - f.x) * f.facing > -10.0
    }
    fn sp_grab(&mut self, fi: usize, s: &mut SpS) -> bool {
        let t = s.t; let oi = 1 - fi; let (floor, aw) = (self.floor_y, self.arena_w);
        if !s.grabbed {
            { let f = &mut self.fs[fi]; f.vx = 0.0; f.sp_pose = "reach"; f.sp_pose_t = if t < 0.22 { t / 0.22 * 0.6 } else { 0.6 + (t - 0.22) }; }
            if (0.1..0.22).contains(&t) && self.can_grab(fi) {
                s.grabbed = true; s.g_t = t; s.hit = true; self.fs[fi].last_connect = true;
                self.set_st(oi, "hit");
                let facing = self.fs[fi].facing;
                let o = &mut self.fs[oi];
                o.hitstun = 9.0; o.held_by = true; o.vx = 0.0; o.vy = 0.0; o.kbx = 0.0; ai_hit(o);
                let (x, y) = (o.x - facing * 20.0, o.y);
                self.cb.spark(x, y - 150.0, false, s.d.color, false); sfx("hit");
            }
            return !s.grabbed && t >= 0.62;
        }
        let gt = t - s.g_t;
        if self.fs[oi].held_by {
            let (f, o) = pair(&mut self.fs, fi);
            o.x = clamp(f.x + f.facing * 70.0, EDGE, aw - EDGE); o.y = floor; o.on_ground = true; o.facing = -f.facing;
        }
        {
            let f = &mut self.fs[fi];
            if gt < 0.4 { f.sp_pose = "lift"; f.sp_pose_t = clamp(gt / 0.38, 0.0, 1.0); }
            else { f.sp_pose = "toss"; f.sp_pose_t = clamp((gt - 0.4) / 0.32, 0.0, 1.0); }
        }
        if !s.thrown && gt >= 0.4 {
            s.thrown = true;
            if self.fs[oi].held_by {
                self.fs[oi].held_by = false;
                let (ox, oy, dir) = (self.fs[oi].x, self.fs[oi].y, self.fs[fi].facing);
                let r = self.apply_hit(fi, oi, HitP { dmg: s.d.dmg, lvl: "unblockable", hs: 0.5, bs: 0.2, kb: 430.0, knock: -640.0, str_: 0.95,
                    unarmorable: true, color: Some(s.d.color), ..Default::default() }, (Some(ox), Some(oy - 130.0), Some(dir)));
                let o = &mut self.fs[oi];
                if r == HitR::Miss && o.state == "hit" { o.hitstun = o.hitstun.min(o.state_t + 0.15); }
            }
        }
        s.thrown && gt >= 0.72
    }
    fn sp_land(&mut self, fi: usize) {
        let Some(mut s) = self.fs[fi].sp.take() else { return };
        s.landed = true; s.land_t = s.t; self.fs[fi].vx = 0.0; s.box_def = None;
        if s.kind == "uppercut" { sfx("land"); }
        else {
            let floor = self.floor_y; let oi = 1 - fi;
            let x = self.fs[fi].x;
            self.cb.ring(x, floor + 2.0, s.d.color, 250.0); self.cb.dust(x, floor, 10); shake!(self, 10.0); sfx("heavy");
            let o = &self.fs[oi];
            if !s.hit && o.on_ground && (o.x - x).abs() < 250.0 {
                let (ox, dir) = (o.x, if o.x >= x { 1.0 } else { -1.0 });
                let r = self.apply_hit(fi, oi, HitP { dmg: s.d.dmg, lvl: "mid", hs: 0.45, bs: 0.22, kb: 260.0, knock: -420.0, str_: 0.85, color: Some(s.d.color), ..Default::default() },
                    (Some(ox), Some(floor - 40.0), Some(dir)));
                if r != HitR::Miss { s.hit = true; self.fs[fi].last_connect = true; }
            }
        }
        if self.fs[fi].state == "special" { self.fs[fi].sp = Some(s); }
    }

    // ================================================================ super: "Contact High"
    pub fn start_super(&mut self, fi: usize) -> bool {
        if self.fs[fi].meter < 100.0 || self.fs[fi].hp <= 0.0 { return false; }
        if let Some(o) = self.cb.super_owner { if o != fi && self.fs[o].state == "super" { return false; } }
        self.fs[fi].meter = (self.fs[fi].meter - 100.0).max(0.0);
        self.set_st(fi, "super");
        let act = self.cb.next_act();
        let f = &mut self.fs[fi];
        f.sup = Some(SupS { phase: "freeze", t: 0.0, idx: 0, total: 0.0, victim: false });
        f.act_id = act; f.last_connect = false; f.invul_t = f.invul_t.max(1.0);
        f.sup_pose = "super"; f.sup_pose_t = 0.0;
        let (x, y, name, color) = (f.x, f.y, f.super_def.name.to_uppercase(), f.super_def.color);
        self.cb.super_owner = Some(fi); self.cb.freeze_t = 0.55; self.cb.dim_target = 1.0;
        self.cam.zoom_target = 1.25;
        self.cb.burst(x, y - 310.0, &name, color, 1.15, 1.5);
        self.cb.cutin = Some(Cutin { f: fi, t: 0.0, name, color });
        sfx("super"); shake!(self, 6.0);
        true
    }

    fn do_super(&mut self, fi: usize, dt: f32) {
        let Some(mut s) = self.fs[fi].sup.take() else { self.to_idle(fi); return };
        let oi = 1 - fi; let (floor, aw) = (self.floor_y, self.arena_w);
        s.t += dt;
        self.fs[fi].invul_t = self.fs[fi].invul_t.max(0.1);
        if s.phase == "freeze" { s.phase = "dash"; s.t = 0.0; }
        if s.phase == "dash" {
            { let f = &mut self.fs[fi]; f.sup_pose = "superdash"; f.sup_pose_t = clamp(s.t * 2.4, 0.0, 1.0); f.vx = f.facing * 1500.0; }
            let reach = self.fight_phase == "fight" && can_be_hit(&self.fs[oi], None)
                && overlap(self.fs[fi].rect_from([0.0, -215.0, 115.0, 200.0]), self.fs[oi].hurtbox());
            if reach {
                self.fs[fi].vx = 0.0;
                let total = 0.3 * self.fs[oi].max_hp;
                let color = self.fs[fi].super_def.color;
                if self.can_block(oi, "mid") {
                    let (ox, oy, dir) = (self.fs[oi].x, self.fs[oi].y, self.fs[fi].facing);
                    self.fs[fi].sup = Some(s.clone());
                    self.apply_hit(fi, oi, HitP { fixed: Some(total), lvl: "mid", bs: 0.3, kb: 300.0, str_: 0.6, no_meter: true, color: Some(color), ..Default::default() },
                        (Some(ox - dir * 30.0), Some(oy - 150.0), Some(dir)));
                    self.fs[fi].sup = None;
                    let (ox, oy) = (self.fs[oi].x, self.fs[oi].y);
                    self.cb.pop(ox, oy - 260.0, "BLOCKED", "#bfe6ff");
                    s.phase = "whiff"; s.t = 0.0; self.end_super_fx();
                } else {
                    s.phase = "hits"; s.t = 0.0; s.victim = true; s.total = total; s.idx = 0;
                    self.set_st(oi, "hit");
                    let o = &mut self.fs[oi];
                    o.hitstun = 9.0; o.held_by = true; o.vx = 0.0; o.vy = 0.0; o.kbx = 0.0; ai_hit(o);
                    self.fs[fi].last_connect = true;
                }
            } else if s.t >= 0.42 {
                s.phase = "whiff"; s.t = 0.0; self.fs[fi].vx = 0.0; self.end_super_fx();
                let (x, y) = (self.fs[fi].x, self.fs[fi].y);
                self.cb.pop(x, y - 260.0, "WHIFF", "#cccccc"); sfx("whiff");
            }
            if self.fs[fi].state == "super" { self.fs[fi].sup = Some(s); }
            return;
        }
        self.fs[fi].vx = 0.0;
        if s.phase == "hits" {
            if !s.victim || !self.fs[oi].held_by { s.phase = "end"; s.t = 0.0; self.end_super_fx(); self.fs[fi].sup = Some(s); return; }
            {
                let (f, v) = pair(&mut self.fs, fi);
                v.x = clamp(f.x + f.facing * 95.0, EDGE, aw - EDGE); v.y = floor; v.on_ground = true; v.facing = -f.facing;
            }
            let times = [0.18, 0.6, 1.02];
            if s.idx < 3 && s.t >= times[s.idx] { self.super_hit(fi, &mut s); }
            if self.fs[fi].state != "super" { return; }
            let k = s.idx.max(1) - 1;
            let f = &mut self.fs[fi];
            f.sup_pose = ["haymaker", "tornado", "heavy"][k.min(2)];
            f.sup_pose_t = clamp((s.t - (times[k.min(2)] - 0.1)) / 0.35, 0.0, 1.0);
            if s.phase == "hits" && s.idx >= 3 && s.t >= times[2] + 0.4 { s.phase = "end"; s.t = 0.0; self.end_super_fx(); }
            self.fs[fi].sup = Some(s);
            return;
        }
        if s.phase == "whiff" {
            let f = &mut self.fs[fi];
            f.sup_pose = "haymaker"; f.sup_pose_t = clamp(0.58 + s.t * 0.8, 0.0, 1.0);
            if s.t >= 0.55 { self.to_idle(fi); return; }
            self.fs[fi].sup = Some(s);
            return;
        }
        { let f = &mut self.fs[fi]; f.sup_pose = "heavy"; f.sup_pose_t = 1.0; }
        if s.t >= 0.35 { self.to_idle(fi); return; }
        self.fs[fi].sup = Some(s);
    }

    fn super_hit(&mut self, fi: usize, s: &mut SupS) {
        let oi = 1 - fi;
        let i = s.idx; s.idx += 1;
        let last = i == 2;
        if last { self.fs[oi].held_by = false; }
        let (color, line) = (self.fs[fi].super_def.color, self.fs[fi].super_def.lines[i.min(2)]);
        let mut p = HitP { fixed: Some(s.total / 3.0), lvl: "unblockable", str_: 1.0, no_meter: true, unarmorable: true, color: Some(color), ..Default::default() };
        if last { p.launch = -880.0; p.kb = 900.0; } else { p.hold = true; p.kb = 0.0; }
        let (vx, vy, dir) = (self.fs[oi].x, self.fs[oi].y, self.fs[fi].facing);
        self.fs[fi].sup = Some(s.clone());
        let r = self.apply_hit(fi, oi, p, (Some(vx - dir * 20.0), Some(vy - 150.0), Some(dir)));
        self.fs[fi].sup = None;
        if r == HitR::Miss {
            let v = &mut self.fs[oi];
            v.held_by = false;
            if v.state == "hit" { v.hitstun = v.hitstun.min(v.state_t + 0.2); }
            s.phase = "end"; s.t = 0.0; self.end_super_fx();
            return;
        }
        let (mx, vy) = ((self.fs[fi].x + self.fs[oi].x) / 2.0, self.fs[oi].y);
        self.cb.burst(mx, vy - 250.0 - i as f32 * 18.0, line, color, 1.1 + i as f32 * 0.15, 0.9);
        shake!(self, 10.0 + i as f32 * 5.0); hitstop!(self, 0.1);
        self.cb.slow_t = if last { 0.4 } else { 0.14 };
        sfx(if last { "super" } else { "heavy" });
    }

    // ================================================================ hit resolution
    /// returns Miss | Block | Armor | Hit | Dodge | Parry. `at` = (x, y, dir) of the impact.
    pub fn apply_hit(&mut self, ai_: usize, vi: usize, p0: HitP, at: (Option<f32>, Option<f32>, Option<f32>)) -> HitR {
        if self.fight_phase != "fight" || ai_ == vi || self.fs.len() < 2 { return HitR::Miss; }
        let mut p = p0;
        if !can_be_hit(&self.fs[vi], Some(&p)) { return HitR::Miss; }
        let (floor, aw, now) = (self.floor_y, self.arena_w, self.t);
        // defence reads (need the controllers) before the fighters are borrowed
        let lvl = p.lvl;
        let parry = p.fixed.is_none() && lvl != "unblockable" && self.can_parry(vi, lvl);
        let blk = self.can_block(vi, lvl);
        let crouch = self.is_crouch_block(vi);
        let zoom_t = self.cam.zoom_target;
        let (a, v) = pair(&mut self.fs, ai_);
        let cb = &mut self.cb;
        if p.otg && v.state == "down" { v.otg_used = true; cb.pop(v.x, v.y - 120.0, "OTG!", "#ff9d2e"); }
        let dir = at.2.unwrap_or(if v.x >= a.x { 1.0 } else { -1.0 });
        let sx = at.0.unwrap_or(v.x - dir * 25.0);
        let sy = at.1.unwrap_or(v.y - 140.0);
        let (ma, mv) = (cmods(a), cmods(v));
        let mut raw = p.fixed.unwrap_or(p.dmg * a.stats.power);
        raw *= a.dmg_scale * ma.dmg * mv.taken;
        let str_ = clamp(p.str_, 0.0, 1.0);
        let mut shake_px = 0.0f32; let mut stop = 0.0f32;

        // ---- shrooms: the hit phases right through you
        if mv.dodge > 0.0 && !p.unarmorable && !p.no_meter && p.fixed.is_none() && rnd() < mv.dodge {
            cb.pop(v.x, v.y - 255.0, "PHASED!", "#c58bff");
            let (pn, pt) = v.pose(None);
            cb.push_fx(Fx { k: FxK::Ghost { def: v.def, pose: pn, pt, facing: v.facing, sz: v.sz, hue: 275.0 }, x: v.x, y: v.y, t: 0.0, life: 0.4 });
            v.kbx = dir * 120.0;
            sfx("whiff");
            return HitR::Dodge;
        }

        // ---- PARRY: tap block just before the hit lands (supers and throws can't be parried)
        if parry {
            v.set_state(if crouch { "crouch" } else { "idle" });
            v.kbx = 0.0; v.invul_t = v.invul_t.max(0.12); v.block_tap_t = -9.0;
            add_meter(v, 10.0);
            if (a.x - v.x).abs() < 300.0 && a.hp > 0.0 && !a.held_by { // staggers a melee attacker
                a.set_state("hit"); a.hitstun = 0.45; a.kbx = dir * 160.0; a.flash_t = 0.1; a.combo = 0; ai_hit(a);
            }
            cb.spark(sx, sy, true, "#7fe9ff", true); cb.ring(v.x, floor + 2.0, "#7fe9ff", 180.0);
            cb.pop(v.x, v.y - 262.0, "PARRY!", "#7fe9ff");
            sfx("parry"); hitstop!(self, 0.14); shake!(self, 4.0);
            return HitR::Parry;
        }

        // ---- blocked
        if p.guard_break && blk { // full HAYMAKER smashes through a guard
            let gb = (raw * 0.25).round().max(1.0);
            if v.hp > 1.0 { let c = gb.min(v.hp - 1.0); v.hp -= c; v.taken += c; a.dealt += c; }
            v.set_state("dizzy"); v.stun_t = 0.85; v.kbx = dir * 380.0; ai_hit(v);
            cb.spark(sx, sy, false, "#ff5a5a", true);
            cb.burst(v.x, v.y - 280.0, "GUARD BREAK!", "#ff5a5a", 1.0, 0.9);
            sfx("heavy"); hitstop!(self, 0.16); shake!(self, 12.0);
            return HitR::Block;
        }
        if blk {
            let chip = (raw * 0.1).round().max(1.0);
            if v.hp > 1.0 { let c = chip.min(v.hp - 1.0); v.hp -= c; v.taken += c; a.dealt += c; } // chip never kills
            v.low_block = crouch;
            v.set_state("blockstun"); v.hitstun = p.bs;
            let kb = p.kb * 0.9 + 80.0;
            v.kbx = dir * kb;
            if near_wall(v, dir, aw) { a.kbx = -dir * kb * 0.7; }
            add_meter(v, 2.0);
            cb.spark(sx, sy, true, "#bfe6ff", false);
            sfx("block"); hitstop!(self, 0.035 + str_ * 0.03);
            return HitR::Block;
        }

        let scale = if p.fixed.is_some() { combo_scale(a.combo).max(0.75) } else { combo_scale(a.combo) };
        // COUNTER HIT: tagging someone during the start-up of their own attack
        let counter = p.fixed.is_none() && a.combo == 0 && (v.state == "charge"
            || (is_atk_state(v.state) && v.atk.as_ref().map(|x| v.state_t < x.d.s).unwrap_or(false))
            || (v.state == "special" && v.sp.as_ref().map(|s| s.t < 0.18).unwrap_or(false)));
        let dmg = (raw * scale * if counter { 1.2 } else { 1.0 }).round().max(1.0);

        // ---- armour (boss heavies) / shield special: absorb without flinching (never on a lethal hit)
        let shielded = v.shield_t > 0.0;
        let armored = !shielded && v.has_armor();
        if (shielded || armored) && !p.unarmorable {
            let ad = if shielded { (dmg * 0.5).round().max(1.0) } else { dmg };
            if v.hp - ad > 0.0 {
                v.hp -= ad; v.taken += ad; a.dealt += ad;
                add_meter(a, 3.0); add_meter(v, 3.0);
                if armored { v.armor_used = v.act_id; }
                v.flash_t = 0.12;
                let col = if shielded { v.shield_color } else { "#ffd34d" };
                cb.spark(sx, sy, true, col, true);
                cb.pop(v.x, v.y - 250.0, if shielded { "SHIELDED" } else { "ARMOR" }, col);
                sfx("block"); hitstop!(self, 0.05); shake!(self, 3.0);
                return HitR::Armor;
            }
        }

        // ---- clean hit
        v.hp = (v.hp - dmg).max(0.0); v.taken += dmg; a.dealt += dmg;
        if ma.steal > 0.0 && a.hp > 0.0 { a.hp = a.max_hp.min(a.hp + dmg * ma.steal); }
        a.combo += 1;
        a.combo_dmg += dmg;
        { // style: variety is worth more than repetition
            let bit = move_bit(a.state);
            a.style += if a.seen & bit == 0 { 17.0 } else { 4.0 } + if !v.on_ground { 4.0 } else { 0.0 } + if p.fixed.is_some() { 14.0 } else { 0.0 } + if counter { 10.0 } else { 0.0 };
            a.seen |= bit;
        }
        // long combos wear off: hit-stun shrinks from the 9th hit on
        if a.combo > 8 && !p.hold { p.hs *= (1.0 - 0.05 * (a.combo - 8) as f32).max(0.5); }
        if a.combo >= 5 && a.combo % 5 == 0 { // combo milestone callout
            const W5: [&str; 5] = ["NICE!", "BRUTAL!", "UNREAL!", "LEGENDARY!", "ASCENDED!"];
            cb.milestone = Some(Milestone { n: a.combo, t: 0.0, word: W5[((a.combo / 5 - 1) as usize).min(4)], side: a.side });
            if a.combo >= 10 { cb.impact(v.x, v.y - 140.0, 60.0, now); }
            cb.edge_t = 0.35; cb.edge_col = Some(css(if a.combo >= 15 { "#ff2bd6" } else { "#ffd34d" }));
        }
        let mut zoom_to: Option<f32> = None;
        if p.str_ >= 0.85 {
            zoom_to = Some(zoom_t + 0.06 * p.str_);
            cb.edge_t = cb.edge_t.max(0.22);
            if cb.edge_col.is_none() { cb.edge_col = Some(css("#ffffff")); }
        }
        if !p.no_meter { add_meter(a, 6.0); add_meter(v, 4.0); }
        v.flash_t = 0.14;
        ai_hit(v);
        let was_air = !v.on_ground;
        v.hit_v = if p.lvl == "low" || matches!(a.state, "kick" | "knee" | "elbow") || (a.state == "punch" && a.chain == 3) { 1 } else if str_ >= 0.75 { 2 } else { 0 };
        if p.spike && !was_air { p.knock = 0.0; }
        if ma.kb > 1.01 && !p.hold { // whippets: everything hits harder, heavy hits send them flying
            p.kb *= ma.kb;
            if str_ >= 0.6 && p.launch == 0.0 && p.knock == 0.0 && !was_air { p.knock = -320.0; }
            else if p.knock != 0.0 { p.knock *= 1.12; }
        }
        let col_or = |d: &'static str| p.color.unwrap_or(d);
        if v.hp <= 0.0 {
            v.held_by = false;
            v.set_state("ko");
            v.on_ground = false; v.y = v.y.min(floor - 1.0);
            v.hit_v = 3;
            v.vy = -720.0; v.vx = dir * 320.0; v.kbx = 0.0; v.stun_t = 0.0;
            cb.spark(sx, sy, false, col_or("#fff3a0"), true);
            cb.pop(sx + dir * 20.0, sy - 50.0, POW[(rnd() * POW.len() as f32) as usize % POW.len()], col_or("#ffd34d"));
            cb.star(sx, sy, col_or("#ffd34d"), 1.3); cb.impact(sx, sy, 110.0, now);
            sfx("heavy");
            if let Some(z) = zoom_to { self.cam.zoom = self.cam.zoom.max(z); }
            hitstop!(self, 0.16); shake!(self, 16.0);
            return HitR::Hit;
        }
        if p.hold {
            v.set_state("hit"); v.hitstun = 9.0; v.vx = 0.0; v.kbx = 0.0;
        } else if p.launch != 0.0 || p.knock != 0.0 || was_air {
            let j = if v.state == "launched" { v.juggle } else if was_air { 1 } else { 0 };
            v.set_state("launched"); v.juggle = j + 1;
            let mut vy = if p.launch != 0.0 { p.launch } else if p.knock != 0.0 { p.knock } else { -470.0 };
            if j > 0 { vy *= (1.0 - 0.14 * j as f32).max(0.45); }
            v.vy = vy; v.vx = dir * (p.kb * 0.55).max(90.0);
            v.hit_v = if vy < -820.0 || p.kb >= 520.0 { 3 } else { 0 }; // the big ones go head over heels
            v.on_ground = false; v.y = v.y.min(floor - 1.0); v.kbx = 0.0;
            let ad = atk(a.state);
            if p.spike && was_air {
                // SPIKE: slam them into the floor; the first one per combo ground-bounces
                v.vy = 1500.0; v.vx = dir * 15.0; v.gb_pending = !v.gb;
                a.vy = -140.0; a.vx = dir * 40.0;
                cb.speed_burst(sx, sy, "#ff9d2e");
            } else if was_air && !a.on_ground && ad.map(|d| d.aerial).unwrap_or(false) && p.launch == 0.0 && p.knock == 0.0 {
                // AIR COMBO FLOAT: both fighters hang in the air together so the chain can continue
                let fk = (1.0 - 0.07 * j as f32).max(0.5);
                a.vy = -400.0 * fk; v.vy = -470.0 * fk; a.vx = dir * 90.0; v.vx = dir * 115.0;
            }
        } else {
            v.set_state("hit"); v.hitstun = p.hs;
            let kb = p.kb / v.sz;
            v.kbx = dir * kb;
            if near_wall(v, dir, aw) { a.kbx = -dir * kb * 0.6; }
        }
        if counter {
            if v.state == "hit" { v.hitstun += 0.12; }
            cb.pop(v.x, v.y - 285.0, "COUNTER!", "#ff5a5a");
            stop = stop.max(0.08);
        }
        let big = str_ >= 0.75;
        cb.spark(sx, sy, false, col_or(if big { "#ffd34d" } else { "#ffffff" }), big);
        if big { cb.star(sx, sy, col_or("#ffd34d"), str_); }
        if str_ >= 0.95 || p.guard_break || (counter && big) { cb.impact(sx, sy, 75.0, now); }
        if big { cb.pop(sx + dir * 20.0, sy - 50.0, POW[(rnd() * POW.len() as f32) as usize % POW.len()], col_or("#ffd34d")); }
        sfx(if big { "heavy" } else { "hit" });
        stop = stop.max(0.04 + 0.08 * str_);
        shake_px = shake_px.max(2.0 + 9.0 * str_);
        if let Some(z) = zoom_to { self.cam.zoom = self.cam.zoom.max(z); }
        hitstop!(self, stop); shake!(self, shake_px);
        HitR::Hit
    }

    fn resolve_melee(&mut self, ai_: usize, vi: usize, h: &MeleeHit, hb: Rect) {
        let ix = (h.bx.x.max(hb.x) + (h.bx.x + h.bx.w).min(hb.x + hb.w)) / 2.0;
        let iy = (h.bx.y.max(hb.y) + (h.bx.y + h.bx.h).min(hb.y + hb.h)) / 2.0;
        let (ax, vx, af) = (self.fs[ai_].x, self.fs[vi].x, self.fs[ai_].facing);
        let dir = if vx > ax { 1.0 } else if vx < ax { -1.0 } else { af };
        let r = self.apply_hit(ai_, vi, h.params, (Some(ix), Some(iy), Some(dir)));
        if r == HitR::Miss { return; }
        let a = &mut self.fs[ai_];
        if r == HitR::Dodge || r == HitR::Parry { // the swing is spent, but it didn't connect
            if h.atk { if let Some(x) = a.atk.as_mut() { if x.id == h.rid { x.hit = true; } } }
            else if let Some(x) = a.sp.as_mut() { if x.id == h.rid { x.hit = true; } }
            return;
        }
        a.last_connect = true;
        if h.atk { if let Some(x) = a.atk.as_mut() { if x.id == h.rid { x.hit = true; x.connected = true; } } }
        else if let Some(x) = a.sp.as_mut() {
            if x.id == h.rid {
                x.hit = true;
                if x.kind == "dash" && x.stop_t.is_none() { x.stop_t = Some(x.t); x.blocked = r == HitR::Block; }
            }
        }
    }

    // ================================================================ projectiles & summons
    fn push_proj(&mut self, mut p: Proj) { self.cb.pid += 1; p.id = self.cb.pid; self.cb.projs.push(p); }
    fn spawn_proj(&mut self, fi: usize, d: &SpDef) {
        let shape = if shape_wh(d.shape).is_some() { d.shape } else { "orb" };
        let wh = shape_wh(shape).unwrap();
        let f = &self.fs[fi];
        let y = if shape == "wave" { self.floor_y - wh[1] / 2.0 - 4.0 } else { f.y - 150.0 };
        let mut p = Proj::new("proj", fi, f.x + f.facing * 85.0, y, d.color);
        p.shape = shape; p.label = if d.label.is_empty() { d.name.to_uppercase() } else { d.label.to_uppercase() };
        p.vx = f.facing * clamp(d.speed, 250.0, 1400.0); p.w = wh[0]; p.h = wh[1]; p.dmg = d.dmg; p.life = 3.2; p.dir = f.facing;
        self.push_proj(p);
    }
    fn spawn_summon(&mut self, fi: usize, d: &SpDef) {
        let o = &self.fs[1 - fi];
        let shape = if shape_wh(d.shape).is_some() { d.shape } else { "crate" };
        let wh = shape_wh(shape).unwrap();
        let tx = clamp(o.x + o.vx * 0.25, EDGE, self.arena_w - EDGE);
        let mut p = Proj::new("summon", fi, tx, self.floor_y - 820.0, d.color);
        p.shape = shape; p.label = if d.label.is_empty() { "DROP".into() } else { d.label.to_uppercase() };
        p.w = wh[0].min(96.0); p.h = wh[1]; p.dmg = d.dmg; p.life = 3.0; p.dir = self.fs[fi].facing;
        self.push_proj(p);
    }
    /// peyote: a spirit coyote charges across the floor at the opponent
    fn spawn_spirit(&mut self, fi: usize) {
        let (f, o) = (&self.fs[fi], &self.fs[1 - fi]);
        let dir = if o.x >= f.x { 1.0 } else { -1.0 };
        let mut p = Proj::new("spirit", fi, f.x - dir * 50.0, self.floor_y - 48.0, "#ffb347");
        p.shape = "spirit"; p.label = "SPIRIT".into(); p.vx = dir * 820.0; p.w = 120.0; p.h = 70.0; p.dmg = 38.0; p.life = 2.6; p.dir = dir;
        self.push_proj(p);
        sfx("special");
    }

    fn update_projectiles(&mut self, dt: f32) {
        let (floor, aw) = (self.floor_y, self.arena_w);
        let mut list = std::mem::take(&mut self.cb.projs);
        let mut land_fx: Vec<(f32, &'static str)> = vec![];
        for p in list.iter_mut() {
            if p.dead { continue; }
            p.t += dt;
            if p.kind == "summon" {
                p.vy += 2400.0 * dt; p.y += p.vy * dt;
                if p.y + p.h / 2.0 >= floor { p.dead = true; land_fx.push((p.x, p.color)); }
            } else if p.kind == "vape" {
                if p.delay > 0.0 && p.t < p.delay { continue; }
                if p.ax != 0.0 {
                    let was = p.vx; p.vx += p.ax * dt;
                    if p.back && was * p.vx <= 0.0 && !p.returning { p.returning = true; p.hit_done = false; }
                }
                p.x += p.vx * dt;
                if p.trick == "ring" { p.w += 30.0 * dt; p.h += 30.0 * dt; }
                if p.returning && (p.x - self.fs[p.owner].x).abs() < 50.0 { p.dead = true; } // the ghost snaps back into your mouth
                if p.x < -150.0 || p.x > aw + 150.0 || p.t > p.life { p.dead = true; }
            } else {
                p.x += p.vx * dt;
                if p.x < -150.0 || p.x > aw + 150.0 || p.t > p.life { p.dead = true; }
            }
        }
        for (x, c) in land_fx { self.cb.ring(x, floor + 2.0, c, 140.0); self.cb.dust(x, floor, 6); shake!(self, 5.0); sfx("land"); }
        // projectile vs projectile clash
        for i in 0..list.len() {
            if list[i].dead || list[i].kind != "proj" { continue; }
            for j in (i + 1)..list.len() {
                if list[j].dead || list[j].kind != "proj" || list[j].owner == list[i].owner { continue; }
                if overlap(list[i].rect(), list[j].rect()) {
                    list[i].dead = true; list[j].dead = true;
                    let (mx, my) = ((list[i].x + list[j].x) / 2.0, (list[i].y + list[j].y) / 2.0);
                    self.cb.spark(mx, my, false, "#ffffff", true);
                    self.cb.pop(mx, my - 50.0, "CLASH!", "#ffffff");
                    sfx("block");
                }
            }
        }
        // beams erase opposing projectiles
        for fi in 0..self.fs.len().min(2) {
            let f = &self.fs[fi];
            let Some(s) = f.sp.as_ref() else { continue };
            if f.state != "special" || !s.beam_on { continue; }
            let br = f.rect_from([55.0, -190.0, 450.0, 50.0]);
            let col = s.d.color;
            for p in list.iter_mut() {
                if !p.dead && p.owner != fi && overlap(br, p.rect()) { p.dead = true; self.cb.spark(p.x, p.y, true, col, false); }
            }
        }
        // projectile vs fighter
        for i in 0..list.len() {
            let p = &list[i];
            if p.dead || p.ghost || p.hit_done || (p.delay > 0.0 && p.t < p.delay) { continue; }
            let vi = 1 - p.owner;
            if !can_be_hit(&self.fs[vi], None) || !overlap(p.rect(), self.fs[vi].hurtbox()) { continue; }
            if self.fs[vi].shield_t > 0.0 && p.kind == "proj" { // reflect
                let col = self.fs[vi].shield_color;
                let p = &mut list[i];
                p.owner = vi; p.vx = -p.vx * 1.1; p.dir = -p.dir; p.t = 0.0; p.reflected = true;
                self.cb.spark(p.x, p.y, true, col, true);
                let (x, y) = (self.fs[vi].x, self.fs[vi].y);
                self.cb.pop(x, y - 260.0, "REFLECT!", col);
                sfx("block");
                continue;
            }
            let mut hp = HitP { dmg: p.dmg, lvl: if p.kind == "summon" { "overhead" } else { "mid" }, hs: if p.kind == "vape" { 0.3 } else { 0.42 },
                bs: 0.2, kb: if p.kind == "vape" { 180.0 } else { 260.0 }, knock: if p.kind == "summon" { -420.0 } else { 0.0 }, str_: 0.65,
                color: Some(p.color), ..Default::default() };
            if let Some(o) = p.hit { hp.knock = o.knock; hp.lvl = o.lvl; hp.hs = o.hs; hp.kb = o.kb; }
            let dir = if p.kind == "summon" { if self.fs[vi].x >= p.x { 1.0 } else { -1.0 } } else if p.vx >= 0.0 { 1.0 } else { -1.0 };
            let (px, py, owner) = (p.x, p.y, p.owner);
            let r = self.apply_hit(owner, vi, hp, (Some(px), Some(py), Some(dir)));
            let p = &mut list[i];
            match r {
                HitR::Dodge => p.ghost = true, // passes straight through
                HitR::Parry => p.dead = true,
                HitR::Miss => {}
                _ => {
                    self.fs[owner].last_connect = true;
                    if p.back && !p.returning { p.hit_done = true; } else { p.dead = true; } // the ghost tags once out, once back
                }
            }
        }
        list.retain(|p| !p.dead);
        list.append(&mut self.cb.projs);
        self.cb.projs = list;
    }

    // ================================================================ pushboxes / arena
    fn resolve_push(&mut self) {
        let aw = self.arena_w; let min_d = PUSH_W * 2.0;
        let (a, b) = pair(&mut self.fs, 0);
        let solid = |f: &Fighter| !f.held_by && f.state != "ko" && f.state != "down";
        let close = |a: &Fighter, b: &Fighter| solid(a) && solid(b) && (a.y - b.y).abs() < 170.0;
        if close(a, b) {
            let d = b.x - a.x;
            if d.abs() < min_d {
                let s = if d > 0.0 { 1.0 } else if d < 0.0 { -1.0 } else if a.facing != 0.0 { a.facing } else { 1.0 };
                let push = (min_d - d.abs()) / 2.0;
                a.x -= s * push; b.x += s * push;
            }
        }
        a.x = clamp(a.x, EDGE, aw - EDGE); b.x = clamp(b.x, EDGE, aw - EDGE);
        if close(a, b) && (b.x - a.x).abs() < min_d - 0.5 { // one is pinned on a wall: shove the other one out
            let a_wall = a.x <= EDGE + 0.5 || a.x >= aw - EDGE - 0.5;
            let s = if b.x > a.x { 1.0 } else if b.x < a.x { -1.0 } else if a.x <= EDGE + 1.0 { 1.0 } else { -1.0 };
            if a_wall { b.x = a.x + s * min_d; } else { a.x = b.x - s * min_d; }
            a.x = clamp(a.x, EDGE, aw - EDGE); b.x = clamp(b.x, EDGE, aw - EDGE);
        }
        let d = b.x - a.x;
        if d.abs() > MAX_APART {
            let s = if d > 0.0 { 1.0 } else { -1.0 };
            let ex = d.abs() - MAX_APART;
            let a_out = (a.prev_x - a.x) * s; let b_out = (b.x - b.prev_x) * s;
            if a_out > b_out { a.x += s * ex; } else { b.x -= s * ex; }
        }
    }

    // ================================================================ FX bookkeeping
    pub fn ghost(&mut self, fi: usize) {
        let f = &self.fs[fi];
        let (pn, pt) = f.pose(None);
        let hue = if f.side == 'p' { 185.0 } else { 330.0 };
        let fx = Fx { k: FxK::Ghost { def: f.def, pose: pn, pt, facing: f.facing, sz: f.sz, hue }, x: f.x, y: f.y, t: 0.0, life: 0.26 };
        self.cb.push_fx(fx);
    }
    pub fn afterimage(&mut self, fi: usize, n: i32) { self.ghost(fi); let f = &mut self.fs[fi]; f.ghost_t = f.ghost_t.max(n as f32 * 0.05); }
    fn update_fx(&mut self, dt: f32) {
        for p in self.cb.fx.iter_mut() {
            p.t += dt;
            match &mut p.k {
                FxK::Dust { vx, vy, .. } => { p.x += *vx * dt; p.y += *vy * dt; *vx *= 0.92; }
                FxK::Burst { .. } => p.y -= 18.0 * dt,
                FxK::Pop { .. } => p.y -= 40.0 * dt,
                _ => {}
            }
        }
        self.cb.fx.retain(|p| p.t < p.life);
    }

    // ================================================================ main update / reset
    pub fn combat_update(&mut self, dt: f32) {
        if self.fs.len() < 2 { return; }
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.05) } else { 0.0 };
        let rdt = clamp(if self.dt.is_finite() { self.dt } else { dt }, 0.0, 0.05); // real (unscaled) time
        self.cb.time += dt;
        self.cb.dim += (self.cb.dim_target - self.cb.dim) * (rdt * 10.0).min(1.0);
        // brief slow-mo flashes from super hits (never fight core's KO slow-mo)
        if self.cb.slow_t > 0.0 {
            self.cb.slow_t -= rdt;
            if self.fight_phase == "fight" { self.slowmo = if self.cb.slow_t > 0.0 { 0.4 } else { 1.0 }; }
            if self.cb.slow_t < 0.0 { self.cb.slow_t = 0.0; }
        }
        if let Some(o) = self.cb.super_owner { if self.fs[o].state != "super" { self.end_super_fx(); } }
        // super freeze: only the caster animates
        if self.cb.freeze_t > 0.0 {
            self.cb.freeze_t -= rdt;
            for f in &mut self.fs { f.hold_buffer(rdt); }
            if let Some(o) = self.cb.super_owner {
                let ft = self.cb.freeze_t;
                let f = &mut self.fs[o];
                f.sup_pose = "super"; f.sup_pose_t = clamp(0.55 - ft, 0.0, 0.55) / 0.55;
            }
            self.update_fx(rdt * 0.5);
            return;
        }
        let on = self.controls_enabled;
        // acid bends time: whoever is NOT tripping moves through it slower; lean slows its user too
        let (mp, me) = (cmods(&self.fs[0]), cmods(&self.fs[1]));
        let fdt = [dt * me.foe * mp.slf, dt * mp.foe * me.slf];
        for i in 0..2 { self.fs[i].prev_x = self.fs[i].x; self.read_input(i, on, fdt[i]); }
        for i in 0..2 { self.step(i, fdt[i]); }
        self.resolve_push();
        for i in 0..2 { self.auto_face(i); }
        // melee hit detection: gather first so simultaneous hits trade
        let mut hits = vec![];
        for i in 0..2 {
            if let Some(h) = self.get_hit(i) {
                let hb = self.fs[1 - i].hurtbox();
                if overlap(h.bx, hb) { hits.push((i, h, hb)); }
            }
        }
        for (i, h, hb) in &hits { self.resolve_melee(*i, 1 - *i, h, *hb); }
        self.update_projectiles(dt);
        self.update_fx(dt);
        let floor = self.floor_y;
        for i in 0..2 {
            if !is_victim(self.fs[i].state) { // victim recovered -> combo ends
                self.fs[i].otg_used = false;
                let now = self.cb.time;
                let a = &mut self.fs[1 - i];
                if a.combo >= 3 { self.cb.ended[1 - i] = Some(ComboEnd { n: a.combo, dmg: a.combo_dmg, style: a.style, at: now }); }
                a.combo = 0; a.combo_dmg = 0.0; a.style = 0.0; a.seen = 0; a.dcs = 0;
            }
            self.fs[i].sanitize(floor);
        }
        if let Some(o) = self.cb.super_owner { if self.fs[o].state != "super" { self.end_super_fx(); } }
    }

    pub fn combat_reset_round(&mut self) {
        let cb = &mut self.cb;
        cb.ended = [None; 2];
        cb.cutin = None; cb.milestone = None; cb.edge_t = 0.0;
        cb.projs.clear(); cb.fx.clear(); cb.freeze_t = 0.0; cb.super_owner = None; cb.dim = 0.0; cb.dim_target = 0.0; cb.slow_t = 0.0;
        let (t, floor) = (self.t, self.floor_y);
        for f in self.fs.iter_mut() { f.reset(t, floor); }
        self.cam.zoom_target = 1.0;
    }

    // ================================================================ AI controller
    fn ai_think(&mut self, fi: usize, dt: f32, on: bool) {
        let Some(mut ai) = self.fs[fi].ai.take() else { return };
        if self.cheats.freeze_ai() {
            ai.held = [false; crate::input::NA]; ai.press = [false; crate::input::NA]; ai.plan = None;
            self.fs[fi].ai = Some(ai);
            return;
        }
        let st = self.stash_nearest(fi);
        self.ai_think_inner(fi, &mut ai, dt, on, st);
        self.fs[fi].ai = Some(ai);
    }

    fn ai_press_step(&self, fi: usize, ai: &mut Ai, step: &str) -> bool {
        let f = &self.fs[fi];
        let fk = if f.facing > 0.0 { A::Right } else { A::Left };
        let (h, p) = (&mut ai.held, &mut ai.press);
        match step {
            "punch" => { p[A::Punch as usize] = true; true }
            "kick" | "air" => { p[A::Kick as usize] = true; true }
            "heavy" | "dpunch" => { h[A::Down as usize] = true; p[A::Punch as usize] = true; true }
            "sweep" => { h[A::Down as usize] = true; p[A::Kick as usize] = true; true }
            "super" => { if f.meter >= 100.0 { p[A::Super as usize] = true; true } else { false } }
            "stash" => { p[A::Stash as usize] = true; true }
            "up" => { p[A::Up as usize] = true; true }
            "fpunch" => { h[fk as usize] = true; p[A::Punch as usize] = true; true }
            "fkick" => { h[fk as usize] = true; p[A::Kick as usize] = true; true }
            "sp0" | "sp1" => {
                let i = if step == "sp1" { 1 } else { 0 };
                if !self.can_special(fi, i) { return false; }
                h[A::Down as usize] = i == 1;
                p[A::Special as usize] = true; true
            }
            _ => false,
        }
    }
    fn ai_follow_up(&self, fi: usize) -> Option<&'static str> {
        let f = &self.fs[fi];
        for k in ["dash", "uppercut", "teleport", "beam", "projectile", "slam"] {
            if let Some(i) = f.special_index(k) { if self.can_special(fi, i) { return Some(sp_n(i)); } }
        }
        None
    }
    fn ai_pick_combo(&self, fi: usize, ai: &Ai) -> Vec<&'static str> {
        let (k, l, r) = (ai.k, ai.combo_len, rnd());
        // stronger opponents go for the new routes: launcher > super jump > air chain, spike, rush string
        if l >= 3 && rnd() < 0.12 + 0.4 * k {
            let q = rnd();
            if rnd() < 0.5 {
                return match (rnd() * 5.0) as i32 {
                    0 => vec!["punch", "punch", "punch", "punch", "punch"],
                    1 => vec!["kick", "kick", "kick", "up", "punch", "kick"],
                    2 => vec!["kick", "punch", "kick", "up", "punch", "punch", "kick"],
                    3 => vec!["fpunch", "fpunch", "fpunch"],
                    _ => vec!["punch", "kick", "punch", "kick"],
                };
            }
            return if q < 0.4 { vec!["heavy", "up", "punch", "punch", "kick", "kick"] }
                else if q < 0.7 { vec!["heavy", "up", "punch", "punch", "dpunch"] }
                else { vec!["fpunch", "fpunch", "fkick"] };
        }
        let mut steps: Vec<&'static str> = if r < 0.5 { ["punch", "punch", "kick"][..(l.clamp(1, 3) as usize)].to_vec() }
            else if r < 0.68 { if l >= 2 { vec!["punch", "heavy"] } else { vec!["punch"] } }
            else if r < 0.84 { vec!["kick"] } else if r < 0.93 { vec!["sweep"] } else { vec!["heavy"] };
        if l >= 3 && *steps.last().unwrap() != "sweep" && rnd() < 0.35 + 0.45 * k { if let Some(fu) = self.ai_follow_up(fi) { steps.push(fu); } }
        if self.fs[fi].meter >= 100.0 && *steps.last().unwrap() != "sweep" && rnd() < 0.2 + 0.6 * k { steps.push("super"); }
        steps
    }
    /// returns true while the plan owns this frame
    fn ai_run_plan(&self, fi: usize, ai: &mut Ai, dt: f32) -> bool {
        let f = &self.fs[fi];
        let Some(pl) = ai.plan.as_mut() else { return false };
        pl.t += dt;
        if pl.t > 2.0 { ai.end_plan(); return false; }
        if is_victim(f.state) || f.state == "blockstun" || f.state == "wakeup" { ai.plan = None; return false; }
        if pl.pending {
            if f.act_id != pl.pend_act || f.state == "stash" { pl.pending = false; }
            else { pl.pend_t += dt; if pl.pend_t > 0.3 { ai.end_plan(); return false; } return true; }
        }
        if pl.i >= pl.steps.len() { if f.can_act() { ai.end_plan(); return false; } return true; }
        let step = pl.steps[pl.i];
        let o = &self.fs[1 - fi];
        let go = if pl.i == 0 { f.can_act() }
            else if f.state == "jump" && f.input_on { f.state_t > 0.13 && !f.air_used && (o.y - f.y).abs() < 150.0 } // air combo: wait to rise to them
            else if f.atk.as_ref().map(|a| is_atk_state(f.state) && a.connected && f.state_t >= a.d.s).unwrap_or(false) { true } // cancel window
            else if f.can_act() {
                if !ai.hit_confirm || f.last_connect { true } else { ai.end_plan(); return false; } // high levels hit-confirm
            } else { false };
        if !go { return true; }
        pl.i += 1;
        let act = f.act_id;
        if self.ai_press_step(fi, ai, step) {
            if let Some(pl) = ai.plan.as_mut() { pl.pending = true; pl.pend_act = act; pl.pend_t = 0.0; }
        }
        true
    }

    fn ai_think_inner(&self, fi: usize, ai: &mut Ai, dt: f32, on: bool, near: Option<stash::Near>) {
        ai.held = Default::default(); ai.press = Default::default();
        let f = &self.fs[fi]; let o = &self.fs[1 - fi];
        if !on || f.hp <= 0.0 { ai.plan = None; ai.block_t = 0.0; ai.mode = "neutral"; return; }
        let (now, floor, k) = (self.cb.time, self.floor_y, ai.k);
        // delayed perception: we act on what the opponent was doing `reaction` seconds ago
        ai.mem.push_back(Mem { t: now, x: o.x, y: o.y, on_ground: o.on_ground, act_id: o.act_id, jump_id: o.jump_id,
            threat: o.is_threat(), lvl: o.threat_level(), recov: o.in_whiff_recovery() });
        while ai.mem.len() > 1 && ai.mem[1].t <= now - ai.reaction { ai.mem.pop_front(); }
        while ai.mem.len() > 150 { ai.mem.pop_front(); }
        let s = ai.mem[0];
        let dx = o.x - f.x; let dist = dx.abs(); let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
        let (fwd, back) = if dir > 0.0 { (A::Right, A::Left) } else { (A::Left, A::Right) };
        ai.block_t -= dt; ai.mode_t -= dt; ai.think_t -= dt; ai.wait -= dt;
        if ai.mode != "neutral" && ai.mode_t <= 0.0 { ai.mode = "neutral"; }
        let free = f.can_act();
        let hset = |ai: &mut Ai, a: A| ai.held[a as usize] = true;

        // 1. melee threats -> block (right height with skill) or evade throws
        if s.threat && s.act_id != ai.last_threat && dist < 340.0 {
            ai.last_threat = s.act_id;
            if s.lvl == "unblockable" {
                if rnd() < k * 0.7 { ai.mode = "evade"; ai.mode_t = 0.4; ai.plan = None; }
            } else if rnd() < ai.block_chance {
                ai.block_t = 0.28 + rnd() * 0.25;
                let right = rnd() < 0.35 + 0.65 * k;
                ai.block_low = if s.lvl == "low" { right } else if s.lvl == "overhead" { !right && rnd() < 0.3 } else { false };
                if ai.plan.as_ref().map(|p| p.i == 0).unwrap_or(false) { ai.plan = None; }
            }
        }
        // 2. projectiles / summons
        ai.proj_incoming = false;
        for p in &self.cb.projs {
            if p.dead || p.owner == fi { continue; }
            let pd = (p.x - f.x).abs();
            let toward = if p.kind == "summon" { pd < 150.0 } else { (p.vx > 0.0 && p.x < f.x) || (p.vx < 0.0 && p.x > f.x) };
            if !toward || pd > 500.0 { continue; }
            ai.proj_incoming = true;
            let Some(&seen) = ai.pseen.get(&p.id) else { ai.pseen.insert(p.id, now); continue };
            if seen < 0.0 || now - seen < ai.reaction { continue; }
            ai.pseen.insert(p.id, -1.0);
            if rnd() >= ai.block_chance { continue; }
            let si = f.special_index("shield");
            if p.kind == "proj" && si.is_some() && free && self.can_special(fi, si.unwrap()) && rnd() < 0.3 + 0.5 * k { ai.plan = Some(mk_plan(vec![sp_n(si.unwrap())])); }
            else if p.kind == "proj" && free && k > 0.4 && pd > 200.0 && rnd() < 0.35 { hset(ai, A::Up); hset(ai, fwd); return; }
            else if p.kind == "summon" { ai.mode = "evade"; ai.mode_t = 0.55; }
            else { ai.block_t = ai.block_t.max((pd / p.vx.abs().max(200.0) + 0.2).min(0.9)); ai.block_low = false; }
        }
        if ai.pseen.len() > 40 { ai.pseen.clear(); }
        // 3. punish whiffed moves
        if free && s.recov && dist < 210.0 && s.act_id != ai.last_punish && ai.plan.is_none() {
            ai.last_punish = s.act_id;
            if rnd() < 0.1 + 0.8 * k {
                let steps = if f.meter >= 100.0 && rnd() < k { vec!["super"] } else { self.ai_pick_combo(fi, ai) };
                ai.plan = Some(mk_plan(steps)); ai.block_t = 0.0;
            }
        }
        // 4. anti-air
        if !s.on_ground && s.jump_id != ai.last_aa && dist < 320.0 {
            ai.last_aa = s.jump_id;
            if rnd() < ai.anti_air { ai.mode = "antiair"; ai.mode_t = 0.8; }
        }
        // 5. hold block
        if ai.block_t > 0.0 && (free || f.state == "blockstun") {
            if !o.is_threat() && !ai.proj_incoming && rnd() < k * 0.25 { ai.block_t = 0.0; } // good players drop guard to punish
            else { hset(ai, A::Block); if ai.block_low { hset(ai, A::Down); } return; }
        }
        // 6. anti-air execution
        if ai.mode == "antiair" {
            if o.on_ground { ai.mode = "neutral"; }
            else {
                if free && dist < 150.0 && o.y < floor - 30.0 {
                    let up = f.special_index("uppercut");
                    ai.plan = None;
                    let step = match up { Some(i) if k > 0.45 && rnd() < 0.6 => sp_n(i), _ => "heavy" };
                    self.ai_press_step(fi, ai, step);
                    ai.mode = "neutral";
                } else if free && dist < 70.0 { hset(ai, back); }
                return;
            }
        }
        // 7. evade (back off from throws / falling objects)
        if ai.mode == "evade" { if free { hset(ai, back); } return; }
        // 8. execute a combo / special plan
        if ai.plan.is_some() && self.ai_run_plan(fi, ai, dt) { return; }
        // 9. jump-in follow-up
        if f.state == "jump" {
            if !f.air_used && f.vy > -150.0 && dist < 175.0 { ai.press[A::Kick as usize] = true; }
            return;
        }
        if !free { return; }
        // 10. decisions
        if ai.think_t <= 0.0 {
            ai.think_t = 0.09 + ai.reaction * 0.5 + rnd() * 0.12;
            self.ai_decide(fi, ai, dist, fwd, back, near);
            if ai.held[A::Up as usize] { return; }
            if ai.plan.is_some() { self.ai_run_plan(fi, ai, 0.0); return; }
        }
        // 11. movement
        let mut w = 0.0;
        if ai.mode == "stash" {
            let ddx = ai.target_x - f.x;
            if ddx.abs() < 30.0 { ai.press[A::Stash as usize] = true; ai.mode = "neutral"; ai.wait = 0.4; }
            else { w = if ddx > 0.0 { 1.0 } else { -1.0 }; }
            if dist < 140.0 && o.is_threat() { ai.mode = "neutral"; }
        } else if ai.mode == "cool" { w = -dir; } else { w = ai.walk * dir; }
        if w > 0.0 { hset(ai, A::Right); } else if w < 0.0 { hset(ai, A::Left); }
    }

    fn ai_decide(&self, fi: usize, ai: &mut Ai, dist: f32, fwd: A, back: A, near: Option<stash::Near>) {
        let (f, o, k) = (&self.fs[fi], &self.fs[1 - fi], ai.k);
        let style = match f.def.style { "zoner" | "rushdown" | "grappler" => f.def.style, _ => "balanced" };
        let pr = pref(style);
        // high management: back off when nearly greened out; otherwise sometimes go for stash pickups
        if f.high > 80.0 { if ai.mode != "cool" { ai.mode = "cool"; ai.mode_t = 1.0 + rnd(); } }
        else if f.high < 60.0 {
            if ai.mode == "stash" { if let Some(n) = near { ai.target_x = n.x; } else { ai.mode = "neutral"; } }
            else if ai.mode == "neutral" {
                if let Some(n) = near {
                    if (n.x - f.x).abs() < 650.0 && rnd() < ai.stash_rate * 0.5 && (dist > 230.0 || rnd() < 0.2) { ai.mode = "stash"; ai.mode_t = 2.4; ai.target_x = n.x; }
                }
            }
        }
        if ai.mode == "stash" || ai.mode == "cool" { ai.walk = 0.0; return; }
        // spacing intent (relative: +1 toward opponent)
        ai.walk = if dist > pr[1] { 1.0 } else if dist < pr[0] { -1.0 } else if rnd() < 0.35 { 1.0 } else if rnd() < 0.3 { -1.0 } else { 0.0 };
        if rnd() < (1.0 - k) * 0.35 { ai.walk = 0.0; } // low levels dawdle
        if ai.wait > 0.0 || is_nohit(o.state) || o.hp <= 0.0 { return; }
        let sr = ai.special_rate * if style == "zoner" { 1.6 } else { 1.0 };
        let go = |ai: &mut Ai, steps: Vec<&'static str>| ai.plan = Some(mk_plan(steps));
        if f.meter >= 100.0 && dist < 260.0 && o.on_ground && rnd() < 0.25 * (1.0 - k) + 0.05 { return go(ai, vec!["super"]); }
        let si = |kind: &str| f.special_index(kind);
        if let Some(i) = si("projectile") { if dist > 300.0 && self.can_special(fi, i) && rnd() < sr * 0.75 { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("summon") { if dist > 220.0 && self.can_special(fi, i) && rnd() < sr * 0.5 { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("beam") { if dist > 150.0 && dist < 450.0 && rnd() < sr * 0.3 { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("teleport") { if dist > 260.0 && rnd() < sr * 0.18 { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("dash") { if dist > 170.0 && dist < 420.0 && rnd() < sr * 0.3 { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("slam") { if dist > 140.0 && dist < 320.0 && rnd() < sr * 0.25 { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("grab") { if dist < 125.0 && rnd() < (if style == "grappler" { 0.4 } else { 0.15 }) + 0.3 * k { return go(ai, vec![sp_n(i)]); } }
        if let Some(i) = si("shield") { if self.can_special(fi, i) && dist < 300.0 && rnd() < sr * 0.08 { return go(ai, vec![sp_n(i)]); } }
        if o.state == "down" && !o.otg_used && dist < 190.0 && rnd() < 0.2 + 0.5 * k { return go(ai, vec!["sweep", "up", "punch", "kick"]); } // floor pound
        if dist < 150.0 && rnd() < ai.aggro { let c = self.ai_pick_combo(fi, ai); return go(ai, c); }
        if dist < 195.0 && rnd() < ai.aggro * 0.5 { return go(ai, vec![if rnd() < 0.55 { "kick" } else { "sweep" }]); }
        if style != "zoner" && dist > 220.0 && dist < 400.0 && rnd() < ai.aggro * 0.2 { ai.held[A::Up as usize] = true; ai.held[fwd as usize] = true; return; }
        if style == "zoner" && dist < 170.0 && rnd() < 0.25 { ai.held[A::Up as usize] = true; ai.held[back as usize] = true; }
    }
}
