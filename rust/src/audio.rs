// HIGH OFFICE — audio: a small software synth on cpal that ports the WebAudio SFX and the four music
// tracks from js/ui.js. Every sound is built from oscillator and filtered-noise voices with
// WebAudio-style automation envelopes; music is sequenced sample-accurately inside the audio callback.
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::{Mutex, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

const MASTER: f32 = 0.6;
const SFX_BUS: f32 = 0.85;
const MUSIC_BUS: f32 = 0.34;

// ---------------------------------------------------------------- automation envelopes
#[derive(Clone, Copy, PartialEq)]
enum K { Set, Lin, Exp }
#[derive(Clone, Default)]
struct Env { pts: Vec<(f64, f32, K)>, i: usize }
impl Env {
    fn new(t: f64, v: f32) -> Env { Env { pts: vec![(t, v, K::Set)], i: 0 } }
    fn set(mut self, t: f64, v: f32) -> Env { self.pts.push((t, v, K::Set)); self }
    fn lin(mut self, t: f64, v: f32) -> Env { self.pts.push((t, v, K::Lin)); self }
    fn exp(mut self, t: f64, v: f32) -> Env { self.pts.push((t, v.max(1e-5), K::Exp)); self }
    /// value at time t (t only moves forward, so a cursor keeps this O(1))
    fn at(&mut self, t: f64) -> f32 {
        let p = &self.pts;
        while self.i + 1 < p.len() && t >= p[self.i + 1].0 { self.i += 1; }
        let (t0, v0, _) = p[self.i];
        if t < t0 { return v0; }
        if self.i + 1 >= p.len() { return v0; }
        let (t1, v1, k) = p[self.i + 1];
        let f = if t1 > t0 { ((t - t0) / (t1 - t0)) as f32 } else { 1.0 };
        match k {
            K::Set => v0,
            K::Lin => v0 + (v1 - v0) * f,
            K::Exp => if v0 > 0.0 && v1 > 0.0 { v0 * (v1 / v0).powf(f) } else { v0 + (v1 - v0) * f },
        }
    }
}

// ---------------------------------------------------------------- biquad (RBJ, WebAudio conventions)
#[derive(Clone, Copy, PartialEq)]
enum FK { Low, High, Band }
#[derive(Clone)]
struct Filt { kind: FK, freq: Env, q: f32, b: [f32; 5], z: [f32; 4], last_f: f32, cnt: u32 }
impl Filt {
    fn new(kind: FK, freq: Env, q: f32) -> Filt { Filt { kind, freq, q, b: [1.0, 0.0, 0.0, 0.0, 0.0], z: [0.0; 4], last_f: -1.0, cnt: 0 } }
    fn coefs(&mut self, f: f32, sr: f32) {
        let f = f.clamp(10.0, sr * 0.49);
        let w0 = 2.0 * std::f32::consts::PI * f / sr;
        let (s, c) = w0.sin_cos();
        let (b0, b1, b2, a0, a1, a2);
        match self.kind {
            FK::Low | FK::High => {
                let alpha = s / (2.0 * 10f32.powf(self.q / 20.0)); // lowpass/highpass Q is in dB in WebAudio
                a0 = 1.0 + alpha; a1 = -2.0 * c; a2 = 1.0 - alpha;
                if self.kind == FK::Low { b0 = (1.0 - c) / 2.0; b1 = 1.0 - c; b2 = (1.0 - c) / 2.0; }
                else { b0 = (1.0 + c) / 2.0; b1 = -(1.0 + c); b2 = (1.0 + c) / 2.0; }
            }
            FK::Band => {
                let alpha = s / (2.0 * self.q.max(0.0001));
                a0 = 1.0 + alpha; a1 = -2.0 * c; a2 = 1.0 - alpha;
                b0 = alpha; b1 = 0.0; b2 = -alpha;
            }
        }
        self.b = [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0];
    }
    fn run(&mut self, x: f32, t: f64, sr: f32) -> f32 {
        if self.cnt == 0 {
            let f = self.freq.at(t);
            if (f - self.last_f).abs() > 0.01 { self.coefs(f, sr); self.last_f = f; }
        }
        self.cnt = (self.cnt + 1) % 16;
        let b = self.b;
        let y = b[0] * x + b[1] * self.z[0] + b[2] * self.z[1] - b[3] * self.z[2] - b[4] * self.z[3];
        self.z[1] = self.z[0]; self.z[0] = x; self.z[3] = self.z[2]; self.z[2] = y;
        if !y.is_finite() { self.z = [0.0; 4]; return 0.0; }
        y
    }
}

// ---------------------------------------------------------------- voices
#[derive(Clone, Copy, PartialEq)]
enum Wave { Sine, Square, Saw, Tri, Noise }
#[derive(Clone)]
struct Voice {
    wave: Wave, start: f64, stop: f64, freq: Env, detune: f32, lfo: Option<(f32, f32)>,
    gain: Env, filt: Option<Filt>, filt2: Option<Filt>, ph: f64, lfo_ph: f64, music: Option<u32>,
}

/// One-pole-free PolyBLEP correction for the discontinuities of saw / square.
fn blep(t: f64, dt: f64) -> f64 {
    if t < dt { let t = t / dt; t + t - t * t - 1.0 }
    else if t > 1.0 - dt { let t = (t - 1.0) / dt; t * t + t + t + 1.0 }
    else { 0.0 }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

struct Music { track: Option<&'static str>, mgen: u32, step: u64, next_t: f64, start_t: f64, fading: Vec<(u32, f64)> }

struct Engine {
    sr: f32, time: f64, voices: Vec<Voice>, rng: Rng, muted: bool, master: f32, last: HashMap<&'static str, f64>,
    music: Music, want: Option<&'static str>, comp_env: f32,
    // the "current output" a def writes into: SFX or a music generation, and a filter shared by a chord
    out: Option<u32>, group: Option<Filt>,
    garage: Option<Box<GarageFx>>,
}

// ---------------------------------------------------------------- the garage (port of js/garage/audio.js)
/// Music generation id used for the garage jukebox.
const GARAGE_GEN: u32 = u32::MAX;
pub const STATIONS: [&str; 5] = ["LO-FI 4AM", "WAREHOUSE HOUSE", "DEEP AMBIENT", "OFF", "YOUR BEAT"];
/// The beat machine: seven tracks of sixteen steps (0 = silent, more = which note) and a speed.
pub const TRACKS: [&str; 7] = ["KICK", "SNARE", "CLAP", "HAT", "BASS", "KEYS", "LEAD"];
#[derive(Clone, Copy, PartialEq)]
pub struct Beat { pub on: [[u8; 16]; 7], pub bpm: f32 }
impl Default for Beat { fn default() -> Self { Beat { on: [[0; 16]; 7], bpm: 96.0 } } }
/// Plain biquad with directly-set coefficients (for the always-on FX chain and ambience).
#[derive(Clone, Default)]
struct Bq { b: [f32; 5], z: [f32; 4] }
impl Bq {
    fn set(&mut self, kind: FK, f: f32, q: f32, sr: f32) {
        let mut tmp = Filt::new(kind, Env::new(0.0, f), q);
        tmp.coefs(f, sr);
        self.b = tmp.b;
    }
    fn run(&mut self, x: f32) -> f32 {
        let b = self.b;
        let y = b[0] * x + b[1] * self.z[0] + b[2] * self.z[1] - b[3] * self.z[2] - b[4] * self.z[3];
        self.z[1] = self.z[0]; self.z[0] = x; self.z[3] = self.z[2]; self.z[2] = y;
        if !y.is_finite() { self.z = [0.0; 4]; return 0.0; }
        y
    }
}
/// A small Schroeder/Freeverb-style room (stands in for the browser's 2.8 s convolution impulse).
struct Verb { combs: Vec<(Vec<f32>, usize, f32)>, aps: Vec<(Vec<f32>, usize)> }
impl Verb {
    fn new(sr: f32) -> Verb {
        let k = sr / 44100.0;
        Verb {
            combs: [1557usize, 1617, 1491, 1422, 1277, 1356].iter().map(|d| (vec![0.0; ((*d as f32) * k) as usize + 1], 0usize, 0.0f32)).collect(),
            aps: [556usize, 441, 341].iter().map(|d| (vec![0.0; ((*d as f32) * k) as usize + 1], 0usize)).collect(),
        }
    }
    fn run(&mut self, x: f32) -> f32 {
        let mut s = 0.0;
        for (buf, i, lp) in self.combs.iter_mut() {
            let y = buf[*i];
            *lp = y * 0.75 + *lp * 0.25; // damping
            buf[*i] = x + *lp * 0.86;
            *i = (*i + 1) % buf.len();
            s += y;
        }
        let mut y = s * 0.12;
        for (buf, i) in self.aps.iter_mut() {
            let b = buf[*i];
            let o = -y + b;
            buf[*i] = y + b * 0.5;
            *i = (*i + 1) % buf.len();
            y = o;
        }
        y
    }
}
struct GarageFx {
    station: usize, step: u64, next_t: f64, tempo: f64, detune: f32, boost: f32,
    hb_on: f32, hb_bpm: f32, hb_next: f64,
    lp_t: f32, lp: f32, wah_t: f32, wah: f32, wet_t: f32, wet: f32, lfo: f64, mus_t: f32, mus: f32,
    beat: Beat, mot: (f32, f32), mot_now: (f32, f32), mot_ph: f64, mot_f: Bq,
    lpf: Bq, lp_cnt: u32, amb_f: Bq, buzz_f: Bq, hum_ph: f64, buzz_ph: f64, verb: Verb,
}
impl GarageFx {
    fn new(sr: f32, now: f64, station: usize) -> GarageFx {
        let mut amb_f = Bq::default(); amb_f.set(FK::Low, 260.0, 1.0, sr);
        let mut buzz_f = Bq::default(); buzz_f.set(FK::Band, 2400.0, 6.0, sr);
        let mut lpf = Bq::default(); lpf.set(FK::Low, 20000.0, 0.7, sr);
        let mut mot_f = Bq::default(); mot_f.set(FK::Low, 420.0, 0.9, sr);
        GarageFx { beat: Beat::default(), mot: (60.0, 0.0), mot_now: (60.0, 0.0), mot_ph: 0.0, mot_f, station, step: 0, next_t: now + 0.1, tempo: 1.0, detune: 0.0, boost: 0.0, hb_on: 0.0, hb_bpm: 72.0, hb_next: 0.0,
            lp_t: 20000.0, lp: 20000.0, wah_t: 0.0, wah: 0.0, wet_t: 0.12, wet: 0.12, lfo: 0.0, mus_t: 0.32, mus: 0.32,
            lpf, lp_cnt: 0, amb_f, buzz_f, hum_ph: 0.0, buzz_ph: 0.0, verb: Verb::new(sr) }
    }
}

fn mtof(m: f32) -> f32 { 440.0 * 2f32.powf((m - 69.0) / 12.0) }

impl Engine {
    fn rnd(&mut self) -> f32 { self.rng.next() }
    fn push(&mut self, mut v: Voice) {
        v.music = self.out;
        if v.filt.is_none() { v.filt = self.group.clone(); } else if self.group.is_some() { v.filt2 = self.group.clone(); }
        if self.voices.len() < 400 { self.voices.push(v); }
    }
    // tone(type, f0, f1, t, dur, vol, out, {glide, detune, a})
    fn tone_o(&mut self, w: Wave, f0: f32, f1: f32, t: f64, dur: f64, vol: f32, glide: f64, detune: f32, a: f64) {
        let end = t + dur.max(a + 0.01);
        let mut fr = Env::new(t, f0.max(1.0));
        if f1 > 0.0 && f1 != f0 { fr = fr.exp(t + dur * glide, f1.max(1.0)); }
        let g = Env::new(t, 0.0001).lin(t + a, vol.max(0.0002)).exp(end, 0.0001);
        self.push(Voice { wave: w, start: t, stop: end + 0.05, freq: fr, detune, lfo: None, gain: g, filt: None, filt2: None, ph: 0.0, lfo_ph: 0.0, music: None });
    }
    fn tone(&mut self, w: Wave, f0: f32, f1: f32, t: f64, dur: f64, vol: f32) { self.tone_o(w, f0, f1, t, dur, vol, 1.0, 0.0, 0.004); }
    // noise({t, dur, vol, type, f0, f1, Q, a, swell})
    fn noise_o(&mut self, t: f64, dur: f64, vol: f32, kind: FK, f0: f32, f1: f32, q: f32, a: f64, swell: bool) {
        let vol = vol.max(0.0002);
        let mut fr = Env::new(t, f0);
        if f1 > 0.0 { fr = fr.exp(t + dur, f1); }
        let g = if swell { Env::new(t, 0.0001).lin(t + dur * 0.85, vol).lin(t + dur, 0.0001) }
            else { Env::new(t, 0.0001).lin(t + a, vol).exp(t + dur.max(a + 0.005), 0.0001) };
        self.push(Voice { wave: Wave::Noise, start: t, stop: t + dur + 0.05, freq: Env::new(t, 0.0), detune: 0.0, lfo: None, gain: g,
            filt: Some(Filt::new(kind, fr, q)), filt2: None, ph: 0.0, lfo_ph: 0.0, music: None });
    }
    fn noise(&mut self, t: f64, dur: f64, vol: f32, kind: FK, f0: f32) { self.noise_o(t, dur, vol, kind, f0, 0.0, 0.8, 0.002, false); }
    fn woozy(&mut self, t: f64, f0: f32, f1: f32, dur: f64, vol: f32) {
        let g = Env::new(t, 0.0001).lin(t + 0.08, vol).set(t + dur * 0.6, vol).exp(t + dur, 0.0001);
        self.push(Voice { wave: Wave::Tri, start: t, stop: t + dur + 0.05, freq: Env::new(t, f0).exp(t + dur, f1), detune: 0.0,
            lfo: Some((5.5, f0 * 0.025)), gain: g, filt: None, filt2: None, ph: 0.0, lfo_ph: 0.0, music: None });
    }
    fn pad_voice(&mut self, w: Wave, m: f32, t: f64, dur: f64, v: f32) {
        let det = (self.rnd() * 2.0 - 1.0) * 10.0;
        let g = Env::new(t, 0.0001).lin(t + dur * 0.25, v).set(t + dur * 0.7, v).lin(t + dur, 0.0001);
        self.push(Voice { wave: w, start: t, stop: t + dur + 0.05, freq: Env::new(t, mtof(m)), detune: det, lfo: None, gain: g,
            filt: None, filt2: None, ph: 0.0, lfo_ph: 0.0, music: None });
    }

    // ---------------------------------------------------------------- SFX
    fn sfx(&mut self, name: &str, t: f64) {
        use FK::*; use Wave::*;
        match name {
            "hit" => { self.noise_o(t, 0.09, 0.7, Low, 2200.0, 500.0, 0.8, 0.002, false); self.tone(Sine, 180.0, 55.0, t, 0.13, 0.8); self.tone(Square, 90.0, 60.0, t, 0.05, 0.12); }
            "heavy" => { self.noise_o(t, 0.18, 0.9, Low, 1600.0, 200.0, 0.8, 0.002, false); self.tone(Sine, 140.0, 38.0, t, 0.28, 1.0); self.tone(Saw, 70.0, 40.0, t, 0.12, 0.2); }
            "block" => {
                self.tone(Square, 820.0, 760.0, t, 0.07, 0.16); self.tone(Square, 1230.0, 1100.0, t, 0.09, 0.1);
                self.noise(t, 0.06, 0.4, High, 2500.0); self.tone(Tri, 2400.0, 2300.0, t, 0.15, 0.07);
            }
            "whiff" => self.noise_o(t, 0.14, 0.3, Band, 500.0, 2200.0, 1.5, 0.03, false),
            "jump" => { self.tone(Tri, 240.0, 560.0, t, 0.13, 0.2); self.noise(t, 0.06, 0.1, High, 1500.0); }
            "land" => { self.tone(Sine, 100.0, 48.0, t, 0.1, 0.45); self.noise(t, 0.07, 0.25, Low, 500.0); }
            "ko" => {
                self.tone(Sine, 90.0, 28.0, t, 1.1, 1.0); self.noise_o(t, 0.9, 0.7, Low, 600.0, 80.0, 0.8, 0.002, false);
                self.tone(Saw, 55.0, 30.0, t, 0.5, 0.22); self.noise(t, 0.05, 0.6, High, 1500.0);
            }
            "round" => {
                self.tone(Sine, 220.0, 218.0, t, 1.3, 0.4); self.tone(Sine, 331.0, 329.0, t, 1.0, 0.25);
                self.tone(Tri, 660.0, 655.0, t, 0.6, 0.12); self.noise_o(t, 0.3, 0.15, Band, 3000.0, 0.0, 0.8, 0.002, false);
            }
            "fight" => {
                for m in [57.0, 64.0, 69.0, 73.0] { self.tone_o(Saw, mtof(m) * 0.75, mtof(m), t, 0.55, 0.08, 0.2, 0.0, 0.02); }
                self.noise(t, 0.7, 0.3, High, 4000.0); self.tone(Sine, 120.0, 40.0, t, 0.4, 0.8);
            }
            "special" => {
                self.noise_o(t, 0.3, 0.4, Band, 400.0, 3000.0, 2.0, 0.05, false);
                self.tone(Saw, 300.0, 900.0, t, 0.25, 0.1); self.tone(Sine, 600.0, 1200.0, t, 0.2, 0.14);
            }
            "super" => {
                self.noise_o(t, 0.9, 0.5, Band, 200.0, 4000.0, 1.2, 0.002, true);
                for k in [0.0, 4.0, 7.0] { self.tone_o(Saw, mtof(45.0 + k), mtof(57.0 + k), t, 0.9, 0.08, 1.0, 0.0, 0.05); }
                self.tone(Sine, 80.0, 30.0, t + 0.85, 0.6, 0.9);
            }
            "confirm" => { self.tone(Square, 660.0, 660.0, t, 0.06, 0.1); self.tone(Square, 990.0, 990.0, t + 0.06, 0.09, 0.1); }
            "back" => { self.tone(Square, 520.0, 520.0, t, 0.06, 0.09); self.tone(Square, 350.0, 350.0, t + 0.06, 0.09, 0.09); }
            "bubble" => {
                for i in 0..14 {
                    let tt = t + i as f64 * 0.045 + self.rnd() as f64 * 0.02; let f = 220.0 + self.rnd() * 380.0;
                    let (d, v) = (0.05 + self.rnd() as f64 * 0.03, 0.16 + self.rnd() * 0.12);
                    self.tone(Sine, f, f * 1.9, tt, d, v);
                }
                self.noise(t, 0.7, 0.12, Low, 500.0);
            }
            "lighter" => {
                self.noise(t, 0.012, 0.8, High, 3500.0); self.noise(t + 0.07, 0.012, 0.7, High, 3500.0);
                self.tone(Square, 3000.0, 2500.0, t, 0.012, 0.08);
                self.noise_o(t + 0.09, 0.55, 0.22, Band, 2600.0, 0.0, 0.7, 0.04, false);
                self.noise_o(t + 0.09, 0.5, 0.15, Low, 400.0, 0.0, 0.8, 0.05, false);
            }
            "inhale" => self.noise_o(t, 1.0, 0.5, Band, 700.0, 1700.0, 1.2, 0.002, true),
            "cough" => for i in 0..3 {
                let tt = t + i as f64 * 0.2 + self.rnd() as f64 * 0.04;
                let f = 600.0 + self.rnd() * 300.0;
                self.noise_o(tt, 0.13, 0.6, Band, f, 0.0, 1.4, 0.008, false);
                let f2 = 170.0 + self.rnd() * 40.0;
                self.tone(Saw, f2, 120.0, tt, 0.1, 0.07);
            },
            "cheer" => {
                self.noise_o(t, 1.6, 0.35, Band, 1100.0, 0.0, 0.6, 0.25, false);
                self.noise_o(t, 1.4, 0.2, Band, 2200.0, 0.0, 0.9, 0.3, false);
                for _ in 0..10 {
                    let tt = t + self.rnd() as f64 * 1.2; let f = 600.0 + self.rnd() * 900.0;
                    let f1 = f * (0.9 + self.rnd() * 0.4); let d = 0.12 + self.rnd() as f64 * 0.2;
                    self.tone(Tri, f, f1, tt, d, 0.03);
                }
                for _ in 0..14 { let tt = t + self.rnd() as f64 * 1.3; self.noise_o(tt, 0.02, 0.12, Band, 1500.0, 0.0, 1.0, 0.002, false); }
            }
            "greenout" => {
                for (i, m) in [64.0, 67.0, 71.0, 74.0].iter().enumerate() { self.woozy(t + i as f64 * 0.05, mtof(*m), mtof(m - 14.0), 2.2, 0.1); }
                self.noise_o(t, 1.5, 0.15, Low, 800.0, 200.0, 0.8, 0.002, false);
            }
            "parry" => {
                self.tone(Tri, 1800.0, 2600.0, t, 0.12, 0.22); self.tone(Square, 900.0, 1350.0, t, 0.08, 0.1);
                self.noise(t, 0.05, 0.4, High, 4000.0); self.tone(Sine, 3200.0, 3100.0, t + 0.04, 0.3, 0.08);
            }
            "trip" => {
                for (i, m) in [60.0, 63.0, 67.0, 70.0].iter().enumerate() { self.woozy(t + i as f64 * 0.07, mtof(m + 12.0), mtof(m + 5.0), 1.4, 0.07); }
                self.tone_o(Sine, 220.0, 880.0, t, 0.6, 0.08, 0.5, 0.0, 0.004);
            }
            "gulp" => {
                self.tone(Sine, 300.0, 120.0, t, 0.12, 0.35); self.tone(Sine, 260.0, 110.0, t + 0.16, 0.1, 0.25);
                self.tone(Square, 880.0, 1320.0, t + 0.32, 0.08, 0.06);
            }
            "drop" => {
                self.tone(Sine, 1400.0, 380.0, t, 0.35, 0.1);
                self.tone(Sine, 110.0, 50.0, t + 0.33, 0.12, 0.5);
                self.noise(t + 0.33, 0.08, 0.3, Low, 900.0);
            }
            _ => self.tone(Square, 660.0, 660.0, t, 0.05, 0.1), // "select" and anything unknown
        }
    }

    // ---------------------------------------------------------------- instruments
    fn kick(&mut self, t: f64, v: f32) { self.tone_o(Wave::Sine, 155.0, 42.0, t, 0.3, v, 0.42, 0.0, 0.004); self.noise(t, 0.012, v * 0.2, FK::High, 3000.0); }
    fn snare(&mut self, t: f64, v: f32, soft: bool) {
        self.noise_o(t, if soft { 0.14 } else { 0.2 }, v * 0.55, FK::Band, if soft { 1400.0 } else { 1900.0 }, 0.0, 0.7, 0.002, false);
        self.tone(Wave::Tri, 210.0, 150.0, t, 0.09, v * 0.3);
    }
    fn hat(&mut self, t: f64, v: f32, open: bool) { self.noise(t, if open { 0.16 } else { 0.03 }, v, FK::High, 7600.0); }
    fn tom(&mut self, t: f64, v: f32, f: f32) { self.tone(Wave::Sine, f, f * 0.55, t, 0.28, v); }
    fn crackle(&mut self, t: f64) {
        let tt = t + self.rnd() as f64 * 0.1; let d = 0.004 + self.rnd() as f64 * 0.004; let v = 0.04 + self.rnd() * 0.06;
        self.noise(tt, d, v, FK::High, 2500.0);
    }
    fn keys(&mut self, t: f64, notes: &[f32], dur: f64, v: f32) {
        self.group = Some(Filt::new(FK::Low, Env::new(t, 1500.0).exp(t + dur, 700.0), 1.0));
        for (i, m) in notes.iter().enumerate() {
            let f = mtof(*m); let tt = t + i as f64 * 0.012;
            self.tone_o(Wave::Sine, f, f, tt, dur, v, 1.0, 0.0, 0.012);
            self.tone_o(Wave::Tri, f * 2.0, f * 2.0, tt, dur * 0.5, v * 0.18, 1.0, 0.0, 0.005);
        }
        self.group = None;
    }
    fn bass(&mut self, t: f64, m: f32, dur: f64, v: f32, w: Wave, cut: f32, thick: bool) {
        self.group = Some(Filt::new(FK::Low, Env::new(t, cut), 2.0));
        let f = mtof(m);
        self.tone_o(w, f, f, t, dur, v, 1.0, 0.0, 0.006);
        if thick { self.tone_o(w, f, f, t, dur, v * 0.7, 1.0, 12.0, 0.006); }
        self.group = None;
    }
    fn stab(&mut self, t: f64, notes: &[f32], dur: f64, v: f32) {
        self.group = Some(Filt::new(FK::Low, Env::new(t, 2600.0).exp(t + dur, 500.0), 1.0));
        for m in notes { let f = mtof(*m); let d = (self.rnd() * 2.0 - 1.0) * 8.0; self.tone_o(Wave::Saw, f, f, t, dur, v, 1.0, d, 0.004); }
        self.group = None;
    }
    fn pad(&mut self, t: f64, notes: &[f32], dur: f64, v: f32, w: Wave) {
        self.group = Some(Filt::new(FK::Low, Env::new(t, 900.0), 1.0));
        for m in notes { self.pad_voice(w, *m, t, dur, v); }
        self.group = None;
    }
    fn bell(&mut self, t: f64, m: f32, v: f32) { let f = mtof(m); self.tone(Wave::Sine, f, f, t, 1.6, v); self.tone(Wave::Sine, f * 2.76, f * 2.76, t, 0.7, v * 0.4); }
    fn brass(&mut self, t: f64, m: f32, dur: f64, v: f32) {
        let f = mtof(m);
        self.group = Some(Filt::new(FK::Low, Env::new(t, 700.0).lin(t + 0.06, 2600.0).exp(t + dur, 1200.0), 1.0));
        self.tone_o(Wave::Saw, f, f, t, dur, v, 1.0, -7.0, 0.02);
        self.tone_o(Wave::Saw, f, f, t, dur, v, 1.0, 7.0, 0.02);
        self.tone_o(Wave::Square, f / 2.0, f / 2.0, t, dur, v * 0.3, 1.0, 0.0, 0.02);
        self.group = None;
    }

    // ---------------------------------------------------------------- tracks
    fn track_info(name: &str) -> (f64, f64) { match name { "menu" => (84.0, 0.18), "fight" => (132.0, 0.0), "boss" => (140.0, 0.0), _ => (120.0, 0.0) } }
    fn play_step(&mut self, name: &str, s: u64, t: f64, spb: f64) {
        use Wave::*;
        let bar = ((s / 16) % 4) as usize; let st = (s % 16) as i32;
        match name {
            "menu" => {
                const CH: [[f32; 5]; 4] = [[50., 53., 57., 60., 64.], [43., 53., 57., 59., 64.], [48., 52., 55., 59., 62.], [45., 48., 52., 55., 59.]];
                const ROOTS: [f32; 4] = [38., 43., 36., 45.];
                if st == 0 { self.keys(t, &CH[bar], spb * 14.0, 0.07); }
                if st == 10 { self.keys(t, &CH[bar][1..], spb * 5.0, 0.04); }
                if st == 0 { self.bass(t, ROOTS[bar], spb * 8.0, 0.38, Sine, 400.0, false); }
                if st == 10 { self.bass(t, ROOTS[bar], spb * 5.0, 0.3, Sine, 400.0, false); }
                if st == 0 || st == 7 || st == 10 { self.kick(t, if st == 7 { 0.5 } else { 0.8 }); }
                if st == 4 || st == 12 { self.snare(t, 0.42, true); }
                if st % 2 == 0 { self.hat(t, if st % 4 == 0 { 0.14 } else { 0.08 }, false); }
                if self.rnd() < 0.14 { self.crackle(t); }
            }
            "fight" => {
                const ROOTS: [f32; 4] = [45., 41., 43., 40.];
                const CH: [[f32; 3]; 4] = [[57., 60., 64.], [53., 57., 60.], [55., 59., 62.], [52., 55., 59.]];
                if st % 4 == 0 { self.kick(t, 0.95); }
                if st == 4 || st == 12 { self.snare(t, 0.65, false); }
                self.hat(t, if st % 2 == 1 { 0.05 } else { 0.09 }, st % 4 == 2);
                if st % 2 == 0 { self.bass(t, ROOTS[bar] - 12.0 + if st % 4 == 2 { 12.0 } else { 0.0 }, spb * 1.6, 0.3, Saw, 750.0, false); }
                if st == 0 || st == 6 || st == 10 { self.stab(t, &CH[bar], spb * 1.5, 0.05); }
                if bar >= 2 && st % 2 == 0 { let f = mtof(CH[bar][(st / 2 % 3) as usize] + 12.0); self.tone(Square, f, f, t, spb * 1.4, 0.035); }
            }
            "boss" => {
                const ROOTS: [f32; 4] = [40., 41., 40., 38.];
                if matches!(st, 0 | 3 | 6 | 8 | 11 | 14) { self.kick(t, 1.0); }
                if st == 8 { self.snare(t, 0.9, false); }
                if st == 4 && bar % 2 == 1 { self.snare(t, 0.45, false); }
                if st % 2 == 0 { self.hat(t, 0.07, false); }
                if st % 2 == 0 { self.bass(t, ROOTS[bar] - 12.0, spb * 1.8, 0.3, Saw, 420.0, true); }
                if st == 0 {
                    let r = ROOTS[bar];
                    self.pad(t, &[r + 12.0, r + 15.0, r + 19.0, r + 13.0], spb * 16.0, 0.035, Saw);
                    self.bell(t, r + 36.0, 0.05);
                }
                if bar == 3 && st >= 12 { self.tom(t, 0.55, 190.0 - (st - 12) as f32 * 25.0); }
            }
            _ => { // victory fanfare, 2-bar loop
                let st = (s % 32) as i32;
                let mel = match st { 0 => Some((67., 2.)), 2 => Some((72., 2.)), 4 => Some((76., 2.)), 6 => Some((79., 6.)), 12 => Some((76., 2.)),
                    14 => Some((79., 2.)), 16 => Some((77., 4.)), 20 => Some((81., 4.)), 24 => Some((79., 8.)), _ => None };
                if let Some((m, l)) = mel { self.brass(t, m, spb * l, 0.06); }
                if st == 0 { self.pad(t, &[48., 55., 60., 64.], spb * 16.0, 0.04, Tri); }
                if st == 16 { self.pad(t, &[53., 57., 60., 65.], spb * 8.0, 0.04, Tri); }
                if st == 24 { self.pad(t, &[55., 59., 62., 67.], spb * 8.0, 0.04, Tri); }
                if st % 8 == 0 { self.kick(t, 0.8); }
                if st % 8 == 4 { self.snare(t, 0.5, false); }
                if st >= 28 { self.snare(t, 0.2 + (st - 28) as f32 * 0.1, false); }
                if st % 2 == 0 { self.hat(t, 0.07, false); }
                if st % 4 == 0 { self.bass(t, [36., 36., 41., 43.][(st / 8) as usize], spb * 3.0, 0.3, Tri, 800.0, false); }
            }
        }
    }
    fn music_sched(&mut self, until: f64) {
        if self.want != self.music.track {
            let now = self.time;
            let old = self.music.mgen;
            self.music.fading.push((old, now));
            self.music.mgen += 1;
            self.music.track = self.want;
            self.music.step = 0;
            self.music.next_t = now + 0.1;
            self.music.start_t = now;
        }
        let Some(name) = self.music.track else { return };
        let (bpm, swing) = Self::track_info(name);
        let spb = 60.0 / bpm / 4.0;
        if self.music.next_t < self.time - 0.25 { self.music.next_t = self.time + 0.05; }
        let mut guard = 0;
        while self.music.next_t < until && guard < 64 {
            guard += 1;
            let mut t = self.music.next_t;
            if swing > 0.0 && self.music.step % 2 == 1 { t += spb * swing; }
            self.out = Some(self.music.mgen);
            let s = self.music.step;
            self.play_step(name, s, t, spb);
            self.out = None;
            self.music.next_t += spb;
            self.music.step += 1;
        }
    }

    // ---------------------------------------------------------------- garage voices
    fn g_tone(&mut self, t: f64, f: f32, dur: f64, w: Wave, gain: f32, f1: f32, att: f64) {
        let det = self.garage.as_ref().map(|g| g.detune).unwrap_or(0.0);
        self.tone_o(w, f, f1, t, dur, gain, 1.0, det, att);
    }
    fn g_noise(&mut self, t: f64, dur: f64, kind: FK, f0: f32, f1: f32, gain: f32, q: f32) {
        self.noise_o(t, dur, gain, kind, f0, f1, q, (dur / 4.0).min(0.02), false);
    }
    /// breath-like: slow in, slow out
    fn g_swell(&mut self, t: f64, dur: f64, f0: f32, f1: f32, gain: f32) {
        let g = Env::new(t, 0.0).lin(t + dur * 0.4, gain).lin(t + dur, 0.0);
        self.push(Voice { wave: Wave::Noise, start: t, stop: t + dur + 0.05, freq: Env::new(t, 0.0), detune: 0.0, lfo: None, gain: g,
            filt: Some(Filt::new(FK::Band, Env::new(t, f0).lin(t + dur, f1), 0.8)), filt2: None, ph: 0.0, lfo_ph: 0.0, music: None });
    }
    fn g_ep(&mut self, t: f64, m: f32, dur: f64, v: f32) { self.g_tone(t, mtof(m), dur, Wave::Sine, 0.07 * v, 0.0, 0.01); self.g_tone(t, mtof(m) * 2.0, dur * 0.5, Wave::Sine, 0.018 * v, 0.0, 0.005); }
    fn g_kick(&mut self, t: f64, g: f32) { self.g_tone(t, 120.0, 0.35, Wave::Sine, g, 40.0, 0.005); }
    fn g_snare(&mut self, t: f64, g: f32) { self.g_noise(t, 0.18, FK::Band, 1800.0, 1200.0, g, 0.8); self.g_tone(t, 190.0, 0.08, Wave::Tri, g * 0.4, 0.0, 0.005); }
    fn g_hat(&mut self, t: f64, g: f32) { self.g_noise(t, 0.05, FK::High, 8000.0, 0.0, g, 1.0); }
    fn g_step(&mut self, t: f64, s: u64, station: usize, boost: f32) {
        use Wave::*;
        if station == 3 { return; }
        if station == 4 {
            let (on, i) = (self.garage.as_ref().map(|g| g.beat.on).unwrap_or([[0; 16]; 7]), (s % 16) as usize); const ROOT: [f32; 4] = [45.0, 41.0, 48.0, 43.0]; const PENTA: [f32; 6] = [0.0, 3.0, 5.0, 7.0, 10.0, 12.0]; let r = ROOT[(s / 16) as usize % 4];
            if on[0][i] > 0 { self.g_kick(t, 0.46); } if on[1][i] > 0 { self.g_snare(t, 0.17); } if on[2][i] > 0 { for k in 0..3 { self.g_noise(t + k as f64 * 0.011, 0.09, FK::Band, 1500.0, 1200.0, 0.13, 1.4); } }
            if on[3][i] > 0 { if on[3][i] > 1 { self.g_noise(t, 0.22, FK::High, 7500.0, 0.0, 0.06, 1.0); } else { self.g_hat(t, 0.07); } }
            if on[4][i] > 0 { let m = r - 12.0 + [0.0, 7.0, 12.0][(on[4][i] as usize - 1) % 3]; self.g_tone(t, mtof(m), 0.24, Saw, 0.06, 0.0, 0.004); self.g_tone(t, mtof(m), 0.3, Sine, 0.16, 0.0, 0.004); }
            if on[5][i] > 0 { let third = if r == 45.0 { 3.0 } else { 4.0 }; for iv in [0.0, third, 7.0, [10.0, 11.0, 14.0][(on[5][i] as usize - 1) % 3]] { self.g_ep(t, r + 12.0 + iv, 0.8, 0.8); } }
            if on[6][i] > 0 { let m = 69.0 + PENTA[(on[6][i] as usize - 1) % 6]; self.g_tone(t, mtof(m), 0.2, Square, 0.028, 0.0, 0.004); self.g_tone(t + 0.18, mtof(m), 0.2, Square, 0.010, 0.0, 0.004); }
            return;
        }
        let bar = (s / 16) as usize; let b = (s % 16) as i32; let v = 1.0 + boost * 0.6;
        match station {
            0 => {
                const LOFI: [[f32; 5]; 4] = [[50., 53., 57., 60., 64.], [43., 47., 53., 57., 64.], [48., 52., 55., 59., 62.], [45., 48., 52., 55., 59.]];
                let ch = LOFI[bar % 4];
                if b == 0 { for (i, m) in ch.iter().enumerate() { self.g_ep(t + i as f64 * 0.012, *m, 2.6, v); } }
                if b == 10 { for m in &ch[2..] { self.g_ep(t, m + 12.0, 0.8, v * 0.6); } }
                if b == 0 { self.g_tone(t, mtof(ch[0] - 12.0), 1.2, Tri, 0.12 * v, 0.0, 0.005); }
                if b == 8 { self.g_tone(t, mtof(ch[0] - 12.0 + if bar % 2 == 1 { 7.0 } else { 5.0 }), 0.6, Tri, 0.1 * v, 0.0, 0.005); }
                if b == 0 || b == 7 || b == 10 { self.g_kick(t, 0.32); }
                if b == 4 || b == 12 { self.g_snare(t, 0.12); }
                if b % 2 == 0 { self.g_hat(t, 0.035); }
                if self.rnd() < 0.08 { self.g_noise(t, 0.02, FK::High, 5000.0, 0.0, 0.02, 1.0); } // vinyl crackle
                if b == 14 && self.rnd() < 0.5 { let i = ((self.rnd() * 5.0) as usize).min(4); self.g_ep(t, ch[i] + 24.0, 0.5, v * 0.5); }
            }
            1 => {
                const HOUSE: [[f32; 3]; 4] = [[57., 60., 64.], [53., 57., 60.], [48., 52., 55.], [55., 59., 62.]];
                let ch = HOUSE[bar % 4];
                if b % 4 == 0 { self.g_kick(t, 0.42); }
                if b % 4 == 2 { self.g_hat(t, 0.08); }
                if b == 4 || b == 12 { self.g_noise(t, 0.12, FK::Band, 2400.0, 1800.0, 0.08, 1.0); }
                if [2, 5, 10, 13].contains(&b) { for m in ch { self.g_tone(t, mtof(m), 0.18, Saw, 0.025 * v, 0.0, 0.005); } }
                if b % 2 == 1 { self.g_tone(t, mtof(ch[0] - 24.0 + if b % 8 == 7 { 12.0 } else { 0.0 }), 0.14, Square, 0.05 * v, 0.0, 0.005); }
            }
            _ => {
                if b == 0 && bar % 2 == 0 {
                    let root = [48.0, 45.0, 41.0, 43.0][(bar / 2) % 4];
                    let det = self.garage.as_ref().map(|g| g.detune).unwrap_or(0.0);
                    for (i, iv) in [0.0, 7.0, 11.0, 14.0, 19.0].iter().enumerate() {
                        self.tone_o(Sine, mtof(root + iv), 0.0, t + i as f64 * 0.2, 7.0, 0.05 * v, 1.0, if i % 2 == 1 { 6.0 } else { -6.0 } + det, 2.5);
                    }
                }
                if self.rnd() < 0.05 { let i = ((self.rnd() * 5.0) as usize).min(4); self.g_tone(t, mtof(72.0 + [0.0, 2.0, 4.0, 7.0, 9.0][i]), 2.5, Sine, 0.03, 0.0, 0.05); }
            }
        }
    }
    fn garage_sched(&mut self, until: f64) {
        let Some(g) = self.garage.as_ref() else { return };
        let (station, boost) = (g.station, g.boost);
        let mut guard = 0;
        loop {
            let (next_t, step, tempo) = { let g = self.garage.as_ref().unwrap(); (g.next_t, g.step, g.tempo) };
            if next_t >= until || guard > 64 { break; }
            guard += 1;
            let nt = if next_t < self.time - 0.25 { self.time + 0.05 } else { next_t };
            self.out = Some(GARAGE_GEN);
            self.g_step(nt, step, station, boost);
            self.out = None;
            let bpm = (if station == 1 { 122.0 } else if station == 2 { 60.0 } else if station == 4 { self.garage.as_ref().unwrap().beat.bpm as f64 } else { 78.0 }) * tempo;
            let swing = if station == 0 { if step % 2 == 1 { 1.12 } else { 0.88 } } else { 1.0 };
            let g = self.garage.as_mut().unwrap();
            g.next_t = nt + 60.0 / bpm / 4.0 * swing; g.step += 1;
        }
        // heartbeat
        let (on, bpm) = { let g = self.garage.as_ref().unwrap(); (g.hb_on, g.hb_bpm) };
        if on > 0.05 {
            let now = self.time;
            let mut nx = self.garage.as_ref().unwrap().hb_next;
            if nx < now { nx = now + 0.05; }
            while nx < until {
                self.tone_o(Wave::Sine, 62.0, 40.0, nx, 0.16, 0.22 * on, 1.0, 0.0, 0.005);
                self.tone_o(Wave::Sine, 55.0, 38.0, nx + 0.17, 0.14, 0.15 * on, 1.0, 0.0, 0.005);
                nx += 60.0 / bpm.max(40.0) as f64;
            }
            self.garage.as_mut().unwrap().hb_next = nx;
        }
    }
    fn g_sfx(&mut self, name: &str, t: f64) {
        use Wave::*;
        match name {
            "lighter" => { self.g_noise(t, 0.04, FK::High, 3000.0, 0.0, 0.3, 1.0); self.g_noise(t + 0.06, 0.5, FK::Band, 900.0, 600.0, 0.05, 0.5); }
            "inhale" => self.g_swell(t, 1.4, 500.0, 1400.0, 0.25),
            "exhale" => self.g_swell(t, 1.8, 1200.0, 350.0, 0.22),
            "cough" => { for i in 0..3 { let ti = t + i as f64 * 0.28; self.g_noise(ti, 0.22, FK::Band, 700.0, 300.0, 0.35, 1.5); self.g_tone(ti, 160.0, 0.15, Saw, 0.03, 0.0, 0.005); } }
            "smoke" => { self.g_sfx("lighter", t); self.g_swell(t + 0.3, 1.5, 500.0, 1400.0, 0.25); self.g_swell(t + 2.2, 1.8, 1200.0, 350.0, 0.22); if self.rnd() < 0.35 { self.g_sfx("cough", t + 3.8); } }
            "bong" => {
                self.g_sfx("lighter", t); self.g_swell(t + 0.3, 1.8, 500.0, 1400.0, 0.25);
                for i in 0..26 { let ti = t + 0.4 + i as f64 * 0.06 + self.rnd() as f64 * 0.03; let f = 220.0 + self.rnd() * 380.0; self.g_tone(ti, f, 0.05, Sine, 0.06, 120.0, 0.005); }
                self.g_swell(t + 2.5, 2.2, 1200.0, 350.0, 0.22); if self.rnd() < 0.55 { self.g_sfx("cough", t + 4.4); }
            }
            "vape" => { self.g_tone(t, 1600.0, 0.03, Square, 0.04, 0.0, 0.005); self.g_swell(t + 0.1, 1.5, 2500.0, 2800.0, 0.12); self.g_swell(t + 1.8, 1.6, 1200.0, 350.0, 0.22); }
            "sniff" => { self.g_noise(t, 0.4, FK::High, 2500.0, 6000.0, 0.35, 1.0); self.g_noise(t + 0.5, 0.18, FK::High, 3000.0, 5000.0, 0.15, 1.0); }
            "pill" => { for i in 0..5 { self.g_noise(t + i as f64 * 0.05, 0.02, FK::High, 5000.0, 0.0, 0.15, 1.0); } self.g_sfx("gulp", t + 0.6); }
            "gulp" => self.g_tone(t, 190.0, 0.16, Sine, 0.3, 85.0, 0.005),
            "drink" => { for i in 0..3 { self.g_sfx("gulp", t + i as f64 * 0.42); } }
            "can" => { self.g_noise(t, 0.06, FK::High, 2000.0, 0.0, 0.5, 1.0); self.g_noise(t + 0.05, 0.9, FK::High, 6000.0, 3000.0, 0.08, 1.0); self.g_sfx("drink", t + 1.0); }
            "eat" => { for i in 0..4 { self.g_noise(t + i as f64 * 0.3, 0.12, FK::Band, 900.0, 500.0, 0.2, 2.0); } }
            "crunch" => { for i in 0..6 { let ti = t + i as f64 * 0.22 + self.rnd() as f64 * 0.05; self.g_noise(ti, 0.08, FK::Band, 2600.0, 1500.0, 0.3, 1.2); } }
            "balloon" => { self.g_noise(t, 1.0, FK::Band, 3000.0, 2000.0, 0.12, 2.0); self.g_tone(t + 0.2, 300.0, 0.6, Tri, 0.03, 500.0, 0.005); self.g_swell(t + 1.2, 1.0, 500.0, 1400.0, 0.25); }
            "giggle" => { for i in 0..6 { let fi = i as f32; let ti = t + i as f64 * 0.11 + self.rnd() as f64 * 0.02; self.g_tone(ti, 520.0 + (i % 2) as f32 * 140.0 + fi * 25.0, 0.08, Tri, 0.05, 430.0 + fi * 25.0, 0.005); } }
            "tap" => { self.g_tone(t, 2400.0, 0.03, Sine, 0.2, 0.0, 0.005); self.g_tone(t + 0.18, 2300.0, 0.03, Sine, 0.16, 0.0, 0.005); self.g_noise(t, 0.05, FK::Band, 1800.0, 0.0, 0.05, 1.0); }
            "flakes" => { for i in 0..8 { self.g_noise(t + i as f64 * 0.05, 0.03, FK::High, 4000.0, 0.0, 0.06, 1.0); } }
            "click" => self.g_tone(t, 900.0, 0.04, Square, 0.06, 0.0, 0.005),
            "tv" => { self.g_tone(t, 1200.0, 0.03, Square, 0.05, 0.0, 0.005); self.g_noise(t + 0.03, 0.25, FK::High, 3000.0, 0.0, 0.08, 1.0); }
            "station" => self.g_noise(t, 0.5, FK::Band, 600.0, 3000.0, 0.1, 3.0),
            "pool" => { self.g_tone(t, 1900.0, 0.05, Sine, 0.25, 0.0, 0.005); self.g_tone(t + 0.5, 1700.0, 0.05, Sine, 0.15, 0.0, 0.005); self.g_tone(t + 1.1, 400.0, 0.12, Sine, 0.2, 200.0, 0.005); }
            "door" => self.g_noise(t, 1.2, FK::Low, 400.0, 200.0, 0.2, 1.0),
            "blackout" => { self.g_tone(t, 80.0, 2.5, Sine, 0.35, 30.0, 0.005); self.g_noise(t, 2.5, FK::Low, 600.0, 80.0, 0.15, 1.0); }
            // the games in the garage
            "clack" => { self.g_tone(t, 2300.0, 0.035, Sine, 0.22, 1700.0, 0.001); self.g_noise(t, 0.02, FK::Band, 3200.0, 0.0, 0.22, 2.0); }
            "clack2" => { self.g_tone(t, 2100.0, 0.03, Sine, 0.07, 1700.0, 0.001); self.g_noise(t, 0.015, FK::Band, 3000.0, 0.0, 0.08, 2.0); }
            "cushion" => self.g_noise(t, 0.05, FK::Low, 420.0, 0.0, 0.12, 1.0),
            "pocket" => { self.g_noise(t, 0.06, FK::Low, 700.0, 0.0, 0.3, 1.0); for i in 0..4 { self.g_tone(t + 0.07 + i as f64 * 0.05, 520.0 - 60.0 * i as f32, 0.05, Tri, 0.09, 0.0, 0.002); } }
            "throw" => self.g_swell(t, 0.16, 900.0, 2400.0, 0.12), "dart" => { self.g_noise(t, 0.03, FK::Low, 900.0, 0.0, 0.4, 1.0); self.g_tone(t, 210.0, 0.06, Tri, 0.2, 120.0, 0.001); }
            "bounce" => { self.g_tone(t, 150.0, 0.12, Sine, 0.3, 78.0, 0.002); self.g_noise(t, 0.04, FK::Band, 500.0, 0.0, 0.14, 1.0); } "rim" => { for (f, g) in [(430.0, 0.10), (668.0, 0.07), (1130.0, 0.04)] { self.g_tone(t, f, 0.28, Sine, g, 0.0, 0.001); } }
            "swish" => { self.g_noise(t, 0.3, FK::Band, 4200.0, 2200.0, 0.22, 0.9); }
            "thud" => { self.g_tone(t, 120.0, 0.16, Sine, 0.42, 52.0, 0.002); self.g_noise(t, 0.06, FK::Low, 1100.0, 0.0, 0.34, 1.0); } "wham" => { self.g_tone(t, 105.0, 0.3, Sine, 0.6, 38.0, 0.002); self.g_noise(t, 0.12, FK::Low, 1700.0, 300.0, 0.5, 1.0); self.g_noise(t + 0.05, 0.3, FK::High, 5200.0, 0.0, 0.04, 1.0); }
            "bell" => { for k in 0..3 { for (f, g) in [(1180.0, 0.10), (1790.0, 0.06), (2950.0, 0.03)] { self.g_tone(t + k as f64 * 0.17, f, 0.7, Sine, g, 0.0, 0.001); } } }
            "blip" => self.g_tone(t, 720.0, 0.05, Square, 0.05, 980.0, 0.002), "blop" => self.g_tone(t, 420.0, 0.05, Square, 0.05, 300.0, 0.002), "coin" => { self.g_tone(t, 988.0, 0.07, Square, 0.05, 0.0, 0.002); self.g_tone(t + 0.07, 1319.0, 0.22, Square, 0.05, 0.0, 0.002); }
            "crash" => { self.g_noise(t, 0.5, FK::Low, 2600.0, 200.0, 0.4, 0.8); self.g_tone(t, 200.0, 0.4, Saw, 0.08, 40.0, 0.002); } "lose" => { for (i, m) in [64.0, 60.0, 57.0, 52.0].into_iter().enumerate() { self.g_tone(t + i as f64 * 0.15, mtof(m), 0.2, Square, 0.05, 0.0, 0.003); } }
            "win" => { for (i, m) in [60.0, 64.0, 67.0, 72.0, 76.0].into_iter().enumerate() { self.g_tone(t + i as f64 * 0.09, mtof(m), 0.3, Tri, 0.12, 0.0, 0.004); } }
            "trophy" => { for (i, m) in [67.0, 72.0, 76.0, 79.0, 84.0].into_iter().enumerate() { self.g_tone(t + i as f64 * 0.11, mtof(m), 0.55, Tri, 0.11, 0.0, 0.004); self.g_tone(t + i as f64 * 0.11, mtof(m) * 2.0, 0.4, Sine, 0.04, 0.0, 0.004); } self.g_noise(t + 0.5, 0.9, FK::High, 6000.0, 9000.0, 0.05, 1.0); }
            "horn" => { for (f, g) in [(349.0, 0.075), (440.0, 0.075), (523.0, 0.04)] { self.tone_o(Saw, f, 0.0, t, 0.55, g, 1.0, 0.0, 0.02); } } "beep" => { for k in 0..2 { self.g_tone(t + k as f64 * 0.12, 1250.0, 0.08, Square, 0.06, 0.0, 0.003); } }
            "hop" => { self.g_noise(t, 0.16, FK::High, 2600.0, 5200.0, 0.14, 1.0); self.g_tone(t + 0.1, 90.0, 0.14, Sine, 0.3, 50.0, 0.004); } "skid" => { self.g_noise(t, 0.35, FK::Band, 1500.0, 1150.0, 0.12, 5.0); }
            "cloth" => { self.g_swell(t, 0.8, 700.0, 2300.0, 0.3); } "shutter" => { for i in 0..22 { let ti = t + i as f64 * 0.105; let v = 0.10 + 0.05 * self.rnd(); self.g_noise(ti, 0.05, FK::Band, 620.0, 300.0, v, 1.2); } self.g_tone(t, 74.0, 2.3, Saw, 0.035, 82.0, 0.05); }
            "bark" => { for k in 0..2 { let ti = t + k as f64 * 0.19; self.g_tone(ti, 330.0, 0.11, Saw, 0.10, 190.0, 0.008); self.g_noise(ti, 0.09, FK::Band, 950.0, 600.0, 0.24, 1.6); } } "whine" => { self.g_tone(t, 620.0, 0.5, Sine, 0.06, 980.0, 0.08); } "pant" => { for i in 0..5 { self.g_swell(t + i as f64 * 0.2, 0.16, 1200.0, 1700.0, 0.06); } }
            "fuse" => { self.g_noise(t, 1.0, FK::High, 5200.0, 7000.0, 0.09, 1.0); } "rocket" => { self.g_tone(t, 700.0, 1.2, Sine, 0.05, 2300.0, 0.05); self.g_noise(t, 1.2, FK::Band, 1400.0, 3000.0, 0.09, 1.0); }
            "boom" => { self.g_tone(t, 95.0, 0.9, Sine, 0.5, 30.0, 0.003); self.g_noise(t, 0.7, FK::Low, 1500.0, 120.0, 0.42, 0.8); for _ in 0..14 { let ti = t + 0.25 + self.rnd() as f64 * 0.9; let g = 0.03 + self.rnd() * 0.05; self.g_noise(ti, 0.03, FK::High, 4500.0, 0.0, g, 1.0); } }
            "tin" => { for (f, g) in [(1650.0, 0.09), (2480.0, 0.07), (3900.0, 0.04)] { self.g_tone(t, f, 0.12, Tri, g, f * 0.9, 0.001); } self.g_noise(t, 0.05, FK::High, 3200.0, 0.0, 0.14, 1.0); } "sizzle" => { self.g_noise(t, 0.7, FK::High, 4200.0, 6500.0, 0.07, 1.0); }
            "cheer" => { self.g_swell(t, 1.5, 900.0, 1300.0, 0.26); for _ in 0..16 { let ti = t + 0.1 + self.rnd() as f64 * 1.1; self.g_noise(ti, 0.03, FK::Band, 1700.0, 0.0, 0.13, 1.2); } }
            "wake" => { self.g_tone(t, 330.0, 1.2, Sine, 0.06, 0.0, 0.4); self.g_tone(t + 0.2, 494.0, 1.2, Sine, 0.05, 0.0, 0.4); }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- render
    fn render(&mut self, out: &mut [f32], ch: usize) {
        let frames = out.len() / ch.max(1);
        let sr = self.sr;
        let dt = 1.0 / sr as f64;
        let until = self.time + frames as f64 * dt + 0.06;
        self.music_sched(until);
        self.garage_sched(until);
        let mut garage = self.garage.take();
        let target = if self.muted { 0.0 } else { MASTER };
        let k_m = 1.0 - (-1.0 / (0.03 * sr)).exp();
        let att = 1.0 - (-1.0 / (0.004 * sr)).exp();
        let rel = 1.0 - (-1.0 / (0.2 * sr)).exp();
        let thr = 10f32.powf(-16.0 / 20.0);
        let (mgen, start_t) = (self.music.mgen, self.music.start_t);
        self.music.fading.retain(|(_, t0)| self.time - t0 < 1.0);
        let fading = self.music.fading.clone();
        for fi in 0..frames {
            let t = self.time;
            let mut mix = 0.0f32;
            for v in self.voices.iter_mut() {
                if t < v.start || t >= v.stop { continue; }
                let g = v.gain.at(t);
                let s = match v.wave {
                    Wave::Noise => { self.rng.0 ^= self.rng.0 << 13; self.rng.0 ^= self.rng.0 >> 7; self.rng.0 ^= self.rng.0 << 17; ((self.rng.0 >> 40) as f32 / 8388608.0) - 1.0 }
                    w => {
                        let mut f = v.freq.at(t) as f64;
                        if v.detune != 0.0 { f *= 2f64.powf(v.detune as f64 / 1200.0); }
                        if let Some((rate, depth)) = v.lfo { v.lfo_ph = (v.lfo_ph + rate as f64 * dt) % 1.0; f += (v.lfo_ph * 2.0 * PI).sin() * depth as f64; }
                        let inc = (f * dt).clamp(0.0, 0.5);
                        let p = v.ph;
                        let y = match w {
                            Wave::Sine => (p * 2.0 * PI).sin(),
                            Wave::Saw => (2.0 * p - 1.0) - blep(p, inc),
                            Wave::Square => { let mut y = if p < 0.5 { 1.0 } else { -1.0 }; y += blep(p, inc); y -= blep((p + 0.5) % 1.0, inc); y }
                            _ => 1.0 - 4.0 * (p - 0.5).abs(), // triangle
                        };
                        v.ph = (p + inc) % 1.0;
                        y as f32
                    }
                };
                let mut s = s * g;
                if let Some(f) = v.filt.as_mut() { s = f.run(s, t, sr); }
                if let Some(f) = v.filt2.as_mut() { s = f.run(s, t, sr); }
                let bus = match v.music {
                    None => SFX_BUS,
                    Some(GARAGE_GEN) => garage.as_ref().map(|g| g.mus).unwrap_or(0.0),
                    Some(vg) => {
                        let mut b = MUSIC_BUS;
                        if vg == mgen { b *= ((t - start_t) / 0.5).clamp(0.0, 1.0) as f32; }
                        else if let Some((_, t0)) = fading.iter().find(|(g, _)| *g == vg) { b *= (1.0 - (t - t0) / 0.35).clamp(0.0, 1.0) as f32; }
                        else { b = 0.0; }
                        b
                    }
                };
                mix += s * bus;
            }
            if let Some(g) = garage.as_mut() { // room ambience, then lowpass → tremolo → dry + reverb
                self.rng.0 ^= self.rng.0 << 13; self.rng.0 ^= self.rng.0 >> 7; self.rng.0 ^= self.rng.0 << 17;
                let n = ((self.rng.0 >> 40) as f32 / 8388608.0) - 1.0;
                mix += g.amb_f.run(n) * 0.05;
                g.hum_ph = (g.hum_ph + 58.0 * dt) % 1.0; mix += (g.hum_ph * 2.0 * PI).sin() as f32 * 0.012;
                g.buzz_ph = (g.buzz_ph + 120.0 * dt) % 1.0; mix += g.buzz_f.run((2.0 * g.buzz_ph - 1.0) as f32) * 0.006;
                // the engine of whatever is being driven: a rough tone whose pitch follows the revs
                let km = 1.0 - (-1.0 / (0.05 * sr)).exp(); g.mot_now.0 += (g.mot.0 - g.mot_now.0) * km; g.mot_now.1 += (g.mot.1 - g.mot_now.1) * km;
                if g.mot_now.1 > 0.0005 { g.mot_ph = (g.mot_ph + g.mot_now.0 as f64 * dt) % 1.0; let p = g.mot_ph as f32; let x = (2.0 * p - 1.0) * 0.6 + if p < 0.5 { 0.35 } else { -0.35 } + ((p * 0.5 + 0.25) * 2.0 * PI as f32).sin() * 0.4 + n * 0.08; mix += g.mot_f.run(x) * g.mot_now.1; }
                let (k3, k1, k5) = (1.0 - (-1.0 / (0.3 * sr)).exp(), 1.0 - (-1.0 / (0.1 * sr)).exp(), 1.0 - (-1.0 / (0.5 * sr)).exp());
                g.lp += (g.lp_t - g.lp) * k3; g.wah += (g.wah_t - g.wah) * k1; g.wet += (g.wet_t - g.wet) * k5; g.mus += (g.mus_t - g.mus) * k5;
                if g.lp_cnt == 0 { g.lpf.set(FK::Low, g.lp, 0.7, sr); }
                g.lp_cnt = (g.lp_cnt + 1) % 64;
                let mut x = g.lpf.run(mix);
                g.lfo = (g.lfo + 3.2 * dt) % 1.0;
                x *= 1.0 - g.wah * 0.5 + g.wah * 0.5 * (g.lfo * 2.0 * PI).sin() as f32;
                mix = x + g.verb.run(x) * g.wet;
            }
            self.master += (target - self.master) * k_m;
            let x = mix * self.master;
            // compressor (threshold -16 dB, ratio 4, attack 4 ms, release 200 ms) with a little makeup
            let a = x.abs();
            self.comp_env += (a - self.comp_env) * if a > self.comp_env { att } else { rel };
            let gr = if self.comp_env > thr { let over = 20.0 * (self.comp_env / thr).log10(); 10f32.powf(-over * 0.75 / 20.0) } else { 1.0 };
            let y = (x * gr * 1.4).tanh();
            for c in 0..ch { out[fi * ch + c] = y; }
            self.time += dt;
        }
        self.garage = garage;
        let now = self.time;
        self.voices.retain(|v| v.stop > now);
    }
}

static ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();

fn start(muted: bool, sr: f32) -> bool {
    let e = Engine { sr, time: 0.0, voices: Vec::with_capacity(400), rng: Rng(crate::plat::seed()), muted, master: if muted { 0.0 } else { MASTER },
        last: HashMap::new(), music: Music { track: None, mgen: 0, step: 0, next_t: 0.0, start_t: 0.0, fading: vec![] },
        want: Some("menu"), comp_env: 0.0, out: None, group: None, garage: None };
    ENGINE.set(Mutex::new(e)).is_ok()
}
/// In a browser the page owns the output: it asks for blocks of mono samples (`render_block`).
#[cfg(target_arch = "wasm32")]
pub fn init(muted: bool, sr: f32) { start(muted, sr); }
#[cfg(target_arch = "wasm32")]
pub fn render_block(d: &mut [f32]) { fill(d, 1); }
/// Open the default output device. Safe to call once at start; silent no-op without a device.
#[cfg(not(target_arch = "wasm32"))]
pub fn init(muted: bool) {
    let host = cpal::default_host();
    let Some(dev) = host.default_output_device() else { return };
    let Ok(sup) = dev.default_output_config() else { return };
    let fmt = sup.sample_format();
    let cfg = sup.config();
    let ch = cfg.channels as usize;
    let sr = cfg.sample_rate as f32;
    if !start(muted, sr) { return; }
    let err = |e| eprintln!("audio stream error: {e}");
    let stream = match fmt {
        cpal::SampleFormat::F32 => dev.build_output_stream::<f32, _, _>(cfg, move |d: &mut [f32], _| fill(d, ch), err, None),
        cpal::SampleFormat::I16 => dev.build_output_stream::<i16, _, _>(cfg, move |d: &mut [i16], _| {
            let mut tmp = vec![0.0f32; d.len()];
            fill(&mut tmp, ch);
            for (o, s) in d.iter_mut().zip(tmp) { *o = (s.clamp(-1.0, 1.0) * 32767.0) as i16; }
        }, err, None),
        _ => return,
    };
    let Ok(stream) = stream else { return };
    if stream.play().is_ok() { std::mem::forget(stream); } // keep it alive for the life of the program
}
fn fill(d: &mut [f32], ch: usize) {
    match ENGINE.get().and_then(|m| m.lock().ok()) {
        Some(mut e) => e.render(d, ch),
        None => d.fill(0.0),
    }
}
fn with<F: FnOnce(&mut Engine)>(f: F) { if let Some(m) = ENGINE.get() { if let Ok(mut e) = m.lock() { f(&mut e); } } }

static HUSH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// While on, nothing asked for makes a sound (the fights behind the title screen are silent).
pub fn hush(on: bool) { HUSH.store(on, std::sync::atomic::Ordering::Relaxed); }
fn hushed() -> bool { HUSH.load(std::sync::atomic::Ordering::Relaxed) }
pub fn sfx(name: &str) {
    if hushed() { return; }
    with(|e| {
        if e.muted { return; }
        let t = e.time;
        let key: &'static str = match SFX_NAMES.iter().find(|n| **n == name) { Some(n) => n, None => "select" };
        if let Some(l) = e.last.get(key) { if t - l < 0.03 { return; } }
        e.last.insert(key, t);
        e.sfx(key, t + 0.005);
    });
}
const SFX_NAMES: [&str; 25] = ["hit", "heavy", "block", "whiff", "jump", "land", "ko", "round", "fight", "special", "super", "select", "confirm",
    "back", "bubble", "lighter", "inhale", "cough", "cheer", "greenout", "parry", "trip", "gulp", "drop", "select"];
pub fn music(track: &str) {
    if hushed() { return; }
    let tr: Option<&'static str> = ["menu", "fight", "boss", "victory"].into_iter().find(|t| *t == track);
    with(|e| e.want = tr);
}
pub fn stop_music() { with(|e| e.want = None); }
pub fn set_muted(m: bool) {
    with(|e| e.muted = m);
    if !m { sfx("confirm"); }
}

// ---------------------------------------------------------------- the garage API
pub fn garage_enter(station: usize) { with(|e| { e.want = None; let g = GarageFx::new(e.sr, e.time, station); e.garage = Some(Box::new(g)); }); }
pub fn garage_exit() { with(|e| { e.garage = None; e.voices.retain(|v| v.music != Some(GARAGE_GEN)); }); }
pub fn garage_station(i: usize) { with(|e| { if let Some(g) = e.garage.as_mut() { g.station = i; g.step = 0; } let t = e.time; e.g_sfx("station", t + 0.005); }); }
pub fn garage_sfx(name: &str) { with(|e| { if e.muted { return; } let t = e.time; e.g_sfx(name, t + 0.01); }); }
/// The beat machine's pattern (played by the last station).
pub fn garage_beat(b: Beat) { with(|e| if let Some(g) = e.garage.as_mut() { g.beat = b; }); }
/// Where the jukebox is: steps played so far, and steps per second (0 when it is off).
pub fn garage_pos() -> (f32, f32) {
    let mut out = (0.0, 0.0);
    with(|e| { let now = e.time; if let Some(g) = &e.garage { let bpm = match g.station { 1 => 122.0, 2 => 60.0, 3 => return, 4 => g.beat.bpm, _ => 78.0 }; let rate = bpm / 15.0 * g.tempo as f32; out = ((g.step % 4096) as f32 - (g.next_t - now) as f32 * rate, rate); } });
    out
}
/// The engine you hear while driving: pitch and loudness.
pub fn garage_motor(freq: f32, vol: f32) { with(|e| if let Some(g) = e.garage.as_mut() { g.mot = (freq.clamp(30.0, 900.0), vol.clamp(0.0, 0.3)); }); }
/// Driven every frame by the trip channels.
pub fn garage_fx(muffle: f32, wah: f32, reverb: f32, slow: f32, music: f32, pulse: f32, hr: f32) {
    with(|e| {
        let Some(g) = e.garage.as_mut() else { return };
        let mu = muffle.min(0.95).max(0.0);
        g.lp_t = 20000.0 * (1.0 - mu).powf(2.2) + 250.0;
        g.wah_t = (wah * 0.8).clamp(0.0, 0.85);
        g.wet_t = 0.12 + (reverb * 0.6).clamp(0.0, 0.75);
        g.tempo = (1.0 - slow * 0.45).max(0.55) as f64;
        g.detune = -(slow * 260.0).clamp(0.0, 400.0);
        g.boost = music.clamp(0.0, 1.0);
        g.mus_t = 0.32 * (1.0 + g.boost * 0.5);
        g.hb_on = (pulse + ((hr - 110.0).max(0.0)) / 60.0).clamp(0.0, 1.0);
        g.hb_bpm = hr;
    });
}

/// Test hook: render `secs` of a music track with some SFX on top into a 16-bit WAV, with no device.
/// Returns (peak, rms) so a test can check the synth makes sane, non-clipping sound.
pub fn render_offline(track: &'static str, secs: f32, path: &str) -> (f32, f32) {
    let sr = 48000.0;
    let mut e = Engine { sr, time: 0.0, voices: vec![], rng: Rng(0x9E37_79B9_7F4A_7C15), muted: false, master: MASTER,
        last: HashMap::new(), music: Music { track: None, mgen: 0, step: 0, next_t: 0.0, start_t: 0.0, fading: vec![] },
        want: if track.starts_with("garage") { None } else { Some(track) }, comp_env: 0.0, out: None, group: None, garage: None };
    if let Some(st) = track.strip_prefix("garage").and_then(|s| s.parse::<usize>().ok()) { // e.g. "garage0": the garage's jukebox + FX
        let mut g = Box::new(GarageFx::new(sr, 0.0, st));
        g.wet_t = 0.5; g.wah_t = if st == 1 { 0.6 } else { 0.0 }; g.lp_t = if st == 2 { 3000.0 } else { 20000.0 }; g.hb_on = 0.5;
        e.garage = Some(g);
    }
    let n = (secs * sr) as usize;
    let mut buf = vec![0.0f32; n];
    let names = ["hit", "heavy", "block", "ko", "fight", "super", "cheer", "greenout", "bubble", "lighter", "drop"];
    let block = 512;
    let mut i = 0;
    let mut k = 0;
    while i < n {
        if i % 24000 < block && i > 0 { let nm = names[k % names.len()]; k += 1; let t = e.time; e.sfx(nm, t + 0.005); }
        let m = block.min(n - i);
        e.render(&mut buf[i..i + m], 1);
        i += m;
    }
    let peak = buf.iter().fold(0.0f32, |a, x| a.max(x.abs()));
    let rms = (buf.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();
    let mut w = Vec::with_capacity(44 + n * 2);
    let data = (n * 2) as u32;
    w.extend_from_slice(b"RIFF"); w.extend_from_slice(&(36 + data).to_le_bytes()); w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes()); w.extend_from_slice(&1u16.to_le_bytes()); w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&48000u32.to_le_bytes()); w.extend_from_slice(&96000u32.to_le_bytes()); w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes()); w.extend_from_slice(b"data"); w.extend_from_slice(&data.to_le_bytes());
    for x in &buf { w.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); }
    let _ = std::fs::write(path, w);
    (peak, rms)
}