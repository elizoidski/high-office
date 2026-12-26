// HIGH OFFICE — THE GARAGE: a tiny OpenGL 3.3 renderer (port of js/garage/engine.js):
// column-major 4x4 maths, a mesh builder (quads, boxes, cylinders, spheres), the lit scene shader,
// render targets, and helpers to sample textures drawn with the 2D canvas (femtovg).
use std::collections::HashMap;
use std::rc::Rc;

use glow::HasContext;

pub type M4 = [f32; 16];

pub fn ident() -> M4 { let mut m = [0.0; 16]; m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0; m }
pub fn mul(a: &M4, b: &M4) -> M4 {
    let mut o = [0.0; 16];
    for c in 0..4 { for r in 0..4 { let mut s = 0.0; for k in 0..4 { s += a[k * 4 + r] * b[c * 4 + k]; } o[c * 4 + r] = s; } }
    o
}
pub fn persp(fovy: f32, asp: f32, n: f32, f: f32) -> M4 {
    let t = 1.0 / (fovy / 2.0).tan();
    let mut o = [0.0; 16];
    o[0] = t / asp; o[5] = t; o[10] = (f + n) / (n - f); o[11] = -1.0; o[14] = 2.0 * f * n / (n - f);
    o
}
pub fn look(e: [f32; 3], c: [f32; 3], u: [f32; 3]) -> M4 {
    let (mut zx, mut zy, mut zz) = (e[0] - c[0], e[1] - c[1], e[2] - c[2]);
    let l = (zx * zx + zy * zy + zz * zz).sqrt().max(1e-6); zx /= l; zy /= l; zz /= l;
    let (mut xx, mut xy, mut xz) = (u[1] * zz - u[2] * zy, u[2] * zx - u[0] * zz, u[0] * zy - u[1] * zx);
    let l = (xx * xx + xy * xy + xz * xz).sqrt().max(1e-6); xx /= l; xy /= l; xz /= l;
    let (yx, yy, yz) = (zy * xz - zz * xy, zz * xx - zx * xz, zx * xy - zy * xx);
    let mut o = [0.0; 16];
    o[0] = xx; o[1] = yx; o[2] = zx; o[4] = xy; o[5] = yy; o[6] = zy; o[8] = xz; o[9] = yz; o[10] = zz;
    o[12] = -(xx * e[0] + xy * e[1] + xz * e[2]); o[13] = -(yx * e[0] + yy * e[1] + yz * e[2]); o[14] = -(zx * e[0] + zy * e[1] + zz * e[2]); o[15] = 1.0;
    o
}
/// translate * rotateY * scale
pub fn trs(x: f32, y: f32, z: f32, ry: f32, sx: f32, sy: f32, sz: f32) -> M4 {
    let (s, c) = ry.sin_cos();
    let mut o = [0.0; 16];
    o[0] = c * sx; o[2] = -s * sx; o[5] = sy; o[8] = s * sz; o[10] = c * sz; o[12] = x; o[13] = y; o[14] = z; o[15] = 1.0;
    o
}

/// '#rrggbb' -> [r, g, b, a]
pub fn hx(c: &str) -> [f32; 4] { hxa(c, 1.0) }
pub fn hxa(c: &str, a: f32) -> [f32; 4] {
    let n = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    [((n >> 16) & 255) as f32 / 255.0, ((n >> 8) & 255) as f32 / 255.0, (n & 255) as f32 / 255.0, a]
}
pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

// ---------------------------------------------------------------- mesh builder
/// Box face skips.
pub const SK_PZ: u8 = 1; pub const SK_NZ: u8 = 2; pub const SK_PX: u8 = 4; pub const SK_NX: u8 = 8; pub const SK_TOP: u8 = 16; pub const SK_BOTTOM: u8 = 32;
#[derive(Clone, Copy, Default)]
pub struct BoxO { pub tile: f32, pub skip: u8, pub inward: bool }
pub fn tile(t: f32) -> BoxO { BoxO { tile: t, ..Default::default() } }
#[derive(Clone, Copy)]
pub struct CylO { pub r1: Option<f32>, pub cap: bool, pub cap_col: Option<[f32; 4]> }
impl Default for CylO { fn default() -> Self { CylO { r1: None, cap: true, cap_col: None } } }

