// HIGH OFFICE — THE GARAGE (chill mode): js/garage/engine.js
// A tiny WebGL2 renderer: mesh builder, lit scene shader, textures from canvases, framebuffers, camera maths.
// No libraries. Exposes window.GX.
(function () {
  'use strict';
  const GX = {};
  window.GX = GX;
  let gl = null;

  // ---------------------------------------------------------------- maths (column-major 4x4)
  const M4 = {
    ident() { const m = new Float32Array(16); m[0] = m[5] = m[10] = m[15] = 1; return m; },
    mul(a, b) {
      const o = new Float32Array(16);
      for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) {
        let s = 0; for (let k = 0; k < 4; k++) s += a[k * 4 + r] * b[c * 4 + k];
        o[c * 4 + r] = s;
      }
      return o;
    },
    persp(fovy, asp, n, f) {
      const t = 1 / Math.tan(fovy / 2), o = new Float32Array(16);
      o[0] = t / asp; o[5] = t; o[10] = (f + n) / (n - f); o[11] = -1; o[14] = 2 * f * n / (n - f);
      return o;
    },
    look(e, c, u) {
      let zx = e[0] - c[0], zy = e[1] - c[1], zz = e[2] - c[2];
      let l = Math.hypot(zx, zy, zz); zx /= l; zy /= l; zz /= l;
      let xx = u[1] * zz - u[2] * zy, xy = u[2] * zx - u[0] * zz, xz = u[0] * zy - u[1] * zx;
      l = Math.hypot(xx, xy, xz); xx /= l; xy /= l; xz /= l;
      const yx = zy * xz - zz * xy, yy = zz * xx - zx * xz, yz = zx * xy - zy * xx;
      const o = new Float32Array(16);
      o[0] = xx; o[1] = yx; o[2] = zx; o[4] = xy; o[5] = yy; o[6] = zy; o[8] = xz; o[9] = yz; o[10] = zz;
      o[12] = -(xx * e[0] + xy * e[1] + xz * e[2]); o[13] = -(yx * e[0] + yy * e[1] + yz * e[2]); o[14] = -(zx * e[0] + zy * e[1] + zz * e[2]); o[15] = 1;
      return o;
    },
    trs(x, y, z, ry, sx, sy, sz) { // translate * rotateY * scale
      const c = Math.cos(ry), s = Math.sin(ry), o = new Float32Array(16);
      o[0] = c * sx; o[2] = -s * sx; o[5] = sy; o[8] = s * sz; o[10] = c * sz; o[12] = x; o[13] = y; o[14] = z; o[15] = 1;
      return o;
    }
  };
  GX.M4 = M4;

  // ---------------------------------------------------------------- mesh builder
  function MB() { this.p = []; this.n = []; this.c = []; this.u = []; }
  MB.prototype.v = function (x, y, z, nx, ny, nz, col, u, v) {
    this.p.push(x, y, z); this.n.push(nx, ny, nz); this.c.push(col[0], col[1], col[2], col.length > 3 ? col[3] : 1); this.u.push(u, v);
  };
  // quad a,b,c,d counter-clockwise seen from the front, uv 0..us / 0..vs
  MB.prototype.quad = function (a, b, c, d, col, us, vs) {
    us = us || 1; vs = vs || 1;
    const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2], wx = d[0] - a[0], wy = d[1] - a[1], wz = d[2] - a[2];
    let nx = uy * wz - uz * wy, ny = uz * wx - ux * wz, nz = ux * wy - uy * wx; const l = Math.hypot(nx, ny, nz) || 1; nx /= l; ny /= l; nz /= l;
    const U = [[0, 0], [us, 0], [us, vs], [0, vs]], P = [a, b, c, d]; // FLIP_Y: v=1 is the image top
    [0, 1, 2, 0, 2, 3].forEach((i) => this.v(P[i][0], P[i][1], P[i][2], nx, ny, nz, col, U[i][0], U[i][1]));
    return this;
  };
  // axis-aligned box. o.tile: metres per texture repeat (0 = stretch 0..1 per face). o.skip: {top,bottom,px,nx,pz,nz}. o.inward: faces point in (rooms)
  MB.prototype.box = function (x0, y0, z0, x1, y1, z1, col, o) {
    o = o || {}; const sk = o.skip || {}, t = o.tile || 0;
    const r = (a) => (t ? a / t : 1);
    const w = x1 - x0, h = y1 - y0, d = z1 - z0;
    const F = [];
    if (!sk.pz) F.push([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], r(w), r(h)]);
    if (!sk.nz) F.push([[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], r(w), r(h)]);
    if (!sk.px) F.push([[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], r(d), r(h)]);
    if (!sk.nx) F.push([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], r(d), r(h)]);
    if (!sk.top) F.push([[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], r(w), r(d)]);
    if (!sk.bottom) F.push([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], r(w), r(d)]);
    F.forEach((f) => { if (o.inward) this.quad(f[1], f[0], f[3], f[2], col, f[4], f[5]); else this.quad(f[0], f[1], f[2], f[3], col, f[4], f[5]); });
    return this;
  };
  MB.prototype.cyl = function (cx, y0, cz, r, h, seg, col, o) {
    o = o || {}; seg = seg || 16; const r1 = o.r1 != null ? o.r1 : r;
    for (let i = 0; i < seg; i++) {
      const a0 = i / seg * Math.PI * 2, a1 = (i + 1) / seg * Math.PI * 2;
      const p = (a, rr, y) => [cx + Math.sin(a) * rr, y, cz + Math.cos(a) * rr];
      this.quad(p(a0, r, y0), p(a1, r, y0), p(a1, r1, y0 + h), p(a0, r1, y0 + h), col, 1 / seg, 1);
      if (o.cap !== false) {
        const c = [cx, y0 + h, cz], a = p(a0, r1, y0 + h), b = p(a1, r1, y0 + h);
        [c, a, b].forEach((q) => this.v(q[0], q[1], q[2], 0, 1, 0, o.capCol || col, 0.5, 0.5));
      }
    }
    return this;
  };
  MB.prototype.sphere = function (cx, cy, cz, rx, ry, rz, seg, col) {
    seg = seg || 12;
    const P = (i, j) => { const th = i / seg * Math.PI, ph = j / seg * Math.PI * 2; return [Math.sin(th) * Math.sin(ph), Math.cos(th), Math.sin(th) * Math.cos(ph)]; };
    for (let i = 0; i < seg; i++) for (let j = 0; j < seg; j++) {
      const q = [P(i, j), P(i + 1, j), P(i + 1, j + 1), P(i, j + 1)];
      [0, 1, 2, 0, 2, 3].forEach((k) => { const n = q[k]; this.v(cx + n[0] * rx, cy + n[1] * ry, cz + n[2] * rz, n[0], n[1], n[2], col, j / seg, i / seg); });
    }
    return this;
  };

  GX.MB = MB;

  // ---------------------------------------------------------------- GL setup
  function compile(vs, fs) {
    const mk = (type, src) => {
      const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) + '\n' + src.split('\n').map((l, i) => (i + 1) + ': ' + l).join('\n'));
      return s;
    };
    const p = gl.createProgram();
    gl.attachShader(p, mk(gl.VERTEX_SHADER, vs)); gl.attachShader(p, mk(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
    const U = {}, n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < n; i++) { const info = gl.getActiveUniform(p, i); const nm = info.name.replace(/\[0\]$/, ''); U[nm] = gl.getUniformLocation(p, info.name); }
    return { p: p, u: U };
  }
  GX.compile = compile;

  GX.upload = function (mb) {
    if (!mb.p.length) return null;
    const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
    const put = (arr, loc, size) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(arr), gl.STATIC_DRAW); gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0); };
    put(mb.p, 0, 3); put(mb.n, 1, 3); put(mb.c, 2, 4); put(mb.u, 3, 2);
    gl.bindVertexArray(null);
    return { vao: vao, count: mb.p.length / 3 };
  };

  GX.texture = function (canvas, o) {
    o = o || {};
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
    const rep = o.repeat ? gl.REPEAT : gl.CLAMP_TO_EDGE;
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, rep); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, rep);
    if (o.mips !== false) { gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); }
    else gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    const ext = gl.getExtension('EXT_texture_filter_anisotropic');
    if (ext && o.mips !== false) gl.texParameterf(gl.TEXTURE_2D, ext.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    return t;
  };
  GX.updateTexture = function (t, canvas) {
    gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, canvas);
  };
  GX.canvas = function (w, h, draw) { const c = document.createElement('canvas'); c.width = w; c.height = h; if (draw) draw(c.getContext('2d'), w, h); return c; };

  GX.target = function (w, h, depth) {
    const tex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fb = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    let rb = null;
    if (depth) { rb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, rb); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, rb); }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { fb: fb, tex: tex, rb: rb, w: w, h: h };
  };
  GX.freeTarget = function (t) { if (!t) return; gl.deleteFramebuffer(t.fb); gl.deleteTexture(t.tex); if (t.rb) gl.deleteRenderbuffer(t.rb); };

  // ---------------------------------------------------------------- scene shader
  const SCENE_VS = `#version 300 es
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNrm; layout(location=2) in vec4 aCol; layout(location=3) in vec2 aUv;
uniform mat4 uVP; uniform mat4 uModel;
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vUv;
void main(){ vec4 w = uModel * vec4(aPos, 1.0); vW = w.xyz; vN = mat3(uModel) * aNrm; vC = aCol; vUv = aUv; gl_Position = uVP * w; }`;
  const SCENE_FS = `#version 300 es
precision highp float;
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vUv; out vec4 o;
uniform sampler2D uTex; uniform float uEmis; uniform vec3 uCam; uniform vec3 uAmb;
uniform vec4 uLPos[16]; uniform vec4 uLCol[16]; uniform int uLN;
uniform float uTime; uniform float uDrift; uniform vec3 uFog; uniform float uFogD; uniform float uCut; uniform vec4 uTint; uniform float uAlpha;
void main(){
  vec2 uv = vUv;
  // psychedelic "drifting textures": surfaces flow and breathe in world space
  if (uDrift > 0.0) uv += uDrift * 0.05 * vec2(sin(vW.y*2.7 + vW.x*1.9 + uTime*0.8), cos(vW.z*2.3 - vW.x*1.6 + uTime*0.6));
  vec4 base = texture(uTex, uv) * vC * uTint;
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
  o = vec4(mix(col, uFog, f), uAlpha); // uAlpha < 1 only in the glass pass (blending on)
}`;
  const QUAD_VS = `#version 300 es
out vec2 vUv; void main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); vUv = p; gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }`;
  const COPY_FS = `#version 300 es
precision highp float; in vec2 vUv; out vec4 o; uniform sampler2D uTex; void main(){ o = texture(uTex, vUv); }`;
  GX.QUAD_VS = QUAD_VS;

  GX.init = function (canvas) {
    gl = canvas.getContext('webgl2', { antialias: false, alpha: false, preserveDrawingBuffer: true });
    if (!gl) return null;
    GX.gl = gl;
    GX.scene = compile(SCENE_VS, SCENE_FS);
    GX.copy = compile(QUAD_VS, COPY_FS);
    GX.emptyVao = gl.createVertexArray();
    GX.white = GX.texture(GX.canvas(4, 4, (q) => { q.fillStyle = '#fff'; q.fillRect(0, 0, 4, 4); }), { mips: false });
    return gl;
  };
  GX.fullscreen = function () { gl.bindVertexArray(GX.emptyVao); gl.drawArrays(gl.TRIANGLES, 0, 3); };
})();
