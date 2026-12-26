// HIGH OFFICE — THE GARAGE: the effects model (port of js/garage/trips.js).
// Every substance has a timeline (delay → come-up → peak → comedown → after-effects) built from commonly
// reported real-world ranges, compressed so ONE REAL HOUR ≈ ONE GAME MINUTE (with a floor so the seconds-long
// ones are still visible). Each one feeds "channels" (visual, audio, movement, body) that stack. The
// post-processing shader at the bottom turns the visual channels into the picture.
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::gfx::rnd;

fn clamp(v: f32, a: f32, b: f32) -> f32 { if v < a { a } else if v > b { b } else { v } }
fn ss(u: f32) -> f32 { let u = clamp(u, 0.0, 1.0); u * u * (3.0 - 2.0 * u) }
/// drinks at their peak at once (about 5 in quick succession) before the night goes missing
const BLACKOUT_DRINKS: f32 = 4.5;

// ---------------------------------------------------------------- channels
pub const CH: &[&str] = &["warm", "sat", "bloom", "tunnel", "slow", "trace", "munch", "lag", "blur", "drift", "warp", "reverb", "hr", "body", "weed",
    "sharp", "jit", "cool", "stim", "roll", "geoL", "geoO", "hue", "chroma", "giggle", "temp", "nausea", "kal", "zoom", "muffle", "maoi", "pulse",
    "grey", "crave", "dbl", "fov", "dissoc", "music", "sero", "wah", "nod", "mem", "sed", "focus", "purple", "opioid", "fold", "red", "headache",
    "shadow", "white", "stutter", "numb", "freeze", "fairy", "alcohol", "speed", "breakthrough", "khole"];
pub const NCH: usize = CH.len();
pub fn ci(n: &str) -> usize { CH.iter().position(|c| *c == n).unwrap_or_else(|| panic!("unknown channel {n}")) }
#[derive(Clone, Copy)]
pub struct Chans(pub [f32; NCH]);
impl Default for Chans { fn default() -> Self { Chans([0.0; NCH]) } }
impl Chans {
    pub fn g(&self, k: &str) -> f32 { self.0[ci(k)] }
    pub fn add(&mut self, k: &str, v: f32) { self.0[ci(k)] += v; }
}

type Kv = &'static [(&'static str, f32)];
struct Def {
    id: &'static str, verb: &'static str, d: f32, r: f32, h: f32, f: f32, a: f32,
    weed: f32, ch: Kv, cu: Kv, af: Kv, real: &'static str, desc: &'static str, risk: &'static str, sfx: &'static str, hidden: bool,
}
pub struct Drug {
    pub id: &'static str, pub verb: &'static str, pub d: f32, pub r: f32, pub h: f32, pub f: f32, pub a: f32,
    pub ch: Vec<(usize, f32)>, pub cu: Vec<(usize, f32)>, pub af: Vec<(usize, f32)>,
    pub real: &'static str, pub desc: String, pub risk: &'static str, pub sfx: &'static str, pub hidden: bool,
}
impl Drug { pub fn total(&self) -> f32 { self.d + self.r + self.h + self.f + self.a } }

const WEED: Kv = &[("warm", 0.45), ("sat", 0.3), ("bloom", 0.18), ("tunnel", 0.12), ("slow", 0.22), ("trace", 0.18), ("munch", 1.0), ("lag", 0.12),
    ("blur", 0.06), ("drift", 0.08), ("warp", 0.08), ("reverb", 0.25), ("hr", 18.0), ("body", 0.15), ("weed", 1.0)];
const CANNABIS_DESC: &str = "Relaxed, time feels slower, music and colours feel richer, short-term memory gets spotty, the munchies show up. Too much can tip into anxiety or paranoia.";
const E: Kv = &[];

macro_rules! dr {
    ($id:expr, $verb:expr, $d:expr, $r:expr, $h:expr, $f:expr, $a:expr, weed $w:expr, $ch:expr, $cu:expr, $af:expr, $real:expr, $desc:expr, $risk:expr, $sfx:expr) => {
        Def { id: $id, verb: $verb, d: $d as f32, r: $r as f32, h: $h as f32, f: $f as f32, a: $a as f32, weed: $w as f32, ch: $ch, cu: $cu, af: $af,
            real: $real, desc: $desc, risk: $risk, sfx: $sfx, hidden: false }
    };
}