/// Interleaved vertices: position 3, normal 3, colour 4, uv 2.
#[derive(Default, Clone)]
pub struct MB { pub d: Vec<f32> }
type V3 = [f32; 3];
impl MB {
    pub fn v(&mut self, p: V3, n: V3, col: [f32; 4], u: f32, v: f32) {
        self.d.extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], col[0], col[1], col[2], col[3], u, v]);
    }
    /// quad a,b,c,d counter-clockwise seen from the front, uv 0..us / 0..vs (v=1 is the image top)
    pub fn quad_uv(&mut self, a: V3, b: V3, c: V3, d: V3, col: [f32; 4], us: f32, vs: f32) -> &mut Self {
        let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let (wx, wy, wz) = (d[0] - a[0], d[1] - a[1], d[2] - a[2]);
        let (mut nx, mut ny, mut nz) = (uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx);
        let l = (nx * nx + ny * ny + nz * nz).sqrt(); let l = if l > 0.0 { l } else { 1.0 };
        nx /= l; ny /= l; nz /= l;
        let uvs = [[0.0, 0.0], [us, 0.0], [us, vs], [0.0, vs]];
        let ps = [a, b, c, d];
        for i in [0usize, 1, 2, 0, 2, 3] { self.v(ps[i], [nx, ny, nz], col, uvs[i][0], uvs[i][1]); }
        self
    }
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: [f32; 4]) -> &mut Self { self.quad_uv(a, b, c, d, col, 1.0, 1.0) }
    /// axis-aligned box
    pub fn bx(&mut self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32, col: [f32; 4], o: BoxO) -> &mut Self {
        let t = o.tile;
        let r = |a: f32| if t > 0.0 { a / t } else { 1.0 };
        let (w, h, d) = (x1 - x0, y1 - y0, z1 - z0);
        let mut f: Vec<(V3, V3, V3, V3, f32, f32)> = vec![];
        if o.skip & SK_PZ == 0 { f.push(([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], r(w), r(h))); }
        if o.skip & SK_NZ == 0 { f.push(([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], r(w), r(h))); }
        if o.skip & SK_PX == 0 { f.push(([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], r(d), r(h))); }
        if o.skip & SK_NX == 0 { f.push(([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], r(d), r(h))); }
        if o.skip & SK_TOP == 0 { f.push(([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], r(w), r(d))); }
        if o.skip & SK_BOTTOM == 0 { f.push(([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], r(w), r(d))); }
        for (a, b, c, dd, us, vs) in f {
            if o.inward { self.quad_uv(b, a, dd, c, col, us, vs); } else { self.quad_uv(a, b, c, dd, col, us, vs); }
        }
        self
    }
    pub fn b(&mut self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32, col: [f32; 4]) -> &mut Self { self.bx(x0, y0, z0, x1, y1, z1, col, BoxO::default()) }
    pub fn cyl(&mut self, cx: f32, y0: f32, cz: f32, r: f32, h: f32, seg: usize, col: [f32; 4], o: CylO) -> &mut Self {
        let r1 = o.r1.unwrap_or(r);
        let tau = std::f32::consts::TAU;
        for i in 0..seg {
            let a0 = i as f32 / seg as f32 * tau; let a1 = (i + 1) as f32 / seg as f32 * tau;
            let p = |a: f32, rr: f32, y: f32| [cx + a.sin() * rr, y, cz + a.cos() * rr];
            self.quad_uv(p(a0, r, y0), p(a1, r, y0), p(a1, r1, y0 + h), p(a0, r1, y0 + h), col, 1.0 / seg as f32, 1.0);
            if o.cap {
                let c = [cx, y0 + h, cz]; let a = p(a0, r1, y0 + h); let b = p(a1, r1, y0 + h);
                let cc = o.cap_col.unwrap_or(col);
                for q in [c, a, b] { self.v(q, [0.0, 1.0, 0.0], cc, 0.5, 0.5); }
            }
        }
        self
    }
    pub fn c(&mut self, cx: f32, y0: f32, cz: f32, r: f32, h: f32, seg: usize, col: [f32; 4]) -> &mut Self { self.cyl(cx, y0, cz, r, h, seg, col, CylO::default()) }
    pub fn sphere(&mut self, cx: f32, cy: f32, cz: f32, rx: f32, ry: f32, rz: f32, seg: usize, col: [f32; 4]) -> &mut Self {
        let pi = std::f32::consts::PI;
        let pt = |i: usize, j: usize| { let th = i as f32 / seg as f32 * pi; let ph = j as f32 / seg as f32 * pi * 2.0; [th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos()] };
        for i in 0..seg { for j in 0..seg {
            let q = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
            for k in [0usize, 1, 2, 0, 2, 3] { let n = q[k]; self.v([cx + n[0] * rx, cy + n[1] * ry, cz + n[2] * rz], n, col, j as f32 / seg as f32, i as f32 / seg as f32); }
        } }
        self
    }
}

