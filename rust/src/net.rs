// HIGH OFFICE — LAN 2-player. Replaces the browser version's video streaming (js/net.js) with lockstep:
// both PCs run the same deterministic simulation at a fixed 60 Hz and only exchange button presses over UDP.
// Every packet repeats all inputs the peer has not acknowledged yet, so lost packets cost nothing. A checksum
// of the match travels along; if two machines ever disagree, player 2 re-syncs from the host once a second.
// The host is P1 (left), the guest is P2 (right). On BOTH machines Game::input is fed with P1's buttons and
// Game::remote with P2's, so the code that runs is identical on each side.
use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};

use winit::keyboard::KeyCode;

use crate::audio::{music, sfx};
use crate::fighter::CombatS;
use crate::game::{Game, DIFFS, H, W};
use crate::gfx::*;
use crate::input::{Input, A, NA};
use crate::roster::{self, Def, DrawOpts};

pub const PORT: u16 = 47777;
const MAGIC: &[u8; 4] = b"HOFF";
const DT: f32 = 1.0 / 60.0;
const DELAY: u32 = 3;          // input delay in ticks (50 ms): hides normal Wi-Fi latency
const TIMEOUT: f32 = 12.0;
const CHECK_EVERY: u32 = 30;
const SNAP_EVERY: u32 = 60;
const MAX_INPUTS: usize = 90;
const GREEN: &str = "#39ff6a"; const PINK: &str = "#ff2bd6"; const ORANGE: &str = "#ffb347";
const COLS: usize = 7;
// packet types
const DISCOVER: u8 = 0; const HERE: u8 = 1; const JOIN: u8 = 2; const START: u8 = 3; const BUSY: u8 = 4; const BADVER: u8 = 5; const INPUT: u8 = 6; const LEAVE: u8 = 7;
// names that may cross the wire in a re-sync
const PLAIN: [&str; 14] = ["idle", "walk", "crouch", "block", "blockstun", "hit", "launched", "down", "getup", "ko", "dizzy", "stunned", "victory", "jump"];
const PHASES: [&str; 4] = ["intro", "fight", "roundEnd", "over"];
const STATES: [&str; 3] = ["vsselect", "fight", "vsresult"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Off, Host, Guest }

pub struct Net {
    pub mode: Mode, sock: Option<UdpSocket>, peer: Option<SocketAddr>, session: u32, build: u32,
    pub up: bool, status: &'static str, err: String, sel: usize, hits: Vec<(f32, f32, f32, f32)>, ips: Vec<String>,
    entry: Option<String>, direct: Option<SocketAddr>, find_t: f32, start_pkt: Vec<u8>,
    // lockstep
    pub tick: u32, acc: f32, clock: f32, heard: std::time::Instant, stalled: f32,
    mine: VecDeque<(u16, u16)>, mine_first: u32, theirs: VecDeque<(u16, u16)>, pend: u16,
    sim_input: Input, rng: u64, leave_t: f32, t_saved: f32, saved: Option<(&'static str, String)>,
    // checksums + re-sync
    hashes: VecDeque<(u32, u64)>, last_hash: (u32, u64), their_hash: (u32, u64), pub desyncs: u32, resync_from: u32, snap: Vec<u8>, snap_tick: u32, got_snap: Vec<u8>, got_tick: u32,
    // character select
    cur: [usize; 2], locked: [bool; 2], start_t: f32,
    // testing
    pub loss: f32, pub bot: Option<u64>, pub stop_at: Option<u32>, pub log: Vec<String>, pub poke: Option<u32>, pub weak: bool, noise: u64,
}
impl Default for Net {
    fn default() -> Self {
        Net { mode: Mode::Off, sock: None, peer: None, session: 0, build: 0, up: false, status: "", err: String::new(), sel: 0, hits: vec![], ips: vec![],
            entry: None, direct: None, find_t: 0.0, start_pkt: vec![], tick: 0, acc: 0.0, clock: 0.0, heard: std::time::Instant::now(), stalled: 0.0,
            mine: VecDeque::new(), mine_first: 0, theirs: VecDeque::new(), pend: 0, sim_input: Input::default(), rng: 1, leave_t: -9.0, t_saved: 0.0, saved: None,
            hashes: VecDeque::new(), last_hash: (0, 0), their_hash: (0, 0), desyncs: 0, resync_from: 0, snap: vec![], snap_tick: 0, got_snap: vec![], got_tick: 0,
            cur: [0, 1], locked: [false; 2], start_t: -1.0, loss: 0.0, bot: None, stop_at: None, log: vec![], poke: None, weak: false, noise: 0x1234_5678_9ABC_DEF1 }
    }
}
impl Drop for Net { fn drop(&mut self) { self.say_bye(); } }

fn fnv(h: &mut u64, b: &[u8]) { for x in b { *h ^= *x as u64; *h = h.wrapping_mul(0x100_0000_01b3); } }
fn xs(s: &mut u64) -> u64 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s }
fn now_seed() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) | 1 }
/// Bounds-checked little-endian reader: anything malformed from the network is simply ignored.
struct Rd<'a>(&'a [u8]);
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> { if self.0.len() < n { return None; } let (a, b) = self.0.split_at(n); self.0 = b; Some(a) }
    fn u8(&mut self) -> Option<u8> { self.take(1).map(|b| b[0]) }
    fn u16(&mut self) -> Option<u16> { self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]])) }
    fn u32(&mut self) -> Option<u32> { self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) }
    fn u64(&mut self) -> Option<u64> { self.take(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())) }
    fn f32(&mut self) -> Option<f32> { self.u32().map(f32::from_bits).filter(|v| v.is_finite()) }
}