static DEFS: &[Def] = &[
    dr!("joint", "Smoke", 3, 20, 40, 90, 0, weed 1.0, E, E, E, "Onset: minutes · Lasts: 1–3 h", CANNABIS_DESC, "", "smoke"),
    dr!("bong", "Rip", 2, 12, 45, 100, 0, weed 1.3, E, E, E, "Onset: minutes · Lasts: 1–3 h",
        "Same as smoking a joint, but one big concentrated hit, so it lands harder and faster. Too much can tip into anxiety or paranoia.", "", "bong"),
    dr!("bubbler", "Hit", 2, 14, 40, 90, 0, weed 1.15, E, E, E, "Onset: minutes · Lasts: 1–3 h", "@bubbler", "", "bong"),
    dr!("pipe", "Smoke", 2, 16, 40, 90, 0, weed 1.1, E, E, E, "Onset: minutes · Lasts: 1–3 h", CANNABIS_DESC, "", "smoke"),
    dr!("vape", "Vape", 0, 2, 6, 12, 0, weed 0, &[("sharp", 0.1), ("hr", 14.0), ("jit", 0.03), ("bloom", 0.08), ("cool", 0.06), ("stim", 0.2)], &[("roll", 0.05), ("blur", 0.06)], E,
        "Onset: seconds · Lasts: 10–20 min", "Nicotine vape: a quick head rush and light buzz with a faster heartbeat, gone in minutes. The big sweet cloud is the fun part.",
        "Nicotine is one of the most addictive substances there is. The short buzz is exactly why people keep hitting it.", "vape"),
    dr!("cart", "Pull", 2, 10, 40, 100, 0, weed 1.45, E, E, E, "Onset: seconds–minutes · Lasts: 1–3 h",
        "THC concentrate: much stronger per hit than flower. Easy to overdo, and that is where the anxiety comes from.", "", "vape"),
    dr!("fatty", "Spark", 3, 25, 70, 150, 0, weed 2.1, E, E, E, "Onset: minutes · Lasts: 2–4 h",
        "An absurdly large joint. Everything about a joint, doubled, including the couch-lock and the paranoia risk.", "", "smoke"),
    dr!("brownie", "Eat", 45, 60, 150, 180, 0, weed 1.7, &[("body", 0.55), ("nod", 0.12), ("drift", 0.12), ("trace", 0.22)], E, E, "Onset: 30–90 min · Lasts: 4–8 h",
        "Edible: nothing for a long while, then a heavier, longer, more body-centred high than smoking.", "The classic mistake is eating more because \"it didn't work\". Wait.", "eat"),
    dr!("acid", "Drop", 30, 60, 210, 240, 120, weed 0, &[("warp", 0.7), ("drift", 0.65), ("trace", 0.55), ("geoL", 0.6), ("sat", 0.6), ("hue", 0.35), ("bloom", 0.25), ("chroma", 0.25), ("slow", 0.15), ("reverb", 0.4), ("giggle", 0.2), ("hr", 12.0), ("temp", 0.15)],
        &[("roll", 0.08), ("jit", 0.06)], &[("sat", 0.15), ("bloom", 0.1)], "Onset: 20–60 min · Lasts: 8–12 h",
        "A wired, yawny come-up, then surfaces breathe and drift, tracers trail moving things, colours intensify, fine geometric patterns lay over everything, and time stretches way out.",
        "Set and setting matter; a bad trip is hours long. It also lasts a very long time, and you won't sleep until it's done.", "pill"),
    dr!("shrooms", "Eat", 25, 35, 90, 120, 0, weed 0, &[("warp", 0.75), ("drift", 0.7), ("trace", 0.4), ("geoO", 0.65), ("sat", 0.4), ("hue", 0.15), ("warm", 0.15), ("bloom", 0.15), ("slow", 0.2), ("reverb", 0.35), ("giggle", 0.7), ("hr", 8.0), ("body", 0.15)],
        &[("nausea", 0.45), ("roll", 0.1)], E, "Onset: 20–40 min · Lasts: 4–6 h",
        "Like acid but shorter and earthier: breathing walls, organic flowing patterns, uncontrollable giggling, then more emotional and introspective.",
        "Nausea on the come-up is common. Some mushrooms that look similar are poisonous.", "eat"),
    dr!("peyote", "Chew", 60, 60, 240, 300, 0, weed 0, &[("warp", 0.45), ("drift", 0.4), ("trace", 0.3), ("geoL", 0.45), ("sat", 0.95), ("bloom", 0.35), ("hue", 0.2), ("warm", 0.2), ("reverb", 0.3), ("hr", 14.0)],
        &[("nausea", 0.95), ("roll", 0.2)], E, "Onset: 1–2 h · Lasts: 10–12 h",
        "Mescaline: slow, rough start with strong nausea, then extremely vivid colour and geometry for a very long day.", "Vomiting early on is the norm, not the exception.", "eat"),
    dr!("dmt", "Smoke", 0.5, 4, 8, 10, 0, weed 0, &[("kal", 1.15), ("warp", 1.0), ("geoL", 0.5), ("sat", 1.0), ("hue", 0.9), ("bloom", 0.5), ("tunnel", 0.4), ("zoom", 0.15), ("muffle", 0.3), ("reverb", 0.7), ("hr", 30.0)], E, E,
        "Onset: seconds · Lasts: 10–20 min", "Smoked DMT hits within seconds: an overwhelming rush into kaleidoscopic geometry (\"breaking through\"), then it is over almost as fast.",
        "Very intense and disorienting; people are usually lying down when it hits.", "smoke"),
    dr!("ayahuasca", "Drink", 35, 25, 90, 150, 0, weed 0, &[("geoO", 0.7), ("kal", 0.45), ("warp", 0.7), ("drift", 0.6), ("trace", 0.4), ("sat", 0.6), ("hue", 0.3), ("tunnel", 0.2), ("reverb", 0.5), ("hr", 10.0), ("body", 0.2), ("maoi", 1.0)],
        &[("nausea", 1.1), ("roll", 0.25)], E, "Onset: 30–60 min · Lasts: 4–6 h",
        "A brew that makes DMT work orally via an MAOI: long, slower visionary waves instead of a 15-minute blast. Purging (vomiting) is part of it.",
        "The MAOI interacts dangerously with stimulants, MDMA and many medications.", "drink"),
    dr!("coke", "Bump", 1, 4, 15, 25, 60, weed 0, &[("sharp", 0.55), ("jit", 0.25), ("tunnel", 0.25), ("speed", 0.35), ("pulse", 0.35), ("hr", 45.0), ("temp", 0.6), ("sat", 0.1), ("cool", 0.15), ("stim", 1.0)], E,
        &[("grey", 0.2), ("sat", -0.25), ("speed", -0.1), ("crave", 1.0)], "Onset: 1–5 min · Lasts: 15–30 min",
        "Fast confidence, energy and talkativeness with a racing heart, gone in half an hour, followed by a flat comedown that pulls you toward another line.",
        "Heart strain; the short high is exactly why people redose.", "sniff"),
    dr!("ketamine", "Bump", 4, 8, 25, 30, 30, weed 0, &[("dbl", 0.7), ("zoom", 0.35), ("lag", 0.7), ("blur", 0.3), ("trace", 0.25), ("muffle", 0.75), ("reverb", 0.5), ("speed", -0.4), ("body", 0.35), ("roll", 0.1), ("fov", 0.6), ("dissoc", 1.0)], E,
        &[("lag", 0.1)], "Onset: 5–15 min · Lasts: 45–90 min",
        "Dissociation: your body feels far away, movement lags behind intent, sound is muffled and distant. Enough of it and you drop into the \"K-hole\".",
        "You can't really move or look after yourself in a K-hole. Never alone, never near water.", "sniff"),
    dr!("molly", "Take", 35, 25, 120, 90, 180, weed 0, &[("warm", 0.55), ("sat", 0.45), ("bloom", 0.55), ("jit", 0.12), ("trace", 0.12), ("reverb", 0.45), ("hr", 35.0), ("temp", 1.0), ("speed", 0.1), ("music", 1.0), ("sero", 1.0)],
        &[("nausea", 0.2), ("jit", 0.1)], &[("sat", -0.25), ("grey", 0.1)], "Onset: 30–60 min · Lasts: 3–6 h",
        "Warmth, empathy, everything feels good, music is incredible, jaw clenching. Days of low mood can follow.",
        "Overheating and dehydration are the real dangers (so is drinking far too much water). Take breaks, sip.", "pill"),
    dr!("whippets", "Huff", 0, 1, 6, 10, 0, weed 0, &[("wah", 1.0), ("dbl", 0.3), ("zoom", 0.2), ("grey", 0.25), ("muffle", 0.4), ("blur", 0.15), ("lag", 0.3)], E, E,
        "Onset: seconds · Lasts: 1–2 min", "Nitrous oxide: a short dissociative rush with the rhythmic \"wah-wah\" warping of sound and sight.",
        "Heavy use depletes vitamin B12 and can damage nerves. Sit down first.", "balloon"),
    dr!("xanax", "Take", 20, 40, 120, 240, 0, weed 0, &[("blur", 0.3), ("nod", 0.5), ("lag", 0.35), ("speed", -0.3), ("sat", -0.15), ("muffle", 0.25), ("body", 0.35), ("hr", -8.0), ("slow", 0.15), ("mem", 1.0), ("sed", 1.0)], E, E,
        "Onset: 15–30 min · Lasts: 4–6 h", "Calm, heavy and sleepy: everything slows down and stops mattering much.",
        "With alcohol or opioids it can stop your breathing. That combo is a leading cause of overdose deaths.", "pill"),
    dr!("adderall", "Take", 30, 60, 150, 120, 60, weed 0, &[("sharp", 0.4), ("tunnel", 0.3), ("speed", 0.12), ("hr", 22.0), ("temp", 0.3), ("cool", 0.1), ("focus", 1.0), ("stim", 0.6)], E,
        &[("grey", 0.1), ("speed", -0.08)], "Onset: 30–60 min · Lasts: 4–6 h", "Focus, energy, no appetite, a slightly raised heart rate. Afterwards: tired and irritable.",
        "Stacking it with other stimulants is hard on the heart.", "pill"),
    dr!("lean", "Sip", 25, 40, 120, 180, 0, weed 0, &[("slow", 0.5), ("nod", 0.6), ("blur", 0.25), ("purple", 0.75), ("trace", 0.2), ("speed", -0.4), ("lag", 0.3), ("roll", 0.12), ("muffle", 0.35), ("body", 0.4), ("hr", -10.0), ("warm", 0.1), ("sed", 1.0), ("opioid", 1.0)], E, E,
        "Onset: ~30 min · Lasts: 4–6 h", "Codeine and promethazine syrup: heavy, slow, dreamy euphoria and nodding off mid-thought.",
        "Opioids plus benzos or alcohol can stop your breathing.", "drink"),
    dr!("salvia", "Smoke", 0.5, 1.5, 6, 10, 0, weed 0, &[("fold", 1.1), ("dbl", 0.3), ("roll", 0.3), ("sat", -0.15), ("zoom", 0.1), ("muffle", 0.3), ("lag", 0.4), ("speed", -0.5)], E, E,
        "Onset: seconds · Lasts: 5–15 min", "Strange and short: reality seems to fold like pages, you feel pulled sideways or merged with objects. Many people don't enjoy it.",
        "You lose track of your body; a sitter keeps you from stumbling into things.", "smoke"),
    dr!("poppers", "Sniff", 0, 1, 4, 8, 10, weed 0, &[("grey", 0.6), ("pulse", 1.0), ("red", 0.35), ("warm", 0.2), ("blur", 0.15), ("hr", 40.0), ("zoom", 0.06)], E, &[("headache", 1.0)],
        "Onset: seconds · Lasts: 1–5 min", "A head rush and warm flush with a pounding heart, then often a headache.",
        "Never with erectile-dysfunction pills: blood pressure can crash.", "sniff"),
    dr!("bathsalts", "Snort", 10, 20, 120, 120, 120, weed 0, &[("jit", 0.6), ("shadow", 0.8), ("speed", 0.45), ("pulse", 0.6), ("hr", 60.0), ("temp", 1.4), ("sharp", 0.3), ("red", 0.25), ("tunnel", 0.35), ("sat", -0.1), ("stim", 1.2)], E,
        &[("shadow", 0.35), ("grey", 0.25), ("speed", -0.15)], "Onset: 15–45 min · Lasts: 3–4 h",
        "Synthetic cathinones: intense agitated stimulation, paranoia, seeing threats at the edge of vision, overheating. The comedown is long and rough.",
        "Overheating, heart strain and psychosis are all on the table.", "sniff"),
    dr!("dabs", "Dab", 1, 5, 45, 100, 0, weed 1.9, &[("tunnel", 0.25)], &[("blur", 0.15), ("roll", 0.1)], E, "Onset: seconds · Lasts: 1–3 h",
        "Butane hash oil \"wax\" flash-vaporised on a hot nail: 60–90% THC in one hit, so it lands hard and fast. Coughing your lungs out is part of the ritual.",
        "Very easy to overdo: too much THC means panic, a racing heart and sometimes throwing up.", "bong"),
    dr!("cigar", "Puff", 0, 5, 25, 45, 0, weed 0, &[("sharp", 0.08), ("hr", 12.0), ("stim", 0.2), ("warm", 0.1)], &[("roll", 0.14), ("blur", 0.08)], E,
        "Onset: minutes · Lasts: ~1 h", "A fat cigar: you're not meant to inhale it. A slow nicotine buzz, a head rush if you do inhale, and a mouth that tastes like a campfire for hours.",
        "Cigar smoke still causes mouth, throat and lung cancer, inhaled or not.", "smoke"),
    dr!("2cb", "Take", 40, 40, 150, 120, 30, weed 0, &[("sat", 0.85), ("chroma", 0.55), ("hue", 0.25), ("warp", 0.4), ("drift", 0.35), ("trace", 0.3), ("geoL", 0.25), ("bloom", 0.35), ("warm", 0.25), ("giggle", 0.5), ("body", 0.1), ("hr", 14.0), ("music", 0.4), ("sero", 0.5)],
        &[("nausea", 0.3), ("jit", 0.05)], E, "Onset: 20–90 min · Lasts: 4–8 h",
        "Somewhere between acid and molly: very colourful visuals with rainbow fringes on everything, a warm body high and giggles, with a clearer head than acid.",
        "Steep dose curve: a little more is a LOT more. Mixing it with other psychedelics or MDMA stacks unpredictably.", "pill"),
    dr!("toad", "Vape", 0.3, 1.5, 8, 10, 0, weed 0, &[("white", 1.15), ("muffle", 0.6), ("reverb", 0.9), ("zoom", 0.2), ("lag", 0.5), ("speed", -0.6), ("hr", 30.0), ("body", 0.4)], E, E,
        "Onset: seconds · Lasts: 15–30 min", "5-MeO-DMT (from toad venom, or synthetic): not colourful like regular DMT. Everything, you included, dissolves into blank white light and the sense of \"you\" switches off, then you come back.",
        "Overwhelming and you fully lose your body, so it needs a sitter. Dangerous with MAOIs. Milking wild toads also harms them; most is synthetic now.", "smoke"),
    dr!("dxm", "Chug", 35, 45, 160, 160, 60, weed 0, &[("stutter", 0.75), ("dbl", 0.35), ("lag", 0.5), ("muffle", 0.35), ("reverb", 0.55), ("music", 0.6), ("speed", -0.25), ("body", 0.3), ("trace", 0.2), ("dissoc", 0.75), ("hr", 18.0), ("temp", 0.4), ("sero", 1.0)],
        &[("nausea", 0.45), ("roll", 0.15)], &[("grey", 0.15), ("lag", 0.1)], "Onset: 30–60 min · Lasts: 4–8 h",
        "Cough syrup (dextromethorphan) at many times the cough dose: dissociation in \"plateaus\", choppy strobing vision, a clumsy \"robo-walk\", and music feels enormous.",
        "Many syrups also contain paracetamol or other drugs that are toxic at these doses. With MDMA, MAOIs or antidepressants it can cause serotonin syndrome.", "drink"),
    dr!("kratom", "Sip", 12, 15, 110, 110, 0, weed 0, &[("stim", 0.25), ("sharp", 0.12), ("warm", 0.2), ("body", 0.15), ("hr", 8.0), ("opioid", 0.35), ("sed", 0.3)], &[("nausea", 0.25)], E,
        "Onset: 10–20 min · Lasts: 2–5 h", "Leaf powder brewed as a bitter tea: low doses feel like strong coffee with a warm glow, higher doses go heavy and opioid-like. Itchy nose, and nausea if you overdo it.",
        "Habit-forming with real withdrawal, and it stacks dangerously with other sedatives.", "drink"),
    dr!("kava", "Drink", 15, 15, 70, 80, 0, weed 0, &[("body", 0.25), ("warm", 0.15), ("slow", 0.12), ("muffle", 0.1), ("sed", 0.4), ("numb", 1.0), ("sat", 0.05)], E, E,
        "Onset: 15–30 min · Lasts: 2–3 h", "A Pacific root drink served in a coconut shell: calm, chatty and a little heavy, and your lips and tongue go numb. Famously tastes like muddy water.",
        "Heavy use is linked to liver problems, especially together with alcohol.", "drink"),
    dr!("nutmeg", "Eat", 180, 60, 300, 400, 300, weed 0, &[("dbl", 0.25), ("blur", 0.3), ("lag", 0.35), ("nod", 0.3), ("body", 0.55), ("hr", 25.0), ("temp", 0.4), ("sat", -0.2), ("grey", 0.2), ("nausea", 0.4), ("warp", 0.15), ("speed", -0.3), ("muffle", 0.2)], E,
        &[("grey", 0.3), ("body", 0.3), ("nod", 0.2)], "Onset: 3–8 h (really) · Lasts: 1–2 days",
        "Myristicin from a LOT of nutmeg: hours of nothing, then a day or more of feeling heavy, foggy, dry-mouthed and sick with only faint visuals. Almost nobody does it twice.",
        "Racing heart, nausea and a hangover that lasts days. Genuinely not worth it.", "eat"),
    dr!("spice", "Smoke", 1, 6, 60, 100, 40, weed 0, &[("warp", 0.4), ("dbl", 0.4), ("lag", 0.6), ("body", 0.7), ("freeze", 1.0), ("hr", 50.0), ("temp", 0.5), ("shadow", 0.6), ("grey", 0.3), ("sat", -0.3), ("muffle", 0.4), ("nod", 0.3), ("speed", -0.4)], E,
        &[("grey", 0.3), ("shadow", 0.2)], "Onset: minutes · Lasts: 2–6 h",
        "Synthetic cannabinoids sprayed on plant matter. Nothing like weed: far stronger and unpredictable. People freeze in place staring at nothing (\"zombie\"), panic, and see things at the edge of vision.",
        "Seizures, heart problems, kidney damage and psychosis. Potency changes batch to batch, which is what makes it so dangerous.", "smoke"),
    // hidden ones fed by drinks
    Def { id: "fairy", verb: "", d: 6.0, r: 6.0, h: 40.0, f: 20.0, a: 0.0, weed: 0.0, ch: &[("fairy", 1.0), ("cool", 0.1), ("sat", 0.1)], cu: E, af: E, real: "", desc: "", risk: "", sfx: "", hidden: true },
    Def { id: "caffeine", verb: "", d: 10.0, r: 15.0, h: 90.0, f: 150.0, a: 0.0, weed: 0.0, ch: &[("sharp", 0.12), ("hr", 10.0), ("jit", 0.04), ("stim", 0.25)], cu: E, af: E,
        real: "Onset: 15–45 min · Lasts: 3–5 h", desc: "Caffeine: alert and a little wired.", risk: "", sfx: "", hidden: true },
    Def { id: "alcohol", verb: "", d: 5.0, r: 15.0, h: 40.0, f: 80.0, a: 0.0, weed: 0.0, ch: &[("warm", 0.15), ("blur", 0.12), ("roll", 0.07), ("speed", -0.05), ("lag", 0.08), ("muffle", 0.05), ("sed", 0.6), ("alcohol", 1.0)], cu: E, af: E,
        real: "Onset: 10–30 min · Lasts: 1–2 h a drink", desc: "Alcohol: loose, warm, a bit wobbly.", risk: "", sfx: "", hidden: true },
];

