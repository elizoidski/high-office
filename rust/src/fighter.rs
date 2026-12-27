// HIGH OFFICE — fighter data: frame data table, the Fighter struct, projectiles, FX records and the
// AI controller's state. Behaviour lives in combat.rs (impl Game), drawing in combat_draw.rs.
use std::collections::{HashMap, VecDeque};

use femtovg::Color;

use crate::anim;
use crate::gfx::*;
use crate::input::A;
use crate::roster::{Def, Special, Stats, SuperDef};
use crate::stash::Buff;

// ================================================================ constants
pub const GRAV: f32 = 2600.0;
pub const GRAV_LAUNCH: f32 = 2250.0;
pub const JUMP_V: f32 = -1050.0;
pub const JUMP_VX: f32 = 330.0;
pub const WALK: f32 = 300.0;
pub const BUF: f32 = 0.2;
/// Running (dash, then keep holding forward) as a multiple of walking speed.
pub const RUN: f32 = 1.6;
/// Dash cancels allowed in one combo (each costs meter).
pub const DASH_CANCELS: i32 = 2;
pub const JUGGLE_MAX: i32 = 11;
pub const EDGE: f32 = 60.0;
pub const MAX_APART: f32 = 1000.0;
pub const PUSH_W: f32 = 36.0;
pub const EX_COST: f32 = 34.0;
pub const BREAK_COST: f32 = 50.0;
pub const DASH_CANCEL: f32 = 15.0;
pub const PARRY_WIN: f32 = 0.14;
pub const CHARGE_MIN: f32 = 0.3;
pub const CHARGE_MAX: f32 = 0.95;
pub const TRICK_WINDOW: f32 = 2.2;
pub const TAUNTS: [&str; 5] = ["PUFF PUFF PASS!", "STAY LIFTED!", "COME GET SOME!", "TOO EASY!", "PASS THE LIGHTER!"];
pub const POW: [&str; 7] = ["POW!", "BAM!", "WHAM!", "THWACK!", "BONK!", "KAPOW!", "SMACK!"];

