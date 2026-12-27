// HIGH OFFICE — roster: fighter data (player + the 20-person ladder) and the procedural
// caricature renderer. Everything is drawn with paths: chunky outlines, cel shading, big heads.
use crate::anim::{self, K, X};
use crate::gfx::{css, Ctx, TAU};
use femtovg::Color;
use std::cell::Cell;
use std::f32::consts::PI;
use std::sync::OnceLock;

const T_LEN: f32 = 62.0;
const THIGH: f32 = 50.0;
const SHIN: f32 = 48.0;
const UARM: f32 = 36.0;
const FARM: f32 = 34.0;
/// Height of the waist: what the body turns over.
const PIVOT: f32 = -95.0;

// ===================================================================== colour helpers
pub fn h(s: &str) -> Color { css(s) }
const UNSET: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
fn unset(c: Color) -> bool { c.a == 0.0 }
fn q(v: f32) -> f32 { (v.clamp(0.0, 255.0)).round() / 255.0 }
/// amt < 0 darkens toward black, amt > 0 lightens toward white
pub fn shade(c: Color, amt: f32) -> Color {
    let (r, g, b) = (c.r * 255.0, c.g * 255.0, c.b * 255.0);
    if amt < 0.0 { Color::rgbaf(q(r * (1.0 + amt)), q(g * (1.0 + amt)), q(b * (1.0 + amt)), 1.0) }
    else { Color::rgbaf(q(r + (255.0 - r) * amt), q(g + (255.0 - g) * amt), q(b + (255.0 - b) * amt), 1.0) }
}
pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::rgbaf(q((a.r + (b.r - a.r) * k) * 255.0), q((a.g + (b.g - a.g) * k) * 255.0), q((a.b + (b.b - a.b) * k) * 255.0), 1.0)
}

thread_local! {
    static TG: Cell<f32> = const { Cell::new(0.0) };
    static TF: Cell<f32> = const { Cell::new(0.0) };
    static LO: Cell<bool> = const { Cell::new(false) };
    /// shoulder twist of the body being drawn
    static TW: Cell<f32> = const { Cell::new(0.0) };
    static TC: Cell<[f32; 4]> = const { Cell::new([0.0; 4]) };
}
fn lo() -> bool { LO.with(|l| l.get()) }
/// current draw tint (green-out / hit flash)
fn cc(c: Color) -> Color {
    let tg = TG.with(|v| v.get());
    let tf = TF.with(|v| v.get());
    let tc = TC.with(|v| v.get());
    if tg == 0.0 && tf == 0.0 && tc[3] == 0.0 { return c; }
    let (mut r, mut g, mut b) = (c.r * 255.0, c.g * 255.0, c.b * 255.0);
    if tc[3] > 0.0 { // colour wash (afterimages, acid trails): keep the light/dark shape, take the hue
        let l = (r * 0.3 + g * 0.59 + b * 0.11) / 255.0;
        let m = tc[3];
        let (tr, tgc, tb) = (tc[0] * (0.35 + l * 1.1), tc[1] * (0.35 + l * 1.1), tc[2] * (0.35 + l * 1.1));
        r += (tr.min(255.0) - r) * m; g += (tgc.min(255.0) - g) * m; b += (tb.min(255.0) - b) * m;
    }
    if tg > 0.0 { let m = 0.55 * tg; r += (60.0 - r) * m; g += (215.0 - g) * m; b += (95.0 - b) * m; }
    if tf > 0.0 { let m = 0.85 * tf; r += (255.0 - r) * m; g += (255.0 - g) * m; b += (255.0 - b) * m; }
    Color::rgbaf(q(r), q(g), q(b), c.a)
}
fn cs(s: &str) -> Color { cc(h(s)) }
fn out() -> Color { cs("#17131d") }
const OUT_HEX: &str = "#17131d";

// ===================================================================== math helpers
fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
pub fn ease(x: f32) -> f32 { let x = clamp01(x); x * x * (3.0 - 2.0 * x) }
/// attack curve: small wind-up, full extension around t = 0.4..0.7, recover
pub fn strike(t: f32) -> f32 {
    if t < 0.15 { return -0.25 * (t / 0.15); }
    if t < 0.4 { return -0.25 + 1.25 * ease((t - 0.15) / 0.25); }
    if t < 0.7 { return 1.0; }
    1.0 - ease((t - 0.7) / 0.3)
}
/// two-bone IK. bend +1 = elbow below/behind, -1 = knee forward. returns [ax,ay, jx,jy, ex,ey]
fn ik(ax: f32, ay: f32, tx: f32, ty: f32, l1: f32, l2: f32, bend: f32) -> [f32; 6] {
    let (mut dx, mut dy) = (tx - ax, ty - ay);
    let mut d = (dx * dx + dy * dy).sqrt();
    let maxd = l1 + l2 - 0.5;
    let mind = (l1 - l2).abs() + 2.0;
    if d < 0.001 { dx = 0.0; dy = mind; d = mind; }
    if d > maxd { let k = maxd / d; dx *= k; dy *= k; d = maxd; }
    else if d < mind { let k = mind / d; dx *= k; dy *= k; d = mind; }
    let base = dy.atan2(dx);
    let ca = (l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d);
    let a = ca.clamp(-1.0, 1.0).acos();
    let ang = base + bend * a;
    [ax, ay, ax + ang.cos() * l1, ay + ang.sin() * l1, ax + dx, ay + dy]
}
pub fn hash(s: &str) -> i32 {
    let mut h: i32 = 7;
    for ch in s.encode_utf16() { h = h.wrapping_mul(31).wrapping_add(ch as i32); }
    h.wrapping_abs()
}

// ===================================================================== drawing primitives
fn stroke_out(c: &mut Ctx, lw: f32) { c.stroke_style(out()); c.line_width(lw); c.stroke(); }
fn fill_out(c: &mut Ctx, col: Color, lw: f32) { c.fill_style(cc(col)); c.fill(); c.stroke_style(out()); c.line_width(lw); c.stroke(); }
fn dot(c: &mut Ctx, x: f32, y: f32, r: f32, col: Color) { c.begin_path(); c.arc(x, y, r, 0.0, TAU); c.fill_style(cc(col)); c.fill(); }
pub fn rrect(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, r: f32) {
    c.begin_path();
    c.move_to(x + r, y); c.line_to(x + w - r, y); c.quad_to(x + w, y, x + w, y + r);
    c.line_to(x + w, y + h - r); c.quad_to(x + w, y + h, x + w - r, y + h);
    c.line_to(x + r, y + h); c.quad_to(x, y + h, x, y + h - r);
    c.line_to(x, y + r); c.quad_to(x, y, x + r, y);
    c.close_path();
}
fn poly(c: &mut Ctx, p: &[f32], ox: f32, oy: f32) {
    c.begin_path(); c.move_to(p[0] + ox, p[1] + oy);
    let mut i = 2;
    while i + 1 < p.len() { c.line_to(p[i] + ox, p[i + 1] + oy); i += 2; }
}
/// thick rounded limb (polyline) with outline + cel shadow + rim highlight
fn limb(c: &mut Ctx, p: &[f32], w: f32, col: Color, lw: f32) {
    c.line_cap("round"); c.line_join("round");
    poly(c, p, 0.0, 0.0);
    c.stroke_style(out()); c.line_width(w + lw * 2.0); c.stroke();
    c.stroke_style(cc(col)); c.line_width(w); c.stroke();
    if lo() { return; }
    let n = p.len();
    let (dx, dy) = (p[n - 2] - p[0], p[n - 1] - p[1]);
    let len = { let l = (dx * dx + dy * dy).sqrt(); if l == 0.0 { 1.0 } else { l } };
    let (mut nx, mut ny) = (-dy / len, dx / len);
    if nx * -0.5 + ny * 0.85 < 0.0 { nx = -nx; ny = -ny; }
    let o = w * 0.27;
    poly(c, p, nx * o, ny * o);
    c.stroke_style(cc(shade(col, -0.26))); c.line_width(w * 0.38); c.stroke();
    let oh = w * 0.24;
    poly(c, p, -nx * oh, -ny * oh);
    c.stroke_style(cc(shade(col, 0.17))); c.line_width(w * 0.13); c.stroke();
    if n == 6 { // cloth bunching on the inside of a bent elbow or knee
        let (ux, uy) = (p[0] - p[2], p[1] - p[3]); let (vx, vy) = (p[4] - p[2], p[5] - p[3]);
        let (lu, lv) = ((ux * ux + uy * uy).sqrt().max(1.0), (vx * vx + vy * vy).sqrt().max(1.0));
        let (ix, iy) = (ux / lu + vx / lv, uy / lu + vy / lv); let bend = (ix * ix + iy * iy).sqrt(); // 0 straight .. 2 folded
        if bend > 0.45 {
            let (ix, iy) = (ix / bend, iy / bend); let k = (bend - 0.45).min(0.8);
            c.stroke_style(cc(shade(col, -0.42))); c.line_width(1.5);
            c.begin_path();
            for s in [-1.0f32, 0.0, 1.0] {
                let (ax, ay) = (if s < 0.0 { ux / lu } else { vx / lv }, if s < 0.0 { uy / lu } else { vy / lv }); let o = if s == 0.0 { 0.0 } else { w * 0.42 };
                let (bx, by) = (p[2] + ix * w * 0.46 + ax * o, p[3] + iy * w * 0.46 + ay * o);
                c.move_to(bx, by); c.line_to(bx - ix * w * (0.35 + 0.35 * k) + ax * 1.5, by - iy * w * (0.35 + 0.35 * k) + ay * 1.5);
            }
            c.stroke();
        }
    }
}