fn resolve(kv: Kv) -> Vec<(usize, f32)> { kv.iter().map(|(k, v)| (ci(k), *v)).collect() }
pub fn drugs() -> &'static [Drug] {
    static D: OnceLock<Vec<Drug>> = OnceLock::new();
    D.get_or_init(|| DEFS.iter().map(|d| {
        let mut ch: Vec<(usize, f32)> = vec![];
        if d.weed > 0.0 {
            let k = d.weed;
            for (key, v) in WEED { let val = if *key == "hr" { v * k.min(1.3) } else if *key == "weed" || *key == "munch" { k } else { v * k }; ch.push((ci(key), val)); }
        }
        for (key, v) in d.ch { let i = ci(key); if let Some(e) = ch.iter_mut().find(|e| e.0 == i) { e.1 = *v; } else { ch.push((i, *v)); } }
        let desc = if d.desc == "@bubbler" { format!("Water-filtered hand pipe: smoother hit, same high. {CANNABIS_DESC}") } else { d.desc.to_string() };
        Drug { id: d.id, verb: d.verb, d: d.d, r: d.r, h: d.h, f: d.f, a: d.a, ch, cu: resolve(d.cu), af: resolve(d.af), real: d.real, desc, risk: d.risk, sfx: d.sfx, hidden: d.hidden }
    }).collect())
}
pub fn drug_index(id: &str) -> Option<usize> { drugs().iter().position(|d| d.id == id) }
pub fn drug(id: &str) -> Option<&'static Drug> { drugs().iter().find(|d| d.id == id) }

