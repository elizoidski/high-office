// HIGH OFFICE — the 3D stages. Each fight location is a real set built from geometry (sets.rs), lit per pixel, with a
// reflecting floor, sun or lamp shadows, a crowd, and light beams; the fighters stay hand-drawn 2D and are given
// light, rim light, shadows and reflections of their own. finish() is the last pass over the picture: glow, colour
// grading, shockwaves, speed blur. All of it is drawing only: nothing here is read by the simulation.
pub mod sets;
mod shaders;

use std::rc::Rc;

use glow::HasContext;

use crate::garage::engine::{compile, free_mesh, free_target, mul, tex_params, upload, Mesh, Prog, Target, M4, MB, QUAD_VS};
use crate::gfx::{Ctx, Img};
use shaders as sh;

pub type V3 = [f32; 3];
type Gl = Rc<glow::Context>;

/// What the camera sees. `cx, cy` = the point of the fighters' plane at the middle of the screen (game pixels), `z` = zoom.
/// `d` = how far back the camera stands (stage units: 1 = 100 px), `ey` = its height: both change the depth of the set
/// without moving the fighters on screen. `yaw` turns the set a little behind them.
#[derive(Clone, Copy, Debug)]
pub struct View { pub cx: f32, pub cy: f32, pub z: f32, pub roll: f32, pub d: f32, pub ey: f32, pub yaw: f32 }
impl Default for View { fn default() -> Self { View { cx: 1000.0, cy: 360.0, z: 1.0, roll: 0.0, d: 9.0, ey: 1.9, yaw: 0.0 } } }
impl View {
    /// game world pixels -> screen
    pub fn apply(&self, c: &mut Ctx) { c.translate(640.0, 360.0); if self.roll != 0.0 { c.rotate(self.roll); } c.scale(self.z, self.z); c.translate(-self.cx, -self.cy); }
    pub fn to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        let (s, k) = self.roll.sin_cos(); let (dx, dy) = ((x - self.cx) * self.z, (y - self.cy) * self.z);
        (640.0 + k * dx - s * dy, 360.0 + s * dx + k * dy)
    }
    /// stage units on the fighters' plane -> texture coordinates of the screen, as two rows
    fn uv_rows(&self) -> [V3; 2] {
        let (s, k) = self.roll.sin_cos(); let z = self.z; let oy = 600.0 - self.cy;
        let sx = [z * k * 100.0, z * s * 100.0, 640.0 + z * (-k * self.cx - s * oy)];
        let sy = [z * s * 100.0, -z * k * 100.0, 360.0 + z * (-s * self.cx + k * oy)];
        [[sx[0] / 1280.0, sx[1] / 1280.0, sx[2] / 1280.0], [-sy[0] / 720.0, -sy[1] / 720.0, 1.0 - sy[2] / 720.0]]
    }
    fn inv_rows(&self) -> [V3; 2] {
        let [a, b] = self.uv_rows(); let det = a[0] * b[1] - a[1] * b[0]; let d = if det.abs() < 1e-9 { 1.0 } else { det };
        [[b[1] / d, -a[1] / d, (a[1] * b[2] - b[1] * a[2]) / d], [-b[0] / d, a[0] / d, (b[0] * a[2] - a[0] * b[2]) / d]]
    }
    fn shift(&self) -> f32 { (100.0 * self.z * self.ey - self.z * (600.0 - self.cy)) / 360.0 }
    fn focal(&self) -> (f32, f32) { let s = 100.0 * self.z * self.d; (s / 640.0, s / 360.0) }
    fn eye(&self) -> V3 { [self.cx / 100.0, self.ey, self.d] }
    fn matrix(&self) -> M4 {
        let (fx, fy) = self.focal(); let (n, f) = (NEAR, FAR);
        let mut p = [0.0; 16]; p[0] = fx; p[5] = fy; p[9] = -self.shift(); p[10] = (f + n) / (n - f); p[11] = -1.0; p[14] = 2.0 * f * n / (n - f);
        let e = self.eye(); let (s, k) = self.yaw.sin_cos();
        // turn about the fighters, not about the camera
        let v: M4 = [k, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, k, 0.0, -k * e[0], -e[1], s * e[0] - e[2], 1.0];
        let m = mul(&p, &v); if self.roll == 0.0 { return m; }
        let (s, k) = self.roll.sin_cos();
        let r: M4 = [k, -s * 1280.0 / 720.0, 0.0, 0.0, s * 720.0 / 1280.0, k, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        mul(&r, &m)
    }
}
const NEAR: f32 = 0.5;
const FAR: f32 = 260.0;
const LMAX: usize = 14;

/// How a lamp behaves over time.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Fx { #[default] Steady, Flicker, Beat, Cycle, Fire, Flash, Pulse }
#[derive(Clone, Copy, Debug)]
pub struct Lamp { pub p: V3, pub r: f32, pub c: V3, pub k: f32, pub fx: Fx, pub ph: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Sky { pub top: V3, pub mid: V3, pub low: V3, pub sun: V3, pub sun_c: V3, pub stars: f32, pub clouds: f32, pub size: f32, pub moon: bool }
/// Look of a whole stage.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    pub amb_s: V3, pub amb_g: V3, pub fog: V3, pub fog_d: f32, pub fog_low: f32, pub key: V3, pub key_c: V3, pub sky: Option<Sky>,
    pub wet: f32, pub refl: f32, pub expo: f32, pub shaft: f32, pub grade: [V3; 2], pub sat: f32, pub part: (f32, f32, f32, i32), pub led: [f32; 4], pub windows: f32, pub crowd_lit: f32,
    /// what the shadow map covers: its middle, half its width and half its height
    pub box_: (V3, f32, f32),
    /// how far up the house lights are (lamps built with a strength over 100 follow it), and for a room with an open side:
    /// the light outside with the z of the wall, and the opening in that wall (left, right, height, 1 = there is one)
    pub house: f32, pub out: [f32; 4], pub door: [f32; 4],
}
impl Default for Mood {
    fn default() -> Self {
        Mood { amb_s: [0.1; 3], amb_g: [0.05; 3], fog: [0.02, 0.02, 0.03], fog_d: 0.01, fog_low: 0.0, key: [0.3, 0.8, 0.5], key_c: [0.0; 3], sky: None, wet: 0.0, refl: 0.6, expo: 1.0, shaft: 0.0,
            grade: [[0.96, 0.98, 1.05], [1.04, 1.01, 0.97]], sat: 1.12, part: (0.0, 0.02, 0.012, 90), led: [10.0, 2.0, 0.0, 4.0], windows: 1.0, crowd_lit: 1.0, box_: ([10.0, 1.5, -6.0], 22.0, 15.0), house: 1.0, out: [0.0, 0.0, 0.0, -999.0], door: [0.0; 4] }
    }
}
/// A canvas-drawn texture area: u0, v0, u1, v1 (v up).
pub type Uv = [f32; 4];
pub struct TexSet { pub mb: MB, pub emis: f32, pub cut: f32, pub wave: [f32; 4], pub alpha: f32, pub src: u8 }
/// Someone watching: where they stand, who, how tall, and whether they sit.
#[derive(Clone, Copy, Debug)]
pub struct Fan { pub p: V3, pub who: usize, pub s: f32, pub sit: bool, pub flip: bool, pub ph: f32 }