// ---------------------------------------------------------------- GL objects
pub struct Mesh { pub vao: glow::VertexArray, pub vbo: glow::Buffer, pub count: i32 }
pub fn upload(gl: &glow::Context, mb: &MB) -> Option<Mesh> {
    if mb.d.is_empty() { return None; }
    unsafe {
        let vao = gl.create_vertex_array().ok()?;
        gl.bind_vertex_array(Some(vao));
        let vbo = gl.create_buffer().ok()?;
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let bytes: &[u8] = std::slice::from_raw_parts(mb.d.as_ptr() as *const u8, mb.d.len() * 4);
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
        let stride = 12 * 4;
        for (loc, size, off) in [(0u32, 3i32, 0i32), (1, 3, 3), (2, 4, 6), (3, 2, 10)] {
            gl.enable_vertex_attrib_array(loc);
            gl.vertex_attrib_pointer_f32(loc, size, glow::FLOAT, false, stride, off * 4);
        }
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        Some(Mesh { vao, vbo, count: (mb.d.len() / 12) as i32 })
    }
}
pub fn free_mesh(gl: &glow::Context, m: &Mesh) { unsafe { gl.delete_vertex_array(m.vao); gl.delete_buffer(m.vbo); } }

pub struct Prog { pub p: glow::Program, u: HashMap<&'static str, glow::UniformLocation> }
impl Prog {
    pub fn u(&self, name: &str) -> Option<&glow::UniformLocation> { self.u.get(name) }
}
/// Compile a GLSL ES 3.0 pair: as it is in a browser, as desktop GLSL 3.30 on Windows.
pub fn compile(gl: &glow::Context, vs: &str, fs: &str, uniforms: &[&'static str]) -> Result<Prog, String> {
    let fix = |s: &str| if cfg!(target_arch = "wasm32") { s.to_string() } else { s.replacen("#version 300 es", "#version 330 core", 1) };
    unsafe {
        let mk = |ty: u32, src: &str| -> Result<glow::Shader, String> {
            let s = gl.create_shader(ty)?;
            gl.shader_source(s, &fix(src));
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) { return Err(gl.get_shader_info_log(s)); }
            Ok(s)
        };
        let p = gl.create_program()?;
        let v = mk(glow::VERTEX_SHADER, vs)?; let f = mk(glow::FRAGMENT_SHADER, fs)?;
        gl.attach_shader(p, v); gl.attach_shader(p, f);
        gl.bind_attrib_location(p, 0, "aPos"); gl.bind_attrib_location(p, 1, "aNrm"); gl.bind_attrib_location(p, 2, "aCol"); gl.bind_attrib_location(p, 3, "aUv");
        gl.link_program(p);
        if !gl.get_program_link_status(p) { return Err(gl.get_program_info_log(p)); }
        gl.delete_shader(v); gl.delete_shader(f);
        let mut u = HashMap::new();
        for n in uniforms { if let Some(l) = gl.get_uniform_location(p, n) { u.insert(*n, l); } }
        Ok(Prog { p, u })
    }
}

pub struct Target { pub fb: glow::Framebuffer, pub tex: glow::Texture, pub rb: Option<glow::Renderbuffer>, pub w: u32, pub h: u32 }
pub fn target(gl: &glow::Context, w: u32, h: u32, depth: bool) -> Option<Target> {
    unsafe {
        let tex = gl.create_texture().ok()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w as i32, h as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        let fb = gl.create_framebuffer().ok()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
        let mut rb = None;
        if depth {
            let r = gl.create_renderbuffer().ok()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, w as i32, h as i32);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(r));
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            rb = Some(r);
        }
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        Some(Target { fb, tex, rb, w, h })
    }
}
pub fn free_target(gl: &glow::Context, t: &Target) {
    unsafe { gl.delete_framebuffer(t.fb); gl.delete_texture(t.tex); if let Some(r) = t.rb { gl.delete_renderbuffer(r); } }
}