// ---------------------------------------------------------------- snacks and drinks
pub struct Consume { pub id: &'static str, pub name: &'static str, pub verb: &'static str, pub munch: f32, pub hyd: f32, pub cool: f32,
    pub dose: Option<&'static str>, pub n: u32, pub also: Option<&'static str>, pub sfx: &'static str }
macro_rules! cs {
    ($id:expr, $name:expr, $verb:expr, munch $m:expr, hyd $h:expr, cool $c:expr, $dose:expr, $n:expr, $also:expr, $sfx:expr) => {
        Consume { id: $id, name: $name, verb: $verb, munch: $m as f32, hyd: $h as f32, cool: $c as f32, dose: $dose, n: $n, also: $also, sfx: $sfx }
    };
}
pub static CONSUME: &[Consume] = &[
    cs!("chips", "Chips", "Eat", munch -0.35, hyd 0, cool 0, None, 1, None, "crunch"),
    cs!("pizza", "Cold pizza", "Eat", munch -0.6, hyd 0, cool 0, None, 1, None, "eat"),
    cs!("donut", "Donut", "Eat", munch -0.3, hyd 0, cool 0, None, 1, None, "eat"),
    cs!("gummies", "Gummy bears", "Eat", munch -0.25, hyd 0, cool 0, None, 1, None, "eat"),
    cs!("nachos", "Nachos", "Eat", munch -0.45, hyd 0, cool 0, None, 1, None, "crunch"),
    cs!("popcorn", "Popcorn", "Grab", munch -0.3, hyd 0, cool 0, None, 1, None, "crunch"),
    cs!("water", "Water", "Drink", munch 0, hyd 0.45, cool 0.35, None, 1, None, "drink"),
    cs!("soda", "FIZZ soda", "Crack", munch -0.05, hyd 0.15, cool 0, None, 1, None, "can"),
    cs!("energy", "VOLT energy drink", "Crack", munch 0, hyd 0.1, cool 0, Some("caffeine"), 1, None, "can"),
    cs!("beer", "Lager", "Crack", munch 0, hyd -0.05, cool 0, Some("alcohol"), 1, None, "can"),
    cs!("shot", "Tequila shot", "Shoot", munch 0, hyd -0.05, cool 0, Some("alcohol"), 1, None, "drink"),
    cs!("whiskey", "Whiskey (double)", "Sip", munch 0, hyd -0.08, cool 0, Some("alcohol"), 2, None, "drink"),
    cs!("wine", "Red wine", "Sip", munch 0, hyd -0.05, cool 0, Some("alcohol"), 1, None, "drink"),
    cs!("rumcola", "Rum & cola", "Drink", munch 0, hyd 0, cool 0, Some("alcohol"), 1, Some("caffeine"), "drink"),
    cs!("absinthe", "Absinthe", "Louche & sip", munch 0, hyd -0.1, cool 0, Some("alcohol"), 2, Some("fairy"), "drink"),
    cs!("coffee", "Iced coffee", "Drink", munch 0, hyd 0.05, cool 0, Some("caffeine"), 1, None, "drink"),
    cs!("oj", "SUNNY orange juice", "Drink", munch -0.1, hyd 0.25, cool 0, None, 1, None, "drink"),
];
pub fn consume_def(id: &str) -> Option<&'static Consume> { CONSUME.iter().find(|c| c.id == id) }

// ---------------------------------------------------------------- inner monologue
// what people commonly report thinking at each stage, played for laughs: (come-up, peak, comedown)
const W_UP: &[&str] = &["Is it... is it working? I think it's working.", "Why is my mouth so dry already.", "Okay, the couch looks REALLY comfortable now."];
const W_PEAK: &[&str] = &["What if the garage is just a house for cars... and we're the cars.", "I've been holding this thought for an hour. It's gone. It was so good.",
    "Every snack in this garage is calling my name.", "Wait, what was I walking over here for?", "This song is SO good. Has it always been this good?", "Am I talking out loud right now?"];
const W_DOWN: &[&str] = &["I could go for a nap. And a burrito.", "Okay, I'm mostly back. Mostly."];
type Th = (&'static [&'static str], &'static [&'static str], &'static [&'static str]);
fn thoughts(id: &str) -> Option<Th> {
    Some(match id {
        "joint" | "pipe" | "bubbler" | "bong" | "cart" => (W_UP, W_PEAK, W_DOWN),
        "fatty" => (&["That was too much joint. Snoop would be proud."], &["What if the garage is just a house for cars... and we're the cars.", "I've been holding this thought for an hour. It's gone. It was so good.",
            "Every snack in this garage is calling my name.", "Wait, what was I walking over here for?", "This song is SO good. Has it always been this good?", "Am I talking out loud right now?",
            "I am one with the couch. The couch is one with me."], W_DOWN),
        "dabs" => (&["*cough* *COUGH* I'm fine. I'm FINE."], &["Okay. Okay okay okay. That was a lot.", "My heartbeat is very loud. Is everyone hearing my heartbeat?", "The ceiling is really far away."], W_DOWN),
        "brownie" => (&["It didn't work. Should I eat another one? (No.)", "Still nothing. These are definitely duds."], &["Oh. Oh no. Both brownies worked.", "My body is made of warm sand.", "I have lived on this couch for a thousand years."], &["Long day. In the best way."]),
        "acid" => (&["Lots of yawning. Weird buzzy energy in my legs.", "Did that poster just move?"], &["The carpet is breathing. It's fine. It's breathing WITH me.", "Time is a flat circle and so is the pool table.",
            "I can see the patterns that were always under everything.", "Hands. I have HANDS.", "I've been looking at this wall for three hours and it's been amazing."],
            &["Is it over? (It is not over. There are four more hours.)", "I understand everything. I'll explain it to everyone tomorrow. (I won't.)"]),
        "shrooms" => (&["My stomach feels weird. That's normal. That's normal right?"], &["HAHAHA. The word \"garage\". GAR-AGE. Hahahaha.", "The walls are slowly melting, like candle wax, but nice.",
            "I should call my mom and tell her I love her.", "The trees outside are connected to me somehow."], &["That was a lot of feelings in a short time."]),
        "peyote" => (&["I am going to throw up. Part of the process, they said."], &["The colours. THE COLOURS.", "The desert is in the garage now. Or I'm in the desert."], &["It's been ten hours. It is still going."]),
        "dmt" => (&["Oh here it co—"], &["I'm in a room made of patterns that are looking at me.", "They're so happy I'm here.", "This is more real than real."], &["...I was gone for a year. It's been six minutes."]),
        "toad" => (&["Okay, deep breath."], &["...", "there is no garage", "there is no me", "there is only white"], &["I'm... back? Who am I again? Oh right.", "I need to sit with that for a while."]),
        "ayahuasca" => (&["The vomiting is \"the purge\". It's \"cleansing\". Right."], &["The vine is showing me my childhood.", "There's a jaguar in here. It's friendly."], &["I feel lighter."]),
        "salvia" => (&["Huh, that tasted li—"], &["I am the wall now.", "Reality is a book and someone is turning the pages.", "Something is pulling me sideways into the couch."], &["I never want to do that again."]),
        "2cb" => (&["Tummy's a bit off. Colours are a bit... on."], &["Everything has a rainbow outline!", "I am SO fond of this pool table.", "Hehehe. Hahaha. Everything is funny AND beautiful."], &["That was the nicest trip ever. 10/10 garage."]),
        "dxm" => (&["Why does my body feel like a robot that needs oiling."], &["I am walking like a robot. Beep. Boop.", "The music is the size of a building.", "Everything is moving like a flipbook."], &["Why is everything itchy."]),
        "ketamine" => (&["My feet are very far away."], &["I am a camera floating behind myself.", "I am in a K-hole. It is a nice hole."], &["I need to sit down. I am sitting down. Oh."]),
        "molly" => (&["Kinda nauseous... kinda TINGLY."], &["I love everyone in this garage. Even the fish.", "My jaw is clenching so hard.", "This music is touching my SOUL.", "Has anyone ever told you how great you are?"], &["Why do I feel sad. Oh right. Serotonin."]),
        "coke" => (&["Okay! OKAY. Let's DO this."], &["I have like nine great business ideas right now.", "I'm going to reorganise the whole garage. Right now. Tonight.", "I should say something. I'll say everything."], &["I need more. (I don't need more.)", "Why did I say all that."]),
        "bathsalts" => (&["My heart. My heart is going."], &["Someone is watching from the corner.", "They're behind the car. I KNOW they're behind the car.", "I can't stop moving."], &["I haven't blinked in an hour."]),
        "xanax" => (&[], &["Nothing matters, in a nice way.", "Was I worried about something? Couldn't tell you."], &["What did I do for the last few hours?"]),
        "lean" => (&[], &["Sloooow mooootion.", "I could nod off right here, standing up."], &[]),
        "adderall" => (&[], &["I just organised every snack by colour AND expiry date.", "Focus level: spreadsheet."], &["I'm tired, but my brain won't stop."]),
        "whippets" => (&[], &["wah wah wah wah wah wah"], &[]),
        "poppers" => (&[], &["HEAD. RUSH."], &["Ow. Headache."]),
        "kratom" => (&["Tastes like a lawn. Bitter lawn."], &["Feeling productive and cosy at the same time.", "My nose is SO itchy."], &["Slightly queasy. Worth it? Debatable."]),
        "kava" => (&["Tastes like a puddle. A friendly puddle."], &["My lips are numb. My tongue is numb. My vibe is great.", "I want to chat with everyone, slowly."], &[]),
        "nutmeg" => (&["Nothing yet.", "Still nothing. It's been three hours.", "I've been staring at the clock for ages. Nutmeg is a scam."], &["Oh no. Oh no, it worked.", "My mouth is a desert. My head is cotton.", "I feel like I have the world's worst flu."],
            &["I will never look at a pumpkin pie the same way.", "Day two. Still foggy."]),
        "spice" => (&["This isn't like weed. This isn't like weed at all."], &["...", "I can't move. Can I move?", "Something is wrong with the walls."], &["I want to go home. Wait, I AM home."]),
        "cigar" => (&[], &["I feel like I should own a yacht.", "Inhaled. That was a mistake. *cough*"], &[]),
        "vape" => (&[], &["One more hit. Okay one more."], &[]),
        "alcohol" => (&[], &["I love you guys. I really, REALLY love you guys.", "I'm not even that drunk."], &[]),
        _ => return None,
    })
}