impl Net {
    fn head(&self, t: u8, session: u32) -> Vec<u8> { let mut v = MAGIC.to_vec(); v.push(t); v.extend(self.build.to_le_bytes()); v.extend(session.to_le_bytes()); v }
    fn send(&mut self, b: &[u8], to: SocketAddr) {
        if self.loss > 0.0 && (xs(&mut self.noise) % 1000) as f32 / 1000.0 < self.loss { return; } // test switch: pretend the Wi-Fi ate it
        if let Some(s) = &self.sock { let _ = s.send_to(b, to); }
    }
    fn say_bye(&mut self) {
        if let (Some(p), Some(s)) = (self.peer, &self.sock) { let b = self.head(LEAVE, self.session); for _ in 0..4 { let _ = s.send_to(&b, p); } }
    }
    fn recv(&mut self) -> Vec<(Vec<u8>, SocketAddr)> {
        let mut out = vec![]; let Some(s) = &self.sock else { return out };
        let mut buf = [0u8; 2048];
        for _ in 0..128 {
            match s.recv_from(&mut buf) {
                Ok((n, a)) => if n >= 13 && &buf[..4] == MAGIC { out.push((buf[..n].to_vec(), a)); },
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => continue, // Windows reports a closed peer port here; the timeout deals with it
            }
        }
        out
    }
    fn open_socket(&mut self, port: u16) -> bool {
        match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)) {
            Ok(s) => { let _ = s.set_broadcast(true); let _ = s.set_nonblocking(true); self.sock = Some(s); true }
            Err(_) => false,
        }
    }
}

/// This PC's address on the local network (choosing a route sends no traffic).
fn local_ips() -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for probe in ["192.168.1.1:9", "10.0.0.1:9", "172.16.0.1:9", "169.254.1.1:9"] {
        if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
            if s.connect(probe).is_ok() {
                if let Ok(SocketAddr::V4(a)) = s.local_addr() { let ip = *a.ip(); if ip.is_private() || ip.is_link_local() { let t = ip.to_string(); if !v.contains(&t) { v.push(t); } } }
            }
        }
    }
    v.truncate(3);
    v
}
/// Both PCs must run the same build, or the two simulations would drift apart.
fn build_id() -> u32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    if let Some(b) = std::env::current_exe().ok().and_then(|p| std::fs::read(p).ok()) { fnv(&mut h, &b); }
    (h ^ (h >> 32)) as u32
}
fn fighters() -> Vec<&'static Def> { let r = roster::roster(); std::iter::once(&r.player).chain(r.ladder.iter()).collect() }

