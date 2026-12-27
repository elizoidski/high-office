// HIGH OFFICE — GLSL for the 3D stages and the screen finish. Colours are linear inside the shaders; the scene
// target stores sqrt(colour / 4) so a plain 10-bit buffer holds bright lights without banding.
pub const COMMON: &str = "#version 300 es
precision highp float;
vec3 enc(vec3 c){ return sqrt(clamp(c, 0.0, 4.0) * 0.25); }
vec3 dec(vec3 c){ return c * c * 4.0; }
float hash(vec2 p){ vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
";
pub const SET_VS: &str = "#version 300 es
precision highp float;
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNrm; layout(location=2) in vec4 aCol; layout(location=3) in vec2 aUv;
uniform mat4 uVP; uniform vec4 uWave; uniform float uTime; uniform vec3 uR, uU; uniform mat4 uModel;
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vUv;
void main(){
  vec3 p = (uModel * vec4(aPos, 1.0)).xyz; vec3 n = mat3(uModel) * aNrm;
  if (uWave.x > 0.0) { // cloth (flags): hangs from its top edge or its left edge and ripples
    float k = aCol.a; float a = uTime * uWave.y - (uWave.w > 0.5 ? p.x : p.x * 0.6 + p.y) * uWave.z; // how loose the cloth is here rides in the colour's alpha
    p.z += sin(a) * uWave.x * k; n = normalize(vec3(cos(a) * uWave.x * uWave.z * k * 1.6, 0.0, 1.0));
  }
  if (aNrm.z > 1.5) p += uR * (aUv.x * 2.0 - 1.0) * aNrm.x + uU * (aUv.y * 2.0 - 1.0) * aNrm.y; // a glow that always faces the camera: placed by its middle, sized by its normal
  vW = p; vN = n; vC = vec4(aCol.rgb, uWave.x > 0.0 ? 1.0 : aCol.a); vUv = aUv; gl_Position = uVP * vec4(p, 1.0);
}";
/// Every solid thing on a stage. For untextured geometry the uv holds (material, parameter).
pub const SET_FS: &str = "
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vUv; out vec4 o;
uniform sampler2D uTex; uniform sampler2D uNoise; uniform sampler2D uRefl; uniform sampler2D uActors; uniform highp sampler2DShadow uShadow;
uniform float uTexOn, uCut, uTime, uBeat, uAlpha, uFloor, uWet, uReflK, uEmisK, uClip, uShadowK, uDrift;
uniform vec3 uCam, uAmbS, uAmbG, uFog, uSunD, uSunC; uniform vec2 uFogD; uniform vec2 uRes;
uniform vec4 uLP[14]; uniform vec4 uLC[14]; uniform int uLN;
uniform mat4 uShadowM; uniform vec3 uActX, uActY; uniform vec4 uKeys[3]; uniform vec4 uOut, uDoor;
float M;
vec4 nz(vec2 p){ return texture(uNoise, p); }
float bands(float x, float w){ float f = fract(x); return smoothstep(0.0, w, f) * smoothstep(0.0, w, 1.0 - f); }
float sunShadow(vec3 p, vec3 n){
  if (uShadowK < 0.5) return 1.0;
  vec4 s = uShadowM * vec4(p + n * 0.05, 1.0); vec3 q = s.xyz * 0.5 + 0.5; if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0 || q.z > 1.0) return 1.0;
  float r = 0.0; vec2 px = vec2(1.0 / 2048.0);
  for (int i = 0; i < 4; i++) { vec2 d = vec2(float(i & 1) - 0.5, float(i >> 1) - 0.5) * 1.6 * px; r += texture(uShadow, vec3(q.xy + d, q.z - 0.0012)); }
  return r * 0.25;
}
// how much of a light the fighters block: the ray to the light is cut with their plane (z = 0) and their silhouette is read there
float actorShadow(vec3 p, vec3 l, float soft){
  float dz = l.z - p.z; if (abs(dz) < 1e-3) return 1.0; float t = -p.z / dz; if (t <= 0.0 || t >= 1.0) return 1.0;
  vec3 h = p + (l - p) * t; if (h.y < -0.05) return 1.0;
  vec2 uv = vec2(dot(uActX, vec3(h.xy, 1.0)), dot(uActY, vec3(h.xy, 1.0))); if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) return 1.0;
  float d = length(p.xz - h.xz) ; return 1.0 - textureLod(uActors, uv, clamp(1.0 + d * soft, 0.0, 6.0)).a * 0.85;
}
void main(){
  if (uClip > 0.5 && vW.y < 0.0) discard;
  vec3 N = normalize(vN); if (dot(N, uCam - vW) < 0.0) N = -N;
  vec3 V = normalize(uCam - vW); float dist = length(uCam - vW);
  vec4 base = vC; float rough = 0.7, metal = 0.0, sheen = 0.0; vec3 emis = vec3(0.0); float wrap = 0.0;
  vec3 an = abs(N); vec2 q; vec3 T, B;
  if (an.y > 0.7) { q = vW.xz; T = vec3(1,0,0); B = vec3(0,0,1); } else if (an.x > 0.7) { q = vW.zy; T = vec3(0,0,1); B = vec3(0,1,0); } else { q = vW.xy; T = vec3(1,0,0); B = vec3(0,1,0); }
  if (uDrift > 0.0) q += uDrift * 0.09 * vec2(sin(q.y * 2.3 + uTime * 0.7) + 0.5 * sin(q.y * 5.1 - uTime * 1.1), cos(q.x * 2.0 + uTime * 0.6) + 0.5 * sin(q.x * 4.7 + uTime)); // the walls are breathing
  vec2 bump = vec2(0.0); float lod = clamp(dist * 0.02, 0.0, 1.0);
  if (uTexOn > 0.5) {
    vec4 tx = texture(uTex, vUv + uDrift * 0.004 * vec2(sin(vUv.y * 40.0 + uTime), cos(vUv.x * 40.0 + uTime * 0.8))); if (tx.a < uCut) discard; tx.rgb /= max(tx.a, 0.01); base = vec4(tx.rgb * vC.rgb, uCut > 0.0 ? 1.0 : tx.a);
    base.rgb = pow(max(base.rgb, 0.0), vec3(2.2)); emis = base.rgb * uEmisK; rough = 0.6; M = 0.0; if (uEmisK > 0.0) base.rgb *= 0.25; wrap = uCut > 0.0 ? 0.5 : 0.0;
  } else {
    base.rgb = pow(base.rgb, vec3(2.2)); M = floor(vUv.x + 0.5); float par = vUv.y;
    vec4 n1 = nz(q * 0.11), n2 = nz(q * 0.53 + 0.37);
    if (M < 0.5) { base.rgb *= 0.88 + 0.24 * n1.r; bump = (n2.gb - 0.5) * 0.12; }
    else if (M < 1.5) { // concrete: stains, pores and shuttering lines
      float st = n1.r * 0.6 + n2.r * 0.4; base.rgb *= 0.55 + 0.85 * st; vec2 g = vec2(bands(q.x / 2.4, 0.008), bands(q.y / 1.6, 0.012)); float seam = par > 0.5 ? 1.0 : g.x * g.y; base.rgb *= 0.55 + 0.45 * seam;
      base.rgb = mix(base.rgb, base.rgb * vec3(0.62, 0.56, 0.5), smoothstep(0.55, 0.8, nz(vec2(q.x * 0.35, q.y * 0.03)).r) * step(an.y, 0.7)); // drips down the walls
      bump = (n2.gb - 0.5) * 0.5 + (n1.gb - 0.5) * 0.3; rough = 0.86;
    }
    else if (M < 2.5) { // wood planks: par 0 = along x, 1 = along y
      vec2 w = par > 0.5 ? q.yx : q; float pl = floor(w.y / 0.24); float id = hash(vec2(pl, 7.0)); w.x += id * 9.0; vec4 gr = nz(vec2(w.x * 0.07, w.y * 1.7 + id)); vec4 gf = nz(vec2(w.x * 0.2, w.y * 6.0));
      base.rgb *= (0.62 + 0.55 * id) * (0.55 + 0.65 * gr.r + 0.25 * gf.r); float seam = bands(w.y / 0.24, 0.05); base.rgb *= 0.35 + 0.65 * seam; bump = (gr.gb - 0.5) * vec2(0.15, 0.4) * (par > 0.5 ? vec2(1.0) : vec2(1.0)); rough = 0.42 + 0.3 * gf.r;
    }
    else if (M < 3.5) { vec4 br = nz(vec2(q.x * 0.05, q.y * 5.0)); base.rgb *= 0.75 + 0.4 * br.r; rough = 0.3 + 0.25 * br.r + par * 0.3; metal = 0.85; bump = (n2.gb - 0.5) * 0.12; }
    else if (M < 4.5) { // tiles: par = tile size
      vec2 c = q / max(par, 0.05); vec2 id = floor(c); vec2 g = vec2(bands(c.x, 0.03), bands(c.y, 0.03)); float gr = g.x * g.y; base.rgb *= (0.82 + 0.3 * hash(id)) * (0.85 + 0.3 * n1.r); base.rgb = mix(base.rgb * 0.25, base.rgb, gr); rough = mix(0.9, 0.18 + 0.2 * n2.r, gr); bump = (n1.gb - 0.5) * 0.06;
    }
    else if (M < 5.5) { vec4 wv = nz(q * 6.0); base.rgb *= 0.7 + 0.6 * wv.r * (0.6 + 0.4 * n1.r); bump = (wv.gb - 0.5) * 0.35 + (n1.gb - 0.5) * 0.9 * par; rough = 0.95; sheen = 0.35; wrap = 0.3; }
    else if (M < 6.5) { // layered rock
      float y = vW.y + (n1.r - 0.5) * 1.6; float b = nz(vec2(y * 0.22, 0.3)).r * 0.6 + nz(vec2(y * 0.9, 0.7)).r * 0.4; base.rgb *= 0.45 + 1.05 * b; base.rgb *= 0.7 + 0.5 * n2.r;
      vec4 big = nz(vec2(q.x * 0.35, q.y * 0.08)); bump = (n2.gb - 0.5) * 1.2 + (big.gb - 0.5) * 1.8; rough = 0.95; wrap = 0.15;
    }
    else if (M < 7.5) { // sand: wind ripples that glitter
      vec4 d = nz(q * 0.05); float r = sin((q.y * 5.0 + d.r * 14.0 + q.x * 0.7)); base.rgb *= 0.8 + 0.25 * n1.r + 0.05 * r; bump = (n2.gb - 0.5) * 0.45 + vec2(0.1, 0.55) * cos(q.y * 5.0 + d.r * 14.0 + q.x * 0.7) * 0.35 * (1.0 - lod); rough = 0.95; wrap = 0.25;
      emis += vec3(1.0, 0.85, 0.6) * pow(nz(q * 7.0).a, 26.0) * 0.5 * (1.0 - lod);
    }
    else if (M < 8.5) { emis = base.rgb * (par > 99.0 ? (par - 100.0) * uKeys[0].w : par); base.rgb *= 0.1; }
    else if (M < 9.5) { // a tower block at night: par seeds which windows are lit
      vec2 c = an.x > 0.7 ? vec2(vW.z, vW.y) : vW.xy; vec2 sz = vec2(0.34, 0.46) * (1.0 + 0.5 * hash(vec2(par, 3.0))); vec2 id = floor(c / sz), f = fract(c / sz); float inw = step(0.2, f.x) * step(f.x, 0.84) * step(0.22, f.y) * step(f.y, 0.78);
      float h = hash(id + par * 13.7), h2 = hash(id * 1.7 + par); float lit = step(0.62, h) * inw * step(an.y, 0.7); vec3 wc = mix(vec3(1.0, 0.62, 0.25), vec3(0.55, 0.75, 1.0), step(0.72, h2)); wc = mix(wc, vec3(0.9, 0.3, 0.9), step(0.96, h2));
      float bl = 0.55 + 0.45 * sin(uTime * 0.7 * h2 + h * 40.0) * step(0.94, h); emis = wc * lit * (0.35 + 1.1 * h2) * bl * uKeys[2].x; base.rgb *= 0.6 + 0.4 * n1.r; rough = mix(0.8, 0.12, inw); metal = 0.3 * inw;
    }
    else if (M < 10.5) { vec4 lf = nz(q * 1.7 + vW.z); base.rgb *= 0.45 + 1.1 * lf.r; bump = (lf.gb - 0.5) * 1.6; rough = 0.6; wrap = 0.45; }
    else if (M < 11.5) { // LED wall: par picks the show
      vec2 c = q * 9.0; vec2 id = floor(c); vec2 f = fract(c) - 0.5; float px = smoothstep(0.5, 0.25, length(f)); float r = length(id * vec2(0.09, 0.09) - uKeys[1].xy * 0.81); vec3 cc;
      if (par < 0.5) { float w = sin(r * 1.5 - uTime * 5.0) * 0.5 + 0.5; float a = atan(id.y - uKeys[1].y * 9.0, id.x - uKeys[1].x * 9.0); cc = 0.5 + 0.5 * cos(vec3(0.0, 2.1, 4.2) + r * 0.35 + uTime * 0.8 + a * 2.0); cc *= pow(w, 2.0) + uBeat * smoothstep(3.0, 0.0, abs(r - (1.0 - uBeat) * 9.0)); }
      else { float col = floor(id.x / 3.0); float hh = (0.35 + 0.65 * nz(vec2(col * 0.037, uTime * 0.35)).r) * (0.6 + 0.6 * uBeat); float y = (id.y / 9.0 - uKeys[1].z) / uKeys[1].w; cc = step(y, hh) * mix(vec3(0.1, 1.0, 0.5), vec3(1.0, 0.1, 0.7), y) * step(0.5, mod(id.x, 3.0)); }
      emis = cc * cc * px * 2.6; base.rgb *= 0.05; rough = 0.25;
    }
    else if (M < 12.5) { rough = 0.06; base.rgb *= 0.5; metal = 0.5; } // dark glass
    else if (M < 13.5) { // open water
      vec2 w = vW.xz; vec4 a = nz(w * vec2(0.05, 0.11) + vec2(uTime * 0.012, uTime * 0.02)), b = nz(w * vec2(0.16, 0.34) - vec2(uTime * 0.03, -uTime * 0.024)); bump = ((a.gb - 0.5) * 1.1 + (b.gb - 0.5) * 0.7) * mix(1.0, 0.35, lod); rough = 0.12; metal = 0.0;
    }
    else if (M < 14.5) { base.rgb *= 0.94 + 0.12 * n1.r; rough = 0.14 + par * 0.3; sheen = 0.1; } // gloss paint, plastic
    else if (M < 15.5) { float fl = par > 0.0 ? 1.0 - 0.75 * step(0.93, nz(vec2(uTime * 0.21, par)).a) : 1.0; emis = base.rgb * 3.4 * fl; base.rgb *= 0.2; } // neon tube, par > 0 flickers
    else if (M < 16.5) { vec4 v = nz(q * 0.2 + nz(q * 0.13).rg * 0.35); float vein = smoothstep(0.06, 0.0, abs(v.r - 0.5)); base.rgb *= 0.85 + 0.2 * v.r; base.rgb = mix(base.rgb, base.rgb * vec3(0.45, 0.42, 0.45), vein * 0.7); rough = 0.13; } // marble
    else if (M < 17.5) { // epoxy garage floor: coloured flakes under a clear coat
      vec2 c = q * 42.0; vec2 id = floor(c); float h = hash(id); float fl = step(0.8, h) * smoothstep(0.5, 0.2, length(fract(c) - 0.5)); vec3 fc = h > 0.95 ? vec3(0.9) : h > 0.9 ? vec3(0.05, 0.05, 0.06) : h > 0.85 ? vec3(0.12, 0.25, 0.5) : vec3(0.45);
      base.rgb *= 0.8 + 0.35 * n1.r; base.rgb = mix(base.rgb, fc, fl * 0.7 * (1.0 - smoothstep(3.0, 11.0, dist))); base.rgb *= 1.0 - 0.35 * smoothstep(0.58, 0.8, nz(q * 0.09 + 0.6).r); rough = 0.17 + 0.16 * n2.r; bump = (n1.gb - 0.5) * 0.05;
    }
    else if (M < 18.5) { // painted block wall: par = height of the darker paint below
      vec2 c = vec2(q.x / 0.42, q.y / 0.21); c.x += 0.5 * floor(mod(c.y, 2.0)); vec2 id = floor(c), f = fract(c); float gr = smoothstep(0.0, 0.05, f.x) * smoothstep(0.0, 0.05, 1.0 - f.x) * smoothstep(0.0, 0.1, f.y) * smoothstep(0.0, 0.1, 1.0 - f.y);
      base.rgb *= (0.86 + 0.2 * hash(id)) * (0.8 + 0.35 * n1.r); if (q.y < par) base.rgb *= vec3(0.30, 0.34, 0.42); base.rgb = mix(base.rgb * 0.55, base.rgb, gr); if (par > 0.0) base.rgb = mix(base.rgb, vec3(0.75, 0.32, 0.06), step(abs(q.y - par), 0.035));
      vec2 e = vec2(smoothstep(0.06, 0.0, f.x) - smoothstep(0.94, 1.0, f.x), smoothstep(0.1, 0.0, f.y) - smoothstep(0.9, 1.0, f.y)); bump = (n2.gb - 0.5) * 0.4 - e * 0.45; rough = 0.62 + 0.2 * n2.r;
    }
    else if (M < 19.5) { // car paint: metal flakes under clear coat
      float s = nz(q * 9.0).a; base.rgb *= 0.75 + 0.25 * n1.r; base.rgb += base.rgb * pow(s, 10.0) * 1.2 * (1.0 - lod); rough = 0.1 + par * 0.4; metal = 0.35;
    }
    else if (M < 20.5) { // grass
      vec4 g = nz(q * 1.3), h = nz(q * vec2(5.0, 1.7)); base.rgb *= 0.35 + 0.8 * g.r * h.r + 0.45 * h.r; bump = (h.gb - 0.5) * 1.4; rough = 0.95; wrap = 0.4;
    }
    else if (M < 21.5) { // dance floor: lit squares, par picks the show (0 = asleep)
      vec2 c = q / 0.5; vec2 id = floor(c), f = abs(fract(c) - 0.5); float edge = smoothstep(0.48, 0.44, max(f.x, f.y)); float n = hash(id + floor(uTime * 2.1) * par); vec3 cc = 0.5 + 0.5 * cos(vec3(0.0, 2.1, 4.2) + n * 6.28 + uTime * 0.4 + (id.x + id.y) * 0.5);
      emis = mix(vec3(0.02, 0.03, 0.05), cc * cc * (0.25 + 1.1 * step(0.35, n) * (0.4 + 0.9 * uBeat)), par) * edge * (1.0 - 0.5 * dot(f, f) * 4.0); base.rgb *= 0.12; rough = 0.12;
    }
  }
  N = normalize(N - bump.x * T - bump.y * B);
  float refl = 0.0, wet = 0.0;
  if (uFloor > 0.5) { float pud = smoothstep(0.5, 0.62, nz(vW.xz * 0.045 + 0.2).r * 0.7 + nz(vW.xz * 0.16).r * 0.3) ; wet = mix(uWet, 1.0, pud * step(0.01, uWet) * 0.9); rough = mix(rough, 0.05, wet * 0.8); base.rgb *= 1.0 - 0.45 * wet; }
  float nv = max(dot(N, V), 0.02); vec3 F0 = mix(vec3(0.04), base.rgb, metal);
  vec3 dif = base.rgb * (1.0 - metal);
  float inside = uDoor.w > 0.5 ? smoothstep(uOut.w - 0.6, uOut.w + 0.6, vW.z) : 1.0;
  vec3 L = mix(uOut.rgb * (0.7 + 0.3 * N.y), mix(uAmbG, uAmbS, N.y * 0.5 + 0.5), inside); vec3 col = dif * L + F0 * L * 0.8;
  float a = max(rough * rough, 0.02); float sh = 2.0 / (a * a) - 1.5; float sn = (sh + 8.0) / 25.0;
  for (int i = 0; i < 14; i++) {
    if (i >= uLN) break;
    vec3 d = uLP[i].xyz - vW; float ds = length(d); if (ds > uLP[i].w) continue; vec3 l = d / max(ds, 1e-3);
    float at = 1.0 - ds / uLP[i].w; at = at * at / (1.0 + ds * ds * 0.06);
    float nl = (dot(N, l) + wrap) / (1.0 + wrap); if (nl <= 0.0) continue;
    if (uDoor.w > 0.5) { float a = (uOut.w - vW.z) / (uLP[i].z - vW.z); if (a > 0.0 && a < 1.0) { vec2 h = mix(vW.xy, uLP[i].xy, a); at *= smoothstep(-0.12, 0.12, h.x - uDoor.x) * smoothstep(-0.12, 0.12, uDoor.y - h.x) * smoothstep(-0.12, 0.12, uDoor.z - h.y); if (at <= 0.0) continue; } } // through the open garage door only
    if (uFloor > 0.5 && ds < 16.0) at *= actorShadow(vW, uLP[i].xyz, 0.7);
    float sp = min(pow(max(dot(N, normalize(l + V)), 0.0), min(sh, 900.0)) * sn, 24.0);
    col += uLC[i].rgb * uLC[i].a * at * nl * (dif + F0 * sp + sheen * base.rgb * pow(1.0 - nv, 3.0));
  }
  float nl = (dot(N, uSunD) + wrap) / (1.0 + wrap);
  if (nl > 0.0 && dot(uSunC, uSunC) > 0.0) {
    float s = sunShadow(vW, normalize(vN)); if (uFloor > 0.5) s *= actorShadow(vW, vW + uSunD * 60.0, 0.5);
    float sp = min(pow(max(dot(N, normalize(uSunD + V)), 0.0), min(sh, 900.0)) * sn, 24.0); col += uSunC * mix(0.22, 1.0, inside) * nl * s * (dif + F0 * sp);
  }
  float fr = pow(1.0 - nv, 5.0);
  if (uFloor > 0.5 && uReflK > 0.0) {
    vec2 uv = gl_FragCoord.xy / uRes; float r = mix(rough, 0.05, wet); if (M > 16.5) wet = max(wet, M > 20.5 ? 0.5 : 0.42); uv += (N.xz) * vec2(0.06, 0.1) * (0.35 + r) ;
    vec3 rf = dec(textureLod(uRefl, vec2(uv.x, uv.y), r * 6.0).rgb); float k = uReflK * mix(0.12, 0.85, wet) * (0.35 + 0.65 * (fr + 0.25)); col = col * (1.0 - k * 0.5) + rf * k;
  } else if (rough < 0.35 || M == 13.0) { // cheap surroundings for shiny things: the ambient sky colour with a bright band at the horizon
    vec3 R = reflect(-V, N); float up = R.y; vec3 e = mix(uAmbS * 2.2 + uFog * 0.8, uAmbS * 1.2, clamp(up * 1.4, 0.0, 1.0)); e = mix(uAmbG, e, smoothstep(-0.2, 0.15, up)); if (M == 13.0) { e = mix(uKeys[0].rgb, uKeys[2].yzw, clamp(up * 2.2, 0.0, 1.0)); fr = max(fr, 0.02); }
    col += e * mix(F0, vec3(1.0), fr) * (1.0 - rough);
  }
  col += emis; if (uTexOn < 0.5 && M == 8.0) col = emis;
  float f = 1.0 - exp(-max(dist - 9.0, 0.0) * uFogD.x); f = clamp(f + uFogD.y * exp(-max(vW.y, 0.0) * 1.1) * clamp((dist - 8.0) * 0.06, 0.0, 1.0), 0.0, 1.0);
  col = mix(col, uFog, f);
  o = vec4(enc(col), uAlpha * base.a);
}";
/// Light you can see: glow discs (kind 0), dusty beams (1), water caustic sheets (2), flat colour (3). Added over the scene.
pub const GLOW_FS: &str = "
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vUv; out vec4 o; uniform float uTime; uniform vec3 uCam; uniform sampler2D uNoise; uniform float uClip, uBeat, uKind;
void main(){
  if (uClip > 0.5 && vW.y < 0.0) discard;
  float a; if (uKind < 0.5) { float d = length(vUv * 2.0 - 1.0); a = max(1.0 - d, 0.0); a = a * a * (0.55 + 0.45 * a) + pow(max(1.0 - d * 3.0, 0.0), 2.0) * 0.5; }
  else if (uKind < 1.5) { vec3 V = normalize(uCam - vW); float e = abs(dot(normalize(vN), V)); float du = texture(uNoise, vW.xy * 0.16 + vec2(uTime * 0.015, -uTime * 0.01)).r * 0.6 + texture(uNoise, vW.xy * 0.4 + vec2(-uTime * 0.02, uTime * 0.012) + vW.z).r * 0.4; a = pow(e, 1.7) * pow(vUv.y, 1.6) * (0.35 + 1.1 * du); }
  else a = 1.0;
  o = vec4(vC.rgb * vC.a * a * 0.5, 0.0);
}";
pub const SKY_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uNoise; uniform vec4 uRay; uniform float uTime; uniform vec3 uTop, uMid, uLow, uSunD, uSunC; uniform vec4 uSkyP; // stars, clouds, sun size, moon
uniform float uFlip; uniform vec2 uRoll; uniform mat3 uLook;
void main(){
  vec2 n = vUv * 2.0 - 1.0; n = vec2(uRoll.y * n.x - uRoll.x * 0.5625 * n.y, uRoll.x * 1.7778 * n.x + uRoll.y * n.y); vec3 d = normalize(vec3((n.x) / uRay.x, (n.y - uRay.w) / uRay.y, -1.0)); d = uLook * d; if (uFlip > 0.5) d.y = -d.y; d.x += uRay.z * 0.02; d = normalize(d); float y = d.y;
  vec3 c = mix(uLow, uMid, smoothstep(0.0, 0.16, y)); c = mix(c, uTop, smoothstep(0.1, 0.55, y));
  float sd = dot(d, normalize(uSunD)); vec3 glow = uSunC * (pow(max(sd, 0.0), 18.0) * 0.08 + pow(max(sd, 0.0), 260.0) * 0.30);
  vec2 cp = d.xz / max(y + 0.10, 0.03); vec2 mv = vec2(uTime * 0.004, 0.0);
  float n1 = texture(uNoise, cp * vec2(0.05, 0.075) + mv).r, n2 = texture(uNoise, cp * vec2(0.16, 0.22) + mv * 2.0 + 0.4).r; float cl = smoothstep(0.52, 0.86, n1 * 0.68 + n2 * 0.36) * smoothstep(0.0, 0.1, y) * uSkyP.y;
  if (uSkyP.x > 0.0) { vec2 g = d.xy * 90.0; vec2 id = floor(g); float h = hash(id); vec2 f = fract(g) - 0.5 - (vec2(hash(id + 3.1), hash(id + 7.7)) - 0.5) * 0.7; float tw = 0.6 + 0.4 * sin(uTime * (1.0 + h * 3.0) + h * 60.0); c += vec3(0.9, 0.95, 1.0) * smoothstep(0.075 * h, 0.0, length(f)) * step(0.86, h) * tw * uSkyP.x * smoothstep(0.02, 0.3, y) * (1.0 - cl); }
  float disc = smoothstep(uSkyP.z, uSkyP.z + 0.00035, sd);
  if (uSkyP.w > 0.5) { float cr = texture(uNoise, d.xy * 1.9).r; c += uSunC * disc * (0.75 + 0.6 * cr) * 1.6; } else c += uSunC * disc * 2.4;
  c += glow; vec3 lit = mix(uMid * 0.5 + uTop * 0.25, uSunC * 0.55 + uLow * 0.5, clamp(pow(max(sd, 0.0), 3.0) * 0.8 + 0.25 * n2 + (0.6 - n1) * 0.7, 0.0, 1.0)); c = mix(c, lit, cl * 0.85);
  o = vec4(enc(c), 1.0);
}";
/// Snow, dust, embers, confetti: quads placed from their number alone.
pub const PART_VS: &str = "#version 300 es
precision highp float;
uniform mat4 uVP; uniform float uTime; uniform vec3 uR, uU; uniform vec4 uBox; uniform vec4 uPart; // kind, speed, size, beat ; uBox = x range, height, z near/far
out vec2 vUv; out vec4 vC;
float h(float n){ return fract(sin(n * 127.1 + 11.7) * 43758.5453); }
void main(){
  int v = gl_VertexID % 6; float i = float(gl_VertexID / 6); vec2 q = vec2(v == 1 || v == 2 || v == 4 ? 1.0 : -1.0, v == 2 || v == 4 || v == 5 ? 1.0 : -1.0); vUv = q;
  float a = h(i), b = h(i + 71.3), c = h(i + 153.7), d = h(i + 311.1); float life = fract(a + uTime * uPart.y * (0.5 + b)); vec3 p; float s = uPart.z * (0.5 + d); float al = sin(life * 3.14159);
  p.z = mix(uBox.z, uBox.w, c); p.x = mix(uBox.x, uBox.y, b) + sin(uTime * (0.3 + a) + i) * 0.4;
  if (uPart.x < 0.5) { p.y = d * 6.0 + sin(uTime * 0.2 + i) * 0.3; vC = vec4(1.0, 0.9, 0.75, 0.22 * al); } // dust
  else if (uPart.x < 1.5) { p.y = life * 5.5; p.x += sin(life * 9.0 + i) * 0.35 * life; vC = vec4(1.0, 0.45, 0.12, al * 1.3); s *= 1.0 - life * 0.5; } // embers
  else if (uPart.x < 2.5) { p.y = 7.0 - life * 7.4; p.x += life * 1.4; vC = vec4(0.95, 0.97, 1.0, 0.7 * al); } // snow
  else { p.y = 7.0 - life * 7.4; float r = uTime * (3.0 + a * 5.0) + i; q.x *= cos(r); q = mat2(cos(a * 6.0), sin(a * 6.0), -sin(a * 6.0), cos(a * 6.0)) * q; vC = vec4(0.5 + 0.5 * cos(vec3(0.0, 2.1, 4.2) + a * 6.28), 0.9 * al); vUv *= 0.2; } // confetti
  gl_Position = uVP * vec4(p + (uR * q.x + uU * q.y) * s, 1.0);
}";
pub const PART_FS: &str = "
in vec2 vUv; in vec4 vC; out vec4 o; void main(){ float a = max(1.0 - dot(vUv, vUv), 0.0); o = vec4(vC.rgb * vC.a * a * a * 0.6, 0.0); }";
/// Ambient occlusion from the depth buffer, half size.
pub const AO_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uDepth; uniform vec4 uProj; uniform vec2 uPx; // near, far, fx, fy
float ld(vec2 uv){ float z = texture(uDepth, uv).r * 2.0 - 1.0; return 2.0 * uProj.x * uProj.y / (uProj.y + uProj.x - z * (uProj.y - uProj.x)); }
void main(){
  float d = ld(vUv); if (d > 60.0) { o = vec4(1.0); return; } float r0 = min(0.42 * uProj.w / d * 0.5, 0.22); float rot = hash(gl_FragCoord.xy) * 6.283; float s = 0.0; float dx = ld(vUv + vec2(uPx.x, 0.0)) - ld(vUv - vec2(uPx.x, 0.0)), dy = ld(vUv + vec2(0.0, uPx.y)) - ld(vUv - vec2(0.0, uPx.y)); vec2 g = clamp(vec2(dx, dy) * 0.5, -0.4, 0.4) / uPx;
  for (int i = 0; i < 10; i++) { float a = rot + float(i) * 2.4; float r = r0 * sqrt((float(i) + 0.5) / 10.0); vec2 of = vec2(cos(a) * uProj.z / uProj.w, sin(a)) * r; float e = d + dot(of, g) - ld(vUv + of); s += clamp(e * 4.0 - 0.06, 0.0, 1.0) * smoothstep(1.4, 0.3, e); }
  o = vec4(vec3(1.0 - s / 10.0 * 0.95), 1.0);
}";
/// Scene -> screen colours: occlusion, soft focus with distance, light shafts, film tone curve.
pub const TONE_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uScene, uDepth, uAo; uniform vec4 uProj; uniform vec2 uPx; uniform vec4 uFx; uniform vec3 uShaft; uniform vec3 uShaftC; uniform vec3 uTint; // uFx: ao on, blur, exposure, dim
float ld(vec2 uv){ float z = texture(uDepth, uv).r * 2.0 - 1.0; return 2.0 * uProj.x * uProj.y / (uProj.y + uProj.x - z * (uProj.y - uProj.x)); }
void main(){
  float d = ld(vUv); float coc = clamp(smoothstep(uProj.z + 3.5, uProj.z + 26.0, d) * uFx.y + max(uFx.y - 1.0, 0.0), 0.0, 3.0); vec3 c;
  if (coc < 0.05) c = dec(texture(uScene, vUv).rgb);
  else { vec3 s = vec3(0.0); float w = 0.0; for (int i = 0; i < 9; i++) { float a = float(i) * 2.4; vec2 of = vec2(cos(a), sin(a)) * sqrt(float(i) / 9.0) * coc * 5.0 * uPx; vec3 t = dec(textureLod(uScene, vUv + of, coc * 0.8).rgb); float k = 1.0 + dot(t, vec3(0.6)); s += t * k; w += k; } c = s / w; }
  if (uFx.x > 0.5) { float a = 0.0; for (int i = 0; i < 4; i++) a += texture(uAo, vUv + (vec2(float(i & 1), float(i >> 1)) - 0.5) * 3.0 * uPx).r; a *= 0.25; c *= mix(1.0, a, smoothstep(70.0, 30.0, d)); }
  if (uShaft.z > 0.0) { vec3 s = vec3(0.0); vec2 dl = (uShaft.xy - vUv) / 18.0; vec2 uv = vUv + dl * hash(gl_FragCoord.xy); for (int i = 0; i < 16; i++) { vec3 t = dec(textureLod(uScene, uv, 3.0).rgb); s += max(t - 0.9, 0.0) * (1.0 - float(i) / 16.0); uv += dl; } c += min(s / 16.0, 1.4) * uShaft.z * uShaftC; }
  c *= uFx.z * uTint; c = (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14); c = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)); c *= 1.0 - uFx.w;
  o = vec4(c, 1.0);
}";
/// One halving step; `uKey` > 0 keeps only what is brighter than it (start of the glow chain), < 0 packs (inside mask, brightness, -, alpha) of the fighters.
pub const DOWN_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uSrc; uniform vec2 uPx; uniform float uKey;
vec4 g(vec2 d){ vec4 t = texture(uSrc, vUv + d * uPx); if (uKey > 0.0) { float m = max(t.r, max(t.g, t.b)); t.rgb *= smoothstep(uKey, uKey + 0.28, m); } else if (uKey < 0.0) { float l = dot(t.rgb, vec3(0.333)); vec3 ln = t.rgb - vec3(0.09, 0.075, 0.113) * t.a; float inside = smoothstep(0.03, 0.16, max(abs(ln.r), max(abs(ln.g), abs(ln.b)))) * t.a; t = vec4(inside, l, 0.0, t.a); } return t; }
void main(){ o = (g(vec2(-0.5, -0.5)) + g(vec2(0.5, -0.5)) + g(vec2(-0.5, 0.5)) + g(vec2(0.5, 0.5))) * 0.25; }";
pub const BLUR_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uSrc; uniform vec2 uDir;
void main(){ o = texture(uSrc, vUv) * 0.227 + (texture(uSrc, vUv + uDir * 1.385) + texture(uSrc, vUv - uDir * 1.385)) * 0.316 + (texture(uSrc, vUv + uDir * 3.231) + texture(uSrc, vUv - uDir * 3.231)) * 0.0703; }";
pub const UP_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uSrc; uniform vec2 uPx; uniform float uKey;
void main(){ vec4 s = texture(uSrc, vUv) * 4.0; for (int i = 0; i < 4; i++) { vec2 d = vec2(float(i & 1) * 2.0 - 1.0, float(i >> 1) * 2.0 - 1.0); s += texture(uSrc, vUv + d * uPx) * 1.0 + texture(uSrc, vUv + vec2(d.x * float(1 - (i >> 1)) * 2.0, d.y * float(i & 1) * 2.0) * uPx); } o = s / 12.0 * uKey; }";
/// The drawn fighters turned into lit figures: a height field is guessed from the blurred insides of the drawing, so
/// sleeves, faces and coats pick up the stage's lights, with a bright edge from the lamps behind.
pub const ACTOR_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uSrc, uB1, uB2, uNoise; uniform vec2 uPx; uniform vec3 uInvX, uInvY; uniform vec3 uCam; uniform vec3 uAmbS, uAmbG, uSunD, uSunC; uniform vec4 uLP[14]; uniform vec4 uLC[14]; uniform int uLN; uniform float uLit;
float hgt(vec2 uv){ vec4 a = texture(uB1, uv), b = texture(uB2, uv); return a.r * 0.9 + b.r * 2.4 + a.g * 0.55; }
void main(){
  vec4 s = texture(uSrc, vUv); if (s.a < 0.004) { o = vec4(0.0); return; }
  vec3 al = s.rgb / s.a; float line = 1.0 - smoothstep(0.03, 0.13, max(abs(al.r - 0.09), max(abs(al.g - 0.075), abs(al.b - 0.113))));
  vec2 e = uPx * 2.0; vec2 g = vec2(hgt(vUv + vec2(e.x, 0.0)) - hgt(vUv - vec2(e.x, 0.0)), hgt(vUv + vec2(0.0, e.y)) - hgt(vUv - vec2(0.0, e.y))); vec3 N = normalize(vec3(-g * 2.6, 1.0));
  vec3 P = vec3(dot(uInvX, vec3(vUv, 1.0)), dot(uInvY, vec3(vUv, 1.0)), 0.15); vec3 V = normalize(uCam - P); vec3 lin = pow(max(al, 0.0), vec3(2.2)); float lum = dot(lin, vec3(0.3, 0.6, 0.1));
  vec3 L = mix(uAmbG, uAmbS, N.y * 0.5 + 0.5) * 1.2 + vec3(0.34) + vec3(0.46, 0.45, 0.43) * max(dot(N, vec3(-0.40, 0.55, 0.733)), 0.0); vec3 rim = vec3(0.0), spc = vec3(0.0); float edge = 1.0 - texture(uB1, vUv).a; float fr = clamp(pow(1.0 - N.z, 1.4) * 1.5 + edge * 1.1, 0.0, 1.0); // turned-away faces and the outside edge
  for (int i = 0; i < 14; i++) { if (i >= uLN) break; vec3 d = uLP[i].xyz - P; float ds = length(d); if (ds > uLP[i].w) continue; vec3 l = d / max(ds, 0.001); float at = 1.0 - ds / uLP[i].w; at = at * at / (1.0 + ds * ds * 0.05) * uLC[i].a;
    float nl = max(dot(N, normalize(vec3(l.xy, max(l.z, 0.0) + 0.25))), 0.0); L += uLC[i].rgb * at * nl * (l.z > -0.1 ? 0.8 : 0.35);
    float back = smoothstep(0.25, -0.5, l.z); float side = max(dot(normalize(N.xy + 1e-4), normalize(l.xy + 1e-4)) * 0.7 + 0.3, 0.0); rim += uLC[i].rgb * at * fr * side * (0.35 + 1.5 * back);
    spc += uLC[i].rgb * at * pow(max(dot(N, normalize(l + V)), 0.0), 28.0) * 0.35; }
  float sl = max(dot(N, normalize(vec3(uSunD.xy, max(uSunD.z, 0.0) + 0.3))), 0.0); L += uSunC * sl * (uSunD.z > 0.0 ? 0.55 : 0.28); rim += uSunC * fr * max(dot(normalize(N.xy + 1e-4), normalize(uSunD.xy)) * 0.75 + 0.35, 0.0) * (uSunD.z < 0.0 ? 1.1 : 0.4);
  float occ = 0.72 + 0.28 * smoothstep(0.2, 0.95, texture(uB1, vUv).r) ; float foot = 0.7 + 0.3 * smoothstep(0.0, 0.9, P.y);
  vec3 c = lin * L * occ * foot + (rim * (0.16 + 0.70 * sqrt(lum)) + spc * (0.15 + lum)) * (1.0 - line * 0.55); c = mix(c, lin * L * 0.8 + rim * 0.12, line * 0.7);
  c = c / (1.0 + max(c - 0.75, 0.0)); c = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)); float white = smoothstep(0.93, 0.99, min(al.r, min(al.g, al.b))); c = mix(c, al, white * 0.6);
  o = vec4(mix(al, c, uLit) * s.a, s.a);
}";
/// Last pass over the whole picture (everything but the score display).
pub const POST_FS: &str = "
in vec2 vUv; out vec4 o; uniform sampler2D uSrc, uBloom; uniform vec2 uRes; uniform float uTime, uBloomK, uAb, uVig, uSat, uInv, uGrain, uRad, uBars; uniform vec2 uCtr; uniform vec4 uWave[4]; uniform vec3 uGradeA, uGradeB; uniform float uFade;
void main(){
  vec2 uv = vUv; float asp = uRes.x / uRes.y;
  for (int i = 0; i < 4; i++) { if (uWave[i].w <= 0.0) continue; vec2 d = (uv - uWave[i].xy) * vec2(asp, 1.0); float r = length(d); float k = (r - uWave[i].z) / 0.055; float p = exp(-k * k) * uWave[i].w; uv -= d / max(r, 0.001) * p * 0.03 / vec2(asp, 1.0); }
  vec2 cd = uv - 0.5; float ab = uAb + uRad * 0.004; vec3 c;
  if (uRad > 0.01) { vec2 dir = (uCtr - uv) * uRad * 0.09; c = vec3(0.0); float j = hash(gl_FragCoord.xy); for (int i = 0; i < 10; i++) { float t = (float(i) + j) / 10.0; vec2 p = uv + dir * t; c += vec3(texture(uSrc, p + cd * ab).r, texture(uSrc, p).g, texture(uSrc, p - cd * ab).b); } c *= 0.1; }
  else if (ab > 0.0004) c = vec3(texture(uSrc, uv + cd * ab).r, texture(uSrc, uv).g, texture(uSrc, uv - cd * ab).b); else c = texture(uSrc, uv).rgb;
  vec3 b = texture(uBloom, uv).rgb; c = 1.0 - (1.0 - c) * (1.0 - clamp(b * uBloomK, 0.0, 0.95));
  float l = dot(c, vec3(0.3, 0.59, 0.11)); c = mix(vec3(l), c, uSat); c *= mix(uGradeA, uGradeB, smoothstep(0.05, 0.8, l)); c = mix(c, c * c * (3.0 - 2.0 * c), 0.35);
  if (uInv > 0.0) c = mix(c, vec3(step(l, 0.38)) * mix(vec3(1.0), uGradeB, 0.3), uInv);
  float v = dot(cd * vec2(1.1, 1.25), cd * vec2(1.1, 1.25)); c *= 1.0 - uVig * smoothstep(0.12, 0.62, v); c += (hash(gl_FragCoord.xy + fract(uTime) * 91.7) - 0.5) * uGrain;
  if (uBars > 0.0) c *= step(uBars, vUv.y) * step(vUv.y, 1.0 - uBars); c *= 1.0 - uFade;
  o = vec4(c, 1.0);
}";
