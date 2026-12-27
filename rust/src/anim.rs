// HIGH OFFICE — animation: hand-keyed clips for every move and state, and the smoothing rig that blends between
// them and swings ties, coat hems and hair. A clip is a few key poses with easing; roster.rs turns a pose into a drawing.
// Attack clips run 0..1 with the hit landing at HIT_AT and the swing over by HIT_END, whatever the move's real speed.
use std::cell::Cell;
use std::f32::consts::{PI, TAU};

/// Where in an attack clip the hit connects / is over (fighter.rs maps start-up, active and recovery onto this).
pub const HIT_AT: f32 = 0.35;
pub const HIT_END: f32 = 0.6;

/// How a key is approached from the one before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum E { Lin, Smooth, Out, In, Back }
impl E {
    fn at(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            E::Lin => x,
            E::Smooth => x * x * (3.0 - 2.0 * x),
            E::Out => 1.0 - (1.0 - x).powi(3),
            E::In => x * x * x,
            E::Back => { let y = x - 1.0; 1.0 + y * y * (2.6 * y + 1.6) }
        }
    }
}

/// One key pose. Body space: feet at y = 0, facing +x. Hands are relative to their shoulder, feet are absolute.
#[derive(Clone, Copy, Debug)]
pub struct K {
    pub t: f32, pub e: E,
    /// hips, torso lean, head tilt
    pub hx: f32, pub hy: f32, pub lean: f32, pub tilt: f32,
    /// near foot, far foot, near hand (drawn in front), far hand (the lead hand)
    pub ff: [f32; 2], pub fb: [f32; 2], pub af: [f32; 2], pub ab: [f32; 2],
    /// whole-body rotation about the waist; turn about the vertical axis; shoulder twist (+ = near shoulder forward)
    pub spin: f32, pub yaw: f32, pub tw: f32,
    pub sx: f32, pub sy: f32, pub ox: f32, pub oy: f32,
    /// elbow side for each arm: 1 = below/behind, -1 = above
    pub ef: f32, pub eb: f32,
    pub hf: &'static str, pub hb: &'static str,
    /// draw the near leg in front of the body; face
    pub over: bool, pub x: X,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum X { Calm, Grit, Yell, Focus, Hurt, Ouch, Shock, Dazed, Smug }

/// The fighting stance every clip starts from and returns to.
pub const G: K = K {
    t: 0.0, e: E::Smooth, hx: 0.0, hy: -97.0, lean: 0.1, tilt: 0.0, ff: [24.0, -10.0], fb: [-25.0, -10.0], af: [30.0, -14.0], ab: [31.0, -22.0],
    spin: 0.0, yaw: 0.0, tw: 0.0, sx: 1.0, sy: 1.0, ox: 0.0, oy: 0.0, ef: 1.0, eb: 1.0, hf: "fist", hb: "fist", over: false, x: X::Grit,
};
const END: K = K { t: 1.0, ..G };
const AIR: K = K { hy: -102.0, ff: [20.0, -44.0], fb: [-10.0, -30.0], af: [28.0, -14.0], ab: [36.0, -26.0], ..G };
const AIR_END: K = K { t: 1.0, ..AIR };
const CR: K = K { hy: -60.0, lean: 0.26, tilt: -0.14, ff: [30.0, -10.0], fb: [-26.0, -10.0], af: [30.0, -16.0], ab: [34.0, -22.0], ..G };

macro_rules! clips { ($($name:literal => [$($k:expr),* $(,)?]),* $(,)?) => {
    /// The key poses of a clip.
    pub fn keys(name: &str) -> Option<&'static [K]> {
        match name { $($name => { const C: &[K] = &[$($k),*]; Some(C) })* _ => None }
    }
    #[cfg(test)]
    pub const CLIPS: &[&str] = &[$($name),*];
} }

