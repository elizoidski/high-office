// HIGH OFFICE — stash: cartoon power-up pickups, buffs, high meter, smoke FX (port of js/stash.js).
#![allow(clippy::too_many_arguments)]
use std::collections::HashMap;

use crate::audio::sfx;
use crate::fighter::Fighter;
use crate::game::Game;
use crate::gfx::*;

const PI: f32 = std::f32::consts::PI;

// ---------------------------------------------------------------------------
// Item data
// ---------------------------------------------------------------------------
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub short: Option<&'static str>,
    pub color: &'static str,
    pub rgb: (f32, f32, f32),
    pub high: f32,
    pub dur: f32,
    pub desc: &'static str,
}
macro_rules! it {
    ($id:expr, $name:expr, $short:expr, $col:expr, ($r:expr, $g:expr, $b:expr), $high:expr, $dur:expr, $desc:expr) => {
        Item { id: $id, name: $name, short: $short, color: $col, rgb: ($r as f32, $g as f32, $b as f32), high: $high as f32, dur: $dur as f32, desc: $desc }
    };
}
pub static ITEMS: &[Item] = &[
    it!("bong", "Bong", None, "#39ff6a", (57, 255, 106), 34, 5, "Big rip: +40 meter, take 40% less damage for 5s, but move slower"),
    it!("bubbler", "Bubbler", None, "#4fc3ff", (79, 195, 255), 22, 0, "Smooth hit: heal 12% instantly and shake off dizziness"),
    it!("pipe", "Pipe", None, "#ffb347", (255, 179, 71), 25, 6, "Packed bowl: +35% damage for 6s"),
    it!("joint", "Joint", None, "#b6f25a", (182, 242, 90), 24, 6, "Slow burn: regenerate 20% health over 6s"),
    it!("cart", "Cart", None, "#ffd34d", (255, 211, 77), 30, 0, "Concentrate: +60 Contact High meter"),
    it!("vape", "Nic Vape", Some("NIC VAPE"), "#ff2bd6", (255, 43, 214), 0, 6, "Nicotine buzz: +25% speed for 6s, plus 4 hits of juice for VAPE TRICKS (E with no pickup near)"),
    it!("fatty", "Snoop's Fattiest Fatty", Some("FATTIEST FATTY"), "#39ff6a", (57, 255, 106), 38, 12, "The legend: bigger, +20% speed, +30% damage, +25% max HP and a big heal for 12s"),
    it!("acid", "Acid", None, "#ff5ad1", (255, 90, 209), 28, 8, "Time melts: your opponent moves 25% slower and you build meter 50% faster for 8s"),
    it!("shrooms", "Shrooms", None, "#c58bff", (197, 139, 255), 26, 8, "Phase out: 30% of hits pass right through you for 8s (you hit 10% softer)"),
    it!("peyote", "Peyote", None, "#ffa24d", (255, 162, 77), 30, 8, "Spirit guide: a spirit coyote charges your opponent every 2.3s for 8s (crouch-block it)"),
    it!("adderall", "Adderall", None, "#ff8c1a", (255, 140, 26), 8, 0, "Locked in until the match ends: attacks 10% faster, +15% meter gain, +5% walk speed"),
    it!("coke", "Coke", None, "#eef3ff", (238, 243, 255), 26, 6, "Rocket fuel: +45% speed, attacks 25% faster for 6s. Then a 4s CRASH: slow, weak meter"),
    it!("ketamine", "Ketamine", None, "#8fd3ff", (143, 211, 255), 30, 7, "Dissociate: take 50% less damage and can't get dizzy for 7s, but move 35% slower"),
    it!("dmt", "DMT", None, "#a678ff", (166, 120, 255), 36, 5, "Breakthrough: your opponent moves at HALF speed for 5s. Short and very loud"),
    it!("molly", "Molly", None, "#ff7ab8", (255, 122, 184), 22, 8, "Love drug: regenerate 18% health over 8s and heal 25% of the damage you deal"),
    it!("whippets", "Whippets", None, "#c9d6e6", (201, 214, 230), 14, 4, "Wah-wah: your hits knock 80% harder and heavy hits send them flying for 4s"),
    it!("xanax", "Xanax", None, "#f3e7b8", (243, 231, 184), 0, 10, "Chill pill: drops your high by 45 and doubles your parry window for 10s (8% slower)"),
    it!("brownie", "Mystery Brownie", Some("BROWNIE"), "#c98a4b", (201, 138, 75), 34, 14, "Nothing happens for 4s... then +30% damage, take 25% less and regen for 10s"),
    it!("lean", "Lean", None, "#b04dff", (176, 77, 255), 24, 8, "Syrup time: the WHOLE fight slows to 80% and you take 30% less damage for 8s"),
    it!("salvia", "Salvia", None, "#3fd99a", (63, 217, 154), 32, 5, "Reality folds: you swap sides with your opponent and they freeze for 1.2s"),
    it!("ayahuasca", "Ayahuasca", None, "#4caf50", (76, 175, 80), 30, 6, "Spirit vine: heal 25% now plus 5% more, and cleanse crash and dizziness"),
    it!("poppers", "Poppers", None, "#ff3b3b", (255, 59, 59), 12, 3, "Head rush: attacks 50% faster and +20% damage, but only for 3s"),
    it!("bathsalts", "Bath Salts", None, "#ff6a00", (255, 106, 0), 30, 7, "Feral: +40% damage and +15% speed for 7s, but you can't block at all"),
    it!("booze", "Whiskey", None, "#e0a32a", (224, 163, 42), 6, 10, "Liquid courage: +20% damage, take 15% less for 10s. Drinks stack: the 3rd one BLACKS YOU OUT"),
    it!("absinthe", "Absinthe", None, "#7dff4d", (125, 255, 77), 10, 8, "The green fairy: +30% damage for 8s, but it counts as TWO drinks toward a blackout"),
    it!("dabs", "Dab Rig", None, "#ffcf33", (255, 207, 51), 36, 6, "One huge hit of wax: +70 meter and +10% damage for 6s. Expect coughing"),
    it!("cigar", "Cigar", None, "#b07a4a", (176, 122, 74), 0, 8, "Boss mode: +15% damage and take 10% less for 8s. Nicotine only, no high"),
    it!("2cb", "2C-B", None, "#ff9de2", (255, 157, 226), 26, 8, "Rainbow body: +15% damage, +10% speed and 40% faster meter for 8s"),
    it!("toad", "Toad (5-MeO)", Some("5-MEO"), "#f4f1e6", (244, 241, 230), 38, 4, "White-out: your opponent freezes for 1.6s and you heal 20%. Over in seconds"),
    it!("dxm", "Robo (DXM)", Some("DXM"), "#ff4d6d", (255, 77, 109), 28, 8, "Robo-walk: take 40% less damage for 8s, but move 20% slower"),
    it!("kratom", "Kratom", None, "#8bbf5a", (139, 191, 90), 10, 8, "Leaf tea: regenerate 12% health over 8s and +10% speed"),
    it!("kava", "Kava", None, "#c9a86a", (201, 168, 106), 0, 8, "Calm bowl: drops your high by 25, take 15% less and a 50% bigger parry window for 8s"),
    it!("nutmeg", "Nutmeg", None, "#a0522d", (160, 82, 45), 20, 14, "Nothing for 6s... then +25% damage but 15% slower for 8s. Almost never worth it"),
    it!("spice", "Spice (K2)", Some("SPICE"), "#9be15d", (155, 225, 93), 40, 7, "Zombie mode: take 45% less, +25% damage, but 40% slower and you randomly freeze in place"),
];
pub fn item(id: &str) -> &'static Item { ITEMS.iter().find(|i| i.id == id).unwrap_or(&ITEMS[3]) }
pub fn find_item(id: &str) -> Option<&'static Item> { ITEMS.iter().find(|i| i.id == id) }
/// Intern an item id coming from elsewhere (net, cheats) as a static str.
pub fn intern(id: &str) -> Option<&'static str> { find_item(id).map(|i| i.id) }

/// How each thing is taken (drives the fighter's use animation).
pub fn method(id: &str) -> &'static str {
    match id {
        "joint" | "pipe" | "fatty" | "dmt" | "salvia" | "cigar" | "toad" | "spice" => "smoke",
        "bong" | "bubbler" | "dabs" => "bong",
        "vape" | "cart" => "vape",
        "acid" => "tab",
        "adderall" | "molly" | "xanax" | "2cb" => "pill",
        "coke" | "ketamine" | "bathsalts" => "snort",
        "poppers" => "sniff",
        "whippets" => "balloon",
        "shrooms" | "peyote" | "brownie" | "nutmeg" => "eat",
        "lean" | "ayahuasca" | "booze" | "absinthe" | "dxm" | "kratom" | "kava" => "drink",
        _ => "smoke",
    }
}
pub fn use_time(id: &str) -> f32 {
    match method(id) {
        "smoke" => 0.75, "bong" => 0.85, "vape" => 0.6, "tab" => 0.6, "pill" => 0.6, "snort" => 0.65,
        "sniff" => 0.55, "balloon" => 0.7, "eat" => 0.7, "drink" => 0.75, _ => 0.6,
    }
}
pub fn item_color(id: &str) -> &'static str { item(id).color }
/// The drinking face (grin + blush) is only for whiskey, as in the original.
pub fn is_booze(id: &str) -> bool { id == "booze" }

pub const VAPE_JUICE: i32 = 4;
const BLACKOUT_AT: i32 = 3;
const DRINK_FADE: f32 = 14.0;
pub const BLACKOUT_STUN: f32 = 2.8;
pub const ORDER: [&str; 34] = ["joint", "vape", "pipe", "bubbler", "cart", "bong", "acid", "shrooms", "peyote", "dmt", "coke", "ketamine", "molly",
    "whippets", "xanax", "brownie", "lean", "salvia", "ayahuasca", "poppers", "bathsalts", "booze", "absinthe", "dabs", "cigar", "2cb",
    "toad", "dxm", "kratom", "kava", "nutmeg", "spice", "adderall", "fatty"];
fn weight(id: &str) -> f32 {
    match id {
        "joint" => 26.0, "vape" => 23.0, "pipe" => 14.0, "bubbler" => 12.0, "cart" => 7.0, "bong" => 6.0, "acid" => 6.0, "shrooms" => 7.0,
        "peyote" => 6.0, "adderall" => 4.0, "fatty" => 3.0, "coke" => 4.0, "ketamine" => 5.0, "dmt" => 3.0, "molly" => 5.0, "whippets" => 6.0,
        "xanax" => 5.0, "brownie" => 5.0, "lean" => 5.0, "salvia" => 4.0, "ayahuasca" => 3.0, "poppers" => 5.0, "bathsalts" => 3.0, "booze" => 9.0,
        "absinthe" => 5.0, "dabs" => 6.0, "cigar" => 6.0, "2cb" => 4.0, "toad" => 3.0, "dxm" => 4.0, "kratom" => 5.0, "kava" => 5.0,
        "nutmeg" => 3.0, "spice" => 3.0, _ => 0.0,
    }
}
fn lit(id: &str) -> bool { matches!(id, "bong" | "bubbler" | "pipe" | "joint" | "fatty" | "dmt" | "salvia" | "dabs" | "cigar" | "toad" | "spice") }
fn smokeless(id: &str) -> bool {
    matches!(id, "acid" | "shrooms" | "peyote" | "adderall" | "coke" | "ketamine" | "molly" | "whippets" | "xanax" | "brownie" | "lean"
        | "ayahuasca" | "poppers" | "bathsalts" | "booze" | "absinthe" | "2cb" | "dxm" | "kratom" | "kava" | "nutmeg")
}
fn smokeless_sfx(id: &str) -> &'static str {
    match id {
        "coke" | "ketamine" | "whippets" | "poppers" | "bathsalts" => "inhale",
        "adderall" | "molly" | "xanax" | "brownie" | "lean" | "ayahuasca" | "booze" | "absinthe" | "2cb" | "dxm" | "kratom" | "kava" | "nutmeg" => "gulp",
        _ => "trip",
    }
}

pub const SMOKE: &str = "rgb(224,232,224)";
const SMOKE_THICK: &str = "rgb(238,242,236)";
pub const VAPE_CLOUD: &str = "rgb(240,228,250)";
const HOT: &str = "rgb(206,236,198)";
const GREEN_PUFF: &str = "rgb(190,238,178)";
const DUST: &str = "rgb(150,142,128)";
struct Ex { dur: f32, rate: f32, v: f32, s: f32, color: &'static str }
fn ex(id: &str) -> Ex {
    let e = |dur, rate, v, s, color| Ex { dur, rate, v, s, color };
    match id {
        "bong" => e(1.2, 55.0, 240.0, 135.0, SMOKE_THICK),
        "bubbler" => e(0.9, 42.0, 200.0, 110.0, SMOKE),
        "pipe" => e(0.75, 34.0, 180.0, 95.0, SMOKE),
        "cart" => e(0.7, 30.0, 190.0, 90.0, "rgb(242,238,228)"),
        "vape" => e(1.1, 55.0, 260.0, 140.0, VAPE_CLOUD),
        "fatty" => e(1.9, 70.0, 270.0, 175.0, SMOKE_THICK),
        "dmt" => e(0.9, 40.0, 200.0, 110.0, "rgb(226,214,250)"),
        "salvia" => e(0.9, 40.0, 200.0, 110.0, "rgb(200,240,220)"),
        "dabs" => e(1.5, 60.0, 250.0, 150.0, "rgb(246,242,226)"),
        "cigar" => e(1.3, 40.0, 150.0, 130.0, "rgb(200,196,186)"),
        "toad" => e(0.8, 36.0, 190.0, 110.0, "rgb(250,250,246)"),
        "spice" => e(0.9, 40.0, 200.0, 115.0, "rgb(210,236,190)"),
        _ => e(0.75, 32.0, 170.0, 95.0, SMOKE), // joint
    }
}

pub const PICK_SIZE: f32 = 58.0;
pub const PICK_RADIUS: f32 = 70.0;
const MAX_PICKUPS: usize = 2;
const PICK_LIFE: f32 = 12.0;
const OL: &str = "#12151c";
const FONT_D: &str = "Bungee";

// ---------------------------------------------------------------------------
// Buffs
// ---------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Buff {
    pub id: &'static str,
    pub dur: f32,
    pub t: f32,
    pub regen: f32,
    pub dmg: f32,
    pub taken: f32,
    pub speed: f32,
    pub size: f32,
    pub atk_speed: f32,
    pub meter_gain: f32,
    pub foe_time: f32,
    pub self_time: f32,
    pub dodge: f32,
    pub kb: f32,
    pub steal: f32,
    pub parry: f32,
    pub delay: f32,
    pub no_block: bool,
    pub instant: bool,
    pub match_long: bool,
    pub kicked: bool,
    pub cheat: bool,
}
impl Buff {
    pub fn new(id: &'static str, dur: f32) -> Buff {
        Buff { id, dur, t: 0.0, regen: 0.0, dmg: 1.0, taken: 1.0, speed: 1.0, size: 1.0, atk_speed: 1.0, meter_gain: 1.0, foe_time: 1.0,
            self_time: 1.0, dodge: 0.0, kb: 1.0, steal: 0.0, parry: 1.0, delay: 0.0, no_block: false, instant: false, match_long: false,
            kicked: false, cheat: false }
    }
}
fn crash() -> Buff { Buff { speed: 0.7, atk_speed: 0.85, meter_gain: 0.5, ..Buff::new("crash", 4.0) } }

#[derive(Clone, Copy, Debug)]
pub struct Mods { pub dmg: f32, pub taken: f32, pub speed: f32, pub size: f32, pub atk_speed: f32, pub meter_gain: f32, pub foe_time: f32,
    pub dodge: f32, pub kb: f32, pub steal: f32, pub parry: f32, pub self_time: f32, pub no_block: bool }