impl Game {
    // ---------------------------------------------------------------- lobby
    pub fn net_open(&mut self) {
        self.net.err.clear(); self.net.status = ""; self.net.sel = 0; self.net.entry = None;
        if self.net.build == 0 { self.net.build = build_id(); }
        self.net.ips = local_ips();
        self.set_state("lan");
    }
    pub fn net_host(&mut self) {
        sfx("confirm"); self.net.err.clear();
        if !self.net.open_socket(PORT) { self.net.err = "This PC is already hosting a match in another window.".into(); return; }
        self.net.mode = Mode::Host; self.net.sel = 0; self.net.status = "WAITING FOR PLAYER 2...";
    }
    pub fn net_join(&mut self, addr: Option<IpAddr>) {
        sfx("confirm"); self.net.err.clear();
        if !self.net.open_socket(0) { self.net.err = "Could not open a network socket.".into(); return; }
        let n = &mut self.net;
        n.mode = Mode::Guest; n.sel = 0; n.direct = addr.map(|a| SocketAddr::new(a, PORT)); n.session = (now_seed() >> 12) as u32 | 1; n.find_t = 0.0;
        n.status = if addr.is_some() { "CONNECTING..." } else { "LOOKING FOR A HOST ON THIS NETWORK..." };
    }
    fn net_teardown(&mut self) {
        self.net.say_bye();
        let was_up = self.net.up;
        let n = &mut self.net;
        n.sock = None; n.peer = None; n.mode = Mode::Off; n.up = false; n.status = ""; n.direct = None; n.start_pkt.clear();
        if was_up {
            self.t += self.net.t_saved; // the menus' clock carries on from where it was
            self.versus = false; self.paused = false; self.remote = Default::default(); self.fs.clear();
            if let Some(i) = self.ladder_save.take() { self.ladder_index = i; }
            if let Some((d, s)) = self.net.saved.take() { self.settings.difficulty = d; self.settings.stage = s; }
            self.input.clear_history();
        }
    }
    fn net_leave(&mut self) { self.net_teardown(); self.net.err.clear(); sfx("back"); self.to_title(); }
    fn net_peer_left(&mut self, msg: &str) {
        self.net_teardown(); self.net.err = msg.into(); self.net.sel = 0; self.set_state("lan"); music("menu");
    }
    /// Local difficulty/stage to write to disk while a match borrows the host's.
    pub fn net_saved(&self) -> Option<&(&'static str, String)> { self.net.saved.as_ref() }

    fn lobby_items(&self) -> Vec<&'static str> { if self.net.mode != Mode::Off { vec!["CANCEL"] } else { vec!["HOST A MATCH", "JOIN A MATCH", "JOIN BY ADDRESS", "BACK"] } }
    fn lobby_act(&mut self, i: usize) {
        if self.net.mode != Mode::Off { self.net_teardown(); self.net.err.clear(); sfx("back"); return; }
        match i { 0 => self.net_host(), 1 => self.net_join(None), 2 => { self.net.err.clear(); self.net.entry = Some(String::new()); sfx("confirm"); } _ => self.net_leave() }
    }
    pub fn net_pointer(&mut self, x: f32, y: f32, click: bool) {
        if self.net.up || self.net.entry.is_some() { return; }
        for (i, (a, b, w, h)) in self.net.hits.clone().into_iter().enumerate() {
            if x >= a && x <= a + w && y >= b && y <= b + h { if self.net.sel != i { self.net.sel = i; sfx("select"); } if click { self.lobby_act(i); } return; }
        }
    }
    fn lobby_update(&mut self, dt: f32) {
        if self.net.entry.is_some() { // typing the host's address
            for k in self.input.keys.clone() {
                let name = format!("{k:?}");
                let e = self.net.entry.as_mut().unwrap();
                match k {
                    KeyCode::Escape => { self.net.entry = None; sfx("back"); return; }
                    KeyCode::Backspace => { e.pop(); }
                    KeyCode::Enter | KeyCode::NumpadEnter => {
                        if let Ok(ip) = e.trim().parse::<Ipv4Addr>() { self.net.entry = None; self.net_join(Some(IpAddr::V4(ip))); return; }
                        self.net.err = "That does not look like an address. Example: 192.168.1.20".into(); sfx("back");
                    }
                    KeyCode::Period | KeyCode::NumpadDecimal => if e.len() < 15 { e.push('.'); },
                    _ => if let Some(d) = name.strip_prefix("Digit").or(name.strip_prefix("Numpad")).filter(|d| d.len() == 1 && d.as_bytes()[0].is_ascii_digit()) { if e.len() < 15 { e.push_str(d); } },
                }
            }
            return;
        }
        let n = self.lobby_items().len();
        if self.net.sel >= n { self.net.sel = n - 1; }
        if self.input.pressed(A::Up) { self.net.sel = (self.net.sel + n - 1) % n; sfx("select"); }
        if self.input.pressed(A::Down) { self.net.sel = (self.net.sel + 1) % n; sfx("select"); }
        if self.state_t > 0.2 && (self.input.pressed(A::Confirm) || self.input.pressed(A::Punch)) { let i = self.net.sel; self.lobby_act(i); return; }
        if self.input.pressed(A::Back) { if self.net.mode != Mode::Off { self.lobby_act(0); } else { self.net_leave(); } return; }
        match self.net.mode {
            Mode::Off => {}
            Mode::Host => self.host_wait(),
            Mode::Guest => self.guest_find(dt),
        }
    }
    fn host_wait(&mut self) {
        for (b, from) in self.net.recv() {
            let mut r = Rd(&b[4..]);
            let (Some(t), Some(build), Some(ses)) = (r.u8(), r.u32(), r.u32()) else { continue };
            if t != DISCOVER && t != JOIN { continue; }
            if build != self.net.build { let p = self.net.head(BADVER, ses); self.net.send(&p, from); self.net.err = "A PC with a different version of the game tried to join. Copy this HighOffice.exe to it.".into(); continue; }
            if t == DISCOVER { let p = self.net.head(HERE, ses); self.net.send(&p, from); continue; }
            // JOIN: agree on a seed and the host's settings, then start
            let seed = now_seed(); let stage = if self.settings.stage == "random" { "ladder".to_string() } else { self.settings.stage.clone() };
            let diff = DIFFS.iter().position(|d| *d == self.settings.difficulty).unwrap_or(1) as u8;
            let mut p = self.net.head(START, ses); p.extend(seed.to_le_bytes()); p.push(diff); p.push(stage.len() as u8); p.extend(stage.as_bytes());
            self.net.peer = Some(from); self.net.session = ses; self.net.start_pkt = p.clone(); self.net.send(&p, from);
            self.net_begin(seed, DIFFS[diff as usize], stage);
            return;
        }
    }
    fn guest_find(&mut self, dt: f32) {
        self.net.find_t -= dt;
        if self.net.find_t <= 0.0 {
            self.net.find_t = 0.4; let ses = self.net.session;
            let target = self.net.peer.or(self.net.direct);
            let p = self.net.head(if target.is_some() { JOIN } else { DISCOVER }, ses);
            match target {
                Some(a) => self.net.send(&p, a),
                None => for a in [Ipv4Addr::BROADCAST, Ipv4Addr::LOCALHOST] { self.net.send(&p, SocketAddr::new(IpAddr::V4(a), PORT)); },
            }
        }
        for (b, from) in self.net.recv() {
            let mut r = Rd(&b[4..]);
            let (Some(t), Some(_), Some(ses)) = (r.u8(), r.u32(), r.u32()) else { continue };
            if ses != self.net.session { continue; }
            match t {
                HERE => if self.net.peer.is_none() { self.net.peer = Some(from); self.net.find_t = 0.0; self.net.status = "HOST FOUND. CONNECTING..."; },
                BUSY => { self.net.peer = None; self.net_teardown(); self.net.err = "That match is already full.".into(); return; }
                BADVER => { self.net.peer = None; self.net_teardown(); self.net.err = "The host runs a different version. Use the same HighOffice.exe on both PCs.".into(); return; }
                START => {
                    let (Some(seed), Some(d), Some(n)) = (r.u64(), r.u8(), r.u8()) else { continue };
                    let Some(stage) = r.take(n as usize).and_then(|s| std::str::from_utf8(s).ok()) else { continue };
                    let stage = if crate::stage::MAP_ORDER.contains(&stage) || stage == "cave" { stage.to_string() } else { "ladder".into() };
                    self.net.peer = Some(from);
                    self.net_begin(seed, DIFFS[(d as usize).min(DIFFS.len() - 1)], stage);
                    return;
                }
                _ => {}
            }
        }
    }
    /// Both sides call this with the same arguments, and from here on run identical ticks.
    fn net_begin(&mut self, seed: u64, diff: &'static str, stage: String) {
        self.net.saved = Some((self.settings.difficulty, std::mem::replace(&mut self.settings.stage, stage)));
        self.settings.difficulty = diff;
        let n = &mut self.net;
        n.up = true; n.tick = 0; n.acc = 0.0; n.clock = 0.0; n.heard = std::time::Instant::now(); n.stalled = 0.0; n.pend = 0; n.leave_t = -9.0; n.rng = seed | 1;
        n.mine = (0..DELAY).map(|_| (0, 0)).collect(); n.mine_first = 0; n.theirs = n.mine.clone(); n.sim_input = Input::default();
        n.hashes.clear(); n.last_hash = (0, 0); n.their_hash = (0, 0); n.desyncs = 0; n.resync_from = 0; n.snap.clear(); n.snap_tick = 0; n.got_snap.clear(); n.got_tick = 0;
        n.cur = [0, 1]; n.locked = [false; 2]; n.start_t = -1.0; n.t_saved = self.t; n.err.clear();
        self.t = 0.0; self.remote = Default::default(); self.fs.clear(); self.versus = false; self.paused = false; self.net_guest = false;
        if self.ladder_save.is_none() { self.ladder_save = Some(self.ladder_index); }
        self.ladder_index = 0; self.set_phase("intro"); self.controls_enabled = false; self.round_winner = 0; self.last_result = None; self.match_taken = 0.0;
        self.round = 1; self.wins = [0, 0]; self.timer = 99.0; self.hitstop = 0.0; self.slowmo = 1.0;
        self.cb = CombatS { impact_frames: true, ..Default::default() };
        self.stash.net_reset(); self.ml.net_reset(); self.cheats.open = false;
        self.net_to_select(); sfx("fight");
    }

    // ---------------------------------------------------------------- lockstep
    pub fn net_locked(&self) -> bool { self.net.up }
    pub fn net_frame(&mut self, c: &mut Ctx, dt: f32, pads: [bool; NA]) {
        self.net.clock += dt;
        let clock = self.net.clock;
        self.input.begin_frame(clock, pads); // between frames Game::input is this PC's own keyboard/pad
        let guest = self.net.mode == Mode::Guest;
        if guest && self.input.pressed(A::Back) {
            if clock - self.net.leave_t < 1.5 { self.net_leave(); self.draw_all(c); return; }
            self.net.leave_t = clock;
        }
        let mut held = self.input.held_mask(); self.net.pend |= self.input.pressed_mask();
        if let Some(s) = self.net.bot.as_mut() { (held, self.net.pend) = bot_input(s, held, self.net.pend, guest); }
        if guest { let m = !((1u16 << A::Back as u16) | (1 << A::Moves as u16)); held &= m; self.net.pend &= m; }
        if !self.net_receive() { self.draw_all(c); return; }
        if self.net.heard.elapsed().as_secs_f32() > TIMEOUT { self.net_peer_left("CONNECTION LOST: THE OTHER PC STOPPED ANSWERING."); self.draw_all(c); return; }

        self.net.acc = (self.net.acc + dt).min(0.2);
        let local = std::mem::take(&mut self.input);
        self.input = std::mem::take(&mut self.net.sim_input);
        let vis = swap_rng(self.net.rng);
        let mut steps = 0; let mut blocked = false;
        while self.net.acc >= DT - 1e-5 && steps < 6 && self.net.up {
            if self.net.stop_at.map(|s| self.net.tick >= s).unwrap_or(false) { break; }
            if self.net.theirs.is_empty() || !self.net_snap_ready() { blocked = true; break; }
            let k = (self.net.tick - self.net.mine_first) as usize;
            let (me, them) = (self.net.mine[k], self.net.theirs.pop_front().unwrap());
            self.net.mine.push_back((held, std::mem::take(&mut self.net.pend)));
            let (p1, p2) = if guest { (them, me) } else { (me, them) };
            self.net_sim_tick(p1, p2);
            self.net.acc -= DT; steps += 1;
        }
        let r = swap_rng(vis);
        if self.net.up {
            self.net.rng = r; self.net.sim_input = std::mem::replace(&mut self.input, local);
            self.net.stalled = if blocked { self.net.stalled + dt } else { 0.0 };
            if blocked { self.net.acc = self.net.acc.min(DT); }
            self.net_send_inputs();
        } else { self.input = local; self.input.clear_history(); }
        self.dt = dt;
        self.draw_all(c);
        if self.net.up { self.net_overlay(c); }
    }
    fn net_sim_tick(&mut self, p1: (u16, u16), p2: (u16, u16)) {
        self.t += DT; self.dt = DT; self.state_t += DT;
        let t = self.t;
        self.input.feed(p1.0, p1.1, t);
        self.remote.feed(p2.0, p2.1, t);
        self.sim_step(DT);
        self.remote.end_frame();
        if !self.net.up { return; }
        self.net.tick += 1;
        let tick = self.net.tick;
        if self.net.weak && self.fight_phase == "intro" { for f in &mut self.fs { f.hp = f.hp.min(140.0); } } // test: short rounds
        if self.net.mode == Mode::Guest && self.net.poke == Some(tick) { if let Some(f) = self.fs.first_mut() { f.x += 37.0; f.hp -= 25.0; } } // test: force a disagreement
        if self.net.mode == Mode::Host && self.net.resync_from > 0 && tick >= self.net.resync_from && tick % SNAP_EVERY == 0 { self.net.snap = self.snap_take(); self.net.snap_tick = tick; }
        if tick % CHECK_EVERY == 0 {
            let h = self.net_hash();
            self.net.last_hash = (tick, h); self.net.hashes.push_back((tick, h)); if self.net.hashes.len() > 16 { self.net.hashes.pop_front(); }
            if self.net.stop_at.is_some() { let hp: Vec<i32> = self.fs.iter().map(|f| f.hp as i32).collect(); let l = format!("{tick} {h:016x} {} {} {hp:?}", self.state, self.fight_phase); self.net.log.push(l); }
            self.net_compare();
        }
    }
    fn net_hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for f in &self.fs { for v in [f.x, f.y, f.hp, f.meter, f.high, f.vx, f.vy] { fnv(&mut h, &v.to_bits().to_le_bytes()); } fnv(&mut h, f.state.as_bytes()); }
        fnv(&mut h, &self.timer.to_bits().to_le_bytes()); fnv(&mut h, &rng_now().to_le_bytes()); fnv(&mut h, self.state.as_bytes()); fnv(&mut h, self.fight_phase.as_bytes());
        fnv(&mut h, &[self.wins[0] as u8, self.wins[1] as u8, self.paused as u8, self.net.cur[0] as u8, self.net.cur[1] as u8, self.stash.pickups.len() as u8, self.cb.projs.len() as u8]);
        h
    }
    fn net_compare(&mut self) {
        let (t, h) = self.net.their_hash;
        let Some(i) = self.net.hashes.iter().position(|x| x.0 == t) else { return };
        let mine = self.net.hashes[i].1;
        self.net.hashes.drain(..=i);
        if mine != h {
            self.net.desyncs += 1;
            // from a tick the guest cannot have simulated yet, it waits for the host's snapshot once a second
            if self.net.mode == Mode::Host && self.net.resync_from == 0 { self.net.resync_from = (self.net.tick + DELAY) / SNAP_EVERY * SNAP_EVERY + SNAP_EVERY; }
        }
    }
    /// Guest in re-sync mode: hold the tick after a snapshot point until the host's snapshot is in, then apply it.
    fn net_snap_ready(&mut self) -> bool {
        let (t, from) = (self.net.tick, self.net.resync_from);
        if self.net.mode != Mode::Guest || from == 0 || t < from || t % SNAP_EVERY != 0 { return true; }
        if self.net.got_tick != t { return false; }
        if !self.net.got_snap.is_empty() { let b = std::mem::take(&mut self.net.got_snap); self.snap_apply(&b); }
        true
    }
    fn snap_take(&self) -> Vec<u8> {
        let mut v = vec![];
        let name = |l: &[&str], s: &str| l.iter().position(|x| *x == s).map(|i| i as u8).unwrap_or(255);
        v.extend(rng_now().to_le_bytes()); v.push(name(&STATES, self.state)); v.push(name(&PHASES, self.fight_phase));
        for x in [self.state_t, self.phase_t, self.timer, self.hitstop, self.slowmo] { v.extend(x.to_bits().to_le_bytes()); }
        v.extend([self.round as u8, self.wins[0] as u8, self.wins[1] as u8, self.round_winner as u8, self.paused as u8, self.controls_enabled as u8, self.net.cur[0] as u8, self.net.cur[1] as u8, self.net.locked[0] as u8, self.net.locked[1] as u8]);
        v.push(self.fs.len() as u8);
        for f in &self.fs { v.push(name(&PLAIN, f.state)); for x in [f.x, f.y, f.vx, f.vy, f.hp, f.meter, f.high, f.state_t, f.stun_t, f.facing, f.kbx, f.hitstun, f.invul_t, f.cd_proj, f.cd_sum, f.cd_shield, f.max_hp, f.ex_t] { v.extend(x.to_bits().to_le_bytes()); } v.push(f.on_ground as u8); }
        self.stash.net_snap(&mut v);
        v
    }
    fn snap_apply(&mut self, b: &[u8]) -> Option<()> {
        let mut r = Rd(b);
        swap_rng(r.u64()?);
        let (st, ph) = (r.u8()? as usize, r.u8()? as usize);
        let f: Vec<f32> = (0..5).map(|_| r.f32()).collect::<Option<_>>()?;
        let i: Vec<u8> = r.take(10)?.to_vec();
        if let Some(s) = STATES.get(st) { if *s != self.state && (*s != "fight" || !self.fs.is_empty()) { self.set_state(s); } }
        if let Some(p) = PHASES.get(ph) { self.fight_phase = p; }
        self.state_t = f[0]; self.phase_t = f[1]; self.timer = f[2]; self.hitstop = f[3]; self.slowmo = f[4];
        self.round = i[0] as i32; self.wins = [i[1] as i32, i[2] as i32]; self.round_winner = i[3] as usize & 1; self.paused = i[4] != 0; self.controls_enabled = i[5] != 0;
        self.net.cur = [(i[6] as usize).min(20), (i[7] as usize).min(20)]; self.net.locked = [i[8] != 0, i[9] != 0];
        if r.u8()? as usize != self.fs.len() { return None; }
        for k in 0..self.fs.len() {
            let s = r.u8()? as usize; let v: Vec<f32> = (0..18).map(|_| r.f32()).collect::<Option<_>>()?; let og = r.u8()? != 0;
            let f = &mut self.fs[k];
            if let Some(n) = PLAIN.get(s) { if f.state != *n { f.set_state(n); } f.state_t = v[7]; }
            f.x = v[0]; f.y = v[1]; f.vx = v[2]; f.vy = v[3]; f.hp = v[4]; f.meter = v[5]; f.high = v[6]; f.stun_t = v[8]; f.facing = v[9];
            f.kbx = v[10]; f.hitstun = v[11]; f.invul_t = v[12]; f.cd_proj = v[13]; f.cd_sum = v[14]; f.cd_shield = v[15]; f.max_hp = v[16]; f.ex_t = v[17]; f.on_ground = og;
        }
        let n = r.u8()? as usize; let spawn = r.f32()?; let mut list = vec![];
        for _ in 0..n.min(24) { let id = r.u8()?; let fl = r.u8()?; let v: Vec<f32> = (0..10).map(|_| r.f32()).collect::<Option<_>>()?; list.push((id, fl, v)); }
        self.stash.net_apply(spawn, &list);
        Some(())
    }
    fn net_send_inputs(&mut self) {
        let Some(peer) = self.net.peer else { return };
        let n = &self.net;
        let mut p = n.head(INPUT, n.session);
        p.extend((n.tick + n.theirs.len() as u32).to_le_bytes()); // the next tick we need from them
        p.extend(n.mine_first.to_le_bytes());
        let (ht, h) = n.last_hash; p.extend(ht.to_le_bytes()); p.extend(h.to_le_bytes());
        p.extend(n.resync_from.to_le_bytes()); p.extend(n.snap_tick.to_le_bytes());
        let cnt = n.mine.len().min(MAX_INPUTS); p.push(cnt as u8);
        for (a, b) in n.mine.iter().take(cnt) { p.extend(a.to_le_bytes()); p.extend(b.to_le_bytes()); }
        p.extend((n.snap.len().min(1000) as u16).to_le_bytes()); p.extend(&n.snap[..n.snap.len().min(1000)]);
        self.net.send(&p, peer);
    }
    /// false = the match ended.
    fn net_receive(&mut self) -> bool {
        for (b, from) in self.net.recv() {
            let mut r = Rd(&b[4..]);
            let (Some(t), Some(_), Some(ses)) = (r.u8(), r.u32(), r.u32()) else { continue };
            if Some(from) != self.net.peer || ses != self.net.session {
                if self.net.mode == Mode::Host && (t == JOIN || t == DISCOVER) && Some(from) != self.net.peer { let p = self.net.head(BUSY, ses); self.net.send(&p, from); }
                continue;
            }
            match t {
                JOIN => { let p = self.net.start_pkt.clone(); if !p.is_empty() { self.net.send(&p, from); } } // our START got lost
                LEAVE => { let m = if self.net.mode == Mode::Host { "PLAYER 2 LEFT THE MATCH." } else { "THE HOST LEFT THE MATCH." }; self.net.peer = None; self.net_peer_left(m); return false; }
                INPUT => { self.net_on_inputs(&mut r); }
                _ => {}
            }
        }
        true
    }
    fn net_on_inputs(&mut self, r: &mut Rd) -> Option<()> {
        let (ack, first, ht, h, rs, st, cnt) = (r.u32()?, r.u32()?, r.u32()?, r.u64()?, r.u32()?, r.u32()?, r.u8()? as u32);
        let n = &mut self.net;
        n.heard = std::time::Instant::now();
        for i in 0..cnt {
            let v = (r.u16()?, r.u16()?);
            let next = n.tick + n.theirs.len() as u32;
            if first.wrapping_add(i) == next && n.theirs.len() < 600 { n.theirs.push_back(v); }
        }
        while n.mine_first < ack.min(n.tick) { n.mine.pop_front(); n.mine_first += 1; } // acknowledged and already simulated here
        if n.mode == Mode::Guest {
            if rs > 0 { n.resync_from = rs; }
            let k = r.u16()? as usize; let s = r.take(k)?;
            if st > n.got_tick { n.got_tick = st; n.got_snap = s.to_vec(); }
        }
        if ht > n.their_hash.0 { n.their_hash = (ht, h); self.net_compare(); }
        Some(())
    }