// ===================================================================== cast data
#[derive(Clone, Debug)]
pub struct Look {
    pub skin: Color, pub hair: Color, pub hair_style: &'static str, pub v: f32, pub hl: f32, pub bob_short: bool,
    pub brow: Color, pub brow_w: f32, pub beard: Option<&'static str>, pub beard_col: Color, pub stache: bool, pub big_stache: bool,
    pub eye: Color, pub glasses: Option<&'static str>, pub glass_col: Color,
    pub outfit: &'static str, pub jacket: Color, pub pants: Color, pub shirt: Color, pub tie: Option<Color>, pub open: bool,
    pub shoes: Color, pub build: f32, pub h: f32, pub female: bool, pub lips: Option<Color>, pub jaw: f32,
    pub mood: &'static str, pub brows: &'static str, pub intro_mouth: &'static str, pub intro_brow: &'static str,
    pub pin: Option<Color>, pub pocket: Option<Color>, pub pearls: bool, pub earring: bool, pub trim: Vec<Color>,
    pub vest: Color, pub bisht: Color, pub trim_col: Color,
    pub intro: &'static str, pub victory: &'static str, pub prop: Option<&'static str>,
    pub sleeve: Color, pub cuff: Option<Color>, pub shaved: Color, pub phase: f32,
}
fn ld() -> Look {
    Look {
        skin: h("#e8b48f"), hair: h("#2a1f1a"), hair_style: "neat", v: 0.0, hl: 0.0, bob_short: false,
        brow: UNSET, brow_w: 3.3, beard: None, beard_col: UNSET, stache: false, big_stache: false,
        eye: h("#3b2a1f"), glasses: None, glass_col: h("#1c1c1c"),
        outfit: "suit", jacket: h("#232a3a"), pants: UNSET, shirt: h("#f4f4f2"), tie: None, open: false,
        shoes: h("#1b1614"), build: 1.0, h: 1.0, female: false, lips: None, jaw: 0.0,
        mood: "flat", brows: "neutral", intro_mouth: "smirk", intro_brow: "neutral",
        pin: None, pocket: None, pearls: false, earring: false, trim: vec![],
        vest: h("#c46a1f"), bisht: h("#2a1d14"), trim_col: h("#d4a73c"),
        intro: "point", victory: "pump", prop: None,
        sleeve: UNSET, cuff: None, shaved: UNSET, phase: 0.0,
    }
}
impl Look {
    fn finish(mut self, id: &str) -> Look {
        if unset(self.pants) { self.pants = self.jacket; }
        if unset(self.sleeve) { self.sleeve = if self.outfit == "kurta" || self.outfit == "thobe" { self.shirt } else { self.jacket }; }
        self.cuff = if self.outfit == "suit" || self.outfit == "blazer" { Some(self.shirt) } else { None };
        if unset(self.brow) { self.brow = shade(self.hair, -0.15); }
        if unset(self.beard_col) { self.beard_col = self.hair; }
        self.shaved = mix(self.skin, self.hair, 0.4);
        self.phase = (hash(id) % 97) as f32 / 97.0 * 6.0;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Special { pub kind: &'static str, pub name: &'static str, pub label: &'static str, pub shape: &'static str, pub color: &'static str, pub dmg: f32, pub speed: f32 }
#[derive(Clone, Debug)]
pub struct SuperDef { pub name: &'static str, pub color: &'static str, pub lines: [&'static str; 3] }
#[derive(Clone, Copy, Debug)]
pub struct Stats { pub hp: f32, pub power: f32, pub speed: f32 }
#[derive(Clone, Debug)]
pub struct Quotes { pub intro: &'static str, pub win: &'static str, pub lose: &'static str }

#[derive(Clone, Debug)]
pub struct Def {
    pub id: &'static str, pub name: &'static str, pub short: &'static str, pub title: &'static str,
    pub country: &'static str, pub flag: Vec<&'static str>, pub bio: &'static str, pub style: &'static str,
    pub stats: Stats, pub look: Look, pub specials: Vec<Special>, pub sup: SuperDef, pub favorite: &'static str, pub quotes: Quotes,
}

fn sp(kind: &'static str, name: &'static str, label: &'static str, shape: &'static str, color: &'static str, dmg: f32, speed: f32) -> Special {
    Special { kind, name, label, shape, color, dmg, speed }
}
#[allow(clippy::too_many_arguments)]
fn mk(id: &'static str, name: &'static str, short: &'static str, title: &'static str, country: &'static str, flag: &[&'static str],
      bio: &'static str, style: &'static str, st: (f32, f32, f32), look: Look, specials: Vec<Special>,
      sup: (&'static str, &'static str, [&'static str; 3]), favorite: &'static str, quotes: (&'static str, &'static str, &'static str)) -> Def {
    Def {
        id, name, short, title, country, flag: flag.to_vec(), bio, style,
        stats: Stats { hp: st.0, power: st.1, speed: st.2 },
        look: look.finish(id), specials,
        sup: SuperDef { name: sup.0, color: sup.1, lines: sup.2 },
        favorite, quotes: Quotes { intro: quotes.0, win: quotes.1, lose: quotes.2 },
    }
}

pub struct Roster { pub player: Def, pub ladder: Vec<Def> }
impl Roster {
    pub fn by_id(&self, id: &str) -> Option<&Def> {
        if self.player.id == id { return Some(&self.player); }
        self.ladder.iter().find(|d| d.id == id)
    }
    /// player + ladder, in select-screen order
    pub fn all(&self) -> Vec<&Def> { std::iter::once(&self.player).chain(self.ladder.iter()).collect() }
}
static ROSTER: OnceLock<Roster> = OnceLock::new();
pub fn roster() -> &'static Roster { ROSTER.get_or_init(build) }
pub fn ladder() -> &'static [Def] { &roster().ladder }

fn build() -> Roster {
    let player = mk("mamdani", "Zohran Mamdani", "MAMDANI", "Mayor of New York City", "New York City", &["#003884", "#FFFFFF", "#FF6319"],
        "Ran on free buses and frozen rent. Now running the man cave.", "balanced", (1.0, 1.0, 1.05),
        Look { skin: h("#b98a66"), hair: h("#1b1512"), hair_style: "tousled", v: 1.0, beard: Some("short"), stache: true,
            eye: h("#2b1d14"), jacket: h("#1b2846"), shirt: h("#f6f6f3"), tie: None, pocket: Some(h("#1f6feb")), pin: Some(h("#1f6feb")),
            build: 0.94, mood: "grin", intro_mouth: "grin", intro: "hold", prop: Some("bus"), victory: "pump", ..ld() },
        vec![sp("projectile", "Free Bus", "FREE BUS", "bus", "#1f6feb", 80.0, 560.0), sp("slam", "Rent Freeze", "RENT FREEZE", "", "#8fe3ff", 95.0, 0.0)],
        ("Contact High: Tax the Rich", "#1f6feb", ["FREE BUSES", "FROZEN RENT", "TAX THE RICH"]), "joint",
        ("Free buses, frozen rent, and a fully funded sesh.", "Rent's frozen. So are you. Next stop: the top.", "Even the M15 local gets there faster than me."));

    let ladder = vec![
        mk("carney", "Mark Carney", "CARNEY", "Prime Minister of Canada", "Canada", &["#FF0000", "#FFFFFF", "#FF0000"],
            "Ex-central banker. Will lower your rates, then your health bar.", "balanced", (0.88, 0.86, 0.92),
            Look { skin: h("#efc9ab"), hair: h("#a3a5a9"), hair_style: "neat", v: 0.0, brow: h("#7d7f84"), eye: h("#4a5f78"),
                jacket: h("#262d3d"), tie: Some(h("#c8102e")), pin: Some(h("#d52b1e")), mood: "smile", build: 0.95, intro: "elbows", victory: "pump", ..ld() },
            vec![sp("dash", "Elbows Up", "ELBOWS UP", "", "#d52b1e", 75.0, 0.0), sp("projectile", "Counter-Tariff", "COUNTER-TARIFF", "coin", "#ff5a4f", 70.0, 540.0)],
            ("Contact High: Elbows Up", "#d52b1e", ["MAPLE", "LOONIE", "ELBOWS UP"]), "joint",
            ("Elbows up. Also, this is perfectly legal back home.", "Sorry about that. Not sorry about the counter-tariffs.", "I'll need to consult the Bank of Canada on this.")),
        mk("burnham", "Andy Burnham", "BURNHAM", "Prime Minister of the United Kingdom", "United Kingdom", &["#012169", "#FFFFFF", "#C8102E"],
            "The King of the North finally moved south. Still talks about buses.", "rushdown", (0.9, 0.88, 0.98),
            Look { skin: h("#efc6a3"), hair: h("#2b2019"), hair_style: "neat", v: 2.0, brow_w: 4.0, eye: h("#3d4a5a"),
                jacket: h("#272b33"), tie: Some(h("#c8102e")), mood: "smile", intro: "point", victory: "arms", ..ld() },
            vec![sp("projectile", "Bee Network", "BEE NETWORK", "bus", "#f5c400", 70.0, 580.0), sp("uppercut", "Mayor of the North", "KING OF THE NORTH", "", "#c8102e", 85.0, 0.0)],
            ("Contact High: Northern Powerhouse", "#f5c400", ["BEE", "NETWORK", "KING OF THE NORTH"]), "pipe",
            ("Proper man cave, this. Bit damp. Feels like Manchester.", "Buses regulated. Opponent regulated. Sorted.", "Right. Back on the Bee Network, then.")),
        mk("meloni", "Giorgia Meloni", "MELONI", "Prime Minister of Italy", "Italy", &["#009246", "#FFFFFF", "#CE2B37"],
            "Youth activist turned PM. Can win a debate with hand gestures alone.", "rushdown", (0.9, 0.92, 1.06),
            Look { skin: h("#f0c6a2"), hair: h("#e3c27a"), hair_style: "bob", female: true, lips: Some(h("#b5525a")), brow_w: 2.5,
                brow: h("#8a6a3a"), eye: h("#4a3a2a"), outfit: "blazer", jacket: h("#1d1d24"), shirt: h("#f5f5f5"),
                h: 0.93, build: 0.86, jaw: -2.0, mood: "smirk", intro: "point", victory: "wave", earring: true, ..ld() },
            vec![sp("teleport", "Coalition Shuffle", "COALITION SHUFFLE", "", "#009246", 80.0, 0.0), sp("dash", "Vespa Charge", "VESPA!", "", "#CE2B37", 85.0, 0.0)],
            ("Contact High: Dolce Vita", "#009246", ["ESPRESSO", "VESPA", "CIAO!"]), "vape",
            ("I am Giorgia, I am a mother, and I am extremely relaxed.", "Ciao! The coalition holds. Unlike your guard.", "Mamma mia. Somebody call a confidence vote.")),
        mk("lee", "Lee Jae-myung", "LEE", "President of South Korea", "South Korea", &["#FFFFFF", "#CD2E3A", "#0047A0", "#000000"],
            "Ex-human-rights lawyer. Objects to every combo on procedural grounds.", "balanced", (0.95, 0.93, 0.97),
            Look { skin: h("#efcba5"), hair: h("#3b3634"), hair_style: "neat", v: 1.0, hl: 2.0, glasses: Some("rect"), glass_col: h("#2a2a2a"),
                jacket: h("#232a3c"), tie: Some(h("#1f5fbf")), pin: Some(h("#CD2E3A")), mood: "smile", intro: "hold", prop: Some("doc"), victory: "pump", ..ld() },
            vec![sp("projectile", "K-Wave", "K-WAVE", "wave", "#CD2E3A", 75.0, 520.0), sp("shield", "Emergency Veto", "VETOED", "", "#0047A0", 0.0, 0.0)],
            ("Contact High: Hallyu Overload", "#CD2E3A", ["K-POP", "K-DRAMA", "K.O."]), "cart",
            ("Objection! That bong is leading the witness.", "The court rules: you are thoroughly baked.", "Appeal filed. Snack recess first.")),
        mk("merz", "Friedrich Merz", "MERZ", "Chancellor of Germany", "Germany", &["#000000", "#DD0000", "#FFCE00"],
            "Tall, precise, licensed pilot. Rolls joints to DIN standard.", "zoner", (1.0, 0.95, 0.9),
            Look { skin: h("#f1cdb2"), hair: h("#b5a690"), hair_style: "balding", brow: h("#8b7f6c"), eye: h("#5a7a9a"),
                glasses: Some("thin"), glass_col: h("#55575c"), jacket: h("#2a3346"), tie: Some(h("#6f86b0")),
                h: 1.08, build: 0.95, mood: "flat", intro: "adjust", victory: "clap", ..ld() },
            vec![sp("projectile", "Beer-Mat Tax Return", "BEER-MAT TAX", "card", "#FFCE00", 75.0, 600.0), sp("slam", "Debt Brake", "DEBT BRAKE", "", "#DD0000", 95.0, 0.0)],
            ("Contact High: Zeitenwende", "#FFCE00", ["ORDNUNG", "PÜNKTLICH", "ZEITENWENDE"]), "bubbler",
            ("We proceed in an orderly fashion. Puff, puff, pass. Left.", "Efficient. Punctual. You have been filed.", "This was not in the coalition agreement.")),
        mk("lula", "Luiz Inácio Lula da Silva", "LULA", "President of Brazil", "Brazil", &["#009C3B", "#FFDF00", "#002776"],
            "Third term, first sesh. Comebacks are his cardio.", "grappler", (1.04, 1.0, 0.9),
            Look { skin: h("#e3b38c"), hair: h("#c4c4c4"), hair_style: "neat", hl: 5.0, v: -1.0, beard: Some("full"), beard_col: h("#bdbdbd"),
                stache: true, brow: h("#8f8f8f"), jacket: h("#2b2c34"), tie: Some(h("#d1242a")), pin: Some(h("#d1242a")),
                build: 1.12, h: 0.95, mood: "grin", intro_mouth: "grin", intro: "wave", victory: "arms", ..ld() },
            vec![sp("grab", "Abraço do Povo", "BEAR HUG", "", "#009C3B", 100.0, 0.0), sp("summon", "BRICS Delivery", "BRICS", "crate", "#FFDF00", 90.0, 0.0)],
            ("Contact High: The Comeback", "#009C3B", ["SAMBA", "FEIJOADA", "COMEBACK"]), "bong",
            ("Relax, companheiro. Everybody gets a turn on the bong.", "Another comeback! I collect them like football shirts.", "No problem. I always come back. Ask anyone.")),
        mk("sheinbaum", "Claudia Sheinbaum", "SHEINBAUM", "President of Mexico", "Mexico", &["#006847", "#FFFFFF", "#CE1126"],
            "Climate scientist turned president. Peer-reviews your hotbox.", "zoner", (0.98, 1.0, 1.0),
            Look { skin: h("#d9a57f"), hair: h("#2b1e19"), hair_style: "pulled", female: true, lips: Some(h("#9c4a4a")), brow_w: 2.5,
                outfit: "blazer", jacket: h("#7a1f3a"), shirt: h("#f6efe6"), trim: vec![h("#e84a5f"), h("#f7c548"), h("#2a9d8f"), h("#ffffff")],
                h: 0.95, build: 0.86, jaw: -2.0, mood: "smile", intro_mouth: "smile", intro: "point", victory: "wave", ..ld() },
            vec![sp("beam", "Peer-Reviewed Beam", "PEER REVIEWED", "", "#00b37a", 85.0, 0.0), sp("shield", "La Mañanera", "MAÑANERA", "", "#CE1126", 0.0, 0.0)],
            ("Contact High: Peer Review", "#00a36c", ["HYPOTHESIS", "DATA", "CONCLUSION"]), "vape",
            ("Good morning. Today's briefing topic: your defeat.", "Peer reviewed and replicated: you lost.", "Let me revise my methodology.")),
        mk("takaichi", "Sanae Takaichi", "TAKAICHI", "Prime Minister of Japan", "Japan", &["#FFFFFF", "#BC002D", "#FFFFFF"],
            "Former heavy-metal drummer. Now PM. Still hits like a blast beat.", "rushdown", (0.98, 1.04, 1.1),
            Look { skin: h("#f1cfae"), hair: h("#201b1b"), hair_style: "bob", bob_short: true, female: true, lips: Some(h("#a5474f")),
                brow_w: 2.5, outfit: "blazer", jacket: h("#1f2c5a"), shirt: h("#ffffff"), pearls: true,
                h: 0.93, build: 0.86, jaw: -2.0, mood: "smile", intro_mouth: "grin", intro: "drum", victory: "pump", ..ld() },
            vec![sp("dash", "Blast Beat", "BLAST BEAT", "", "#BC002D", 90.0, 0.0), sp("uppercut", "Drum Solo", "DRUM SOLO", "", "#ff5470", 95.0, 0.0)],
            ("Contact High: Work Work Work", "#BC002D", ["WORK", "WORK", "WORK!"]), "cart",
            ("I will work, work, work, work, and work. Then smoke.", "Sticks down. No encore for you.", "I only rehearsed the drum solo.")),
        mk("macron", "Emmanuel Macron", "MACRON", "President of France", "France", &["#0055A4", "#FFFFFF", "#EF4135"],
            "Will invite you to a summit, then win the handshake by force.", "balanced", (1.04, 1.06, 1.06),
            Look { skin: h("#f1c9a7"), hair: h("#4c3526"), hair_style: "wavy", eye: h("#3c6fa8"),
                jacket: h("#1b2347"), tie: Some(h("#18214a")), h: 0.98, mood: "smirk", intro: "adjust", victory: "arms", ..ld() },
            vec![sp("projectile", "Summit Invite", "SUMMIT", "doc", "#0055A4", 80.0, 620.0), sp("dash", "En Marche!", "EN MARCHE", "", "#EF4135", 95.0, 0.0)],
            ("Contact High: Article 49.3", "#0055A4", ["VETO", "DECREE", "49.3"]), "pipe",
            ("We must be very relaxed and, at the same time, very strong.", "Magnifique. I will host a summit about this.", "I hereby dissolve this match. New one in three weeks.")),
        mk("vonderleyen", "Ursula von der Leyen", "VON DER LEYEN", "President of the European Commission", "European Union", &["#003399", "#FFCC00", "#003399"],
            "Runs a 27-country club. Brought paperwork to the man cave.", "zoner", (1.08, 1.08, 0.98),
            Look { skin: h("#f3d3bc"), hair: h("#e7cf98"), hair_style: "updo", female: true, lips: Some(h("#c0606b")), brow_w: 2.4,
                brow: h("#a68b55"), eye: h("#3c6fa8"), outfit: "blazer", jacket: h("#eab0c3"), pants: h("#3a3f55"), shirt: h("#ffffff"),
                pearls: true, earring: true, h: 0.96, build: 0.88, jaw: -2.0, mood: "smile", intro_mouth: "smile",
                intro: "hold", prop: Some("doc"), victory: "clap", ..ld() },
            vec![sp("beam", "Regulation", "REGULATION", "", "#FFCC00", 95.0, 0.0), sp("summon", "Sanctions Package", "SANCTIONS PKG", "crate", "#003399", 100.0, 0.0)],
            ("Contact High: Qualified Majority", "#FFCC00", ["DRAFT", "AMEND", "ADOPT"]), "bubbler",
            ("This bong complies with all 27 member states.", "Your appeal has been forwarded to Brussels.", "Please submit this defeat in triplicate.")),
        mk("zelensky", "Volodymyr Zelensky", "ZELENSKY", "President of Ukraine", "Ukraine", &["#0057B7", "#FFD700"],
            "Ex-comedian, full-time president. Still won't wear the suit.", "rushdown", (1.06, 1.1, 1.12),
            Look { skin: h("#eac5a3"), hair: h("#3b2b22"), hair_style: "buzz", beard: Some("stubble"), stache: true, eye: h("#5a6a48"),
                outfit: "sweat", jacket: h("#4f5a36"), pants: h("#3f4730"), shoes: h("#2a2620"), h: 0.95,
                mood: "flat", intro: "fist", victory: "thumbs", ..ld() },
            vec![sp("projectile", "Drone Swarm", "DRONE SWARM", "rocket", "#FFD700", 90.0, 640.0), sp("teleport", "Plot Twist", "PLOT TWIST", "", "#0057B7", 95.0, 0.0)],
            ("Contact High: Servant of the People", "#FFD700", ["DRONES", "COMEDY", "RESOLVE"]), "joint",
            ("I need ammunition, not a ride. Okay, maybe one hit.", "Thank you for your support. Next!", "Fine. I'm still not wearing the suit.")),
        mk("erdogan", "Recep Tayyip Erdoğan", "ERDOGAN", "President of Turkey", "Turkey", &["#E30A17", "#FFFFFF"],
            "Ex-footballer. In charge since flip phones were cool.", "grappler", (1.14, 1.14, 0.96),
            Look { skin: h("#e8be98"), hair: h("#a3a3a3"), hair_style: "neat", hl: 7.0, v: -2.0, stache: true, big_stache: true,
                beard_col: h("#8f8f8f"), brow: h("#6f6f6f"), jacket: h("#2a2f3a"), tie: Some(h("#7b1d2b")), pin: Some(h("#E30A17")),
                h: 1.04, build: 1.06, mood: "flat", intro: "raise", victory: "wave", ..ld() },
            vec![sp("grab", "One Minute!", "ONE MINUTE!", "", "#E30A17", 110.0, 0.0), sp("dash", "Free Kick", "FREE KICK", "", "#ff8080", 95.0, 0.0)],
            ("Contact High: One More Term", "#E30A17", ["ONE", "MORE", "TERM"]), "bubbler",
            ("One minute! One minute! It is MY turn on the bubbler.", "Referendum passed. My victory is now extended.", "I demand a recount of that combo.")),
        mk("mbs", "Mohammed bin Salman", "MBS", "Crown Prince & Prime Minister of Saudi Arabia", "Saudi Arabia", &["#006C35", "#FFFFFF", "#006C35"],
            "Building a 170 km city in a straight line. Fights the same way.", "zoner", (1.12, 1.15, 1.04),
            Look { skin: h("#c8946b"), hair: h("#1a1410"), hair_style: "shemagh", beard: Some("short"), stache: true, brow: h("#1a1410"),
                outfit: "thobe", shirt: h("#f6f6f2"), pants: h("#f6f6f2"), bisht: h("#2a1d14"), trim_col: h("#d4a73c"),
                shoes: h("#3a2a1e"), h: 1.04, build: 1.04, mood: "smile", intro_mouth: "smile", intro: "fold", victory: "thumbs", ..ld() },
            vec![sp("beam", "The Line", "THE LINE", "", "#7fffd4", 100.0, 0.0), sp("summon", "Sovereign Fund", "ACQUIRED", "coin", "#d4a73c", 100.0, 0.0)],
            ("Contact High: Vision 2030", "#d4a73c", ["VISION", "20", "30"]), "vape",
            ("I bought this man cave on the way in. Relax.", "Your franchise has been acquired.", "Fine. Add a rematch to the 2030 roadmap.")),
        mk("kim", "Kim Jong Un", "KIM", "Supreme Leader of North Korea", "North Korea", &["#024FA2", "#FFFFFF", "#ED1C27", "#FFFFFF", "#024FA2"],
            "Supreme Leader, supreme haircut, supreme number of test launches.", "zoner", (1.2, 1.16, 0.94),
            Look { skin: h("#f2cfa8"), hair: h("#141212"), hair_style: "flattop", outfit: "mao", jacket: h("#1d1d1f"),
                build: 1.25, h: 0.93, mood: "smile", intro_mouth: "smile", intro: "binoc", victory: "clap", jaw: 2.0, ..ld() },
            vec![sp("projectile", "Test Launch", "TEST LAUNCH", "rocket", "#ED1C27", 100.0, 680.0), sp("shield", "Hermit Mode", "HERMIT MODE", "", "#024FA2", 0.0, 0.0)],
            ("Contact High: Parade Day", "#ED1C27", ["MARCH", "SALUTE", "LAUNCH"]), "bong",
            ("I have inspected this bong. It is supreme.", "Everyone clap. Louder. LOUDER!", "That launch was only a test. Only a test.")),
        mk("modi", "Narendra Modi", "MODI", "Prime Minister of India", "India", &["#FF9933", "#FFFFFF", "#138808"],
            "Selfie champion of every summit. Make in India, smoke in the man cave.", "balanced", (1.18, 1.18, 1.0),
            Look { skin: h("#c99a72"), hair: h("#ececec"), hair_style: "neat", hl: 8.0, v: -2.0, beard: Some("full"), beard_col: h("#efefef"),
                stache: true, brow: h("#d4d4d4"), glasses: Some("thin"), glass_col: h("#8a7a5a"), outfit: "kurta",
                shirt: h("#f3ead6"), vest: h("#d9762b"), pants: h("#f6f1e4"), shoes: h("#4a3424"), pocket: Some(h("#ffffff")),
                h: 0.98, build: 1.05, mood: "smile", intro_mouth: "smile", intro: "namaste", victory: "wave", ..ld() },
            vec![sp("projectile", "Make in India", "MAKE IN INDIA", "crate", "#FF9933", 100.0, 560.0), sp("uppercut", "Moon Shot", "CHANDRAYAAN", "", "#138808", 110.0, 0.0)],
            ("Contact High: Mann Ki Baat", "#FF9933", ["MITRON", "SELFIE", "LANDSLIDE"]), "pipe",
            ("Mitron! Today's address: how I win in one round.", "Big win. Bigger selfie. Let me get the angle.", "This will be discussed on my next radio address.")),
        mk("rubio", "Marco Rubio", "RUBIO", "U.S. Secretary of State", "United States", &["#B22234", "#FFFFFF", "#3C3B6E"],
            "Secretary of State, adviser, archivist, and now your opponent.", "rushdown", (1.16, 1.2, 1.1),
            Look { skin: h("#e2b48e"), hair: h("#1f1814"), hair_style: "neat", v: 1.0, jacket: h("#1c2440"), tie: Some(h("#2f5ea8")),
                pin: Some(h("#b22234")), h: 0.97, mood: "smile", intro: "hold", prop: Some("doc"), victory: "point", ..ld() },
            vec![sp("projectile", "Visa Revoked", "VISA REVOKED", "card", "#3d7bd9", 100.0, 650.0), sp("teleport", "Acting Everything", "ACTING ARCHIVIST", "", "#b22234", 105.0, 0.0)],
            ("Contact High: Acting Everything", "#3d7bd9", ["SECRETARY", "ADVISER", "ARCHIVIST"]), "cart",
            ("I have six job titles and one of them is beating you.", "Visa revoked. Please exit the man cave.", "I'll add 'loser' to my list of acting roles.")),
        mk("vance", "JD Vance", "VANCE", "Vice President of the United States", "United States", &["#B22234", "#FFFFFF", "#3C3B6E"],
            "Vice President, bestselling author, professional tie-breaker.", "grappler", (1.2, 1.22, 1.08),
            Look { skin: h("#f0cdb0"), hair: h("#3a2a20"), hair_style: "neat", v: 2.0, beard: Some("short"), stache: true, eye: h("#3c6fa8"),
                jacket: h("#1f2738"), tie: Some(h("#b3202a")), pin: Some(h("#b22234")), build: 1.04, mood: "flat",
                intro: "hold", prop: Some("gavel"), victory: "pump", ..ld() },
            vec![sp("grab", "Three-Hour Podcast", "PODCAST TOUR", "", "#3c3b6e", 115.0, 0.0), sp("slam", "Tie-Breaking Vote", "TIE-BREAKER", "", "#b22234", 110.0, 0.0)],
            ("Contact High: Deciding Vote", "#b22234", ["YEA", "NAY", "TIE-BREAK"]), "pipe",
            ("I'm here to break the tie. And your guard.", "Tie broken. Senate adjourned. Pass the pipe.", "I'll explain this loss on a three-hour podcast.")),
        mk("putin", "Vladimir Putin", "PUTIN", "President of Russia", "Russia", &["#FFFFFF", "#0039A6", "#D52B1E"],
            "Judo black belt. Prefers long tables and longer stare-downs.", "grappler", (1.24, 1.25, 1.04),
            Look { skin: h("#f0c9aa"), hair: h("#c4ab86"), hair_style: "receding", brow: h("#b39a77"), eye: h("#6c8fb3"),
                jacket: h("#2b2f36"), tie: Some(h("#7a1f2b")), h: 0.94, build: 0.95, mood: "flat", intro_mouth: "flat",
                intro_brow: "angry", intro: "adjust", victory: "fold", ..ld() },
            vec![sp("grab", "Pipeline Shutoff", "PIPELINE SHUTOFF", "", "#5a8fd6", 120.0, 0.0), sp("beam", "Very Long Table", "LONG TABLE", "", "#e8dcc0", 110.0, 0.0)],
            ("Contact High: Very Long Table", "#5a8fd6", ["JUDO", "GAS", "TABLE"]), "bong",
            ("Sit at the far end of my table. Very far.", "Your gas has been shut off.", "This match did not happen. Check state TV.")),
        mk("xi", "Xi Jinping", "XI", "President of China", "China", &["#DE2910", "#FFDE00", "#DE2910"],
            "Plans five years ahead. Scheduled this combo back in 2019.", "zoner", (1.28, 1.26, 1.02),
            Look { skin: h("#efc8a0"), hair: h("#151414"), hair_style: "neat", v: 3.0, hl: 3.0, jacket: h("#1f1f22"), tie: Some(h("#c8102e")),
                build: 1.12, mood: "smile", intro_mouth: "smile", intro: "wave", victory: "clap", ..ld() },
            vec![sp("beam", "Belt & Road", "BELT & ROAD", "", "#c8102e", 115.0, 0.0), sp("shield", "Great Firewall", "FIREWALL", "", "#ffde00", 0.0, 0.0)],
            ("Contact High: Five-Year Plan", "#c8102e", ["PLAN", "BUILD", "EXPORT"]), "pipe",
            ("This is a five-year plan. You have five seconds.", "Harmonious outcome achieved. Please applaud.", "Belt and Road... and couch.")),
        mk("trump", "Donald Trump", "TRUMP", "President of the United States", "United States", &["#B22234", "#FFFFFF", "#3C3B6E"],
            "Final boss. Tariffs everything, including your health bar.", "grappler", (1.35, 1.3, 1.0),
            Look { skin: h("#f0b383"), hair: h("#f0c75e"), hair_style: "swoop", brow: h("#d9b25a"), eye: h("#4a6c8c"),
                jacket: h("#1a2442"), tie: Some(h("#d0202a")), open: true, shirt: h("#ffffff"), pin: Some(h("#b22234")),
                build: 1.22, h: 1.05, jaw: 2.0, mood: "pout", intro_mouth: "pout", intro_brow: "angry",
                intro: "point", victory: "dance", ..ld() },
            vec![sp("projectile", "Tariff", "TARIFF", "crate", "#d0202a", 110.0, 600.0), sp("summon", "Executive Order", "EXECUTIVE ORDER", "doc", "#f2c94c", 125.0, 0.0)],
            ("Contact High: Liberation Day", "#d0202a", ["TARIFFS", "BIGLY", "YOU'RE FIRED"]), "cart",
            ("Tremendous man cave. Biggest bong. People are saying it.", "Nobody's ever been greener than you. Believe me.", "Rigged! Totally rigged. Many people are saying so.")),
    ];
    Roster { player, ladder }
}

// ===================================================================== poses
#[derive(Clone, Copy, Debug)]
pub struct Ex { pub eyes: &'static str, pub brows: &'static str, pub mouth: &'static str, pub blush: bool }
fn ex(eyes: &'static str, brows: &'static str, mouth: &'static str) -> Ex { Ex { eyes, brows, mouth, blush: false } }
fn exb(eyes: &'static str, brows: &'static str, mouth: &'static str, blush: bool) -> Ex { Ex { eyes, brows, mouth, blush } }

#[derive(Clone, Debug)]
pub struct Pose {
    hx: f32, hy: f32, lean: f32, tilt: f32,
    f_f: [f32; 2], f_b: [f32; 2], a_f: [f32; 2], a_b: [f32; 2],
    h_f: &'static str, h_b: &'static str,
    ox: f32, oy: f32, leg_over: bool,
    spin: f32, yaw: f32, tw: f32, sx: f32, sy: f32, el_f: f32, el_b: f32,
    to_mouth: bool, to_eyes: bool, to_nose: bool, mouth_drop: f32, prop_f: Option<&'static str>, prop_b: Option<&'static str>,
    item: Option<&'static str>, item_hold: bool, aura: f32, glow: f32, smoke: f32, smoke_big: f32,
    stars: bool, zs: bool, ex: Ex,
    lighter: bool, lighter_low: bool, flame: bool, bubbles: f32, wipe: f32, item_rot: f32,
    pill: i32, pill_col: Color, pill_k: f32, balloon: f32, balloon_hand: bool,
}
impl Default for Pose {
    fn default() -> Self {
        Pose {
            hx: 0.0, hy: -102.0, lean: 0.07, tilt: 0.0, f_f: [16.0, -10.0], f_b: [-18.0, -10.0], a_f: [22.0, -24.0], a_b: [32.0, -20.0],
            h_f: "fist", h_b: "fist", ox: 0.0, oy: 0.0, leg_over: false,
            spin: 0.0, yaw: 0.0, tw: 0.0, sx: 1.0, sy: 1.0, el_f: 1.0, el_b: 1.0, to_mouth: false, to_eyes: false, to_nose: false,
            mouth_drop: 0.0, prop_f: None, prop_b: None, item: None, item_hold: false, aura: 0.0, glow: 0.0, smoke: -1.0, smoke_big: 1.0,
            stars: false, zs: false, ex: ex("open", "neutral", "flat"),
            lighter: false, lighter_low: false, flame: false, bubbles: 0.0, wipe: 0.0, item_rot: 0.0,
            pill: 0, pill_col: Color::white(), pill_k: 0.0, balloon: 0.0, balloon_hand: false,
        }
    }
}

impl Pose {
    /// Take the body position from an animation key (props, face and smoke stay as they are).
    fn set_body(&mut self, k: &K) {
        self.hx = k.hx; self.hy = k.hy; self.lean = k.lean; self.tilt = k.tilt; self.f_f = k.ff; self.f_b = k.fb; self.a_f = k.af; self.a_b = k.ab;
        self.h_f = k.hf; self.h_b = k.hb; self.ox = k.ox; self.oy = k.oy; self.leg_over = k.over;
        self.spin = k.spin; self.yaw = k.yaw; self.tw = k.tw; self.sx = k.sx; self.sy = k.sy; self.el_f = k.ef; self.el_b = k.eb;
    }
    fn body(&self) -> K {
        K { hx: self.hx, hy: self.hy, lean: self.lean, tilt: self.tilt, ff: self.f_f, fb: self.f_b, af: self.a_f, ab: self.a_b, hf: self.h_f, hb: self.h_b,
            ox: self.ox, oy: self.oy, over: self.leg_over, spin: self.spin, yaw: self.yaw, tw: self.tw, sx: self.sx, sy: self.sy, ef: self.el_f, eb: self.el_b, ..anim::G }
    }
}
/// Older and shorter names for the animation clips.
fn alias(name: &str) -> &str {
    match name {
        "stunned" => "dizzy", "walkBack" | "walkback" | "walkFwd" => "walk", "jump" | "fall" => "rise",
        "hit" | "hurt" | "crouchHit" => "hithigh", "getup" => "wakeup", "ko" | "knockdown" | "dead" | "lose" => "down",
        "grab" => "reach", "throw" => "toss", "uppercut" => "heavy", "taunt" => "intro", "win" => "victory", "punch" => "cross", "crouchPunch" => "sweep",
        "jumpKick" | "airKick" | "airAttack" => "air", "blockstun" => "block", "sleep" => "greenout", "seat" => "sit",
        "finisher" => "stash", "special" | "projectile" => "throwout", "slam" => "leap", "teleport" => "roll", "shield" => "guardup",
        n => n,
    }
}
fn known(name: &str) -> bool {
    matches!(name, "idle" | "walk" | "run" | "dizzy" | "super" | "stash" | "victory" | "intro" | "sit" | "greenout" | "portrait") || anim::keys(name).is_some()
}

fn victory_pose(p: &mut Pose, kind: &str, time: f32) {
    let bounce = (time * 5.0).sin().abs() * 3.0;
    p.hy = -102.0 - bounce; p.lean = 0.0; p.f_f = [14.0, -10.0]; p.f_b = [-16.0, -10.0];
    match kind {
        "dance" => {
            let s = (time * 6.0).sin();
            p.hy = -101.0; p.hx = s * 4.0; p.lean = s * 0.07;
            p.a_f = [36.0, -8.0 + s * 14.0]; p.a_b = [22.0, -8.0 - s * 14.0];
        }
        "wave" => { p.a_f = [26.0 + (time * 9.0).sin() * 9.0, -58.0]; p.h_f = "open"; p.a_b = [4.0, 58.0]; p.h_b = "open"; }
        "arms" => { p.a_f = [-6.0, -66.0]; p.a_b = [24.0, -60.0]; }
        "clap" => {
            let c = (time * 9.0).sin().abs();
            p.hy = -102.0; p.a_f = [36.0, -6.0 - c * 8.0]; p.a_b = [8.0, -4.0 + c * 6.0]; p.h_f = "open"; p.h_b = "open";
        }
        "thumbs" => { p.a_f = [50.0, -12.0]; p.a_b = [32.0, -16.0]; p.h_f = "thumb"; p.h_b = "thumb"; }
        "point" => { p.a_f = [80.0, -16.0]; p.h_f = "point"; p.a_b = [-6.0, 40.0]; }
        "fold" => { p.hy = -102.0; p.a_f = [36.0, 16.0]; p.a_b = [-6.0, 18.0]; p.tilt = -0.1; }
        _ => { p.a_f = [20.0, -62.0 + (time * 10.0).sin() * 5.0]; p.a_b = [-6.0, 40.0]; }
    }
}

fn intro_pose(p: &mut Pose, kind: &str, time: f32, l: &Look) {
    p.lean = 0.02; p.f_f = [14.0, -10.0]; p.f_b = [-18.0, -10.0]; p.hy = -102.0 + (time * 3.0).sin();
    match kind {
        "point" => { p.a_f = [80.0, -16.0]; p.h_f = "point"; p.a_b = [-6.0, 40.0]; p.tilt = -0.06; }
        "raise" => { p.a_f = [24.0, -50.0]; p.h_f = "point"; p.a_b = [4.0, 56.0]; p.h_b = "open"; }
        "hold" => { p.a_f = [30.0, -46.0]; p.prop_f = Some(l.prop.unwrap_or("doc")); p.a_b = [-6.0, 40.0]; p.tilt = -0.05; }
        "adjust" => { p.a_f = [23.0, -9.0 + (time * 5.0).sin() * 2.0]; p.h_f = "open"; p.a_b = [6.0, 56.0]; p.h_b = "open"; p.tilt = -0.1; }
        "fold" => { p.a_f = [36.0, 16.0]; p.a_b = [-6.0, 18.0]; p.tilt = -0.08; }
        "wave" => { p.a_f = [26.0 + (time * 7.0).sin() * 9.0, -58.0]; p.h_f = "open"; p.a_b = [4.0, 58.0]; p.h_b = "open"; }
        "namaste" => { p.a_f = [30.0, 12.0]; p.a_b = [2.0, 14.0]; p.h_f = "open"; p.h_b = "open"; p.tilt = 0.08; }
        "thumbs" => { p.a_f = [50.0, -12.0]; p.a_b = [32.0, -16.0]; p.h_f = "thumb"; p.h_b = "thumb"; }
        "fist" => { p.a_f = [16.0, -62.0]; p.a_b = [4.0, 56.0]; p.h_b = "open"; p.tilt = -0.05; }
        "elbows" => { p.a_f = [-4.0, -36.0]; p.a_b = [-4.0, -38.0]; p.tilt = -0.05; }
        "binoc" => { p.to_eyes = true; p.prop_f = Some("binoc"); p.lean = 0.06; }
        "drum" => {
            let s = (time * 16.0).sin();
            p.a_f = [50.0, 2.0 + s * 10.0]; p.a_b = [30.0, -s * 10.0]; p.prop_f = Some("stick"); p.prop_b = Some("stick");
            p.hy = -102.0 + s.abs() * 1.5;
        }
        _ => { p.a_f = [22.0, -24.0]; }
    }
}

fn seg(t: f32, a: f32, b: f32) -> f32 { clamp01((t - a) / (b - a)) }

/// item use animations: each way of taking something gets its own motion (t runs 0..1 over the use time)
fn use_pose(p: &mut Pose, t: f32, time: f32, bob: f32, item: &'static str, trick: Option<&'static str>) -> Ex {
    let m = if trick.is_some() { "trick" } else { crate::stash::method(item) };
    p.hy = -102.0 + bob * 0.5; p.lean = 0.0; p.a_b = [6.0, 58.0]; p.h_b = "open"; p.h_f = "fist";
    p.item = Some(item);
    fn exhale(p: &mut Pose, k: f32, big: f32) { p.smoke = k; p.smoke_big = big; p.mouth_drop = 12.0 * ease((k * 3.0).min(1.0)); }
    match m {
        "smoke" => {
            if t < 0.68 {
                p.to_mouth = true; p.lighter = t < 0.4; p.flame = t > 0.08 && t < 0.4;
                p.tilt = -0.16 * ease(seg(t, 0.3, 0.55));
                return if t < 0.3 { ex("half", "neutral", "puff") } else { ex("closed", "raised", "puff") };
            }
            p.a_f = [30.0, -20.0]; p.item_hold = true; exhale(p, seg(t, 0.68, 1.0), 1.0); p.tilt = -0.08;
            exb("half", "neutral", "o", true)
        }
        "bong" => {
            if t < 0.66 {
                p.to_mouth = true; p.mouth_drop = 4.0; p.lean = 0.14; p.tilt = 0.18; p.hy = -98.0;
                p.lighter = true; p.lighter_low = true; p.flame = t > 0.06; p.bubbles = seg(t, 0.12, 0.66);
                return ex("closed", "raised", "puff");
            }
            p.a_f = [34.0, 8.0]; p.item_hold = true; p.tilt = -0.32 * ease(seg(t, 0.66, 0.8)); p.lean = -0.08;
            exhale(p, seg(t, 0.68, 1.0), 1.8);
            exb("half", "raised", "o", true)
        }
        "vape" => {
            if t < 0.5 { p.to_mouth = true; p.tilt = -0.1 * ease(seg(t, 0.0, 0.5)); return ex("half", "neutral", "puff"); }
            p.a_f = [30.0, -16.0]; p.item_hold = true; p.tilt = -0.22; exhale(p, seg(t, 0.5, 1.0), 1.6);
            ex("closed", "raised", "o")
        }
        "trick" => {
            if t < 0.35 { p.to_mouth = true; return ex("half", "neutral", "puff"); }
            p.a_f = [28.0, -18.0]; p.item_hold = true; p.item = Some("vape");
            if trick == Some("french") { p.tilt = -0.2; p.a_b = [24.0, -40.0]; p.h_b = "open"; return ex("closed", "raised", "open"); }
            if trick == Some("tornado") { p.lean = 0.2; p.tilt = 0.25; p.a_b = [36.0, 30.0]; p.h_b = "open"; } else { p.a_b = [46.0, -20.0]; }
            ex("open", "raised", "o")
        }
        "tab" | "pill" => {
            p.item = None; p.pill = if m == "tab" { -1 } else { 1 }; p.pill_col = h(crate::stash::item_color(item));
            if t < 0.3 { p.a_f = [34.0, -44.0 * ease(seg(t, 0.0, 0.3))]; p.pill_k = 0.0; return ex("open", "raised", "smirk"); }
            if t < 0.62 {
                p.a_f = [34.0, -44.0 + 10.0 * seg(t, 0.3, 0.4)]; p.h_f = "open"; p.pill_k = seg(t, 0.32, 0.62); p.tilt = -0.28 * ease(seg(t, 0.3, 0.55));
                return ex("open", "raised", "open");
            }
            p.pill_k = -1.0; p.tilt = -0.28 + 0.36 * ease(seg(t, 0.62, 0.8)); p.h_f = "fist"; p.a_f = [24.0, -20.0];
            ex(if t < 0.8 { "closed" } else { "wide" }, "raised", "flat")
        }
        "snort" => {
            if t < 0.45 { p.to_nose = true; p.lean = 0.12; p.tilt = 0.12; p.h_f = "fist"; return ex("half", "neutral", "flat"); }
            if t < 0.6 { p.to_nose = true; p.tilt = -0.38 * ease(seg(t, 0.45, 0.6)); p.lean = -0.05; return ex("wide", "raised", "grit"); }
            p.a_f = [26.0, -16.0]; p.item_hold = true; p.tilt = -0.2 + (time * 38.0).sin() * 0.12 * (1.0 - seg(t, 0.6, 1.0));
            ex("wide", "angry", "grit")
        }
        "sniff" => {
            if t < 0.5 { p.to_nose = true; p.tilt = 0.05; return ex("half", "neutral", "flat"); }
            p.a_f = [26.0, -12.0]; p.item_hold = true; p.tilt = -0.25 + (time * 9.0).sin() * 0.08; p.lean = -0.06;
            exb("wide", "raised", "open", true)
        }
        "balloon" => {
            p.item = None;
            if t < 0.6 { p.to_mouth = true; p.balloon = 1.0 - 0.75 * seg(t, 0.0, 0.6); return ex("half", "raised", "puff"); }
            p.a_f = [26.0, -10.0]; p.h_f = "open"; p.balloon = 0.25; p.balloon_hand = true; p.tilt = (time * 20.0).sin() * 0.1; p.lean = (time * 10.0).sin() * 0.05;
            ex("half", "neutral", "o")
        }
        "eat" => {
            if t < 0.3 { p.to_mouth = true; return ex("open", "raised", "open"); }
            p.item = None; p.a_f = [24.0, -12.0]; p.h_f = "open";
            let chew = (time * 22.0).sin();
            p.hy += chew.abs() * 1.5; p.tilt = if t > 0.85 { -0.15 } else { 0.04 * chew };
            ex(if t > 0.85 { "closed" } else { "half" }, "neutral", if t > 0.85 { "flat" } else if chew > 0.0 { "puff" } else { "flat" })
        }
        "drink" => {
            if t < 0.18 { p.to_mouth = true; p.item_rot = -0.4 * seg(t, 0.0, 0.18); return ex("open", "raised", "o"); }
            if t < 0.7 {
                p.to_mouth = true; p.mouth_drop = -2.0; p.tilt = -0.42; p.lean = -0.1; p.item_rot = -1.15;
                p.hy += (time * 26.0).sin() * 1.2;
                return ex("closed", "raised", "o");
            }
            p.a_f = [30.0, 4.0]; p.item_hold = true; p.wipe = seg(t, 0.7, 1.0); p.tilt = -0.05;
            let booze = crate::stash::is_booze(item);
            exb("half", "neutral", if booze { "grin" } else { "grit" }, booze)
        }
        _ => ex("half", "neutral", "o"),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DrawOpts { pub flash: f32, pub alpha: f32, pub green: f32, pub item: Option<&'static str>, pub shadow: bool, pub trick: Option<&'static str>,
    /// colour wash (r, g, b in 0..255, amount 0..1): afterimages and acid trails
    pub tint: [f32; 4] }
impl Default for DrawOpts { fn default() -> Self { DrawOpts { flash: 0.0, alpha: 1.0, green: 0.0, item: None, shadow: false, trick: None, tint: [0.0; 4] } } }

/// How each fighting style stands between moves.
fn stance(p: &mut Pose, def: &Def, time: f32, ph: f32) {
    let br = (time * 3.2 + ph).sin();
    p.set_body(&anim::G);
    match def.style {
        "rushdown" => { // on the toes, never still
            let b = (time * 6.4 + ph).sin();
            p.hy = -95.0 + b * 2.6; p.hx = (time * 3.2 + ph).cos() * 2.4; p.lean = 0.16; p.tw = (time * 3.2 + ph).sin() * 0.16;
            p.f_f = [27.0, -10.0 - (b.max(0.0)) * 1.6]; p.f_b = [-28.0, -13.0 - (b.max(0.0)) * 2.0];
            p.a_f = [25.0 + (time * 6.4 + ph).cos() * 2.5, -26.0 + b * 2.4]; p.a_b = [34.0 - (time * 6.4 + ph).cos() * 2.5, -21.0 - b * 2.4];
        }
        "grappler" => { // low and wide, hands ready to grab
            p.hy = -89.0 + br * 1.8; p.lean = 0.24 + br * 0.015; p.f_f = [33.0, -10.0]; p.f_b = [-33.0, -10.0]; p.h_f = "open"; p.h_b = "open";
            p.a_f = [40.0 + br * 2.0, -4.0 + br * 2.5]; p.a_b = [44.0 - br * 2.0, -12.0 + br * 2.0];
        }
        "zoner" => { // upright, front hand measuring the distance
            p.hy = -101.0 + br * 1.4; p.lean = 0.02; p.f_f = [18.0, -10.0]; p.f_b = [-24.0, -10.0]; p.tw = -0.25; p.h_b = "open";
            p.a_f = [16.0, -8.0 + br * 1.2]; p.a_b = [50.0 + br * 1.5, -20.0 + br * 2.0];
        }
        _ => { p.hy += br * 2.0; p.lean += br * 0.012; p.a_f[1] += br * 1.6; p.a_b[1] += br * 1.1; p.tw = br * 0.05; }
    }
}

fn build_pose(name: &str, t: f32, time: f32, l: &Look, def: &Def, o: &DrawOpts) -> Pose {
    let mut p = Pose::default();
    let ph = l.phase;
    let bob = (time * 3.2 + ph).sin() * 1.6;
    let blink = (time + ph).rem_euclid(4.3) < 0.11;
    let calm = ex(if blink { "closed" } else { "open" }, l.brows, l.mood);
    let mut e = calm.clone();
    if let Some(k) = anim::sample(name, t) {
        p.set_body(&k);
        p.ex = match k.x {
            X::Calm => calm, X::Grit => ex("open", "angry", "grit"), X::Yell => ex("open", "angry", "yell"), X::Focus => ex("open", "angry", "flat"),
            X::Hurt => ex("squeeze", "worried", "grit"), X::Ouch => ex("squeeze", "worried", "o"), X::Shock => ex("wide", "raised", "o"),
            X::Dazed => ex("x", "worried", "open"), X::Smug => ex("half", "raised", "smile"),
        };
        if matches!(name, "throwout" | "beam" | "rushdown") { p.glow = clamp01(1.0 - (t - 0.55).abs() * 3.0); }
        if name == "charge" { p.hx += (time * 70.0).sin() * 1.2 * t; }
        if name == "beam" && t > 0.55 { p.hx += (time * 80.0).sin() * 1.4; p.hy += (time * 63.0).cos() * 0.8; }
        return p;
    }
    match name {
        "idle" => stance(&mut p, def, time, ph),
        "dizzy" => {
            let w = (time * 3.2).sin();
            p.hx = w * 6.0; p.lean = 0.05 + w * 0.13; p.tilt = -w * 0.22 + 0.1;
            p.a_f = [6.0 + w * 8.0, 60.0]; p.a_b = [12.0 - w * 6.0, 58.0]; p.h_f = "open"; p.h_b = "open";
            p.f_f = [14.0, -10.0]; p.f_b = [-14.0, -10.0]; p.hy = -100.0 + w.abs() * 2.0;
            p.stars = true;
            e = ex("spiral", "worried", "wavy");
        }
        "special" => {
            let s = strike(t); let en = s.max(0.0);
            p.a_f = [24.0 + 44.0 * s, -22.0 + 14.0 * en]; p.a_b = [30.0 + 34.0 * s, -26.0 + 12.0 * en];
            let hh = if en > 0.2 { "open" } else { "fist" }; p.h_f = hh; p.h_b = hh;
            p.lean = 0.04 + 0.16 * en; p.hx = 4.0 * en; p.f_f = [24.0 + 6.0 * en, -10.0]; p.f_b = [-24.0, -10.0];
            p.glow = en;
            e = ex("open", "angry", "yell");
        }
        "super" => {
            let pk = ease((t * 3.0).min(1.0));
            let tr = (time * 40.0).sin() * 0.8 * pk;
            p.hy = -98.0 + tr; p.lean = -0.1 * pk; p.tilt = -0.22 * pk;
            p.f_f = [28.0, -10.0]; p.f_b = [-28.0, -10.0];
            p.a_f = [lerp(22.0, -16.0, pk), lerp(-24.0, -58.0, pk)]; p.a_b = [lerp(32.0, 40.0, pk), lerp(-20.0, -52.0, pk)];
            p.aura = pk.max(0.35);
            e = ex("wide", "angry", "yell");
        }
        "stash" => { e = use_pose(&mut p, t, time, bob, o.item.unwrap_or(if def.favorite.is_empty() { "joint" } else { def.favorite }), o.trick); }
        "victory" => { victory_pose(&mut p, l.victory, time); e = exb("happy", "raised", "grin", true); }
        "intro" => { intro_pose(&mut p, l.intro, time, l); e = ex(if blink { "closed" } else { "open" }, l.intro_brow, l.intro_mouth); }
        "sit" => {
            let br = (time * 2.0 + ph).sin() * 0.8;
            p.hx = 0.0; p.hy = -52.0 + br * 0.3; p.lean = -0.2; p.tilt = 0.08 + br * 0.02;
            p.f_f = [50.0, -10.0]; p.f_b = [42.0, -10.0];
            p.a_f = [36.0, 34.0]; p.h_f = "open"; p.a_b = [-22.0, 14.0]; p.h_b = "open";
            if let Some(it) = o.item { p.a_f = [30.0, 4.0]; p.h_f = "fist"; p.item = Some(it); p.item_hold = true; }
            e = exb(if blink { "closed" } else { "half" }, "neutral", "smile", true);
        }
        "greenout" => {
            let br = (time * 1.6).sin();
            p.hy = -24.0; p.hx = -4.0; p.lean = -0.04 + br * 0.03; p.tilt = 0.5 + br * 0.04;
            p.f_f = [64.0, -9.0]; p.f_b = [54.0, -8.0];
            p.a_f = [18.0, 74.0]; p.a_b = [10.0, 74.0]; p.h_f = "open"; p.h_b = "open";
            p.zs = true;
            e = ex("closed", "worried", "snore");
        }
        "portrait" => {
            p.lean = 0.03; p.a_f = [4.0, 60.0]; p.a_b = [10.0, 58.0]; p.h_f = "open"; p.h_b = "open";
            e = ex("open", l.brows, l.mood);
        }
        _ => { p.hy += bob; }
    }
    p.ex = e;
    p
}

// ===================================================================== body parts
fn draw_hand(c: &mut Ctx, l: &Look, x: f32, y: f32, dx: f32, dy: f32, lw: f32, mode: &str) {
    let skin = l.skin;
    let dark = shade(skin, -0.35);
    c.save(); c.translate(x, y); c.rotate(dy.atan2(dx)); // from here +x runs along the forearm
    c.line_cap("round"); c.line_join("round");
    match mode {
        "open" => {
            let (n, spread) = (4, 0.24);
            for pass in 0..2 {
                c.begin_path();
                for i in 0..n {
                    let a = (i as f32 - 1.5) * spread; let len = if i == 0 || i == 3 { 12.0 } else { 14.5 };
                    c.move_to(2.0, (i as f32 - 1.5) * 3.0); c.line_to(2.0 + a.cos() * len, (i as f32 - 1.5) * 3.0 + a.sin() * len * 0.8);
                }
                c.move_to(-2.0, -4.0); c.line_to(4.0, -11.0);
                c.stroke_style(if pass == 0 { out() } else { cc(skin) }); c.line_width(if pass == 0 { 4.2 + lw * 1.3 } else { 4.2 }); c.stroke();
            }
            c.begin_path(); c.ellipse(1.0, 0.0, 7.4, 6.8, 0.0, 0.0, TAU, false); fill_out(c, skin, lw * 0.8);
            c.fill_style(cc(skin)); c.begin_path(); c.ellipse(3.4, 0.0, 6.0, 5.6, 0.0, 0.0, TAU, false); c.fill();
        }
        _ => {
            if mode == "point" {
                c.begin_path(); c.move_to(3.0, -3.0); c.line_to(17.0, -3.0);
                c.stroke_style(out()); c.line_width(5.0 + lw * 1.6); c.stroke();
                c.stroke_style(cc(skin)); c.line_width(5.0); c.stroke();
            } else if mode == "thumb" {
                c.save(); c.rotate(-dy.atan2(dx)); c.begin_path(); c.ellipse(1.0, -9.0, 3.4, 6.0, 0.0, 0.0, TAU, false); fill_out(c, skin, lw * 0.7); c.restore();
            }
            c.begin_path(); c.round_rect(-6.4, -7.6, 15.0, 15.2, 5.6); fill_out(c, skin, lw * 0.85);
            if !lo() {
                c.fill_style(cc(shade(skin, -0.16))); c.begin_path(); c.round_rect(-5.6, 2.4, 13.4, 4.6, 2.3); c.fill();
                c.stroke_style(cc(dark)); c.line_width(lw * 0.38);
                c.begin_path();
                for i in 0..3 { let yy = -3.7 + i as f32 * 3.6; c.move_to(3.6, yy); c.line_to(7.6, yy + 0.2); }
                c.stroke();
                c.begin_path(); c.move_to(-2.0, 4.6); c.quad_to(3.0, 6.0, 4.4, 1.6); c.stroke(); // thumb across the fingers
            }
        }
    }
    c.restore();
}

type Hook<'a> = Option<&'a dyn Fn(&mut Ctx, f32, f32, f32, f32)>;

fn draw_arm(c: &mut Ctx, l: &Look, p: &[f32; 6], lw: f32, mode: &str, back: bool, hook: Hook) {
    let w = 15.0 * l.build.sqrt();
    let col = if back { shade(l.sleeve, -0.14) } else { l.sleeve };
    limb(c, p, w, col, lw);
    let (mut dx, mut dy) = (p[4] - p[2], p[5] - p[3]);
    let len = { let v = (dx * dx + dy * dy).sqrt(); if v == 0.0 { 1.0 } else { v } };
    dx /= len; dy /= len;
    if let Some(cuff) = l.cuff {
        c.begin_path(); c.arc(p[4] - dx * 2.0, p[5] - dy * 2.0, 6.3, 0.0, TAU);
        fill_out(c, if back { shade(cuff, -0.12) } else { cuff }, lw * 0.6);
    }
    if let Some(hk) = hook { hk(c, p[4] + dx * 3.0, p[5] + dy * 3.0, dx, dy); }
    draw_hand(c, l, p[4] + dx * 3.0, p[5] + dy * 3.0, dx, dy, lw, mode);
}

fn draw_leg(c: &mut Ctx, l: &Look, p: &[f32; 6], lw: f32, back: bool) {
    let w = 18.0 * l.build.sqrt();
    let col = if back { shade(l.pants, -0.14) } else { l.pants };
    limb(c, p, w, col, lw);
    let (mut sx, mut sy) = (p[4] - p[2], p[5] - p[3]);
    let len = { let v = (sx * sx + sy * sy).sqrt(); if v == 0.0 { 1.0 } else { v } };
    sx /= len; sy /= len;
    let flat = clamp01((p[5] + 15.5) / 5.0) * if p[5] < 6.0 { 1.0 } else { 0.0 };
    let (fx, fy) = { let (x, y) = (lerp(sy, 1.0, flat), lerp(-sx, 0.0, flat)); let n = (x * x + y * y).sqrt().max(0.01); (x / n, y / n) };
    let (cx, cy) = (p[4] + fx * 7.0 + sx * 3.0, p[5] + fy * 7.0 + sy * 3.0);
    let sc = if back { shade(l.shoes, -0.1) } else { l.shoes };
    let ang = fy.atan2(fx);
    c.save(); c.translate(cx, cy); c.rotate(ang);
    let shoe = |c: &mut Ctx| {
        c.begin_path();
        c.move_to(-14.0, 6.2); c.quad_to(-16.0, -1.0, -12.5, -6.0); c.quad_to(-7.0, -8.6, -1.0, -6.4);
        c.quad_to(4.0, -3.0, 9.0, -2.4); c.quad_to(16.2, -1.0, 16.4, 4.4); c.quad_to(16.2, 6.4, 14.0, 6.4);
        c.close_path();
    };
    shoe(c); fill_out(c, sc, lw);
    if !lo() {
        c.save(); shoe(c); c.clip();
        c.fill_style(cc(shade(sc, -0.45))); c.fill_rect(-18.0, 3.2, 36.0, 5.0); // sole
        c.fill_style(cc(shade(sc, 0.16))); c.begin_path(); c.ellipse(11.0, 0.6, 5.6, 3.4, 0.2, 0.0, TAU, false); c.fill(); // toe cap
        c.restore();
        c.begin_path(); c.ellipse(9.4, -0.6, 3.4, 1.1, 0.2, 0.0, TAU, false); c.fill_style(cc(shade(sc, 0.55))); c.fill();
        c.stroke_style(cc(shade(sc, 0.45))); c.line_width(1.2); c.line_cap("round");
        c.begin_path(); for i in 0..3 { let x = -2.0 + i as f32 * 2.7; c.move_to(x - 1.2, -5.0 + i as f32 * 1.2); c.line_to(x + 1.6, -2.6 + i as f32 * 0.9); } c.stroke();
    }
    c.restore();
}

/// Where the middle of the chest is: it slides round as the shoulders turn.
fn chest() -> f32 { 5.0 + TW.with(|v| v.get()).clamp(-1.4, 1.4) * 5.5 }

fn torso_path(c: &mut Ctx, sw: f32, ww: f32, hw: f32, hem: f32, t: f32) {
    c.begin_path();
    c.move_to(-sw + 1.0, -t + 8.0);
    c.quad_to(-sw - 1.0, -t - 3.0, -sw + 10.0, -t - 4.0);
    c.line_to(sw - 8.0, -t - 4.0);
    c.quad_to(sw + 3.0, -t - 3.0, sw + 2.0, -t + 8.0);
    c.quad_to(ww + 5.0, -t * 0.45, ww + 1.0, -2.0);
    let s = anim::sway().hem * hem.min(40.0) * 1.5; // the coat swings behind the body
    c.quad_to(hw + s * 0.3, hem * 0.5, hw + s + 1.0, hem - s.abs() * 0.12);
    c.quad_to(s, hem + 2.5, -hw + s - 1.0, hem - s.abs() * 0.22);
    c.quad_to(-hw + s * 0.3, hem * 0.5, -ww - 1.0, -2.0);
    c.quad_to(-ww - 4.0, -t * 0.45, -sw + 1.0, -t + 8.0);
    c.close_path();
}

fn draw_torso(c: &mut Ctx, l: &Look, lw: f32) {
    let (b, t, of, cx) = (l.build, T_LEN, l.outfit, chest());
    let long = of == "kurta" || of == "thobe";
    let (sw, ww) = (24.0 * b, 18.0 * b);
    let hem = if long { 50.0 } else if of == "sweat" { 10.0 } else { 14.0 };
    let hw = if long { ww + 9.0 } else { ww + 2.0 };
    let base = if long { l.shirt } else { l.jacket };
    torso_path(c, sw, ww, hw, hem, t);
    c.fill_style(cc(base)); c.fill();
    c.save(); c.clip();
    c.fill_style(cc(shade(base, -0.22)));
    c.fill_rect(-sw - 8.0, -t - 8.0, 14.0 * b, t + hem + 20.0);
    c.fill_style(cc(shade(base, 0.13)));
    c.fill_rect(sw - 10.0 * b, -t - 2.0, 5.0, t * 0.55);
    if of == "sweat" {
        c.fill_style(cc(shade(base, -0.12)));
        c.fill_rect(-hw - 2.0, hem - 7.0, hw * 2.0 + 4.0, 7.0);
    }
    if long && !lo() {
        c.stroke_style(cc(shade(base, -0.18))); c.line_width(1.5);
        c.begin_path(); c.move_to(cx - 6.0, 8.0); c.line_to(cx - 10.0, hem); c.move_to(cx + 10.0, 10.0); c.line_to(cx + 14.0, hem);
        c.stroke();
    }
    c.restore();
    torso_path(c, sw, ww, hw, hem, t);
    stroke_out(c, lw);
    if !lo() { // creases pulled across the cloth by the lean and twist of the body
        let k = TW.with(|v| v.get()).clamp(-1.0, 1.0);
        c.save(); torso_path(c, sw, ww, hw, hem, t); c.clip();
        c.stroke_style(cc(shade(base, -0.3))); c.line_width(1.6); c.line_cap("round");
        c.begin_path();
        c.move_to(-ww - 2.0, -16.0); c.quad_to(-ww * 0.4, -12.0 + k * 4.0, -2.0 + k * 8.0, -20.0 - k.abs() * 4.0);
        c.move_to(-ww - 2.0, -7.0); c.quad_to(-ww * 0.5, -4.0, -6.0 + k * 6.0, -9.0);
        c.move_to(ww + 4.0, -14.0); c.quad_to(ww * 0.6, -9.0, ww * 0.3 + k * 5.0, -13.0);
        c.move_to(-sw + 6.0, -t + 16.0); c.quad_to(-sw + 11.0, -t + 24.0, -sw + 9.0, -t + 32.0);
        c.stroke();
        c.stroke_style(cc(shade(base, 0.2))); c.line_width(1.2);
        c.begin_path(); c.move_to(-ww - 1.0, -13.4); c.quad_to(-ww * 0.4, -9.4 + k * 4.0, -4.0 + k * 8.0, -17.0); c.move_to(-sw + 6.0, -t - 2.6); c.line_to(sw - 9.0, -t - 2.6); c.stroke();
        c.restore();
    }
    match of {
        "suit" | "blazer" => suit_details(c, l, lw, sw, hem, t, b),
        "mao" => mao_details(c, l, lw, sw, hem, t),
        "sweat" => sweat_details(c, l, lw, t),
        "kurta" => kurta_details(c, l, lw, sw, ww, t, b),
        "thobe" => thobe_details(c, l, lw, sw, ww, hw, hem, t),
        _ => {}
    }
}

fn suit_details(c: &mut Ctx, l: &Look, lw: f32, sw: f32, hem: f32, t: f32, b: f32) {
    let cx = chest();
    let blazer = l.outfit == "blazer";
    let open = l.open;
    let vb = if blazer { -t + 24.0 } else { -t + 27.0 };
    c.begin_path();
    c.move_to(cx - 8.0, -t - 4.0); c.line_to(cx + 10.0, -t - 4.0);
    if open { c.line_to(cx + 7.0, hem); c.line_to(cx - 4.0, hem); } else { c.line_to(cx + 1.0, vb); }
    c.close_path();
    c.fill_style(cc(l.shirt)); c.fill();
    c.fill_style(cc(shade(l.shirt, -0.13)));
    c.begin_path(); c.move_to(cx - 6.0, -t - 4.0); c.line_to(cx + 8.0, -t - 4.0); c.line_to(cx + 1.0, -t + 4.0); c.close_path(); c.fill();
    if let Some(tie) = l.tie {
        let end = if open { hem - 2.0 } else { vb + 2.0 };
        c.begin_path();
        c.move_to(cx - 1.5, -t + 2.0); c.line_to(cx + 3.5, -t + 2.0); c.line_to(cx + 6.0, end - 5.0);
        c.line_to(cx + 1.5, end); c.line_to(cx - 3.0, end - 5.0); c.close_path();
        fill_out(c, tie, lw * 0.6);
        if !lo() {
            c.begin_path(); c.move_to(cx + 3.4, -t + 6.0); c.line_to(cx + 4.6, end - 7.0);
            c.stroke_style(cc(shade(tie, 0.28))); c.line_width(1.4); c.stroke();
        }
        c.begin_path();
        c.move_to(cx - 3.0, -t - 4.0); c.line_to(cx + 5.0, -t - 4.0); c.line_to(cx + 3.5, -t + 3.0); c.line_to(cx - 1.5, -t + 3.0);
        c.close_path();
        fill_out(c, shade(tie, -0.15), lw * 0.6);
    }
    let fly = anim::sway().tie;
    c.begin_path(); c.move_to(cx - 9.0, -t - 5.0); c.line_to(cx - 2.0, -t + 6.0); c.line_to(cx, -t - 3.0); c.close_path();
    fill_out(c, l.shirt, lw * 0.5);
    c.begin_path(); c.move_to(cx + 11.0, -t - 5.0); c.line_to(cx + 4.0, -t + 6.0); c.line_to(cx + 2.0, -t - 3.0); c.close_path();
    fill_out(c, l.shirt, lw * 0.5);
    let lap = shade(l.jacket, -0.1);
    let by = if open { -t + 30.0 } else { vb };
    let bxl = if open { cx - 3.0 } else { cx + 1.0 };
    let bxr = if open { cx + 6.0 } else { cx + 1.0 };
    c.begin_path(); c.move_to(cx - 8.0, -t - 4.0); c.line_to(cx - 14.0, -t + 8.0); c.line_to(cx - 9.0, -t + 11.0); c.line_to(bxl, by); c.close_path();
    fill_out(c, lap, lw * 0.55);
    c.begin_path(); c.move_to(cx + 10.0, -t - 4.0); c.line_to(cx + 16.0, -t + 8.0); c.line_to(cx + 12.0, -t + 11.0); c.line_to(bxr, by); c.close_path();
    fill_out(c, lap, lw * 0.55);
    if open {
        c.begin_path(); c.move_to(bxl, by); c.line_to(cx - 4.0, hem); c.move_to(bxr, by); c.line_to(cx + 7.0, hem);
        stroke_out(c, lw * 0.55);
    } else {
        c.begin_path(); c.move_to(cx + 1.0, vb); c.line_to(cx + 2.0, hem); stroke_out(c, lw * 0.45);
        dot(c, cx + 3.6, vb + 7.0, 1.9, shade(l.jacket, -0.5));
        if vb + 19.0 < hem - 3.0 { dot(c, cx + 3.8, vb + 19.0, 1.9, shade(l.jacket, -0.5)); }
    }
    if !l.trim.is_empty() {
        let n = l.trim.len();
        for i in 0..6 {
            let k = (i as f32 + 0.5) / 6.0;
            dot(c, lerp(cx - 8.0, bxl, k) - 2.5, lerp(-t - 4.0, by, k), 1.7, l.trim[i % n]);
            dot(c, lerp(cx + 10.0, bxr, k) + 2.5, lerp(-t - 4.0, by, k), 1.7, l.trim[(i + 1) % n]);
        }
    }
    if l.pearls {
        for i in 0..=6 {
            let k = i as f32 / 6.0;
            c.begin_path(); c.arc(lerp(cx - 7.0, cx + 9.0, k), -t - 2.0 + (k * PI).sin() * 9.0, 1.9, 0.0, TAU);
            fill_out(c, h("#fbf8f0"), 0.8);
        }
    }
    if let Some(pk) = l.pocket {
        let (px, py) = (-sw + 10.0 * b, -t + 20.0);
        c.begin_path(); c.move_to(px - 4.0, py); c.line_to(px - 2.0, py - 5.0); c.line_to(px + 1.0, py - 2.0); c.line_to(px + 3.0, py - 6.0); c.line_to(px + 5.0, py);
        c.close_path(); fill_out(c, pk, lw * 0.45);
        c.begin_path(); c.move_to(px - 6.0, py); c.line_to(px + 7.0, py); stroke_out(c, lw * 0.45);
    }
    if let Some(pin) = l.pin {
        c.begin_path(); c.arc(cx + 13.0, -t + 6.0, 2.3, 0.0, TAU); fill_out(c, pin, 1.0);
    }
    if let Some(tie) = l.tie { if fly.abs() > 0.3 { flying_tie(c, tie, cx + 1.0, -t + 3.0, fly, lw); } }
}
/// The tie out of the jacket and streaming behind: `a` = angle from hanging straight down (negative = backward).
fn flying_tie(c: &mut Ctx, col: Color, x: f32, y: f32, a: f32, lw: f32) {
    let k = ((a.abs() - 0.3) * 3.0).min(1.0); let len = 20.0 + 26.0 * k;
    let mut pts = [[0.0f32; 4]; 6];
    let (mut px, mut py) = (x, y);
    for (i, p) in pts.iter_mut().enumerate() {
        let u = i as f32 / 5.0;
        let ang = a * (0.45 + 0.75 * u) + (u * 4.0 - a * 9.0).sin() * 0.22 * u; // rolls like a ribbon as the angle changes
        let (dx, dy) = (ang.sin(), ang.cos()); let w = if i == 5 { 0.4 } else { 2.2 + 3.6 * u };
        *p = [px - dy * w, py + dx * w, px + dy * w, py - dx * w];
        px += dx * len / 5.0; py += dy * len / 5.0;
    }
    c.begin_path();
    c.move_to(pts[0][0], pts[0][1]); for p in &pts[1..] { c.line_to(p[0], p[1]); }
    for p in pts.iter().rev() { c.line_to(p[2], p[3]); }
    c.close_path(); c.line_join("round"); fill_out(c, col, lw * 0.7);
    if !lo() {
        c.stroke_style(cc(shade(col, 0.3))); c.line_width(1.3);
        c.begin_path(); c.move_to(pts[1][2] * 0.7 + pts[1][0] * 0.3, pts[1][3] * 0.7 + pts[1][1] * 0.3);
        for p in &pts[2..5] { c.line_to(p[2] * 0.7 + p[0] * 0.3, p[3] * 0.7 + p[1] * 0.3); } c.stroke();
    }
}
/// Hair lags behind the head: long styles swing from the crown, short ones bend at the tips.
fn hair_sway(c: &mut Ctx, l: &Look, back: bool) {
    let s = anim::sway();
    if s.hair.abs() + s.lift.abs() < 0.05 { return; }
    let long = matches!(l.hair_style, "bob" | "shemagh");
    let (y0, k) = if long { (-30.0, s.hair * if back { 0.019 } else { 0.007 }) } else { (-14.0, -s.hair * 0.016) };
    let sy = if long { 1.0 - s.lift * if back { 0.012 } else { 0.003 } } else { 1.0 + s.lift * 0.011 };
    c.translate(0.0, y0); c.transform(1.0, 0.0, k, sy, 0.0, 0.0); c.translate(0.0, -y0);
}

fn mao_details(c: &mut Ctx, l: &Look, lw: f32, sw: f32, hem: f32, t: f32) {
    let cx = chest();
    c.begin_path(); c.move_to(cx - 9.0, -t - 6.0); c.line_to(cx + 11.0, -t - 6.0); c.line_to(cx + 10.0, -t + 1.0); c.line_to(cx - 8.0, -t + 1.0); c.close_path();
    fill_out(c, shade(l.jacket, 0.1), lw * 0.6);
    c.begin_path(); c.move_to(cx + 1.0, -t + 1.0); c.line_to(cx + 2.0, hem); stroke_out(c, lw * 0.5);
    for i in 0..4 { dot(c, cx + 3.5, -t + 9.0 + i as f32 * 12.0, 1.9, shade(l.jacket, 0.45)); }
    c.stroke_style(cc(shade(l.jacket, 0.28))); c.line_width(1.4);
    c.stroke_rect(-sw + 9.0, -t + 14.0, 12.0, 10.0); c.stroke_rect(cx + 7.0, -t + 14.0, 10.0, 10.0);
    c.stroke_rect(-sw + 9.0, -t + 40.0, 13.0, 12.0); c.stroke_rect(cx + 7.0, -t + 40.0, 11.0, 12.0);
}

fn sweat_details(c: &mut Ctx, l: &Look, lw: f32, t: f32) {
    let cx = chest();
    c.line_cap("round");
    c.begin_path(); c.move_to(cx - 10.0, -t - 4.0); c.quad_to(cx + 1.0, -t + 7.0, cx + 12.0, -t - 4.0);
    c.stroke_style(out()); c.line_width(6.0 + lw); c.stroke();
    c.stroke_style(cc(shade(l.jacket, -0.14))); c.line_width(6.0); c.stroke();
    let (ex0, ey0) = (cx + 12.0, -t + 17.0);
    c.stroke_style(cs("#f2c230")); c.line_width(1.7); c.line_join("round");
    c.begin_path();
    c.move_to(ex0, ey0 - 5.0); c.line_to(ex0, ey0 + 5.0);
    c.move_to(ex0 - 4.0, ey0 - 4.0); c.line_to(ex0 - 4.0, ey0 + 2.0); c.line_to(ex0, ey0 + 5.0); c.line_to(ex0 + 4.0, ey0 + 2.0); c.line_to(ex0 + 4.0, ey0 - 4.0);
    c.stroke();
    if !lo() {
        c.stroke_style(cc(shade(l.jacket, -0.22))); c.line_width(1.3);
        c.begin_path(); c.move_to(-8.0, -t + 30.0); c.quad_to(0.0, -t + 34.0, 6.0, -t + 30.0); c.move_to(-4.0, -t + 44.0); c.quad_to(4.0, -t + 47.0, 10.0, -t + 43.0); c.stroke();
    }
}

fn kurta_details(c: &mut Ctx, l: &Look, lw: f32, sw: f32, ww: f32, t: f32, b: f32) {
    let (cx, vc) = (5.0, l.vest);
    let vest_path = |c: &mut Ctx| {
        c.begin_path();
        c.move_to(-sw + 6.0, -t + 12.0);
        c.quad_to(-sw + 4.0, -t - 3.0, -sw + 12.0, -t - 4.0);
        c.line_to(sw - 10.0, -t - 4.0);
        c.quad_to(sw - 2.0, -t - 3.0, sw - 3.0, -t + 12.0);
        c.line_to(ww + 2.0, 8.0);
        c.line_to(-ww - 2.0, 8.0);
        c.close_path();
    };
    vest_path(c);
    c.fill_style(cc(vc)); c.fill();
    c.save(); c.clip();
    c.fill_style(cc(shade(vc, -0.2))); c.fill_rect(-sw, -t - 6.0, 12.0 * b, t + 20.0);
    c.restore();
    vest_path(c); stroke_out(c, lw * 0.8);
    c.begin_path(); c.move_to(cx - 8.0, -t - 6.0); c.line_to(cx + 10.0, -t - 6.0); c.line_to(cx + 9.0, -t); c.line_to(cx - 7.0, -t); c.close_path();
    fill_out(c, vc, lw * 0.5);
    c.begin_path(); c.move_to(cx + 1.0, -t); c.line_to(cx + 1.0, 8.0); stroke_out(c, lw * 0.45);
    for i in 0..4 { dot(c, cx + 3.2, -t + 7.0 + i as f32 * 14.0, 1.7, h("#f1e2b8")); }
    if let Some(pk) = l.pocket {
        let (px, py) = (-sw + 12.0, -t + 20.0);
        c.begin_path(); c.move_to(px - 3.0, py); c.line_to(px, py - 4.0); c.line_to(px + 3.0, py); c.close_path(); fill_out(c, pk, 1.0);
        c.begin_path(); c.move_to(px - 6.0, py); c.line_to(px + 6.0, py); stroke_out(c, lw * 0.4);
    }
}

#[allow(clippy::too_many_arguments)]
fn thobe_details(c: &mut Ctx, l: &Look, lw: f32, sw: f32, ww: f32, hw: f32, hem: f32, t: f32) {
    let (cx, bc) = (5.0, l.bisht);
    c.begin_path(); c.move_to(cx - 8.0, -t - 4.0); c.quad_to(cx + 1.0, -t + 4.0, cx + 10.0, -t - 4.0); stroke_out(c, lw * 0.6);
    c.begin_path(); c.move_to(cx + 1.0, -t + 1.0); c.line_to(cx + 1.0, -t + 22.0); stroke_out(c, lw * 0.45);
    // back panel
    c.begin_path();
    c.move_to(-sw - 2.0, -t + 6.0);
    c.quad_to(-sw - 2.0, -t - 5.0, -sw + 9.0, -t - 6.0);
    c.line_to(cx - 7.0, -t - 6.0);
    c.quad_to(cx - 10.0, -t + 30.0, cx - 8.0, hem + 3.0);
    c.line_to(-hw - 4.0, hem + 3.0);
    c.quad_to(-ww - 6.0, -t * 0.4, -sw - 2.0, -t + 6.0);
    c.close_path();
    fill_out(c, shade(bc, -0.1), lw);
    // front panel
    c.begin_path();
    c.move_to(cx + 11.0, -t - 6.0);
    c.line_to(sw - 7.0, -t - 6.0);
    c.quad_to(sw + 4.0, -t - 4.0, sw + 3.0, -t + 8.0);
    c.quad_to(ww + 7.0, -t * 0.4, hw + 4.0, hem + 3.0);
    c.line_to(cx + 12.0, hem + 3.0);
    c.quad_to(cx + 14.0, -t + 30.0, cx + 11.0, -t - 6.0);
    c.close_path();
    fill_out(c, bc, lw);
    c.stroke_style(cc(l.trim_col)); c.line_width(3.0); c.line_cap("round");
    c.begin_path();
    c.move_to(cx - 7.0, -t - 5.0); c.quad_to(cx - 10.0, -t + 30.0, cx - 8.0, hem + 2.0);
    c.move_to(cx + 11.0, -t - 5.0); c.quad_to(cx + 14.0, -t + 30.0, cx + 12.0, hem + 2.0);
    c.stroke();
}

// ---------------- head
fn head_path(c: &mut Ctx, j: f32) {
    c.begin_path();
    c.move_to(-23.0, 2.0);
    c.bezier_to(-25.0, -20.0, -14.0, -30.0, 1.0, -30.0);
    c.bezier_to(16.0, -30.0, 25.0, -20.0, 25.0, -2.0);
    c.bezier_to(25.0 + j, 12.0 + j, 20.0 + j, 26.0, 9.0, 30.0);
    c.quad_to(2.0, 32.0, -6.0, 28.0);
    c.bezier_to(-16.0 - j, 22.0, -22.0, 14.0, -23.0, 2.0);
    c.close_path();
}
fn hair_fill(c: &mut Ctx, l: &Look, lw: f32) { c.fill_style(cc(l.hair)); c.fill(); c.stroke_style(out()); c.line_width(lw); c.stroke(); }
fn hair_stroke(c: &mut Ctx, col: Color, p: [f32; 6], w: f32) {
    if lo() { return; }
    c.line_cap("round");
    c.begin_path(); c.move_to(p[0], p[1]); c.quad_to(p[2], p[3], p[4], p[5]);
    c.stroke_style(cc(col)); c.line_width(w); c.stroke();
}
fn hair_shine(c: &mut Ctx, l: &Look, p: [f32; 6], w: f32) { hair_stroke(c, shade(l.hair, 0.32), p, w); }
fn hair_line(c: &mut Ctx, l: &Look, p: [f32; 6], w: f32) { hair_stroke(c, shade(l.hair, -0.32), p, w); }

/// red-and-white checked cloth (shemagh)
fn checked_cloth(c: &mut Ctx, lw: f32, build: &dyn Fn(&mut Ctx)) {
    build(c);
    c.fill_style(cs("#f7f4ef")); c.fill();
    if !lo() {
        c.save(); c.clip();
        c.stroke_style(cs("#c8202f")); c.line_width(1.7);
        c.begin_path();
        let mut i = -90.0;
        while i <= 90.0 {
            c.move_to(i - 70.0, -70.0); c.line_to(i + 70.0, 70.0);
            c.move_to(i + 70.0, -70.0); c.line_to(i - 70.0, 70.0);
            i += 7.0;
        }
        c.stroke();
        c.restore();
        build(c);
    }
    stroke_out(c, lw);
}

fn hair_back(c: &mut Ctx, l: &Look, lw: f32) {
    match l.hair_style {
        "bob" => {
            let s = if l.bob_short { 9.0 } else { 0.0 };
            c.begin_path();
            c.move_to(4.0, -34.0);
            c.bezier_to(-28.0, -38.0, -38.0, -6.0, -33.0, 22.0 - s);
            c.quad_to(-30.0, 38.0 - s, -14.0, 38.0 - s);
            c.quad_to(0.0, 38.0 - s, 8.0, 30.0 - s);
            c.close_path();
            c.fill_style(cc(shade(l.hair, -0.15))); c.fill(); stroke_out(c, lw);
        }
        "updo" => {
            c.begin_path(); c.ellipse(-26.0, -12.0, 11.0, 13.0, -0.3, 0.0, TAU, false);
            c.fill_style(cc(shade(l.hair, -0.12))); c.fill(); stroke_out(c, lw);
            hair_line(c, l, [-32.0, -16.0, -26.0, -22.0, -20.0, -14.0], 1.4);
        }
        "pulled" => {
            c.begin_path(); c.ellipse(-27.0, 2.0, 9.0, 10.0, 0.2, 0.0, TAU, false);
            c.fill_style(cc(shade(l.hair, -0.1))); c.fill(); stroke_out(c, lw);
            hair_shine(c, l, [-31.0, -2.0, -28.0, -6.0, -24.0, -3.0], 1.6);
        }
        "shemagh" => checked_cloth(c, lw, &|c: &mut Ctx| {
            c.begin_path();
            c.move_to(2.0, -40.0);
            c.bezier_to(-34.0, -40.0, -42.0, 4.0, -40.0, 56.0);
            c.line_to(-8.0, 58.0);
            c.quad_to(-20.0, 24.0, -14.0, 4.0);
            c.close_path();
        }),
        _ => {}
    }
}

fn hair_front(c: &mut Ctx, l: &Look, lw: f32) {
    let (v, hl) = (l.v, l.hl);
    match l.hair_style {
        "neat" | "tousled" | "buzz" => {
            let tous = l.hair_style == "tousled";
            let buzz = l.hair_style == "buzz";
            let vv = if buzz { -3.0 } else { v };
            c.begin_path();
            c.move_to(-22.0, 8.0);
            c.bezier_to(-29.0, -6.0, -28.0, -30.0, -6.0, -34.0 - vv);
            c.bezier_to(12.0, -37.0 - vv, 27.0, -31.0 - vv, 27.0, -17.0 - hl * 0.3);
            if tous {
                c.line_to(25.0, -11.0); c.line_to(21.0, -15.0); c.line_to(17.0, -10.0); c.line_to(13.0, -15.0);
                c.line_to(8.0, -12.0); c.line_to(4.0, -17.0); c.line_to(-3.0, -15.0);
            } else {
                c.quad_to(25.0, -12.0 - hl, 19.0, -13.0 - hl);
                c.quad_to(8.0, -20.0 - hl, -3.0, -15.0 - hl);
            }
            c.quad_to(-9.0, -11.0, -10.0, 0.0);
            c.line_to(-13.0, 8.0);
            c.close_path();
            hair_fill(c, l, lw);
            if !buzz { hair_line(c, l, [0.0, -34.0 - vv, 6.0, -28.0 - vv, 11.0, -21.0 - hl], 1.4); }
            hair_shine(c, l, [-17.0, -24.0, -6.0, -33.0 - vv, 10.0, -32.0 - vv], if buzz { 1.6 } else { 2.6 });
            if tous { hair_line(c, l, [6.0, -26.0, 12.0, -22.0, 16.0, -14.0], 1.2); }
        }
        "wavy" => {
            c.begin_path();
            c.move_to(-22.0, 8.0);
            c.bezier_to(-29.0, -6.0, -29.0, -26.0, -14.0, -31.0);
            c.quad_to(-10.0, -37.0, -3.0, -34.0);
            c.quad_to(3.0, -39.0, 10.0, -35.0);
            c.quad_to(17.0, -37.0, 21.0, -31.0);
            c.quad_to(28.0, -28.0, 26.0, -18.0);
            c.quad_to(24.0, -13.0, 19.0, -14.0);
            c.quad_to(9.0, -20.0, -2.0, -15.0);
            c.quad_to(-9.0, -11.0, -10.0, 0.0);
            c.line_to(-13.0, 8.0);
            c.close_path();
            hair_fill(c, l, lw);
            hair_line(c, l, [-6.0, -30.0, 2.0, -27.0, 8.0, -22.0], 1.3);
            hair_line(c, l, [8.0, -31.0, 15.0, -27.0, 19.0, -20.0], 1.3);
            hair_shine(c, l, [-18.0, -24.0, -10.0, -32.0, -2.0, -32.0], 2.4);
        }
        "swoop" => {
            c.begin_path();
            c.move_to(-23.0, 10.0);
            c.bezier_to(-35.0, -8.0, -31.0, -38.0, -6.0, -41.0);
            c.bezier_to(14.0, -44.0, 33.0, -37.0, 34.0, -24.0);
            c.quad_to(36.0, -13.0, 27.0, -11.0);
            c.quad_to(21.0, -19.0, 9.0, -17.0);
            c.quad_to(-2.0, -16.0, -7.0, -10.0);
            c.quad_to(-11.0, -3.0, -10.0, 4.0);
            c.line_to(-13.0, 10.0);
            c.close_path();
            hair_fill(c, l, lw);
            hair_line(c, l, [-24.0, -18.0, -8.0, -34.0, 20.0, -33.0], 1.5);
            hair_line(c, l, [-20.0, -6.0, -4.0, -24.0, 26.0, -22.0], 1.3);
            hair_shine(c, l, [-18.0, -30.0, 2.0, -40.0, 24.0, -35.0], 3.0);
            hair_shine(c, l, [6.0, -26.0, 22.0, -30.0, 31.0, -20.0], 1.8);
        }
        "flattop" => {
            c.begin_path();
            c.move_to(-20.0, -16.0);
            c.line_to(-22.0, -36.0);
            c.quad_to(0.0, -42.0, 22.0, -38.0);
            c.quad_to(31.0, -34.0, 28.0, -23.0);
            c.quad_to(24.0, -16.0, 16.0, -18.0);
            c.quad_to(6.0, -21.0, -4.0, -19.0);
            c.close_path();
            hair_fill(c, l, lw);
            hair_shine(c, l, [-16.0, -33.0, 2.0, -39.0, 20.0, -35.0], 2.6);
            hair_line(c, l, [-14.0, -24.0, 4.0, -30.0, 22.0, -27.0], 1.2);
        }
        "receding" => {
            c.begin_path();
            c.move_to(-22.0, 8.0);
            c.bezier_to(-29.0, -6.0, -28.0, -24.0, -16.0, -29.0);
            c.quad_to(-10.0, -24.0, -9.0, -13.0);
            c.quad_to(-10.0, -3.0, -10.0, 2.0);
            c.line_to(-13.0, 8.0);
            c.close_path();
            hair_fill(c, l, lw);
            if !lo() {
                c.save(); c.mul_alpha(0.7);
                c.stroke_style(cc(l.hair)); c.line_width(1.6); c.line_cap("round");
                c.begin_path();
                c.move_to(-14.0, -29.0); c.quad_to(-2.0, -33.0, 12.0, -28.0);
                c.move_to(-12.0, -26.0); c.quad_to(0.0, -30.0, 14.0, -24.0);
                c.stroke();
                c.restore();
            }
        }
        "balding" => {
            c.begin_path();
            c.move_to(-22.0, 8.0);
            c.bezier_to(-28.0, -4.0, -27.0, -18.0, -20.0, -24.0);
            c.quad_to(-13.0, -17.0, -11.0, -7.0);
            c.line_to(-10.0, 2.0);
            c.line_to(-13.0, 8.0);
            c.close_path();
            hair_fill(c, l, lw);
            if !lo() {
                c.save(); c.mul_alpha(0.45);
                c.stroke_style(cc(l.hair)); c.line_width(1.3); c.line_cap("round");
                c.begin_path(); c.move_to(-16.0, -27.0); c.quad_to(-4.0, -31.0, 8.0, -28.0); c.stroke();
                c.restore();
            }
        }
        "bob" => {
            let s = if l.bob_short { 1.0 } else { 0.0 };
            c.begin_path();
            c.move_to(-21.0, 14.0 - s * 4.0);
            c.bezier_to(-31.0, -10.0, -24.0, -35.0, 0.0, -36.0);
            c.bezier_to(19.0, -37.0, 30.0, -26.0, 29.0, -8.0);
            c.quad_to(30.0, 8.0 - s * 6.0, 27.0, 22.0 - s * 10.0);
            c.quad_to(22.0, 6.0, 21.0, -6.0);
            if s > 0.0 { c.quad_to(14.0, -10.0, 8.0, -9.0); c.quad_to(-2.0, -16.0, -8.0, -12.0); }
            else { c.quad_to(12.0, -11.0, 4.0, -20.0); c.quad_to(-6.0, -14.0, -10.0, -4.0); }
            c.quad_to(-13.0, 4.0, -13.0, 14.0 - s * 4.0);
            c.close_path();
            hair_fill(c, l, lw);
            hair_shine(c, l, [-16.0, -26.0, 0.0, -35.0, 18.0, -31.0], 3.0);
            hair_line(c, l, [6.0, -30.0, 14.0, -22.0, 20.0, -8.0], 1.3);
        }
        "updo" => {
            c.begin_path();
            c.move_to(-21.0, 6.0);
            c.bezier_to(-34.0, -6.0, -32.0, -37.0, -6.0, -42.0);
            c.bezier_to(16.0, -46.0, 33.0, -34.0, 28.0, -19.0);
            c.quad_to(25.0, -12.0, 18.0, -15.0);
            c.quad_to(8.0, -23.0, -2.0, -18.0);
            c.quad_to(-9.0, -12.0, -10.0, 0.0);
            c.line_to(-13.0, 6.0);
            c.close_path();
            hair_fill(c, l, lw);
            hair_line(c, l, [20.0, -18.0, 4.0, -34.0, -20.0, -28.0], 1.3);
            hair_line(c, l, [16.0, -22.0, -2.0, -30.0, -24.0, -16.0], 1.3);
            hair_shine(c, l, [-14.0, -34.0, 4.0, -43.0, 22.0, -38.0], 3.0);
        }
        "pulled" => {
            c.begin_path();
            c.move_to(-21.0, 6.0);
            c.bezier_to(-28.0, -12.0, -21.0, -33.0, 0.0, -33.0);
            c.bezier_to(16.0, -33.0, 26.0, -25.0, 25.5, -14.0);
            c.quad_to(13.0, -21.0, 1.0, -17.0);
            c.quad_to(-8.0, -12.0, -10.0, 0.0);
            c.line_to(-13.0, 6.0);
            c.close_path();
            hair_fill(c, l, lw);
            hair_line(c, l, [20.0, -20.0, 0.0, -28.0, -20.0, -16.0], 1.2);
            hair_shine(c, l, [-12.0, -28.0, 4.0, -33.0, 18.0, -28.0], 2.4);
        }
        _ => {}
    }
}

fn shemagh_front(c: &mut Ctx, lw: f32) {
    checked_cloth(c, lw, &|c: &mut Ctx| {
        c.begin_path();
        c.move_to(-15.0, 34.0);
        c.bezier_to(-29.0, 6.0, -31.0, -40.0, 2.0, -41.0);
        c.bezier_to(29.0, -42.0, 35.0, -18.0, 31.0, 2.0);
        c.quad_to(33.0, 26.0, 31.0, 50.0);
        c.line_to(23.0, 52.0);
        c.quad_to(25.0, 18.0, 23.0, -4.0);
        c.quad_to(20.0, -14.0, 6.0, -15.0);
        c.quad_to(-8.0, -15.0, -12.0, -6.0);
        c.quad_to(-15.0, 12.0, -10.0, 34.0);
        c.close_path();
    });
    for i in 0..2 {
        c.begin_path(); c.ellipse(4.0, -24.0 + i as f32 * 5.0, 27.0, 7.0, -0.04, 0.0, TAU, false);
        c.stroke_style(out()); c.line_width(5.5); c.stroke();
        c.stroke_style(cs("#2b2b2e")); c.line_width(3.0); c.stroke();
    }
}

fn draw_ear(c: &mut Ctx, l: &Look, lw: f32) {
    c.begin_path(); c.ellipse(-14.5, 3.0, 5.5, 8.0, -0.12, 0.0, TAU, false);
    fill_out(c, l.skin, lw * 0.8);
    c.begin_path(); c.arc(-14.0, 3.0, 3.0, -1.9, 1.9);
    c.stroke_style(cc(shade(l.skin, -0.3))); c.line_width(lw * 0.45); c.stroke();
    if l.earring { c.begin_path(); c.arc(-14.5, 12.5, 2.2, 0.0, TAU); fill_out(c, h("#fbf8f0"), 0.8); }
}

fn draw_beard(c: &mut Ctx, l: &Look, lw: f32) {
    let kind = l.beard.unwrap_or("");
    let f = if kind == "full" { 5.0 } else if kind == "short" { 1.0 } else { 0.0 };
    c.begin_path();
    c.move_to(-11.0, -3.0);
    c.line_to(-12.5, 8.0);
    c.bezier_to(-12.0, 25.0 + f, -1.0, 32.0 + f, 9.0, 32.5 + f);
    c.bezier_to(21.0, 32.0 + f, 27.0, 18.0, 26.0, 1.0);
    c.quad_to(21.0, 11.0, 14.0, 10.5);
    c.quad_to(8.0, 9.0, 1.0, 10.0);
    c.quad_to(-6.0, 8.0, -11.0, -3.0);
    c.close_path();
    if kind == "stubble" {
        c.save(); c.mul_alpha(0.3); c.fill_style(cc(l.beard_col)); c.fill(); c.restore();
        return;
    }
    c.fill_style(cc(l.beard_col)); c.fill();
    c.stroke_style(out()); c.line_width(lw * 0.8); c.stroke();
    hair_stroke(c, shade(l.beard_col, 0.25), [0.0, 26.0 + f, 10.0, 31.0 + f, 20.0, 22.0], 1.5);
}

fn draw_stache(c: &mut Ctx, l: &Look, lw: f32) {
    let big = if l.big_stache { 2.5 } else { 0.0 };
    c.begin_path();
    c.move_to(1.0 - big * 0.4, 14.5);
    c.quad_to(8.0, 8.0 - big, 17.0 + big * 0.4, 13.0);
    c.quad_to(18.0 + big * 0.4, 16.0 + big * 0.4, 15.0, 16.0);
    c.quad_to(8.0, 13.0 + big * 0.3, 3.0, 16.5 + big * 0.3);
    c.close_path();
    if l.beard == Some("stubble") {
        c.save(); c.mul_alpha(0.35); c.fill_style(cc(l.beard_col)); c.fill(); c.restore();
        return;
    }
    c.fill_style(cc(l.beard_col)); c.fill();
    c.stroke_style(out()); c.line_width(lw * 0.55); c.stroke();
}

fn draw_glasses(c: &mut Ctx, l: &Look) {
    let thin = l.glasses == Some("thin");
    c.stroke_style(cc(l.glass_col)); c.line_width(if thin { 1.5 } else { 2.6 }); c.line_join("round"); c.line_cap("round");
    rrect(c, -9.5, -9.0, 15.0, 12.0, 3.5); c.stroke();
    rrect(c, 9.5, -9.0, 12.0, 12.0, 3.5); c.stroke();
    c.begin_path(); c.move_to(5.5, -5.0); c.quad_to(7.5, -7.0, 9.5, -5.0); c.move_to(-9.5, -5.0); c.line_to(-15.0, -3.0); c.stroke();
    if !lo() {
        c.stroke_style("rgba(255,255,255,0.55)"); c.line_width(1.2);
        c.begin_path(); c.move_to(-6.0, 0.0); c.line_to(-2.0, -6.0); c.move_to(12.0, 0.0); c.line_to(15.5, -6.0); c.stroke();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_eye(c: &mut Ctx, x: f32, y: f32, far: bool, kind: &str, l: &Look, lw: f32, time: f32) {
    let k = if far { 0.84 } else { 1.0 };
    let ink = out();
    c.line_cap("round"); c.line_join("round");
    c.stroke_style(ink);
    match kind {
        "closed" => {
            c.begin_path(); c.move_to(x - 5.0 * k, y); c.quad_to(x, y + 3.5, x + 5.0 * k, y);
            c.line_width(lw * 0.7); c.stroke();
        }
        "happy" => {
            c.begin_path(); c.move_to(x - 5.0 * k, y + 2.0); c.quad_to(x, y - 5.0, x + 5.0 * k, y + 2.0);
            c.line_width(lw * 0.75); c.stroke();
        }
        "squeeze" => {
            let d = if far { -1.0 } else { 1.0 };
            c.begin_path(); c.move_to(x - 4.0 * d, y - 4.0); c.line_to(x + 4.0 * d, y); c.line_to(x - 4.0 * d, y + 4.0);
            c.line_width(lw * 0.75); c.stroke();
        }
        "x" => {
            c.begin_path();
            c.move_to(x - 4.0 * k, y - 4.0); c.line_to(x + 4.0 * k, y + 4.0);
            c.move_to(x + 4.0 * k, y - 4.0); c.line_to(x - 4.0 * k, y + 4.0);
            c.line_width(lw * 0.75); c.stroke();
        }
        "spiral" => {
            c.begin_path(); c.ellipse(x, y, 5.4 * k, 6.0, 0.0, 0.0, TAU, false);
            c.fill_style(cs("#ffffff")); c.fill(); c.line_width(lw * 0.5); c.stroke();
            let rot = time * 8.0 * if far { -1.0 } else { 1.0 };
            c.begin_path();
            for i in 0..=22 {
                let a = (i as f32 / 22.0) * PI * 4.0 + rot;
                let r = (0.3 + i as f32 * 0.21) * k;
                let (px, py) = (x + a.cos() * r, y + a.sin() * r * 1.1);
                if i > 0 { c.line_to(px, py); } else { c.move_to(px, py); }
            }
            c.line_width(1.3); c.stroke();
        }
        _ => {
            let wide = kind == "wide";
            let rx = 5.0 * k * if wide { 1.15 } else { 1.0 };
            let ry = 6.0 * if wide { 1.2 } else { 1.0 };
            c.begin_path(); c.ellipse(x, y, rx, ry, 0.0, 0.0, TAU, false);
            c.fill_style(cs("#ffffff")); c.fill();
            c.line_width(lw * 0.5); c.stroke();
            let ir = (if wide { 2.2 } else { 3.0 }) * k;
            let iy = if kind == "half" { y + 1.6 } else { y + 0.6 };
            c.begin_path(); c.arc(x + 1.4, iy, ir, 0.0, TAU); c.fill_style(cc(l.eye)); c.fill();
            c.begin_path(); c.arc(x + 1.6, iy + 0.2, ir * 0.5, 0.0, TAU); c.fill_style(cs("#0b0b0f")); c.fill();
            c.begin_path(); c.arc(x + 0.5, iy - 1.4, 0.95, 0.0, TAU); c.fill_style("#ffffff"); c.fill();
            if kind == "half" {
                c.begin_path(); c.ellipse(x, y, rx + 0.6, ry + 0.6, 0.0, PI, TAU, false); c.close_path();
                c.fill_style(cc(shade(l.skin, -0.08))); c.fill();
                c.begin_path(); c.move_to(x - rx - 0.5, y); c.line_to(x + rx + 0.5, y);
                c.stroke_style(ink); c.line_width(lw * 0.8); c.stroke();
            } else {
                c.begin_path(); c.ellipse(x, y, rx, ry, 0.0, PI * 1.1, PI * 1.9, false);
                c.stroke_style(ink); c.line_width(lw * 0.9); c.stroke();
            }
            if l.female {
                let ox = if far { x + rx * 0.7 } else { x - rx * 0.7 };
                let sgn = if far { 1.0 } else { -1.0 };
                c.begin_path(); c.move_to(ox, y - ry * 0.6); c.line_to(ox + sgn * 3.0, y - ry - 0.5);
                c.stroke_style(ink); c.line_width(1.3); c.stroke();
            }
        }
    }
}

fn draw_brows(c: &mut Ctx, l: &Look, kind: &str) {
    let (a, b): ([f32; 4], [f32; 4]) = match kind {
        "angry" => ([-8.0, -14.0, 4.0, -9.0], [11.0, -9.0, 21.0, -13.0]),
        "worried" => ([-8.0, -9.0, 3.0, -14.0], [11.0, -14.0, 20.0, -9.5]),
        "raised" => ([-8.0, -15.0, 3.0, -16.5], [11.0, -16.5, 20.0, -15.0]),
        _ => ([-8.0, -11.0, 3.0, -12.5], [11.0, -12.5, 20.0, -11.0]),
    };
    c.stroke_style(cc(l.brow)); c.line_width(l.brow_w); c.line_cap("round");
    c.begin_path();
    c.move_to(a[0], a[1]); c.quad_to((a[0] + a[2]) / 2.0, a[1].min(a[3]) - 1.5, a[2], a[3]);
    c.move_to(b[0], b[1]); c.quad_to((b[0] + b[2]) / 2.0, b[1].min(b[3]) - 1.5, b[2], b[3]);
    c.stroke();
}

fn draw_mouth(c: &mut Ctx, l: &Look, kind: &str, lw: f32, time: f32) {
    let (mx, my) = (8.0, 18.0);
    let ink = out();
    let lip = l.lips.map(cc);
    let line_w = lw * if lip.is_some() { 0.95 } else { 0.7 };
    c.line_cap("round"); c.line_join("round");
    match kind {
        "smile" => {
            c.begin_path(); c.move_to(mx - 6.0, my - 2.0); c.quad_to(mx + 1.0, my + 5.0, mx + 8.0, my - 3.0);
            c.stroke_style(lip.unwrap_or(ink)); c.line_width(line_w); c.stroke();
        }
        "grin" => {
            let path = |c: &mut Ctx| {
                c.begin_path(); c.move_to(mx - 7.0, my - 3.0); c.quad_to(mx + 1.0, my - 1.0, mx + 9.0, my - 4.0);
                c.quad_to(mx + 3.0, my + 10.0, mx - 7.0, my - 3.0); c.close_path();
            };
            path(c); c.fill_style(cs("#5b1a22")); c.fill();
            c.save(); c.clip();
            c.fill_style(cs("#ffffff")); c.fill_rect(mx - 8.0, my - 6.0, 18.0, 4.6);
            c.fill_style(cs("#e0707a")); c.begin_path(); c.ellipse(mx + 2.0, my + 6.0, 5.0, 3.0, 0.0, 0.0, TAU, false); c.fill();
            c.restore();
            path(c); c.stroke_style(lip.unwrap_or(ink)); c.line_width(lw * 0.6); c.stroke();
        }
        "pout" => {
            c.begin_path(); c.ellipse(mx + 1.0, my, 4.4, 3.4, 0.0, 0.0, TAU, false);
            c.fill_style(cc(shade(l.skin, -0.22))); c.fill();
            c.stroke_style(ink); c.line_width(lw * 0.55); c.stroke();
            c.begin_path(); c.move_to(mx - 2.0, my + 0.5); c.line_to(mx + 4.0, my + 0.5); c.stroke();
        }
        "smirk" => {
            c.begin_path(); c.move_to(mx - 5.0, my); c.quad_to(mx + 3.0, my + 2.0, mx + 9.0, my - 4.0);
            c.stroke_style(lip.unwrap_or(ink)); c.line_width(line_w); c.stroke();
        }
        "o" => {
            c.begin_path(); c.ellipse(mx + 1.0, my + 1.0, 3.8, 4.8, 0.0, 0.0, TAU, false);
            c.fill_style(cs("#4a1219")); c.fill(); c.stroke_style(ink); c.line_width(lw * 0.55); c.stroke();
        }
        "open" => {
            c.begin_path(); c.ellipse(mx + 1.0, my + 2.0, 6.0, 4.2, 0.1, 0.0, TAU, false);
            c.fill_style(cs("#4a1219")); c.fill();
            c.begin_path(); c.ellipse(mx + 3.0, my + 4.2, 3.0, 1.8, 0.0, 0.0, TAU, false);
            c.fill_style(cs("#e0707a")); c.fill();
            c.begin_path(); c.ellipse(mx + 1.0, my + 2.0, 6.0, 4.2, 0.1, 0.0, TAU, false);
            c.stroke_style(ink); c.line_width(lw * 0.55); c.stroke();
        }
        "yell" => {
            let path = |c: &mut Ctx| {
                c.begin_path(); c.move_to(mx - 6.0, my - 3.0); c.quad_to(mx + 2.0, my - 5.0, mx + 10.0, my - 3.0);
                c.quad_to(mx + 9.0, my + 9.0, mx + 2.0, my + 9.0); c.quad_to(mx - 6.0, my + 8.0, mx - 6.0, my - 3.0);
                c.close_path();
            };
            path(c); c.fill_style(cs("#4a1219")); c.fill();
            c.save(); c.clip();
            c.fill_style(cs("#ffffff")); c.fill_rect(mx - 7.0, my - 6.0, 18.0, 4.2);
            c.fill_style(cs("#e0707a")); c.begin_path(); c.ellipse(mx + 2.0, my + 8.0, 5.0, 3.0, 0.0, 0.0, TAU, false); c.fill();
            c.restore();
            path(c); c.stroke_style(ink); c.line_width(lw * 0.6); c.stroke();
        }
        "grit" => {
            rrect(c, mx - 6.0, my - 4.0, 15.0, 7.5, 2.5);
            c.fill_style(cs("#ffffff")); c.fill(); c.stroke_style(ink); c.line_width(lw * 0.55); c.stroke();
            c.begin_path();
            c.move_to(mx - 5.0, my - 0.3); c.line_to(mx + 8.0, my - 0.3);
            c.move_to(mx - 1.0, my - 4.0); c.line_to(mx - 1.0, my + 3.5);
            c.move_to(mx + 4.0, my - 4.0); c.line_to(mx + 4.0, my + 3.5);
            c.line_width(lw * 0.3); c.stroke();
        }
        "wavy" => {
            c.begin_path();
            let w = (time * 6.0).cos();
            for i in 0..=6 {
                let px = mx - 6.0 + i as f32 * 2.6;
                let py = my + (if i % 2 == 1 { -1.6 } else { 1.6 }) * w;
                if i > 0 { c.line_to(px, py); } else { c.move_to(px, py); }
            }
            c.stroke_style(ink); c.line_width(lw * 0.6); c.stroke();
        }
        "snore" => {
            let k = 0.75 + 0.25 * (time * 1.6).sin();
            c.begin_path(); c.ellipse(mx + 1.0, my + 1.0, 2.6 * k, 3.4 * k, 0.0, 0.0, TAU, false);
            c.fill_style(cs("#4a1219")); c.fill(); c.stroke_style(ink); c.line_width(lw * 0.5); c.stroke();
            c.begin_path(); c.move_to(mx + 3.0, my + 3.0); c.quad_to(mx + 5.0, my + 8.0, mx + 4.0, my + 10.0 + 2.0 * k);
            c.stroke_style("rgba(190,230,255,0.85)"); c.line_width(1.6); c.stroke();
        }
        "puff" => {
            c.begin_path(); c.ellipse(21.0, 10.0, 6.5, 7.0, 0.0, 0.0, TAU, false);
            c.fill_style(cc(l.skin)); c.fill();
            c.begin_path(); c.ellipse(21.0, 10.0, 6.5, 7.0, 0.0, -1.3, 1.3, false);
            c.stroke_style(ink); c.line_width(lw * 0.6); c.stroke();
            c.begin_path(); c.ellipse(mx + 3.0, my, 2.4, 2.0, 0.0, 0.0, TAU, false);
            c.fill_style(cs("#4a1219")); c.fill();
        }
        _ => {
            c.begin_path(); c.move_to(mx - 5.0, my); c.quad_to(mx + 2.0, my + 1.0, mx + 8.0, my - 0.5);
            c.stroke_style(lip.unwrap_or(ink)); c.line_width(line_w); c.stroke();
        }
    }
}

fn draw_face(c: &mut Ctx, l: &Look, e: &Ex, time: f32, lw: f32) {
    draw_eye(c, -2.0, -3.0, false, e.eyes, l, lw, time);
    draw_eye(c, 15.0, -3.0, true, e.eyes, l, lw, time);
    draw_brows(c, l, e.brows);
    c.line_cap("round"); c.line_join("round");
    c.begin_path(); c.move_to(9.5, -1.0); c.quad_to(16.0, 6.0, 13.5, 9.5); c.quad_to(11.0, 11.0, 8.0, 9.5);
    c.stroke_style(cc(shade(l.skin, -0.42))); c.line_width(lw * 0.55); c.stroke();
    draw_mouth(c, l, e.mouth, lw, time);
}

/// head is drawn in head space: centre (0,0), face looks toward +x (3/4 view)
fn draw_head(c: &mut Ctx, l: &Look, e: &Ex, time: f32, lw: f32) {
    let st = l.hair_style;
    head_path(c, l.jaw);
    c.fill_style(cc(l.skin)); c.fill();
    c.save(); c.clip();
    c.fill_style(cc(shade(l.skin, -0.17)));
    c.begin_path(); c.ellipse(-25.0, 6.0, 12.0, 36.0, 0.0, 0.0, TAU, false); c.fill();
    c.begin_path(); c.ellipse(8.0, 36.0, 24.0, 8.0, 0.0, 0.0, TAU, false); c.fill();
    c.fill_style(cc(shade(l.skin, 0.14)));
    c.begin_path(); c.ellipse(13.0, -17.0, 9.0, 5.0, -0.25, 0.0, TAU, false); c.fill();
    if st == "receding" || st == "balding" {
        c.begin_path(); c.ellipse(2.0, -24.0, 11.0, 4.5, -0.1, 0.0, TAU, false); c.fill();
    }
    if st == "flattop" {
        c.begin_path(); c.move_to(-26.0, 6.0); c.bezier_to(-28.0, -10.0, -22.0, -18.0, -16.0, -21.0);
        c.line_to(-5.0, -21.0); c.quad_to(-10.0, -8.0, -9.0, 6.0); c.close_path();
        c.fill_style(cc(l.shaved)); c.fill();
    }
    if l.beard == Some("stubble") { draw_beard(c, l, lw); }
    c.restore();
    head_path(c, l.jaw); stroke_out(c, lw);
    if l.beard.is_some() && l.beard != Some("stubble") { draw_beard(c, l, lw); }
    if l.stache { draw_stache(c, l, lw); }
    if e.blush || l.female {
        c.save(); c.mul_alpha(0.22); c.fill_style(cs("#e0606a"));
        c.begin_path(); c.ellipse(-5.0, 9.0, 5.0, 3.0, 0.0, 0.0, TAU, false); c.fill();
        c.begin_path(); c.ellipse(20.0, 9.0, 3.5, 3.0, 0.0, 0.0, TAU, false); c.fill();
        c.restore();
    }
    c.save(); hair_sway(c, l, false); hair_front(c, l, lw); c.restore();
    if st != "bob" && st != "shemagh" { draw_ear(c, l, lw); }
    draw_face(c, l, e, time, lw);
    if l.glasses.is_some() { draw_glasses(c, l); }
    if st == "shemagh" { shemagh_front(c, lw); }
}

// ---------------- props / items / fx
fn draw_item_at(c: &mut Ctx, id: &str, x: f32, y: f32, s: f32, time: f32) {
    c.save();
    crate::stash::draw_item(c, id, x, y, s, time);
    c.restore();
}

fn draw_held_item(c: &mut Ctx, id: &str, x: f32, y: f32, hold: bool, time: f32) {
    let big = id == "bong" || id == "bubbler";
    let s = if big { 44.0 } else if id == "pipe" { 30.0 } else { 26.0 };
    if hold { draw_item_at(c, id, x + 4.0, y - if big { 16.0 } else { 9.0 }, s, time); }
    else { draw_item_at(c, id, x + 6.0, y + if big { 15.0 } else { 0.0 }, s, time); }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_prop(c: &mut Ctx, kind: &str, x: f32, y: f32, dx: f32, dy: f32, lw: f32) {
    c.save();
    c.line_join("round"); c.line_cap("round");
    match kind {
        "doc" => {
            c.translate(x + 2.0, y - 22.0); c.rotate(-0.12);
            rrect(c, -12.0, -17.0, 24.0, 32.0, 2.0); fill_out(c, h("#fbfaf3"), lw * 0.7);
            c.stroke_style(cs("#9aa0a8")); c.line_width(1.3); c.begin_path();
            for i in 0..4 { let yy = -11.0 + i as f32 * 6.0; c.move_to(-8.0, yy); c.line_to(if i == 3 { 2.0 } else { 8.0 }, yy); }
            c.stroke();
            c.stroke_style(cs("#1b2a6b")); c.line_width(1.6); c.begin_path();
            c.move_to(-8.0, 10.0); c.line_to(-5.0, 6.0); c.line_to(-3.0, 11.0); c.line_to(0.0, 6.0); c.line_to(2.0, 11.0); c.line_to(5.0, 6.0); c.line_to(8.0, 10.0);
            c.stroke();
        }
        "bus" => {
            c.translate(x + 2.0, y - 17.0);
            rrect(c, -19.0, -9.0, 38.0, 17.0, 4.0); fill_out(c, h("#1f6feb"), lw * 0.7);
            c.fill_style(cs("#dfefff"));
            for i in 0..4 { c.fill_rect(-15.0 + i as f32 * 8.0, -6.0, 6.0, 6.0); }
            c.fill_style(cs("#f5c400")); c.fill_rect(-18.0, 2.0, 36.0, 2.5);
            c.begin_path(); c.arc(-11.0, 9.0, 4.0, 0.0, TAU); fill_out(c, h("#222222"), lw * 0.5);
            c.begin_path(); c.arc(11.0, 9.0, 4.0, 0.0, TAU); fill_out(c, h("#222222"), lw * 0.5);
        }
        "gavel" => {
            c.begin_path(); c.move_to(x, y + 4.0); c.line_to(x + 6.0, y - 28.0);
            c.stroke_style(out()); c.line_width(5.0 + lw); c.stroke();
            c.stroke_style(cs("#8a5a2b")); c.line_width(5.0); c.stroke();
            c.translate(x + 6.0, y - 31.0); c.rotate(0.18);
            rrect(c, -12.0, -6.0, 24.0, 12.0, 3.0); fill_out(c, h("#6b4220"), lw * 0.7);
            c.fill_style(cs("#d4a73c")); c.fill_rect(-8.0, -6.0, 3.0, 12.0); c.fill_rect(5.0, -6.0, 3.0, 12.0);
        }
        "stick" => {
            let (ex, ey) = (x + dx * 6.0 + 26.0, y + dy * 6.0 + 12.0);
            c.begin_path(); c.move_to(x - 6.0, y - 3.0); c.line_to(ex, ey);
            c.stroke_style(out()); c.line_width(4.0 + lw); c.stroke();
            c.stroke_style(cs("#e8c890")); c.line_width(4.0); c.stroke();
        }
        "binoc" => {
            c.translate(x - 2.0, y - 7.0);
            rrect(c, -16.0, -10.0, 22.0, 9.0, 3.0); fill_out(c, h("#2a2c30"), lw * 0.7);
            rrect(c, -13.0, -3.0, 22.0, 9.0, 3.0); fill_out(c, h("#33363b"), lw * 0.7);
            c.fill_style(cs("#8fb6d8")); c.fill_rect(3.0, -9.0, 2.2, 7.0); c.fill_rect(6.0, -2.0, 2.2, 7.0);
        }
        "coin" => {
            c.begin_path(); c.arc(x + 2.0, y - 18.0, 10.0, 0.0, TAU); fill_out(c, h("#e8b833"), lw * 0.7);
            c.begin_path(); c.arc(x + 2.0, y - 18.0, 6.0, 0.0, TAU); c.stroke_style(cs("#a8801a")); c.line_width(1.5); c.stroke();
        }
        _ => {}
    }
    c.restore();
}

fn draw_exhale(c: &mut Ctx, x: f32, y: f32, k: f32, big: f32) {
    let s = big;
    for i in 0..4 {
        let a = 0.55 * (1.0 - k) - i as f32 * 0.08;
        if a <= 0.0 { continue; }
        let fi = i as f32;
        c.begin_path();
        c.arc(x + 8.0 + (fi * 9.0 + k * 40.0) * s, y - (fi * 5.0 + k * 26.0) * s, (4.0 + fi * 3.0 + k * 10.0) * s, 0.0, TAU);
        c.fill_style(crate::gfx::rgba(220.0, 230.0, 220.0, a));
        c.fill();
    }
}
fn draw_lighter(c: &mut Ctx, x: f32, y: f32, flame: bool, time: f32, lw: f32) {
    c.save(); c.translate(x + 2.0, y - 10.0);
    rrect(c, -5.0, -3.0, 10.0, 16.0, 2.0); fill_out(c, h("#e23b3b"), lw * 0.5);
    c.fill_style(cs("#c9ced6")); c.fill_rect(-5.0, -6.0, 10.0, 4.0);
    if flame {
        let f = 1.0 + (time * 40.0).sin() * 0.15;
        c.begin_path(); c.ellipse(1.0, -14.0 * f, 3.2, 7.0 * f, 0.0, 0.0, TAU, false); c.fill_style("rgba(255,170,40,0.9)"); c.fill();
        c.begin_path(); c.ellipse(1.0, -12.0 * f, 1.6, 3.5 * f, 0.0, 0.0, TAU, false); c.fill_style("rgba(255,255,210,0.95)"); c.fill();
    }
    c.restore();
}
fn draw_bubbles(c: &mut Ctx, x: f32, y: f32, k: f32, time: f32) {
    c.save(); c.stroke_style("rgba(200,240,255,0.9)"); c.line_width(1.5);
    let base = c.get_alpha();
    for i in 0..5 {
        let fi = i as f32;
        let ph = (time * 3.0 + fi * 0.37).rem_euclid(1.0);
        c.global_alpha(base * k * (1.0 - ph));
        c.begin_path(); c.arc(x + (fi * 2.1 + time * 6.0).sin() * 6.0, y - ph * 26.0, 2.0 + (i % 3) as f32, 0.0, TAU); c.stroke();
    }
    c.restore();
}
fn draw_pill(c: &mut Ctx, x: f32, y: f32, tab: bool, col: Color, rot: f32, lw: f32) {
    c.save(); c.translate(x, y); c.rotate(rot);
    if tab {
        c.fill_style(cs("#fff5fb")); c.fill_rect(-5.0, -5.0, 10.0, 10.0); c.fill_style(cc(col)); c.fill_rect(-3.0, -3.0, 6.0, 6.0);
        c.stroke_style(out()); c.line_width(lw * 0.35); c.stroke_rect(-5.0, -5.0, 10.0, 10.0);
    } else {
        rrect(c, -7.0, -3.5, 14.0, 7.0, 3.5); fill_out(c, col, lw * 0.4); c.fill_style(cs("#ffffff")); c.fill_rect(0.0, -3.0, 6.0, 6.0);
    }
    c.restore();
}
fn draw_balloon(c: &mut Ctx, x: f32, y: f32, k: f32, lw: f32) {
    c.save(); c.translate(x, y);
    c.begin_path(); c.ellipse(10.0 * k, -4.0 * k, 16.0 * k + 3.0, 13.0 * k + 3.0, -0.3, 0.0, TAU, false); fill_out(c, h("#c9d6e6"), lw * 0.45);
    c.fill_style("rgba(255,255,255,0.5)"); c.begin_path(); c.ellipse(4.0 * k, -10.0 * k, 4.0 * k + 1.0, 2.5 * k + 1.0, -0.4, 0.0, TAU, false); c.fill();
    c.restore();
}
fn draw_aura(c: &mut Ctx, col: &str, cx: f32, cy: f32, time: f32, k: f32) {
    c.save();
    c.mul_alpha(0.28 * k);
    c.fill_style(col); c.stroke_style(col);
    c.begin_path();
    let n = 22;
    for i in 0..=n {
        let a = (i as f32 / n as f32) * TAU;
        let r = if i % 2 == 1 { 0.9 } else { 1.12 + 0.14 * (time * 18.0 + i as f32 * 1.7).sin() };
        let (px, py) = (cx + a.cos() * 72.0 * r, cy + a.sin() * 128.0 * r);
        if i > 0 { c.line_to(px, py); } else { c.move_to(px, py); }
    }
    c.close_path(); c.fill();
    c.line_width(5.0); c.line_join("round"); c.stroke();
    c.restore();
}
pub fn draw_star(c: &mut Ctx, x: f32, y: f32, r: f32, rot: f32) {
    c.begin_path();
    for i in 0..10 {
        let rr = if i % 2 == 1 { r * 0.45 } else { r };
        let a = rot + (i as f32 * PI) / 5.0 - PI / 2.0;
        let (px, py) = (x + a.cos() * rr, y + a.sin() * rr);
        if i > 0 { c.line_to(px, py); } else { c.move_to(px, py); }
    }
    c.close_path();
    c.fill_style("#ffe14d"); c.fill();
    c.stroke_style(OUT_HEX); c.line_width((r * 0.25).max(1.0)); c.line_join("round"); c.stroke();
}
fn draw_stars(c: &mut Ctx, x: f32, y: f32, s: f32, time: f32, alpha: f32) {
    c.save();
    c.mul_alpha(alpha);
    for i in 0..3 {
        let a = time * 4.0 + (i as f32 * TAU) / 3.0;
        draw_star(c, x + a.cos() * 28.0 * s, y + a.sin() * 7.0 * s, 7.0 * s, a);
    }
    c.restore();
}
fn draw_zs(c: &mut Ctx, x: f32, y: f32, s: f32, time: f32, facing: f32, alpha: f32) {
    c.save();
    c.text_align("center"); c.text_baseline("middle");
    let base = c.get_alpha() * alpha;
    for i in 0..3 {
        let fi = i as f32;
        let ph = (time * 0.55 + fi / 3.0).rem_euclid(1.0);
        let px = x + facing * (14.0 + ph * 34.0 + (ph * 9.0 + fi).sin() * 5.0) * s;
        let py = y - (24.0 + ph * 70.0) * s;
        let fs = ((13.0 + ph * 12.0) * s).max(8.0);
        c.global_alpha(base * if ph < 0.15 { ph / 0.15 } else { 1.0 - (ph - 0.15) / 0.85 });
        c.font(&format!("{}px Bungee", fs.round()));
        c.line_width((3.0 * s).max(2.0)); c.stroke_style("#0d0f14"); c.line_join("round");
        let ch = if i == 1 { "Z" } else { "z" };
        c.stroke_text(ch, px, py);
        c.fill_style("#9dffb0"); c.fill_text(ch, px, py);
    }
    c.restore();
}

// ===================================================================== skeleton -> drawing
/// draws the full figure in local space (feet at 0,0, facing +x). returns head centre in local space.
fn render_body(c: &mut Ctx, def: &Def, l: &Look, p: &Pose, time: f32, lw: f32) -> [f32; 2] {
    // squash from the feet, tumble about the waist, and a flat "turn" that narrows and mirrors the drawing like a spin seen side-on
    c.translate(p.ox, p.oy);
    if p.sx != 1.0 || p.sy != 1.0 { c.scale(p.sx, p.sy); }
    if p.spin != 0.0 { c.translate(0.0, PIVOT); c.rotate(p.spin); c.translate(0.0, -PIVOT); }
    let turn = { let y = p.yaw.cos(); if y.abs() < 0.4 { 0.4 * if y < 0.0 { -1.0 } else { 1.0 } } else { y } };
    if turn != 1.0 { c.scale(turn, 1.0); }
    let prev_tw = TW.with(|v| v.replace(p.tw));
    let (t, b) = (T_LEN, l.build);
    let (cl, sl) = (p.lean.cos(), p.lean.sin());
    let (hx, hy) = (p.hx, p.hy);
    let tp = |lx: f32, ly: f32| [hx + lx * cl - ly * sl, hy + lx * sl + ly * cl];
    let sw = 24.0 * b;
    let sh_f = tp(-sw + 10.0 + p.tw * 11.0 * b, -t + 6.0 + p.tw.abs() * 1.0);
    let sh_b = tp(sw - 8.0 - p.tw * 11.0 * b, -t + 5.0);
    let nk = tp(5.0, -t - 3.0);
    let ha = p.lean * 0.5 + p.tilt;
    let (ch, shh) = (ha.cos(), ha.sin());
    let head = [nk[0] + shh * 30.0 + ch, nk[1] - ch * 30.0 + shh];
    let to_pose = |x: f32, y: f32| [head[0] + x * ch - y * shh, head[1] + x * shh + y * ch];

    let mut t_f = [sh_f[0] + p.a_f[0], sh_f[1] + p.a_f[1]];
    let mut t_b = [sh_b[0] + p.a_b[0], sh_b[1] + p.a_b[1]];
    if p.to_mouth { let m = to_pose(13.0, 17.0 + p.mouth_drop); t_f = [m[0] + 7.0, m[1] + 2.0]; }
    if p.to_nose { let n = to_pose(19.0, 9.0); t_f = [n[0] + 6.0, n[1] + 4.0]; }
    if p.to_eyes { let e = to_pose(8.0, -2.0); t_f = [e[0] + 16.0, e[1] + 6.0]; t_b = [e[0] + 20.0, e[1] + 2.0]; }
    if p.lighter { t_b = if p.lighter_low { [t_f[0] + 22.0, t_f[1] + 34.0] } else { [t_f[0] + 20.0, t_f[1] + 8.0] }; }
    if p.wipe > 0.0 { let m = to_pose(15.0, 18.0); let k = (p.wipe * PI).sin(); t_b = [m[0] + 4.0 + 22.0 * (1.0 - k), m[1] + 4.0 + 30.0 * (1.0 - k)]; }
    let arm_f = ik(sh_f[0], sh_f[1], t_f[0], t_f[1], UARM, FARM, p.el_f);
    let arm_b = ik(sh_b[0], sh_b[1], t_b[0], t_b[1], UARM, FARM, p.el_b);
    let r_f = tp(5.0, 3.0);
    let r_b = tp(-6.0, 3.0);
    let leg_f = ik(r_f[0], r_f[1], p.f_f[0], p.f_f[1], THIGH, SHIN, -1.0);
    let leg_b = ik(r_b[0], r_b[1], p.f_b[0], p.f_b[1], THIGH, SHIN, -1.0);

    if p.aura > 0.0 { draw_aura(c, if def.sup.color.is_empty() { "#39ff6a" } else { def.sup.color }, hx, hy - 20.0, time, p.aura); }

    c.save(); c.translate(head[0], head[1]); c.rotate(ha); hair_sway(c, l, true); hair_back(c, l, lw); c.restore();

    let prop_b_hook = |c: &mut Ctx, x: f32, y: f32, dx: f32, dy: f32| { if let Some(pb) = p.prop_b { draw_prop(c, pb, x, y, dx, dy, lw); } };
    draw_arm(c, l, &arm_b, lw, p.h_b, true, if p.prop_b.is_some() { Some(&prop_b_hook) } else { None });
    draw_leg(c, l, &leg_b, lw, true);
    if !p.leg_over { draw_leg(c, l, &leg_f, lw, false); }

    let n_top = to_pose(2.0, 20.0);
    limb(c, &[nk[0], nk[1] + 6.0, n_top[0], n_top[1]], 15.0 * b.sqrt(), l.skin, lw);
    c.save(); c.translate(hx, hy); c.rotate(p.lean); draw_torso(c, l, lw); c.restore();
    if p.leg_over { draw_leg(c, l, &leg_f, lw, false); }

    c.save(); c.translate(head[0], head[1]); c.rotate(ha); draw_head(c, l, &p.ex, time, lw); c.restore();

    let item_hook = |c: &mut Ctx, x: f32, y: f32, _dx: f32, _dy: f32| {
        if let Some(it) = p.item {
            if p.item_rot != 0.0 {
                c.save(); c.translate(x, y); c.rotate(p.item_rot); c.translate(-x, -y); draw_held_item(c, it, x, y, p.item_hold, time); c.restore();
            } else { draw_held_item(c, it, x, y, p.item_hold, time); }
            if p.bubbles > 0.0 { draw_bubbles(c, x + 8.0, y + 22.0, p.bubbles, time); }
        }
    };
    let prop_f_hook = |c: &mut Ctx, x: f32, y: f32, dx: f32, dy: f32| { if let Some(pf) = p.prop_f { draw_prop(c, pf, x, y, dx, dy, lw); } };
    let hook: Hook = if p.item.is_some() { Some(&item_hook) } else if p.prop_f.is_some() { Some(&prop_f_hook) } else { None };
    draw_arm(c, l, &arm_f, lw, p.h_f, false, hook);

    if p.lighter { draw_lighter(c, arm_b[4], arm_b[5], p.flame, time, lw); }
    if p.pill != 0 {
        let hand = [arm_f[4] + 4.0, arm_f[5] - 10.0];
        let mo = to_pose(12.0, 18.0);
        if p.pill_k >= 0.0 {
            let k = p.pill_k;
            let x = hand[0] + (mo[0] - hand[0]) * k;
            let y = hand[1] + (mo[1] - hand[1]) * k - (k * PI).sin() * 60.0;
            draw_pill(c, x, y, p.pill < 0, p.pill_col, k * 9.0, lw);
        }
    }
    if p.balloon > 0.0 {
        let at = if p.balloon_hand { [arm_f[4] + 6.0, arm_f[5] - 14.0] } else { to_pose(32.0, 20.0) };
        draw_balloon(c, at[0], at[1], p.balloon, lw);
    }
    if p.smoke >= 0.0 { let m = to_pose(14.0, 18.0); draw_exhale(c, m[0], m[1], p.smoke, p.smoke_big); }
    if p.glow > 0.2 {
        let col = def.specials.first().map(|s| s.color).unwrap_or("#39ff6a");
        c.save();
        c.mul_alpha(0.55 * p.glow);
        c.fill_style(col);
        c.begin_path(); c.arc(arm_f[4] + 12.0, arm_f[5], 10.0 + 8.0 * p.glow + (time * 30.0).sin() * 2.0, 0.0, TAU); c.fill();
        c.restore();
    }
    TW.with(|v| v.set(prev_tw));
    let (cr, sr) = (p.spin.cos(), p.spin.sin());
    let (qx, qy) = (head[0] * turn, head[1] - PIVOT);
    [p.ox + (qx * cr - qy * sr) * p.sx, p.oy + (PIVOT + qx * sr + qy * cr) * p.sy]
}

struct TintGuard(f32, f32, bool);
impl TintGuard {
    fn set(tg: f32, tf: f32, l: bool) -> TintGuard {
        let g = TintGuard(TG.with(|v| v.get()), TF.with(|v| v.get()), LO.with(|v| v.get()));
        TG.with(|v| v.set(tg)); TF.with(|v| v.set(tf)); LO.with(|v| v.set(l));
        g
    }
}
impl Drop for TintGuard {
    fn drop(&mut self) { TG.with(|v| v.set(self.0)); TF.with(|v| v.set(self.1)); LO.with(|v| v.set(self.2)); }
}

/// Draws a fighter in a named animation: (x, y) = bottom-centre between the feet.
#[allow(clippy::too_many_arguments)]
pub fn draw_fighter(c: &mut Ctx, def: &Def, pose: &str, t: f32, time: f32, x: f32, y: f32, scale: f32, facing: f32, o: &DrawOpts) {
    let (p, name) = pose_of(def, pose, t, time, o);
    paint(c, def, &p, name == "greenout", time, x, y, scale, facing, o);
}
fn pose_of<'a>(def: &Def, pose: &'a str, t: f32, time: f32, o: &DrawOpts) -> (Pose, &'a str) {
    let mut name = alias(pose);
    if !known(name) { name = "idle"; }
    (build_pose(name, clamp01(if t.is_finite() { t } else { 0.0 }), time, &def.look, def, o), name)
}
/// The same, smoothed by a rig: moves blend into each other and cloth and hair swing.
#[allow(clippy::too_many_arguments)]
pub fn draw_rigged(c: &mut Ctx, def: &Def, rig: &mut anim::Rig, pose: &'static str, t: f32, act: u64, dt: f32, time: f32, x: f32, y: f32, scale: f32, facing: f32, look: f32, o: &DrawOpts) {
    let (mut p, name) = pose_of(def, pose, t, time, o);
    let k = rig.step(pose, act, p.body(), x, y, facing, dt);
    p.set_body(&k);
    if matches!(name, "idle" | "walk" | "crouch" | "block" | "crouchBlock") { p.tilt += look; } // keep an eye on the opponent
    let prev = anim::set_sway(rig.sway());
    paint(c, def, &p, name == "greenout", time, x, y, scale, facing, o);
    anim::set_sway(prev);
}
#[allow(clippy::too_many_arguments)]
fn paint(c: &mut Ctx, def: &Def, p: &Pose, sick: bool, time: f32, x: f32, y: f32, scale: f32, facing: f32, o: &DrawOpts) {
    let l = &def.look;
    let sc = (if scale.is_finite() && scale != 0.0 { scale } else { 1.0 }) * l.h;
    let f = if facing < 0.0 { -1.0 } else { 1.0 };
    let alpha = clamp01(o.alpha);
    if alpha <= 0.0 { return; }
    let green = if sick { o.green.max(0.5) } else { o.green };
    let _g = TintGuard::set((clamp01(green) * 10.0).round() / 10.0, (clamp01(o.flash) * 10.0).round() / 10.0, sc < 0.45);
    let prev_tc = TC.with(|v| v.replace(o.tint));
    c.save();
    if alpha < 1.0 { c.mul_alpha(alpha); }
    c.translate(x, y);
    c.scale(sc * f, sc);
    if o.shadow {
        let lying = p.spin.abs() > 1.2;
        c.begin_path();
        c.ellipse(if lying { p.ox } else { 2.0 }, 1.0, if lying { 118.0 } else { 46.0 }, 9.0, 0.0, 0.0, TAU, false);
        c.fill_style("rgba(0,0,0,0.35)"); c.fill();
    }
    let hp = render_body(c, def, l, p, time, (1.15 / sc).max(3.0));
    c.restore();
    TC.with(|v| v.set(prev_tc));
    drop(_g);
    let (wx, wy) = (x + f * sc * hp[0], y + sc * hp[1]);
    if p.stars { draw_stars(c, wx, wy - 40.0 * sc, sc, time, alpha); }
    if p.zs { draw_zs(c, wx, wy, sc, time, f, alpha); }
}

/// Head-and-shoulders bust inside the size x size box whose TOP-LEFT corner is (x, y). Clipped to the box.
pub fn draw_portrait(c: &mut Ctx, def: &Def, x: f32, y: f32, size: f32, facing: f32, time: f32) {
    if size <= 0.0 { return; }
    let l = &def.look;
    let f = if facing < 0.0 { -1.0 } else { 1.0 };
    let s = size / 128.0;
    let _g = TintGuard::set(0.0, 0.0, s < 0.45);
    c.save();
    c.begin_path(); c.rect(x, y, size, size); c.clip();
    let p = build_pose("portrait", 0.0, time, l, def, &DrawOpts::default());
    c.translate(x + size / 2.0, y + size / 2.0);
    c.scale(s * f, s);
    c.translate(-6.0, 176.0);
    render_body(c, def, l, &p, time, (1.15 / s).max(3.0));
    c.restore();
}