impl Default for Mods {
    fn default() -> Self { Mods { dmg: 1.0, taken: 1.0, speed: 1.0, size: 1.0, atk_speed: 1.0, meter_gain: 1.0, foe_time: 1.0, dodge: 0.0, kb: 1.0, steal: 0.0, parry: 1.0, self_time: 1.0, no_block: false } }
}
/// Multipliers Combat applies. size/atkSpeed/meterGain/foeTime multiply; dodge takes the best one.
pub fn mods(f: &Fighter) -> Mods {
    let mut m = Mods::default();
    m.size = f.cheat_size;
    for b in &f.buffs {
        if b.delay > 0.0 && b.t < b.delay { continue; }
        m.self_time *= b.self_time;
        if b.no_block { m.no_block = true; }
        m.dmg *= b.dmg;
        m.taken *= b.taken;
        m.speed *= b.speed;
        m.size *= b.size;
        m.atk_speed *= b.atk_speed;
        m.meter_gain *= b.meter_gain;
        m.foe_time *= b.foe_time;
        m.dodge = m.dodge.max(b.dodge);
        m.kb *= b.kb;
        m.steal = m.steal.max(b.steal);
        m.parry *= b.parry;
    }
    m
}
pub fn has_buff(f: &Fighter, id: &str) -> bool { f.buffs.iter().any(|b| b.id == id) }
pub fn remove_buff(f: &mut Fighter, id: &str) { f.buffs.retain(|b| b.id != id); }
pub fn add_buff(f: &mut Fighter, mut b: Buff) {
    b.t = 0.0;
    if let Some(slot) = f.buffs.iter_mut().find(|x| x.id == b.id) { *slot = b; } else { f.buffs.push(b); }
}
/// 0..1 strength of a buff on f (fades in over 0.4s and out over the last 1s)
pub fn buff_left(f: &Fighter, id: &str) -> f32 {
    f.buffs.iter().find(|b| b.id == id).map(|b| clamp((b.t / 0.4).min(b.dur - b.t), 0.0, 1.0)).unwrap_or(0.0)
}
fn end_fatty(f: &mut Fighter) {
    if let Some(base) = f.base_max_hp.take() {
        f.max_hp = base;
        f.hp = f.hp.min(f.max_hp);
    }
}
fn mouth_x(f: &Fighter) -> f32 { f.x + f.facing * 25.0 }
fn mouth_y(f: &Fighter) -> f32 { f.y - 195.0 }

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Pickup {
    pub id: &'static str,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub rot: f32,
    pub vr: f32,
    pub chute: bool,
    pub chute_t: f32,
    pub landed: bool,
    pub touched: bool,
    pub life: f32,
    pub age: f32,
    pub land_t: f32,
    pub seed: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Near { pub x: f32, pub id: &'static str, pub landed: bool, pub dist: f32 }

#[derive(Clone, Copy)]
struct Part { x: f32, y: f32, vx: f32, vy: f32, age: f32, life: f32, s0: f32, s1: f32, a: f32, drag: f32, lift: f32, color: &'static str, var: u8 }
struct Hotbox { x: f32, y: f32, t: f32, acc: f32 }

const CAP: usize = 400;
const SPR: u32 = 128;

pub struct Stash {
    pub clock: f32,
    spawn_t: f32,
    pub pickups: Vec<Pickup>,
    hb: Option<Hotbox>,
    pub flash: f32,
    timers: Vec<(f32, &'static str)>,
    parts: Vec<Part>,
    sprites: HashMap<&'static str, [Img; 3]>,
}
impl Default for Stash {
    fn default() -> Self {
        Stash { clock: 0.0, spawn_t: 6.0, pickups: vec![], hb: None, flash: 0.0, timers: vec![], parts: Vec::with_capacity(CAP), sprites: HashMap::new() }
    }
}

impl Stash {
    pub fn emit(&mut self, x: f32, y: f32, vx: f32, vy: f32, life: f32, s0: f32, s1: f32, a: f32, color: &'static str, drag: f32, lift: f32) {
        if !x.is_finite() || !y.is_finite() { return; }
        let p = Part { x, y, vx, vy, age: 0.0, life: if life > 0.05 { life } else { 0.05 }, s0, s1, a, drag, lift, color, var: ((rnd() * 3.0) as u8) % 3 };
        if self.parts.len() < CAP { self.parts.push(p); } else { let i = ((rnd() * CAP as f32) as usize) % CAP; self.parts[i] = p; }
    }
    pub fn emit_d(&mut self, x: f32, y: f32, vx: f32, vy: f32, life: f32, s0: f32, s1: f32, a: f32, color: &'static str) {
        self.emit(x, y, vx, vy, life, s0, s1, a, color, 1.4, 18.0)
    }
    /// Emit a smoke puff (world coords).
    pub fn puff(&mut self, x: f32, y: f32, n: i32, color: &'static str) {
        let n = clamp(if n == 0 { 8.0 } else { n as f32 }, 1.0, 150.0) as i32;
        for _ in 0..n {
            let a = rnd() * TAU;
            let sp = rndr(20.0, 95.0);
            self.emit_d(x + rndr(-12.0, 12.0), y + rndr(-12.0, 12.0), a.cos() * sp, a.sin() * sp * 0.6 - rndr(10.0, 40.0),
                rndr(1.3, 2.6), rndr(18.0, 36.0), rndr(70.0, 140.0), rndr(0.45, 0.75), color);
        }
    }
    /// LAN re-sync: the pickups on the floor and the next drop.
    pub fn net_snap(&self, v: &mut Vec<u8>) {
        let l: Vec<(u8, &Pickup)> = self.pickups.iter().filter_map(|p| ORDER.iter().position(|o| *o == p.id).map(|i| (i as u8, p))).take(24).collect();
        v.push(l.len() as u8); v.extend(self.spawn_t.to_bits().to_le_bytes());
        for (i, p) in l {
            v.push(i); v.push(p.chute as u8 | (p.landed as u8) << 1 | (p.touched as u8) << 2);
            for x in [p.x, p.y, p.vy, p.rot, p.vr, p.chute_t, p.life, p.age, p.land_t, p.seed] { v.extend(x.to_bits().to_le_bytes()); }
        }
    }
    pub fn net_apply(&mut self, spawn: f32, l: &[(u8, u8, Vec<f32>)]) {
        self.spawn_t = spawn;
        self.pickups = l.iter().filter_map(|(i, f, v)| ORDER.get(*i as usize).map(|id| Pickup { id, x: v[0], y: v[1], vy: v[2], rot: v[3], vr: v[4], chute: f & 1 != 0, chute_t: v[5],
            landed: f & 2 != 0, touched: f & 4 != 0, life: v[6], age: v[7], land_t: v[8], seed: v[9] })).collect();
    }
    /// A clean slate for a LAN match (keeps only the cached sprites).
    pub fn net_reset(&mut self) { let sprites = std::mem::take(&mut self.sprites); *self = Stash { sprites, ..Default::default() }; }
    fn later(&mut self, d: f32, s: &'static str) { self.timers.push((d, s)); }

    fn update_parts(&mut self, dt: f32) {
        let mut i = self.parts.len();
        while i > 0 {
            i -= 1;
            let p = &mut self.parts[i];
            p.age += dt;
            if p.age >= p.life { self.parts.swap_remove(i); continue; }
            let d = 1.0 - (p.drag * dt).min(0.9);
            p.vx *= d;
            p.vy = p.vy * d - p.lift * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
    }

    pub fn sprites_for(&mut self, c: &mut Ctx, color: &'static str) -> [Img; 3] {
        if let Some(s) = self.sprites.get(color) { return *s; }
        if self.sprites.len() > 24 && color != SMOKE { return self.sprites_for(c, SMOKE); }
        let arr = [make_sprite(c, color, 1), make_sprite(c, color, 2), make_sprite(c, color, 3)];
        self.sprites.insert(color, arr);
        arr
    }

    fn draw_parts(&mut self, c: &mut Ctx, cam_x: f32, w: f32) {
        if self.parts.is_empty() { return; }
        let ga = c.get_alpha();
        for i in 0..self.parts.len() {
            let p = self.parts[i];
            let k = p.age / p.life;
            let e = 1.0 - (1.0 - k) * (1.0 - k);
            let s = p.s0 + (p.s1 - p.s0) * e;
            let h = s * 0.5;
            if p.x + h < cam_x - 60.0 || p.x - h > cam_x + w + 60.0 { continue; }
            let mut a = p.a * (1.0 - k);
            if p.age < 0.15 { a *= p.age / 0.15; }
            if a <= 0.01 { continue; }
            let spr = self.sprites_for(c, p.color);
            c.global_alpha(ga * a);
            c.draw_image_wh(spr[p.var as usize % 3], p.x - h, p.y - h, s, s);
        }
        c.global_alpha(ga);
    }

    fn hotbox_at(&mut self, x: f32, y: f32) {
        self.hb = Some(Hotbox { x, y, t: 0.0, acc: 0.0 });
        self.flash = self.flash.max(0.85);
        for i in 0..55 {
            let a = rnd() * TAU;
            let d = rndr(0.0, 150.0);
            let (cs, sn) = (a.cos(), a.sin());
            self.emit(x + cs * d, y + sn * d * 0.7, cs * rndr(40.0, 160.0), sn * rndr(30.0, 110.0) - 20.0,
                rndr(2.8, 4.4), rndr(80.0, 150.0), rndr(220.0, 330.0), rndr(0.55, 0.85), if i % 3 != 0 { HOT } else { SMOKE_THICK }, 0.9, 10.0);
        }
    }
    fn update_hotbox(&mut self, dt: f32) {
        let Some(hb) = self.hb.as_mut() else { return };
        hb.t += dt;
        let (hx, hy, ht) = (hb.x, hb.y, hb.t);
        let mut n = 0;
        if ht < 3.0 {
            hb.acc += dt * 20.0;
            while hb.acc >= 1.0 { hb.acc -= 1.0; n += 1; }
        }
        for _ in 0..n {
            let a = rnd() * TAU;
            let d = rndr(20.0, 190.0);
            let (cs, sn) = (a.cos(), a.sin());
            self.emit(hx + cs * d, hy + sn * d * 0.6 + 30.0, cs * rndr(20.0, 90.0), -rndr(10.0, 60.0),
                rndr(2.4, 3.8), rndr(90.0, 140.0), rndr(200.0, 300.0), rndr(0.45, 0.75), HOT, 0.9, 10.0);
        }
        if ht > 7.0 { self.hb = None; }
    }
    fn draw_hotbox(&self, c: &mut Ctx) {
        let Some(hb) = &self.hb else { return };
        let a = fog_alpha(hb.t);
        if a <= 0.0 { return; }
        let size = 520.0 + 420.0 * (hb.t / 0.8).min(1.0) + if hb.t > 3.0 { (hb.t - 3.0) * 80.0 } else { 0.0 };
        let ga = c.get_alpha();
        c.global_alpha(ga * 0.92 * a);
        draw_fog(c, hb.x - size / 2.0, hb.y - size * 0.45, size, size * 0.9);
        c.global_alpha(ga);
    }
    pub fn hotbox_active(&self) -> bool { self.hb.is_some() }
}

fn fog_alpha(t: f32) -> f32 {
    if t < 0.4 { return t / 0.4; }
    if t < 3.0 { return 1.0; }
    (1.0 - (t - 3.0) / 3.5).max(0.0)
}
fn draw_fog(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32) {
    c.save();
    c.translate(x, y);
    c.scale(w / 256.0, h / 256.0);
    c.fill_style(rad(128.0, 128.0, 0.0, 128.0, 128.0, 128.0)
        .stop(0.0, "rgba(218,240,210,0.96)").stop(0.45, "rgba(206,234,198,0.82)").stop(0.75, "rgba(196,228,188,0.4)").stop(1.0, "rgba(190,225,185,0)"));
    c.fill_rect(0.0, 0.0, 256.0, 256.0);
    c.restore();
}
fn draw_vig(c: &mut Ctx, w: f32, h: f32, inner: (f32, f32, f32), outer: (f32, f32, f32), edge_a: f32) {
    c.save();
    c.scale(w / 320.0, h / 180.0);
    c.fill_style(rad(160.0, 90.0, 45.0, 160.0, 90.0, 190.0)
        .stop(0.0, rgba(inner.0, inner.1, inner.2, 0.0))
        .stop(0.55, rgba(inner.0, inner.1, inner.2, edge_a * 0.28))
        .stop(1.0, rgba(outer.0, outer.1, outer.2, edge_a)));
    c.fill_rect(0.0, 0.0, 320.0, 180.0);
    c.restore();
}

fn make_sprite(c: &mut Ctx, color: &str, seed: u32) -> Img {
    let img = c.create_image(SPR, SPR);
    c.begin_offscreen(img, true);
    let mut s: u64 = seed as u64 * 7919 + 17;
    let mut r = || { s = (s * 9301 + 49297) % 233280; s as f32 / 233280.0 };
    let mut blobs = vec![(64.0f32, 66.0f32, 42.0f32)];
    for _ in 0..4 {
        let a = r() * TAU;
        let d = 12.0 + r() * 12.0;
        blobs.push((64.0 + a.cos() * d, 64.0 + a.sin() * d * 0.8, 20.0 + r() * 12.0));
    }
    for b in &blobs {
        c.fill_style(rad(b.0, b.1, 0.0, b.0, b.1, b.2).stop(0.0, "rgba(255,255,255,0.55)").stop(0.55, "rgba(255,255,255,0.28)").stop(1.0, "rgba(255,255,255,0)"));
        c.begin_path();
        c.circle(b.0, b.1, b.2);
        c.fill();
    }
    c.comp("source-in");
    c.fill_style(color);
    c.fill_rect(0.0, 0.0, SPR as f32, SPR as f32);
    c.comp("source-atop");
    c.fill_style(lin(0.0, 14.0, 0.0, 118.0).stop(0.0, "rgba(255,255,255,0.25)").stop(1.0, "rgba(0,0,0,0.16)"));
    c.fill_rect(0.0, 0.0, SPR as f32, SPR as f32);
    c.comp("source-over");
    c.end_offscreen();
    img
}

// ---------------------------------------------------------------------------
// Game-side logic (needs both fighters, announcer, camera)
// ---------------------------------------------------------------------------
impl Game {
    /// Hotbox (finisher) at a world position.
    pub fn hotbox(&mut self, x: Option<f32>, y: Option<f32>) {
        let fy = self.floor_y;
        let x = x.filter(|v| v.is_finite()).unwrap_or_else(|| self.fs.get(1).map(|e| e.x).unwrap_or(1000.0));
        let y = y.filter(|v| v.is_finite()).unwrap_or(fy - 100.0);
        self.stash.hotbox_at(x, y);
        self.shake(6.0);
    }

    fn green_out(&mut self, fi: usize) {
        let f = &mut self.fs[fi];
        f.high = 40.0;
        f.stun_t = 2.0;
        f.ex_t = 0.0;
        f.ex_delay = 0.0;
        let name = f.def.name;
        let (hx, hy) = (f.x, f.y - 200.0);
        self.announce("GREENED OUT", name, 1.2);
        sfx("cough");
        for i in 0..42 {
            let a = rnd() * TAU;
            let sp = rndr(40.0, 170.0);
            self.stash.emit(hx + rndr(-20.0, 20.0), hy + rndr(-20.0, 20.0), a.cos() * sp, a.sin() * sp * 0.7 - 30.0,
                rndr(1.6, 3.0), rndr(30.0, 60.0), rndr(120.0, 200.0), rndr(0.5, 0.8), if i % 2 != 0 { GREEN_PUFF } else { SMOKE }, 1.2, 22.0);
        }
        if fi == 0 { self.stash.flash = self.stash.flash.max(0.45); }
        self.shake(5.0);
    }

    /// Whiskey: the 3rd drink before they wear off knocks you out cold.
    fn black_out(&mut self, fi: usize) {
        let f = &mut self.fs[fi];
        f.drinks = 0;
        f.drink_t = 0.0;
        remove_buff(f, "booze");
        remove_buff(f, "absinthe");
        f.stun_t = f.stun_t.max(BLACKOUT_STUN);
        f.black_t = BLACKOUT_STUN + 0.6;
        f.ex_t = 0.0;
        f.ex_delay = 0.0;
        let name = f.def.name;
        self.announce("BLACKED OUT", name, 1.4);
        self.pop_on(fi, "zzz...", "#e0a32a");
        self.shake(8.0);
    }

    /// Floating text over a fighter's head.
    pub fn pop_on(&mut self, fi: usize, text: &str, color: &str) {
        let (x, y) = (self.fs[fi].x, self.fs[fi].y - 280.0);
        self.pop(x, y, text, color);
    }

    pub fn apply_item(&mut self, fi: usize, id: &'static str) {
        let oi = 1 - fi;
        let max_hp = { let m = self.fs[fi].max_hp; if m > 0.0 { m } else { 1000.0 } };
        match id {
            "joint" => add_buff(&mut self.fs[fi], Buff { regen: max_hp * 0.2 / 6.0, ..Buff::new("joint", 6.0) }),
            "bong" => {
                let f = &mut self.fs[fi];
                f.meter = clamp(f.meter + 40.0, 0.0, 100.0);
                add_buff(f, Buff { taken: 0.6, speed: 0.8, ..Buff::new("bong", 5.0) });
            }
            "bubbler" => {
                let f = &mut self.fs[fi];
                f.hp = max_hp.min(f.hp + max_hp * 0.12);
                f.stun_t = 0.0;
                add_buff(f, Buff { instant: true, ..Buff::new("bubbler", 1.2) });
            }
            "pipe" => add_buff(&mut self.fs[fi], Buff { dmg: 1.35, ..Buff::new("pipe", 6.0) }),
            "cart" => {
                let f = &mut self.fs[fi];
                f.meter = clamp(f.meter + 60.0, 0.0, 100.0);
                add_buff(f, Buff { instant: true, ..Buff::new("cart", 1.2) });
            }
            "vape" => {
                let f = &mut self.fs[fi];
                add_buff(f, Buff { speed: 1.25, ..Buff::new("vape", 6.0) });
                f.vape_juice = VAPE_JUICE;
                let (mx, my) = (mouth_x(f) + f.facing * 30.0, mouth_y(f) + 10.0);
                self.stash.puff(mx, my, 10, VAPE_CLOUD);
                self.pop_on(fi, "NIC BUZZ  •  TRICKS READY", "#ff2bd6");
            }
            "fatty" => {
                let f = &mut self.fs[fi];
                if f.base_max_hp.is_none() { f.base_max_hp = Some(max_hp); }
                let base = f.base_max_hp.unwrap_or(max_hp);
                f.max_hp = (base * 1.25).round();
                f.hp = f.max_hp.min(f.hp + base * 0.25);
                add_buff(f, Buff { speed: 1.2, dmg: 1.3, size: 1.3, ..Buff::new("fatty", 12.0) });
                self.announce("SNOOP'S FATTIEST FATTY", "BIGGER  •  FASTER  •  STRONGER", 1.5);
                self.shake(6.0);
            }
            "acid" => { add_buff(&mut self.fs[fi], Buff { foe_time: 0.75, meter_gain: 1.5, ..Buff::new("acid", 8.0) }); self.pop_on(fi, "TIME IS MELTING", "#ff5ad1"); }
            "shrooms" => { add_buff(&mut self.fs[fi], Buff { dodge: 0.3, dmg: 0.9, ..Buff::new("shrooms", 8.0) }); self.pop_on(fi, "PHASING OUT", "#c58bff"); }
            "peyote" => { add_buff(&mut self.fs[fi], Buff::new("peyote", 8.0)); self.pop_on(fi, "SPIRIT GUIDE", "#ffa24d"); }
            "adderall" => {
                add_buff(&mut self.fs[fi], Buff { match_long: true, atk_speed: 1.1, meter_gain: 1.15, speed: 1.05, ..Buff::new("adderall", 0.0) });
                self.pop_on(fi, "LOCKED IN", "#ff8c1a");
            }
            "coke" => {
                remove_buff(&mut self.fs[fi], "crash");
                add_buff(&mut self.fs[fi], Buff { speed: 1.45, atk_speed: 1.25, ..Buff::new("coke", 6.0) });
                self.pop_on(fi, "ROCKET FUEL", "#eef3ff");
            }
            "ketamine" => {
                self.fs[fi].stun_t = 0.0;
                add_buff(&mut self.fs[fi], Buff { taken: 0.5, speed: 0.65, ..Buff::new("ketamine", 7.0) });
                self.pop_on(fi, "K-HOLE", "#8fd3ff");
            }
            "dmt" => {
                add_buff(&mut self.fs[fi], Buff { foe_time: 0.5, ..Buff::new("dmt", 5.0) });
                self.announce("BREAKTHROUGH", "THE MACHINE ELVES SAY HI", 1.1);
            }
            "molly" => { add_buff(&mut self.fs[fi], Buff { regen: max_hp * 0.18 / 8.0, steal: 0.25, ..Buff::new("molly", 8.0) }); self.pop_on(fi, "LOVE YOU MAN", "#ff7ab8"); }
            "whippets" => { add_buff(&mut self.fs[fi], Buff { kb: 1.8, dmg: 1.1, ..Buff::new("whippets", 4.0) }); self.pop_on(fi, "WAH-WAH-WAH", "#c9d6e6"); }
            "brownie" => {
                add_buff(&mut self.fs[fi], Buff { delay: 4.0, dmg: 1.3, taken: 0.75, regen: max_hp * 0.1 / 10.0, ..Buff::new("brownie", 14.0) });
                self.pop_on(fi, "...NOTHING YET", "#c98a4b");
            }
            "lean" => { add_buff(&mut self.fs[fi], Buff { taken: 0.7, self_time: 0.8, foe_time: 0.8, ..Buff::new("lean", 8.0) }); self.pop_on(fi, "SLOOOW DOWN", "#b04dff"); }
            "salvia" => {
                if self.fs.len() > 1 && self.fs[oi].hp > 0.0 {
                    let x = self.fs[fi].x;
                    self.fs[fi].x = self.fs[oi].x;
                    self.fs[oi].x = x;
                    self.fs[fi].facing = -self.fs[fi].facing;
                    self.fs[oi].facing = -self.fs[oi].facing;
                    self.fs[oi].stun_t = self.fs[oi].stun_t.max(1.2);
                    self.pop_on(oi, "WHERE AM I", "#3fd99a");
                }
                add_buff(&mut self.fs[fi], Buff::new("salvia", 5.0));
                self.shake(8.0);
            }
            "ayahuasca" => {
                let f = &mut self.fs[fi];
                f.hp = max_hp.min(f.hp + max_hp * 0.25);
                f.stun_t = 0.0;
                remove_buff(f, "crash");
                add_buff(f, Buff { regen: max_hp * 0.05 / 6.0, ..Buff::new("ayahuasca", 6.0) });
                self.pop_on(fi, "THE VINE PROVIDES", "#4caf50");
            }
            "poppers" => { add_buff(&mut self.fs[fi], Buff { atk_speed: 1.5, dmg: 1.2, ..Buff::new("poppers", 3.0) }); self.pop_on(fi, "HEAD RUSH", "#ff3b3b"); }
            "bathsalts" => {
                add_buff(&mut self.fs[fi], Buff { dmg: 1.4, speed: 1.15, no_block: true, ..Buff::new("bathsalts", 7.0) });
                self.pop_on(fi, "FERAL", "#ff6a00");
                self.shake(6.0);
            }
            "xanax" => {
                let f = &mut self.fs[fi];
                f.high = (f.high - 45.0).max(0.0);
                add_buff(f, Buff { parry: 2.0, speed: 0.92, ..Buff::new("xanax", 10.0) });
                self.pop_on(fi, "CHILLED OUT", "#f3e7b8");
            }
            "booze" | "absinthe" => {
                let f = &mut self.fs[fi];
                f.drinks += if id == "absinthe" { 2 } else { 1 };
                f.drink_t = 0.0;
                if f.drinks >= BLACKOUT_AT {
                    self.black_out(fi);
                } else if id == "booze" {
                    let two = f.drinks >= 2;
                    add_buff(f, Buff { dmg: 1.2, taken: 0.85, speed: if two { 0.94 } else { 1.0 }, ..Buff::new("booze", 10.0) });
                    self.pop_on(fi, if two { "ONE MORE...?" } else { "LIQUID COURAGE" }, "#e0a32a");
                } else {
                    add_buff(f, Buff { dmg: 1.3, speed: 0.95, ..Buff::new("absinthe", 8.0) });
                    self.pop_on(fi, "THE GREEN FAIRY SAYS HI", "#7dff4d");
                }
            }
            "dabs" => {
                let f = &mut self.fs[fi];
                f.meter = clamp(f.meter + 70.0, 0.0, 100.0);
                add_buff(f, Buff { dmg: 1.1, ..Buff::new("dabs", 6.0) });
                self.pop_on(fi, "COUGH COUGH COUGH", "#ffcf33");
                self.stash.later(0.9, "inhale");
            }
            "cigar" => { add_buff(&mut self.fs[fi], Buff { dmg: 1.15, taken: 0.9, ..Buff::new("cigar", 8.0) }); self.pop_on(fi, "BOSS MODE", "#b07a4a"); }
            "2cb" => { add_buff(&mut self.fs[fi], Buff { dmg: 1.15, speed: 1.1, meter_gain: 1.4, ..Buff::new("2cb", 8.0) }); self.pop_on(fi, "RAINBOW BODY", "#ff9de2"); }
            "toad" => {
                if self.fs.len() > 1 && self.fs[oi].hp > 0.0 {
                    self.fs[oi].stun_t = self.fs[oi].stun_t.max(1.6);
                    self.pop_on(oi, "...WHITE...", "#ffffff");
                }
                let f = &mut self.fs[fi];
                f.hp = max_hp.min(f.hp + max_hp * 0.2);
                add_buff(f, Buff::new("toad", 4.0));
                self.announce("WHITE-OUT", "EGO: TEMPORARILY UNAVAILABLE", 1.1);
                self.shake(6.0);
            }
            "dxm" => { add_buff(&mut self.fs[fi], Buff { taken: 0.6, speed: 0.8, ..Buff::new("dxm", 8.0) }); self.pop_on(fi, "ROBO-WALK ENGAGED", "#ff4d6d"); }
            "kratom" => { add_buff(&mut self.fs[fi], Buff { regen: max_hp * 0.12 / 8.0, speed: 1.1, ..Buff::new("kratom", 8.0) }); self.pop_on(fi, "LEAF TEA BUZZ", "#8bbf5a"); }
            "kava" => {
                let f = &mut self.fs[fi];
                f.high = (f.high - 25.0).max(0.0);
                add_buff(f, Buff { taken: 0.85, parry: 1.5, ..Buff::new("kava", 8.0) });
                self.pop_on(fi, "NUMB LIPS, CALM MIND", "#c9a86a");
            }
            "nutmeg" => { add_buff(&mut self.fs[fi], Buff { delay: 6.0, dmg: 1.25, speed: 0.85, ..Buff::new("nutmeg", 14.0) }); self.pop_on(fi, "...STILL NOTHING", "#a0522d"); }
            "spice" => {
                add_buff(&mut self.fs[fi], Buff { taken: 0.55, dmg: 1.25, speed: 0.6, ..Buff::new("spice", 7.0) });
                self.pop_on(fi, "ZOMBIE MODE", "#9be15d");
                self.shake(5.0);
            }
            _ => {}
        }

        // sounds
        if smokeless(id) {
            sfx(smokeless_sfx(id));
        } else if lit(id) {
            sfx("lighter");
            self.stash.later(0.18, if id == "bong" || id == "bubbler" { "bubble" } else { "inhale" });
        } else {
            sfx("inhale");
        }

        // exhale after the hit (nothing to exhale for pills / tabs / buttons)
        let clock = self.stash.clock;
        let f = &mut self.fs[fi];
        f.stash_item = Some(id);
        f.last_item = Some(id);
        f.ex_item = Some(id);
        f.ex_delay = if smokeless(id) { 0.0 } else { 0.5 };
        f.ex_t = 0.0;
        f.ex_acc = 0.0;

        // high
        let it = item(id);
        let gain = if matches!(id, "xanax" | "booze" | "vape" | "cigar" | "kava" | "absinthe") { 0.0 } else {
            clamp(it.high + rndr(-3.0, 3.0), if id == "adderall" { 5.0 } else if id == "whippets" { 10.0 } else { 20.0 }, 40.0)
        };
        f.high = (f.high + gain).min(100.0);
        f.stash_last = clock;
        if f.high >= 100.0 { self.green_out(fi); }
    }

    /// E near a pickup: use it. Returns false if nothing is in reach.
    pub fn stash_try_use(&mut self, fi: usize) -> bool {
        let f = &self.fs[fi];
        if !f.on_ground || f.hp <= 0.0 { return false; }
        let mut best: Option<usize> = None;
        let mut bd = PICK_RADIUS + 0.001;
        for (i, p) in self.stash.pickups.iter().enumerate() {
            if !p.landed { continue; }
            let d = (p.x - f.x).abs();
            if d <= bd { bd = d; best = Some(i); }
        }
        let Some(b) = best else { return false };
        let p = self.stash.pickups.remove(b);
        self.apply_item(fi, p.id);
        true
    }

    pub fn stash_nearest(&self, fi: usize) -> Option<Near> {
        let f = self.fs.get(fi)?;
        let (mut best, mut bd, mut fall, mut fd) = (None, f32::INFINITY, None, f32::INFINITY);
        for p in &self.stash.pickups {
            let d = (p.x - f.x).abs();
            if p.landed { if d < bd { bd = d; best = Some(p); } } else if d < fd { fd = d; fall = Some(p); }
        }
        if let Some(p) = best { return Some(Near { x: p.x, id: p.id, landed: true, dist: bd }); }
        fall.map(|p| Near { x: p.x, id: p.id, landed: false, dist: fd })
    }

    fn tick_fighter_stash(&mut self, fi: usize, dt: f32) {
        let fighting = self.fight_phase == "fight";
        let clock = self.stash.clock;
        let mut pops: Vec<(&'static str, &'static str)> = vec![];
        let mut shake = 0.0f32;
        {
            let f = &mut self.fs[fi];
            let mut i = f.buffs.len();
            let mut ended_fatty = false;
            let mut crash_now = false;
            while i > 0 {
                i -= 1;
                let b = &mut f.buffs[i];
                b.t += dt;
                let mut kicked_now = None;
                if b.delay > 0.0 && !b.kicked && b.t >= b.delay {
                    b.kicked = true;
                    kicked_now = Some(b.id == "nutmeg");
                }
                let (regen, delay, bt, ml, dur) = (b.regen, b.delay, b.t, b.match_long, b.dur);
                if let Some(nut) = kicked_now {
                    pops.push(if nut { ("OH NO. IT HIT.", "#a0522d") } else { ("IT HIT.", "#c98a4b") });
                    f.high = (f.high + 20.0).min(99.0);
                    shake = shake.max(4.0);
                }
                if regen > 0.0 && fighting && f.hp > 0.0 && !(delay > 0.0 && bt < delay) { f.hp += regen * dt; }
                if !ml && bt >= dur {
                    let b = f.buffs.remove(i);
                    if b.id == "fatty" { ended_fatty = true; }
                    if b.id == "coke" && !b.cheat { crash_now = true; }
                }
            }
            if ended_fatty { end_fatty(f); }
            if crash_now { add_buff(f, crash()); pops.push(("CRASHING...", "#9aa3b0")); }
            if has_buff(f, "ketamine") && f.stun_t > 0.0 && f.black_t <= 0.0 { f.stun_t = 0.0; }
            // spice: every so often you just... stop, staring at nothing
            if has_buff(f, "spice") && fighting && f.stun_t <= 0.0 && rnd() < dt * 0.35 { f.stun_t = 0.6; pops.push(("...", "#9be15d")); }
            // drinks wear off one at a time; the blackout screen fades back in
            if f.drinks > 0 { f.drink_t += dt; if f.drink_t >= DRINK_FADE { f.drinks -= 1; f.drink_t = 0.0; } }
            if f.black_t > 0.0 { f.black_t = (f.black_t - dt).max(0.0); }
            if f.hp > f.max_hp { f.hp = f.max_hp; }
            f.meter = clamp(f.meter, 0.0, 100.0);
            if clock - f.stash_last > 3.0 { f.high = (f.high - 6.0 * dt).max(0.0); }
        }
        for (t, c) in pops { self.pop_on(fi, t, c); }
        if shake > 0.0 { self.shake(shake); }
        if self.fs[fi].high >= 100.0 { self.green_out(fi); }

        let f = &mut self.fs[fi];
        let fc = if f.facing == 0.0 { 1.0 } else { f.facing };
        let (mx, my) = (mouth_x(f), mouth_y(f));
        let st = &mut self.stash;
        // exhale sequence
        if f.ex_delay > 0.0 {
            f.ex_delay -= dt;
            if f.ex_item.map(lit).unwrap_or(false) && rnd() < dt * 14.0 {
                st.emit_d(mx + fc * 22.0, my + 8.0, rndr(-10.0, 10.0), rndr(-45.0, -20.0), rndr(0.8, 1.4), 6.0, rndr(24.0, 40.0), 0.35, SMOKE);
            }
            if f.ex_delay <= 0.0 {
                let cfg = ex(f.ex_item.unwrap_or("joint"));
                f.ex_t = cfg.dur;
                f.ex_acc = 0.0;
                if f.high > 60.0 && rnd() < 0.45 {
                    sfx("cough");
                    st.puff(mx, my, 6, cfg.color);
                }
            }
        } else if f.ex_t > 0.0 {
            f.ex_t -= dt;
            let cfg = ex(f.ex_item.unwrap_or("joint"));
            f.ex_acc += dt * cfg.rate;
            let fvx = f.vx * 0.3;
            while f.ex_acc >= 1.0 {
                f.ex_acc -= 1.0;
                st.emit(mx, my + rndr(-4.0, 4.0), fc * rndr(cfg.v * 0.55, cfg.v) + fvx, rndr(-50.0, -5.0),
                    rndr(1.2, 2.2), rndr(10.0, 18.0), rndr(cfg.s * 0.6, cfg.s), rndr(0.4, 0.65), cfg.color, 1.6, 20.0);
            }
        }
        // ambient head haze when very high
        if f.high > 55.0 && rnd() < dt * ((f.high - 55.0) / 45.0) * 3.0 {
            st.emit(f.x + rndr(-18.0, 18.0), f.y - 232.0, rndr(-12.0, 12.0), rndr(-35.0, -20.0), rndr(1.4, 2.2), 10.0, rndr(40.0, 60.0), 0.22, GREEN_PUFF, 1.0, 12.0);
        }
    }

    fn pick_id(&self) -> &'static str {
        // no point dropping Adderall once both fighters are already locked in
        let skip_add = self.fs.len() > 1 && has_buff(&self.fs[0], "adderall") && has_buff(&self.fs[1], "adderall");
        let tot: f32 = ORDER.iter().filter(|i| !(skip_add && **i == "adderall")).map(|i| weight(i)).sum();
        let mut r = rnd() * tot;
        for id in ORDER.iter() {
            if skip_add && *id == "adderall" { continue; }
            r -= weight(id);
            if r <= 0.0 { return id; }
        }
        "joint"
    }

    fn spawn_pickup(&mut self) {
        let cx = self.cam.x;
        let aw = self.arena_w;
        let mut x = clamp(rndr(cx + 120.0, cx + 1160.0), 80.0, aw - 80.0);
        for _ in 0..6 {
            if self.stash.pickups.iter().all(|p| (p.x - x).abs() >= 140.0) { break; }
            x = clamp(rndr(cx + 120.0, cx + 1160.0), 80.0, aw - 80.0);
        }
        let chute = rnd() < 0.55;
        let id = self.pick_id();
        self.stash.pickups.push(Pickup {
            id, x, y: -70.0, vy: if chute { 60.0 } else { 0.0 }, rot: rndr(-0.4, 0.4), vr: if chute { 0.0 } else { rndr(-6.0, 6.0) },
            chute, chute_t: 0.0, landed: false, touched: false, life: PICK_LIFE, age: 0.0, land_t: 0.0, seed: rnd() * 10.0,
        });
    }
    /// Spawn a specific item (cheats / net sync).
    pub fn spawn_item_at(&mut self, id: &'static str, x: f32) {
        self.stash.pickups.push(Pickup {
            id, x, y: -70.0, vy: 60.0, rot: 0.0, vr: 0.0, chute: true, chute_t: 0.0, landed: false, touched: false, life: PICK_LIFE, age: 0.0, land_t: 0.0, seed: rnd() * 10.0,
        });
    }

    fn update_pickups(&mut self, dt: f32) {
        let fy = self.floor_y;
        let st = &mut self.stash;
        let mut i = st.pickups.len();
        let mut drop_sfx = false;
        while i > 0 {
            i -= 1;
            let mut p = st.pickups[i].clone();
            p.age += dt;
            if p.chute_t > 0.0 { p.chute_t = (p.chute_t - dt).max(0.0); }
            if !p.landed {
                if p.chute {
                    p.vy += (170.0 - p.vy) * (dt * 3.0).min(1.0);
                    p.x += (p.age * 2.2 + p.seed).sin() * 30.0 * dt;
                    p.rot = (p.age * 2.2 + p.seed).sin() * 0.25;
                } else {
                    p.vy += 1500.0 * dt;
                    p.rot += p.vr * dt;
                }
                p.y += p.vy * dt;
                if p.y >= fy {
                    p.y = fy;
                    if !p.touched {
                        p.touched = true;
                        drop_sfx = true;
                        for _ in 0..5 {
                            st.emit(p.x + rndr(-22.0, 22.0), fy - 4.0, rndr(-60.0, 60.0), rndr(-40.0, -10.0), rndr(0.5, 0.9), 8.0, rndr(26.0, 42.0), 0.35, DUST, 3.0, 0.0);
                        }
                    }
                    if p.chute {
                        p.chute = false;
                        p.chute_t = 1.2;
                        p.vy = -130.0;
                        p.vr = rndr(-2.0, 2.0);
                    } else if p.vy > 220.0 {
                        p.vy = -p.vy * 0.42;
                        p.vr *= 0.5;
                    } else {
                        p.landed = true;
                        p.vy = 0.0;
                        p.land_t = 0.0;
                    }
                }
                st.pickups[i] = p;
            } else {
                p.land_t += dt;
                p.life -= dt;
                p.rot *= 1.0 - (dt * 10.0).min(1.0);
                if p.life <= 0.0 {
                    st.puff(p.x, fy - 30.0, 5, SMOKE);
                    st.pickups.remove(i);
                } else {
                    st.pickups[i] = p;
                }
            }
        }
        if drop_sfx { sfx("drop"); }
    }

    pub fn stash_reset(&mut self) {
        let st = &mut self.stash;
        st.pickups.clear();
        st.parts.clear();
        st.hb = None;
        st.flash = 0.0;
        st.timers.clear();
        st.spawn_t = rndr(5.0, 7.0);
        for f in self.fs.iter_mut() {
            // match-long buffs (Adderall) survive between rounds; everything else wears off
            f.buffs.retain(|b| b.match_long);
            if f.base_max_hp.is_some() { end_fatty(f); f.hp = f.max_hp; }
            f.high = 0.0;
            f.stash_last = -99.0;
            f.ex_delay = 0.0;
            f.ex_t = 0.0;
            f.ex_acc = 0.0;
            f.ex_item = None;
            f.drinks = 0;
            f.drink_t = 0.0;
            f.black_t = 0.0;
            f.vape_juice = 0;
            f.trick_chain = 0;
            f.last_trick = None;
        }
    }

    pub fn stash_update(&mut self, dt: f32) {
        let dt = if dt > 0.0 { dt.min(0.1) } else { 0.0 };
        self.stash.clock += dt;
        let mut i = self.stash.timers.len();
        while i > 0 {
            i -= 1;
            self.stash.timers[i].0 -= dt;
            if self.stash.timers[i].0 <= 0.0 { let (_, s) = self.stash.timers.remove(i); sfx(s); }
        }
        // spawning (a LAN guest gets pickups from the host)
        if self.fight_phase == "fight" && !self.net_guest {
            self.stash.spawn_t -= dt;
            if self.stash.spawn_t <= 0.0 {
                if self.stash.pickups.len() < MAX_PICKUPS { self.spawn_pickup(); self.stash.spawn_t = rndr(7.0, 11.0); } else { self.stash.spawn_t = 1.5; }
            }
        }
        for fi in 0..self.fs.len() { self.tick_fighter_stash(fi, dt); }
        self.update_pickups(dt);
        self.stash.update_hotbox(dt);
        self.stash.update_parts(dt);
        if self.stash.flash > 0.0 { self.stash.flash = (self.stash.flash - dt * 1.2).max(0.0); }
    }

    pub fn stash_draw_world_back(&mut self, c: &mut Ctx) {
        if self.stash.pickups.is_empty() { return; }
        let fy = self.floor_y;
        let s = PICK_SIZE;
        let clock = self.stash.clock;
        let time = self.t;
        let pl_x = self.fs.first().map(|p| p.x);
        let fighting = self.fight_phase == "fight";
        c.save();
        for p in self.stash.pickups.clone().iter() {
            let it = item(p.id);
            let (r, g, b) = it.rgb;
            if p.landed && p.life < 2.5 && ((p.life * 9.0) as i32) % 2 == 0 { continue; }
            if p.landed {
                let la = (p.land_t / 0.35).min(1.0);
                let pulse = 0.5 + 0.5 * (clock * 5.0 + p.seed).sin();
                c.fill_style(lin(0.0, fy, 0.0, fy - 190.0).stop(0.0, rgba(r, g, b, 0.22 * la)).stop(1.0, rgba(r, g, b, 0.0)));
                c.begin_path();
                c.move_to(p.x - 36.0, fy);
                c.line_to(p.x - 20.0, fy - 190.0);
                c.line_to(p.x + 20.0, fy - 190.0);
                c.line_to(p.x + 36.0, fy);
                c.close_path();
                c.fill();
                c.begin_path();
                c.ellipse(p.x, fy + 2.0, 40.0 + pulse * 6.0, 10.0 + pulse * 1.5, 0.0, 0.0, TAU, false);
                c.fill_style(rgba(r, g, b, (0.16 + 0.1 * pulse) * la));
                c.fill();
                c.stroke_style(rgba(r, g, b, 0.8 * la));
                c.line_width(3.0);
                c.stroke();
                let e = (clock * 0.9 + p.seed) % 1.0;
                c.begin_path();
                c.ellipse(p.x, fy + 2.0, 40.0 + e * 34.0, 10.0 + e * 8.0, 0.0, 0.0, TAU, false);
                c.stroke_style(rgba(r, g, b, (1.0 - e) * 0.6 * la));
                c.line_width(2.0);
                c.stroke();
            } else {
                let k = clamp(1.0 - (fy - p.y) / 700.0, 0.15, 1.0);
                c.fill_style(rgba(0.0, 0.0, 0.0, 0.35 * k));
                c.begin_path();
                c.ellipse(p.x, fy + 2.0, 28.0 * k, 7.0 * k, 0.0, 0.0, TAU, false);
                c.fill();
            }
            if p.chute_t > 0.0 {
                let a = p.chute_t / 1.2;
                c.save();
                c.global_alpha(a);
                c.translate(p.x + (1.0 - a) * 40.0, p.y - s * 0.5 - (1.0 - a) * 60.0);
                c.rotate((1.0 - a) * 0.8);
                draw_chute(c, s, it);
                c.restore();
            }
            let bob = if p.landed { (clock * 3.0 + p.seed).sin() * 3.0 - 4.0 } else { 0.0 };
            c.save();
            c.translate(p.x, p.y - s * 0.5 + bob);
            c.rotate(p.rot);
            if p.chute { draw_chute(c, s, it); }
            draw_item(c, p.id, 0.0, 0.0, s, time);
            c.restore();
            if p.landed {
                let la = (p.land_t / 0.35).min(1.0);
                let ly = fy - s - 22.0 + (clock * 2.2 + p.seed).sin() * 4.0;
                let label = it.short.unwrap_or(it.name).to_uppercase();
                c.global_alpha(la);
                c.font(&format!("16px {FONT_D}"));
                c.text_align("center");
                c.text_baseline("middle");
                c.line_join("round");
                c.line_width(5.0);
                c.stroke_style("rgba(8,10,14,0.9)");
                c.stroke_text(&label, p.x, ly);
                c.fill_style(it.color);
                c.fill_text(&label, p.x, ly);
                if let Some(px) = pl_x {
                    if (px - p.x).abs() <= PICK_RADIUS && fighting {
                        let by = ly - 27.0;
                        rr(c, p.x - 12.0, by - 12.0, 24.0, 24.0, 5.0);
                        c.fill_style("#f5c400");
                        c.fill();
                        c.line_width(2.5);
                        c.stroke_style("#0d0f14");
                        c.stroke();
                        c.fill_style("#0d0f14");
                        c.font(&format!("15px {FONT_D}"));
                        c.fill_text("E", p.x, by + 1.0);
                    }
                }
                c.global_alpha(1.0);
            }
        }
        c.restore();
    }

    pub fn stash_draw_world_front(&mut self, c: &mut Ctx) {
        c.save();
        self.stash.draw_hotbox(c);
        let (cx, w) = (self.cam.x, self.w);
        self.stash.draw_parts(c, cx, w);
        c.restore();
    }

    pub fn stash_draw_screen(&mut self, c: &mut Ctx) {
        if self.versus { return; } // LAN versus: both players watch the same picture
        let Some(p) = self.fs.first() else { return };
        let (w, h) = (self.w, self.h);
        let high = if p.high.is_finite() { clamp(p.high, 0.0, 100.0) } else { 0.0 };
        let hb_a = self.stash.hb.as_ref().map(|hb| fog_alpha(hb.t)).unwrap_or(0.0);
        let mut trip = Trip::default();
        for id in TRIP_IDS { trip.set(id, buff_left(p, id)); }
        for id in ["brownie", "nutmeg"] {
            trip.set(id, if p.buffs.iter().any(|b| b.id == id && b.kicked) { buff_left(p, id) } else { 0.0 });
        }
        let tripping = trip.any();
        let drunk = if p.drinks > 0 { (p.drinks as f32 / 2.0).min(1.0) } else { 0.0 };
        let black = if p.black_t > 0.0 { p.black_t } else { 0.0 };
        let flash = self.stash.flash;
        if high <= 30.0 && flash <= 0.01 && hb_a <= 0.0 && !tripping && drunk <= 0.0 && black <= 0.0 { return; }
        let t = self.stash.clock;
        c.save();
        c.comp("source-over");
        if tripping { draw_trip(c, w, h, t, &trip); }
        if drunk > 0.0 {
            ghost(c, 0.18 + 0.17 * drunk, (t * 1.3).sin() * (8.0 + 14.0 * drunk), (t * 0.9).sin() * 5.0 * drunk, w, h);
            c.comp("soft-light");
            c.global_alpha(0.3 * drunk);
            c.fill_style("#e0a32a");
            c.fill_rect(0.0, 0.0, w, h);
            c.comp("source-over");
        }
        if high > 60.0 {
            let k = (high - 60.0) / 40.0;
            ghost(c, 0.07 + 0.09 * k, (t * 1.9).sin() * (3.0 + 5.0 * k), (t * 1.4).cos() * (2.0 + 2.0 * k), w, h);
            c.global_alpha(1.0);
            c.fill_style(hsla((t * 35.0) % 360.0, 85.0, 60.0, 0.03 + 0.04 * k));
            c.fill_rect(0.0, 0.0, w, h);
            let spr = self.stash.sprites_for(c, SMOKE);
            for i in 0..7 {
                let fi = i as f32;
                let sp = 14.0 + fi * 6.0;
                let x = ((fi * 311.0 + t * sp) % (w + 700.0)) - 350.0;
                let y = h * (0.15 + ((fi * 0.37) % 1.0) * 0.7) + (t * 0.5 + fi * 1.7).sin() * 40.0;
                let s = 360.0 + fi * 45.0;
                c.global_alpha((0.05 + 0.06 * k) * (0.6 + 0.4 * (t * 0.7 + fi).sin()));
                c.draw_image_wh(spr[i % 3], x - s / 2.0, y - s * 0.35, s, s * 0.7);
            }
        }
        if high > 30.0 {
            c.global_alpha(((high - 30.0) / 70.0).min(1.0) * 0.8);
            draw_vig(c, w, h, (24.0, 120.0, 50.0), (8.0, 70.0, 28.0), 0.9);
        }
        if high > 85.0 {
            let pulse = 0.5 + 0.5 * (t * 9.0).sin();
            c.global_alpha(((high - 85.0) / 15.0).min(1.0) * (0.2 + 0.45 * pulse));
            draw_vig(c, w, h, (205.0, 255.0, 70.0), (150.0, 235.0, 40.0), 0.75);
        }
        if hb_a > 0.0 {
            c.global_alpha(1.0);
            c.fill_style(rgba(206.0, 236.0, 198.0, 0.2 * hb_a));
            c.fill_rect(0.0, 0.0, w, h);
        }
        if flash > 0.01 {
            c.global_alpha(1.0);
            c.fill_style(rgba(228.0, 242.0, 226.0, flash * 0.75));
            c.fill_rect(0.0, 0.0, w, h);
        }
        if black > 0.0 {
            let total = BLACKOUT_STUN + 0.6;
            let el = total - black;
            let a = if el < 0.35 { el / 0.35 } else if black < 0.9 { black / 0.9 } else { 1.0 };
            c.global_alpha(clamp(a, 0.0, 1.0) * 0.97);
            c.fill_style("#000");
            c.fill_rect(0.0, 0.0, w, h);
            c.global_alpha(clamp(a, 0.0, 1.0));
            c.text_align("center");
            c.text_baseline("middle");
            c.font(&format!("44px {FONT_D}"));
            c.fill_style("#e0a32a");
            c.fill_text("YOU BLACKED OUT", w / 2.0, h / 2.0 - 20.0);
            c.font("18px Rubik");
            c.fill_style("#cfd3da");
            c.fill_text("Three whiskeys was one too many. Where did the last few seconds go?", w / 2.0, h / 2.0 + 26.0);
        }
        c.restore();
    }
}

// ---------------------------------------------------------------------------
// Trip screen FX (player's own trip only)
// ---------------------------------------------------------------------------
const TRIP_IDS: [&str; 19] = ["acid", "shrooms", "peyote", "ketamine", "dmt", "molly", "whippets", "coke", "crash", "lean", "salvia", "ayahuasca",
    "poppers", "bathsalts", "2cb", "dxm", "spice", "absinthe", "toad"];
#[derive(Default)]
struct Trip { v: Vec<(&'static str, f32)> }
impl Trip {
    fn set(&mut self, id: &'static str, k: f32) { self.v.push((id, k)); }
    fn get(&self, id: &str) -> f32 { self.v.iter().find(|x| x.0 == id).map(|x| x.1).unwrap_or(0.0) }
    fn any(&self) -> bool { self.v.iter().any(|x| x.1 > 0.0) }
}

/// `ctx.drawImage(ctx.canvas, ...)`: re-draw the frame so far, offset/scaled, at `alpha`.
pub fn ghost(c: &mut Ctx, alpha: f32, dx: f32, dy: f32, dw: f32, dh: f32) {
    if let Some(cv) = c.snapshot() {
        c.global_alpha(alpha);
        c.draw_image_sub(cv, 0.0, 0.0, cv.w as f32, cv.h as f32, dx, dy, dw, dh);
    }
}

fn draw_trip(c: &mut Ctx, w: f32, h: f32, t: f32, k: &Trip) {
    let ks = k.get("shrooms");
    if ks > 0.0 {
        if let Some(cv) = c.snapshot() {
            let n = 12;
            let sh = h / n as f32;
            let sw = cv.h as f32 / n as f32;
            c.global_alpha(0.35 * ks);
            for i in 0..n {
                let fi = i as f32;
                let dx = (t * 2.2 + fi * 0.7).sin() * 9.0 * ks;
                c.draw_image_sub(cv, 0.0, fi * sw, cv.w as f32, sw, dx, fi * sh, w, sh);
            }
        }
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, h * 0.3, w / 2.0, h / 2.0, h * 0.85).stop(0.0, "rgba(197,139,255,0)")
            .stop(1.0, rgba(120.0, 60.0, 200.0, 0.35 * ks * (0.75 + 0.25 * (t * 1.6).sin()))));
        c.fill_rect(0.0, 0.0, w, h);
    }
    let ka = k.get("acid");
    if ka > 0.0 {
        c.comp("soft-light");
        let off = (t * 220.0) % (w * 2.0);
        let mut g = lin(-w + off, 0.0, off, h);
        for i in 0..=6 { g.add_stop(i as f32 / 6.0, hsl(i as f32 * 60.0, 100.0, 55.0)); }
        c.global_alpha(0.55 * ka);
        c.fill_style(g);
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("hue");
        c.global_alpha(0.18 * ka);
        c.fill_style(hsl((t * 60.0) % 360.0, 90.0, 50.0));
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        ghost(c, 0.12 * ka, (t * 3.0).sin() * 10.0, (t * 2.3).cos() * 6.0, w, h);
    }
    let kp = k.get("peyote");
    if kp > 0.0 {
        c.global_alpha(1.0);
        c.fill_style(lin(0.0, h, 0.0, 0.0).stop(0.0, rgba(255.0, 140.0, 50.0, 0.28 * kp)).stop(0.6, rgba(255.0, 90.0, 120.0, 0.1 * kp)).stop(1.0, rgba(80.0, 40.0, 140.0, 0.16 * kp)));
        c.fill_rect(0.0, 0.0, w, h);
        c.save();
        c.comp("lighter");
        c.translate(w / 2.0, -60.0);
        c.rotate((t * 0.3).sin() * 0.2);
        for i in 0..9 {
            let fi = i as f32;
            let a = -PI / 2.0 + PI * (fi + 0.5) / 9.0 + PI / 2.0;
            c.global_alpha(0.05 * kp * (0.6 + 0.4 * (t * 1.3 + fi).sin()));
            c.fill_style("#ffb347");
            c.begin_path();
            c.move_to(0.0, 0.0);
            c.line_to((a - 0.06).cos() * 1400.0, (a - 0.06).sin() * 1400.0);
            c.line_to((a + 0.06).cos() * 1400.0, (a + 0.06).sin() * 1400.0);
            c.close_path();
            c.fill();
        }
        c.restore();
    }
    let kk = k.get("ketamine");
    if kk > 0.0 {
        c.comp("saturation");
        c.global_alpha(0.6 * kk);
        c.fill_style("#808080");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, h * 0.18, w / 2.0, h / 2.0, h * 0.75).stop(0.0, "rgba(10,20,40,0)").stop(1.0, rgba(10.0, 20.0, 40.0, 0.8 * kk)));
        c.fill_rect(0.0, 0.0, w, h);
        c.fill_style(rgba(143.0, 211.0, 255.0, 0.08 * kk));
        c.fill_rect(0.0, 0.0, w, h);
    }
    let kd = k.get("dmt");
    if kd > 0.0 {
        c.save();
        c.comp("lighter");
        c.translate(w / 2.0, h / 2.0);
        for r in 0..3 {
            let fr = r as f32;
            c.save();
            c.rotate(t * if r % 2 == 1 { -0.5 } else { 0.35 } + fr);
            c.stroke_style(hsl((t * 80.0 + fr * 90.0) % 360.0, 95.0, 65.0));
            c.global_alpha(0.22 * kd);
            c.line_width(3.0);
            let rr_ = 180.0 + fr * 170.0 + (t * 2.0 + fr).sin() * 30.0;
            for i in 0..12 {
                let a = i as f32 * PI / 6.0;
                c.begin_path();
                c.arc(a.cos() * rr_ * 0.5, a.sin() * rr_ * 0.5, rr_ * 0.5, 0.0, TAU);
                c.stroke();
            }
            c.restore();
        }
        c.restore();
        c.comp("hue");
        c.global_alpha(0.25 * kd);
        c.fill_style(hsl(260.0 + t.sin() * 40.0, 90.0, 50.0));
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
    }
    let km = k.get("molly");
    if km > 0.0 {
        let pulse = 0.5 + 0.5 * (t * 7.5).sin();
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, h * 0.35, w / 2.0, h / 2.0, h * 0.9).stop(0.0, "rgba(255,122,184,0)").stop(1.0, rgba(255.0, 90.0, 170.0, (0.18 + 0.14 * pulse) * km)));
        c.fill_rect(0.0, 0.0, w, h);
        c.fill_style("#ff7ab8");
        for i in 0..10 {
            let fi = i as f32;
            let x = (fi * 137.0 + (t + fi).sin() * 30.0).rem_euclid(w);
            let y = h - ((t * 60.0 + fi * 97.0) % (h + 60.0));
            let sz = 10.0 + (i % 3) as f32 * 5.0;
            c.global_alpha(0.35 * km);
            c.begin_path();
            c.move_to(x, y + sz * 0.6);
            c.bezier_to(x - sz, y - sz * 0.2, x - sz * 0.5, y - sz, x, y - sz * 0.35);
            c.bezier_to(x + sz * 0.5, y - sz, x + sz, y - sz * 0.2, x, y + sz * 0.6);
            c.fill();
        }
    }
    let kw = k.get("whippets");
    if kw > 0.0 {
        let ph = (t * 4.0) % 1.0;
        let sq = 1.0 + 0.025 * (t * 25.0).sin() * kw;
        ghost(c, 0.3 * kw, w * (1.0 - sq) / 2.0, h * (1.0 - sq) / 2.0, w * sq, h * sq);
        c.stroke_style("#ffffff");
        c.line_width(6.0);
        for i in 0..3 {
            let r = ((ph + i as f32 / 3.0) % 1.0) * w * 0.7;
            c.global_alpha(0.16 * kw * (1.0 - r / (w * 0.7)));
            c.begin_path();
            c.arc(w / 2.0, h / 2.0, r, 0.0, TAU);
            c.stroke();
        }
    }
    let kc = k.get("coke");
    if kc > 0.0 {
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, h * 0.45, w / 2.0, h / 2.0, h * 0.95).stop(0.0, "rgba(255,255,255,0)").stop(1.0, rgba(235.0, 245.0, 255.0, (0.14 + 0.1 * rnd()) * kc)));
        c.fill_rect(0.0, 0.0, w, h);
        c.fill_style("#ffffff");
        for _ in 0..14 {
            c.global_alpha(rnd() * 0.6 * kc);
            let (x, y, s2) = (rnd() * w, rnd() * h, 2.0 + rnd() * 3.0);
            c.fill_rect(x - s2 * 3.0, y - 1.0, s2 * 6.0, 2.0);
            c.fill_rect(x - 1.0, y - s2 * 3.0, 2.0, s2 * 6.0);
        }
    }
    let kb = k.get("brownie");
    if kb > 0.0 {
        let br = 1.0 + 0.03 * (t * 1.5).sin() * kb;
        ghost(c, 0.35 * kb, w * (1.0 - br) / 2.0, h * (1.0 - br) / 2.0, w * br, h * br);
        c.comp("soft-light");
        c.global_alpha(0.5 * kb);
        c.fill_style("#ffb35c");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        c.fill_style("#7a4a24");
        for i in 0..18 {
            let fi = i as f32;
            c.global_alpha(0.5 * kb);
            c.fill_rect((fi * 173.0 + (t + fi).sin() * 20.0).rem_euclid(w), (t * 90.0 + fi * 61.0) % h, 5.0, 5.0);
        }
    }
    let kl = k.get("lean");
    if kl > 0.0 {
        ghost(c, 0.28 * kl, 0.0, 12.0 + (t * 1.2).sin() * 6.0, w, h);
        c.comp("color");
        c.global_alpha(0.3 * kl);
        c.fill_style("#9b3dff");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        c.fill_style(rgba(140.0, 40.0, 220.0, 0.75 * kl));
        c.global_alpha(1.0);
        c.begin_path();
        c.move_to(0.0, 0.0);
        let mut x = 0.0;
        while x <= w {
            let d = 18.0 + 70.0 * ((x * 0.013 + 1.7).sin() * (t * 0.7 + x * 0.05).sin()).max(0.0) + 30.0 * (t * 1.3 + x).sin().max(0.0);
            c.line_to(x, d * kl);
            x += 40.0;
        }
        c.line_to(w, 0.0);
        c.close_path();
        c.fill();
    }
    let ksa = k.get("salvia");
    if ksa > 0.0 {
        let f = 0.5 + 0.5 * (t * 2.2).sin();
        if let Some(cv) = c.snapshot() {
            c.save();
            c.global_alpha(0.42 * ksa);
            c.translate(w, 0.0);
            c.scale(-1.0, 1.0);
            c.draw_image_sub(cv, 0.0, 0.0, cv.w as f32, cv.h as f32, 0.0, 0.0, w, h);
            c.restore();
        }
        let sx = w / 2.0 + (t * 0.9).sin() * 120.0;
        c.global_alpha(1.0);
        c.fill_style(lin(sx - 40.0, 0.0, sx + 40.0, 0.0).stop(0.0, "rgba(63,217,154,0)").stop(0.5, rgba(200.0, 255.0, 230.0, 0.55 * ksa * f)).stop(1.0, "rgba(63,217,154,0)"));
        c.fill_rect(sx - 40.0, 0.0, 80.0, h);
        c.comp("hue");
        c.global_alpha(0.2 * ksa);
        c.fill_style("#3fd99a");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
    }
    let kay = k.get("ayahuasca");
    if kay > 0.0 {
        c.stroke_style("#2e7d32");
        c.line_cap("round");
        for i in 0..10 {
            let fi = i as f32;
            let left = i % 2 == 0;
            let x0 = if left { -10.0 } else { w + 10.0 };
            let y0 = 60.0 + fi * 66.0;
            let reach = (140.0 + ((i * 37) % 120) as f32) * kay;
            let x1 = if left { reach } else { w - reach };
            let sway = (t * 1.1 + fi).sin() * 30.0;
            c.global_alpha(0.85);
            c.line_width(9.0);
            c.begin_path();
            c.move_to(x0, y0);
            c.bezier_to(x0 + if left { 80.0 } else { -80.0 }, y0 - 60.0 + sway, x1 + if left { -40.0 } else { 40.0 }, y0 + 40.0, x1, y0 + sway);
            c.stroke();
            c.fill_style("#5fcf5f");
            c.begin_path();
            c.ellipse(x1, y0 + sway, 14.0, 7.0, fi, 0.0, TAU, false);
            c.fill();
        }
        for i in 0..16 {
            let fi = i as f32;
            c.global_alpha((0.4 + 0.6 * (t * 3.0 + fi * 1.7).sin().max(0.0)) * kay);
            c.fill_style("#d9ff7a");
            c.begin_path();
            c.arc((fi * 211.0 + (t * 0.7 + fi).sin() * 60.0).rem_euclid(w), (fi * 97.0 + (t * 0.5 + fi).cos() * 40.0).rem_euclid(h), 3.0, 0.0, TAU);
            c.fill();
        }
        c.comp("soft-light");
        c.global_alpha(0.4 * kay);
        c.fill_style("#4caf50");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
    }
    let kpo = k.get("poppers");
    if kpo > 0.0 {
        let ph = (t * 2.4) % 1.0;
        let beat = (1.0 - ph * 4.0).max(0.0) + 0.6 * (1.0 - (ph - 0.3).abs() * 6.0).max(0.0);
        let z = 1.0 + 0.035 * beat * kpo;
        ghost(c, 0.5 * beat * kpo, w * (1.0 - z) / 2.0, h * (1.0 - z) / 2.0, w * z, h * z);
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, h * 0.3, w / 2.0, h / 2.0, h * 0.85).stop(0.0, "rgba(255,40,40,0)").stop(1.0, rgba(255.0, 20.0, 40.0, (0.25 + 0.4 * beat) * kpo)));
        c.fill_rect(0.0, 0.0, w, h);
    }
    let kbs = k.get("bathsalts");
    if kbs > 0.0 {
        ghost(c, 0.25 * kbs, (rnd() - 0.5) * 14.0, (rnd() - 0.5) * 8.0, w, h);
        c.stroke_style("#c4001d");
        c.line_cap("round");
        for i in 0..12 {
            let fi = i as f32;
            let mut x = if i < 6 { 0.0 } else { w };
            let mut y = (i % 6) as f32 * 130.0 + 30.0;
            let dir = if i < 6 { 1.0 } else { -1.0 };
            c.global_alpha(0.6 * kbs);
            c.line_width(4.0);
            c.begin_path();
            c.move_to(x, y);
            for j in 0..6 {
                x += dir * (24.0 + ((i * 7 + j * 13) % 20) as f32) * kbs;
                y += (fi * 3.0 + j as f32 * 2.0 + t * 4.0).sin() * 18.0;
                c.line_to(x, y);
            }
            c.stroke();
        }
        c.comp("overlay");
        c.global_alpha(0.35 * kbs);
        c.fill_style("#ff2a00");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
    }
    let k2 = k.get("2cb");
    if k2 > 0.0 {
        if let Some(cv) = c.snapshot() {
            c.comp("lighter");
            for s in [-1.0f32, 1.0] {
                c.global_alpha(0.16 * k2);
                c.draw_image_sub(cv, 0.0, 0.0, cv.w as f32, cv.h as f32, s * (6.0 + 4.0 * (t * 2.0).sin()), 0.0, w, h);
            }
        }
        c.comp("soft-light");
        let mut g = rad(w / 2.0, h / 2.0, 40.0, w / 2.0, h / 2.0, w * 0.7);
        for i in 0..=6 { g.add_stop(i as f32 / 6.0, hsl((i as f32 * 60.0 + t * 90.0) % 360.0, 100.0, 60.0)); }
        c.global_alpha(0.45 * k2);
        c.fill_style(g);
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
    }
    let kx = k.get("dxm");
    if kx > 0.0 {
        if ((t * 8.0) as i32) % 2 == 1 { ghost(c, 0.45 * kx, -10.0, 4.0, w, h); }
        c.comp("color");
        c.global_alpha(0.18 * kx);
        c.fill_style("#ff4d6d");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
    }
    let ksp = k.get("spice");
    if ksp > 0.0 {
        c.comp("saturation");
        c.global_alpha(0.7 * ksp);
        c.fill_style("#808080");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, h * 0.2, w / 2.0, h / 2.0, h * 0.8).stop(0.0, "rgba(20,40,10,0)").stop(1.0, rgba(20.0, 40.0, 10.0, 0.7 * ksp)));
        c.fill_rect(0.0, 0.0, w, h);
    }
    let kab = k.get("absinthe");
    if kab > 0.0 {
        c.comp("soft-light");
        c.global_alpha(0.35 * kab);
        c.fill_style("#5dff3a");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        let fx = w / 2.0 + (t * 0.9).sin() * w * 0.35;
        let fy = h * 0.35 + (t * 2.3).sin() * 80.0;
        c.global_alpha(kab);
        c.fill_style(rad(fx, fy, 2.0, fx, fy, 60.0).stop(0.0, "rgba(200,255,170,0.9)").stop(1.0, "rgba(90,255,60,0)"));
        c.begin_path();
        c.arc(fx, fy, 60.0, 0.0, TAU);
        c.fill();
        c.fill_style("rgba(160,255,140,0.8)");
        let fl = (t * 30.0).sin() * 0.4;
        c.begin_path();
        c.ellipse(fx - 14.0, fy - 6.0, 16.0, 7.0, -0.5 + fl, 0.0, TAU, false);
        c.ellipse(fx + 14.0, fy - 6.0, 16.0, 7.0, 0.5 - fl, 0.0, TAU, false);
        c.fill();
        c.fill_style("#eaffdf");
        c.begin_path();
        c.arc(fx, fy, 6.0, 0.0, TAU);
        c.fill();
    }
    let kn = k.get("nutmeg");
    if kn > 0.0 {
        c.comp("color");
        c.global_alpha(0.25 * kn);
        c.fill_style("#8a7a3a");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        ghost(c, 0.22 * kn, (t * 0.8).sin() * 14.0, (t * 0.6).cos() * 8.0, w, h);
    }
    let kt = k.get("toad");
    if kt > 0.0 {
        c.global_alpha(1.0);
        c.fill_style(rad(w / 2.0, h / 2.0, 10.0, w / 2.0, h / 2.0, w * 0.6).stop(0.0, rgba(255.0, 255.0, 255.0, 0.95 * kt)).stop(1.0, rgba(255.0, 252.0, 240.0, 0.6 * kt)));
        c.fill_rect(0.0, 0.0, w, h);
    }
    let kcr = k.get("crash");
    if kcr > 0.0 {
        c.comp("saturation");
        c.global_alpha(0.55 * kcr);
        c.fill_style("#808080");
        c.fill_rect(0.0, 0.0, w, h);
        c.comp("source-over");
        c.global_alpha(0.18 * kcr);
        c.fill_style("#1a1d24");
        c.fill_rect(0.0, 0.0, w, h);
    }
    c.global_alpha(1.0);
    c.comp("source-over");
}