    // ---------------------------------------------------------------- character select + results (run inside ticks, on both PCs)
    pub fn net_to_select(&mut self) {
        self.net.locked = [false; 2]; self.net.start_t = -1.0;
        self.ui.prev_state = "vsselect";
        self.versus = false;
        self.set_state("vsselect"); music("menu");
    }
    fn move_cur(&mut self, i: usize, a: A) {
        if self.net.locked[i] { return; }
        let (n, c) = (21usize, self.net.cur[i]);
        let nx = match a {
            A::Left => if c % COLS == 0 { (c + COLS - 1).min(n - 1) } else { c - 1 },
            A::Right => if c % COLS == COLS - 1 || c == n - 1 { c - c % COLS } else { c + 1 },
            A::Up => if c >= COLS { c - COLS } else { c },
            _ => if c + COLS < n { c + COLS } else { c },
        };
        if nx != c { self.net.cur[i] = nx; sfx("select"); }
    }
    /// P1 backed out: the host goes to the title, the guest is told.
    fn p1_quits(&mut self) { if self.net.mode == Mode::Host { self.net_leave(); } else { self.net.peer = None; self.net_peer_left("THE HOST LEFT THE MATCH."); } }
    fn select_tick(&mut self) {
        for i in 0..2 {
            let pr = |g: &Game, a: A| if i == 0 { g.input.pressed(a) } else { g.remote.pressed(a) };
            for a in [A::Left, A::Right, A::Up, A::Down] { if pr(self, a) { self.move_cur(i, a); } }
            if (pr(self, A::Confirm) || pr(self, A::Punch)) && !self.net.locked[i] { self.net.locked[i] = true; sfx("confirm"); }
            else if i == 1 && (pr(self, A::Block) || pr(self, A::Kick)) && self.net.locked[1] { self.net.locked[1] = false; sfx("back"); }
        }
        if self.input.pressed(A::Back) { if self.net.locked[0] { self.net.locked[0] = false; sfx("back"); } else { self.p1_quits(); return; } }
        if self.net.locked == [true, true] {
            if self.net.start_t < 0.0 { self.net.start_t = self.t; }
            else if self.t - self.net.start_t > 0.8 { self.net.start_t = -1.0; let l = fighters(); let [a, b] = self.net.cur; self.start_versus(l[a], l[b]); }
        } else { self.net.start_t = -1.0; }
    }
    fn result_tick(&mut self) {
        if self.state_t < 0.5 { return; }
        if self.input.pressed(A::Confirm) || self.remote.pressed(A::Confirm) { sfx("confirm"); self.net_to_select(); }
        else if self.input.pressed(A::Back) { self.p1_quits(); }
    }
    pub fn net_tick(&mut self, _dt: f32) { if self.net.up && self.state == "fight" && self.versus && self.remote.pressed(A::Pause) { self.toggle_pause(); } }
    pub fn net_owns(&self) -> bool { matches!(self.state, "lan" | "vsselect" | "vsresult") }
    pub fn net_update(&mut self, dt: f32) { match self.state { "lan" => self.lobby_update(dt), "vsselect" => self.select_tick(), "vsresult" => self.result_tick(), _ => {} } }
    pub fn net_end_frame(&mut self) { self.remote.end_frame(); }