// ================================================================ frame data
/// s = startup, a = active, r = recovery (seconds). bx = hitbox [forward, yTop, w, h], ext = hurtbox limb extension.
#[derive(Debug)]
pub struct AtkD {
    pub name: &'static str, pub pose: &'static str, pub s: f32, pub a: f32, pub r: f32, pub dmg: f32, pub bx: [f32; 4], pub ext: f32,
    pub lvl: &'static str, pub hs: f32, pub bs: f32, pub kb: f32, pub knock: f32, pub launch: f32, pub str_: f32, pub step: f32,
    pub aerial: bool, pub spike: bool, pub otg: bool, pub multi: f32, pub hits: i32, pub cancel: &'static [&'static str],
}
impl AtkD {
    pub fn total(&self) -> f32 { self.s + self.a + self.r }
    pub fn can(&self, m: &str) -> bool { self.cancel.contains(&m) }
}
#[allow(clippy::too_many_arguments)]
const fn k(name: &'static str, pose: &'static str, s: f32, a: f32, r: f32, dmg: f32, bx: [f32; 4], ext: f32, lvl: &'static str,
           hs: f32, bs: f32, kb: f32, str_: f32, step: f32, cancel: &'static [&'static str]) -> AtkD {
    AtkD { name, pose, s, a, r, dmg, bx, ext, lvl, hs, bs, kb, knock: 0.0, launch: 0.0, str_, step, aerial: false, spike: false, otg: false,
        multi: 0.0, hits: 0, cancel }
}
const SS: &[&str] = &["special", "super"];
pub static ATK: [AtkD; 28] = [
    k("punch", "punch", 0.067, 0.05, 0.13, 40.0, [20.0, -195.0, 100.0, 55.0], 45.0, "mid", 0.26, 0.14, 170.0, 0.3, 0.0,
      &["punch", "kick", "flurry", "heavy", "sweep", "fpunch", "bpunch", "axe", "roundhouse", "special", "super"]),
    k("kick", "kick", 0.117, 0.067, 0.2, 55.0, [25.0, -145.0, 130.0, 55.0], 60.0, "mid", 0.32, 0.2, 240.0, 0.5, 120.0,
      &["heavy", "sweep", "roundhouse", "axe", "elbow", "fpunch", "bpunch", "special", "super"]),
    k("fpunch", "punch", 0.1, 0.06, 0.17, 50.0, [25.0, -195.0, 110.0, 55.0], 50.0, "mid", 0.3, 0.16, 150.0, 0.45, 300.0,
      &["punch", "kick", "heavy", "sweep", "fpunch2", "axe", "roundhouse", "special", "super"]),
    k("bpunch", "heavy", 0.1, 0.08, 0.24, 60.0, [0.0, -300.0, 100.0, 170.0], 30.0, "mid", 0.36, 0.18, 190.0, 0.6, 0.0,
      &["kick", "roundhouse", "heavy", "fpunch", "axe", "special", "super"]),
    AtkD { knock: -360.0, ..k("axe", "kick", 0.24, 0.07, 0.22, 68.0, [20.0, -205.0, 125.0, 120.0], 55.0, "overhead", 0.42, 0.2, 160.0, 0.75, 90.0, &["heavy", "special", "super"]) },
    k("roundhouse", "kick", 0.15, 0.08, 0.3, 72.0, [20.0, -205.0, 155.0, 75.0], 75.0, "mid", 0.48, 0.24, 560.0, 0.8, 40.0, &["tornado", "special", "super"]),
    AtkD { aerial: true, ..k("airp", "punch", 0.05, 0.18, 0.05, 45.0, [10.0, -210.0, 105.0, 75.0], 25.0, "overhead", 0.3, 0.16, 160.0, 0.45, 0.0,
      &["air", "airp2", "spike", "moonsault"]) },
    AtkD { aerial: true, ..k("airp2", "heavy", 0.05, 0.12, 0.07, 42.0, [5.0, -235.0, 110.0, 95.0], 25.0, "overhead", 0.32, 0.16, 110.0, 0.5, 0.0,
      &["air", "spike", "moonsault"]) },
    AtkD { aerial: true, knock: -260.0, ..k("airspin", "kick", 0.07, 0.12, 0.12, 66.0, [0.0, -200.0, 160.0, 110.0], 60.0, "overhead", 0.45, 0.22, 560.0, 0.9, 0.0, &[]) },
    AtkD { aerial: true, spike: true, knock: -300.0, ..k("spike", "kick", 0.08, 0.12, 0.14, 70.0, [-10.0, -190.0, 140.0, 170.0], 40.0, "overhead", 0.45, 0.22, 120.0, 0.95, 0.0, &[]) },
    k("fpunch2", "heavy", 0.08, 0.07, 0.19, 48.0, [20.0, -215.0, 115.0, 80.0], 50.0, "mid", 0.34, 0.18, 130.0, 0.55, 280.0, &["rushfin", "backfist", "heavy", "roundhouse", "special", "super"]),
    AtkD { knock: -430.0, ..k("rushfin", "kick", 0.11, 0.08, 0.3, 74.0, [20.0, -210.0, 165.0, 90.0], 70.0, "mid", 0.5, 0.26, 640.0, 0.95, 220.0, SS) },
    AtkD { aerial: true, knock: -300.0, ..k("dive", "air", 0.06, 0.8, 0.04, 70.0, [-5.0, -115.0, 115.0, 110.0], 30.0, "overhead", 0.4, 0.2, 240.0, 0.7, 0.0, &[]) },
    AtkD { launch: -1000.0, ..k("heavy", "heavy", 0.133, 0.083, 0.37, 90.0, [10.0, -265.0, 92.0, 175.0], 35.0, "mid", 0.5, 0.26, 120.0, 0.9, 60.0, SS) },
    AtkD { knock: -330.0, ..k("sweep", "crouchPunch", 0.15, 0.067, 0.33, 55.0, [10.0, -52.0, 150.0, 52.0], 70.0, "low", 0.5, 0.24, 120.0, 0.7, 0.0, &["special", "super", "lowrise"]) },
    AtkD { aerial: true, ..k("air", "air", 0.067, 0.3, 0.05, 60.0, [-10.0, -130.0, 110.0, 100.0], 30.0, "overhead", 0.36, 0.2, 200.0, 0.6, 0.0,
      &["airspin", "airp2", "spike", "moonsault"]) },
    AtkD { knock: -340.0, ..k("slide", "air", 0.07, 0.24, 0.26, 62.0, [0.0, -70.0, 150.0, 70.0], 70.0, "low", 0.45, 0.22, 160.0, 0.75, 760.0, &["heavy", "special", "super"]) },
    AtkD { knock: -380.0, ..k("haymaker", "punch", 0.09, 0.09, 0.36, 92.0, [15.0, -215.0, 140.0, 80.0], 60.0, "mid", 0.5, 0.3, 700.0, 1.0, 320.0, SS) },
    AtkD { multi: 0.085, hits: 4, ..k("flurry", "punch", 0.06, 0.34, 0.2, 17.0, [20.0, -210.0, 120.0, 80.0], 50.0, "mid", 0.26, 0.12, 35.0, 0.35, 30.0, &["cannon", "special", "super"]) },
    AtkD { launch: -950.0, ..k("tornado", "kick", 0.1, 0.12, 0.3, 60.0, [-20.0, -260.0, 170.0, 190.0], 60.0, "mid", 0.45, 0.24, 140.0, 0.9, 120.0, SS) },
    AtkD { knock: -260.0, ..k("shoulder", "punch", 0.06, 0.12, 0.3, 58.0, [5.0, -220.0, 110.0, 150.0], 40.0, "mid", 0.45, 0.24, 820.0, 0.85, 620.0, SS) },
    AtkD { launch: -900.0, ..k("lowrise", "kick", 0.07, 0.12, 0.3, 46.0, [0.0, -150.0, 140.0, 150.0], 50.0, "low", 0.4, 0.22, 90.0, 0.8, 60.0, SS) },
    AtkD { aerial: true, knock: -720.0, ..k("moonsault", "kick", 0.06, 0.14, 0.1, 52.0, [-40.0, -270.0, 150.0, 150.0], 40.0, "overhead", 0.4, 0.2, 80.0, 0.8, 0.0, &[]) },
    AtkD { otg: true, knock: -500.0, ..k("stomp", "kick", 0.09, 0.1, 0.26, 38.0, [0.0, -80.0, 135.0, 80.0], 40.0, "low", 0.4, 0.2, 60.0, 0.7, 40.0, &["heavy", "special", "super"]) },
    // string follow-ups: K > J elbow > K rising knee (launches), → J J J spinning backfist, J J J J > J double palm (wall bounce)
    k("elbow", "punch", 0.075, 0.06, 0.17, 46.0, [10.0, -215.0, 105.0, 90.0], 40.0, "mid", 0.32, 0.17, 120.0, 0.5, 210.0,
      &["knee", "heavy", "sweep", "roundhouse", "special", "super"]),
    AtkD { launch: -900.0, ..k("knee", "kick", 0.09, 0.09, 0.3, 58.0, [5.0, -235.0, 105.0, 150.0], 40.0, "mid", 0.45, 0.24, 110.0, 0.85, 180.0, SS) },
    AtkD { knock: -330.0, ..k("backfist", "heavy", 0.12, 0.09, 0.3, 72.0, [-5.0, -230.0, 165.0, 85.0], 65.0, "mid", 0.5, 0.26, 600.0, 0.95, 200.0, SS) },
    AtkD { knock: -360.0, ..k("cannon", "punch", 0.13, 0.09, 0.34, 70.0, [15.0, -215.0, 135.0, 95.0], 60.0, "mid", 0.5, 0.28, 860.0, 1.0, 180.0, SS) },
];
pub fn atk(name: &str) -> Option<&'static AtkD> { ATK.iter().find(|d| d.name == name) }
/// One bit per move (normals, then special / super / throw / anything else): used for "once per string" and for combo variety.
pub fn move_bit(state: &str) -> u64 {
    let i = ATK.iter().position(|d| d.name == state).unwrap_or(match state { "special" => 40, "super" => 41, "throw" => 42, "stash" => 43, _ => 44 });
    1u64 << i
}
/// Button strings that keep going even when the first hit misses, so mashing in front of someone never feels stuck.
pub fn flows_on_whiff(from: &str, to: &str) -> bool {
    matches!((from, to), ("punch", "punch" | "kick" | "flurry") | ("kick", "roundhouse" | "elbow") | ("fpunch", "fpunch2" | "kick") | ("fpunch2", "rushfin" | "backfist") | ("elbow", "knee"))
}
/// Combo rank from its style points: (letter, call-out, colour).
pub fn combo_rank(style: f32) -> (&'static str, &'static str, &'static str) {
    const R: [(f32, &str, &str, &str); 7] = [(330.0, "SSS", "STRATOSPHERE", "#ff2bd6"), (250.0, "SS", "SKY HIGH", "#ff5ae0"), (185.0, "S", "SMOKED", "#ffd34d"),
        (130.0, "A", "BLAZED", "#ffb347"), (85.0, "B", "BAKED", "#39ff6a"), (45.0, "C", "CLOUDY", "#7fe9ff"), (0.0, "D", "DRY", "#cfd3da")];
    let r = R.iter().find(|r| style >= r.0).unwrap_or(&R[6]);
    (r.1, r.2, r.3)
}
pub fn is_atk_state(s: &str) -> bool { atk(s).is_some() }