// ---------------------------------------------------------------------------
// Parachute
// ---------------------------------------------------------------------------
fn draw_chute(c: &mut Ctx, s: f32, it: &Item) {
    let cy = -s * 0.5 - 38.0;
    c.line_cap("round");
    c.line_join("round");
    c.stroke_style("rgba(235,235,235,0.85)");
    c.line_width(1.3);
    line(c, -s * 0.28, -s * 0.36, -38.0, cy);
    line(c, s * 0.28, -s * 0.36, 38.0, cy);
    line(c, -s * 0.1, -s * 0.42, -13.0, cy);
    line(c, s * 0.1, -s * 0.42, 13.0, cy);
    c.begin_path();
    c.move_to(-40.0, cy);
    c.bezier_to(-40.0, cy - 34.0, 40.0, cy - 34.0, 40.0, cy);
    for i in 0..4 {
        let x0 = 40.0 - i as f32 * 20.0;
        let x1 = x0 - 20.0;
        c.quad_to((x0 + x1) / 2.0, cy - 7.0, x1, cy);
    }
    c.close_path();
    c.fill_style(it.color);
    c.fill();
    c.stroke_style(OL);
    c.line_width(2.2);
    c.stroke();
    c.stroke_style("rgba(0,0,0,0.3)");
    c.line_width(1.5);
    for gx in [-20.0f32, 0.0, 20.0] {
        c.begin_path();
        c.move_to(gx * 0.3, cy - 25.0);
        c.quad_to(gx * 0.9, cy - 20.0, gx, cy - 3.0);
        c.stroke();
    }
    c.stroke_style("rgba(255,255,255,0.6)");
    c.line_width(2.0);
    c.begin_path();
    c.move_to(-31.0, cy - 8.0);
    c.quad_to(-27.0, cy - 21.0, -12.0, cy - 24.0);
    c.stroke();
}