// ---------------------------------------------------------------- the model
#[derive(Clone, Copy, Debug)]
pub struct Phase { pub name: &'static str, pub lv: f32, pub af: f32, pub cu: bool, pub u: f32 }
pub fn phase_of(d: &Drug, t: f32) -> Phase {
    let e1 = d.d; let e2 = e1 + d.r; let e3 = e2 + d.h; let e4 = e3 + d.f; let e5 = e4 + d.a;
    if t < e1 { return Phase { name: "waiting", lv: 0.0, af: 0.0, cu: false, u: t / e5 }; }
    let (mut lv, mut name, mut cu) = (0.0, "come-up", false);
    if t < e2 { lv = ss((t - e1) / d.r); cu = true; }
    else if t < e3 { lv = 1.0; name = "peak"; }
    else if t < e4 { lv = 1.0 - ss((t - e3) / d.f); name = "comedown"; }
    else if t < e5 { name = "after"; }
    else { name = "done"; }
    let mut af = 0.0;
    if d.a > 0.0 { let s = e3 + d.f * 0.5; if t > s && t < e5 { af = (std::f32::consts::PI * clamp((t - s) / (e5 - s), 0.0, 1.0)).sin(); } }
    Phase { name, lv, af, cu, u: clamp(t / e5, 0.0, 1.0) }
}

#[derive(Clone, Copy, Debug)]
pub struct Dose { pub di: usize, pub t: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Body { pub hr: f32, pub temp: f32, pub hyd: f32, pub munch: f32, pub cool: f32 }
impl Default for Body { fn default() -> Self { Body { hr: 72.0, temp: 36.8, hyd: 0.8, munch: 0.1, cool: 0.0 } } }
pub enum Ev { Warn(&'static str), Blackout(&'static str) }
pub struct Active { pub id: &'static str, pub di: usize, pub n: u32, pub lv: f32, pub phase: &'static str, pub u: f32, pub t: f32, pub total: f32 }

#[derive(Default)]
pub struct Trips {
    pub doses: Vec<Dose>, pub t: f32, pub body: Body, pub ch: Chans, pub events: Vec<Ev>, warn: HashMap<&'static str, f32>,
    pub seated: bool, pub risk: f32, pub drunk: f32,
}
impl Trips {
    pub fn use_drug(&mut self, id: &str) -> Option<&'static Drug> {
        let di = drug_index(id)?;
        self.doses.push(Dose { di, t: 0.0 });
        Some(&drugs()[di])
    }
    pub fn consume(&mut self, id: &str) -> Option<&'static Consume> {
        let c = consume_def(id)?;
        let b = &mut self.body;
        if c.munch != 0.0 { b.munch = clamp(b.munch + c.munch, 0.0, 1.0); }
        if c.hyd != 0.0 { b.hyd = clamp(b.hyd + c.hyd, 0.0, 1.2); }
        if c.cool != 0.0 { b.cool = (b.cool + c.cool).min(1.5); }
        if let Some(d) = c.dose { for _ in 0..c.n.max(1) { self.use_drug(d); } }
        if let Some(a) = c.also { self.use_drug(a); }
        Some(c)
    }
    pub fn sober(&mut self) { self.doses.clear(); self.body = Body::default(); self.warn.clear(); }
    pub fn skip(&mut self, sec: f32) { for d in &mut self.doses { d.t += sec; } }
    pub fn count(&self, id: &str) -> usize { self.doses.iter().filter(|d| drugs()[d.di].id == id).count() }
    /// active list for the HUD (grouped per drug)
    pub fn active(&self) -> Vec<Active> {
        let mut out: Vec<Active> = vec![];
        for d in &self.doses {
            let dd = &drugs()[d.di];
            if dd.hidden && dd.id != "caffeine" && dd.id != "alcohol" { continue; }
            let p = phase_of(dd, d.t);
            let g = match out.iter_mut().position(|a| a.di == d.di) {
                Some(i) => &mut out[i],
                None => { out.push(Active { id: dd.id, di: d.di, n: 0, lv: 0.0, phase: p.name, u: p.u, t: d.t, total: dd.total() }); out.last_mut().unwrap() }
            };
            g.n += 1; g.lv += p.lv;
            if p.u < g.u { g.u = p.u; g.phase = p.name; g.t = d.t; }
        }
        out
    }
    pub fn update(&mut self, dt: f32) -> Chans {
        self.t += dt;
        let mut ch = Chans::default();
        let add = |ch: &mut Chans, o: &[(usize, f32)], k: f32| { for (i, v) in o { ch.0[*i] += v * k; } };
        for d in &mut self.doses {
            d.t += dt;
            let dd = &drugs()[d.di]; let p = phase_of(dd, d.t);
            if p.lv > 0.0 { add(&mut ch, &dd.ch, p.lv); }
            if p.cu && !dd.cu.is_empty() { add(&mut ch, &dd.cu, p.lv); }
            if p.af > 0.0 && !dd.af.is_empty() { add(&mut ch, &dd.af, p.af); }
        }
        self.doses.retain(|d| d.t < drugs()[d.di].total());
        // non-linear extras that make the stacking feel right
        if ch.g("weed") > 1.8 { let w = ch.g("weed"); ch.add("shadow", 0.25 * (w - 1.8)); } // too much weed → paranoia
        if ch.g("dissoc") > 1.35 { let k = ch.g("dissoc") - 1.35; ch.add("zoom", 0.8 * k); ch.add("tunnel", k); ch.add("muffle", 0.3 * k); ch.0[ci("khole")] = k; } // K-hole
        if ch.g("kal") > 0.9 { ch.0[ci("breakthrough")] = ch.g("kal") - 0.9; } // DMT breakthrough
        if ch.g("alcohol") > 1.4 { let k = ch.g("alcohol") - 1.4; ch.add("roll", 0.12 * k); ch.add("dbl", 0.22 * k); ch.add("blur", 0.1 * k); ch.add("lag", 0.12 * k); ch.add("nod", 0.08 * k); } // properly drunk
        // body
        let b = &mut self.body;
        let hr_t = clamp(72.0 + ch.g("hr"), 48.0, 200.0);
        b.hr += (hr_t - b.hr) * (dt * 0.6).min(1.0);
        b.cool = (b.cool - dt * 0.02).max(0.0);
        let heat = ch.g("temp") * (1.25 - 0.5 * clamp(b.hyd, 0.0, 1.0));
        let temp_t = 36.8 + heat * 1.9 - b.cool * 0.9 - if self.seated { 0.15 * ch.g("temp") } else { 0.0 };
        b.temp += (temp_t - b.temp) * (dt * 0.08).min(1.0);
        b.hyd = clamp(b.hyd - dt * (0.0008 + 0.004 * ch.g("temp") + 0.002 * ch.g("alcohol")), 0.0, 1.2);
        b.munch = clamp(b.munch + dt * 0.012 * ch.g("munch") - dt * 0.004 * ch.g("stim") - dt * 0.006 * ch.g("focus"), 0.0, 1.0);
        let (temp, hr, hyd, munch) = (b.temp, b.hr, b.hyd, b.munch);
        // danger: depressant stacking, MAOI + stimulants/MDMA, overheating, heart. Only alcohol blacks you out.
        self.events.clear();
        let dep = ch.g("sed"); let drunk = ch.g("alcohol");
        let dep_kinds = (ch.g("mem") > 0.3) as i32 + (ch.g("opioid") > 0.3) as i32 + (drunk > 0.3) as i32;
        self.risk = 0.0;
        if dep_kinds >= 2 && dep > 1.1 { self.risk = clamp((dep - 1.1) / 0.6, 0.0, 1.0); self.warn_once("dep", "Your breathing feels slow and shallow. Benzos + opioids/alcohol is a genuinely dangerous mix."); }
        if ch.g("maoi") > 0.2 && (ch.g("music") > 0.2 || ch.g("stim") > 0.3 || ch.g("sero") > 0.2 || ch.g("white") > 0.2) {
            self.warn_once("maoi", "MAOI (ayahuasca) + MDMA, DXM, 5-MeO or stimulants can cause serotonin syndrome or a blood-pressure spike.");
        }
        if ch.g("sero") > 1.3 { self.warn_once("sero", "Stacking DXM, MDMA and 2C-B piles up serotonin: overheating, shaking and confusion are the warning signs."); }
        if ch.g("nausea") > 0.55 { self.warn_once("sick", "Your stomach turns. Nausea on the come-up is normal for this one, and it passes."); }
        if temp > 39.2 { self.warn_once("hot", "You're overheating. Sit down, sip some water, cool off."); }
        if hr > 160.0 { self.warn_once("hr", "Your heart is hammering. Stacking stimulants does that."); }
        self.drunk = drunk;
        if drunk > 1.6 { self.warn_once("tipsy", "You're getting properly drunk. Water between drinks helps."); }
        if drunk > 3.2 { self.warn_once("wasted", "The room is spinning. One more and the night stops being recorded."); }
        if drunk > BLACKOUT_DRINKS { self.events.push(Ev::Blackout("Too many drinks too fast. Alcohol shuts off the part of your brain that writes memories, so the night just isn't there.")); }
        if hyd < 0.2 { self.warn_once("dry", "Mouth like sandpaper. Have some water (sips, not litres)."); }
        if munch > 0.7 { self.warn_once("munch", "You could REALLY go for some snacks."); }
        self.ch = ch;
        ch
    }
    /// the strongest thing in your system right now, and what you'd be thinking about
    pub fn thought(&self) -> Option<(&'static str, &'static str)> {
        let mut best: Option<(&'static str, &'static [&'static str])> = None; let mut bl = 0.0;
        for d in &self.doses {
            let dd = &drugs()[d.di]; let p = phase_of(dd, d.t);
            let Some(th) = thoughts(dd.id) else { continue };
            let stage = if p.name == "come-up" || (p.name == "waiting" && d.t > dd.d * 0.4) { 1 } else if p.name == "peak" { 2 } else if p.name == "comedown" || p.name == "after" { 3 } else { 0 };
            let lv = match stage { 1 => 0.5 + p.lv * 0.4, 2 => 1.0, 3 => 0.4, _ => 0.0 };
            let list = match stage { 1 => th.0, 2 => th.1, 3 => th.2, _ => &[] };
            if stage > 0 && !list.is_empty() && lv > bl { bl = lv; best = Some((dd.id, list)); }
        }
        let (id, list) = best?;
        Some((id, list[((rnd() * list.len() as f32) as usize).min(list.len() - 1)]))
    }
    fn warn_once(&mut self, k: &'static str, msg: &'static str) {
        let ok = match self.warn.get(k) { None => true, Some(t) => self.t - t > 40.0 };
        if ok { self.warn.insert(k, self.t); self.events.push(Ev::Warn(msg)); }
    }
}

// ---------------------------------------------------------------- post-processing shader
pub const POST_FS: &str = "#version 300 es
precision highp float;
in vec2 vUv; out vec4 o;
uniform sampler2D uScene; uniform sampler2D uPrev; uniform vec2 uRes; uniform float uT;
uniform float uWarp, uTrace, uGeoL, uGeoO, uKal, uSat, uHue, uBloom, uBlur, uSharp, uDouble, uZoom, uTunnel, uNod, uJit, uFold, uWah;
uniform float uPulse, uHR, uGrey, uShadow, uDark, uSafe, uBreak, uChroma, uWhite;
uniform vec3 uTint;
float h21(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float n2(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.0-2.0*f);
  return mix(mix(h21(i), h21(i+vec2(1,0)), f.x), mix(h21(i+vec2(0,1)), h21(i+vec2(1,1)), f.x), f.y); }
float fbm(vec2 p){ float a = 0.5, s = 0.0; for (int i = 0; i < 4; i++) { s += a * n2(p); p *= 2.03; a *= 0.5; } return s; }
vec3 hue(vec3 c, float a){ const vec3 k = vec3(0.57735); float ca = cos(a); return c*ca + cross(k, c)*sin(a) + k*dot(k, c)*(1.0-ca); }
void main(){
  vec2 uv = vUv; float asp = uRes.x / uRes.y; vec2 px = 1.0 / uRes;
  if (uFold > 0.0) {
    float N = 7.0, s = floor(uv.x * N), lx = fract(uv.x * N);
    uv.y += uFold * 0.09 * sin(uT * 0.6 + s * 0.9) * (lx - 0.5) * 2.0;
    uv.x += uFold * 0.14 * sin(uT * 0.35) * uv.x * (1.0 - uv.x) * 4.0;
    uv.x = mix(uv.x, (s + pow(lx, 1.0 + uFold * 1.5)) / N, clamp(uFold, 0.0, 1.0) * 0.6);
  }
  if (uKal > 0.0) {
    vec2 c = (uv - 0.5) * vec2(asp, 1.0); float r = length(c), a = atan(c.y, c.x) + uT * 0.15 * uKal;
    float seg = 6.2831853 / 8.0; a = mod(a, seg); a = abs(a - seg * 0.5);
    vec2 k = vec2(cos(a), sin(a)) * r * (1.0 + 0.15 * sin(r * 10.0 - uT * 2.0) * uKal);
    uv = mix(uv, k / vec2(asp, 1.0) + 0.5, clamp(uKal, 0.0, 1.0));
  }
  uv = (uv - 0.5) * (1.0 + uZoom * 0.9) + 0.5;
  if (uWarp > 0.0) {
    float br = 0.65 + 0.35 * sin(uT * 0.9); vec2 q = uv * vec2(asp, 1.0) * 3.0;
    uv += uWarp * 0.012 * br * vec2(fbm(q + uT * 0.25) - 0.5, fbm(q + 7.3 - uT * 0.2) - 0.5) * 2.0;
  }
  if (uWah > 0.0) uv = (uv - 0.5) * (1.0 + uWah * 0.014 * sin(uT * 6.2831853 * 3.2)) + 0.5;
  if (uJit > 0.0) uv += uJit * 0.0028 * (vec2(h21(vec2(floor(uT * 30.0), 1.0)), h21(vec2(floor(uT * 30.0), 2.0))) - 0.5);
  vec2 ed = min(uv, 1.0 - uv); float inside = smoothstep(-0.02, 0.06, min(ed.x, ed.y));
  uv = clamp(uv, 0.001, 0.999);
  vec3 c = texture(uScene, uv).rgb;
  if (uChroma > 0.0) { vec2 dir = (uv - 0.5) * uChroma * (0.022 + 0.006 * sin(uT * 1.7)); c.r = texture(uScene, clamp(uv + dir, 0.001, 0.999)).r; c.b = texture(uScene, clamp(uv - dir, 0.001, 0.999)).b; }
  if (uDouble > 0.0) { vec2 off = vec2(0.018 + 0.01 * sin(uT * 0.7), 0.004 * sin(uT * 0.5)) * uDouble; c = mix(c, texture(uScene, uv + off).rgb, 0.45 * min(uDouble, 1.0)); }
  if (uBlur > 0.0 || uSharp > 0.0) {
    vec3 b = vec3(0.0); float R = 1.5 + uBlur * 6.0;
    for (int i = 0; i < 8; i++) { float a = float(i) * 0.785398; b += texture(uScene, uv + vec2(cos(a), sin(a)) * px * R).rgb; }
    b /= 8.0; c = mix(c, b, clamp(uBlur, 0.0, 1.0) * 0.85); c += (c - b) * uSharp * 1.4;
  }
  if (uBloom > 0.0) {
    vec3 g = vec3(0.0);
    for (int i = 0; i < 12; i++) { float a = float(i) * 0.5236; float r = (i % 2 == 0) ? 10.0 : 24.0; g += max(texture(uScene, uv + vec2(cos(a), sin(a)) * px * r).rgb - 0.45, 0.0); }
    c += g / 12.0 * uBloom * 2.2;
  }
  float l = dot(c, vec3(0.299, 0.587, 0.114));
  c = mix(vec3(l), c, 1.0 + uSat); c = hue(c, uHue); c *= uTint;
  vec2 sp = (vUv - 0.5) * vec2(asp, 1.0);
  if (uGeoL > 0.0) {
    float rot = uT * 0.05; vec2 p = mat2(cos(rot), -sin(rot), sin(rot), cos(rot)) * sp * (22.0 + 4.0 * sin(uT * 0.2));
    vec2 r = vec2(1.0, 1.732), h = r * 0.5; vec2 a = mod(p, r) - h, b = mod(p - h, r) - h; vec2 gv = dot(a, a) < dot(b, b) ? a : b;
    float e = 0.5 - max(abs(gv.x), dot(abs(gv), normalize(vec2(1.0, 1.732))));
    vec3 gc = 0.5 + 0.5 * cos(6.2831853 * (vec3(0.0, 0.33, 0.67) + l * 1.5 + uT * 0.1 * uSafe));
    c += gc * smoothstep(0.06, 0.0, e) * uGeoL * 0.35 * (0.4 + l);
  }
  if (uGeoO > 0.0) {
    vec2 q = sp * 3.0; float f = fbm(q + fbm(q * 1.7 + uT * 0.12) * 2.0);
    float band = 0.5 + 0.5 * sin(f * 28.0 + uT * 0.8);
    vec3 gc = 0.5 + 0.5 * cos(6.2831853 * (vec3(0.1, 0.4, 0.7) + f + uT * 0.05));
    c = mix(c, c * (0.55 + 0.9 * gc) + gc * 0.06, clamp(uGeoO, 0.0, 1.0) * (0.35 + 0.65 * band) * 0.75);
  }
  if (uKal > 0.15) {
    float r = length(sp), a = atan(sp.y, sp.x);
    float petals = 0.5 + 0.5 * cos(a * 12.0 + sin(r * 14.0 - uT * 3.0 * uSafe) * 2.0), rings = 0.5 + 0.5 * sin(r * 40.0 - uT * 5.0 * uSafe);
    vec3 gc = 0.5 + 0.5 * cos(6.2831853 * (vec3(0.0, 0.33, 0.67) + r * 2.0 - uT * 0.3 * uSafe));
    c = mix(c, gc * (0.6 + 0.8 * petals * rings), clamp(uKal - 0.15, 0.0, 1.0) * 0.55 + uBreak * 0.3);
  }
  c *= mix(1.0, inside, 0.92);
  c = mix(c, texture(uPrev, vUv).rgb, clamp(uTrace, 0.0, 0.92) * 0.85);
  float v = length(sp);
  if (uPulse > 0.0) {
    float ph = fract(uT * uHR / 60.0); float beat = exp(-ph * 14.0) + 0.6 * exp(-max(ph - 0.18, 0.0) * 16.0) * step(0.18, ph);
    beat *= uSafe; c *= 1.0 - uPulse * beat * 0.25 * smoothstep(0.2, 0.9, v); c.r += uPulse * beat * 0.08 * smoothstep(0.3, 0.9, v);
  }
  if (uGrey > 0.0) { float g = dot(c, vec3(0.333)); c = mix(c, vec3(g) * 0.6, uGrey * (0.6 + 0.4 * sin(uT * 2.0))); }
  if (uShadow > 0.0) {
    float edge = smoothstep(0.32, 0.62, abs(vUv.x - 0.5));
    float side = vUv.x < 0.5 ? 0.07 : 0.93, on = step(0.55, n2(vec2(uT * 0.9, side * 9.0)));
    float fig = smoothstep(0.5, 0.15, length((vUv - vec2(side, 0.42 + 0.06 * sin(uT * 0.7))) * vec2(5.5, 1.5)));
    c *= 1.0 - uShadow * (edge * 0.45 + fig * on * 0.85);
  }
  c *= mix(1.0, smoothstep(0.95, 0.2 - uTunnel * 0.15, v * 1.1), 0.35 + clamp(uTunnel, 0.0, 1.0) * 0.6);
  if (uNod > 0.0) { float lid = clamp(uNod, 0.0, 1.0) * (0.55 + 0.45 * sin(uT * 0.7)) * 0.52; c *= 1.0 - smoothstep(0.5 - lid - 0.05, 0.5 - lid, abs(vUv.y - 0.5)); }
  if (uWhite > 0.0) {
    float wv = clamp(uWhite, 0.0, 1.0), pul = 0.9 + 0.1 * sin(uT * 1.1);
    vec3 wc = vec3(1.0, 0.985, 0.95) * pul + 0.03 * vec3(sin(v * 9.0 - uT), sin(v * 9.0 - uT + 2.0), sin(v * 9.0 - uT + 4.0)) * uSafe;
    c = mix(c, wc, wv * (0.55 + 0.45 * smoothstep(0.85, 0.05, v * (1.6 - wv))));
  }
  c *= 1.0 - clamp(uDark, 0.0, 1.0);
  c += (h21(vUv * uRes + fract(uT)) - 0.5) * 0.025;
  o = vec4(c, 1.0);
}";
pub const POST_U: &[&str] = &["uScene", "uPrev", "uRes", "uT", "uWarp", "uTrace", "uGeoL", "uGeoO", "uKal", "uSat", "uHue", "uBloom", "uBlur", "uSharp", "uDouble",
    "uZoom", "uTunnel", "uNod", "uJit", "uFold", "uWah", "uPulse", "uHR", "uGrey", "uShadow", "uDark", "uSafe", "uBreak", "uChroma", "uWhite", "uTint"];

/// channel values → shader uniforms. vis = visual intensity 0..1, safe = reduced flashing
pub fn uniforms(ch: &Chans, t: f32, vis: f32, safe: bool) -> (Vec<(&'static str, f32)>, [f32; 3]) {
    let g = |k: &str| ch.g(k);
    let v = |k: &str, m: f32| clamp(g(k) * vis, 0.0, m);
    let mut tint = [1.0f32, 1.0, 1.0];
    let mut tw = |k: &str, r: f32, gg: f32, b: f32| { let a = v(k, 1.2); tint[0] += r * a; tint[1] += gg * a; tint[2] += b * a; };
    tw("warm", 0.12, 0.03, -0.12); tw("purple", 0.1, -0.14, 0.18); tw("red", 0.18, -0.1, -0.1); tw("cool", -0.06, 0.0, 0.09);
    tw("nausea", -0.05, 0.07, -0.08); tw("fairy", -0.08, 0.14, -0.1);
    let hue_speed = if safe { 0.08 } else { 0.25 };
    let u = vec![
        ("uWarp", v("warp", 1.5)), ("uTrace", v("trace", 0.92)), ("uGeoL", v("geoL", 1.5)), ("uGeoO", v("geoO", 1.5)), ("uKal", v("kal", 1.5)),
        ("uSat", clamp(g("sat") * vis, -0.8, 1.4)), ("uHue", v("hue", 1.5) * 2.2 * (t * hue_speed).sin()), ("uBloom", v("bloom", 1.5)),
        ("uBlur", v("blur", 1.0)), ("uSharp", v("sharp", 1.0)), ("uDouble", v("dbl", 1.5)), ("uZoom", v("zoom", 1.2)), ("uTunnel", v("tunnel", 1.5)),
        ("uNod", clamp(g("nod"), 0.0, 1.0)), ("uJit", v("jit", 1.5) * if safe { 0.4 } else { 1.0 }), ("uFold", v("fold", 1.5)), ("uWah", v("wah", 1.5)),
        ("uPulse", v("pulse", 1.5)), ("uGrey", v("grey", 0.9)), ("uShadow", v("shadow", 1.0)), ("uBreak", v("breakthrough", 1.0)),
        ("uSafe", if safe { 0.35 } else { 1.0 }), ("uChroma", v("chroma", 1.2)), ("uWhite", clamp(g("white"), 0.0, 1.2) * (0.5 + 0.5 * vis)),
    ];
    (u, tint)
}