pub fn is_free(s: &str) -> bool { matches!(s, "idle" | "walk" | "crouch" | "block" | "crouchBlock") }
pub fn is_victim(s: &str) -> bool { matches!(s, "hit" | "launched" | "down" | "ko" | "dizzy" | "stunned" | "greenout") }
pub fn is_nohit(s: &str) -> bool { matches!(s, "down" | "wakeup" | "ko" | "greenout" | "victory" | "sit") }
pub fn is_face(s: &str) -> bool {
    matches!(s, "idle" | "walk" | "crouch" | "block" | "crouchBlock" | "land" | "wakeup" | "dizzy" | "stunned" | "stash" | "blockstun" | "intro" | "taunt")
}
pub fn is_crouchy(s: &str) -> bool { matches!(s, "crouch" | "crouchBlock" | "sweep" | "land" | "wakeup" | "roll" | "slide") }
pub fn is_dmg_sp(s: &str) -> bool { matches!(s, "dash" | "uppercut" | "slam" | "teleport" | "beam" | "grab") }
pub fn shape_wh(s: &str) -> Option<[f32; 2]> {
    Some(match s {
        "orb" => [52.0, 52.0], "doc" => [46.0, 58.0], "coin" => [44.0, 44.0], "bus" => [130.0, 64.0], "rocket" => [104.0, 36.0],
        "card" => [44.0, 60.0], "wave" => [44.0, 112.0], "crate" => [62.0, 62.0], "spirit" => [120.0, 70.0], _ => return None,
    })
}
pub fn pref(style: &str) -> [f32; 2] {
    match style { "zoner" => [380.0, 620.0], "rushdown" => [70.0, 135.0], "grappler" => [75.0, 140.0], _ => [130.0, 250.0] }
}
fn intern_sp_type(t: &str) -> &'static str {
    match t { "dash" => "dash", "uppercut" => "uppercut", "slam" => "slam", "teleport" => "teleport", "beam" => "beam",
        "shield" => "shield", "grab" => "grab", "summon" => "summon", _ => "projectile" }
}