// ---------------------------------------------------------------------------
// Icon drawing (100x100 unit box centred at 0,0)
// ---------------------------------------------------------------------------
fn line(c: &mut Ctx, x1: f32, y1: f32, x2: f32, y2: f32) { c.begin_path(); c.move_to(x1, y1); c.line_to(x2, y2); c.stroke(); }
pub fn rr(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, r: f32) {
    c.begin_path();
    c.move_to(x + r, y);
    c.line_to(x + w - r, y);
    c.quad_to(x + w, y, x + w, y + r);
    c.line_to(x + w, y + h - r);
    c.quad_to(x + w, y + h, x + w - r, y + h);
    c.line_to(x + r, y + h);
    c.quad_to(x, y + h, x, y + h - r);
    c.line_to(x, y + r);
    c.quad_to(x, y, x + r, y);
    c.close_path();
}
fn glow(c: &mut Ctx, x: f32, y: f32, r: f32, rgb: (f32, f32, f32), a: f32) {
    c.fill_style(rad(x, y, 0.0, x, y, r).stop(0.0, rgba(rgb.0, rgb.1, rgb.2, a)).stop(1.0, rgba(rgb.0, rgb.1, rgb.2, 0.0)));
    c.begin_path();
    c.arc(x, y, r, 0.0, TAU);
    c.fill();
}
fn tube(c: &mut Ctx, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, lw: f32, col: &str) {
    c.stroke_style(OL);
    c.line_width(w + lw * 2.0);
    line(c, x1, y1, x2, y2);
    c.stroke_style(col);
    c.line_width(w);
    line(c, x1, y1, x2, y2);
}
fn wisp(c: &mut Ctx, x: f32, y: f32, t: f32, lw: f32) {
    let s = (t * 2.3).sin() * 4.0;
    c.stroke_style("rgba(228,236,228,0.5)");
    c.line_width(lw * 0.75);
    c.begin_path();
    c.move_to(x, y);
    c.bezier_to(x + 6.0 + s, y - 8.0, x - 6.0 - s, y - 15.0, x + 2.0 + s * 0.5, y - 25.0);
    c.stroke();
}
fn silver_grad(x0: f32, x1: f32) -> Style {
    lin(x0, 0.0, x1, 0.0).stop(0.0, "#6f7884").stop(0.35, "#f1f4f8").stop(0.7, "#a6afba").stop(1.0, "#58606b")
}
fn fill_stroke(c: &mut Ctx, fill: &str, lw: f32) { c.fill_style(fill); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke(); }
fn label(c: &mut Ctx, font: &str, fill: &str, text: &str, x: f32, y: f32) {
    c.fill_style(fill); c.font(font); c.text_align("center"); c.text_baseline("middle"); c.fill_text(text, x, y);
}