clips! {
    // ---------------------------------------------------------------- punches
    "jab" => [G,
        K { t: 0.16, e: E::Out, hx: -4.0, ab: [16.0, -28.0], tw: 0.25, lean: 0.06, ..G },
        K { t: HIT_AT, e: E::Out, hx: 12.0, hy: -93.0, lean: 0.2, ab: [74.0, -5.0], af: [14.0, -32.0], tw: -0.7, ff: [34.0, -10.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 14.0, hy: -93.0, lean: 0.21, ab: [74.0, -3.0], af: [14.0, -31.0], tw: -0.75, ff: [34.0, -10.0], x: X::Yell, ..G },
        END],
    "cross" => [K { hx: 6.0, tw: -0.4, ab: [50.0, -12.0], ..G },
        K { t: 0.16, e: E::Out, hx: -2.0, hy: -92.0, af: [2.0, -18.0], tw: -0.7, lean: 0.06, ..G },
        K { t: HIT_AT, e: E::Out, hx: 18.0, hy: -89.0, lean: 0.33, tw: 1.0, af: [72.0, -3.0], ab: [8.0, -32.0], ff: [40.0, -10.0], fb: [-34.0, -14.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 21.0, hy: -89.0, lean: 0.35, tw: 1.1, af: [72.0, 0.0], ab: [8.0, -31.0], ff: [40.0, -10.0], fb: [-34.0, -15.0], x: X::Yell, ..G },
        END],
    "hook" => [G,
        K { t: 0.2, e: E::Smooth, hx: -4.0, hy: -78.0, lean: 0.3, tw: 0.6, ab: [2.0, 20.0], af: [16.0, -34.0], ..G },
        K { t: HIT_AT, e: E::Out, hx: 14.0, hy: -90.0, lean: 0.16, tw: -1.1, ab: [58.0, -22.0], af: [12.0, -28.0], ff: [38.0, -10.0], fb: [-28.0, -13.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 18.0, hy: -94.0, lean: 0.06, tw: -1.3, ab: [44.0, -44.0], af: [10.0, -26.0], ff: [38.0, -10.0], fb: [-28.0, -14.0], x: X::Yell, ..G },
        END],
    "fpunch" => [G,
        K { t: 0.14, e: E::Out, hx: -6.0, hy: -92.0, lean: 0.02, ab: [14.0, -24.0], tw: 0.4, ff: [30.0, -26.0], ..G },
        K { t: HIT_AT, e: E::Out, hx: 24.0, hy: -82.0, lean: 0.34, ab: [74.0, 0.0], af: [-8.0, -10.0], tw: -0.9, ff: [58.0, -10.0], fb: [-46.0, -14.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 27.0, hy: -82.0, lean: 0.36, ab: [74.0, 2.0], af: [-10.0, -8.0], tw: -0.95, ff: [58.0, -10.0], fb: [-44.0, -16.0], x: X::Yell, ..G },
        END],
    "fpunch2" => [K { hx: 14.0, hy: -88.0, tw: -0.4, ff: [44.0, -10.0], fb: [-34.0, -10.0], ..G },
        K { t: 0.18, e: E::Out, hx: 0.0, hy: -98.0, lean: -0.08, af: [-22.0, -46.0], ab: [36.0, -22.0], tw: -1.0, ff: [36.0, -22.0], ..G },
        K { t: HIT_AT, e: E::Out, hx: 24.0, hy: -84.0, lean: 0.42, af: [66.0, 4.0], ab: [2.0, -24.0], tw: 1.2, ff: [54.0, -10.0], fb: [-42.0, -16.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 27.0, hy: -82.0, lean: 0.5, af: [58.0, 26.0], ab: [0.0, -22.0], tw: 1.3, ff: [54.0, -10.0], fb: [-42.0, -17.0], x: X::Yell, ..G },
        END],
    "bpunch" => [G,
        K { t: 0.18, e: E::Out, hx: -6.0, hy: -86.0, lean: 0.26, af: [4.0, 34.0], tw: -0.8, tilt: 0.1, ..G },
        K { t: HIT_AT, e: E::Out, hx: 4.0, hy: -106.0, lean: -0.12, af: [40.0, -58.0], ab: [6.0, -10.0], tw: 0.9, tilt: -0.3, fb: [-22.0, -15.0], hf: "open", x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 4.0, hy: -106.0, lean: -0.2, af: [12.0, -69.0], ab: [4.0, -8.0], tw: 1.0, tilt: -0.34, fb: [-22.0, -15.0], hf: "open", x: X::Yell, ..G },
        END],
    "elbow" => [G,
        K { t: 0.16, e: E::Out, hx: -4.0, lean: 0.0, af: [2.0, -30.0], tw: -0.9, ff: [34.0, -20.0], ..G },
        K { t: HIT_AT, e: E::Out, hx: 26.0, hy: -88.0, lean: 0.34, af: [14.0, -36.0], ab: [2.0, -20.0], tw: 1.5, ff: [48.0, -10.0], fb: [-34.0, -14.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 30.0, hy: -88.0, lean: 0.4, af: [12.0, -34.0], ab: [0.0, -18.0], tw: 1.6, ff: [48.0, -10.0], fb: [-34.0, -15.0], x: X::Yell, ..G },
        END],
    "backfist" => [K { hx: 10.0, ff: [40.0, -10.0], ..G },
        K { t: 0.15, e: E::Smooth, hx: 6.0, hy: -88.0, yaw: -1.7, lean: 0.14, af: [2.0, -20.0], tw: -0.6, ..G },
        K { t: 0.27, e: E::Lin, hx: 10.0, hy: -90.0, yaw: -4.4, lean: 0.1, af: [10.0, -20.0], tw: 0.2, ..G },
        K { t: HIT_AT, e: E::Out, hx: 20.0, hy: -90.0, yaw: -TAU, lean: 0.16, af: [70.0, -16.0], ab: [-20.0, 0.0], tw: 1.3, ff: [46.0, -10.0], fb: [-34.0, -14.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 22.0, hy: -90.0, yaw: -TAU - 0.35, lean: 0.12, af: [70.0, -22.0], ab: [-24.0, 4.0], tw: 1.5, ff: [46.0, -10.0], fb: [-34.0, -15.0], x: X::Yell, ..G },
        K { t: 1.0, yaw: -TAU, ..G }],
    "cannon" => [G,
        K { t: 0.24, e: E::Smooth, hx: -12.0, hy: -80.0, lean: -0.02, af: [-14.0, 10.0], ab: [-22.0, 12.0], tw: 0.0, sx: 1.04, sy: 0.96, hf: "open", hb: "open", ..G },
        K { t: HIT_AT, e: E::Out, hx: 30.0, hy: -80.0, lean: 0.36, af: [68.0, -8.0], ab: [48.0, 4.0], tw: 0.5, ff: [62.0, -10.0], fb: [-50.0, -13.0], hf: "open", hb: "open", sx: 1.05, sy: 0.97, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 33.0, hy: -80.0, lean: 0.38, af: [69.0, -6.0], ab: [48.0, 6.0], tw: 0.5, ff: [62.0, -10.0], fb: [-48.0, -14.0], hf: "open", hb: "open", x: X::Yell, ..G },
        END],
    "haymaker" => [K { hx: -12.0, hy: -86.0, lean: -0.1, af: [-46.0, -14.0], ab: [34.0, -26.0], tw: -1.3, fb: [-34.0, -10.0], ..G },
        K { t: 0.15, e: E::Smooth, hx: -16.0, hy: -84.0, lean: -0.16, af: [-52.0, -10.0], ab: [36.0, -26.0], tw: -1.45, ff: [34.0, -24.0], fb: [-34.0, -10.0], x: X::Focus, ..G },
        K { t: HIT_AT, e: E::Out, hx: 32.0, hy: -80.0, lean: 0.5, af: [71.0, -2.0], ab: [-20.0, 0.0], tw: 1.6, ff: [64.0, -10.0], fb: [-48.0, -18.0], sx: 1.06, sy: 0.96, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 36.0, hy: -80.0, lean: 0.58, af: [66.0, 18.0], ab: [-24.0, 6.0], tw: 1.7, ff: [64.0, -10.0], fb: [-46.0, -20.0], x: X::Yell, ..G },
        K { t: 0.8, hx: 26.0, hy: -84.0, lean: 0.44, af: [30.0, 34.0], ab: [6.0, 0.0], tw: 1.0, ff: [58.0, -10.0], fb: [-38.0, -10.0], ..G },
        END],
    "charge" => [K { hx: -8.0, hy: -88.0, lean: -0.05, af: [-38.0, -18.0], ab: [34.0, -26.0], tw: -1.0, fb: [-34.0, -10.0], x: X::Focus, ..G },
        K { t: 1.0, hx: -14.0, hy: -82.0, lean: -0.14, af: [-50.0, -12.0], ab: [36.0, -26.0], tw: -1.4, fb: [-36.0, -10.0], sx: 1.04, sy: 0.96, x: X::Focus, ..G }],
    // four punches, one per hit of the flurry
    "flurry" => [G,
        K { t: 0.2, e: E::Out, hx: 2.0, hy: -90.0, lean: 0.1, af: [4.0, -22.0], ab: [6.0, -26.0], ff: [40.0, -10.0], ..G },
        K { t: 0.35, e: E::Out, hx: 14.0, hy: -88.0, lean: 0.26, ab: [73.0, -20.0], af: [2.0, -22.0], tw: -0.8, ff: [44.0, -10.0], fb: [-34.0, -12.0], x: X::Yell, ..G },
        K { t: 0.42, e: E::Out, hx: 16.0, hy: -87.0, lean: 0.28, af: [72.0, 4.0], ab: [4.0, -24.0], tw: 0.9, ff: [44.0, -10.0], fb: [-34.0, -12.0], x: X::Yell, ..G },
        K { t: 0.49, e: E::Out, hx: 16.0, hy: -89.0, lean: 0.24, ab: [73.0, 2.0], af: [2.0, -22.0], tw: -0.9, ff: [44.0, -10.0], fb: [-34.0, -12.0], x: X::Yell, ..G },
        K { t: 0.56, e: E::Out, hx: 20.0, hy: -87.0, lean: 0.34, af: [70.0, -18.0], ab: [4.0, -24.0], tw: 1.1, ff: [48.0, -10.0], fb: [-36.0, -14.0], x: X::Yell, ..G },
        K { t: 0.68, e: E::Lin, hx: 20.0, hy: -87.0, lean: 0.34, af: [70.0, -14.0], ab: [4.0, -24.0], tw: 1.1, ff: [48.0, -10.0], fb: [-36.0, -14.0], x: X::Yell, ..G },
        END],
    "shoulder" => [K { hx: 6.0, lean: 0.24, ..G },
        K { t: HIT_AT * 0.7, e: E::Out, hx: 14.0, hy: -84.0, lean: 0.44, af: [10.0, 6.0], ab: [4.0, 10.0], tw: 1.2, ff: [50.0, -14.0], fb: [-50.0, -20.0], x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 22.0, hy: -84.0, lean: 0.56, af: [12.0, 14.0], ab: [2.0, 14.0], tw: 1.6, ff: [58.0, -10.0], fb: [-48.0, -18.0], sx: 1.06, sy: 0.95, x: X::Yell, ..G },
        END],
    "heavy" => [G,
        K { t: 0.2, e: E::Smooth, hx: -4.0, hy: -66.0, lean: 0.46, tilt: -0.1, af: [-4.0, 34.0], ab: [22.0, -26.0], tw: -1.0, ff: [32.0, -10.0], fb: [-30.0, -10.0], sx: 1.05, sy: 0.95, x: X::Focus, ..G },
        K { t: HIT_AT, e: E::Out, hx: 16.0, hy: -106.0, lean: 0.0, tilt: -0.1, af: [46.0, -40.0], ab: [0.0, -8.0], tw: 1.2, ff: [32.0, -10.0], fb: [-22.0, -18.0], sy: 1.05, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Out, hx: 18.0, hy: -116.0, lean: -0.24, tilt: -0.28, af: [18.0, -69.0], ab: [-6.0, 6.0], tw: 1.4, ff: [28.0, -20.0], fb: [-10.0, -26.0], sx: 0.95, sy: 1.08, x: X::Yell, ..G },
        K { t: 0.8, hx: 12.0, hy: -96.0, lean: -0.06, tilt: -0.1, af: [16.0, -52.0], ab: [16.0, -10.0], tw: 0.6, ff: [30.0, -10.0], ..G },
        END],
    // ---------------------------------------------------------------- kicks
    "kick" => [G,
        K { t: 0.18, e: E::Out, hx: -4.0, hy: -100.0, lean: -0.06, ff: [22.0, -60.0], af: [20.0, -30.0], ab: [28.0, -26.0], over: true, ..G },
        K { t: HIT_AT, e: E::Out, hx: 8.0, hy: -103.0, lean: -0.36, tilt: 0.16, ff: [112.0, -112.0], fb: [-12.0, -12.0], af: [-16.0, 14.0], ab: [16.0, -20.0], tw: 0.5, over: true, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 11.0, hy: -103.0, lean: -0.38, tilt: 0.18, ff: [114.0, -116.0], fb: [-12.0, -13.0], af: [-18.0, 16.0], ab: [14.0, -20.0], tw: 0.5, over: true, x: X::Yell, ..G },
        K { t: 0.76, hx: 2.0, hy: -99.0, lean: -0.1, ff: [36.0, -54.0], af: [14.0, -20.0], ab: [26.0, -24.0], over: true, ..G },
        END],
    "axe" => [G,
        K { t: 0.16, e: E::Out, hy: -92.0, lean: 0.16, ff: [10.0, -24.0], af: [10.0, -20.0], ..G },
        K { t: 0.29, e: E::Out, hx: 4.0, hy: -110.0, lean: -0.34, tilt: 0.1, ff: [46.0, -202.0], fb: [-8.0, -16.0], af: [-28.0, 10.0], ab: [16.0, -24.0], sy: 1.05, over: true, x: X::Yell, ..G },
        K { t: 0.4, e: E::In, hx: 14.0, hy: -100.0, lean: 0.02, ff: [108.0, -122.0], fb: [-14.0, -12.0], af: [-24.0, -10.0], ab: [20.0, -22.0], over: true, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Out, hx: 20.0, hy: -86.0, lean: 0.4, ff: [76.0, -10.0], fb: [-22.0, -14.0], af: [-10.0, 20.0], ab: [20.0, -14.0], sx: 1.04, sy: 0.96, over: true, x: X::Yell, ..G },
        END],
    "roundhouse" => [G,
        K { t: 0.14, e: E::Out, hx: 4.0, hy: -90.0, yaw: -1.3, lean: 0.12, af: [10.0, -18.0], tw: -0.5, ..G },
        K { t: 0.27, e: E::Lin, hx: 6.0, hy: -98.0, yaw: -4.6, lean: -0.1, ff: [34.0, -84.0], fb: [-8.0, -12.0], af: [0.0, -10.0], over: true, ..G },
        K { t: HIT_AT, e: E::Out, hx: 6.0, hy: -104.0, yaw: -TAU, lean: -0.5, tilt: 0.24, ff: [110.0, -160.0], fb: [-8.0, -14.0], af: [-30.0, 10.0], ab: [6.0, -26.0], over: true, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 8.0, hy: -104.0, yaw: -TAU - 0.4, lean: -0.46, tilt: 0.22, ff: [112.0, -146.0], fb: [-8.0, -14.0], af: [-34.0, 14.0], ab: [4.0, -24.0], over: true, x: X::Yell, ..G },
        K { t: 0.78, yaw: -TAU, hx: 6.0, hy: -92.0, lean: 0.08, ff: [42.0, -30.0], af: [10.0, -10.0], over: true, ..G },
        K { t: 1.0, yaw: -TAU, ..G }],
    // two full turns in the air with the leg out
    "tornado" => [K { yaw: 0.0, hy: -84.0, ..G },
        K { t: 0.16, e: E::Out, hy: -74.0, lean: 0.2, yaw: -1.2, sx: 1.05, sy: 0.94, ..G },
        K { t: HIT_AT, e: E::Lin, oy: -30.0, hy: -106.0, yaw: -TAU, lean: -0.34, ff: [112.0, -128.0], fb: [0.0, -50.0], af: [-34.0, -10.0], ab: [30.0, -30.0], over: true, x: X::Yell, ..G },
        K { t: 0.62, e: E::Lin, oy: -52.0, hy: -108.0, yaw: -TAU * 2.0, lean: -0.42, ff: [112.0, -140.0], fb: [2.0, -56.0], af: [-36.0, -6.0], ab: [28.0, -34.0], sy: 1.03, over: true, x: X::Yell, ..G },
        K { t: 0.84, e: E::In, oy: -4.0, yaw: -TAU * 2.0, hy: -80.0, lean: 0.2, ff: [30.0, -14.0], ..G },
        K { t: 1.0, yaw: -TAU * 2.0, ..G }],
    "rushfin" => [K { hx: 12.0, hy: -90.0, ..G },
        K { t: 0.18, e: E::Out, hx: 0.0, hy: -80.0, lean: 0.2, ff: [20.0, -30.0], af: [10.0, -20.0], ..G },
        K { t: HIT_AT, e: E::Out, oy: -26.0, hx: 0.0, hy: -100.0, lean: -0.82, tilt: 0.5, ff: [112.0, -122.0], fb: [24.0, -66.0], af: [-28.0, 4.0], ab: [10.0, -26.0], sx: 1.05, over: true, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, oy: -20.0, hx: 6.0, hy: -100.0, lean: -0.86, tilt: 0.54, ff: [116.0, -120.0], fb: [24.0, -62.0], af: [-30.0, 6.0], ab: [8.0, -24.0], sx: 1.05, over: true, x: X::Yell, ..G },
        K { t: 0.8, e: E::In, oy: 0.0, hx: 10.0, hy: -76.0, lean: 0.1, ff: [44.0, -10.0], fb: [-26.0, -10.0], sx: 1.05, sy: 0.94, ..G },
        END],
    "knee" => [K { hx: 14.0, ff: [40.0, -10.0], ..G },
        K { t: 0.18, e: E::Smooth, hx: 6.0, hy: -72.0, lean: 0.3, af: [16.0, -36.0], ab: [34.0, -34.0], sx: 1.05, sy: 0.94, ..G },
        K { t: HIT_AT, e: E::Out, oy: -10.0, hx: 24.0, hy: -112.0, lean: -0.08, ff: [36.0, -66.0], fb: [-6.0, -16.0], af: [6.0, 6.0], ab: [12.0, 8.0], over: true, sx: 0.95, sy: 1.06, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Out, oy: -26.0, hx: 26.0, hy: -116.0, lean: -0.18, tilt: -0.1, ff: [38.0, -76.0], fb: [-4.0, -22.0], af: [-6.0, 14.0], ab: [6.0, 14.0], over: true, sx: 0.94, sy: 1.08, x: X::Yell, ..G },
        K { t: 0.82, e: E::In, oy: 0.0, hx: 12.0, hy: -84.0, ff: [32.0, -12.0], ..G },
        END],
    "sweep" => [CR,
        K { t: 0.2, e: E::Smooth, hx: -4.0, hy: -48.0, yaw: -2.4, lean: 0.5, tilt: -0.2, ff: [24.0, -12.0], fb: [-24.0, -10.0], af: [2.0, 36.0], ab: [20.0, -10.0], ..CR },
        K { t: HIT_AT, e: E::Out, hx: -8.0, hy: -42.0, yaw: -TAU, lean: -0.24, tilt: 0.2, ff: [96.0, -9.0], fb: [2.0, -10.0], af: [-30.0, 46.0], ab: [26.0, -16.0], hf: "open", over: true, x: X::Yell, ..CR },
        K { t: HIT_END, e: E::Lin, hx: -8.0, hy: -42.0, yaw: -TAU - 0.5, lean: -0.28, tilt: 0.2, ff: [98.0, -9.0], fb: [2.0, -10.0], af: [-32.0, 48.0], ab: [24.0, -16.0], hf: "open", over: true, x: X::Yell, ..CR },
        K { t: 0.84, yaw: -TAU, ..CR },
        K { t: 1.0, yaw: -TAU, hy: -72.0, ..CR }],
    // a handstand kick straight up out of the sweep
    "lowrise" => [CR,
        K { t: 0.16, e: E::Smooth, hx: -4.0, hy: -50.0, spin: 0.4, lean: 0.5, af: [20.0, 40.0], ab: [30.0, 40.0], hf: "open", hb: "open", ..CR },
        K { t: HIT_AT, e: E::Out, hx: 8.0, hy: -100.0, spin: -2.5, oy: -14.0, lean: -0.1, ff: [-14.0, -4.0], fb: [26.0, -30.0], af: [6.0, -58.0], ab: [16.0, -56.0], hf: "open", hb: "open", over: true, sy: 1.05, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Out, hx: 8.0, hy: -100.0, spin: -2.9, oy: -26.0, lean: -0.1, ff: [-8.0, -2.0], fb: [22.0, -24.0], af: [4.0, -60.0], ab: [14.0, -58.0], hf: "open", hb: "open", over: true, sy: 1.08, x: X::Yell, ..G },
        K { t: 0.82, e: E::In, spin: -5.4, oy: -14.0, hy: -84.0, ff: [22.0, -40.0], fb: [-10.0, -34.0], ..G },
        K { t: 1.0, spin: -TAU, ..G }],
    "stomp" => [G,
        K { t: 0.24, e: E::Out, hx: 6.0, hy: -108.0, lean: -0.16, ff: [44.0, -82.0], fb: [-8.0, -14.0], af: [-14.0, -30.0], ab: [36.0, -40.0], sy: 1.04, over: true, ..G },
        K { t: HIT_AT, e: E::In, hx: 22.0, hy: -80.0, lean: 0.34, ff: [64.0, -10.0], fb: [-14.0, -12.0], af: [-20.0, 14.0], ab: [20.0, 0.0], sx: 1.06, sy: 0.93, over: true, x: X::Yell, ..G },
        K { t: HIT_END, e: E::Lin, hx: 24.0, hy: -82.0, lean: 0.38, ff: [64.0, -10.0], fb: [-14.0, -12.0], af: [-20.0, 18.0], ab: [18.0, 4.0], over: true, x: X::Yell, ..G },
        END],
    "slide" => [CR,
        K { t: HIT_AT, e: E::Out, hx: -18.0, hy: -26.0, lean: -0.86, tilt: 0.6, ff: [80.0, -10.0], fb: [20.0, -34.0], af: [-30.0, 36.0], ab: [30.0, -30.0], hf: "open", over: true, x: X::Yell, ..CR },
        K { t: 0.7, e: E::Lin, hx: -16.0, hy: -25.0, lean: -0.92, tilt: 0.62, ff: [82.0, -9.0], fb: [22.0, -32.0], af: [-32.0, 36.0], ab: [28.0, -32.0], hf: "open", over: true, x: X::Yell, ..CR },
        K { t: 1.0, e: E::Smooth, ..CR }],
    // ---------------------------------------------------------------- in the air
    "airp" => [AIR,
        K { t: 0.14, e: E::Out, lean: 0.02, af: [-6.0, -34.0], tw: -0.8, ..AIR },
        K { t: HIT_AT, e: E::Out, lean: 0.42, tw: 1.2, af: [62.0, 26.0], ab: [6.0, -26.0], ff: [16.0, -56.0], fb: [-26.0, -36.0], x: X::Yell, ..AIR },
        K { t: HIT_END, e: E::Lin, lean: 0.44, tw: 1.2, af: [62.0, 30.0], ab: [6.0, -26.0], ff: [14.0, -56.0], fb: [-28.0, -36.0], x: X::Yell, ..AIR },
        AIR_END],
    "airp2" => [AIR,
        K { t: 0.16, e: E::Out, lean: -0.3, tilt: -0.2, af: [-8.0, -66.0], ab: [-4.0, -66.0], ff: [18.0, -60.0], fb: [0.0, -44.0], sy: 1.04, ..AIR },
        K { t: HIT_AT, e: E::Out, lean: 0.52, af: [48.0, 34.0], ab: [36.0, 36.0], tw: 0.4, ff: [4.0, -60.0], fb: [-26.0, -48.0], x: X::Yell, ..AIR },
        K { t: HIT_END, e: E::Out, lean: 0.62, af: [30.0, 56.0], ab: [20.0, 58.0], tw: 0.4, ff: [2.0, -62.0], fb: [-28.0, -48.0], x: X::Yell, ..AIR },
        AIR_END],
    "air" => [AIR,
        K { t: 0.16, e: E::Out, lean: 0.0, ff: [26.0, -70.0], fb: [0.0, -52.0], over: true, ..AIR },
        K { t: HIT_AT, e: E::Out, lean: -0.46, tilt: 0.24, ff: [104.0, -66.0], fb: [6.0, -60.0], af: [-26.0, 6.0], ab: [20.0, -34.0], over: true, x: X::Yell, ..AIR },
        K { t: 0.8, e: E::Lin, lean: -0.48, tilt: 0.24, ff: [104.0, -62.0], fb: [6.0, -58.0], af: [-28.0, 8.0], ab: [18.0, -34.0], over: true, x: X::Yell, ..AIR },
        AIR_END],
    "airspin" => [AIR,
        K { t: 0.16, e: E::Lin, yaw: -2.2, lean: 0.1, ff: [22.0, -60.0], fb: [0.0, -50.0], over: true, ..AIR },
        K { t: HIT_AT, e: E::Lin, yaw: -TAU, lean: -0.5, tilt: 0.2, ff: [110.0, -128.0], fb: [-2.0, -56.0], af: [-34.0, 0.0], ab: [16.0, -30.0], over: true, x: X::Yell, ..AIR },
        K { t: HIT_END, e: E::Out, yaw: -TAU - 0.7, lean: -0.5, tilt: 0.2, ff: [112.0, -108.0], fb: [-2.0, -56.0], af: [-38.0, 6.0], ab: [14.0, -28.0], over: true, x: X::Yell, ..AIR },
        K { t: 1.0, yaw: -TAU, ..AIR }],
    // front flip into a heel drop
    "spike" => [AIR,
        K { t: 0.22, e: E::Lin, spin: 3.2, ff: [22.0, -58.0], fb: [0.0, -56.0], af: [20.0, 10.0], ab: [24.0, 6.0], ..AIR },
        K { t: HIT_AT, e: E::Out, spin: TAU - 0.5, ff: [96.0, -140.0], fb: [-4.0, -46.0], af: [-30.0, -10.0], ab: [20.0, -30.0], over: true, x: X::Yell, ..AIR },
        K { t: HIT_END, e: E::Out, spin: TAU + 0.35, ff: [84.0, -40.0], fb: [-14.0, -44.0], af: [-34.0, 4.0], ab: [18.0, -24.0], over: true, x: X::Yell, ..AIR },
        K { t: 1.0, spin: TAU, ..AIR }],
    // backflip kick
    "moonsault" => [AIR,
        K { t: 0.16, e: E::Out, spin: -0.7, lean: -0.3, ff: [40.0, -90.0], fb: [10.0, -60.0], over: true, ..AIR },
        K { t: HIT_AT, e: E::Lin, spin: -1.9, lean: -0.3, ff: [66.0, -10.0], fb: [6.0, -50.0], af: [-20.0, -30.0], ab: [10.0, -40.0], over: true, x: X::Yell, ..AIR },
        K { t: HIT_END, e: E::Lin, spin: -3.8, lean: -0.2, ff: [60.0, -12.0], fb: [2.0, -50.0], af: [-20.0, -20.0], ab: [10.0, -30.0], over: true, x: X::Yell, ..AIR },
        K { t: 1.0, e: E::Out, spin: -TAU, ..AIR }],
    "dive" => [AIR,
        K { t: 0.1, e: E::Out, spin: -0.2, lean: 0.1, ff: [22.0, -70.0], fb: [6.0, -66.0], over: true, ..AIR },
        K { t: 0.3, e: E::Out, spin: -0.12, lean: -0.42, tilt: 0.3, ff: [72.0, -22.0], fb: [16.0, -68.0], af: [-34.0, -26.0], ab: [10.0, -44.0], over: true, x: X::Yell, ..AIR },
        K { t: 1.0, e: E::Lin, spin: -0.12, lean: -0.44, tilt: 0.3, ff: [74.0, -20.0], fb: [16.0, -66.0], af: [-36.0, -28.0], ab: [8.0, -46.0], over: true, x: X::Yell, ..AIR }],
    // ---------------------------------------------------------------- moving
    "rise" => [K { hy: -84.0, ff: [22.0, -10.0], fb: [-20.0, -10.0], af: [10.0, 18.0], ab: [16.0, 16.0], sx: 1.08, sy: 0.9, ..G },
        K { t: 0.12, e: E::Out, hy: -106.0, lean: 0.02, tilt: -0.12, ff: [14.0, -10.0], fb: [-18.0, -4.0], af: [-20.0, -52.0], ab: [40.0, -48.0], sx: 0.93, sy: 1.09, ..G },
        K { t: 0.5, hy: -104.0, lean: 0.06, ff: [22.0, -58.0], fb: [-8.0, -46.0], af: [14.0, 4.0], ab: [40.0, -30.0], ..G },
        K { t: 0.8, hy: -104.0, lean: 0.12, ff: [20.0, -34.0], fb: [-16.0, -26.0], af: [-26.0, -30.0], ab: [44.0, -36.0], ..G },
        K { t: 1.0, hy: -104.0, lean: 0.08, ff: [22.0, -12.0], fb: [-18.0, -8.0], af: [-34.0, -24.0], ab: [46.0, -34.0], sy: 1.03, ..G }],
    "flip" => [K { hy: -100.0, ff: [18.0, -50.0], fb: [0.0, -46.0], af: [14.0, 0.0], ab: [18.0, 2.0], ..G },
        K { t: 0.5, e: E::Lin, spin: PI, hy: -96.0, lean: 0.5, ff: [18.0, -66.0], fb: [6.0, -62.0], af: [14.0, 26.0], ab: [18.0, 26.0], ..G },
        K { t: 1.0, e: E::Out, spin: TAU, hy: -102.0, ff: [20.0, -40.0], fb: [-10.0, -30.0], af: [4.0, -44.0], ab: [36.0, -36.0], ..G }],
    "land" => [K { hy: -66.0, lean: 0.28, ff: [32.0, -10.0], fb: [-28.0, -10.0], af: [18.0, 6.0], ab: [26.0, 0.0], sx: 1.1, sy: 0.88, ..G },
        K { t: 1.0, hy: -80.0, lean: 0.18, sx: 1.0, sy: 1.0, ..G }],
    "dash" => [K { hy: -84.0, lean: 0.3, ff: [40.0, -24.0], fb: [-40.0, -12.0], af: [-10.0, 10.0], ab: [26.0, -24.0], ..G },
        K { t: 0.4, e: E::Out, hx: 8.0, hy: -78.0, lean: 0.52, tilt: -0.3, ff: [54.0, -12.0], fb: [-52.0, -18.0], af: [-30.0, 18.0], ab: [20.0, -26.0], sx: 1.07, sy: 0.95, ..G },
        K { t: 1.0, hx: 6.0, hy: -84.0, lean: 0.36, tilt: -0.2, ff: [40.0, -10.0], fb: [-40.0, -12.0], af: [-10.0, 4.0], ab: [26.0, -24.0], ..G }],
    "backdash" => [K { hy: -86.0, lean: -0.02, ..G },
        K { t: 0.35, e: E::Out, oy: -14.0, hx: -8.0, hy: -92.0, lean: -0.24, tilt: 0.16, ff: [42.0, -18.0], fb: [-16.0, -26.0], af: [34.0, -20.0], ab: [40.0, -26.0], sx: 1.05, ..G },
        K { t: 0.8, e: E::In, hx: -4.0, hy: -80.0, lean: 0.12, ff: [36.0, -10.0], fb: [-34.0, -10.0], sx: 1.05, sy: 0.95, ..G },
        END],
    "airdash" => [K { spin: 0.2, ..AIR },
        K { t: 0.4, e: E::Out, spin: 0.62, hy: -100.0, lean: 0.36, tilt: -0.5, ff: [-10.0, -12.0], fb: [-26.0, -14.0], af: [-26.0, 24.0], ab: [58.0, -30.0], sx: 1.08, sy: 0.95, x: X::Yell, ..AIR },
        K { t: 1.0, spin: 0.3, lean: 0.2, ..AIR }],
    "airdashb" => [AIR,
        K { t: 0.4, e: E::Out, spin: -0.34, lean: -0.1, tilt: 0.24, ff: [46.0, -46.0], fb: [28.0, -36.0], af: [30.0, -20.0], ab: [40.0, -24.0], sx: 1.05, ..AIR },
        AIR_END],
    "roll" => [CR,
        K { t: 0.2, e: E::Lin, oy: 12.0, spin: 1.2, hy: -92.0, lean: 0.9, tilt: 0.6, ff: [28.0, -60.0], fb: [12.0, -56.0], af: [20.0, 34.0], ab: [16.0, 34.0], ..G },
        K { t: 0.85, e: E::Lin, oy: 12.0, spin: 5.6, hy: -92.0, lean: 0.9, tilt: 0.6, ff: [28.0, -60.0], fb: [12.0, -56.0], af: [20.0, 34.0], ab: [16.0, 34.0], ..G },
        K { t: 1.0, spin: TAU, ..CR }],
    "crouch" => [K { hy: -84.0, lean: 0.2, x: X::Calm, ..G }, K { t: 1.0, x: X::Calm, ..CR }],
    // kip-up from lying on the back
    "wakeup" => [K { spin: -1.55, oy: 62.0, ox: 4.0, hy: -100.0, lean: 0.0, ff: [2.0, -40.0], fb: [-6.0, -36.0], af: [10.0, -50.0], ab: [16.0, -50.0], hf: "open", hb: "open", ..G },
        K { t: 0.45, e: E::Out, spin: -0.7, oy: 18.0, hy: -92.0, lean: 0.4, ff: [40.0, -34.0], fb: [20.0, -28.0], af: [-10.0, -30.0], ab: [10.0, -40.0], ..G },
        K { t: 0.75, e: E::Out, spin: 0.0, oy: 0.0, hy: -64.0, lean: 0.36, ff: [30.0, -10.0], fb: [-26.0, -10.0], sx: 1.06, sy: 0.93, ..G },
        END],
    // ---------------------------------------------------------------- guard
    "block" => [K { hx: -2.0, ..G },
        K { t: 1.0, e: E::Out, hx: -7.0, hy: -92.0, lean: -0.04, tilt: 0.14, ff: [22.0, -10.0], fb: [-32.0, -10.0], af: [30.0, -34.0], ab: [20.0, -44.0], tw: 0.3, x: X::Focus, ..G }],
    "crouchBlock" => [CR,
        K { t: 1.0, e: E::Out, hx: -5.0, hy: -58.0, lean: 0.12, tilt: 0.0, af: [28.0, -32.0], ab: [20.0, -42.0], tw: 0.3, x: X::Focus, ..CR }],
    "blockhit" => [K { hx: -16.0, hy: -88.0, lean: -0.2, tilt: 0.22, ff: [26.0, -10.0], fb: [-36.0, -10.0], af: [24.0, -34.0], ab: [14.0, -42.0], tw: 0.5, sx: 0.96, x: X::Hurt, ..G },
        K { t: 1.0, hx: -7.0, hy: -92.0, lean: -0.04, tilt: 0.14, ff: [22.0, -10.0], fb: [-32.0, -10.0], af: [30.0, -34.0], ab: [20.0, -44.0], tw: 0.3, x: X::Focus, ..G }],
    "crouchBlockhit" => [K { hx: -12.0, hy: -54.0, lean: -0.02, af: [24.0, -32.0], ab: [14.0, -40.0], tw: 0.5, x: X::Hurt, ..CR },
        K { t: 1.0, hx: -5.0, hy: -58.0, lean: 0.12, tilt: 0.0, af: [28.0, -32.0], ab: [20.0, -42.0], tw: 0.3, x: X::Focus, ..CR }],
    // ---------------------------------------------------------------- getting hit
    // head snapped back
    "hithigh" => [K { hx: -8.0, hy: -98.0, lean: -0.42, tilt: -0.62, tw: 0.7, ff: [30.0, -16.0], fb: [-24.0, -10.0], af: [-16.0, -14.0], ab: [34.0, -46.0], hf: "open", hb: "open", sx: 0.97, sy: 1.03, x: X::Ouch, ..G },
        K { t: 0.3, e: E::Out, hx: -16.0, hy: -92.0, lean: -0.5, tilt: -0.4, tw: 0.8, ff: [28.0, -10.0], fb: [-36.0, -10.0], af: [-30.0, 6.0], ab: [26.0, -50.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 0.75, hx: -8.0, hy: -92.0, lean: -0.12, tilt: 0.1, tw: 0.3, fb: [-32.0, -10.0], af: [0.0, 6.0], ab: [24.0, -20.0], x: X::Hurt, ..G },
        END],
    // folded over a body shot
    "hitlow" => [K { hx: -14.0, hy: -90.0, lean: 0.5, tilt: 0.3, ff: [24.0, -12.0], fb: [-26.0, -10.0], af: [34.0, 16.0], ab: [30.0, 8.0], hf: "open", hb: "open", sx: 0.96, x: X::Shock, ..G },
        K { t: 0.3, e: E::Out, hx: -20.0, hy: -80.0, lean: 0.76, tilt: 0.34, ff: [22.0, -10.0], fb: [-36.0, -10.0], af: [16.0, 30.0], ab: [14.0, 26.0], hf: "open", hb: "open", x: X::Shock, ..G },
        K { t: 0.75, hx: -8.0, hy: -84.0, lean: 0.36, tilt: 0.1, fb: [-32.0, -10.0], af: [16.0, 10.0], ab: [20.0, 0.0], x: X::Hurt, ..G },
        END],
    // spun half round by a heavy hit
    "hitspin" => [K { hx: -6.0, hy: -98.0, lean: -0.3, tilt: -0.5, yaw: 0.5, tw: 1.0, af: [-30.0, -30.0], ab: [40.0, -40.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 0.3, e: E::Out, hx: -14.0, hy: -92.0, lean: 0.2, tilt: 0.3, yaw: 3.4, ff: [26.0, -16.0], fb: [-30.0, -10.0], af: [-40.0, -10.0], ab: [30.0, -20.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 0.62, e: E::Out, hx: -10.0, hy: -88.0, lean: 0.3, tilt: 0.2, yaw: TAU, ff: [30.0, -10.0], fb: [-34.0, -10.0], af: [4.0, 20.0], ab: [20.0, 6.0], x: X::Hurt, ..G },
        K { t: 1.0, yaw: TAU, ..G }],
    "held" => [K { hx: -4.0, hy: -100.0, lean: -0.24, tilt: -0.3, ff: [16.0, -20.0], fb: [-14.0, -14.0], af: [16.0, -16.0], ab: [22.0, -8.0], hf: "open", hb: "open", x: X::Shock, ..G },
        K { t: 0.5, hx: -4.0, hy: -100.0, lean: -0.3, tilt: -0.2, ff: [6.0, -14.0], fb: [-20.0, -24.0], af: [24.0, -8.0], ab: [16.0, -18.0], hf: "open", hb: "open", x: X::Shock, ..G },
        K { t: 1.0, hx: -4.0, hy: -100.0, lean: -0.24, tilt: -0.3, ff: [16.0, -20.0], fb: [-14.0, -14.0], af: [16.0, -16.0], ab: [22.0, -8.0], hf: "open", hb: "open", x: X::Shock, ..G }],
    // thrown up and over onto the back; the rig adds full turns for the big launches
    "tumble" => [K { spin: -0.35, hy: -100.0, lean: -0.5, tilt: -0.4, ff: [34.0, -34.0], fb: [4.0, -14.0], af: [24.0, 6.0], ab: [46.0, -4.0], hf: "open", hb: "open", sx: 0.95, sy: 1.06, x: X::Ouch, ..G },
        K { t: 0.35, e: E::Out, spin: -1.15, hy: -98.0, lean: -0.36, tilt: -0.3, ff: [46.0, -28.0], fb: [22.0, -8.0], af: [30.0, -44.0], ab: [44.0, -36.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 0.7, spin: -1.5, oy: 14.0, hy: -98.0, lean: -0.14, tilt: -0.24, ff: [30.0, -20.0], fb: [2.0, -10.0], af: [2.0, -62.0], ab: [30.0, -56.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 1.0, spin: -1.62, oy: 26.0, hy: -98.0, lean: -0.04, tilt: -0.2, ff: [22.0, -26.0], fb: [-6.0, -12.0], af: [-8.0, -62.0], ab: [26.0, -58.0], hf: "open", hb: "open", x: X::Ouch, ..G }],
    "bigtumble" => [K { spin: -0.5, hy: -100.0, lean: -0.6, tilt: -0.5, ff: [40.0, -40.0], fb: [8.0, -14.0], af: [26.0, 10.0], ab: [48.0, 0.0], hf: "open", hb: "open", sx: 0.93, sy: 1.1, x: X::Ouch, ..G },
        K { t: 0.3, e: E::Lin, spin: -2.9, hy: -96.0, lean: 0.3, tilt: -0.2, ff: [40.0, -50.0], fb: [10.0, -36.0], af: [30.0, -30.0], ab: [44.0, -20.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 0.62, e: E::Lin, spin: -5.4, hy: -96.0, lean: 0.4, tilt: -0.1, ff: [34.0, -46.0], fb: [2.0, -40.0], af: [10.0, -50.0], ab: [36.0, -44.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 1.0, e: E::Out, spin: -TAU - 1.6, oy: 26.0, hy: -98.0, lean: -0.04, tilt: -0.2, ff: [22.0, -26.0], fb: [-6.0, -12.0], af: [-8.0, -62.0], ab: [26.0, -58.0], hf: "open", hb: "open", x: X::Ouch, ..G }],
    // flat on the back: bounces once, then settles
    "down" => [K { spin: -1.62, oy: 60.0, ox: 3.0, hy: -100.0, lean: -0.05, tilt: -0.1, ff: [8.0, -26.0], fb: [-12.0, -14.0], af: [-10.0, -62.0], ab: [24.0, -60.0], hf: "open", hb: "open", sx: 0.94, x: X::Ouch, ..G },
        K { t: 0.3, e: E::Out, spin: -1.5, oy: 44.0, ox: 3.0, hy: -100.0, lean: 0.2, tilt: 0.1, ff: [20.0, -36.0], fb: [2.0, -24.0], af: [16.0, -52.0], ab: [34.0, -46.0], hf: "open", hb: "open", x: X::Ouch, ..G },
        K { t: 0.6, e: E::In, spin: -1.57, oy: 70.0, ox: 3.0, hy: -101.0, lean: 0.0, tilt: -0.12, ff: [-6.0, -12.0], fb: [-14.0, -10.0], af: [-16.0, -60.0], ab: [24.0, -58.0], hf: "open", hb: "open", x: X::Dazed, ..G },
        K { t: 1.0, spin: -1.57, oy: 70.0, ox: 3.0, hy: -101.0, lean: 0.0, tilt: -0.14, ff: [-10.0, -10.0], fb: [-16.0, -12.0], af: [-18.0, -60.0], ab: [24.0, -56.0], hf: "open", hb: "open", x: X::Dazed, ..G }],
    // knees give way, then over backwards
    "faint" => [K { hx: -4.0, lean: -0.2, tilt: -0.4, af: [4.0, 40.0], ab: [12.0, 40.0], hf: "open", hb: "open", x: X::Dazed, ..G },
        K { t: 0.45, e: E::Smooth, hx: -6.0, hy: -66.0, lean: -0.24, tilt: -0.4, ff: [30.0, -10.0], fb: [-26.0, -14.0], af: [0.0, 50.0], ab: [10.0, 48.0], hf: "open", hb: "open", x: X::Dazed, ..G },
        K { t: 1.0, e: E::In, spin: -1.57, oy: 70.0, ox: 3.0, hy: -101.0, lean: 0.0, tilt: -0.14, ff: [-10.0, -10.0], fb: [-16.0, -12.0], af: [-18.0, -60.0], ab: [24.0, -56.0], hf: "open", hb: "open", x: X::Dazed, ..G }],
    // ---------------------------------------------------------------- throws
    "reach" => [G,
        K { t: 0.6, e: E::Out, hx: 18.0, hy: -84.0, lean: 0.34, af: [54.0, 2.0], ab: [44.0, -6.0], ff: [50.0, -10.0], fb: [-34.0, -12.0], hf: "open", hb: "open", x: X::Yell, ..G },
        END],
    "lift" => [K { hx: 14.0, hy: -84.0, lean: 0.3, af: [46.0, 0.0], ab: [36.0, -6.0], ff: [44.0, -10.0], x: X::Yell, ..G },
        K { t: 0.4, e: E::Smooth, hx: 4.0, hy: -72.0, lean: 0.36, af: [44.0, 10.0], ab: [32.0, 6.0], ff: [40.0, -10.0], fb: [-32.0, -10.0], x: X::Focus, ..G },
        K { t: 1.0, e: E::Out, hx: -4.0, hy: -98.0, lean: -0.26, tilt: -0.1, af: [40.0, -46.0], ab: [32.0, -50.0], ff: [32.0, -10.0], fb: [-32.0, -10.0], x: X::Yell, ..G }],
    "toss" => [K { hx: -6.0, hy: -96.0, lean: -0.26, af: [36.0, -48.0], ab: [28.0, -52.0], ff: [32.0, -10.0], fb: [-32.0, -10.0], x: X::Yell, ..G },
        K { t: 0.3, e: E::Out, hx: 22.0, hy: -78.0, lean: 0.56, af: [64.0, 10.0], ab: [48.0, 14.0], ff: [52.0, -10.0], fb: [-38.0, -16.0], hf: "open", hb: "open", x: X::Yell, ..G },
        K { t: 0.6, hx: 20.0, hy: -78.0, lean: 0.52, af: [44.0, 40.0], ab: [32.0, 40.0], ff: [52.0, -10.0], fb: [-36.0, -14.0], hf: "open", hb: "open", ..G },
        END],
    // ---------------------------------------------------------------- specials
    "throwout" => [G, // projectile
        K { t: 0.36, e: E::Smooth, hx: -14.0, hy: -84.0, lean: -0.12, af: [-34.0, -4.0], ab: [-14.0, 6.0], tw: -1.0, fb: [-36.0, -10.0], hf: "open", hb: "open", x: X::Focus, ..G },
        K { t: 0.5, e: E::Out, hx: 26.0, hy: -80.0, lean: 0.34, af: [68.0, -6.0], ab: [46.0, 2.0], tw: 0.8, ff: [58.0, -10.0], fb: [-46.0, -14.0], hf: "open", hb: "open", x: X::Yell, ..G },
        K { t: 0.8, e: E::Lin, hx: 28.0, hy: -80.0, lean: 0.34, af: [68.0, -4.0], ab: [46.0, 4.0], tw: 0.8, ff: [58.0, -10.0], fb: [-44.0, -14.0], hf: "open", hb: "open", x: X::Yell, ..G },
        END],
    "beam" => [G,
        K { t: 0.45, e: E::Smooth, hx: -16.0, hy: -78.0, lean: -0.06, af: [-20.0, 16.0], ab: [-26.0, 14.0], tw: -0.8, fb: [-40.0, -10.0], hf: "open", hb: "open", x: X::Focus, ..G },
        K { t: 0.6, e: E::Out, hx: 14.0, hy: -80.0, lean: 0.2, af: [66.0, -8.0], ab: [44.0, 0.0], tw: 0.5, ff: [56.0, -10.0], fb: [-52.0, -10.0], hf: "open", hb: "open", x: X::Yell, ..G },
        K { t: 0.85, e: E::Lin, hx: 6.0, hy: -80.0, lean: 0.12, af: [66.0, -8.0], ab: [44.0, 0.0], tw: 0.5, ff: [56.0, -10.0], fb: [-54.0, -10.0], hf: "open", hb: "open", x: X::Yell, ..G },
        END],
    "summon" => [G,
        K { t: 0.3, e: E::Smooth, hx: -2.0, hy: -78.0, lean: 0.24, af: [18.0, 30.0], ab: [12.0, 26.0], x: X::Focus, ..G },
        K { t: 0.55, e: E::Back, hy: -106.0, lean: -0.14, tilt: -0.3, af: [18.0, -68.0], ab: [40.0, -56.0], hf: "point", hb: "open", sy: 1.05, x: X::Yell, ..G },
        K { t: 0.8, e: E::In, hx: 6.0, hy: -84.0, lean: 0.24, af: [60.0, 20.0], ab: [20.0, 10.0], hf: "point", x: X::Yell, ..G },
        END],
    "guardup" => [G,
        K { t: 0.4, e: E::Back, hx: -2.0, hy: -84.0, lean: 0.0, af: [44.0, -30.0], ab: [44.0, 14.0], ff: [34.0, -10.0], fb: [-36.0, -10.0], hf: "open", hb: "open", x: X::Yell, ..G },
        K { t: 1.0, hx: -2.0, hy: -86.0, lean: 0.0, af: [44.0, -28.0], ab: [44.0, 12.0], ff: [34.0, -10.0], fb: [-36.0, -10.0], hf: "open", hb: "open", x: X::Focus, ..G }],
    "rushdown" => [K { hx: -8.0, hy: -80.0, lean: 0.1, af: [-40.0, -4.0], tw: -1.2, fb: [-40.0, -10.0], x: X::Focus, ..G }, // dash special
        K { t: 0.35, e: E::Out, oy: -8.0, hx: 16.0, hy: -92.0, spin: 0.34, lean: 0.4, tilt: -0.5, tw: 1.3, af: [70.0, -12.0], ab: [-26.0, 14.0], ff: [10.0, -26.0], fb: [-42.0, -14.0], sx: 1.08, sy: 0.95, x: X::Yell, ..G },
        K { t: 0.6, e: E::Lin, oy: -6.0, hx: 18.0, hy: -92.0, spin: 0.34, lean: 0.42, tilt: -0.5, tw: 1.3, af: [70.0, -8.0], ab: [-28.0, 16.0], ff: [14.0, -24.0], fb: [-40.0, -14.0], sx: 1.08, sy: 0.95, x: X::Yell, ..G },
        END],
    "rocketup" => [K { hy: -62.0, lean: 0.4, af: [-6.0, 32.0], tw: -1.0, sx: 1.07, sy: 0.92, x: X::Focus, ..G }, // rising uppercut special
        K { t: 0.45, e: E::Out, hy: -108.0, lean: -0.1, tilt: -0.3, yaw: -0.4, af: [20.0, -69.0], ab: [-4.0, 14.0], tw: 1.3, ff: [22.0, -58.0], fb: [-8.0, -12.0], sx: 0.93, sy: 1.1, x: X::Yell, ..G },
        K { t: 0.75, e: E::Lin, hy: -106.0, lean: -0.14, tilt: -0.3, yaw: -TAU, af: [16.0, -69.0], ab: [-6.0, 16.0], tw: 1.3, ff: [24.0, -54.0], fb: [-8.0, -14.0], sx: 0.95, sy: 1.06, x: X::Yell, ..G },
        K { t: 1.0, yaw: -TAU, hy: -86.0, ..G }],
    "leap" => [K { hy: -62.0, lean: 0.3, af: [0.0, 30.0], ab: [10.0, 30.0], sx: 1.07, sy: 0.92, x: X::Focus, ..G },
        K { t: 0.5, e: E::Out, hy: -104.0, lean: -0.2, tilt: -0.1, af: [-6.0, -68.0], ab: [10.0, -68.0], ff: [28.0, -60.0], fb: [2.0, -40.0], sy: 1.06, x: X::Yell, ..G },
        K { t: 1.0, hy: -104.0, lean: -0.3, tilt: -0.1, af: [-16.0, -66.0], ab: [0.0, -68.0], ff: [30.0, -64.0], fb: [6.0, -46.0], x: X::Yell, ..G }],
    "meteor" => [K { spin: 0.5, hy: -100.0, lean: 0.3, af: [30.0, 50.0], ab: [24.0, 50.0], ff: [10.0, -60.0], fb: [-14.0, -54.0], sy: 1.05, x: X::Yell, ..G }, // coming down fists first
        K { t: 1.0, spin: 0.75, hy: -100.0, lean: 0.36, af: [28.0, 58.0], ab: [22.0, 58.0], ff: [4.0, -62.0], fb: [-20.0, -56.0], sy: 1.06, x: X::Yell, ..G }],
    "meteorland" => [K { hx: 10.0, hy: -46.0, lean: 0.8, tilt: -0.2, af: [26.0, 44.0], ab: [20.0, 42.0], ff: [40.0, -10.0], fb: [-34.0, -12.0], sx: 1.14, sy: 0.84, x: X::Yell, ..G },
        K { t: 0.5, hx: 8.0, hy: -52.0, lean: 0.7, tilt: -0.3, af: [24.0, 40.0], ab: [18.0, 40.0], ff: [40.0, -10.0], fb: [-34.0, -12.0], x: X::Yell, ..G },
        K { t: 1.0, hy: -76.0, lean: 0.24, ..G }],
    "superdash" => [K { spin: 0.4, oy: -10.0, hx: 10.0, hy: -92.0, lean: 0.44, tilt: -0.5, af: [66.0, -20.0], ab: [40.0, -20.0], ff: [-6.0, -20.0], fb: [-40.0, -14.0], tw: 0.6, sx: 1.12, sy: 0.92, x: X::Yell, ..G },
        K { t: 1.0, spin: 0.4, oy: -10.0, hx: 10.0, hy: -92.0, lean: 0.46, tilt: -0.5, af: [66.0, -16.0], ab: [40.0, -16.0], ff: [-4.0, -22.0], fb: [-38.0, -12.0], tw: 0.6, sx: 1.12, sy: 0.92, x: X::Yell, ..G }],
}

// ================================================================ walking and running (phase 0..1 = one full stride)
/// Distance covered by one full walk / run cycle at scale 1: the phase comes from the distance walked, so feet never slide.
pub const WALK_STRIDE: f32 = 148.0;
pub const RUN_STRIDE: f32 = 250.0;
fn foot(ph: f32, reach: f32, lift: f32, stance: f32) -> [f32; 2] {
    let p = ph.rem_euclid(1.0);
    if p < stance { let k = p / stance; [reach * (0.5 - k), -10.0] } // planted, travelling backwards under the body
    else { let k = (p - stance) / (1.0 - stance); let s = k * k * (3.0 - 2.0 * k); [reach * (s - 0.5), -10.0 - (k * PI).sin() * lift] }
}
pub fn walk(ph: f32) -> K {
    let s = (ph * TAU).sin(); let bob = (ph * TAU * 2.0).cos();
    let (a, b) = (foot(ph, WALK_STRIDE * 0.5 * 0.92, 17.0, 0.56), foot(ph + 0.5, WALK_STRIDE * 0.5 * 0.92, 17.0, 0.56));
    K { hy: -96.0 + bob * 2.4, hx: 2.0, lean: 0.12 + s * 0.02, tw: s * 0.28, tilt: -0.02, ff: [a[0] + 6.0, a[1]], fb: [b[0] - 4.0, b[1]],
        af: [29.0 + s * 5.0, -14.0 + bob * 1.5], ab: [31.0 - s * 5.0, -22.0 - bob * 1.2], x: X::Calm, ..G }
}
pub fn run(ph: f32) -> K {
    let s = (ph * TAU).sin(); let bob = (ph * TAU * 2.0 + 0.6).cos();
    let (a, b) = (foot(ph, 108.0, 46.0, 0.36), foot(ph + 0.5, 108.0, 46.0, 0.36));
    K { hy: -92.0 - bob * 6.0, hx: 8.0, lean: 0.42, tilt: -0.3, tw: -s * 0.7, ff: a, fb: b, oy: -(bob.max(0.0)) * 5.0,
        af: [14.0 - s * 36.0, -8.0 - s * 14.0], ab: [16.0 + s * 34.0, -8.0 + s * 14.0], x: X::Grit, ..G }
}

// ================================================================ sampling and blending
fn mixf(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn mix2(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] { [mixf(a[0], b[0], k), mixf(a[1], b[1], k)] }
/// Blend the moving parts; hands, face and layering come from whichever key is nearer.
pub fn blend(a: &K, b: &K, k: f32) -> K {
    let n = if k < 0.5 { a } else { b };
    K { t: 0.0, e: E::Lin, hx: mixf(a.hx, b.hx, k), hy: mixf(a.hy, b.hy, k), lean: mixf(a.lean, b.lean, k), tilt: mixf(a.tilt, b.tilt, k),
        ff: mix2(a.ff, b.ff, k), fb: mix2(a.fb, b.fb, k), af: mix2(a.af, b.af, k), ab: mix2(a.ab, b.ab, k),
        spin: mixf(a.spin, b.spin, k), yaw: mixf(a.yaw, b.yaw, k), tw: mixf(a.tw, b.tw, k), sx: mixf(a.sx, b.sx, k), sy: mixf(a.sy, b.sy, k),
        ox: mixf(a.ox, b.ox, k), oy: mixf(a.oy, b.oy, k), ef: mixf(a.ef, b.ef, k), eb: mixf(a.eb, b.eb, k), hf: n.hf, hb: n.hb,
        over: a.over || b.over, x: n.x }
}
/// The pose of a clip at t (0..1).
pub fn sample(name: &str, t: f32) -> Option<K> {
    match name { "walk" => return Some(walk(t)), "run" => return Some(run(t)), _ => {} }
    let ks = keys(name)?;
    let t = t.clamp(0.0, 1.0);
    let i = ks.iter().rposition(|k| k.t <= t).unwrap_or(0);
    if i + 1 >= ks.len() { return Some(ks[ks.len() - 1]); }
    let (a, b) = (&ks[i], &ks[i + 1]);
    let k = b.e.at((t - a.t) / (b.t - a.t).max(1e-4));
    let mut p = blend(a, b, k);
    if b.over { p.over = true; }
    Some(p)
}

// ================================================================ the rig: one per fighter on screen
/// Cloth and hair swing for the fighter being drawn (roster.rs reads it): tie angle, coat-hem angle, hair push (x, y).
#[derive(Clone, Copy, Debug, Default)]
pub struct Sway { pub tie: f32, pub hem: f32, pub hair: f32, pub lift: f32 }
thread_local! { static SWAY: Cell<Sway> = const { Cell::new(Sway { tie: 0.0, hem: 0.0, hair: 0.0, lift: 0.0 }) }; }
pub fn sway() -> Sway { SWAY.with(|s| s.get()) }
pub fn set_sway(s: Sway) -> Sway { SWAY.with(|c| c.replace(s)) }

#[derive(Clone, Copy, Debug, Default)]
struct Spring { x: f32, v: f32 }
impl Spring {
    fn to(&mut self, target: f32, k: f32, damp: f32, dt: f32) { self.v += ((target - self.x) * k - self.v * damp) * dt; self.x += self.v * dt; }
}

#[derive(Clone, Debug)]
pub struct Rig {
    name: &'static str, act: u64, from: K, shown: K, k: f32, dur: f32,
    turn: f32, face: f32, vx: f32, vy: f32, px: f32, py: f32, tie: Spring, hem: Spring, hair: Spring, lift: Spring, live: bool,
}
impl Default for Rig {
    fn default() -> Self {
        Rig { name: "", act: 0, from: G, shown: G, k: 1.0, dur: 0.1, turn: 0.0, face: 1.0, vx: 0.0, vy: 0.0, px: 0.0, py: 0.0,
            tie: Spring::default(), hem: Spring::default(), hair: Spring::default(), lift: Spring::default(), live: false }
    }
}
/// Seconds to blend into a clip: attacks and hits snap in, everything calmer eases.
fn blend_time(from: &str, to: &str) -> f32 {
    if to.starts_with("hit") || to == "tumble" || to == "bigtumble" || to == "down" || to.ends_with("Blockhit") || to == "blockhit" { return 0.035; }
    match to {
        "idle" => if matches!(from, "walk" | "run") { 0.16 } else { 0.13 },
        "walk" => 0.1, "run" => 0.1, "crouch" => 0.07, "block" | "crouchBlock" => 0.05, "land" => 0.03, "rise" | "flip" => 0.045,
        "wakeup" | "faint" => 0.05, "dash" | "backdash" | "airdash" | "roll" => 0.05,
        "victory" | "intro" | "stash" | "dizzy" | "greenout" => 0.16,
        _ => 0.045,
    }
}
impl Rig {
    /// Blend toward this frame's pose. `act` changes whenever a new move starts (so the same clip twice still restarts cleanly).
    pub fn step(&mut self, name: &'static str, act: u64, target: K, x: f32, y: f32, facing: f32, dt: f32) -> K {
        let first = !self.live || (x - self.px).abs() > 260.0;
        if first { *self = Rig { name, act, from: target, shown: target, face: facing, px: x, py: y, live: true, ..Default::default() }; }
        if name != self.name || act != self.act {
            self.dur = blend_time(self.name, name);
            self.from = self.shown;
            // start the turn-overs from the nearest equivalent angle, so a finished spin does not unwind
            self.from.yaw = near_angle(self.from.yaw, target.yaw); self.from.spin = near_angle(self.from.spin, target.spin);
            self.name = name; self.act = act; self.k = 0.0;
        }
        self.k = (self.k + dt / self.dur.max(0.01)).min(1.0);
        let k = E::Smooth.at(self.k);
        let mut p = if self.k >= 1.0 { target } else { blend(&self.from, &target, k) };
        if self.k < 1.0 { p.hf = target.hf; p.hb = target.hb; p.x = target.x; }
        self.shown = p;
        if facing != self.face { self.face = facing; self.turn = PI; }
        self.turn = (self.turn - dt * 24.0).max(0.0);
        p.yaw += self.turn;
        // cloth and hair: springs pulled by how the body speeds up, slows down, leans and falls
        if dt > 0.0 {
            let (vx, vy) = ((x - self.px) / dt * facing, (y - self.py) / dt);
            let (ax, ay) = ((vx - self.vx).clamp(-900.0, 900.0), (vy - self.vy).clamp(-900.0, 900.0));
            self.vx = vx; self.vy = vy; self.px = x; self.py = y;
            let steps = 2; let h = (dt / steps as f32).min(0.012);
            self.tie.v += -ax * 0.012; self.hem.v += -ax * 0.008; self.hair.v += -ax * 0.05; self.lift.v += -ay * 0.05;
            for _ in 0..steps {
                self.tie.to((-vx * 0.0016 - p.lean * 0.7 - vy * 0.0002).clamp(-1.9, 1.2), 150.0, 9.0, h);
                self.hem.to((-vx * 0.0007 - p.tw * 0.05).clamp(-0.6, 0.45), 130.0, 10.0, h);
                self.hair.to((-vx * 0.007).clamp(-7.0, 7.0), 190.0, 12.0, h);
                self.lift.to((vy * 0.006).clamp(-7.0, 9.0), 190.0, 12.0, h);
            }
            for s in [&mut self.tie, &mut self.hem, &mut self.hair, &mut self.lift] { if !s.x.is_finite() || !s.v.is_finite() { *s = Spring::default(); } }
            self.tie.x = self.tie.x.clamp(-2.4, 1.6); self.hem.x = self.hem.x.clamp(-0.8, 0.6); self.hair.x = self.hair.x.clamp(-11.0, 11.0); self.lift.x = self.lift.x.clamp(-10.0, 12.0);
        }
        p
    }
    pub fn sway(&self) -> Sway { Sway { tie: self.tie.x, hem: self.hem.x, hair: self.hair.x, lift: self.lift.x } }
}
fn near_angle(a: f32, target: f32) -> f32 { a + ((target - a) / TAU).round() * TAU }