    // ---------------------------------------------------------------- drawing
    fn net_bg(&self, c: &mut Ctx) {
        c.fill_style(lin(0.0, 0.0, 0.0, H).stop(0.0, "#120a1f").stop(1.0, "#05060a")); c.fill_rect(0.0, 0.0, W, H);
        c.global_alpha(0.08); c.stroke_style(PINK); c.line_width(1.0);
        let mut x = (self.t * 30.0) % 64.0 - 64.0; while x < W { c.begin_path(); c.move_to(x, 0.0); c.line_to(x + 200.0, H); c.stroke(); x += 64.0; }
        c.global_alpha(1.0);
    }
    pub fn net_draw(&mut self, c: &mut Ctx) { match self.state { "lan" => self.draw_lobby(c), "vsselect" => self.draw_select(c), _ => self.draw_vsresult(c) } }
    fn draw_lobby(&mut self, c: &mut Ctx) {
        self.net_bg(c);
        text(c, "LAN 2-PLAYER", W / 2.0, 104.0, "54px Bungee", GREEN);
        text(c, "Two PCs on the same Wi-Fi or network, each running this game. One hosts, the other joins.", W / 2.0, 156.0, "18px Arial", "#cfd3da");
        let ip = if self.net.ips.is_empty() { "not connected to a network".to_string() } else { self.net.ips.join("   or   ") };
        text(c, &format!("THIS PC'S ADDRESS:  {ip}"), W / 2.0, 204.0, "20px Bungee", PINK);
        text(c, "The first time you host, Windows may ask about the firewall: allow the game on private networks.", W / 2.0, 238.0, "16px Arial", "#9aa3ad");
        if !self.net.status.is_empty() { text(c, self.net.status, W / 2.0, 300.0, "26px Bungee", GREEN); }
        if !self.net.err.is_empty() { let e = self.net.err.clone(); text(c, &e, W / 2.0, 346.0, "19px Arial", "#ff6a6a"); }
        self.net.hits.clear();
        if let Some(e) = self.net.entry.clone() {
            text(c, "TYPE THE HOST'S ADDRESS, THEN ENTER  •  ESC CANCELS", W / 2.0, 410.0, "18px Arial", ORANGE);
            c.fill_style("rgba(57,255,106,0.12)"); c.fill_rect(W / 2.0 - 220.0, 440.0, 440.0, 60.0); c.stroke_style(GREEN); c.line_width(3.0); c.stroke_rect(W / 2.0 - 220.0, 440.0, 440.0, 60.0);
            let caret = if (self.t * 2.0) as i32 % 2 == 0 { "_" } else { " " };
            text(c, &format!("{e}{caret}"), W / 2.0, 470.0, "28px Bungee", "#ffffff");
            return;
        }
        for (i, l) in self.lobby_items().iter().enumerate() {
            let y = 420.0 + i as f32 * 62.0; let on = i == self.net.sel;
            c.fill_style(if on { "rgba(57,255,106,0.18)" } else { "rgba(255,255,255,0.05)" }); c.fill_rect(W / 2.0 - 220.0, y - 24.0, 440.0, 48.0);
            if on { c.stroke_style(GREEN); c.line_width(3.0); c.stroke_rect(W / 2.0 - 220.0, y - 24.0, 440.0, 48.0); }
            text(c, l, W / 2.0, y, "24px Bungee", if on { "#ffffff" } else { "#aab0bb" });
            self.net.hits.push((W / 2.0 - 220.0, y - 24.0, 440.0, 48.0));
        }
    }
    fn draw_select(&mut self, c: &mut Ctx) {
        self.net_bg(c);
        text(c, "LAN VERSUS: PICK YOUR FIGHTER", W / 2.0, 52.0, "34px Bungee", GREEN);
        text(c, if self.net.mode == Mode::Guest { "YOU ARE PLAYER 2 (PINK)   •   ARROWS/WASD + ENTER   •   K UNPICKS   •   ESC TWICE LEAVES" } else { "YOU ARE PLAYER 1 (GREEN)   •   ARROWS/WASD + ENTER   •   ESC UNPICKS / LEAVES" }, W / 2.0, 90.0, "15px Arial", "#aab0bb");
        let (s, gap) = (112.0, 10.0); let x0 = (W - (COLS as f32 * s + (COLS as f32 - 1.0) * gap)) / 2.0; let y0 = 118.0;
        let l = fighters();
        for (i, d) in l.iter().enumerate() {
            let (x, y) = (x0 + (i % COLS) as f32 * (s + gap), y0 + (i / COLS) as f32 * (s + gap));
            c.fill_style("#1a1c24"); c.fill_rect(x, y, s, s);
            roster::draw_portrait(c, d, x, y, s, 1.0, self.t);
            for p in 0..2 {
                if self.net.cur[p] != i { continue; }
                let col = if p == 1 { PINK } else { GREEN }; let o = if p == 1 { 4.0 } else { -2.0 };
                c.stroke_style(col); c.line_width(if self.net.locked[p] { 7.0 } else { 4.0 }); c.stroke_rect(x + o, y + o, s - o * 2.0, s - o * 2.0);
                text(c, if p == 1 { "P2" } else { "P1" }, x + if p == 1 { s - 16.0 } else { 16.0 }, y + 14.0, "14px Bungee", col);
            }
        }
        for p in 0..2 {
            let d = l[self.net.cur[p]]; let x = if p == 1 { W - 250.0 } else { 250.0 }; let col = if p == 1 { PINK } else { GREEN }; let lk = self.net.locked[p];
            roster::draw_fighter(c, d, if lk { "victory" } else { "idle" }, 0.5, self.t, x, 690.0, 0.62, if p == 1 { -1.0 } else { 1.0 }, &DrawOpts::default());
            text(c, if p == 1 { "PLAYER 2" } else { "PLAYER 1" }, x, 498.0, "18px Bungee", col);
            text(c, &d.name.to_uppercase(), x, 524.0, "16px Bungee", "#ffffff");
            text(c, if lk { "READY!" } else { "CHOOSING..." }, x, 548.0, "15px Arial", if lk { col } else { "#aab0bb" });
        }
        if self.net.locked == [true, true] { text(c, "FIGHT!", W / 2.0, 600.0, "60px Bungee", ORANGE); } else { text(c, "VS", W / 2.0, 600.0, "60px Bungee", "#ffffff"); }
    }
    fn draw_vsresult(&mut self, c: &mut Ctx) {
        self.net_bg(c);
        let p2 = self.last_result.map(|r| r.winner == 2).unwrap_or(false); let col = if p2 { PINK } else { GREEN };
        let name = self.fs.get(p2 as usize).map(|f| f.def);
        if let Some(d) = name {
            roster::draw_fighter(c, d, "victory", 0.5, self.t, W / 2.0, 640.0, 0.9, if p2 { -1.0 } else { 1.0 }, &DrawOpts::default());
            text(c, &d.name.to_uppercase(), W / 2.0, 170.0, "26px Bungee", "#ffffff");
        }
        text(c, if p2 { "PLAYER 2 WINS" } else { "PLAYER 1 WINS" }, W / 2.0, 110.0, "64px Bungee", col);
        text(c, if self.net.mode == Mode::Guest { "ENTER (EITHER PLAYER): REMATCH   •   ESC TWICE: LEAVE" } else { "ENTER (EITHER PLAYER): REMATCH   •   ESC: QUIT TO TITLE" }, W / 2.0, 690.0, "18px Arial", "#cfd3da");
    }
    fn net_overlay(&mut self, c: &mut Ctx) {
        c.reset_transform(); c.global_alpha(1.0);
        let guest = self.net.mode == Mode::Guest;
        let chip = |c: &mut Ctx, s: &str, y: f32, col: &str| { c.font("600 15px Arial"); let w = c.measure(s) + 28.0; c.fill_style("rgba(7,8,11,0.78)"); c.fill_rect(W / 2.0 - w / 2.0, y - 15.0, w, 30.0); text(c, s, W / 2.0, y, "600 15px Arial", col); };
        if self.net.stalled > 0.6 { chip(c, "WAITING FOR THE OTHER PC...", 360.0, ORANGE); }
        if guest && self.net.clock - self.net.leave_t < 1.5 { chip(c, "PRESS ESC AGAIN TO LEAVE THE MATCH", 700.0, ORANGE); }
        else if guest && self.state == "fight" && self.paused { chip(c, "PLAYER 1 CONTROLS THE PAUSE MENU  •  P RESUMES", 700.0, "#dfe3ea"); }
        else if guest && self.state == "fight" && self.round == 1 && self.fight_phase == "intro" { chip(c, "YOU ARE PLAYER 2 (RIGHT SIDE)  •  ESC TWICE TO LEAVE", 560.0, PINK); }
    }
}
fn text(c: &mut Ctx, s: &str, x: f32, y: f32, f: &str, col: &str) { c.font(f); c.text_align("center"); c.text_baseline("middle"); c.fill_style(col); c.fill_text(s, x, y); }

/// Random button mashing for automated lockstep tests (its own generator: never touches the game's).
fn bot_input(s: &mut u64, held: u16, pend: u16, guest: bool) -> (u16, u16) {
    let r = xs(s); let mut h = held; let mut p = pend;
    let bit = |a: A| 1u16 << a as u16;
    let hold = [A::Left, A::Right, A::Right, A::Left, A::Down, A::Block, A::Up];
    if (r >> 8) % 100 < 55 { h |= bit(hold[((r >> 16) % 7) as usize]); }
    if (r >> 24) % 100 < 14 {
        let l = [A::Punch, A::Kick, A::Punch, A::Special, A::Super, A::Stash, A::Throw, A::Up, A::Left, A::Right, A::Down, A::Confirm, A::Block, A::Taunt];
        let a = l[((r >> 32) % 14) as usize]; p |= bit(a); h |= bit(a);
    }
    if (r >> 44) % 4000 == 0 { p |= bit(if guest { A::Pause } else if (r >> 60) & 1 == 0 { A::Moves } else { A::Pause }); }
    (h, p)
}