/// The parts a set is made of while it is being built (sets.rs).
#[derive(Default)]
pub struct Build { pub o: MB, pub roof: MB, pub floor: MB, pub glass: MB, pub glow: MB, pub beam: MB, pub tex: Vec<TexSet>, pub lamps: Vec<Lamp>, pub mood: Mood, pub fans: Vec<Fan>, pub shelf: (f32, f32, f32), pub seed: u32,
    /// things that move as a whole, drawn with their own matrix (the garage car, its door, the dog's legs), and plain shapes that only cast shadows
    pub parts: Vec<(&'static str, MB)>, pub shade: MB }
/// Moving parts, rebuilt every frame.
#[derive(Default)]
pub struct Moving { pub o: MB, pub glass: MB, pub glow: MB, pub beam: MB, pub lamps: Vec<Lamp> }
/// Camera numbers shared by every pass over the scene. `basis` = the camera's right, up and back directions in the world.
#[derive(Clone, Copy)]
struct Lens { vp: M4, eye: V3, fx: f32, fy: f32, near: f32, focus: f32, sky: (f32, f32), roll: f32, basis: [V3; 3], dust: [f32; 4] }
/// A run of triangles in the frame's picture mesh that uses one canvas picture (screens, labels, fish, people).
pub struct Pic { pub tex: glow::Texture, pub emis: f32, pub cut: f32, pub alpha: f32, pub from: usize, pub to: usize }
/// A free walk through a set (the garage): the caller owns the camera, the lamps and everything that moves.
pub struct RoomShot<'a> { pub stage: &'static str, pub t: f32, /// 1 on the music's beat, falling to 0 before the next
    pub beat: f32, pub vp: M4, pub eye: V3, pub basis: [V3; 3], pub focal: (f32, f32), pub near: f32, pub mood: Mood, pub lamps: &'a [Lamp], pub mv: &'a Moving, pub pic_mb: &'a MB, pub pics: &'a [Pic], pub parts: &'a [(&'static str, M4)], pub drift: f32, pub blur: f32, pub dust: [f32; 4] }

struct DynMesh { vao: glow::VertexArray, vbo: glow::Buffer, count: i32, cap: usize }
struct Built { id: &'static str, o: Option<Mesh>, roof: Option<Mesh>, floor: Option<Mesh>, glass: Option<Mesh>, glow: Option<Mesh>, beam: Option<Mesh>, tex: Vec<(Mesh, f32, f32, [f32; 4], f32, u8)>, atlas: Img, atlas_t: glow::Texture, lamps: Vec<Lamp>, mood: Mood, fans: Vec<Fan>, shadow: Option<(glow::Framebuffer, glow::Texture, M4)>, parts: Vec<(&'static str, Mesh)>, shade: Option<Mesh>, last: f32 }

struct Progs { set: Prog, glow: Prog, sky: Prog, part: Prog, ao: Prog, tone: Prog, down: Prog, blur: Prog, up: Prog, actor: Prog, post: Prog, depth: Prog }
/// Colour + depth, optionally multisampled with resolve textures.
struct Scene { ms: Option<(glow::Framebuffer, glow::Renderbuffer, glow::Renderbuffer)>, fb: glow::Framebuffer, tex: glow::Texture, depth: glow::Texture, w: i32, h: i32 }
struct Wrapped { t: Target, img: Img }
struct Bufs {
    key: (u32, u32, u8), scene: Scene, refl: Option<Scene>, ao: Option<[Target; 1]>, tone: Wrapped, post: Wrapped, actors: Img, actors_t: glow::Texture, lit: Wrapped,
    pack: Target, b1: [Target; 2], b2: [Target; 2], bloom: Vec<Target>, frame: Option<(Img, glow::Texture)>,
}
/// Everything the picture needs from the game this frame.
#[derive(Clone, Copy, Debug)]
pub struct Shot<'a> { pub stage: &'static str, pub view: View, pub t: f32, pub dt: f32, pub hype: f32, pub dim: f32, pub blur: f32, pub flashes: &'a [Lamp], pub actors: bool, pub fans: bool }
/// Screen finish.
#[derive(Clone, Copy, Debug)]
pub struct Finish { pub t: f32, pub ab: f32, pub vig: f32, pub inv: f32, pub rad: f32, pub ctr: (f32, f32), pub waves: [[f32; 4]; 4], pub bars: f32, pub fade: f32, pub bloom: f32 }
impl Default for Finish { fn default() -> Self { Finish { t: 0.0, ab: 0.0, vig: 0.42, inv: 0.0, rad: 0.0, ctr: (0.5, 0.5), waves: [[0.0; 4]; 4], bars: 0.0, fade: 0.0, bloom: 0.9 } } }

pub struct Set3D {
    gl: Gl, p: Progs, vao: glow::VertexArray, noise: glow::Texture, white: glow::Texture, no_shadow: glow::Texture, fans_t: glow::Texture, pub tv: Img, tv_t: glow::Texture, built: Vec<Built>, bufs: Option<Bufs>,
    dyn_o: DynMesh, dyn_glass: DynMesh, dyn_glow: DynMesh, dyn_beam: DynMesh, dyn_fans: DynMesh, dyn_act: DynMesh, dyn_pics: DynMesh, last_mood: Mood,
    /// 3 = everything, 2 = lighter, 1 = least; the frame timer lowers it on slow machines
    pub tier: u8, slow: f32, frames: u32, pub auto: bool,
}

// ------------------------------------------------------------------ small GL helpers
fn dyn_mesh(gl: &glow::Context) -> Result<DynMesh, String> {
    unsafe {
        let vao = gl.create_vertex_array()?; let vbo = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        for (loc, size, off) in [(0u32, 3i32, 0i32), (1, 3, 3), (2, 4, 6), (3, 2, 10)] { gl.enable_vertex_attrib_array(loc); gl.vertex_attrib_pointer_f32(loc, size, glow::FLOAT, false, 48, off * 4); }
        gl.bind_vertex_array(None); gl.bind_buffer(glow::ARRAY_BUFFER, None);
        Ok(DynMesh { vao, vbo, count: 0, cap: 0 })
    }
}
fn fill_dyn(gl: &glow::Context, m: &mut DynMesh, mb: &MB) {
    m.count = (mb.d.len() / 12) as i32; if mb.d.is_empty() { return; }
    unsafe {
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.vbo));
        let bytes: &[u8] = std::slice::from_raw_parts(mb.d.as_ptr() as *const u8, mb.d.len() * 4);
        if bytes.len() > m.cap { m.cap = bytes.len() * 3 / 2; gl.buffer_data_size(glow::ARRAY_BUFFER, m.cap as i32, glow::DYNAMIC_DRAW); }
        gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
    }
}
fn tex2d(gl: &glow::Context, w: i32, h: i32, internal: u32, format: u32, ty: u32, filter: u32) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?; gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, internal as i32, w, h, 0, format, ty, glow::PixelUnpackData::Slice(None));
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, filter), (glow::TEXTURE_MAG_FILTER, filter), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
        gl.bind_texture(glow::TEXTURE_2D, None); Ok(t)
    }
}
fn scene(gl: &glow::Context, w: i32, h: i32, samples: i32) -> Result<Scene, String> {
    unsafe {
        let tex = tex2d(gl, w, h, glow::RGB10_A2, glow::RGBA, glow::UNSIGNED_INT_2_10_10_10_REV, glow::LINEAR)?;
        let depth = tex2d(gl, w, h, glow::DEPTH_COMPONENT24, glow::DEPTH_COMPONENT, glow::UNSIGNED_INT, glow::NEAREST)?;
        let fb = gl.create_framebuffer()?; gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(depth), 0);
        if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE { return Err("scene buffer".into()); }
        let mut ms = None;
        if samples > 1 {
            let (mfb, c, d) = (gl.create_framebuffer()?, gl.create_renderbuffer()?, gl.create_renderbuffer()?);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(c)); gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, glow::RGB10_A2, w, h);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(d)); gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, glow::DEPTH_COMPONENT24, w, h);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(mfb));
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(c));
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(d));
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE { ms = Some((mfb, c, d)); }
            else { gl.delete_framebuffer(mfb); gl.delete_renderbuffer(c); gl.delete_renderbuffer(d); }
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        Ok(Scene { ms, fb, tex, depth, w, h })
    }
}
fn free_scene(gl: &glow::Context, s: &Scene) {
    unsafe { if let Some((f, c, d)) = s.ms { gl.delete_framebuffer(f); gl.delete_renderbuffer(c); gl.delete_renderbuffer(d); } gl.delete_framebuffer(s.fb); gl.delete_texture(s.tex); gl.delete_texture(s.depth); }
}
fn tgt(gl: &glow::Context, w: i32, h: i32) -> Result<Target, String> { crate::garage::engine::target(gl, w.max(1) as u32, h.max(1) as u32, false).ok_or_else(|| "target".into()) }
/// Tiling noise: height, its two slopes, and fine grain.
fn noise_tex(gl: &glow::Context) -> Result<glow::Texture, String> {
    const N: usize = 256;
    let hash = |x: usize, y: usize, s: u32| -> f32 { let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(2246822519)); h = (h ^ (h >> 13)).wrapping_mul(1274126177); ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0 };
    let mut hgt = vec![0.0f32; N * N];
    let (mut amp, mut tot) = (1.0f32, 0.0f32);
    for o in 0..6u32 {
        let p = 4usize << o; let cell = N / p;
        for y in 0..N { for x in 0..N {
            let (ix, iy) = (x / cell, y / cell); let f = |v: usize| { let u = (v % cell) as f32 / cell as f32; u * u * (3.0 - 2.0 * u) }; let (fx, fy) = (f(x), f(y));
            let g = |a: usize, b: usize| hash((ix + a) % p, (iy + b) % p, o);
            let v = (g(0, 0) * (1.0 - fx) + g(1, 0) * fx) * (1.0 - fy) + (g(0, 1) * (1.0 - fx) + g(1, 1) * fx) * fy; hgt[y * N + x] += v * amp;
        } }
        tot += amp; amp *= 0.55;
    }
    let (mut lo, mut hi) = (f32::MAX, f32::MIN); for v in &mut hgt { *v /= tot; lo = lo.min(*v); hi = hi.max(*v); } for v in &mut hgt { *v = (*v - lo) / (hi - lo); }
    let mut px = vec![0u8; N * N * 4];
    for y in 0..N { for x in 0..N {
        let at = |a: usize, b: usize| hgt[(b % N) * N + a % N]; let i = (y * N + x) * 4; let e = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        px[i] = e(at(x, y)); px[i + 1] = e(0.5 + (at(x + 1, y) - at(x + N - 1, y)) * 2.6); px[i + 2] = e(0.5 + (at(x, y + 1) - at(x, y + N - 1)) * 2.6); px[i + 3] = e(hash(x, y, 77));
    } }
    unsafe {
        let t = gl.create_texture()?; gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, N as i32, N as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&px)));
        tex_params(gl, t, true, true); Ok(t)
    }
}