/// A fighter's special, normalised (combat.js normSpecial).
#[derive(Clone, Debug)]
pub struct SpDef { pub kind: &'static str, pub name: String, pub label: String, pub shape: &'static str, pub color: &'static str, pub dmg: f32, pub speed: f32 }
pub fn norm_special(s: Option<&Special>, i: usize) -> SpDef {
    let d = if i == 1 { SpDef { kind: "dash", name: "Rush Hour".into(), label: "RUSH".into(), shape: "orb", color: "#ffb347", dmg: 90.0, speed: 620.0 } }
        else { SpDef { kind: "projectile", name: "Policy Paper".into(), label: "POLICY".into(), shape: "doc", color: "#39ff6a", dmg: 70.0, speed: 620.0 } };
    let Some(s) = s else { return d };
    let kind = intern_sp_type(s.kind);
    let name = if !s.name.is_empty() { s.name.to_string() } else if !s.label.is_empty() { s.label.to_string() } else { d.name.clone() };
    let label = if !s.label.is_empty() { s.label.to_string() } else if !s.name.is_empty() { s.name.to_string() } else { d.label.clone() }.to_uppercase();
    let color = if s.color.is_empty() { d.color } else { s.color };
    let dmg = clamp(if s.dmg.is_finite() { s.dmg } else if kind == "shield" { 0.0 } else { 90.0 }, 0.0, 400.0);
    let mut shape = if shape_wh(s.shape).is_some() { s.shape } else { "orb" };
    if kind == "summon" && shape_wh(s.shape).is_none() { shape = "crate"; }
    let speed = clamp(if s.speed.is_finite() && s.speed > 0.0 { s.speed } else { 620.0 }, 250.0, 1400.0);
    SpDef { kind, name, label, shape, color, dmg, speed }
}

// ================================================================ hit parameters
#[derive(Clone, Copy, Debug)]
pub struct HitP {
    pub dmg: f32, pub fixed: Option<f32>, pub lvl: &'static str, pub hs: f32, pub bs: f32, pub kb: f32, pub launch: f32, pub knock: f32,
    pub str_: f32, pub color: Option<&'static str>, pub guard_break: bool, pub spike: bool, pub otg: bool, pub unarmorable: bool,
    pub no_meter: bool, pub hold: bool,
}
impl Default for HitP {
    fn default() -> Self {
        HitP { dmg: 50.0, fixed: None, lvl: "mid", hs: 0.3, bs: 0.16, kb: 180.0, launch: 0.0, knock: 0.0, str_: 0.5, color: None,
            guard_break: false, spike: false, otg: false, unarmorable: false, no_meter: false, hold: false }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitR { Miss, Block, Armor, Hit, Dodge, Parry }

#[derive(Clone, Copy, Debug)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub fn overlap(a: Rect, b: Rect) -> bool { a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y }

// ================================================================ per-move state
#[derive(Clone, Debug)]
pub struct AtkS { pub name: &'static str, pub d: &'static AtkD, pub total: f32, pub hit: bool, pub connected: bool, pub ender: bool,
    pub whoosh: bool, pub charge: f32, pub mh: i32, pub mh_t: f32, pub id: u64 }
#[derive(Clone, Debug)]
pub struct SpS {
    pub d: SpDef, pub kind: &'static str, pub t: f32, pub hit: bool, pub fired: bool, pub box_def: Option<[f32; 4]>, pub params: Option<HitP>,
    pub ex: bool, pub armor: bool, pub stop_t: Option<f32>, pub blocked: bool, pub dashing: bool, pub jumped: bool, pub landed: bool,
    pub land_t: f32, pub diving: bool, pub moved: bool, pub beam_on: bool, pub tick: i32, pub grabbed: bool, pub g_t: f32, pub thrown: bool,
    pub id: u64,
}
#[derive(Clone, Debug)]
pub struct SupS { pub phase: &'static str, pub t: f32, pub idx: usize, pub total: f32, pub victim: bool }
#[derive(Clone, Debug)]
pub struct Thr { pub grabbed: bool, pub back: bool, pub thrown: bool, pub g_t: f32 }
#[derive(Clone, Copy, Debug)]
pub struct BufE { pub t: f32, pub dn: bool, pub fw: bool, pub bk: bool, pub blk: bool }
#[derive(Clone, Copy, Debug)]
pub struct TrailE { pub x: f32, pub y: f32, pub pose: &'static str, pub pt: f32, pub facing: f32, pub sz: f32 }
/// Finisher transform (squash, melt, inflate, sink...)
#[derive(Clone, Copy, Debug)]
pub struct FxT { pub sx: f32, pub sy: f32, pub rot: f32, pub dx: f32, pub dy: f32, pub alpha: f32, pub clip_y: Option<f32>, pub tint: [f32; 4] }
impl Default for FxT { fn default() -> Self { FxT { sx: 1.0, sy: 1.0, rot: 0.0, dx: 0.0, dy: 0.0, alpha: 1.0, clip_y: None, tint: [0.0; 4] } } }

/// Buffered actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B { Punch, Kick, Special, Super, Stash, Up, Block, Throw, Taunt, DashF, DashB }
pub const NB: usize = 11;
pub fn buf_of(a: A) -> Option<B> {
    Some(match a {
        A::Punch => B::Punch, A::Kick => B::Kick, A::Special => B::Special, A::Super => B::Super, A::Stash => B::Stash, A::Up => B::Up,
        A::Block => B::Block, A::Throw => B::Throw, A::Taunt => B::Taunt, _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctrl { None, Local, Peer, Ai }

// ================================================================ AI
#[derive(Clone, Copy, Debug)]
pub struct Diff { pub lv: f32, pub k_max: f32, pub hp: f32, pub dmg: f32 }
pub fn difficulty(name: &str) -> Diff {
    match name {
        "easy" => Diff { lv: -7.0, k_max: 0.75, hp: 0.8, dmg: 0.7 },
        "hard" => Diff { lv: 5.0, k_max: 1.0, hp: 1.12, dmg: 1.15 },
        "nightmare" => Diff { lv: 19.0, k_max: 1.12, hp: 1.3, dmg: 1.3 },
        _ => Diff { lv: 0.0, k_max: 1.0, hp: 1.0, dmg: 1.0 },
    }
}
#[derive(Clone, Debug)]
pub struct Plan { pub steps: Vec<&'static str>, pub i: usize, pub t: f32, pub pending: bool, pub pend_act: u64, pub pend_t: f32 }
pub fn mk_plan(steps: Vec<&'static str>) -> Plan { Plan { steps, i: 0, t: 0.0, pending: false, pend_act: 0, pend_t: 0.0 } }
#[derive(Clone, Copy, Debug)]
pub struct Mem { pub t: f32, pub x: f32, pub y: f32, pub on_ground: bool, pub act_id: u64, pub jump_id: u64, pub threat: bool, pub lvl: &'static str, pub recov: bool }
#[derive(Clone, Debug, Default)]
pub struct Ai {
    pub k: f32, pub reaction: f32, pub block_chance: f32, pub aggro: f32, pub combo_len: i32, pub special_rate: f32, pub anti_air: f32,
    pub stash_rate: f32, pub hit_confirm: bool,
    pub held: [bool; crate::input::NA], pub press: [bool; crate::input::NA],
    pub mem: VecDeque<Mem>, pub plan: Option<Plan>, pub mode: &'static str, pub mode_t: f32, pub think_t: f32, pub block_t: f32,
    pub block_low: bool, pub last_threat: u64, pub last_aa: u64, pub last_punish: u64, pub pseen: HashMap<u64, f32>, pub walk: f32,
    pub wait: f32, pub target_x: f32, pub proj_incoming: bool,
}
impl Ai {
    pub fn new(level: i32, diff: &str) -> Ai {
        let mut a = Ai::default();
        a.set_level(level, diff);
        a.reset();
        a
    }
    pub fn set_level(&mut self, lv: i32, diff: &str) {
        let d = difficulty(diff);
        let k = clamp((lv as f32 + d.lv) / 19.0, 0.0, d.k_max);
        self.k = k;
        self.reaction = (0.55 - 0.47 * k).max(0.05);
        self.block_chance = (0.10 + 0.75 * k).min(0.95);
        self.aggro = 0.22 + 0.6 * k;
        self.combo_len = 1 + (3.0 * k).round() as i32;
        self.special_rate = 0.12 + 0.55 * k;
        self.anti_air = 0.05 + 0.8 * k;
        self.stash_rate = 0.10 + 0.45 * k;
        self.hit_confirm = k >= 0.45;
    }
    pub fn reset(&mut self) {
        self.held = Default::default(); self.press = Default::default(); self.mem.clear(); self.plan = None; self.mode = "neutral"; self.mode_t = 0.0;
        self.think_t = 0.3; self.block_t = 0.0; self.block_low = false; self.last_threat = u64::MAX; self.last_aa = u64::MAX; self.last_punish = u64::MAX;
        self.pseen.clear(); self.walk = 0.0; self.wait = 0.4; self.target_x = 0.0; self.proj_incoming = false;
    }
    pub fn on_hit(&mut self) {
        self.plan = None;
        if self.mode == "antiair" || self.mode == "stash" { self.mode = "neutral"; }
    }
    pub fn end_plan(&mut self) { self.plan = None; self.wait = 0.08 + (1.0 - self.aggro) * 0.7 * rnd(); }
}

// ================================================================ projectiles & FX
#[derive(Clone, Copy, Debug)]
pub struct HitOv { pub knock: f32, pub lvl: &'static str, pub hs: f32, pub kb: f32 }
#[derive(Clone, Debug)]
pub struct Proj {
    pub id: u64, pub kind: &'static str, pub owner: usize, pub shape: &'static str, pub label: String, pub color: &'static str,
    pub x: f32, pub y: f32, pub vx: f32, pub vy: f32, pub ax: f32, pub w: f32, pub h: f32, pub dmg: f32, pub t: f32, pub life: f32, pub dir: f32,
    pub dead: bool, pub ghost: bool, pub hit_done: bool, pub returning: bool, pub back: bool, pub reflected: bool, pub delay: f32,
    pub trick: &'static str, pub hit: Option<HitOv>,
}
impl Proj {
    pub fn new(kind: &'static str, owner: usize, x: f32, y: f32, color: &'static str) -> Proj {
        Proj { id: 0, kind, owner, shape: "orb", label: String::new(), color, x, y, vx: 0.0, vy: 0.0, ax: 0.0, w: 52.0, h: 52.0, dmg: 50.0,
            t: 0.0, life: 3.0, dir: 1.0, dead: false, ghost: false, hit_done: false, returning: false, back: false, reflected: false,
            delay: 0.0, trick: "", hit: None }
    }
    pub fn rect(&self) -> Rect { Rect { x: self.x - self.w / 2.0, y: self.y - self.h / 2.0, w: self.w, h: self.h } }
}

#[derive(Clone, Debug)]
pub enum FxK {
    Spark { block: bool, color: Color, big: bool, rays: Vec<f32> },
    Burst { text: String, color: Color, scale: f32, rot: f32 },
    Pop { text: String, color: Color, rot: f32 },
    Star { color: Color, k: f32, rot: f32 },
    Lines { color: Color, seed: f32 },
    Ghost { def: &'static Def, pose: &'static str, pt: f32, facing: f32, sz: f32, hue: f32 },
    Ring { color: Color, r: f32 },
    Dust { vx: f32, vy: f32, r: f32 },
}
#[derive(Clone, Debug)]
pub struct Fx { pub k: FxK, pub x: f32, pub y: f32, pub t: f32, pub life: f32 }

/// Shared combat state (combat.js `S`).
#[derive(Default)]
pub struct CombatS {
    pub projs: Vec<Proj>, pub fx: Vec<Fx>, pub pid: u64, pub time: f32, pub freeze_t: f32, pub super_owner: Option<usize>,
    pub dim: f32, pub dim_target: f32, pub slow_t: f32, pub act: u64, pub jmp: u64,
    pub cutin: Option<Cutin>, pub milestone: Option<Milestone>, pub edge_t: f32, pub edge_col: Option<Color>,
    pub imp_until: f32, pub imp_x: f32, pub imp_y: f32, pub imp_seed: f32,
    pub debug: bool, pub impact_frames: bool,
    /// blows landed since the last drawn frame, for the picture only (see view.rs)
    pub hits: Vec<HitSeen>,
    /// how the last combo of each side ended up (for the HUD)
    pub ended: [Option<ComboEnd>; 2],
}
/// kind: 0 hit, 1 blocked, 2 impact frame
#[derive(Clone, Copy, Debug)]
pub struct HitSeen { pub x: f32, pub y: f32, pub pow: f32, pub col: Color, pub kind: u8 }
#[derive(Clone, Copy, Debug)]
pub struct ComboEnd { pub n: i32, pub dmg: f32, pub style: f32, pub at: f32 }
#[derive(Clone, Debug)]
pub struct Cutin { pub f: usize, pub t: f32, pub name: String, pub color: &'static str }
#[derive(Clone, Debug)]
pub struct Milestone { pub n: i32, pub t: f32, pub word: &'static str, pub side: char }

impl CombatS {
    pub fn push_fx(&mut self, f: Fx) {
        self.fx.push(f);
        if self.fx.len() > 160 { let n = self.fx.len() - 160; self.fx.drain(0..n); }
    }
    fn add(&mut self, k: FxK, x: f32, y: f32, life: f32) { self.push_fx(Fx { k, x, y, t: 0.0, life }); }
    fn seen(&mut self, x: f32, y: f32, pow: f32, col: Color, kind: u8) { if self.hits.len() < 12 { self.hits.push(HitSeen { x, y, pow, col, kind }); } }
    pub fn spark(&mut self, x: f32, y: f32, block: bool, color: &str, big: bool) {
        self.seen(x, y, if big { 1.0 } else { 0.4 }, css(color), block as u8);
        let n = if big { 10 } else { 7 };
        let rays = (0..n).map(|_| rnd() * TAU).collect();
        self.add(FxK::Spark { block, color: css(color), big, rays }, x, y, if big { 0.34 } else { 0.22 });
    }
    pub fn burst(&mut self, x: f32, y: f32, text: &str, color: &str, scale: f32, life: f32) {
        self.add(FxK::Burst { text: text.to_string(), color: css(color), scale, rot: (rnd() - 0.5) * 0.22 }, x, y, life);
    }
    pub fn pop(&mut self, x: f32, y: f32, text: &str, color: &str) {
        self.add(FxK::Pop { text: text.to_string(), color: css(color), rot: (rnd() - 0.5) * 0.4 }, x, y, 0.6);
    }
    pub fn star(&mut self, x: f32, y: f32, color: &str, k: f32) { self.add(FxK::Star { color: css(color), k, rot: (rnd() - 0.5) * 0.5 }, x, y, 0.3); }
    pub fn speed_burst(&mut self, x: f32, y: f32, color: &str) { self.add(FxK::Lines { color: css(color), seed: rnd() * 10.0 }, x, y, 0.3); }
    pub fn ring(&mut self, x: f32, y: f32, color: &str, r: f32) { self.add(FxK::Ring { color: css(color), r }, x, y, 0.42); }
    pub fn dust(&mut self, x: f32, y: f32, n: i32) {
        for _ in 0..n {
            let k = FxK::Dust { vx: (rnd() - 0.5) * 220.0, vy: -40.0 - rnd() * 90.0, r: 8.0 + rnd() * 10.0 };
            self.add(k, x + (rnd() - 0.5) * 40.0, y - 4.0, 0.35 + rnd() * 0.25);
        }
    }
    /// IMPACT FRAME: invert the world briefly (time in combat clock seconds)
    pub fn impact(&mut self, x: f32, y: f32, ms: f32, now: f32) {
        self.seen(x, y, 1.0, Color::white(), 2);
        if !self.impact_frames { return; }
        self.imp_until = self.imp_until.max(now + ms / 1000.0);
        self.imp_x = x; self.imp_y = y; self.imp_seed = rnd() * 10.0;
    }
    pub fn next_act(&mut self) -> u64 { self.act += 1; self.act }
    pub fn next_jmp(&mut self) -> u64 { self.jmp += 1; self.jmp }
}

// ================================================================ Fighter
#[derive(Clone)]
pub struct Fighter {
    pub def: &'static Def, pub side: char, pub level: i32, pub is_ai: bool, pub stats: Stats, pub specials: [SpDef; 2], pub super_def: SuperDef,
    pub dmg_scale: f32, pub boss: bool, pub max_hp: f32, pub base_max_hp: Option<f32>,
    pub meter: f32, pub high: f32, pub buffs: Vec<Buff>, pub stash_item: Option<&'static str>,
    pub ctrl: Ctrl, pub ai: Option<Box<Ai>>,
    // per-round state
    pub x: f32, pub y: f32, pub prev_x: f32, pub vx: f32, pub vy: f32, pub kbx: f32, pub facing: f32, pub on_ground: bool,
    pub hp: f32, pub state: &'static str, pub state_t: f32, pub blocking: bool, pub combo: i32, pub stun_t: f32, pub dealt: f32, pub taken: f32,
    pub atk: Option<AtkS>, pub sp: Option<SpS>, pub sup: Option<SupS>, pub chain: i32, pub hitstun: f32, pub low_block: bool,
    pub juggle: i32, pub invul_t: f32, pub flash_t: f32, pub shield_t: f32, pub alpha: f32, pub land_t: f32,
    pub cd_proj: f32, pub cd_sum: f32, pub cd_shield: f32, pub air_used: bool, pub walk_dir: f32,
    pub held_by: bool, pub buf: [Option<BufE>; NB], pub last_connect: bool, pub armor_used: u64,
    pub act_id: u64, pub jump_id: u64, pub last_hist_t: f32, pub input_on: bool,
    pub sp_pose: &'static str, pub sp_pose_t: f32, pub sup_pose: &'static str, pub sup_pose_t: f32,
    pub shield_color: &'static str, pub shield_label: String,
    pub sz: f32, pub thr: Option<Thr>, pub thr_pose: &'static str, pub thr_pose_t: f32, pub roll_dir: f32,
    pub last_tap: Option<(A, f32)>, pub spirit_t: f32, pub block_tap_t: f32, pub parry_lock: f32, pub dj: bool, pub charge_t: f32, pub wb: bool,
    pub trail: VecDeque<TrailE>,
    pub ghost_t: f32, pub ghost_e: f32, pub sj_t: f32, pub adash: bool, pub ad_back: bool, pub jump_tag: Option<&'static str>,
    pub gb_pending: bool, pub gb: bool, pub otg_used: bool, pub use_t: f32, pub trick: Option<&'static str>, pub last_trick_t: f32, pub af_k: f32,
    pub fx: Option<FxT>,
    /// this step's time slice; running; how far to slide into range on this attack; air attacks this jump
    pub sdt: f32, pub run: bool, pub lunge: f32, pub air_n: i32,
    /// how to react to the last hit (0 head back, 1 folded, 2 spun, 3 head over heels); moves already used in this string; and for the current combo: damage, style points, moves seen, dash cancels spent
    pub hit_v: u8, pub used: u64, pub combo_dmg: f32, pub style: f32, pub seen: u64, pub dcs: i32,
    // stash
    pub stash_last: f32, pub ex_t: f32, pub ex_delay: f32, pub ex_item: Option<&'static str>, pub ex_acc: f32,
    pub drinks: i32, pub drink_t: f32, pub black_t: f32, pub vape_juice: i32, pub trick_chain: i32, pub last_trick: Option<&'static str>,
    pub last_item: Option<&'static str>,
    pub cheat_size: f32,
}

impl Fighter {
    pub fn new(def: &'static Def, side: char, level: i32, is_ai: bool, diff: &str) -> Fighter {
        let st = def.stats;
        let stats = Stats { hp: clamp(st.hp, 0.5, 2.0), power: clamp(st.power, 0.5, 2.0), speed: clamp(st.speed, 0.5, 2.0) };
        let specials = [norm_special(def.specials.first(), 0), norm_special(def.specials.get(1), 1)];
        let mut lines = def.sup.lines;
        for (i, l) in lines.iter_mut().enumerate() { if l.is_empty() { *l = ["HIT", "HARDER", "HIGHEST"][i]; } }
        let super_def = SuperDef { name: if def.sup.name.is_empty() { "Contact High" } else { def.sup.name },
            color: if def.sup.color.is_empty() { "#39ff6a" } else { def.sup.color }, lines };
        let level = level.clamp(0, 19);
        let kk = level as f32 / 19.0;
        let d = difficulty(diff);
        let dmg_scale = if is_ai { (0.8 + 0.5 * kk) * d.dmg } else { 1.0 };
        let max_hp = (1000.0 * stats.hp * if is_ai { (0.85 + 0.6 * kk) * d.hp } else { 1.0 }).round();
        let mut f = Fighter {
            def, side, level, is_ai, stats, specials, super_def, dmg_scale, boss: is_ai && level >= 19, max_hp, base_max_hp: None,
            meter: 0.0, high: 0.0, buffs: vec![], stash_item: None,
            ctrl: if is_ai { Ctrl::Ai } else { Ctrl::None }, ai: if is_ai { Some(Box::new(Ai::new(level, diff))) } else { None },
            x: 0.0, y: 0.0, prev_x: 0.0, vx: 0.0, vy: 0.0, kbx: 0.0, facing: 1.0, on_ground: true, hp: max_hp, state: "idle", state_t: 0.0,
            blocking: false, combo: 0, stun_t: 0.0, dealt: 0.0, taken: 0.0, atk: None, sp: None, sup: None, chain: 0, hitstun: 0.3,
            low_block: false, juggle: 0, invul_t: 0.0, flash_t: 0.0, shield_t: 0.0, alpha: 1.0, land_t: 0.05, cd_proj: 0.0, cd_sum: 0.0,
            cd_shield: 0.0, air_used: false, walk_dir: 1.0, held_by: false, buf: [None; NB], last_connect: false, armor_used: u64::MAX,
            act_id: 0, jump_id: 0, last_hist_t: 0.0, input_on: false, sp_pose: "special", sp_pose_t: 0.0, sup_pose: "super", sup_pose_t: 0.0,
            shield_color: "#7fd4ff", shield_label: String::new(), sz: 1.0, thr: None, thr_pose: "punch", thr_pose_t: 0.0, roll_dir: 1.0,
            last_tap: None, spirit_t: 0.6, block_tap_t: -9.0, parry_lock: -9.0, dj: false, charge_t: 0.0, wb: false, trail: VecDeque::new(),
            ghost_t: 0.0, ghost_e: 0.0, sj_t: 0.0, adash: false, ad_back: false, jump_tag: None, gb_pending: false, gb: false, otg_used: false,
            use_t: 0.6, trick: None, last_trick_t: -9.0, af_k: 0.0, fx: None, cheat_size: 1.0,
            sdt: 0.0, run: false, lunge: 0.0, air_n: 0, hit_v: 0, used: 0, combo_dmg: 0.0, style: 0.0, seen: 0, dcs: 0,
            stash_last: -99.0, ex_t: 0.0, ex_delay: 0.0, ex_item: None, ex_acc: 0.0, drinks: 0, drink_t: 0.0, black_t: 0.0, vape_juice: 0,
            trick_chain: 0, last_trick: None, last_item: None,
        };
        f.reset(0.0, 600.0);
        f
    }

    pub fn reset(&mut self, now: f32, floor: f32) {
        self.x = if self.side == 'p' { 700.0 } else { 1300.0 }; self.y = floor; self.prev_x = self.x;
        self.vx = 0.0; self.vy = 0.0; self.kbx = 0.0;
        self.facing = if self.side == 'p' { 1.0 } else { -1.0 }; self.on_ground = true;
        self.hp = self.max_hp; self.meter = clamp(if self.meter.is_finite() { self.meter } else { 0.0 }, 0.0, 100.0);
        self.state = "idle"; self.state_t = 0.0; self.blocking = false;
        self.combo = 0; self.stun_t = 0.0; self.dealt = 0.0; self.taken = 0.0;
        self.atk = None; self.sp = None; self.sup = None; self.chain = 0; self.hitstun = 0.3; self.low_block = false;
        self.juggle = 0; self.invul_t = 0.0; self.flash_t = 0.0; self.shield_t = 0.0; self.alpha = 1.0; self.land_t = 0.05;
        self.cd_proj = 0.0; self.cd_sum = 0.0; self.cd_shield = 0.0; self.air_used = false; self.walk_dir = 1.0;
        self.held_by = false; self.buf = [None; NB]; self.last_connect = false; self.armor_used = u64::MAX;
        self.act_id = 0; self.jump_id = 0; self.last_hist_t = now; self.input_on = false;
        self.sp_pose = "special"; self.sp_pose_t = 0.0; self.sup_pose = "super"; self.sup_pose_t = 0.0;
        self.shield_color = "#7fd4ff"; self.shield_label.clear();
        self.sz = 1.0; self.thr = None; self.thr_pose = "punch"; self.thr_pose_t = 0.0; self.roll_dir = 1.0;
        self.last_tap = None; self.spirit_t = 0.6;
        self.block_tap_t = -9.0; self.parry_lock = -9.0; self.dj = false; self.charge_t = 0.0; self.wb = false; self.trail.clear();
        self.ghost_t = 0.0; self.sj_t = 0.0; self.adash = false; self.jump_tag = None; self.gb_pending = false; self.gb = false;
        self.otg_used = false; self.trick = None; self.af_k = 0.0; self.fx = None;
        self.sdt = 0.0; self.run = false; self.lunge = 0.0; self.air_n = 0; self.hit_v = 0; self.used = 0; self.combo_dmg = 0.0; self.style = 0.0; self.seen = 0; self.dcs = 0;
        if let Some(ai) = self.ai.as_mut() { ai.reset(); }
    }

    /// Leaving a super is noticed by Combat's update (it clears the super FX when the owner is no longer in "super").
    pub fn set_state(&mut self, name: &'static str) {
        self.state = name; self.state_t = 0.0;
        self.atk = None; self.sp = None; self.sup = None; self.thr = None;
        if self.on_ground { self.vx = 0.0; }
        self.alpha = 1.0;
        self.blocking = matches!(name, "block" | "crouchBlock" | "blockstun");
        if matches!(name, "ko" | "greenout" | "victory") { self.shield_t = 0.0; }
    }

    /// (clip name, t) for the drawing code. `intro` = Some(phaseT) while the fight intro plays.
    pub fn pose(&self, intro: Option<f32>) -> (&'static str, f32) {
        let st = self.state; let tt = self.state_t;
        let over = |d: f32| clamp(tt / d, 0.0, 1.0);
        let stride = |len: f32| (self.x * self.facing / (len * self.sz.max(0.3) * self.def.look.h)).rem_euclid(1.0); // from the ground covered: feet never slide
        let (n, t): (&'static str, f32) = match st {
            "idle" => match intro { Some(pt) if pt < 1.7 => ("intro", pt / 1.7), _ => ("idle", tt % 1.0) },
            "walk" => if self.run { ("run", stride(anim::RUN_STRIDE)) } else { ("walk", stride(anim::WALK_STRIDE)) },
            "jump" => if self.dj && tt < 0.36 { ("flip", tt / 0.36) } else { ("rise", (self.vy - JUMP_V) / (-2.0 * JUMP_V)) },
            "land" => ("land", over(self.land_t.max(0.06))),
            "wakeup" => ("wakeup", over(0.22)),
            "crouch" => ("crouch", over(0.09)),
            "block" => ("block", over(0.07)),
            "crouchBlock" => ("crouchBlock", over(0.07)),
            "blockstun" => (if self.low_block { "crouchBlockhit" } else { "blockhit" }, over(self.hitstun.max(0.12))),
            "charge" => ("charge", self.charge_t / CHARGE_MAX),
            "dash" => ("dash", over(0.25)),
            "backdash" => ("backdash", over(0.27)),
            "airdash" => (if self.ad_back { "airdashb" } else { "airdash" }, over(0.24)),
            "throw" => (self.thr_pose, self.thr_pose_t),
            "taunt" => ("intro", tt),
            "roll" => ("roll", over(0.32)),
            "hit" => if self.held_by { ("held", (tt * 2.4) % 1.0) }
                else { (match self.hit_v { 1 => "hitlow", 2 => "hitspin", _ => "hithigh" }, over(clamp(self.hitstun, 0.2, 0.6))) },
            "launched" => (if self.hit_v == 3 { "bigtumble" } else { "tumble" }, tt / if self.hit_v == 3 { 0.75 } else { 0.6 }),
            "down" => ("down", over(0.42)),
            "ko" => if !self.on_ground { ("bigtumble", tt / 0.6) }
                else if self.land_t < 0.1 { ("faint", over(0.7)) } // out on their feet
                else { ("down", (tt - self.land_t) / 0.42) },
            "dizzy" | "stunned" => ("dizzy", tt % 1.0),
            "special" => (self.sp_pose, self.sp_pose_t),
            "super" => (self.sup_pose, self.sup_pose_t),
            "stash" => ("stash", over(if self.use_t > 0.0 { self.use_t } else { 0.6 })),
            "greenout" => ("greenout", tt),
            "victory" => ("victory", over(1.2)),
            "intro" => ("intro", over(1.7)),
            "sit" => ("sit", tt % 1.0),
            _ => match atk(st) {
                Some(d) => {
                    // start-up, active and recovery each get their share of the clip, so the hit always lands on the key pose
                    let t = if tt < d.s { anim::HIT_AT * tt / d.s }
                        else if st == "flurry" { anim::HIT_AT + (tt - d.s) / 0.085 * 0.07 }
                        else if tt < d.s + d.a { anim::HIT_AT + (anim::HIT_END - anim::HIT_AT) * (tt - d.s) / d.a }
                        else { anim::HIT_END + (1.0 - anim::HIT_END) * (tt - d.s - d.a) / d.r.max(0.01) };
                    (match st { "punch" => match self.chain { 2 => "cross", 3 => "hook", _ => "jab" }, _ => d.name }, t)
                }
                None => ("idle", tt % 1.0),
            },
        };
        (n, if t.is_finite() { clamp(t, 0.0, 1.0) } else { 0.0 })
    }

    pub fn rect_from(&self, d: [f32; 4]) -> Rect {
        let k = self.sz;
        let x = if self.facing >= 0.0 { self.x + d[0] * k } else { self.x - (d[0] + d[2]) * k };
        Rect { x, y: self.y + d[1] * k, w: d[2] * k, h: d[3] * k }
    }

    pub fn hurtbox(&self) -> Rect {
        let st = self.state;
        if st == "down" || ((st == "ko" || st == "greenout") && self.on_ground) { return Rect { x: self.x - 100.0, y: self.y - 50.0, w: 200.0, h: 50.0 }; }
        let k = self.sz;
        let (mut w, mut h) = (76.0, 225.0);
        if is_crouchy(st) || (st == "blockstun" && self.low_block) { w = 84.0; h = 150.0; } else if !self.on_ground { h = 180.0; }
        w *= k; h *= k;
        let mut x = self.x - w / 2.0;
        if let Some(a) = &self.atk {
            if is_atk_state(st) && self.state_t >= a.d.s {
                let ext = a.d.ext * k;
                if self.facing < 0.0 { x -= ext; }
                w += ext;
            }
        }
        Rect { x, y: self.y - h, w, h }
    }

    /// The game is frozen (hit-stop, super flash): buffered presses do not get older.
    pub fn hold_buffer(&mut self, dt: f32) { for e in self.buf.iter_mut().flatten() { e.t += dt; } }
    pub fn can_act(&self) -> bool { is_free(self.state) && self.on_ground && self.stun_t <= 0.0 && self.hp > 0.0 }

    pub fn peek(&mut self, b: B, now: f32) -> Option<BufE> {
        let e = self.buf[b as usize]?;
        if now - e.t > BUF { self.buf[b as usize] = None; return None; }
        Some(e)
    }
    pub fn consume(&mut self, b: B, now: f32) -> Option<BufE> {
        let e = self.peek(b, now);
        if e.is_some() { self.buf[b as usize] = None; }
        e
    }

    pub fn has_armor(&self) -> bool {
        if self.armor_used == self.act_id { return false; }
        if self.boss && self.state == "heavy" { if let Some(a) = &self.atk { return self.state_t < a.d.s + a.d.a; } }
        if self.state == "special" { if let Some(s) = &self.sp { return s.armor && !s.hit && s.t < 0.45; } }
        false
    }
    pub fn is_threat(&self) -> bool {
        if self.state == "throw" { if let Some(t) = &self.thr { return !t.grabbed && self.state_t < 0.16; } }
        if is_atk_state(self.state) { if let Some(a) = &self.atk { return self.state_t < a.d.s + a.d.a; } }
        if self.state == "special" { if let Some(s) = &self.sp { return is_dmg_sp(s.kind) && !s.hit && s.t < if s.kind == "beam" { 0.85 } else { 0.5 }; } }
        if self.state == "super" { if let Some(s) = &self.sup { return s.phase == "dash" || s.phase == "freeze"; } }
        false
    }
    pub fn threat_level(&self) -> &'static str {
        if self.state == "throw" { return "unblockable"; }
        if is_atk_state(self.state) { if let Some(a) = &self.atk { return a.d.lvl; } }
        if self.state == "special" { if let Some(s) = &self.sp { return if s.kind == "grab" { "unblockable" } else if s.kind == "slam" { "overhead" } else { "mid" }; } }
        "mid"
    }
    pub fn in_whiff_recovery(&self) -> bool {
        if self.state == "throw" { if let Some(t) = &self.thr { return !t.grabbed && self.state_t > 0.16; } }
        if is_atk_state(self.state) { if let Some(a) = &self.atk { return self.state_t >= a.d.s + a.d.a && !a.connected; } }
        if self.state == "special" { if let Some(s) = &self.sp { return is_dmg_sp(s.kind) && !s.hit && s.t > 0.4; } }
        if self.state == "super" { if let Some(s) = &self.sup { return s.phase == "whiff"; } }
        false
    }
    pub fn special_index(&self, kind: &str) -> Option<usize> { self.specials.iter().position(|s| s.kind == kind) }

    pub fn atk_params(&self) -> Option<HitP> {
        let a = self.atk.as_ref()?;
        let d = a.d;
        let mut p = HitP { dmg: d.dmg, lvl: d.lvl, hs: d.hs, bs: d.bs, kb: d.kb, launch: d.launch, knock: d.knock, str_: d.str_, ..Default::default() };
        if a.ender { p.dmg = 62.0; p.launch = -720.0; p.kb = 230.0; p.str_ = 0.8; }
        if a.name == "haymaker" {
            let c = a.charge;
            p.dmg = (d.dmg * (1.0 + 0.45 * c)).round(); p.kb = d.kb * (0.75 + 0.35 * c);
            p.guard_break = c >= 1.0; p.color = Some(if c >= 1.0 { "#ff5a5a" } else { "#ffb347" });
        }
        if a.name == "slide" { p.color = Some("#ffd34d"); }
        if d.spike { p.spike = true; p.color = Some("#ff9d2e"); }
        if d.otg { p.otg = true; }
        if matches!(a.name, "tornado" | "moonsault" | "rushfin" | "airspin" | "knee" | "backfist") { p.color = Some("#7fe9ff"); }
        if matches!(a.name, "shoulder" | "cannon") { p.color = Some("#ffb347"); }
        Some(p)
    }

    pub fn sanitize(&mut self, floor: f32) {
        if !self.x.is_finite() { self.x = if self.side == 'p' { 700.0 } else { 1300.0 }; }
        if !self.y.is_finite() { self.y = floor; self.vy = 0.0; self.on_ground = true; }
        if !self.vx.is_finite() { self.vx = 0.0; }
        if !self.vy.is_finite() { self.vy = 0.0; }
        if !self.kbx.is_finite() { self.kbx = 0.0; }
        if !self.hp.is_finite() { self.hp = self.max_hp; }
        if !self.meter.is_finite() { self.meter = 0.0; }
        if !self.state_t.is_finite() { self.state_t = 0.0; }
        if self.y > floor { self.y = floor; }
    }
}

pub fn combo_scale(n: i32) -> f32 { if n < 2 { 1.0 } else { (1.0 - 0.1 * (n - 1) as f32).max(0.4) } }

/// clamp/round helper used by mods (combat.js mods() clamps Stash.mods)
#[derive(Clone, Copy, Debug)]
pub struct CMods { pub dmg: f32, pub taken: f32, pub speed: f32, pub size: f32, pub foe: f32, pub atk: f32, pub meter: f32, pub dodge: f32,
    pub kb: f32, pub steal: f32, pub parry: f32, pub slf: f32, pub no_block: bool }
pub fn cmods(f: &Fighter) -> CMods {
    let m = crate::stash::mods(f);
    let fin = |v: f32, d: f32| if v.is_finite() { v } else { d };
    CMods {
        dmg: clamp(fin(m.dmg, 1.0), 0.2, 3.0), taken: clamp(fin(m.taken, 1.0), 0.1, 3.0), speed: clamp(fin(m.speed, 1.0), 0.3, 2.0),
        size: clamp(fin(m.size, 1.0), 0.6, 1.6), foe: clamp(fin(m.foe_time, 1.0), 0.4, 1.0), atk: clamp(fin(m.atk_speed, 1.0), 0.5, 2.0),
        meter: clamp(fin(m.meter_gain, 1.0), 0.5, 3.0), dodge: clamp(fin(m.dodge, 0.0), 0.0, 0.8), kb: clamp(fin(m.kb, 1.0), 0.5, 2.5),
        steal: clamp(fin(m.steal, 0.0), 0.0, 0.5), parry: clamp(fin(m.parry, 1.0), 0.5, 3.0), slf: clamp(fin(m.self_time, 1.0), 0.5, 1.0),
        no_block: m.no_block,
    }
}
pub fn add_meter(f: &mut Fighter, n: f32) {
    let n = if n > 0.0 { n * cmods(f).meter } else { n };
    f.meter = clamp(if f.meter.is_finite() { f.meter } else { 0.0 } + n, 0.0, 100.0);
}
pub fn has_buff(f: &Fighter, id: &str) -> bool { f.buffs.iter().any(|b| b.id == id) }

/// Two distinct mutable fighters: (fs[i], fs[1-i]).
pub fn pair(fs: &mut [Fighter], i: usize) -> (&mut Fighter, &mut Fighter) {
    let (a, b) = fs.split_at_mut(1);
    if i == 0 { (&mut a[0], &mut b[0]) } else { (&mut b[0], &mut a[0]) }
}