fn bong_glass(c: &mut Ctx) {
    c.begin_path();
    c.move_to(-13.0, -49.0); c.line_to(13.0, -49.0); c.line_to(9.0, -41.0); c.line_to(9.0, -2.0);
    c.line_to(29.0, 36.0); c.quad_to(33.0, 47.0, 22.0, 47.0);
    c.line_to(-22.0, 47.0); c.quad_to(-33.0, 47.0, -29.0, 36.0);
    c.line_to(-9.0, -2.0); c.line_to(-9.0, -41.0);
    c.close_path();
}
fn draw_bong(c: &mut Ctx, lw: f32, t: f32) {
    tube(c, -3.0, 33.0, -24.0, 5.0, 6.0, lw, "#8fcfc3");
    bong_glass(c);
    c.fill_style(lin(-30.0, 0.0, 30.0, 0.0).stop(0.0, "rgba(205,245,255,0.45)").stop(0.5, "rgba(160,225,245,0.2)").stop(1.0, "rgba(205,245,255,0.4)"));
    c.fill();
    c.save();
    bong_glass(c);
    c.clip();
    c.begin_path();
    c.move_to(-40.0, 50.0);
    let mut x = -40.0f32;
    while x <= 40.0 { c.line_to(x, 21.0 + (x * 0.22 + t * 3.0).sin() * 1.6); x += 8.0; }
    c.line_to(40.0, 50.0);
    c.close_path();
    c.fill_style(lin(0.0, 20.0, 0.0, 48.0).stop(0.0, "rgba(90,240,160,0.85)").stop(1.0, "rgba(18,128,92,0.92)"));
    c.fill();
    c.stroke_style("rgba(225,255,238,0.85)");
    c.line_width(lw * 0.6);
    c.begin_path();
    let mut x = -40.0f32;
    while x <= 40.0 {
        let yy = 21.0 + (x * 0.22 + t * 3.0).sin() * 1.6;
        if x == -40.0 { c.move_to(x, yy) } else { c.line_to(x, yy) }
        x += 8.0;
    }
    c.stroke();
    c.stroke_style("rgba(235,255,245,0.9)");
    c.line_width(lw * 0.45);
    for i in 0..4 {
        let fi = i as f32;
        let ph = (t * 0.9 + fi * 0.27) % 1.0;
        let by = 43.0 - ph * 20.0;
        let bx = -4.0 + (fi - 1.5) * 5.0 + (t * 5.0 + fi * 2.0).sin() * 1.5;
        c.begin_path();
        c.arc(bx, by, 1.6 + (i % 2) as f32 * 1.1, 0.0, TAU);
        c.stroke();
    }
    c.restore();
    c.fill_style("#39ff6a");
    c.fill_rect(-9.0, -33.0, 18.0, 5.0);
    c.stroke_style(OL);
    c.line_width(lw * 0.6);
    c.stroke_rect(-9.0, -33.0, 18.0, 5.0);
    bong_glass(c);
    c.stroke_style(OL);
    c.line_width(lw);
    c.stroke();
    c.line_width(lw * 0.8);
    line(c, -9.0, -17.0, -5.0, -15.0);
    line(c, 9.0, -17.0, 5.0, -15.0);
    c.stroke_style("rgba(255,255,255,0.78)");
    c.line_width(lw * 0.8);
    line(c, -5.0, -44.0, -5.0, -8.0);
    line(c, -23.0, 38.0, -12.0, 15.0);
    c.fill_style("rgba(255,255,255,0.85)");
    c.begin_path();
    c.arc(20.0, 38.0, 1.8, 0.0, TAU);
    c.fill();
    c.save();
    c.translate(-27.0, 2.0);
    c.rotate(-0.5);
    c.begin_path();
    c.move_to(-11.0, -8.0); c.line_to(11.0, -8.0); c.line_to(4.0, 5.0); c.line_to(-4.0, 5.0); c.close_path();
    c.fill_style(lin(-11.0, 0.0, 11.0, 0.0).stop(0.0, "#eef1f5").stop(1.0, "#7d8592"));
    c.fill();
    c.stroke_style(OL);
    c.line_width(lw);
    c.stroke();
    c.begin_path();
    c.ellipse(0.0, -8.0, 10.0, 5.0, 0.0, PI, 0.0, false);
    c.close_path();
    c.fill_style("#5aa83a");
    c.fill();
    c.stroke();
    c.fill_style("#2f6e1f");
    c.begin_path();
    c.arc(-4.0, -10.0, 1.4, 0.0, TAU);
    c.arc(3.0, -11.0, 1.2, 0.0, TAU);
    c.fill();
    c.restore();
}