impl Set3D {
    pub fn new(c: &mut Ctx) -> Result<Set3D, String> {
        let gl = c.gl.clone().ok_or("no GL context")?;
        let mk = |vs: &str, fs: &str, u: &[&'static str]| compile(&gl, vs, &format!("{}{}", sh::COMMON, fs), u);
        const LIT: [&str; 12] = ["uLP", "uLC", "uLN", "uCam", "uAmbS", "uAmbG", "uSunD", "uSunC", "uTime", "uNoise", "uBeat", "uClip"];
        let with = |more: &[&'static str]| -> Vec<&'static str> { LIT.iter().copied().chain(more.iter().copied()).collect() };
        let p = Progs {
            set: mk(sh::SET_VS, sh::SET_FS, &with(&["uVP", "uWave", "uTex", "uRefl", "uActors", "uShadow", "uTexOn", "uCut", "uAlpha", "uFloor", "uWet", "uReflK", "uEmisK", "uShadowK", "uFog", "uFogD", "uRes", "uShadowM", "uActX", "uActY", "uKeys", "uDrift", "uR", "uU", "uModel", "uOut", "uDoor"])).map_err(|e| format!("set: {e}"))?,
            glow: mk(sh::SET_VS, sh::GLOW_FS, &with(&["uVP", "uWave", "uKind", "uR", "uU", "uModel"])).map_err(|e| format!("glow: {e}"))?,
            sky: mk(QUAD_VS, sh::SKY_FS, &["uNoise", "uRay", "uRoll", "uTime", "uTop", "uMid", "uLow", "uSunD", "uSunC", "uSkyP", "uFlip", "uLook"]).map_err(|e| format!("sky: {e}"))?,
            part: mk(sh::PART_VS, sh::PART_FS, &["uVP", "uTime", "uBox", "uPart", "uR", "uU"]).map_err(|e| format!("particles: {e}"))?,
            ao: mk(QUAD_VS, sh::AO_FS, &["uDepth", "uProj", "uPx"]).map_err(|e| format!("ao: {e}"))?,
            tone: mk(QUAD_VS, sh::TONE_FS, &["uScene", "uDepth", "uAo", "uProj", "uPx", "uFx", "uShaft", "uShaftC", "uTint"]).map_err(|e| format!("tone: {e}"))?,
            down: mk(QUAD_VS, sh::DOWN_FS, &["uSrc", "uPx", "uKey"]).map_err(|e| format!("down: {e}"))?,
            blur: mk(QUAD_VS, sh::BLUR_FS, &["uSrc", "uDir"]).map_err(|e| format!("blur: {e}"))?,
            up: mk(QUAD_VS, sh::UP_FS, &["uSrc", "uPx", "uKey"]).map_err(|e| format!("up: {e}"))?,
            actor: mk(QUAD_VS, sh::ACTOR_FS, &with(&["uSrc", "uB1", "uB2", "uPx", "uInvX", "uInvY", "uLit"])).map_err(|e| format!("actor: {e}"))?,
            post: mk(QUAD_VS, sh::POST_FS, &["uSrc", "uBloom", "uRes", "uTime", "uBloomK", "uAb", "uVig", "uSat", "uInv", "uGrain", "uRad", "uBars", "uCtr", "uWave", "uGradeA", "uGradeB", "uFade"]).map_err(|e| format!("finish: {e}"))?,
            depth: mk(sh::SET_VS, "void main(){}", &["uVP", "uWave", "uTime", "uModel"]).map_err(|e| format!("depth: {e}"))?,
        };
        for q in [&p.set, &p.glow, &p.depth] { unsafe { gl.use_program(Some(q.p)); gl.uniform_matrix_4_f32_slice(q.u("uModel"), false, &crate::garage::engine::ident()); gl.use_program(None); } }
        let vao = unsafe { gl.create_vertex_array()? };
        let white = unsafe { let t = tex2d(&gl, 1, 1, glow::RGBA8, glow::RGBA, glow::UNSIGNED_BYTE, glow::LINEAR)?; gl.bind_texture(glow::TEXTURE_2D, Some(t)); gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 1, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&[255, 255, 255, 0]))); t };
        let no_shadow = Self::shadow_tex(&gl, 4)?;
        let noise = noise_tex(&gl)?;
        let (_, fans_t) = sets::fan_atlas(c).ok_or("fans")?;
        let tv = c.create_image(512, 192); let tv_t = c.native_tex(tv).ok_or("screens")?;
        let d = || dyn_mesh(&gl);
        let (dyn_o, dyn_glass, dyn_glow, dyn_beam, dyn_fans, dyn_act, dyn_pics) = (d()?, d()?, d()?, d()?, d()?, d()?, d()?);
        c.rebind_target();
        Ok(Set3D { p, vao, noise, white, no_shadow, fans_t, tv, tv_t, built: vec![], bufs: None, dyn_o, dyn_glass, dyn_glow, dyn_beam, dyn_fans, dyn_act, dyn_pics, last_mood: Mood::default(), tier: 3, slow: 0.0, frames: 0, auto: true, gl })
    }
    fn shadow_tex(gl: &glow::Context, n: i32) -> Result<glow::Texture, String> {
        let t = tex2d(gl, n, n, glow::DEPTH_COMPONENT24, glow::DEPTH_COMPONENT, glow::UNSIGNED_INT, glow::LINEAR)?;
        unsafe { gl.bind_texture(glow::TEXTURE_2D, Some(t)); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE as i32); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32); gl.bind_texture(glow::TEXTURE_2D, None); }
        Ok(t)
    }

    /// Slow machine? Step the picture down a level. Called once per drawn frame with the real frame time.
    /// The player's graphics setting: 0 = adjust by itself, 1 = always the best, 2 = light.
    pub fn quality(&mut self, g: u8) {
        match g { 1 => { self.auto = false; self.tier = 3; } 2 => { self.auto = false; self.tier = 1; } _ => if !self.auto { self.auto = true; self.tier = 3; self.slow = 0.0; self.frames = 0; } }
    }
    pub fn pace(&mut self, dt: f32) {
        if !self.auto || dt <= 0.0 { return; }
        self.frames += 1; if self.frames < 45 { return; } // the first frames build textures
        self.slow = self.slow * 0.97 + if dt > 0.0225 { (dt * 40.0).min(2.0) } else { 0.0 } * 0.03;
        if self.slow > 0.62 && self.tier > 1 { self.tier -= 1; self.slow = 0.0; self.frames = 0; }
    }

    fn ensure_bufs(&mut self, c: &mut Ctx) -> Option<()> {
        let (w, h) = c.frame_px(); let key = (w, h, self.tier);
        if self.bufs.as_ref().map(|b| b.key == key).unwrap_or(false) { return Some(()); }
        self.free_bufs(c);
        let gl = self.gl.clone();
        let k = match self.tier { 3 => 1.0, 2 => 0.8, _ => 0.6 } * (1920.0 / w as f32).min(1.0);
        let (sw, sh_) = (((w as f32 * k) as i32).max(2), ((h as f32 * k) as i32).max(2)); let (iw, ih) = (w as i32, h as i32);
        let mut wrap = |w: i32, h: i32, pm: bool| -> Option<Wrapped> { let t = tgt(&gl, w, h).ok()?; let img = if pm { c.wrap_native_premul(t.tex, w as u32, h as u32) } else { c.wrap_native(t.tex, w as u32, h as u32) }?; Some(Wrapped { t, img }) };
        let (tone, post, lit) = (wrap(sw, sh_, false)?, wrap(iw, ih, false)?, wrap(iw, ih, true)?);
        let actors = c.create_image(w, h); let actors_t = c.native_tex(actors)?;
        let pack = tgt(&gl, iw / 2, ih / 2).ok()?;
        unsafe { gl.bind_texture(glow::TEXTURE_2D, Some(pack.tex)); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32); gl.bind_texture(glow::TEXTURE_2D, None); }
        let pair = |w: i32, h: i32| -> Option<[Target; 2]> { Some([tgt(&gl, w, h).ok()?, tgt(&gl, w, h).ok()?]) };
        let mut bloom = vec![]; let (mut bw, mut bh) = (iw / 2, ih / 2); for _ in 0..if self.tier > 1 { 6 } else { 5 } { bloom.push(tgt(&gl, bw, bh).ok()?); bw = (bw / 2).max(2); bh = (bh / 2).max(2); }
        let sc = scene(&gl, sw, sh_, match self.tier { 3 => 4, 2 => 2, _ => 0 }).ok()?;
        let refl = if self.tier > 1 { Some(scene(&gl, sw / 2, sh_ / 2, 0).ok()?) } else { None };
        for (t, on) in [(sc.tex, true)].into_iter().chain(refl.iter().map(|r| (r.tex, true))) { if on { unsafe { gl.bind_texture(glow::TEXTURE_2D, Some(t)); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32); gl.generate_mipmap(glow::TEXTURE_2D); gl.bind_texture(glow::TEXTURE_2D, None); } } }
        let ao = if self.tier > 2 { Some([tgt(&gl, sw / 2, sh_ / 2).ok()?]) } else { None };
        self.bufs = Some(Bufs { key, scene: sc, refl, ao, tone, post, actors, actors_t, lit, pack, b1: pair(iw / 2, ih / 2)?, b2: pair(iw / 8, ih / 8)?, bloom, frame: None });
        c.rebind_target();
        Some(())
    }
    fn free_bufs(&mut self, c: &mut Ctx) {
        let gl = &self.gl;
        if let Some(b) = self.bufs.take() {
            free_scene(gl, &b.scene); if let Some(r) = &b.refl { free_scene(gl, r); }
            if let Some(a) = &b.ao { for t in a { free_target(gl, t); } }
            for w in [&b.tone, &b.post, &b.lit] { c.delete_image(w.img); free_target(gl, &w.t); }
            c.delete_image(b.actors); free_target(gl, &b.pack);
            for t in b.b1.iter().chain(b.b2.iter()).chain(b.bloom.iter()) { free_target(gl, t); }
        }
    }

    fn ensure_stage(&mut self, c: &mut Ctx, id: &'static str, now: f32) -> Option<usize> {
        if let Some(i) = self.built.iter().position(|b| b.id == id) { self.built[i].last = now; return Some(i); }
        let gl = self.gl.clone();
        if self.built.len() > 2 { // drop the one not seen for longest
            let i = (0..self.built.len()).min_by(|a, b| self.built[*a].last.total_cmp(&self.built[*b].last))?; let b = self.built.remove(i); self.free_built(c, b);
        }
        let atlas = c.create_image(sets::ATLAS, sets::ATLAS);
        let mut b = Build { seed: 7 + id.len() as u32 * 131, ..Default::default() };
        c.begin_offscreen(atlas, true); sets::build(c, id, &mut b); c.end_offscreen(); c.flush();
        let atlas_t = c.native_tex(atlas)?; tex_params(&gl, atlas_t, false, true);
        let up = |m: &MB| upload(&gl, m);
        let mut n = Built { id, o: up(&b.o), roof: up(&b.roof), floor: up(&b.floor), glass: up(&b.glass), glow: up(&b.glow), beam: up(&b.beam), tex: vec![], atlas, atlas_t, lamps: b.lamps, mood: b.mood, fans: b.fans, shadow: None, parts: b.parts.iter().filter_map(|(n, m)| Some((*n, up(m)?))).collect(), shade: up(&b.shade), last: now };
        for t in &b.tex { if let Some(m) = up(&t.mb) { n.tex.push((m, t.emis, t.cut, t.wave, t.alpha, t.src)); } }
        n.shadow = self.bake_shadow(&n).ok();
        self.built.push(n); c.rebind_target();
        Some(self.built.len() - 1)
    }
    fn free_built(&self, c: &mut Ctx, b: Built) {
        for m in [&b.o, &b.roof, &b.floor, &b.glass, &b.glow, &b.beam].into_iter().flatten() { free_mesh(&self.gl, m); }
        for t in &b.tex { free_mesh(&self.gl, &t.0); } for p in &b.parts { free_mesh(&self.gl, &p.1); } if let Some(m) = &b.shade { free_mesh(&self.gl, m); }
        c.delete_image(b.atlas); if let Some((f, t, _)) = b.shadow { unsafe { self.gl.delete_framebuffer(f); self.gl.delete_texture(t); } }
    }
    /// The set does not move, so its shadows from the sun, moon or key lamp are drawn once.
    fn bake_shadow(&self, b: &Built) -> Result<(glow::Framebuffer, glow::Texture, M4), String> {
        let gl = &self.gl; const N: i32 = 2048;
        let l = b.mood.key; let k = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt().max(1e-4); let l = [l[0] / k, l[1] / k, l[2] / k];
        let (c, w, h) = b.mood.box_; let e = [c[0] + l[0] * 45.0, c[1] + l[1] * 45.0, c[2] + l[2] * 45.0];
        let view = crate::garage::engine::look(e, c, [0.0, 1.0, 0.02]);
        let (n, f) = (1.0, 100.0);
        let mut o = [0.0; 16]; o[0] = 1.0 / w; o[5] = 1.0 / h; o[10] = -2.0 / (f - n); o[14] = -(f + n) / (f - n); o[15] = 1.0;
        let m = mul(&o, &view);
        unsafe {
            let t = Self::shadow_tex(gl, N)?; let fb = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb)); gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(t), 0);
            gl.draw_buffers(&[glow::NONE]);
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE { gl.bind_framebuffer(glow::FRAMEBUFFER, None); return Err("shadow buffer".into()); }
            self.plain_state(); gl.viewport(0, 0, N, N); gl.depth_mask(true); gl.enable(glow::DEPTH_TEST); gl.depth_func(glow::LESS); gl.clear_depth_f32(1.0); gl.clear(glow::DEPTH_BUFFER_BIT);
            let p = &self.p.depth; gl.use_program(Some(p.p)); gl.uniform_matrix_4_f32_slice(p.u("uVP"), false, &m); gl.uniform_4_f32(p.u("uWave"), 0.0, 0.0, 0.0, 0.0);
            gl.enable(glow::POLYGON_OFFSET_FILL); gl.polygon_offset(1.5, 3.0);
            for m in [&b.o, &b.shade].into_iter().flatten() { gl.bind_vertex_array(Some(m.vao)); gl.draw_arrays(glow::TRIANGLES, 0, m.count); }
            gl.disable(glow::POLYGON_OFFSET_FILL); self.done();
            Ok((fb, t, m))
        }
    }

    fn plain_state(&self) {
        let gl = &self.gl;
        unsafe {
            gl.disable(glow::CULL_FACE); gl.disable(glow::SCISSOR_TEST); gl.disable(glow::STENCIL_TEST); gl.disable(glow::BLEND); gl.disable(glow::DEPTH_TEST);
            gl.color_mask(true, true, true, true); gl.depth_mask(false); gl.blend_equation(glow::FUNC_ADD);
        }
    }
    fn done(&self) {
        let gl = &self.gl;
        unsafe {
            for i in (0..6).rev() { gl.active_texture(glow::TEXTURE0 + i); gl.bind_texture(glow::TEXTURE_2D, None); }
            gl.bind_vertex_array(None); gl.use_program(None); gl.bind_framebuffer(glow::FRAMEBUFFER, None); gl.disable(glow::BLEND); gl.disable(glow::DEPTH_TEST); gl.depth_mask(true);
        }
    }
    fn bind(&self, unit: u32, t: glow::Texture) { unsafe { self.gl.active_texture(glow::TEXTURE0 + unit); self.gl.bind_texture(glow::TEXTURE_2D, Some(t)); } }
    /// Draw a full-screen pass into a target.
    fn pass(&self, p: &Prog, fb: glow::Framebuffer, w: i32, h: i32, src: &[(&str, glow::Texture)], set: impl FnOnce(&glow::Context, &Prog)) {
        let gl = &self.gl;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb)); gl.viewport(0, 0, w, h); gl.use_program(Some(p.p));
            for (i, (n, t)) in src.iter().enumerate() { self.bind(i as u32, *t); gl.uniform_1_i32(p.u(n), i as i32); }
            set(gl, p); gl.bind_vertex_array(Some(self.vao)); gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    /// The image to draw the fighters into for this frame (same size as the screen, see-through).
    pub fn actor_layer(&mut self, c: &mut Ctx) -> Option<Img> { self.ensure_bufs(c)?; Some(self.bufs.as_ref()?.actors) }

    /// Draw the set. Returns the picture of the stage and the lit fighters, both ready to draw at full-screen size.
    pub fn render(&mut self, c: &mut Ctx, s: &Shot) -> Option<(Img, Img)> {
        self.ensure_bufs(c)?; let si = self.ensure_stage(c, s.stage, s.t)?;
        c.flush(); // the fighters' layer has to be on the graphics card before it is read
        let gl = self.gl.clone(); let beat = beat(s.t);
        // moving parts and the crowd
        let mut mv = Moving::default(); let mood = self.built[si].mood; self.last_mood = mood;
        sets::animate(s.stage, s.t, beat, &mut mv);
        let mut fans = MB::default(); if s.fans { for f in &self.built[si].fans { sets::fan_quad(&mut fans, f, s.t, s.hype, beat, mood.crowd_lit); } }
        let inv = s.view.inv_rows(); let pt = |u: f32, v: f32| [inv[0][0] * u + inv[0][1] * v + inv[0][2], inv[1][0] * u + inv[1][1] * v + inv[1][2], 0.0];
        let mut act = MB::default(); if s.actors { act.quad(pt(0.0, 0.0), pt(1.0, 0.0), pt(1.0, 1.0), pt(0.0, 1.0), [1.0; 4]); }
        fill_dyn(&gl, &mut self.dyn_o, &mv.o); fill_dyn(&gl, &mut self.dyn_glass, &mv.glass); fill_dyn(&gl, &mut self.dyn_glow, &mv.glow); fill_dyn(&gl, &mut self.dyn_beam, &mv.beam); fill_dyn(&gl, &mut self.dyn_fans, &fans); fill_dyn(&gl, &mut self.dyn_act, &act);
        // the lamps, strongest first where there are too many
        let mut lamps: Vec<Lamp> = s.flashes.iter().copied().chain(mv.lamps).chain(self.built[si].lamps.iter().map(|l| live(l, s.t, beat))).filter(|l| l.k > 0.004).collect();
        if lamps.len() > LMAX { let ex = s.view.cx / 100.0; let score = |l: &Lamp| l.k * l.r / (4.0 + (l.p[0] - ex).abs()); lamps.sort_by(|a, b| score(b).total_cmp(&score(a))); lamps.truncate(LMAX); }
        let (lp, lc) = pack_lamps(&lamps);
        let b = self.bufs.as_ref()?; let st = &self.built[si];
        self.plain_state();
        // 1. the fighters packed for shadows and lighting
        if s.actors {
            let (w, h) = (b.pack.w as i32, b.pack.h as i32); let px = (0.5 / w as f32, 0.5 / h as f32);
            self.pass(&self.p.down, b.pack.fb, w, h, &[("uSrc", b.actors_t)], |gl, p| unsafe { gl.uniform_2_f32(p.u("uPx"), px.0, px.1); gl.uniform_1_f32(p.u("uKey"), -1.0); });
            unsafe { self.bind(0, b.pack.tex); gl.generate_mipmap(glow::TEXTURE_2D); }
            let mut from = b.pack.tex;
            for (pair, k) in [(&b.b1, 1.0f32), (&b.b2, 1.25)] {
                let (w, h) = (pair[0].w as i32, pair[0].h as i32);
                self.pass(&self.p.blur, pair[0].fb, w, h, &[("uSrc", from)], |gl, p| unsafe { gl.uniform_2_f32(p.u("uDir"), k / w as f32, 0.0) });
                self.pass(&self.p.blur, pair[1].fb, w, h, &[("uSrc", pair[0].tex)], |gl, p| unsafe { gl.uniform_2_f32(p.u("uDir"), 0.0, k / h as f32) });
                from = pair[1].tex;
            }
        }
        // 2. the set, first upside down for the floor, then for real
        let v = &s.view; let (fx, fy) = v.focal(); let e = v.eye();
        let lens = Lens { vp: v.matrix(), eye: e, fx, fy, near: NEAR, focus: v.d, sky: (e[0] - 10.0 + v.yaw * 50.0, v.shift()), roll: v.roll, basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], dust: [e[0] - 14.0, e[0] + 14.0, -14.0, 3.5] };
        let cx = Cx { s, st, mood: &mood, lens, lp: &lp, lc: &lc, ln: lamps.len() as i32, beat, pics: &[], parts: &[], drift: 0.0 };
        self.picture(&cx, b);
        // 4. light the fighters
        if s.actors {
            let e = s.view.eye(); let (kd, kc) = key(&mood);
            self.pass(&self.p.actor, b.lit.t.fb, b.lit.t.w as i32, b.lit.t.h as i32, &[("uSrc", b.actors_t), ("uB1", b.b1[1].tex), ("uB2", b.b2[1].tex), ("uNoise", self.noise)], |gl, p| unsafe {
                gl.uniform_2_f32(p.u("uPx"), 1.0 / b.lit.t.w as f32, 1.0 / b.lit.t.h as f32); gl.uniform_3_f32(p.u("uInvX"), inv[0][0], inv[0][1], inv[0][2]); gl.uniform_3_f32(p.u("uInvY"), inv[1][0], inv[1][1], inv[1][2]);
                gl.uniform_3_f32(p.u("uCam"), e[0], e[1], e[2]); gl.uniform_3_f32_slice(p.u("uAmbS"), &mood.amb_s); gl.uniform_3_f32_slice(p.u("uAmbG"), &mood.amb_g); gl.uniform_3_f32_slice(p.u("uSunD"), &kd); gl.uniform_3_f32_slice(p.u("uSunC"), &kc);
                gl.uniform_4_f32_slice(p.u("uLP"), &lp); gl.uniform_4_f32_slice(p.u("uLC"), &lc); gl.uniform_1_i32(p.u("uLN"), cx.ln); gl.uniform_1_f32(p.u("uLit"), 1.0);
            });
        }
        self.done(); c.rebind_target();
        Some((b.tone.img, b.lit.img))
    }

    /// The set drawn into the scene buffer, then toned into the picture buffer.
    fn picture(&self, cx: &Cx, b: &Bufs) {
        let gl = &self.gl; let (s, mood, l) = (cx.s, cx.mood, &cx.lens);
        if let Some(r) = &b.refl { if mood.refl > 0.0 { self.draw_scene(cx, b, r, true); unsafe { self.bind(0, r.tex); gl.generate_mipmap(glow::TEXTURE_2D); } } }
        self.draw_scene(cx, b, &b.scene, false);
        let sc = &b.scene;
        if let Some((mfb, _, _)) = sc.ms {
            unsafe {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(mfb)); gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(sc.fb));
                gl.blit_framebuffer(0, 0, sc.w, sc.h, 0, 0, sc.w, sc.h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
                gl.blit_framebuffer(0, 0, sc.w, sc.h, 0, 0, sc.w, sc.h, glow::DEPTH_BUFFER_BIT, glow::NEAREST);
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None); gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
            }
        }
        self.plain_state(); unsafe { self.bind(0, sc.tex); gl.generate_mipmap(glow::TEXTURE_2D); }
        // 3. occlusion, focus, light shafts, tone
        let (fx, fy, near) = (l.fx, l.fy, l.near); let px = (1.0 / sc.w as f32, 1.0 / sc.h as f32);
        if let Some(a) = &b.ao { let t = &a[0]; self.pass(&self.p.ao, t.fb, t.w as i32, t.h as i32, &[("uDepth", sc.depth)], |gl, p| unsafe { gl.uniform_4_f32(p.u("uProj"), near, FAR, fx, fy); gl.uniform_2_f32(p.u("uPx"), px.0 * 2.0, px.1 * 2.0); }); }
        let shaft = mood.sky.filter(|_| mood.shaft > 0.0 && l.basis[2][2] > 0.99).map(|k| { let d = k.sun; if d[2] < 0.0 { [(fx * d[0] / -d[2]) * 0.5 + 0.5, (fy * d[1] / -d[2] + l.sky.1) * 0.5 + 0.5, mood.shaft] } else { [0.0; 3] } }).unwrap_or([0.0; 3]);
        let sun_c = mood.sky.map(|k| k.sun_c).unwrap_or([1.0; 3]);
        let ao_t = b.ao.as_ref().map(|a| a[0].tex).unwrap_or(self.white);
        self.pass(&self.p.tone, b.tone.t.fb, b.tone.t.w as i32, b.tone.t.h as i32, &[("uScene", sc.tex), ("uDepth", sc.depth), ("uAo", ao_t)], |gl, p| unsafe {
            gl.uniform_4_f32(p.u("uProj"), near, FAR, l.focus, fy); gl.uniform_2_f32(p.u("uPx"), px.0, px.1); gl.uniform_4_f32(p.u("uFx"), if b.ao.is_some() { 1.0 } else { 0.0 }, s.blur, mood.expo, s.dim);
            gl.uniform_3_f32(p.u("uShaft"), shaft[0], shaft[1], shaft[2]); gl.uniform_3_f32(p.u("uShaftC"), sun_c[0], sun_c[1], sun_c[2]); gl.uniform_3_f32(p.u("uTint"), 1.0, 1.0, 1.0);
        });
    }
    /// Walk about inside a set. The finished colours are left in a texture for the caller's own effects.
    pub fn room(&mut self, c: &mut Ctx, r: &RoomShot) -> Option<(glow::Texture, i32, i32)> {
        self.ensure_bufs(c)?; let si = self.ensure_stage(c, r.stage, r.t)?; c.flush(); let gl = self.gl.clone(); let beat = r.beat;
        let none = MB::default(); self.last_mood = r.mood;
        for (d, m) in [(&mut self.dyn_o, &r.mv.o), (&mut self.dyn_glass, &r.mv.glass), (&mut self.dyn_glow, &r.mv.glow), (&mut self.dyn_beam, &r.mv.beam), (&mut self.dyn_pics, r.pic_mb), (&mut self.dyn_fans, &none), (&mut self.dyn_act, &none)] { fill_dyn(&gl, d, m); }
        let mut lamps: Vec<Lamp> = r.lamps.iter().chain(&r.mv.lamps).map(|l| live(l, r.t, beat)).filter(|l| l.k > 0.004).collect();
        if lamps.len() > LMAX { // keep the ones that matter most from here
            let e = r.eye; let score = |l: &Lamp| { let d = ((l.p[0] - e[0]).powi(2) + (l.p[1] - e[1]).powi(2) + (l.p[2] - e[2]).powi(2)).sqrt(); l.k * l.r / (2.0 + (d - l.r * 0.5).max(0.0)) };
            lamps.sort_by(|a, b| score(b).total_cmp(&score(a))); lamps.truncate(LMAX);
        }
        let (lp, lc) = pack_lamps(&lamps); let b = self.bufs.as_ref()?; let st = &self.built[si]; self.plain_state();
        let shot = Shot { stage: r.stage, view: View::default(), t: r.t, dt: 0.0, hype: 0.0, dim: 0.0, blur: r.blur, flashes: &[], actors: false, fans: false };
        let lens = Lens { vp: r.vp, eye: r.eye, fx: r.focal.0, fy: r.focal.1, near: r.near, focus: 1.0, sky: (0.0, 0.0), roll: 0.0, basis: r.basis, dust: r.dust };
        self.picture(&Cx { s: &shot, st, mood: &r.mood, lens, lp: &lp, lc: &lc, ln: lamps.len() as i32, beat, pics: r.pics, parts: r.parts, drift: r.drift }, b);
        self.done(); c.rebind_target(); let t = &b.tone.t; Some((t.tex, t.w as i32, t.h as i32))
    }

    fn draw_scene(&self, x: &Cx, b: &Bufs, to: &Scene, mirror: bool) {
        let gl = &self.gl; let (s, m, l) = (x.s, x.mood, &x.lens); let mut vp = l.vp; let mut e = l.eye;
        if mirror { let f: M4 = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]; vp = mul(&vp, &f); e[1] = -e[1]; }
        let (fx, fy) = (l.fx, l.fy); let (kd, kc) = key(m); let act = s.view.uv_rows();
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(to.ms.map(|m| m.0).unwrap_or(to.fb))); gl.viewport(0, 0, to.w, to.h);
            gl.disable(glow::BLEND); gl.depth_mask(true); gl.clear_color(0.0, 0.0, 0.0, 1.0); gl.clear_depth_f32(1.0); gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            if let Some(k) = &m.sky {
                gl.disable(glow::DEPTH_TEST); let p = &self.p.sky; gl.use_program(Some(p.p)); self.bind(0, self.noise); gl.uniform_1_i32(p.u("uNoise"), 0);
                gl.uniform_4_f32(p.u("uRay"), fx, fy, l.sky.0, l.sky.1); let (rs, rc) = l.roll.sin_cos(); gl.uniform_matrix_3_f32_slice(p.u("uLook"), false, l.basis.as_flattened()); gl.uniform_2_f32(p.u("uRoll"), rs, rc); gl.uniform_1_f32(p.u("uTime"), s.t); gl.uniform_1_f32(p.u("uFlip"), if mirror { 1.0 } else { 0.0 });
                for (n, v) in [("uTop", k.top), ("uMid", k.mid), ("uLow", k.low), ("uSunD", k.sun), ("uSunC", k.sun_c)] { gl.uniform_3_f32_slice(p.u(n), &v); }
                gl.uniform_4_f32(p.u("uSkyP"), k.stars, k.clouds, k.size, if k.moon { 1.0 } else { 0.0 });
                gl.bind_vertex_array(Some(self.vao)); gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.enable(glow::DEPTH_TEST); gl.depth_func(glow::LEQUAL);
            let p = &self.p.set; gl.use_program(Some(p.p));
            for (i, (n, t)) in [("uTex", self.white), ("uNoise", self.noise), ("uRefl", if mirror { self.white } else { b.refl.as_ref().map(|r| r.tex).unwrap_or(self.white) }), ("uActors", b.pack.tex), ("uShadow", x.st.shadow.map(|s| s.1).unwrap_or(self.no_shadow))].into_iter().enumerate() { self.bind(i as u32, t); gl.uniform_1_i32(p.u(n), i as i32); }
            gl.uniform_matrix_4_f32_slice(p.u("uVP"), false, &vp); gl.uniform_4_f32(p.u("uWave"), 0.0, 0.0, 0.0, 0.0);
            let k = m.sky.map(|k| (k.low, k.mid)).unwrap_or((m.fog, m.amb_s)); let keys = [k.0[0], k.0[1], k.0[2], m.house, m.led[0], m.led[1], m.led[2], m.led[3], m.windows, k.1[0], k.1[1], k.1[2]];
            gl.uniform_4_f32_slice(p.u("uKeys"), &keys); gl.uniform_1_f32(p.u("uDrift"), x.drift); gl.uniform_4_f32_slice(p.u("uOut"), &m.out); gl.uniform_4_f32_slice(p.u("uDoor"), &m.door); gl.uniform_3_f32_slice(p.u("uR"), &l.basis[0]); gl.uniform_3_f32_slice(p.u("uU"), &l.basis[1]);
            for (n, v) in [("uCam", e), ("uAmbS", m.amb_s), ("uAmbG", m.amb_g), ("uFog", m.fog), ("uSunD", kd), ("uSunC", kc)] { gl.uniform_3_f32_slice(p.u(n), &v); }
            gl.uniform_3_f32_slice(p.u("uActX"), &act[0]); gl.uniform_3_f32_slice(p.u("uActY"), &if s.actors { act[1] } else { [0.0, 0.0, -9.0] });
            gl.uniform_2_f32(p.u("uFogD"), m.fog_d, m.fog_low); gl.uniform_2_f32(p.u("uRes"), to.w as f32, to.h as f32);
            gl.uniform_4_f32_slice(p.u("uLP"), x.lp); gl.uniform_4_f32_slice(p.u("uLC"), x.lc); gl.uniform_1_i32(p.u("uLN"), x.ln);
            if let Some(sh) = &x.st.shadow { gl.uniform_matrix_4_f32_slice(p.u("uShadowM"), false, &sh.2); }
            for (n, v) in [("uTime", s.t), ("uBeat", x.beat), ("uShadowK", if x.st.shadow.is_some() && kc != [0.0; 3] { 1.0 } else { 0.0 }), ("uAlpha", 1.0), ("uTexOn", 0.0), ("uCut", 0.0), ("uEmisK", 0.0), ("uFloor", 0.0), ("uWet", m.wet), ("uReflK", 0.0), ("uClip", if mirror { 1.0 } else { 0.0 })] { gl.uniform_1_f32(p.u(n), v); }
            let draw = |m: &Mesh| { gl.bind_vertex_array(Some(m.vao)); gl.draw_arrays(glow::TRIANGLES, 0, m.count); };
            let dynd = |m: &DynMesh| if m.count > 0 { gl.bind_vertex_array(Some(m.vao)); gl.draw_arrays(glow::TRIANGLES, 0, m.count); };
            if let Some(m) = &x.st.o { draw(m); } if let Some(m) = &x.st.roof { draw(m); } dynd(&self.dyn_o);
            for (n, mm) in x.parts { if let Some((_, mesh)) = x.st.parts.iter().find(|q| q.0 == *n) { gl.uniform_matrix_4_f32_slice(p.u("uModel"), false, mm); draw(mesh); } }
            if !x.parts.is_empty() { gl.uniform_matrix_4_f32_slice(p.u("uModel"), false, &crate::garage::engine::ident()); }
            if let (Some(f), false) = (&x.st.floor, mirror) { // only the floor itself mirrors
                gl.uniform_1_f32(p.u("uFloor"), 1.0); gl.uniform_1_f32(p.u("uReflK"), if b.refl.is_some() { m.refl } else { 0.0 }); draw(f); gl.uniform_1_f32(p.u("uFloor"), 0.0); gl.uniform_1_f32(p.u("uReflK"), 0.0);
            }
            gl.uniform_1_f32(p.u("uTexOn"), 1.0); self.bind(0, x.st.atlas_t);
            for (mesh, em, cut, wave, al, src) in x.st.tex.iter().filter(|t| t.4 >= 1.0) { self.bind(0, if *src == 1 { self.tv_t } else { x.st.atlas_t }); gl.uniform_1_f32(p.u("uEmisK"), *em); gl.uniform_1_f32(p.u("uCut"), *cut); gl.uniform_1_f32(p.u("uAlpha"), *al); gl.uniform_4_f32_slice(p.u("uWave"), wave); draw(mesh); }
            gl.uniform_4_f32(p.u("uWave"), 0.0, 0.0, 0.0, 0.0); gl.uniform_1_f32(p.u("uAlpha"), 1.0);
            gl.uniform_1_f32(p.u("uCut"), 0.4); gl.uniform_1_f32(p.u("uEmisK"), 0.0);
            self.bind(0, self.fans_t); dynd(&self.dyn_fans);
            if mirror && s.actors { gl.uniform_1_f32(p.u("uEmisK"), 0.6); self.bind(0, b.actors_t); dynd(&self.dyn_act); }
            let pic = |q: &Pic| { self.bind(0, q.tex); gl.uniform_1_f32(p.u("uEmisK"), q.emis); gl.uniform_1_f32(p.u("uCut"), q.cut); gl.uniform_1_f32(p.u("uAlpha"), q.alpha); gl.draw_arrays(glow::TRIANGLES, (q.from / 12) as i32, ((q.to - q.from) / 12) as i32); };
            if !x.pics.is_empty() { gl.bind_vertex_array(Some(self.dyn_pics.vao)); for q in x.pics.iter().filter(|q| q.alpha >= 1.0) { pic(q); } gl.uniform_1_f32(p.u("uAlpha"), 1.0); }
            gl.uniform_1_f32(p.u("uTexOn"), 0.0); gl.uniform_1_f32(p.u("uCut"), 0.0); gl.uniform_1_f32(p.u("uEmisK"), 0.0);
            // see-through things, then light itself
            gl.enable(glow::BLEND); gl.depth_mask(false); gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            if let Some(m) = &x.st.glass { draw(m); } dynd(&self.dyn_glass);
            gl.uniform_1_f32(p.u("uTexOn"), 1.0); self.bind(0, x.st.atlas_t);
            for (mesh, em, _, wave, al, _) in x.st.tex.iter().filter(|t| t.4 < 1.0) { gl.uniform_1_f32(p.u("uEmisK"), *em); gl.uniform_1_f32(p.u("uAlpha"), *al); gl.uniform_4_f32_slice(p.u("uWave"), wave); draw(mesh); }
            gl.uniform_4_f32(p.u("uWave"), 0.0, 0.0, 0.0, 0.0); if x.pics.iter().any(|q| q.alpha < 1.0) { gl.bind_vertex_array(Some(self.dyn_pics.vao)); for q in x.pics.iter().filter(|q| q.alpha < 1.0) { pic(q); } }
            gl.blend_func(glow::ONE, glow::ONE);
            let p = &self.p.glow; gl.use_program(Some(p.p)); self.bind(1, self.noise); gl.uniform_1_i32(p.u("uNoise"), 1); gl.uniform_matrix_4_f32_slice(p.u("uVP"), false, &vp); gl.uniform_4_f32(p.u("uWave"), 0.0, 0.0, 0.0, 0.0);
            gl.uniform_1_f32(p.u("uTime"), s.t); gl.uniform_1_f32(p.u("uBeat"), x.beat); gl.uniform_1_f32(p.u("uClip"), if mirror { 1.0 } else { 0.0 }); gl.uniform_3_f32_slice(p.u("uCam"), &e); gl.uniform_3_f32_slice(p.u("uR"), &l.basis[0]); gl.uniform_3_f32_slice(p.u("uU"), &l.basis[1]);
            gl.uniform_1_f32(p.u("uKind"), 1.0); if let Some(m) = &x.st.beam { draw(m); } dynd(&self.dyn_beam);
            gl.uniform_1_f32(p.u("uKind"), 0.0); if let Some(m) = &x.st.glow { draw(m); } dynd(&self.dyn_glow);
            if !mirror && m.part.3 > 0 {
                let p = &self.p.part; gl.use_program(Some(p.p)); gl.uniform_matrix_4_f32_slice(p.u("uVP"), false, &vp); gl.uniform_1_f32(p.u("uTime"), s.t);
                gl.uniform_4_f32_slice(p.u("uBox"), &l.dust); gl.uniform_3_f32_slice(p.u("uR"), &l.basis[0]); gl.uniform_3_f32_slice(p.u("uU"), &l.basis[1]); gl.uniform_4_f32(p.u("uPart"), m.part.0, m.part.1, m.part.2, x.beat);
                gl.bind_vertex_array(Some(self.vao)); gl.draw_arrays(glow::TRIANGLES, 0, m.part.3 * 6);
            }
            gl.disable(glow::BLEND); gl.depth_mask(true); gl.disable(glow::DEPTH_TEST);
        }
    }

    /// The last pass: reads everything drawn so far this frame and returns the finished picture.
    pub fn finish(&mut self, c: &mut Ctx, f: &Finish) -> Option<Img> {
        self.ensure_bufs(c)?; let fr = c.frame_img()?; c.flush();
        if self.bufs.as_ref()?.frame.map(|x| x.0 != fr).unwrap_or(true) { let t = c.native_tex(fr)?; self.bufs.as_mut()?.frame = Some((fr, t)); }
        let gl = self.gl.clone(); let b = self.bufs.as_ref()?; let src = b.frame?.1; let m = &self.last_mood;
        self.plain_state();
        let mut from = src; let mut fs = (fr.w as f32, fr.h as f32);
        for (i, t) in b.bloom.iter().enumerate() {
            self.pass(&self.p.down, t.fb, t.w as i32, t.h as i32, &[("uSrc", from)], |gl, p| unsafe { gl.uniform_2_f32(p.u("uPx"), 1.0 / fs.0, 1.0 / fs.1); gl.uniform_1_f32(p.u("uKey"), if i == 0 { 0.66 } else { 0.0 }); });
            from = t.tex; fs = (t.w as f32, t.h as f32);
        }
        unsafe { gl.enable(glow::BLEND); gl.blend_func(glow::ONE, glow::ONE); }
        for i in (1..b.bloom.len()).rev() { let (s, t) = (&b.bloom[i], &b.bloom[i - 1]); self.pass(&self.p.up, t.fb, t.w as i32, t.h as i32, &[("uSrc", s.tex)], |gl, p| unsafe { gl.uniform_2_f32(p.u("uPx"), 1.0 / s.w as f32, 1.0 / s.h as f32); gl.uniform_1_f32(p.u("uKey"), 0.82); }); }
        unsafe { gl.disable(glow::BLEND); }
        self.pass(&self.p.post, b.post.t.fb, b.post.t.w as i32, b.post.t.h as i32, &[("uSrc", src), ("uBloom", b.bloom[0].tex)], |gl, p| unsafe {
            gl.uniform_2_f32(p.u("uRes"), fr.w as f32, fr.h as f32); gl.uniform_2_f32(p.u("uCtr"), f.ctr.0, 1.0 - f.ctr.1); let mut w = [0.0f32; 16]; for (i, v) in f.waves.iter().enumerate() { w[i * 4..i * 4 + 4].copy_from_slice(&[v[0], 1.0 - v[1], v[2], v[3]]); } gl.uniform_4_f32_slice(p.u("uWave"), &w);
            gl.uniform_3_f32_slice(p.u("uGradeA"), &m.grade[0]); gl.uniform_3_f32_slice(p.u("uGradeB"), &m.grade[1]);
            for (n, v) in [("uTime", f.t), ("uBloomK", f.bloom * 0.5), ("uAb", f.ab), ("uVig", f.vig), ("uSat", m.sat), ("uInv", f.inv), ("uGrain", 0.022), ("uRad", f.rad), ("uBars", f.bars), ("uFade", f.fade)] { gl.uniform_1_f32(p.u(n), v); }
        });
        self.done(); c.rebind_target();
        Some(b.post.img)
    }
}
struct Cx<'a> { s: &'a Shot<'a>, st: &'a Built, mood: &'a Mood, lens: Lens, lp: &'a [f32], lc: &'a [f32], ln: i32, beat: f32, pics: &'a [Pic], parts: &'a [(&'static str, M4)], drift: f32 }
type Packed = [f32; LMAX * 4];
fn pack_lamps(lamps: &[Lamp]) -> (Packed, Packed) {
    let (mut lp, mut lc) = ([0.0f32; LMAX * 4], [0.0f32; LMAX * 4]);
    for (i, l) in lamps.iter().enumerate() { lp[i * 4..i * 4 + 4].copy_from_slice(&[l.p[0], l.p[1], l.p[2], l.r]); lc[i * 4..i * 4 + 4].copy_from_slice(&[l.c[0], l.c[1], l.c[2], l.k]); }
    (lp, lc)
}
fn key(m: &Mood) -> (V3, V3) { let l = m.key; let k = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt().max(1e-4); ([l[0] / k, l[1] / k, l[2] / k], m.key_c) }
/// 1 on the beat, falling to 0 before the next one.
pub fn beat(t: f32) -> f32 { let f = (t * 2.1).rem_euclid(1.0); (1.0 - f) * (1.0 - f) }
fn live(l: &Lamp, t: f32, beat: f32) -> Lamp {
    let mut o = *l;
    match l.fx {
        Fx::Steady => {}
        Fx::Flicker => { if ((t * 23.0 + l.ph * 7.0).sin() * (t * 7.3 + l.ph).sin()) > 0.9 { o.k *= 0.35; } }
        Fx::Beat => o.k *= 0.35 + 1.3 * beat,
        Fx::Cycle => { let h = t * 0.35 + l.ph; let f = |a: f32| 0.5 + 0.5 * ((h + a) * std::f32::consts::TAU).cos(); o.c = [f(0.0), f(0.33), f(0.67)]; o.k *= 0.7 + 0.6 * beat; }
        Fx::Fire => o.k *= 0.82 + 0.12 * (t * 11.0 + l.ph).sin() + 0.1 * (t * 17.3 + l.ph * 2.0).sin(),
        Fx::Flash => { let k = (t * (0.35 + 0.13 * (l.ph * 3.7).sin().abs()) + l.ph).rem_euclid(1.0); o.k *= if k < 0.05 { 1.0 - k / 0.05 } else { 0.0 }; }
        Fx::Pulse => o.k *= 0.75 + 0.25 * (t * 1.7 + l.ph).sin(),
    }
    o
}