/// Texture params for a canvas-drawn texture: wrap, mipmaps + anisotropic filtering.
pub fn tex_params(gl: &glow::Context, t: glow::Texture, repeat: bool, mips: bool) {
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        let w = if repeat { glow::REPEAT } else { glow::CLAMP_TO_EDGE } as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, w);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, w);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        if mips {
            gl.generate_mipmap(glow::TEXTURE_2D);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
            gl.tex_parameter_f32(glow::TEXTURE_2D, 0x84FE, 8.0); // TEXTURE_MAX_ANISOTROPY (ignored if unsupported)
            let _ = gl.get_error();
        } else {
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        }
        gl.bind_texture(glow::TEXTURE_2D, None);
    }
}

pub type Gl = Rc<glow::Context>;

// ---------------------------------------------------------------- shaders
pub const SCENE_VS: &str = "#version 300 es
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNrm; layout(location=2) in vec4 aCol; layout(location=3) in vec2 aUv;
uniform mat4 uVP; uniform mat4 uModel;
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vUv;
void main(){ vec4 w = uModel * vec4(aPos, 1.0); vW = w.xyz; vN = mat3(uModel) * aNrm; vC = aCol; vUv = aUv; gl_Position = uVP * w; }";
// Same as the browser's, except canvas textures arrive premultiplied here, so they are un-premultiplied first.
pub const SCENE_FS: &str = "#version 300 es
precision highp float;
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vUv; out vec4 o;
uniform sampler2D uTex; uniform float uEmis; uniform vec3 uCam; uniform vec3 uAmb;
uniform vec4 uLPos[16]; uniform vec4 uLCol[16]; uniform int uLN;
uniform float uTime; uniform float uDrift; uniform vec3 uFog; uniform float uFogD; uniform float uCut; uniform vec4 uTint; uniform float uAlpha;
void main(){
  vec2 uv = vUv;
  if (uDrift > 0.0) uv += uDrift * 0.05 * vec2(sin(vW.y*2.7 + vW.x*1.9 + uTime*0.8), cos(vW.z*2.3 - vW.x*1.6 + uTime*0.6));
  vec4 tx = texture(uTex, uv); if (tx.a > 0.0) tx.rgb /= tx.a;
  vec4 base = tx * vC * uTint;
  if (base.a < uCut) discard;
  vec3 n = normalize(vN); if (!gl_FrontFacing) n = -n;
  vec3 col;
  if (uEmis > 0.5) col = base.rgb * 1.35;
  else {
    vec3 V = normalize(uCam - vW), L = uAmb * (0.75 + 0.25 * n.y);
    for (int i = 0; i < 16; i++) {
      if (i >= uLN) break;
      vec3 d = uLPos[i].xyz - vW; float dist = length(d); vec3 l = d / max(dist, 1e-3);
      float att = clamp(1.0 - dist / uLPos[i].w, 0.0, 1.0); att *= att;
      float nd = max(dot(n, l), 0.0) * 0.8 + 0.2 * (dot(n, l) * 0.5 + 0.5);
      float sp = pow(max(dot(n, normalize(l + V)), 0.0), 40.0) * 0.35;
      L += uLCol[i].rgb * uLCol[i].a * att * (nd + sp);
    }
    col = base.rgb * L;
  }
  float f = 1.0 - exp(-length(uCam - vW) * uFogD);
  o = vec4(mix(col, uFog, f), uAlpha);
}";
pub const SCENE_U: &[&str] = &["uVP", "uModel", "uTex", "uEmis", "uCam", "uAmb", "uLPos", "uLCol", "uLN", "uTime", "uDrift", "uFog", "uFogD", "uCut", "uTint", "uAlpha"];
pub const QUAD_VS: &str = "#version 300 es
out vec2 vUv; void main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); vUv = p; gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }";