fn draw_bubbler(c: &mut Ctx, lw: f32, t: f32) {
    tube(c, 10.0, 0.0, 35.0, -33.0, 11.0, lw, "#86b6e4");
    c.begin_path();
    c.ellipse(37.0, -36.0, 8.0, 5.0, -0.9, 0.0, TAU, false);
    fill_stroke(c, "#a6cff3", lw);
    tube(c, -16.0, -2.0, -24.0, -18.0, 10.0, lw, "#86b6e4");
    c.begin_path();
    c.ellipse(-4.0, 43.0, 17.0, 5.0, 0.0, 0.0, TAU, false);
    fill_stroke(c, "rgba(190,220,255,0.75)", lw);
    let body = |c: &mut Ctx| { c.begin_path(); c.arc(-4.0, 17.0, 26.0, 0.0, TAU); };
    body(c);
    c.fill_style(rad(-12.0, 6.0, 2.0, -4.0, 17.0, 26.0).stop(0.0, "rgba(230,242,255,0.55)").stop(1.0, "rgba(150,175,240,0.3)"));
    c.fill();
    c.save();
    body(c);
    c.clip();
    c.begin_path();
    c.move_to(-32.0, 48.0);
    let mut x = -32.0f32;
    while x <= 24.0 { c.line_to(x, 24.0 + (x * 0.25 + t * 3.2).sin() * 1.5); x += 7.0; }
    c.line_to(24.0, 48.0);
    c.close_path();
    c.fill_style(lin(0.0, 22.0, 0.0, 44.0).stop(0.0, "rgba(80,205,235,0.85)").stop(1.0, "rgba(22,108,170,0.92)"));
    c.fill();
    c.stroke_style("rgba(235,250,255,0.9)");
    c.line_width(lw * 0.45);
    for i in 0..3 {
        let fi = i as f32;
        let ph = (t * 1.1 + fi * 0.33) % 1.0;
        c.begin_path();
        c.arc(-8.0 + fi * 5.0 + (t * 6.0 + fi).sin() * 1.2, 40.0 - ph * 15.0, 1.5 + (i % 2) as f32, 0.0, TAU);
        c.stroke();
    }
    c.restore();
    c.line_width(lw * 0.9);
    c.stroke_style("rgba(255,43,214,0.9)");
    c.begin_path(); c.arc(-4.0, 17.0, 19.0, -0.3, 0.9); c.stroke();
    c.begin_path(); c.arc(-4.0, 17.0, 19.0, 2.6, 3.4); c.stroke();
    c.stroke_style("rgba(57,255,106,0.85)");
    c.begin_path(); c.arc(-4.0, 17.0, 12.0, 3.9, 5.0); c.stroke();
    body(c);
    c.stroke_style(OL);
    c.line_width(lw);
    c.stroke();
    c.stroke_style("rgba(255,255,255,0.8)");
    c.line_width(lw * 0.8);
    c.begin_path(); c.arc(-4.0, 17.0, 20.0, 3.5, 4.4); c.stroke();
    c.line_width(lw * 0.6);
    line(c, 13.0, -7.0, 29.0, -29.0);
    c.save();
    c.translate(-26.0, -22.0);
    c.rotate(-0.45);
    c.begin_path();
    c.move_to(-12.0, -6.0);
    c.quad_to(0.0, 15.0, 12.0, -6.0);
    c.close_path();
    c.fill_style(lin(-12.0, 0.0, 12.0, 0.0).stop(0.0, "#cfe6fb").stop(1.0, "#6f9cc8"));
    c.fill();
    c.stroke_style(OL);
    c.line_width(lw);
    c.stroke();
    c.begin_path();
    c.ellipse(0.0, -6.0, 11.0, 4.5, 0.0, PI, 0.0, false);
    c.close_path();
    c.fill_style("#5aa83a");
    c.fill();
    c.stroke();
    c.restore();
}

fn pipe_shaft(c: &mut Ctx) {
    c.move_to(-44.0, 2.0);
    c.quad_to(-20.0, -4.0, 4.0, -12.0);
    c.line_to(8.0, 24.0);
    c.quad_to(-20.0, 20.0, -44.0, 15.0);
    c.quad_to(-50.0, 8.5, -44.0, 2.0);
    c.close_path();
}
fn pipe_head(c: &mut Ctx) {
    c.move_to(46.0, 6.0);
    c.ellipse(18.0, 6.0, 28.0, 21.0, 0.0, 0.0, TAU, false);
    c.close_path();
}
fn marble(c: &mut Ctx, x: f32, y: f32, r: f32, col: &str, lw: f32) {
    c.begin_path();
    c.arc(x, y, r, 0.0, TAU);
    fill_stroke(c, col, lw * 0.6);
    c.fill_style("rgba(255,255,255,0.85)");
    c.begin_path();
    c.arc(x - r * 0.35, y - r * 0.35, r * 0.35, 0.0, TAU);
    c.fill();
}
fn draw_pipe(c: &mut Ctx, lw: f32, t: f32) {
    c.save();
    c.rotate(-0.12);
    c.stroke_style(OL);
    c.line_width(lw * 2.0);
    c.begin_path(); pipe_shaft(c); c.stroke();
    c.begin_path(); pipe_head(c); c.stroke();
    c.fill_style(lin(0.0, -16.0, 0.0, 28.0).stop(0.0, "#ffd27a").stop(0.55, "#f08a22").stop(1.0, "#b85310"));
    c.begin_path(); pipe_shaft(c); pipe_head(c); c.fill();
    c.save();
    c.begin_path(); pipe_shaft(c); pipe_head(c); c.clip();
    c.line_width(lw * 1.2);
    c.stroke_style("rgba(255,255,255,0.45)");
    c.begin_path(); c.move_to(-42.0, 11.0); c.bezier_to(-22.0, 1.0, -2.0, 19.0, 22.0, -6.0); c.stroke();
    c.stroke_style("rgba(57,200,255,0.75)");
    c.begin_path(); c.move_to(-4.0, 21.0); c.bezier_to(10.0, 31.0, 30.0, 25.0, 46.0, 5.0); c.stroke();
    c.begin_path(); c.move_to(-40.0, 15.0); c.bezier_to(-30.0, 9.0, -20.0, 17.0, -8.0, 12.0); c.stroke();
    c.restore();
    c.begin_path();
    c.ellipse(20.0, -5.0, 12.0, 6.5, 0.0, 0.0, TAU, false);
    fill_stroke(c, "#2a160b", lw * 0.8);
    c.begin_path();
    c.ellipse(20.0, -4.5, 9.0, 4.2, 0.0, 0.0, TAU, false);
    c.fill_style("#4f8f2a");
    c.fill();
    let fl = 0.6 + 0.4 * (t * 7.0).sin();
    glow(c, 21.0, -5.0, 10.0, (255.0, 120.0, 40.0), 0.5 * fl);
    c.fill_style("#ff8a2a");
    c.begin_path(); c.arc(18.0, -5.0, 1.7, 0.0, TAU); c.arc(23.5, -4.0, 1.4, 0.0, TAU); c.fill();
    c.fill_style("#ffe08a");
    c.begin_path(); c.arc(21.0, -5.8, 1.1, 0.0, TAU); c.fill();
    marble(c, 0.0, 18.0, 4.0, "#39ff6a", lw);
    marble(c, 40.0, 15.0, 3.6, "#ff2bd6", lw);
    c.stroke_style("rgba(255,255,255,0.78)");
    c.line_width(lw * 0.8);
    c.begin_path(); c.ellipse(18.0, 6.0, 22.0, 15.0, 0.0, 3.6, 4.4, false); c.stroke();
    c.begin_path(); c.move_to(-40.0, 4.5); c.quad_to(-22.0, -1.0, -4.0, -7.0); c.stroke();
    wisp(c, 20.0, -12.0, t, lw);
    c.restore();
}

fn joint_body(c: &mut Ctx) {
    c.begin_path();
    c.move_to(-48.0, -5.5); c.line_to(36.0, -10.5); c.line_to(36.0, 10.5); c.line_to(-48.0, 5.5);
    c.quad_to(-50.5, 0.0, -48.0, -5.5);
    c.close_path();
}
fn draw_joint(c: &mut Ctx, lw: f32, t: f32) {
    let fl = 0.75 + 0.2 * (t * 9.0).sin() + 0.05 * (t * 23.0).sin();
    c.save();
    c.rotate(-0.6);
    joint_body(c);
    c.fill_style(lin(0.0, -10.0, 0.0, 10.0).stop(0.0, "#ffffff").stop(0.5, "#f0e7d3").stop(1.0, "#cdbf9f"));
    c.fill();
    c.save();
    joint_body(c);
    c.clip();
    c.fill_style("#d8b27a");
    c.fill_rect(-52.0, -12.0, 14.0, 24.0);
    c.stroke_style("rgba(120,80,30,0.7)");
    c.line_width(lw * 0.5);
    c.begin_path(); c.move_to(-49.0, -5.0); c.line_to(-45.0, 0.0); c.line_to(-49.0, 5.0); c.stroke();
    c.begin_path(); c.move_to(-44.0, -5.0); c.line_to(-40.0, 0.0); c.line_to(-44.0, 5.0); c.stroke();
    c.stroke_style("rgba(150,130,100,0.4)");
    c.line_width(lw * 0.45);
    for x in [-24.0f32, -8.0, 8.0, 22.0] {
        let hw = 5.5 + (x + 48.0) / 84.0 * 5.0;
        line(c, x - 3.0, -hw, x + 3.0, hw);
    }
    c.stroke_style("rgba(120,100,70,0.25)");
    line(c, -36.0, 2.0, 34.0, 4.0);
    c.restore();
    c.stroke_style("rgba(110,80,40,0.7)");
    c.line_width(lw * 0.5);
    line(c, -38.0, -6.0, -38.0, 6.0);
    joint_body(c);
    c.stroke_style(OL);
    c.line_width(lw);
    c.stroke();
    glow(c, 42.0, 0.0, 22.0, (255.0, 130.0, 40.0), 0.42 * fl);
    c.begin_path();
    c.ellipse(38.5, 0.0, 4.5, 10.2, 0.0, 0.0, TAU, false);
    fill_stroke(c, "#9a9a96", lw * 0.7);
    c.fill_style("#6d6d6a");
    c.begin_path(); c.arc(37.5, -4.0, 1.1, 0.0, TAU); c.arc(39.5, 3.0, 1.2, 0.0, TAU); c.fill();
    c.begin_path();
    c.ellipse(42.5, 0.0, 3.6, 8.0, 0.0, 0.0, TAU, false);
    c.fill_style(rad(42.0, 0.0, 0.0, 42.0, 0.0, 9.0).stop(0.0, "#fff3b0").stop(0.5, "#ff8a2a").stop(1.0, "#d4300f"));
    c.fill();
    c.stroke_style("rgba(70,14,0,0.85)");
    c.line_width(lw * 0.5);
    c.stroke();
    c.restore();
    wisp(c, 37.0, -27.0, t, lw);
}

