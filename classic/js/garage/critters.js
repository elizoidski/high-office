// HIGH OFFICE — THE GARAGE: js/garage/critters.js
// Everything alive (or that you think is alive): the aquarium bar's fish, kelp, bubbles and food flakes, plus the
// hallucinations trips produce: fish escaping the tank on strong psychedelics, DMT "entities", the shadow figure
// at the edge of vision on stimulant psychosis, and the absinthe green fairy (a famous myth, played as a joke).
// Produces camera-facing sprites that main.js draws. Exposes window.GarageCritters.
(function () {
  'use strict';
  const TAU = Math.PI * 2, OL = '#12151c';
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const rand = (a, b) => a + Math.random() * (b - a);

  // ---------------------------------------------------------------- sprite art (drawn facing right)
  function fishArt(q, w, h, k) {
    const cx = w * 0.46, cy = h / 2;
    q.lineJoin = 'round'; q.lineWidth = 3; q.strokeStyle = OL;
    const body = (rx, ry, col) => { q.fillStyle = col; q.beginPath(); q.ellipse(cx, cy, rx, ry, 0, 0, TAU); q.fill(); q.stroke(); };
    const tail = (col, s) => { q.fillStyle = col; q.beginPath(); q.moveTo(cx - w * 0.28, cy); q.lineTo(cx - w * 0.46, cy - h * 0.3 * s); q.lineTo(cx - w * 0.42, cy); q.lineTo(cx - w * 0.46, cy + h * 0.3 * s); q.closePath(); q.fill(); q.stroke(); };
    const eye = (x) => { q.fillStyle = '#fff'; q.beginPath(); q.arc(x, cy - h * 0.06, h * 0.09, 0, TAU); q.fill(); q.stroke(); q.fillStyle = '#111'; q.beginPath(); q.arc(x + 2, cy - h * 0.06, h * 0.045, 0, TAU); q.fill(); };
    if (k === 'clown') {
      tail('#ff7a1a', 1); body(w * 0.3, h * 0.28, '#ff7a1a');
      q.save(); q.beginPath(); q.ellipse(cx, cy, w * 0.3, h * 0.28, 0, 0, TAU); q.clip();
      q.fillStyle = '#fff'; [-0.12, 0.06, 0.22].forEach((o) => q.fillRect(cx + w * o - 6, 0, 12, h)); q.restore();
      q.beginPath(); q.ellipse(cx, cy, w * 0.3, h * 0.28, 0, 0, TAU); q.stroke(); eye(cx + w * 0.17);
    } else if (k === 'tang') {
      tail('#ffd21f', 1); body(w * 0.32, h * 0.3, '#2a62ff');
      q.strokeStyle = '#0a1a50'; q.lineWidth = 5; q.beginPath(); q.moveTo(cx - w * 0.2, cy - h * 0.15); q.quadraticCurveTo(cx, cy - h * 0.3, cx + w * 0.12, cy - h * 0.1); q.stroke(); q.strokeStyle = OL; q.lineWidth = 3; eye(cx + w * 0.18);
    } else if (k === 'yellow') {
      tail('#ffe23a', 1); q.fillStyle = '#ffe23a'; q.beginPath(); q.moveTo(cx - w * 0.28, cy); q.quadraticCurveTo(cx - w * 0.05, cy - h * 0.48, cx + w * 0.3, cy); q.quadraticCurveTo(cx - w * 0.05, cy + h * 0.48, cx - w * 0.28, cy); q.fill(); q.stroke(); eye(cx + w * 0.14);
    } else if (k === 'angel') {
      q.fillStyle = '#f2f2f2'; q.beginPath(); q.moveTo(cx - w * 0.05, cy - h * 0.48); q.lineTo(cx + w * 0.26, cy); q.lineTo(cx - w * 0.05, cy + h * 0.48); q.lineTo(cx - w * 0.3, cy); q.closePath(); q.fill(); q.stroke();
      q.fillStyle = '#222'; [-0.15, 0.02].forEach((o) => q.fillRect(cx + w * o, cy - h * 0.38, 7, h * 0.76)); eye(cx + w * 0.14);
    } else if (k === 'tetra') {
      tail('#9fb7c9', 0.8); body(w * 0.34, h * 0.18, '#c9dbe6');
      q.fillStyle = '#21e4ff'; q.fillRect(cx - w * 0.25, cy - h * 0.08, w * 0.5, h * 0.07); q.fillStyle = '#ff2a4a'; q.fillRect(cx - w * 0.25, cy, w * 0.3, h * 0.1); eye(cx + w * 0.2);
    } else if (k === 'puffer') {
      tail('#e8c34a', 0.7); body(w * 0.3, h * 0.36, '#ffd966');
      q.fillStyle = '#8a6a1a'; for (let i = 0; i < 9; i++) { q.beginPath(); q.arc(cx - w * 0.18 + (i % 3) * w * 0.12, cy - h * 0.2 + ((i / 3) | 0) * h * 0.14, 3, 0, TAU); q.fill(); }
      eye(cx + w * 0.16); q.beginPath(); q.arc(cx + w * 0.27, cy + h * 0.06, 4, 0, TAU); q.stroke();
    } else if (k === 'gold') {
      tail('#ff9a2a', 1.3); body(w * 0.28, h * 0.27, '#ff8f1f'); q.fillStyle = 'rgba(255,255,255,0.4)'; q.beginPath(); q.ellipse(cx, cy - h * 0.1, w * 0.18, h * 0.08, 0, 0, TAU); q.fill(); eye(cx + w * 0.16);
    } else { // betta
      q.fillStyle = '#a23cff'; q.beginPath(); q.moveTo(cx - w * 0.1, cy); q.bezierCurveTo(cx - w * 0.5, cy - h * 0.6, cx - w * 0.55, cy + h * 0.6, cx - w * 0.1, cy); q.fill(); q.stroke();
      body(w * 0.24, h * 0.18, '#6a1fd1'); eye(cx + w * 0.14);
    }
  }
  const FISH = ['clown', 'tang', 'yellow', 'angel', 'tetra', 'puffer', 'gold', 'betta'];

  function kelpArt(q, w, h) {
    q.fillStyle = '#2f9e4a'; q.strokeStyle = '#185c2a'; q.lineWidth = 3;
    q.beginPath(); q.moveTo(w / 2 - 5, h);
    for (let y = h; y > 10; y -= 14) q.lineTo(w / 2 - 6 + Math.sin(y * 0.06) * 10, y);
    q.lineTo(w / 2 + 2, 6);
    for (let y = 10; y < h; y += 14) q.lineTo(w / 2 + 6 + Math.sin(y * 0.06) * 10, y);
    q.closePath(); q.fill(); q.stroke();
    q.fillStyle = '#45c46a'; for (let y = 30; y < h; y += 34) { q.beginPath(); q.ellipse(w / 2 + (y % 68 ? 14 : -14) + Math.sin(y * 0.06) * 10, y, 12, 6, y % 68 ? 0.5 : -0.5, 0, TAU); q.fill(); }
  }
  function bubbleArt(q, w) { q.strokeStyle = 'rgba(220,250,255,0.95)'; q.lineWidth = 3; q.fillStyle = 'rgba(200,240,255,0.35)'; q.beginPath(); q.arc(w / 2, w / 2, w / 2 - 3, 0, TAU); q.fill(); q.stroke(); q.fillStyle = '#fff'; q.beginPath(); q.arc(w * 0.36, w * 0.34, w * 0.1, 0, TAU); q.fill(); }
  function flakeArt(q, w) { q.fillStyle = '#ff8a3d'; q.beginPath(); q.moveTo(4, 8); q.lineTo(w - 6, 3); q.lineTo(w - 3, w - 8); q.lineTo(8, w - 4); q.closePath(); q.fill(); }
  // DMT "entities" (people often describe jester-like, self-transforming geometric beings): drawn as playful patterned figures
  function elfArt(q, w, h, hue) {
    const cx = w / 2;
    q.lineWidth = 3; q.strokeStyle = 'rgba(255,255,255,0.9)';
    const col = (o, l) => 'hsl(' + ((hue + o) % 360) + ',100%,' + (l || 60) + '%)';
    q.fillStyle = col(0); q.beginPath(); q.moveTo(cx, h * 0.3); q.lineTo(cx + w * 0.32, h * 0.95); q.lineTo(cx - w * 0.32, h * 0.95); q.closePath(); q.fill(); q.stroke();
    for (let i = 0; i < 5; i++) { q.fillStyle = col(60 + i * 40); q.beginPath(); q.arc(cx, h * 0.42 + i * h * 0.1, 6 + i * 2, 0, TAU); q.fill(); }
    q.fillStyle = col(180, 75); q.beginPath(); q.arc(cx, h * 0.24, w * 0.16, 0, TAU); q.fill(); q.stroke();
    [-1, 0, 1].forEach((s, i) => { q.fillStyle = col(90 + i * 90); q.beginPath(); q.moveTo(cx + s * w * 0.06, h * 0.12); q.quadraticCurveTo(cx + s * w * 0.4, h * 0.02, cx + s * w * 0.42 + (s ? 0 : 0), s ? h * 0.12 : -h * 0.02); q.lineTo(cx + s * w * 0.02, h * 0.16); q.fill(); q.stroke(); });
    q.fillStyle = '#111'; [-1, 1].forEach((s) => { q.beginPath(); q.arc(cx + s * w * 0.06, h * 0.23, 4, 0, TAU); q.fill(); });
    q.strokeStyle = '#111'; q.lineWidth = 2; q.beginPath(); q.arc(cx, h * 0.26, w * 0.07, 0.2, Math.PI - 0.2); q.stroke();
  }
  function shadowArt(q, w, h) {
    const g = q.createLinearGradient(0, 0, 0, h); g.addColorStop(0, 'rgba(5,5,8,0.95)'); g.addColorStop(1, 'rgba(5,5,8,0.6)');
    q.fillStyle = g; q.beginPath(); q.arc(w / 2, h * 0.12, w * 0.16, 0, TAU); q.fill();
    q.beginPath(); q.moveTo(w * 0.3, h * 0.22); q.lineTo(w * 0.7, h * 0.22); q.lineTo(w * 0.8, h * 0.62); q.lineTo(w * 0.68, h); q.lineTo(w * 0.32, h); q.lineTo(w * 0.2, h * 0.62); q.closePath(); q.fill();
  }
  function fairyArt(q, w) {
    const c = w / 2, g = q.createRadialGradient(c, c, 2, c, c, c); g.addColorStop(0, 'rgba(230,255,200,1)'); g.addColorStop(0.35, 'rgba(120,255,90,0.75)'); g.addColorStop(1, 'rgba(60,255,40,0)');
    q.fillStyle = g; q.fillRect(0, 0, w, w);
    q.fillStyle = 'rgba(190,255,170,0.85)'; q.beginPath(); q.ellipse(c - 14, c - 8, 16, 8, -0.6, 0, TAU); q.ellipse(c + 14, c - 8, 16, 8, 0.6, 0, TAU); q.fill();
    q.fillStyle = '#f4ffe8'; q.beginPath(); q.arc(c, c - 10, 5, 0, TAU); q.fill(); q.fillRect(c - 2, c - 6, 4, 16);
  }

  // ---------------------------------------------------------------- state
  let GX = null, B = null, tex = {}, ready = false;
  const fish = [], kelp = [], bubbles = [], flakes = [];
  const elves = [];
  let escape = 0, tapT = 0, puffT = 0, shadow = null, shadowCool = 3, fairyA = 0, elfA = 0, said = {};

  function init(gx, box) {
    GX = gx; B = box;
    const C = (w, h, f) => GX.texture(GX.canvas(w, h, f), { mips: true });
    FISH.forEach((k) => { tex[k] = C(128, 64, (q, w, h) => fishArt(q, w, h, k)); });
    tex.kelp = C(64, 256, kelpArt); tex.bubble = C(32, 32, bubbleArt); tex.flake = C(16, 16, flakeArt);
    tex.elf = [0, 120, 240].map((h) => C(128, 192, (q, w, hh) => elfArt(q, w, hh, h)));
    tex.shadow = C(64, 160, shadowArt); tex.fairy = C(64, 64, fairyArt);
    const kinds = ['clown', 'clown', 'tang', 'yellow', 'angel', 'tetra', 'tetra', 'tetra', 'puffer', 'gold', 'betta', 'tang'];
    kinds.forEach((k, i) => {
      const sz = k === 'tetra' ? 0.1 : k === 'angel' ? 0.17 : k === 'puffer' ? 0.15 : 0.15;
      fish.push({ k: k, x: rand(B.x0 + 0.1, B.x1 - 0.1), y: rand(B.y0 + 0.2, B.y1 - 0.12), z: rand(B.z0 + 0.2, B.z1 - 0.2), vx: 0, vy: 0, vz: 0,
        tx: 0, ty: 0, tz: 0, retarget: 0, sz: sz, sp: k === 'tetra' ? 0.32 : 0.2 + Math.random() * 0.1, ph: Math.random() * TAU,
        orbit: { r: rand(1.1, 2.8), y: rand(0.8, 2.5), w: rand(0.25, 0.6) * (i % 2 ? 1 : -1), a: Math.random() * TAU } });
    });
    for (let i = 0; i < 11; i++) kelp.push({ x: i % 2 ? B.x0 + 0.14 : B.x1 - 0.14, z: B.z0 + 0.25 + i * ((B.z1 - B.z0 - 0.5) / 10), h: rand(0.45, 0.75), ph: Math.random() * TAU });
    for (let i = 0; i < 6; i++) elves.push({ a: i / 6 * TAU, k: i % 3, ph: Math.random() * TAU });
    ready = true;
  }

  function feed() {
    for (let i = 0; i < 14; i++) flakes.push({ x: rand(B.x0 + 0.1, B.x1 - 0.1), y: B.y1 - 0.04, z: rand(-0.8, 0.8) + (Math.random() < 0.5 ? -1 : 1) * rand(0, 1.2), vy: -rand(0.03, 0.07), life: 25 });
    return escape > 0.5 ? 'You sprinkle flakes into the tank. The fish are all out here with you, so... nobody eats.' : 'You sprinkle in some flakes. Feeding frenzy!';
  }
  function tap() {
    tapT = 2.5; puffT = 5;
    return ['The fish scatter. The pufferfish puffs up and stares at you.', 'Tap tap. The pufferfish is now a ball and it is judging you.', 'Everyone darts behind the castle. Rude.'][(Math.random() * 3) | 0];
  }

  function update(dt, E) {
    if (!ready) return [];
    const ch = E.ch || {}, g = (k) => ch[k] || 0, t = E.t;
    const msgs = [];
    // how far "out of the tank" the fish are: strong psychedelics only (and they swim back as it wears off)
    const psy = g('warp') + g('geoL') + g('geoO') + g('kal') * 1.5;
    const want = psy > 1.15 ? 1 : 0;
    escape += clamp(want - escape, -dt * 0.25, dt * 0.35);
    if (escape > 0.6 && !said.esc) { said.esc = 1; msgs.push(['The fish have left the aquarium and are swimming through the garage. You decide this is fine.', '#7fe3ff']); }
    if (escape < 0.05 && said.esc) said.esc = 0;
    tapT = Math.max(0, tapT - dt); puffT = Math.max(0, puffT - dt);
    // food flakes sink
    flakes.forEach((f) => { f.y = Math.max(B.y0 + 0.08, f.y + f.vy * dt); f.life -= dt; });
    for (let i = flakes.length - 1; i >= 0; i--) if (flakes[i].life <= 0 || flakes[i].eaten) flakes.splice(i, 1);
    // fish: wander inside the glass, chase flakes, flee a tap
    fish.forEach((f) => {
      f.retarget -= dt;
      let food = null, best = 9;
      if (flakes.length && escape < 0.3) flakes.forEach((fl) => { const d = Math.hypot(fl.x - f.x, fl.y - f.y, fl.z - f.z); if (d < best) { best = d; food = fl; } });
      if (food) { f.tx = food.x; f.ty = food.y; f.tz = food.z; if (best < 0.05) food.eaten = true; }
      else if (tapT > 0) { f.tx = B.x1 - 0.1; f.ty = B.y0 + 0.15; f.tz = f.z + Math.sign(f.z || 1) * 0.3; }
      else if (f.retarget <= 0) { f.retarget = rand(2, 6); f.tx = rand(B.x0 + 0.1, B.x1 - 0.1); f.ty = rand(B.y0 + 0.15, B.y1 - 0.1); f.tz = rand(B.z0 + 0.15, B.z1 - 0.15); }
      const sp = f.sp * (food ? 2.2 : tapT > 0 ? 3 : 1);
      const dx = f.tx - f.x, dy = f.ty - f.y, dz = f.tz - f.z, d = Math.hypot(dx, dy, dz) || 1;
      const k = 1 - Math.exp(-dt * 2.5);
      f.vx += (dx / d * sp - f.vx) * k; f.vy += (dy / d * sp * 0.4 - f.vy) * k; f.vz += (dz / d * sp - f.vz) * k;
      f.x = clamp(f.x + f.vx * dt, B.x0 + 0.06, B.x1 - 0.06); f.y = clamp(f.y + f.vy * dt, B.y0 + 0.12, B.y1 - 0.06); f.z = clamp(f.z + f.vz * dt, B.z0 + 0.08, B.z1 - 0.08);
      f.orbit.a += f.orbit.w * dt;
    });
    // bubbles from the air stone
    if (Math.random() < dt * 9) bubbles.push({ x: 6.28 + rand(-0.02, 0.02), y: B.y0 + 0.1, z: 2.0 + rand(-0.02, 0.02), s: rand(0.012, 0.03), ph: Math.random() * TAU });
    bubbles.forEach((b) => { b.y += dt * (0.25 + b.s * 4); b.x += Math.sin(t * 6 + b.ph) * dt * 0.03; });
    for (let i = bubbles.length - 1; i >= 0; i--) if (bubbles[i].y > B.y1 - 0.03) bubbles.splice(i, 1);

    // DMT / breakthrough entities circle you
    const elfT = clamp((g('kal') - 0.55) * 2.2 + g('breakthrough') * 2, 0, 1);
    elfA += (elfT - elfA) * Math.min(1, dt * 1.5);
    if (elfA > 0.5 && !said.elf) { said.elf = 1; msgs.push(['Little self-transforming beings are dancing around you. They seem thrilled you made it.', '#e0b3ff']); }
    if (elfA < 0.05) said.elf = 0;
    elves.forEach((e) => { e.a += dt * 0.6; });
    // the shadow figure: only ever at the edge of your vision, gone the moment you look at it
    const shT = g('shadow');
    if (shT > 0.4) {
      if (!shadow) { shadowCool -= dt; if (shadowCool <= 0) { const side = Math.random() < 0.5 ? -1 : 1, a = Math.atan2(E.fwd[0], -E.fwd[2]) + side * rand(1.2, 1.55), r = rand(2.6, 4); shadow = { x: E.eye[0] + Math.sin(a) * r, z: E.eye[2] - Math.cos(a) * r, a: 0, gone: false }; } }
      else {
        const dx = shadow.x - E.eye[0], dz = shadow.z - E.eye[2], d = Math.hypot(dx, dz) || 1;
        const look = (dx * E.fwd[0] + dz * E.fwd[2]) / d / (Math.hypot(E.fwd[0], E.fwd[2]) || 1);
        if (look > 0.82 && !shadow.gone) { shadow.gone = true; if (!said.sh) { said.sh = 1; msgs.push(['...nobody there. There was definitely somebody there.', '#ff8a8a']); } }
        shadow.a = clamp(shadow.a + (shadow.gone ? -dt * 4 : dt * 0.8), 0, 0.85);
        if (shadow.gone && shadow.a <= 0) { shadow = null; shadowCool = rand(4, 9); }
      }
    } else if (shadow) { shadow.a -= dt; if (shadow.a <= 0) shadow = null; }
    // the absinthe "green fairy"
    fairyA += (clamp(g('fairy'), 0, 1) - fairyA) * Math.min(1, dt * 2);
    return msgs;
  }

  // sprites for main.js: {tex, x, y (centre), z, w, h, flip, tint, emis}
  function sprites(E) {
    const out = []; if (!ready) return out;
    const right = [Math.cos(E.yaw), Math.sin(E.yaw)], t = E.t;
    kelp.forEach((k) => out.push({ tex: tex.kelp, x: k.x + Math.sin(t * 0.8 + k.ph) * 0.02, y: B.y0 + 0.07 + k.h / 2, z: k.z, w: k.h * 0.25, h: k.h, tint: [0.8, 1, 0.9, 1] }));
    bubbles.forEach((b) => out.push({ tex: tex.bubble, x: b.x, y: b.y, z: b.z, w: b.s, h: b.s, emis: true }));
    flakes.forEach((f) => out.push({ tex: tex.flake, x: f.x, y: f.y, z: f.z, w: 0.025, h: 0.025, emis: true }));
    const e = escape * escape * (3 - 2 * escape);
    fish.forEach((f) => {
      const ox = E.eye[0] + Math.cos(f.orbit.a) * f.orbit.r, oz = E.eye[2] + Math.sin(f.orbit.a) * f.orbit.r, oy = f.orbit.y + Math.sin(t * 0.9 + f.ph) * 0.15;
      const x = f.x + (ox - f.x) * e, y = f.y + (oy - f.y) * e, z = f.z + (oz - f.z) * e;
      const vx = f.vx * (1 - e) + (-Math.sin(f.orbit.a) * f.orbit.w) * e, vz = f.vz * (1 - e) + (Math.cos(f.orbit.a) * f.orbit.w) * e;
      const puff = f.k === 'puffer' && puffT > 0 ? 1 + 0.7 * Math.min(1, puffT) : 1;
      const s = f.sz * (1 + e * 2.2) * puff, wig = 1 + Math.sin(t * 9 + f.ph) * 0.04;
      out.push({ tex: tex[f.k], x: x, y: y, z: z, w: s * 2 * wig, h: s * (f.k === 'angel' ? 1.3 : 1) * (puff > 1 ? 1.5 : 1), flip: (vx * right[0] + vz * right[1]) < 0, emis: e > 0.3, tint: e > 0.3 ? [1.1, 1.1, 1.1, 1] : [0.85, 0.95, 1.05, 1] });
    });
    if (elfA > 0.02) elves.forEach((el, i) => {
      const r = 1.7 + Math.sin(t * 1.3 + el.ph) * 0.3, a = el.a + i * 0.0;
      out.push({ tex: tex.elf[el.k], x: E.eye[0] + Math.cos(a) * r, y: 1.2 + Math.sin(t * 2.2 + el.ph) * 0.25, z: E.eye[2] + Math.sin(a) * r, w: 0.55 * elfA, h: 0.82 * elfA, emis: true, tint: [1, 1, 1, 1] });
    });
    if (shadow && shadow.a > 0.3) out.push({ tex: tex.shadow, x: shadow.x, y: 0.95, z: shadow.z, w: 0.75, h: 1.9, tint: [0.03, 0.03, 0.04, 1] });
    if (fairyA > 0.03) {
      const a = t * 0.9, fx = E.eye[0] + E.fwd[0] * 1.3 + Math.cos(a) * 0.6, fz = E.eye[2] + E.fwd[2] * 1.3 + Math.sin(a * 2) * 0.4;
      out.push({ tex: tex.fairy, x: fx, y: E.eye[1] + Math.sin(t * 2.6) * 0.18, z: fz, w: 0.32 * fairyA, h: 0.32 * fairyA, emis: true });
    }
    return out;
  }

  window.GarageCritters = { init: init, update: update, sprites: sprites, feed: feed, tap: tap, escape: () => escape, fish: fish, flakes: flakes };
})();