fn draw_cart(c: &mut Ctx, lw: f32, t: f32) {
    let sg = silver_grad(-20.0, 20.0);
    rr(c, -13.0, 34.0, 26.0, 14.0, 2.0);
    c.fill_style(&sg); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(35,40,50,0.65)");
    c.line_width(lw * 0.5);
    line(c, -12.0, 38.5, 12.0, 38.5); line(c, -12.0, 42.0, 12.0, 42.0); line(c, -12.0, 45.5, 12.0, 45.5);
    rr(c, -18.0, -21.0, 36.0, 50.0, 4.0);
    c.fill_style("rgba(210,235,255,0.28)");
    c.fill();
    c.save();
    rr(c, -18.0, -21.0, 36.0, 50.0, 4.0);
    c.clip();
    c.begin_path();
    c.move_to(-20.0, -12.0); c.quad_to(0.0, -9.0, 20.0, -12.0); c.line_to(20.0, 32.0); c.line_to(-20.0, 32.0); c.close_path();
    c.fill_style(lin(0.0, -12.0, 0.0, 30.0).stop(0.0, "rgba(255,215,102,0.96)").stop(0.5, "rgba(240,160,32,0.96)").stop(1.0, "rgba(184,101,10,0.97)"));
    c.fill();
    c.fill_style("rgba(110,70,15,0.55)"); c.fill_rect(-3.5, -21.0, 7.0, 52.0);
    c.fill_style("rgba(255,240,200,0.5)"); c.fill_rect(-2.5, -21.0, 1.6, 52.0);
    c.stroke_style("rgba(255,250,230,0.9)");
    c.line_width(lw * 0.45);
    let bph = (t * 0.15) % 1.0;
    c.begin_path(); c.arc(9.0, 24.0 - bph * 32.0, 2.8, 0.0, TAU); c.stroke();
    c.begin_path(); c.arc(-10.0, 20.0, 1.8, 0.0, TAU); c.stroke();
    c.restore();
    rr(c, -18.0, -21.0, 36.0, 50.0, 4.0);
    c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(255,255,255,0.82)"); c.line_width(lw * 0.9);
    line(c, -13.0, -16.0, -13.0, 24.0);
    c.stroke_style("rgba(255,255,255,0.45)"); c.line_width(lw * 0.6);
    line(c, 13.0, -16.0, 13.0, -4.0);
    rr(c, -19.0, 27.0, 38.0, 9.0, 2.0);
    c.fill_style(&sg); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    rr(c, -20.0, -27.0, 40.0, 8.0, 2.0);
    c.fill_style(&sg); c.fill(); c.stroke();
    c.begin_path();
    c.move_to(-14.0, -27.0); c.line_to(-10.0, -46.0); c.quad_to(0.0, -50.0, 10.0, -46.0); c.line_to(14.0, -27.0);
    c.close_path();
    c.fill_style(lin(-14.0, 0.0, 14.0, 0.0).stop(0.0, "#7a5510").stop(0.35, "#ffe58f").stop(0.7, "#d9a52e").stop(1.0, "#80590f"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.begin_path(); c.ellipse(0.0, -46.3, 4.0, 1.5, 0.0, 0.0, TAU, false); c.fill_style("#3a2806"); c.fill();
    c.stroke_style("rgba(255,255,255,0.75)"); c.line_width(lw * 0.7);
    line(c, -8.0, -30.0, -5.5, -42.0);
}

fn draw_vape(c: &mut Ctx, lw: f32, t: f32) {
    let pulse = 0.6 + 0.4 * (t * 4.0).sin();
    c.save();
    c.rotate(0.42);
    rr(c, -13.0, -13.0, 26.0, 60.0, 6.0);
    c.fill_style(lin(-13.0, 0.0, 13.0, 0.0).stop(0.0, "#5c0a4b").stop(0.3, "#ff5fe0").stop(0.65, "#c21aa6").stop(1.0, "#4a0a3e"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    glow(c, 0.0, 39.0, 18.0, (80.0, 255.0, 240.0), 0.35 * pulse);
    c.fill_style(rgba(120.0, 255.0, 245.0, 0.55 + 0.45 * pulse));
    c.fill_rect(-12.5, 37.0, 25.0, 3.6);
    c.stroke_style("rgba(18,21,28,0.8)");
    c.line_width(lw * 0.4);
    line(c, -12.5, 37.0, 12.5, 37.0); line(c, -12.5, 40.6, 12.5, 40.6);
    glow(c, 0.0, 6.0, 13.0, (57.0, 255.0, 106.0), 0.5 * pulse);
    c.begin_path(); c.arc(0.0, 6.0, 5.5, 0.0, TAU);
    fill_stroke(c, "#2a0f24", lw * 0.7);
    c.begin_path(); c.arc(0.0, 6.0, 3.0, 0.0, TAU); c.fill_style("#b6ffcb"); c.fill();
    c.stroke_style("rgba(255,255,255,0.55)"); c.line_width(lw * 0.9);
    line(c, -7.0, -8.0, -7.0, 0.0); line(c, -7.0, 12.0, -7.0, 32.0);
    rr(c, -11.0, -33.0, 22.0, 21.0, 3.0);
    c.fill_style("rgba(210,240,255,0.3)"); c.fill();
    c.save();
    rr(c, -11.0, -33.0, 22.0, 21.0, 3.0); c.clip();
    c.fill_style(lin(0.0, -27.0, 0.0, -12.0).stop(0.0, "rgba(90,215,255,0.95)").stop(1.0, "rgba(31,111,235,0.95)"));
    c.begin_path();
    c.move_to(-12.0, -26.0 + (t * 2.0).sin() * 0.8); c.line_to(12.0, -26.0 - (t * 2.0).sin() * 0.8);
    c.line_to(12.0, -11.0); c.line_to(-12.0, -11.0); c.close_path(); c.fill();
    c.fill_style("rgba(30,40,60,0.6)"); c.fill_rect(-2.0, -33.0, 4.0, 22.0);
    c.restore();
    rr(c, -11.0, -33.0, 22.0, 21.0, 3.0); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(255,255,255,0.8)"); c.line_width(lw * 0.7);
    line(c, -7.0, -30.0, -7.0, -15.0);
    let sg = silver_grad(-13.0, 13.0);
    rr(c, -12.5, -36.0, 25.0, 5.0, 1.5); c.fill_style(&sg); c.fill(); c.stroke_style(OL); c.line_width(lw * 0.8); c.stroke();
    rr(c, -12.5, -15.0, 25.0, 4.0, 1.5); c.fill_style(&sg); c.fill(); c.stroke();
    c.begin_path();
    c.move_to(-7.0, -36.0); c.line_to(-5.0, -47.0); c.quad_to(0.0, -49.0, 5.0, -47.0); c.line_to(7.0, -36.0);
    c.close_path();
    c.fill_style(lin(-7.0, 0.0, 7.0, 0.0).stop(0.0, "#0d0f14").stop(0.4, "#4a5060").stop(1.0, "#14161d"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.restore();
}

fn draw_fatty(c: &mut Ctx, lw: f32, t: f32) {
    c.save();
    c.rotate(-0.55);
    c.begin_path();
    c.move_to(-50.0, -8.0); c.line_to(36.0, -19.0); c.quad_to(46.0, 0.0, 36.0, 19.0); c.line_to(-50.0, 8.0); c.quad_to(-54.0, 0.0, -50.0, -8.0);
    c.close_path();
    c.fill_style(lin(0.0, -19.0, 0.0, 19.0).stop(0.0, "#9a6a3a").stop(0.35, "#c99a5e").stop(0.7, "#7a4f27").stop(1.0, "#4e3016"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(60,34,12,0.7)"); c.line_width(lw * 0.5);
    for i in 0..4 { let fi = i as f32; let x = -34.0 + fi * 18.0; line(c, x, -10.0 - fi * 2.3, x + 10.0, 9.0 + fi * 2.3); }
    c.begin_path(); c.move_to(-34.0, -10.5); c.line_to(-24.0, -12.0); c.line_to(-24.0, 12.0); c.line_to(-34.0, 10.5); c.close_path();
    c.fill_style(lin(0.0, -12.0, 0.0, 12.0).stop(0.0, "#fff3a6").stop(0.5, "#f5c400").stop(1.0, "#9a7400"));
    c.fill(); c.stroke_style(OL); c.line_width(lw * 0.7); c.stroke();
    let pulse = 0.65 + 0.35 * (t * 6.0).sin();
    glow(c, 42.0, 0.0, 30.0, (255.0, 120.0, 40.0), 0.55 * pulse);
    c.begin_path(); c.ellipse(41.0, 0.0, 6.0, 17.0, 0.0, 0.0, TAU, false);
    c.fill_style(rgba(255.0, (110.0 + 60.0 * pulse).floor(), 40.0, 1.0)); c.fill(); c.stroke_style("#3a2a22"); c.line_width(lw * 0.7); c.stroke();
    c.fill_style("rgba(80,80,80,0.8)"); c.begin_path(); c.ellipse(43.0, -9.0, 3.0, 6.0, 0.0, 0.0, TAU, false); c.fill();
    c.stroke_style("rgba(255,255,255,0.45)"); c.line_width(lw * 0.8); line(c, -18.0, -11.0, 26.0, -16.0);
    c.restore();
    wisp(c, 26.0, -40.0, t, lw);
}

fn draw_acid(c: &mut Ctx, lw: f32, t: f32) {
    c.save();
    c.rotate(0.18 + (t * 1.5).sin() * 0.06);
    rr(c, -34.0, -34.0, 68.0, 68.0, 4.0);
    c.fill_style("#fbf6ea"); c.fill();
    c.save(); rr(c, -34.0, -34.0, 68.0, 68.0, 4.0); c.clip();
    for i in (1..=7).rev() {
        let fi = i as f32;
        c.begin_path(); c.arc(0.0, 0.0, fi * 7.5, 0.0, TAU);
        c.fill_style(hsl(((t * 90.0 + fi * 50.0) % 360.0).floor(), 90.0, 62.0)); c.fill();
    }
    c.stroke_style("rgba(255,255,255,0.85)"); c.line_width(lw * 0.8);
    for i in 0..6 {
        let a = t * 1.2 + (i as f32 / 6.0) * TAU;
        c.begin_path(); c.move_to(a.cos() * 8.0, a.sin() * 8.0);
        c.quad_to((a + 0.6).cos() * 22.0, (a + 0.6).sin() * 22.0, (a + 0.3).cos() * 40.0, (a + 0.3).sin() * 40.0); c.stroke();
    }
    c.begin_path(); c.arc(0.0, 0.0, 9.0, 0.0, TAU); c.fill_style("#fff6a0"); c.fill();
    c.restore();
    c.fill_style("rgba(18,21,28,0.55)");
    let mut i = -28.0f32;
    while i <= 28.0 {
        c.begin_path(); c.arc(i, -34.0, 1.6, 0.0, TAU); c.arc(i, 34.0, 1.6, 0.0, TAU); c.fill();
        c.begin_path(); c.arc(-34.0, i, 1.6, 0.0, TAU); c.arc(34.0, i, 1.6, 0.0, TAU); c.fill();
        i += 8.0;
    }
    rr(c, -34.0, -34.0, 68.0, 68.0, 4.0); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.restore();
}

fn mushroom(c: &mut Ctx, x: f32, y: f32, s: f32, lw: f32, hue: [&str; 3]) {
    c.save(); c.translate(x, y); c.scale(s, s);
    c.begin_path();
    c.move_to(-7.0, -4.0); c.quad_to(-10.0, 20.0, -8.0, 30.0); c.line_to(8.0, 30.0); c.quad_to(10.0, 20.0, 7.0, -4.0); c.close_path();
    c.fill_style(lin(-9.0, 0.0, 9.0, 0.0).stop(0.0, "#d8cbb0").stop(0.5, "#fbf4e2").stop(1.0, "#bfae8a"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.begin_path();
    c.move_to(-30.0, 0.0); c.quad_to(-28.0, -30.0, 0.0, -32.0); c.quad_to(28.0, -30.0, 30.0, 0.0);
    c.quad_to(0.0, 8.0, -30.0, 0.0); c.close_path();
    c.fill_style(rad(-8.0, -22.0, 2.0, 0.0, -12.0, 34.0).stop(0.0, hue[0]).stop(0.6, hue[1]).stop(1.0, hue[2]));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("rgba(255,248,230,0.92)");
    for d in [(-14.0f32, -14.0f32, 4.5f32), (2.0, -22.0, 4.0), (15.0, -10.0, 5.0), (-2.0, -8.0, 3.0)] { c.begin_path(); c.arc(d.0, d.1, d.2, 0.0, TAU); c.fill(); }
    c.restore();
}
fn draw_shrooms(c: &mut Ctx, lw: f32, t: f32) {
    glow(c, 0.0, -4.0, 52.0, (197.0, 139.0, 255.0), 0.35 + 0.15 * (t * 3.0).sin());
    mushroom(c, 16.0, 6.0, 0.95, lw / 0.95, ["#e2b8ff", "#9a5ce0", "#5b2b94"]);
    mushroom(c, -14.0, -8.0 + (t * 2.5).sin() * 1.5, 1.15, lw / 1.15, ["#f3d49a", "#c9913d", "#7a4f1d"]);
}

fn draw_peyote(c: &mut Ctx, lw: f32, t: f32) {
    glow(c, 0.0, 0.0, 50.0, (255.0, 162.0, 77.0), 0.3 + 0.12 * (t * 2.4).sin());
    c.begin_path(); c.ellipse(0.0, 6.0, 40.0, 30.0, 0.0, 0.0, TAU, false);
    c.fill_style(rad(-10.0, -6.0, 4.0, 0.0, 6.0, 44.0).stop(0.0, "#b6e6c8").stop(0.6, "#5fa79a").stop(1.0, "#2f6a66"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(30,70,66,0.75)"); c.line_width(lw * 0.6);
    for i in -2..=2 { let fi = i as f32; c.begin_path(); c.move_to(fi * 3.0, -18.0); c.quad_to(fi * 17.0, 4.0, fi * 12.0, 34.0); c.stroke(); }
    c.fill_style("#f6f1e2");
    for p in [(-22.0f32, 0.0f32), (-8.0, -6.0), (8.0, -6.0), (22.0, 0.0), (-14.0, 16.0), (14.0, 16.0)] { c.begin_path(); c.arc(p.0, p.1, 3.0, 0.0, TAU); c.fill(); }
    for i in 0..6 {
        let a = (i as f32 / 6.0) * TAU + t * 0.4;
        c.begin_path(); c.ellipse(a.cos() * 8.0, -22.0 + a.sin() * 5.0, 7.0, 4.0, a, 0.0, TAU, false);
        fill_stroke(c, "#ff8fc8", lw * 0.5);
    }
    c.begin_path(); c.arc(0.0, -22.0, 4.0, 0.0, TAU); c.fill_style("#ffd34d"); c.fill();
}

fn draw_adderall(c: &mut Ctx, lw: f32, t: f32) {
    c.begin_path(); c.arc(-16.0, 14.0, 20.0, 0.0, TAU);
    c.fill_style(rad(-22.0, 8.0, 2.0, -16.0, 14.0, 22.0).stop(0.0, "#ffd0a0").stop(1.0, "#f0832a"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(120,50,0,0.6)"); c.line_width(lw * 0.6); line(c, -30.0, 14.0, -2.0, 14.0);
    c.save();
    c.translate(10.0, -8.0); c.rotate(-0.6 + (t * 2.0).sin() * 0.05);
    c.save();
    rr(c, -34.0, -13.0, 68.0, 26.0, 13.0); c.clip();
    c.fill_style("#ff8c1a"); c.fill_rect(-34.0, -13.0, 34.0, 26.0);
    c.fill_style("#ffd9a8"); c.fill_rect(0.0, -13.0, 34.0, 26.0);
    c.fill_style("rgba(255,255,255,0.45)"); c.fill_rect(-30.0, -9.0, 60.0, 5.0);
    c.fill_style("rgba(0,0,0,0.15)"); c.fill_rect(-34.0, 6.0, 68.0, 7.0);
    c.restore();
    rr(c, -34.0, -13.0, 68.0, 26.0, 13.0); c.stroke_style(OL); c.line_width(lw); c.stroke();
    line(c, 0.0, -13.0, 0.0, 13.0);
    c.restore();
}

fn draw_coke(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(-0.12 + (t * 2.0).sin() * 0.04);
    rr(c, -30.0, -34.0, 60.0, 72.0, 8.0);
    c.fill_style("rgba(220,235,255,0.35)"); c.fill();
    c.save(); rr(c, -30.0, -34.0, 60.0, 72.0, 8.0); c.clip();
    c.fill_style("#f7f9ff"); c.begin_path(); c.move_to(-30.0, 38.0); c.line_to(-30.0, 6.0); c.quad_to(0.0, -6.0, 30.0, 8.0); c.line_to(30.0, 38.0); c.close_path(); c.fill();
    c.fill_style("rgba(160,180,210,0.5)");
    for i in 0..6 { c.fill_rect(-22.0 + i as f32 * 8.0, 14.0 + (i % 3) as f32 * 7.0, 3.0, 3.0); }
    c.fill_style("rgba(255,255,255,0.6)"); c.fill_rect(-24.0, -28.0, 7.0, 50.0);
    c.restore();
    rr(c, -30.0, -34.0, 60.0, 72.0, 8.0); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#ff4d5e"); c.fill_rect(-30.0, -26.0, 60.0, 6.0); c.stroke_rect(-30.0, -26.0, 60.0, 6.0);
    c.restore();
}
fn draw_ketamine(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(0.25);
    rr(c, -16.0, -40.0, 32.0, 80.0, 10.0);
    c.fill_style("rgba(200,230,255,0.35)"); c.fill();
    c.save(); rr(c, -16.0, -40.0, 32.0, 80.0, 10.0); c.clip();
    c.fill_style("#e6f4ff"); c.fill_rect(-16.0, 10.0 + (t * 3.0).sin() * 2.0, 32.0, 40.0);
    c.fill_style("#8fd3ff"); c.fill_rect(-16.0, -14.0, 32.0, 22.0);
    c.restore();
    rr(c, -16.0, -40.0, 32.0, 80.0, 10.0); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#2d3748"); rr(c, -18.0, -50.0, 36.0, 14.0, 4.0); c.fill(); c.stroke();
    label(c, "bold 20px sans-serif", OL, "K", 0.0, -2.0);
    c.restore();
}
fn draw_dmt(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(t * 0.6);
    let g = rad(0.0, 0.0, 4.0, 0.0, 0.0, 42.0).stop(0.0, "#f1e6ff").stop(0.5, "#a678ff").stop(1.0, "#4b1fb0");
    c.begin_path();
    for i in 0..6 { let a = i as f32 * PI / 3.0; if i == 0 { c.move_to(a.cos() * 40.0, a.sin() * 40.0) } else { c.line_to(a.cos() * 40.0, a.sin() * 40.0) } }
    c.close_path();
    c.fill_style(g); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(255,255,255,0.75)"); c.line_width(lw * 0.5);
    for off in [-PI / 2.0, PI / 2.0] {
        c.begin_path();
        for i in 0..3 { let a = i as f32 * 2.0 * PI / 3.0 + off; if i == 0 { c.move_to(a.cos() * 30.0, a.sin() * 30.0) } else { c.line_to(a.cos() * 30.0, a.sin() * 30.0) } }
        c.close_path(); c.stroke();
    }
    c.restore();
    c.fill_style("#ffffff"); c.begin_path(); c.ellipse(0.0, 0.0, 13.0, 8.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke_style(OL); c.line_width(lw * 0.7); c.stroke();
    c.fill_style("#2a0f66"); c.begin_path(); c.arc((t * 2.0).sin() * 4.0, 0.0, 5.0, 0.0, TAU); c.fill();
}
fn draw_molly(c: &mut Ctx, lw: f32, t: f32) {
    let s = 1.0 + (t * 6.0).sin() * 0.04;
    c.save(); c.scale(s, s);
    c.begin_path(); c.arc(0.0, 0.0, 36.0, 0.0, TAU);
    c.fill_style(rad(-10.0, -12.0, 4.0, 0.0, 0.0, 38.0).stop(0.0, "#ffd1e6").stop(1.0, "#ff5ca8"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("rgba(160,20,90,0.55)");
    c.begin_path(); c.move_to(0.0, 16.0); c.bezier_to(-26.0, -2.0, -14.0, -24.0, 0.0, -10.0); c.bezier_to(14.0, -24.0, 26.0, -2.0, 0.0, 16.0); c.fill();
    c.restore();
}
fn draw_whippets(c: &mut Ctx, lw: f32, t: f32) {
    let bob = (t * 2.5).sin() * 3.0;
    c.begin_path(); c.ellipse(10.0, -16.0 + bob, 26.0, 30.0, 0.2, 0.0, TAU, false);
    c.fill_style(rad(2.0, -26.0 + bob, 3.0, 10.0, -16.0 + bob, 32.0).stop(0.0, "#ffffff").stop(1.0, "#7fb4ff"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style(OL); c.line_width(lw * 0.6); c.begin_path(); c.move_to(4.0, 13.0 + bob); c.quad_to(-6.0, 26.0, 2.0, 40.0); c.stroke();
    c.save(); c.translate(-22.0, 22.0); c.rotate(-0.5);
    rr(c, -10.0, -22.0, 20.0, 44.0, 10.0);
    c.fill_style(lin(-10.0, 0.0, 10.0, 0.0).stop(0.0, "#8a96a6").stop(0.45, "#f4f7fb").stop(1.0, "#6d7887"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#5b6575"); c.fill_rect(-4.0, -28.0, 8.0, 8.0);
    c.restore();
}
fn draw_xanax(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(-0.35 + (t * 1.5).sin() * 0.03);
    rr(c, -44.0, -13.0, 88.0, 26.0, 12.0);
    c.fill_style(lin(0.0, -13.0, 0.0, 13.0).stop(0.0, "#fffaf0").stop(1.0, "#e7d9a6"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(110,90,40,0.6)"); c.line_width(lw * 0.6);
    for i in -1..=1 { let x = i as f32 * 22.0; line(c, x, -10.0, x, 10.0); }
    c.restore();
}
fn draw_brownie(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(-0.08);
    c.fill_style("#5a3418"); rr(c, -38.0, -16.0, 76.0, 44.0, 6.0); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#7a4a24"); rr(c, -38.0, -26.0, 76.0, 18.0, 6.0); c.fill(); c.stroke();
    c.fill_style("rgba(255,255,255,0.18)"); c.fill_rect(-30.0, -22.0, 40.0, 4.0);
    c.fill_style("#3a200c");
    for i in 0..5 { c.begin_path(); c.arc(-26.0 + i as f32 * 13.0, 4.0 + (i % 2) as f32 * 10.0, 3.2, 0.0, TAU); c.fill(); }
    c.fill_style("#39ff6a"); c.mul_alpha(0.6 + 0.4 * (t * 3.0).sin());
    c.begin_path(); c.move_to(22.0, -44.0); c.line_to(28.0, -34.0); c.line_to(16.0, -34.0); c.close_path(); c.fill();
    c.restore();
}
fn draw_lean(c: &mut Ctx, lw: f32, t: f32) {
    c.begin_path(); c.move_to(-28.0, -38.0); c.line_to(28.0, -38.0); c.line_to(20.0, 40.0); c.line_to(-20.0, 40.0); c.close_path();
    fill_stroke(c, "#f4f4f6", lw);
    c.fill_style("#b04dff"); c.begin_path(); c.ellipse(0.0, -36.0, 26.0, 6.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke();
    c.fill_style("rgba(176,77,255,0.85)"); c.begin_path(); c.arc(-12.0, -30.0 + ((t * 18.0) % 40.0), 4.0, 0.0, TAU); c.fill();
    c.stroke_style("rgba(0,0,0,0.12)"); c.line_width(lw * 0.6); line(c, -24.0, -10.0, 24.0, -10.0);
    c.stroke_style("#ff2bd6"); c.line_width(lw * 0.9); line(c, 8.0, -38.0, 22.0, -60.0);
}
fn draw_salvia(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.scale((t * 1.4).cos() * 0.25 + 0.85, 1.0);
    for i in 0..5 {
        let a = -1.2 + i as f32 * 0.6;
        let (x, y) = (a.cos() * 22.0, a.sin() * 22.0 - 6.0);
        c.save(); c.translate(x, y); c.rotate(a + PI / 2.0);
        c.begin_path(); c.ellipse(0.0, -14.0, 10.0, 20.0, 0.0, 0.0, TAU, false);
        fill_stroke(c, if i % 2 == 1 { "#3fd99a" } else { "#2bb37c" }, lw * 0.8);
        c.stroke_style("rgba(0,60,30,0.5)"); c.line_width(lw * 0.4); line(c, 0.0, -30.0, 0.0, 4.0);
        c.restore();
    }
    c.stroke_style("#1f6b47"); c.line_width(lw); line(c, 0.0, 6.0, 0.0, 44.0);
    c.restore();
}
fn draw_ayahuasca(c: &mut Ctx, lw: f32, t: f32) {
    c.begin_path(); c.move_to(-40.0, -6.0); c.quad_to(0.0, 50.0, 40.0, -6.0); c.close_path();
    fill_stroke(c, "#b5602c", lw);
    c.fill_style("#4a2a12"); c.begin_path(); c.ellipse(0.0, -6.0, 40.0, 9.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke();
    c.stroke_style("#4caf50"); c.line_width(lw * 1.1);
    c.begin_path(); c.move_to(10.0, -8.0); c.bezier_to(30.0, -40.0, -10.0, -40.0, 6.0, -58.0 + (t * 2.0).sin() * 3.0); c.stroke();
    c.fill_style("#6fd46f");
    c.begin_path(); c.ellipse(20.0, -34.0, 8.0, 4.0, 0.6, 0.0, TAU, false); c.fill();
    c.begin_path(); c.ellipse(-2.0, -46.0, 7.0, 4.0, -0.5, 0.0, TAU, false); c.fill();
}
fn draw_poppers(c: &mut Ctx, lw: f32, t: f32) {
    let s = 1.0 + (t * 8.0).sin().max(0.0) * 0.06;
    c.save(); c.scale(s, s);
    rr(c, -20.0, -24.0, 40.0, 62.0, 8.0); fill_stroke(c, "#6b3a16", lw);
    c.fill_style("#ff3b3b"); c.fill_rect(-20.0, -6.0, 40.0, 26.0); c.stroke_rect(-20.0, -6.0, 40.0, 26.0);
    label(c, "bold 13px sans-serif", "#fff", "RUSH", 0.0, 7.0);
    c.fill_style("#d9d9d9"); rr(c, -14.0, -40.0, 28.0, 16.0, 4.0); c.fill(); c.stroke();
    c.restore();
}
fn draw_bathsalts(c: &mut Ctx, lw: f32, t: f32) {
    rr(c, -30.0, -30.0, 60.0, 70.0, 10.0); c.fill_style("rgba(255,220,190,0.35)"); c.fill();
    c.save(); rr(c, -30.0, -30.0, 60.0, 70.0, 10.0); c.clip();
    c.fill_style("#ff8a2a"); c.fill_rect(-30.0, 0.0, 60.0, 40.0);
    c.fill_style("#ffd0a0");
    for i in 0..9 { c.fill_rect(-26.0 + ((i * 13) % 52) as f32, 4.0 + ((i * 7) % 30) as f32, 5.0, 5.0); }
    c.restore();
    rr(c, -30.0, -30.0, 60.0, 70.0, 10.0); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#2b2f38"); rr(c, -32.0, -42.0, 64.0, 14.0, 4.0); c.fill(); c.stroke();
    c.fill_style("#ffe14d"); c.fill_rect(-18.0, -22.0, 36.0, 16.0);
    label(c, "bold 12px sans-serif", OL, if (t * 9.0).sin() > 0.0 { "!!" } else { "!?" }, 0.0, -14.0);
}
fn draw_booze(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate((t * 2.2).sin() * 0.08);
    let bottle = |c: &mut Ctx| {
        c.begin_path(); c.move_to(-26.0, -4.0); c.quad_to(-26.0, -20.0, -10.0, -26.0); c.line_to(-10.0, -44.0); c.line_to(10.0, -44.0); c.line_to(10.0, -26.0);
        c.quad_to(26.0, -20.0, 26.0, -4.0); c.line_to(26.0, 36.0); c.quad_to(26.0, 42.0, 20.0, 42.0); c.line_to(-20.0, 42.0); c.quad_to(-26.0, 42.0, -26.0, 36.0); c.close_path();
    };
    bottle(c);
    c.fill_style("rgba(255,236,200,0.35)"); c.fill();
    c.save(); c.clip();
    let lv = 2.0 + (t * 3.0).sin() * 3.0;
    c.fill_style("#c8841a"); c.begin_path(); c.move_to(-30.0, lv); c.quad_to(0.0, lv + (t * 4.0).sin() * 5.0, 30.0, lv); c.line_to(30.0, 50.0); c.line_to(-30.0, 50.0); c.close_path(); c.fill();
    c.restore();
    bottle(c);
    c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#f2e6c8"); c.fill_rect(-20.0, 8.0, 40.0, 20.0); c.stroke_rect(-20.0, 8.0, 40.0, 20.0);
    label(c, "bold 11px sans-serif", OL, "XXX", 0.0, 18.0);
    c.fill_style("#8a5a2b"); rr(c, -8.0, -56.0, 16.0, 14.0, 3.0); c.fill(); c.stroke();
    c.fill_style("rgba(255,255,255,0.35)"); c.fill_rect(-20.0, -14.0, 5.0, 44.0);
    c.restore();
}
fn draw_absinthe(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate((t * 1.8).sin() * 0.05);
    c.begin_path(); c.move_to(-18.0, -10.0); c.quad_to(-18.0, -26.0, -8.0, -30.0); c.line_to(-8.0, -50.0); c.line_to(8.0, -50.0); c.line_to(8.0, -30.0);
    c.quad_to(18.0, -26.0, 18.0, -10.0); c.line_to(18.0, 40.0); c.line_to(-18.0, 40.0); c.close_path();
    c.fill_style(lin(-18.0, 0.0, 18.0, 0.0).stop(0.0, "#2fae2a").stop(0.5, "#8dff5c").stop(1.0, "#2a8f26"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#fff4cf"); c.fill_rect(-14.0, 2.0, 28.0, 26.0); c.stroke_rect(-14.0, 2.0, 28.0, 26.0);
    let fx = (t * 3.0).sin() * 3.0;
    c.fill_style("#39c43a"); c.begin_path(); c.arc(fx, 12.0, 4.0, 0.0, TAU); c.fill();
    c.fill_style("rgba(120,255,120,0.7)"); c.begin_path();
    c.ellipse(fx - 6.0, 9.0, 6.0, 3.0, -0.6 + (t * 20.0).sin() * 0.3, 0.0, TAU, false);
    c.ellipse(fx + 6.0, 9.0, 6.0, 3.0, 0.6 - (t * 20.0).sin() * 0.3, 0.0, TAU, false); c.fill();
    c.fill_style("#7a4a24"); rr(c, -7.0, -60.0, 14.0, 12.0, 3.0); c.fill(); c.stroke();
    c.restore();
    c.save(); c.translate(26.0, -18.0); c.rotate(0.5); c.fill_style("#c9ced6"); c.fill_rect(-4.0, -4.0, 26.0, 8.0); c.stroke_style(OL); c.line_width(lw * 0.6); c.stroke_rect(-4.0, -4.0, 26.0, 8.0);
    c.fill_style("#ffffff"); c.fill_rect(4.0, -9.0, 10.0, 7.0); c.stroke_rect(4.0, -9.0, 10.0, 7.0); c.restore();
}
fn draw_dabs(c: &mut Ctx, lw: f32, t: f32) {
    c.begin_path(); c.ellipse(-6.0, 22.0, 26.0, 20.0, 0.0, 0.0, TAU, false);
    fill_stroke(c, "rgba(190,235,255,0.45)", lw);
    c.fill_style("rgba(80,170,230,0.45)"); c.begin_path(); c.ellipse(-6.0, 30.0, 22.0, 9.0, 0.0, 0.0, TAU, false); c.fill();
    c.fill_style("rgba(190,235,255,0.45)"); rr(c, -14.0, -46.0, 16.0, 52.0, 6.0); c.fill(); c.stroke();
    c.begin_path(); c.move_to(12.0, 14.0); c.line_to(30.0, -2.0); c.stroke_style(OL); c.line_width(lw * 1.8); c.stroke();
    c.stroke_style("#e8f4ff"); c.line_width(lw); c.stroke();
    c.fill_style("#f2f7fb"); rr(c, 24.0, -14.0, 16.0, 14.0, 4.0); c.fill(); c.stroke_style(OL); c.line_width(lw * 0.8); c.stroke();
    c.fill_style("#ffcf33"); c.begin_path(); c.arc(32.0, -9.0, 4.0, 0.0, TAU); c.fill();
    let fl = 0.8 + 0.2 * (t * 30.0).sin();
    c.fill_style("rgba(80,160,255,0.85)"); c.begin_path(); c.move_to(46.0, -2.0); c.quad_to(54.0, -12.0 * fl, 46.0, -26.0 * fl); c.quad_to(40.0, -12.0, 46.0, -2.0); c.fill();
    c.fill_style("#d9a640"); c.begin_path(); c.arc(-4.0, -32.0, 3.0, 0.0, TAU); c.fill();
}
fn draw_cigar(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(-0.3);
    rr(c, -46.0, -9.0, 86.0, 18.0, 9.0);
    c.fill_style(lin(0.0, -9.0, 0.0, 9.0).stop(0.0, "#c08a58").stop(1.0, "#6e4524"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#d4202b"); c.fill_rect(-26.0, -9.0, 14.0, 18.0); c.stroke_rect(-26.0, -9.0, 14.0, 18.0);
    c.fill_style("#ffd34d"); c.fill_rect(-22.0, -3.0, 6.0, 6.0);
    c.fill_style("#8f8f8f"); c.fill_rect(38.0, -8.0, 6.0, 16.0);
    c.fill_style(rgba(255.0, 110.0, 40.0, 0.6 + 0.4 * (t * 8.0).sin())); c.fill_rect(42.0, -7.0, 4.0, 14.0);
    c.restore();
    c.fill_style("rgba(220,220,220,0.5)"); c.begin_path(); c.arc(38.0 + (t * 2.0).sin() * 4.0, -32.0 - ((t * 20.0) % 16.0), 6.0, 0.0, TAU); c.fill();
}
fn draw_2cb(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(t * 0.8);
    for i in 0..12 {
        let fi = i as f32;
        c.fill_style(hsl(fi * 30.0, 95.0, 62.0));
        c.begin_path(); c.arc(0.0, 0.0, 44.0, fi * TAU / 12.0, (fi + 1.0) * TAU / 12.0); c.line_to(0.0, 0.0); c.fill();
    }
    c.restore();
    c.begin_path(); c.arc(0.0, 0.0, 32.0, 0.0, TAU);
    c.fill_style(rad(-8.0, -10.0, 3.0, 0.0, 0.0, 34.0).stop(0.0, "#ffe3f5").stop(1.0, "#ff7fd0"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    label(c, "bold 20px sans-serif", "rgba(150,20,110,0.6)", "2C", 0.0, 1.0);
}
fn draw_toad(c: &mut Ctx, lw: f32, t: f32) {
    c.fill_style(rad(0.0, 0.0, 6.0, 0.0, 0.0, 50.0).stop(0.0, "rgba(255,255,255,0.95)").stop(1.0, "rgba(255,255,255,0)"));
    c.begin_path(); c.arc(0.0, 0.0, 50.0, 0.0, TAU); c.fill();
    c.fill_style("#7a8a3a"); c.begin_path(); c.ellipse(0.0, 10.0, 36.0, 24.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("#5f6e2a");
    for p in [(-16.0f32, 6.0f32), (10.0, 16.0), (18.0, 2.0), (-4.0, 22.0)] { c.begin_path(); c.arc(p.0, p.1, 4.0, 0.0, TAU); c.fill(); }
    for x in [-14.0f32, 14.0] {
        c.fill_style("#8c9c44"); c.begin_path(); c.arc(x, -10.0, 10.0, 0.0, TAU); c.fill(); c.stroke();
        c.fill_style("#111"); c.begin_path(); c.ellipse(x, -10.0, 5.0, 2.0 + (t * 0.7).sin().abs() * 3.0, 0.0, 0.0, TAU, false); c.fill();
    }
    c.stroke_style(OL); c.line_width(lw * 0.6); c.begin_path(); c.arc(0.0, 6.0, 12.0, 0.2, PI - 0.2); c.stroke();
}
fn draw_dxm(c: &mut Ctx, lw: f32, t: f32) {
    rr(c, -24.0, -26.0, 48.0, 66.0, 8.0); fill_stroke(c, "#c4122f", lw);
    c.fill_style("rgba(255,255,255,0.25)"); c.fill_rect(-18.0, -20.0, 6.0, 52.0);
    c.fill_style("#fff"); c.fill_rect(-20.0, -4.0, 40.0, 26.0); c.stroke_rect(-20.0, -4.0, 40.0, 26.0);
    label(c, "bold 12px sans-serif", "#c4122f", "ROBO", 0.0, 4.0);
    c.font("bold 8px sans-serif"); c.fill_text("COUGH", 0.0, 15.0);
    c.fill_style("#f2f2f2"); c.begin_path(); c.move_to(-18.0, -26.0); c.line_to(18.0, -26.0); c.line_to(14.0, -46.0); c.line_to(-14.0, -46.0); c.close_path(); c.fill(); c.stroke();
    let k = if (t * 4.0).sin() > 0.6 { 2.0 } else { 0.0 };
    c.fill_style("#ff4d6d"); c.fill_rect(-8.0 + k, -40.0, 16.0, 6.0);
}
fn draw_kratom(c: &mut Ctx, lw: f32, t: f32) {
    rr(c, -30.0, -16.0, 50.0, 52.0, 8.0); fill_stroke(c, "#e9e4d8", lw);
    c.begin_path(); c.arc(24.0, 8.0, 13.0, -PI / 2.0, PI / 2.0); c.line_width(lw * 1.4); c.stroke();
    c.fill_style("#6f9a3a"); c.begin_path(); c.ellipse(-5.0, -14.0, 24.0, 6.0, 0.0, 0.0, TAU, false); c.fill(); c.line_width(lw); c.stroke();
    c.fill_style("#8bbf5a");
    for p in [(-30.0f32, -34.0f32, -0.6f32), (-8.0, -40.0, 0.3), (14.0, -32.0, 0.9)] {
        c.save(); c.translate(p.0, p.1); c.rotate(p.2); c.begin_path(); c.ellipse(0.0, 0.0, 13.0, 6.0, 0.0, 0.0, TAU, false); c.fill();
        c.stroke_style(OL); c.line_width(lw * 0.6); c.stroke(); c.restore();
    }
    c.stroke_style("rgba(255,255,255,0.5)"); c.line_width(lw * 0.6);
    c.begin_path(); c.move_to(-10.0, -22.0); c.quad_to(-16.0 + (t * 2.0).sin() * 4.0, -34.0, -10.0, -46.0); c.stroke();
}
fn draw_kava(c: &mut Ctx, lw: f32, t: f32) {
    c.begin_path(); c.move_to(-42.0, -4.0); c.quad_to(0.0, 46.0, 42.0, -4.0); c.close_path(); fill_stroke(c, "#6b4a2e", lw);
    c.fill_style("#4a321e");
    for i in 0..6 { c.fill_rect(-30.0 + i as f32 * 11.0, 6.0 + (i % 2) as f32 * 6.0, 6.0, 3.0); }
    c.fill_style("#b89a6a"); c.begin_path(); c.ellipse(0.0, -4.0, 42.0, 9.0, 0.0, 0.0, TAU, false); c.fill(); c.stroke();
    c.fill_style("rgba(255,255,255,0.35)"); c.begin_path(); c.ellipse(-12.0 + t.sin() * 4.0, -6.0, 10.0, 3.0, 0.0, 0.0, TAU, false); c.fill();
}
fn draw_nutmeg(c: &mut Ctx, lw: f32, t: f32) {
    c.fill_style("#8a4a26"); c.begin_path(); c.ellipse(-16.0, 14.0, 24.0, 18.0, 0.3, 0.0, TAU, false); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.stroke_style("rgba(60,25,10,0.6)"); c.line_width(lw * 0.5);
    for i in 0..4 { let fi = i as f32; c.begin_path(); c.arc(-16.0, 14.0, 6.0 + fi * 4.0, fi, fi + 2.0); c.stroke(); }
    c.fill_style("#f4ecdc"); c.begin_path(); c.arc(22.0, -20.0, 18.0, 0.0, TAU); c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.save(); c.translate(22.0, -20.0); c.rotate(t * 2.0); c.begin_path(); c.move_to(0.0, 0.0); c.line_to(0.0, -13.0); c.stroke(); c.restore();
    c.save(); c.translate(22.0, -20.0); c.rotate(t * 0.2); c.begin_path(); c.move_to(0.0, 0.0); c.line_to(9.0, 0.0); c.stroke(); c.restore();
}
fn draw_spice(c: &mut Ctx, lw: f32, t: f32) {
    c.save(); c.rotate(0.12 + (t * 5.0).sin() * 0.03);
    rr(c, -30.0, -40.0, 60.0, 80.0, 6.0);
    c.fill_style(lin(-30.0, -40.0, 30.0, 40.0).stop(0.0, "#d4ff4d").stop(0.5, "#3ad17a").stop(1.0, "#1b6fd6"));
    c.fill(); c.stroke_style(OL); c.line_width(lw); c.stroke();
    c.fill_style("rgba(255,255,255,0.3)"); c.fill_rect(-30.0, -40.0, 60.0, 8.0);
    label(c, "bold 15px sans-serif", "#111", "K2", 0.0, -12.0);
    c.font("bold 7px sans-serif"); c.fill_text("NOT FOR HUMAN", 0.0, 10.0); c.fill_text("CONSUMPTION", 0.0, 19.0);
    c.fill_style("#ffde00"); c.begin_path();
    for i in 0..10 { let a = i as f32 * PI / 5.0; let r = if i % 2 == 1 { 6.0 } else { 13.0 }; c.line_to(14.0 + a.cos() * r, -28.0 + a.sin() * r); }
    c.close_path(); c.fill();
    c.restore();
}

/// Draw an item icon centred at (x, y), `size` world units across.
pub fn draw_item(c: &mut Ctx, id: &str, x: f32, y: f32, size: f32, time: f32) {
    let size = if size > 0.0 { size } else { 40.0 };
    let k = size / 100.0;
    c.save();
    c.translate(x, y);
    c.scale(k, k);
    c.line_join("round");
    c.line_cap("round");
    let lw = 3.4f32.max(1.3 / k);
    let t = time;
    match id {
        "absinthe" => draw_absinthe(c, lw, t), "dabs" => draw_dabs(c, lw, t), "cigar" => draw_cigar(c, lw, t), "2cb" => draw_2cb(c, lw, t),
        "toad" => draw_toad(c, lw, t), "dxm" => draw_dxm(c, lw, t), "kratom" => draw_kratom(c, lw, t), "kava" => draw_kava(c, lw, t),
        "nutmeg" => draw_nutmeg(c, lw, t), "spice" => draw_spice(c, lw, t), "booze" => draw_booze(c, lw, t), "bong" => draw_bong(c, lw, t),
        "bubbler" => draw_bubbler(c, lw, t), "pipe" => draw_pipe(c, lw, t), "cart" => draw_cart(c, lw, t), "vape" => draw_vape(c, lw, t),
        "fatty" => draw_fatty(c, lw, t), "acid" => draw_acid(c, lw, t), "shrooms" => draw_shrooms(c, lw, t), "peyote" => draw_peyote(c, lw, t),
        "adderall" => draw_adderall(c, lw, t), "coke" => draw_coke(c, lw, t), "ketamine" => draw_ketamine(c, lw, t), "dmt" => draw_dmt(c, lw, t),
        "molly" => draw_molly(c, lw, t), "whippets" => draw_whippets(c, lw, t), "xanax" => draw_xanax(c, lw, t), "brownie" => draw_brownie(c, lw, t),
        "lean" => draw_lean(c, lw, t), "salvia" => draw_salvia(c, lw, t), "ayahuasca" => draw_ayahuasca(c, lw, t), "poppers" => draw_poppers(c, lw, t),
        "bathsalts" => draw_bathsalts(c, lw, t),
        _ => draw_joint(c, lw, t),
    }
    c.restore();
}
