// HIGH OFFICE — THE GARAGE: js/garage/main.js
// First-person loop: movement + collision, interaction, the trip model, rendering (scene → post FX → screen),
// HUD, trip journal, menus, blackouts and memory gaps. Test hooks live on window.Garage.
(function () {
  'use strict';
  const GX = window.GX, GW = window.GarageWorld, GT = window.GarageTrips, GA = window.GarageAudio, GC = window.GarageCritters;
  const glc = document.getElementById('gl'), hud = document.getElementById('hud'), hq = hud.getContext('2d');
  const menu = document.getElementById('menu');
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const FD = '"Bungee", Impact, sans-serif', FB = '"Rubik", Arial, sans-serif';
  const gl = GX.init(glc);
  if (!gl) { document.getElementById('err').style.display = 'grid'; menu.classList.add('hidden'); return; }

  const world = GW.build(GX);
  GC.init(GX, world.aqua.box);
  const post = GX.compile(GX.QUAD_VS, GT.POST_FS);
  const trips = new GT.Trips();
  const ITEMS = (window.Stash && window.Stash.ITEMS) || {};

  // ---------------------------------------------------------------- settings
  const SKEY = 'highoffice.garage.v1';
  let set = { vis: 1, safe: false, sens: 1 };
  try { Object.assign(set, JSON.parse(localStorage.getItem(SKEY) || '{}')); } catch (e) { /* */ }
  const save = () => { try { localStorage.setItem(SKEY, JSON.stringify(set)); } catch (e) { /* */ } };

  // ---------------------------------------------------------------- state
  const P = { x: 0, z: 4.4, yaw: 0, pitch: -0.08, tYaw: 0, tPitch: -0.08, seat: null, eye: 1.65, bob: 0, vx: 0, vz: 0 };
  const S = { t: 0, wt: 0, locked: false, started: false, keys: {}, target: null, held: null, toasts: [], cool: 0, tv: 0, journal: false,
              black: null, gap: 0, puffs: [], said: {}, last: performance.now(), thought: null, thinkT: 6, freeze: 0, frameN: 0 };
  let RT = null, A = null, B = null, W = 0, H = 0, scale = 1;

  function resize() {
    const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    W = Math.max(320, Math.floor(innerWidth * dpr)); H = Math.max(180, Math.floor(innerHeight * dpr)); scale = dpr;
    glc.width = W; glc.height = H; hud.width = W; hud.height = H;
    [RT, A, B].forEach(GX.freeTarget);
    RT = GX.target(W, H, true); A = GX.target(W, H, false); B = GX.target(W, H, false);
  }
  resize(); addEventListener('resize', resize);

  function toast(msg, col, dur) { S.toasts.push({ msg: msg, col: col || '#ffffff', t: 0, dur: dur || 4 }); if (S.toasts.length > 4) S.toasts.shift(); }
  function sayOnce(k, msg, col) { if (!S.said[k]) { S.said[k] = 1; toast(msg, col, 5); } }

  // ---------------------------------------------------------------- input
  addEventListener('keydown', (e) => {
    if (e.code === 'Tab') { e.preventDefault(); S.journal = true; }
    S.keys[e.code] = true;
    if (!S.locked) return;
    if (e.code === 'Escape' && S.free) { setLocked(false); return; }
    if (e.code === 'KeyE') use();
    if (e.code === 'KeyR') { trips.sober(); S.said = {}; toast('Sobered up. Fresh start.', '#9fe3ff'); }
    if (e.code === 'KeyV') { set.vis = set.vis > 0.9 ? 0.6 : set.vis > 0.5 ? 0.3 : 1; save(); syncMenu(); toast('Visual intensity ' + Math.round(set.vis * 100) + '%'); }
    if (e.code === 'KeyM') { GA.setMute(!GA.muted()); toast(GA.muted() ? 'Sound off' : 'Sound on'); }
  });
  addEventListener('keyup', (e) => { S.keys[e.code] = false; if (e.code === 'Tab') S.journal = false; });
  addEventListener('blur', () => { S.keys = {}; S.journal = false; });
  addEventListener('mousemove', (e) => {
    if (!S.locked) return;
    if (S.free) { if (!(e.buttons & 1)) return; S.dragD += Math.abs(e.movementX) + Math.abs(e.movementY); } // no pointer lock: drag to look
    const k = 0.0022 * set.sens * (S.free ? 1.6 : 1);
    P.tYaw += e.movementX * k; P.tPitch = clamp(P.tPitch - e.movementY * k, -1.45, 1.45);
  });
  glc.addEventListener('mousedown', () => { if (S.free && S.locked) S.dragD = 0; else if (S.locked) use(); else lock(); });
  glc.addEventListener('mouseup', () => { if (S.free && S.locked && S.dragD < 6) use(); });
  // Embedded frames can refuse pointer lock: fall back to drag-to-look instead of staying stuck on the menu.
  function goFree() { if (S.locked) return; S.free = true; setLocked(true); }
  function lock() {
    GA.start();
    if (S.free) { setLocked(true); return; }
    let p = null;
    try { p = glc.requestPointerLock(); } catch (e) { goFree(); return; }
    if (p && p.catch) p.catch(goFree);
  }
  document.addEventListener('pointerlockerror', goFree);
  document.addEventListener('pointerlockchange', () => { if (!S.free) setLocked(document.pointerLockElement === glc); });
  function setLocked(v) {
    S.locked = v;
    menu.classList.toggle('hidden', S.locked);
    if (S.locked && !S.started) { S.started = true; toast('Welcome to the garage. The stash is on the coffee table, the aquarium bar and the shelf.', '#b8ffcc', 6); }
    document.getElementById('menuSub').textContent = S.started ? 'PAUSED • THE GARAGE' : 'HIGH OFFICE • CHILL MODE • NO FIGHTING, JUST VIBES';
    document.getElementById('bGo').textContent = S.started ? 'BACK TO CHILLING' : 'ENTER THE GARAGE';
    if (S.locked && S.free && !S.said.free) { S.said.free = 1; toast('Drag the mouse to look around, click to use. Esc for the menu.', '#9fe3ff', 6); }
  }
  function syncMenu() {
    document.getElementById('bVis').textContent = 'Visuals: ' + Math.round(set.vis * 100) + '%';
    document.getElementById('bSafe').textContent = 'Reduced flashing: ' + (set.safe ? 'on' : 'off');
    document.getElementById('bSens').textContent = 'Mouse: ' + (set.sens < 0.8 ? 'slow' : set.sens > 1.2 ? 'fast' : 'normal');
  }
  syncMenu();
  document.getElementById('bGo').onclick = lock;
  document.getElementById('bVis').onclick = () => { set.vis = set.vis > 0.9 ? 0.6 : set.vis > 0.5 ? 0.3 : 1; save(); syncMenu(); };
  document.getElementById('bSafe').onclick = () => { set.safe = !set.safe; save(); syncMenu(); };
  document.getElementById('bSens').onclick = () => { set.sens = set.sens < 0.8 ? 1 : set.sens < 1.2 ? 1.5 : 0.6; save(); syncMenu(); };
  document.getElementById('bSober').onclick = () => { trips.sober(); S.said = {}; toast('Sobered up. Fresh start.', '#9fe3ff'); };
  document.getElementById('bBack').onclick = () => { location.href = 'index.html'; };

  // ---------------------------------------------------------------- interaction
  function forward() { const cp = Math.cos(P.pitch); return [Math.sin(P.yaw) * cp, Math.sin(P.pitch), -Math.cos(P.yaw) * cp]; }
  function eyePos() { return [P.x, P.eye, P.z]; }
  function pick() {
    const e = eyePos(), f = forward(); let best = null, bt = 2.7;
    world.interact.forEach((it) => {
      if (P.seat && it.kind === 'seat') return; // already sitting: reach past the cushions
      const vx = it.x - e[0], vy = it.y - e[1], vz = it.z - e[2], tp = vx * f[0] + vy * f[1] + vz * f[2];
      if (tp < 0.15 || tp > bt) return;
      const px = vx - f[0] * tp, py = vy - f[1] * tp, pz = vz - f[2] * tp;
      if (Math.hypot(px, py, pz) < it.r) { best = it; bt = tp; }
    });
    return best;
  }
  function sit(seat) {
    P.seat = seat; P.x = seat.x; P.z = seat.z; P.tYaw = P.yaw = seat.yaw; P.tPitch = -0.12;
    toast(seat.low ? 'You sink into the beanbag. You live here now.' : 'You sink into the couch.', '#ffd9a0');
  }
  function stand() { if (!P.seat) return; const s = P.seat; P.seat = null; P.x = s.x + Math.sin(s.yaw) * 0.75; P.z = s.z - Math.cos(s.yaw) * 0.75; }
  const SMOKED = { smoke: 1, bong: 1, vape: 1 };
  function use() {
    if (S.cool > 0 || S.black) return;
    const it = S.target;
    if (!it) { if (P.seat) stand(); return; }
    S.cool = 0.6;
    if (it.kind === 'drug') {
      const D = trips.use(it.id); if (!D) return;
      GA.play(D.sfx); S.held = { kind: 'drug', id: it.id, t: 0, smoke: !!SMOKED[D.sfx] };
      const nm = (ITEMS[it.id] && ITEMS[it.id].name) || it.id;
      toast(D.verb + ': ' + nm + '  •  ' + D.real, (ITEMS[it.id] && ITEMS[it.id].color) || '#fff', 5);
      if (D.d >= 20) setTimeout(() => toast('Nothing yet... it takes a while to kick in.', '#9aa3ad'), 2600);
      const n = trips.doses.filter((d) => d.id === it.id).length;
      if (n === 3) toast('That\'s three. Stacking doses stacks the effects AND the risks.', '#ffb347', 5);
    } else if (it.kind === 'snack' || it.kind === 'drink') {
      const C = trips.consume(it.id); if (!C) return;
      GA.play(C.sfx); S.held = { kind: 'snack', id: it.id, t: 0 };
      const munch = trips.body.munch;
      toast(C.verb + ': ' + C.name + (it.kind === 'snack' ? (munch < 0.15 ? '  •  that hit the spot' : '') : (C.dose === 'alcohol' ? '  •  alcohol stacks with downers' : C.dose === 'caffeine' ? '  •  caffeine kicks in soon' : '')), '#ffe6a0');
      if (it.id === 'absinthe') setTimeout(() => toast('(The "green fairy" is a 19th-century myth. Absinthe is just very strong alcohol: that one counts double.)', '#9be15d', 6), 9000);
    } else if (it.kind === 'tank') { GA.play(it.act === 'tap' ? 'tap' : 'flakes'); toast(it.act === 'tap' ? GC.tap() : GC.feed(), '#7fe3ff', 4); }
    else if (it.kind === 'seat') sit(it.seat);
    else if (it.kind === 'tv') { S.tv = (S.tv + 1) % GW.TV_CH.length; GA.play('tv'); toast('TV: ' + GW.TV_CH[S.tv]); }
    else if (it.kind === 'juke') { const st = GA.nextStation(); toast('Jukebox: ' + st, '#ff9fe6'); }
    else if (it.kind === 'arcade') { location.href = 'index.html'; }
    else if (it.kind === 'car') { GA.play('door'); toast('It\'s a car under a cover. You\'re in no state to drive anyway.', '#9fe3ff'); }
    else if (it.kind === 'door') { GA.play('door'); toast('Nobody drives tonight. Stay in.', '#9fe3ff'); }
    else if (it.kind === 'pool') { GA.play('pool'); toast(['You sink the 8-ball first. Classic.', 'Clean break. Nothing goes in.', 'You chalk the cue for a full minute.', 'Bank shot! (You were aiming for a different ball.)'][(Math.random() * 4) | 0], '#b8ffcc'); }
  }

  // ---------------------------------------------------------------- movement + collision
  function collide() {
    const r = 0.28, bd = world.bounds;
    P.x = clamp(P.x, bd.x0, bd.x1); P.z = clamp(P.z, bd.z0, bd.z1);
    world.colliders.forEach((c) => {
      const qx = clamp(P.x, c.x0, c.x1), qz = clamp(P.z, c.z0, c.z1), dx = P.x - qx, dz = P.z - qz, d = Math.hypot(dx, dz);
      if (d < r) {
        if (d > 1e-4) { P.x = qx + dx / d * r; P.z = qz + dz / d * r; }
        else { // inside: push out the shortest way
          const o = [[c.x0 - r - P.x, 0], [c.x1 + r - P.x, 0], [0, c.z0 - r - P.z], [0, c.z1 + r - P.z]].sort((a, b) => Math.abs(a[0] + a[1]) - Math.abs(b[0] + b[1]))[0];
          P.x += o[0]; P.z += o[1];
        }
      }
    });
  }

  // ---------------------------------------------------------------- update
  function update(dt) {
    S.t += dt; S.cool = Math.max(0, S.cool - dt);
    trips.seated = !!P.seat;
    const ch = trips.update(dt), g = (k) => ch[k] || 0;
    S.wt += dt * Math.max(0.5, 1 - g('slow') * 0.45);
    // look (lag = ketamine, benzos, nitrous... the camera trails your hand)
    const lag = g('lag'), f = 1 - Math.exp(-dt * 28 / (1 + 9 * lag));
    // spice: every so often you lock up, staring at nothing, and can't move or look away
    S.freeze = Math.max(0, S.freeze - dt);
    if (g('freeze') > 0.3 && S.freeze <= 0 && !S.black && Math.random() < dt * 0.07 * g('freeze')) { S.freeze = 2.5 + Math.random() * 1.5; toast('You\'ve been staring at the same spot. For how long?', '#9be15d', 4); }
    if (S.freeze > 0) { P.tYaw = P.yaw; P.tPitch = P.pitch; }
    P.yaw += (P.tYaw - P.yaw) * f; P.pitch += (P.tPitch - P.pitch) * f;
    // move
    const K = S.keys, speedMul = clamp(1 + g('speed') - g('body') * 0.3, 0.3, 1.7);
    let mx = (K.KeyD || K.ArrowRight ? 1 : 0) - (K.KeyA || K.ArrowLeft ? 1 : 0), mz = (K.KeyW || K.ArrowUp ? 1 : 0) - (K.KeyS || K.ArrowDown ? 1 : 0);
    if (S.locked && !S.black && (mx || mz) && P.seat) stand();
    if (!S.locked || S.black || P.seat || S.freeze > 0) { mx = 0; mz = 0; }
    const sp = (K.ShiftLeft || K.ShiftRight ? 4.0 : 2.5) * speedMul;
    const sx = Math.cos(P.yaw), sz = Math.sin(P.yaw), fx = Math.sin(P.yaw), fz = -Math.cos(P.yaw);
    let tx = (fx * mz + sx * mx), tz = (fz * mz + sz * mx); const tl = Math.hypot(tx, tz) || 1; tx = tx / tl * sp * (mx || mz ? 1 : 0); tz = tz / tl * sp * (mx || mz ? 1 : 0);
    const acc = 1 - Math.exp(-dt * 10 / (1 + 2 * lag + g('body')));
    P.vx += (tx - P.vx) * acc; P.vz += (tz - P.vz) * acc;
    if (!P.seat) { P.x += P.vx * dt; P.z += P.vz * dt; collide(); }
    const moving = Math.hypot(P.vx, P.vz);
    P.bob += dt * moving * 2.4;
    const eyeT = P.seat ? (P.seat.low ? 0.78 : 1.12) : 1.65 - g('body') * 0.08 - clamp(g('nod'), 0, 1) * 0.06;
    P.eye += (eyeT - P.eye) * Math.min(1, dt * 5);
    // interaction target
    S.target = S.locked && !S.black ? pick() : null;
    if (S.held) { S.held.t += dt; if (S.held.smoke && S.held.t > 2.3 && !S.held.puffed) { S.held.puffed = 1; for (let i = 0; i < 26; i++) S.puffs.push({ x: 0.5 + (Math.random() - 0.5) * 0.2, y: 0.95, vx: (Math.random() - 0.5) * 0.12, vy: -0.12 - Math.random() * 0.15, r: 0.04 + Math.random() * 0.06, t: 0, life: 2.5 + Math.random() * 1.5 }); } if (S.held.t > 2.6) S.held = null; }
    S.puffs.forEach((p) => { p.t += dt; p.x += p.vx * dt; p.y += p.vy * dt; p.r += dt * 0.08; p.vy *= 0.99; });
    S.puffs = S.puffs.filter((p) => p.t < p.life);
    S.toasts.forEach((q) => { q.t += dt; }); S.toasts = S.toasts.filter((q) => q.t < q.dur);
    // events from the model
    if (!S.black) trips.events.forEach((ev) => {
      if (ev.type === 'warn') toast(ev.msg, '#ffb347', 6);
      else if (ev.type === 'blackout') { S.black = { T: 0, why: ev.why }; GA.play('blackout'); }
    });
    if (S.black) {
      S.black.T += dt;
      if (S.black.T > 6 && !S.black.woke) { S.black.woke = 1; trips.sober(); S.said = {}; P.seat = null; sit(world.interact.find((i) => i.kind === 'seat').seat); GA.play('wake'); }
      if (S.black.T > 7.5) { toast('You came to on the couch with no idea how you got there. Drink some water.', '#9fe3ff', 6); S.black = null; }
    }
    // heavy drinking: chunks of the night just vanish before the full blackout
    S.gap = Math.max(0, S.gap - dt);
    const drunk = g('alcohol');
    if (drunk > 2.6 && !S.black && S.gap <= 0 && Math.random() < dt * 0.05 * (drunk - 2.4)) { S.gap = 1.4; trips.skip(20); P.tYaw += (Math.random() - 0.5) * 1.5; toast('...wait. How long have you been standing here?', '#e0b33a', 4); }
    if (g('khole') > 0.2) sayOnce('khole', 'You are somewhere very far from your body.', '#8fd3ff');
    if (g('breakthrough') > 0.15) sayOnce('bt', 'You broke through.', '#ffc2f2');
    if (g('fold') > 0.5) sayOnce('fold', 'The room is turning like the pages of a book.', '#3fd99a');
    if (g('shadow') > 0.45) sayOnce('shadow', 'Was someone just standing by the wall?', '#ff8a8a');
    if (g('wah') > 0.5) sayOnce('wah', 'wah... wah... wah... wah...', '#c9d6e6');
    if (g('white') > 0.6) sayOnce('white', 'There is no garage. There is no you. There is only white.', '#ffffff');
    if (g('numb') > 0.5) sayOnce('numb', 'Your lips and tongue have gone pleasantly numb.', '#c9a86a');
    if (g('stutter') > 0.4) sayOnce('stutter', 'Everything is moving like a flipbook. Your walk has gone robotic.', '#ff4d6d');
    if (g('chroma') > 0.4) sayOnce('chroma', 'Everything has a rainbow outline now.', '#ff9de2');
    if (g('giggle') > 0.35 && Math.random() < dt * 0.06 * g('giggle')) GA.play('giggle');
    // inner monologue
    S.thinkT -= dt;
    if (S.thinkT <= 0 && !S.black) {
      S.thinkT = 9 + Math.random() * 7;
      const th = trips.thought();
      if (th && (!S.thought || S.thought.text !== th.text)) S.thought = { text: th.text, col: colorOf(th.id), t: 0 };
    }
    if (S.thought) { S.thought.t += dt; if (S.thought.t > 6) S.thought = null; }
    // fish, kelp and whatever else you're seeing
    const f3 = forward();
    GC.update(dt, { t: S.t, ch: ch, eye: eyePos(), fwd: f3, yaw: P.yaw }).forEach((m) => toast(m[0], m[1], 6));
    ch._hr = trips.body.hr;
    GA.fx(ch);
    return ch;
  }

  // ---------------------------------------------------------------- render
  const lp = new Float32Array(64), lc = new Float32Array(64);
  const LAVA = [[1, 0.35, 0.2], [1, 0.2, 0.6], [0.6, 0.3, 1], [0.2, 0.8, 1]];
  function render(ch) {
    const g = (k) => ch[k] || 0, t = S.t, wt = S.wt;
    gl.bindFramebuffer(gl.FRAMEBUFFER, RT.fb); gl.viewport(0, 0, W, H);
    gl.clearColor(0.02, 0.02, 0.03, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.enable(gl.DEPTH_TEST);
    const fov = (72 + clamp(g('fov'), 0, 1.5) * 14 + clamp(g('speed'), 0, 1) * 4) * Math.PI / 180;
    const rl = g('roll') + g('nausea') * 0.5;
    const roll = rl * 0.09 * Math.sin(t * 0.8) + rl * 0.04 * Math.sin(t * 1.9) + (P.seat ? 0 : Math.sin(P.bob * 2) * 0.004);
    const e = [P.x, P.eye + (P.seat ? 0 : Math.abs(Math.sin(P.bob * 2)) * 0.035), P.z], f = forward();
    const rx = Math.cos(P.yaw), rz = Math.sin(P.yaw);
    const up0 = [-f[0] * f[1], 1 - f[1] * f[1], -f[2] * f[1]]; const ul = Math.hypot(up0[0], up0[1], up0[2]) || 1;
    const up = [up0[0] / ul * Math.cos(roll) + rx * Math.sin(roll), up0[1] / ul * Math.cos(roll), up0[2] / ul * Math.cos(roll) + rz * Math.sin(roll)];
    const VP = GX.M4.mul(GX.M4.persp(fov, W / H, 0.05, 60), GX.M4.look(e, [e[0] + f[0], e[1] + f[1], e[2] + f[2]], up));
    const sc = GX.scene, U = sc.u;
    gl.useProgram(sc.p);
    gl.uniformMatrix4fv(U.uVP, false, VP); gl.uniform3fv(U.uCam, e);
    gl.uniform3f(U.uAmb, 0.3, 0.29, 0.34);
    // lights
    const L = world.lights; let n = 0;
    L.forEach((l, i) => {
      let k = l.base;
      if (l.tag === 'tube') k *= (Math.sin(wt * 37 + i * 3) > 0.995 && i === 1) ? 0.3 : 1;
      if (l.tag === 'tv') { const c = [[0.3, 0.55, 1], [0.8, 0.8, 1], [0.5, 1, 0.6], [0.8, 0.8, 0.8]][S.tv]; l.c = [c[0], c[1], c[2], 1]; k *= 0.7 + 0.3 * Math.sin(wt * 7) * Math.sin(wt * 2.3); }
      if (l.tag === 'lava') { const a = (wt * 0.07) % LAVA.length, i0 = Math.floor(a), u = a - i0, c0 = LAVA[i0], c1 = LAVA[(i0 + 1) % LAVA.length]; l.c = [c0[0] + (c1[0] - c0[0]) * u, c0[1] + (c1[1] - c0[1]) * u, c0[2] + (c1[2] - c0[2]) * u, 1]; }
      if (l.tag === 'neon') k *= 0.9 + 0.1 * Math.sin(wt * 3 + i);
      if (l.tag === 'aqua') k *= 0.82 + 0.12 * Math.sin(wt * 2.1 + i) + 0.06 * Math.sin(wt * 5.3 + i * 2); // rippling caustic light
      k *= 1 + g('bloom') * 0.25 * Math.sin(wt * 1.3 + i); // lights seem to breathe on psychedelics/MDMA
      lp[n * 4] = l.x; lp[n * 4 + 1] = l.y; lp[n * 4 + 2] = l.z; lp[n * 4 + 3] = l.r;
      lc[n * 4] = l.c[0]; lc[n * 4 + 1] = l.c[1]; lc[n * 4 + 2] = l.c[2]; lc[n * 4 + 3] = k; n++;
    });
    gl.uniform4fv(U.uLPos, lp); gl.uniform4fv(U.uLCol, lc); gl.uniform1i(U.uLN, n);
    gl.uniform1f(U.uTime, wt); gl.uniform1f(U.uDrift, clamp(g('drift') * set.vis, 0, 1));
    gl.uniform3f(U.uFog, 0.03, 0.03, 0.05); gl.uniform1f(U.uFogD, 0.012 + g('blur') * 0.02);
    gl.uniformMatrix4fv(U.uModel, false, GX.M4.ident()); gl.uniform1i(U.uTex, 0); gl.activeTexture(gl.TEXTURE0);
    gl.uniform1f(U.uAlpha, 1);
    const lava = L.find((l) => l.tag === 'lava').c;
    world.draws.forEach((d) => {
      if (d.glass) return; // see-through glass goes last
      gl.bindTexture(gl.TEXTURE_2D, d.tex); gl.uniform1f(U.uEmis, d.emis ? 1 : 0); gl.uniform1f(U.uCut, 0);
      if (d.name === 'lava') gl.uniform4f(U.uTint, lava[0], lava[1], lava[2], 1); else gl.uniform4f(U.uTint, 1, 1, 1, 1);
      gl.bindVertexArray(d.vao); gl.drawArrays(gl.TRIANGLES, 0, d.count);
    });
    // TV + arcade screens
    if (((t * 30) | 0) !== S.scrFrame) {
      S.scrFrame = (t * 30) | 0;
      const psy = clamp((g('warp') + g('geoL') + g('geoO') + g('kal') + g('chroma')) * set.vis, 0, 2);
      GW.drawTV(world.tv.canvas.getContext('2d'), S.tv, wt, psy); GX.updateTexture(world.tv.tex, world.tv.canvas);
      GW.drawArcade(world.arc.canvas.getContext('2d'), wt); GX.updateTexture(world.arc.tex, world.arc.canvas);
      GW.drawGlass(world.aqua.canvas.getContext('2d'), 128, 128, wt, psy * 0.5); GX.updateTexture(world.aqua.tex, world.aqua.canvas);
    }
    // item billboards (always face you; the targeted one lights up, snacks glow when the munchies hit)
    gl.uniform1f(U.uCut, 0.45); gl.uniform1f(U.uEmis, 0); gl.bindVertexArray(world.bbQuad.vao);
    const munch = trips.body.munch;
    world.billboards.forEach((b) => {
      const hot = S.target && S.target.bb === b, glowy = b.kind === 'snack' && munch > 0.5;
      const a = Math.atan2(e[0] - b.x, e[2] - b.z), lift = hot ? 0.02 + Math.sin(t * 6) * 0.01 : 0;
      gl.uniformMatrix4fv(U.uModel, false, GX.M4.trs(b.x, b.y + lift, b.z, a, b.h, b.h, 1));
      const k = hot ? 1.6 : glowy ? 1.2 + 0.25 * Math.sin(t * 4) : 1;
      gl.uniform4f(U.uTint, k, k, k * (glowy && !hot ? 0.85 : 1), 1);
      if (hot) gl.uniform1f(U.uEmis, 1); else gl.uniform1f(U.uEmis, 0);
      gl.bindTexture(gl.TEXTURE_2D, b.tex); gl.drawArrays(gl.TRIANGLES, 0, world.bbQuad.count);
    });
    // fish, kelp, bubbles and hallucinations
    GC.sprites({ t: t, eye: e, fwd: f, yaw: P.yaw }).forEach((s) => {
      const a = Math.atan2(e[0] - s.x, e[2] - s.z);
      gl.uniformMatrix4fv(U.uModel, false, GX.M4.trs(s.x, s.y - s.h / 2, s.z, a, s.flip ? -s.w : s.w, s.h, 1));
      const tn = s.tint || [1, 1, 1, 1]; gl.uniform4f(U.uTint, tn[0], tn[1], tn[2], 1);
      gl.uniform1f(U.uEmis, s.emis ? 1 : 0);
      gl.bindTexture(gl.TEXTURE_2D, s.tex); gl.drawArrays(gl.TRIANGLES, 0, world.bbQuad.count);
    });
    // the aquarium glass: blended over everything behind it, without hiding what's in front
    gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); gl.uniform1f(U.uCut, 0);
    gl.uniformMatrix4fv(U.uModel, false, GX.M4.ident()); gl.uniform4f(U.uTint, 1, 1, 1, 1);
    world.draws.forEach((d) => {
      if (!d.glass) return;
      gl.uniform1f(U.uAlpha, d.glass); gl.uniform1f(U.uEmis, d.emis ? 1 : 0);
      gl.bindTexture(gl.TEXTURE_2D, d.tex); gl.bindVertexArray(d.vao); gl.drawArrays(gl.TRIANGLES, 0, d.count);
    });
    gl.depthMask(true); gl.disable(gl.BLEND); gl.uniform1f(U.uAlpha, 1);
    gl.bindVertexArray(null);
    // post FX → A, then A → screen; A becomes the next frame's "previous" for tracers
    gl.disable(gl.DEPTH_TEST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, A.fb); gl.viewport(0, 0, W, H);
    gl.useProgram(post.p);
    const u = GT.uniforms(ch, t, set.vis, set.safe);
    for (const k in u) if (post.u[k]) { if (k === 'uTint') gl.uniform3fv(post.u[k], u[k]); else gl.uniform1f(post.u[k], u[k]); }
    gl.uniform2f(post.u.uRes, W, H); gl.uniform1f(post.u.uT, t); gl.uniform1f(post.u.uHR, trips.body.hr);
    let dark = 0;
    if (S.black) dark = S.black.T < 1.5 ? S.black.T / 1.5 : S.black.T < 6 ? 1 : 1 - (S.black.T - 6) / 1.5;
    if (S.gap > 0) dark = Math.max(dark, S.gap > 1.0 ? (1.4 - S.gap) / 0.4 : S.gap);
    gl.uniform1f(post.u.uDark, clamp(dark, 0, 1));
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.tex); gl.uniform1i(post.u.uScene, 0);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, B.tex); gl.uniform1i(post.u.uPrev, 1);
    GX.fullscreen();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, W, H);
    gl.useProgram(GX.copy.p); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, A.tex); gl.uniform1i(GX.copy.u.uTex, 0);
    GX.fullscreen();
    const tmp = A; A = B; B = tmp;
  }

  // ---------------------------------------------------------------- HUD
  function txt(s, x, y, font, col, align, shadow) {
    hq.font = font; hq.textAlign = align || 'left'; hq.textBaseline = 'alphabetic';
    if (shadow !== false) { hq.fillStyle = 'rgba(0,0,0,0.75)'; hq.fillText(s, x + 2 * scale, y + 2 * scale); }
    hq.fillStyle = col; hq.fillText(s, x, y);
  }
  function wrap(s, maxW) { const out = []; let line = ''; s.split(' ').forEach((w) => { const t = line ? line + ' ' + w : w; if (hq.measureText(t).width > maxW && line) { out.push(line); line = w; } else line = t; }); if (line) out.push(line); return out; }
  function nameOf(id) { if (id === 'caffeine') return 'Caffeine'; if (id === 'alcohol') return 'Alcohol'; return (ITEMS[id] && ITEMS[id].name) || id; }
  function colorOf(id) { return id === 'caffeine' ? '#c98a4b' : id === 'alcohol' ? '#e0b33a' : (ITEMS[id] && ITEMS[id].color) || '#fff'; }
  function icon(id, x, y, sz) { try { if (ITEMS[id]) window.Stash.drawItem(hq, id, x, y, sz); else GW.drawSnack(hq, id === 'caffeine' ? 'coffee' : id === 'alcohol' ? 'beer' : id, x, y, sz); } catch (e) { /* */ } }
  const PH_COL = { waiting: '#9aa3ad', 'come-up': '#ffd34d', peak: '#ff2bd6', comedown: '#4db6ff', after: '#8d93a0' };
  function drawHUD(ch) {
    const s = scale, g = (k) => ch[k] || 0;
    hq.setTransform(1, 0, 0, 1, 0, 0); hq.clearRect(0, 0, W, H);
    if (!S.started) return;
    const F = (n, fam) => Math.round(n * s) + 'px ' + (fam || FB);
    // smoke puffs (exhale)
    S.puffs.forEach((p) => { const a = (1 - p.t / p.life) * 0.35; const gr = hq.createRadialGradient(p.x * W, p.y * H, 0, p.x * W, p.y * H, p.r * H); gr.addColorStop(0, 'rgba(230,235,230,' + a + ')'); gr.addColorStop(1, 'rgba(230,235,230,0)'); hq.fillStyle = gr; hq.fillRect(p.x * W - p.r * H, p.y * H - p.r * H, p.r * H * 2, p.r * H * 2); });
    // held item
    if (S.held) {
      const u = S.held.t, up = u < 0.35 ? u / 0.35 : u > 2.1 ? 1 - (u - 2.1) / 0.5 : 1;
      const x = W * 0.78, y = H * (1.12 - 0.3 * up), sz = H * 0.3;
      hq.save(); hq.translate(x, y); hq.rotate(-0.25 + Math.sin(u * 3) * 0.04); icon(S.held.id, 0, 0, sz); hq.restore();
    }
    // crosshair + target prompt
    const cx = W / 2, cy = H / 2;
    hq.fillStyle = S.target ? '#ffffff' : 'rgba(255,255,255,0.55)'; hq.beginPath(); hq.arc(cx, cy, (S.target ? 3.5 : 2.2) * s, 0, Math.PI * 2); hq.fill();
    if (S.target && !S.black) {
      const it = S.target; let verb = it.verb || 'Use', sub = '';
      if (it.kind === 'drug') { const D = GT.DRUGS[it.id]; verb = D.verb; sub = D.real; }
      if (it.kind === 'snack' || it.kind === 'drink') { const C = GT.CONSUME[it.id]; verb = C.verb; }
      txt('[E]  ' + verb + ' ' + it.label, cx, cy + 46 * s, F(20, FD), it.kind === 'drug' ? colorOf(it.id) : '#ffffff', 'center');
      if (sub) txt(sub, cx, cy + 68 * s, F(13), '#c8ccd4', 'center');
    } else if (P.seat && S.locked) txt('Move or press E to get up', cx, H - 30 * s, F(13), 'rgba(255,255,255,0.6)', 'center');
    // active substances (top-left)
    const act = trips.active();
    let y = 26 * s;
    if (act.length) txt('IN YOUR SYSTEM', 22 * s, y, F(12, FD), '#b8ffcc'), y += 10 * s;
    act.forEach((a) => {
      const D = GT.DRUGS[a.id];
      hq.fillStyle = 'rgba(8,9,14,0.62)'; hq.fillRect(16 * s, y, 280 * s, 44 * s);
      icon(a.id, 38 * s, y + 22 * s, 34 * s);
      txt(nameOf(a.id) + (a.n > 1 ? '  x' + a.n : ''), 62 * s, y + 18 * s, F(14, FD), colorOf(a.id), 'left', false);
      txt(a.phase.toUpperCase(), 284 * s, y + 18 * s, F(11), PH_COL[a.phase] || '#fff', 'right', false);
      // timeline bar with the come-up / peak / comedown segments
      const bx = 62 * s, bw = 222 * s, by = y + 27 * s, tot = GT.total(D);
      const seg = [[D.d, '#3a3e4a'], [D.r, '#ffd34d'], [D.h, '#ff2bd6'], [D.f, '#4db6ff'], [D.a || 0, '#555b68']];
      let sx = bx; seg.forEach((q) => { const w = q[0] / tot * bw; hq.fillStyle = q[1]; hq.globalAlpha = 0.55; hq.fillRect(sx, by, w, 6 * s); sx += w; });
      hq.globalAlpha = 1; hq.fillStyle = '#fff'; hq.fillRect(bx + clamp(a.t / tot, 0, 1) * bw - 1.5 * s, by - 3 * s, 3 * s, 12 * s);
      y += 50 * s;
    });
    // vitals (bottom-left)
    const b = trips.body, vx = 22 * s, vy = H - 118 * s;
    hq.fillStyle = 'rgba(8,9,14,0.6)'; hq.fillRect(16 * s, vy - 22 * s, 230 * s, 112 * s);
    const beat = Math.exp(-((S.t * b.hr / 60) % 1) * 9);
    txt('♥', vx, vy, F(18 + 5 * beat), b.hr > 150 ? '#ff3b3b' : '#ff7a8a', 'left', false);
    txt(Math.round(b.hr) + ' BPM', vx + 28 * s, vy, F(15, FD), b.hr > 150 ? '#ff3b3b' : '#ffffff', 'left', false);
    txt(b.temp.toFixed(1) + ' °C', vx + 140 * s, vy, F(15, FD), b.temp > 39.2 ? '#ff6a3d' : b.temp > 38 ? '#ffb347' : '#ffffff', 'left', false);
    const bar = (lbl, v, col, yy) => { txt(lbl, vx, yy, F(11), '#aeb4bf', 'left', false); hq.fillStyle = '#23262f'; hq.fillRect(vx + 82 * s, yy - 9 * s, 130 * s, 9 * s); hq.fillStyle = col; hq.fillRect(vx + 82 * s, yy - 9 * s, 130 * s * clamp(v, 0, 1), 9 * s); };
    bar('HYDRATION', b.hyd, b.hyd < 0.25 ? '#ff6a3d' : '#4db6ff', vy + 26 * s);
    bar('MUNCHIES', b.munch, '#ffd34d', vy + 46 * s);
    bar('BREATHING', 1 - (trips.risk || 0) * 0.8, trips.risk > 0.3 ? '#ff3b3b' : '#39ff6a', vy + 66 * s);
    // top-right: station + clock
    txt('♪ ' + GA.station() + (GA.muted() ? ' (muted)' : ''), W - 22 * s, 30 * s, F(13, FD), '#ff9fe6', 'right');
    txt('1 h ≈ 1 min   •   hold TAB for the trip journal', W - 22 * s, 50 * s, F(12), '#8d93a0', 'right');
    // adderall: suddenly very organised
    if (g('focus') > 0.4) {
      const tasks = ['alphabetize the stash', 'reorganize the snack shelf by colour', 'clean the pool cues', 'write a 5-year plan for the garage', 'start a podcast?'];
      const n = Math.min(tasks.length, 1 + Math.floor(g('focus') * 4));
      txt('TO-DO (urgent)', W - 22 * s, 90 * s, F(13, FD), '#9fe3ff', 'right');
      for (let i = 0; i < n; i++) txt((i < n - 1 ? '☑ ' : '☐ ') + tasks[i], W - 22 * s, (112 + i * 20) * s, F(13), '#dfe9ff', 'right');
    }
    // inner monologue bubble
    if (S.thought && !S.black) {
      const q = S.thought, a = clamp(Math.min(q.t * 3, (6 - q.t) * 2), 0, 1), msg = '“' + q.text + '”';
      hq.font = 'italic 600 ' + F(17); const tw = hq.measureText(msg).width + 44 * s, by = 92 * s;
      hq.globalAlpha = a * 0.85; hq.fillStyle = 'rgba(12,12,20,0.75)';
      hq.beginPath(); hq.ellipse(cx, by, tw / 2, 26 * s, 0, 0, Math.PI * 2); hq.fill();
      [[22, 34, 7], [34, 46, 4]].forEach((d) => { hq.beginPath(); hq.arc(cx - tw * 0.25 - d[0] * s, by + d[1] * s, d[2] * s, 0, Math.PI * 2); hq.fill(); });
      hq.globalAlpha = a; txt(msg, cx, by + 6 * s, 'italic 600 ' + F(17), q.col, 'center', false); hq.globalAlpha = 1;
    }
    // toasts
    S.toasts.forEach((q, i) => {
      const a = Math.min(1, q.t * 4, (q.dur - q.t) * 2), yy = H - (150 + (S.toasts.length - 1 - i) * 30) * s;
      hq.globalAlpha = a; txt(q.msg, cx, yy, F(16, FB), q.col, 'center'); hq.globalAlpha = 1;
    });
    // blackout text
    if (S.black) {
      const a = clamp((S.black.T - 1.2) * 2, 0, 1) * clamp((6.2 - S.black.T) * 2, 0, 1);
      hq.globalAlpha = a; txt('YOU BLACKED OUT', cx, cy - 20 * s, F(34, FD), '#ff6a6a', 'center');
      hq.font = F(16); wrap(S.black.why, 640 * s).forEach((l, i) => txt(l, cx, cy + (18 + i * 24) * s, F(16), '#e4e6ea', 'center'));
      hq.globalAlpha = 1;
    }
    if (S.journal) drawJournal(act);
  }
  function drawJournal(act) {
    const s = scale, w = Math.min(W - 80 * s, 900 * s), x = (W - w) / 2, y0 = 60 * s;
    const F = (n, fam) => Math.round(n * s) + 'px ' + (fam || FB);
    const list = act.filter((a) => GT.DRUGS[a.id]);
    const h = Math.min(H - 120 * s, (90 + Math.max(1, list.length) * 118) * s);
    hq.fillStyle = 'rgba(8,9,14,0.92)'; hq.fillRect(x, y0, w, h); hq.strokeStyle = 'rgba(255,255,255,0.1)'; hq.strokeRect(x, y0, w, h);
    txt('TRIP JOURNAL', x + 24 * s, y0 + 40 * s, F(24, FD), '#b8ffcc');
    if (!list.length) { txt('Nothing in your system. The stash is on the coffee table, the bar and the shelf; snacks and drinks in the back.', x + 24 * s, y0 + 76 * s, F(14), '#c8ccd4'); return; }
    let y = y0 + 70 * s;
    list.forEach((a) => {
      if (y > y0 + h - 40 * s) return;
      const D = GT.DRUGS[a.id];
      icon(a.id, x + 50 * s, y + 34 * s, 54 * s);
      txt(nameOf(a.id) + '  —  ' + a.phase.toUpperCase(), x + 92 * s, y + 18 * s, F(16, FD), colorOf(a.id), 'left', false);
      txt(D.real + '   (in here: ' + Math.round(GT.total(D)) + ' s)', x + 92 * s, y + 38 * s, F(12), '#aeb4bf', 'left', false);
      hq.font = F(13); let yy = y + 58 * s;
      wrap(D.desc, w - 120 * s).slice(0, 2).forEach((l) => { txt(l, x + 92 * s, yy, F(13), '#e4e6ea', 'left', false); yy += 17 * s; });
      if (D.risk) wrap(D.risk, w - 120 * s).slice(0, 1).forEach((l) => { txt('⚠ ' + l, x + 92 * s, yy, F(12), '#ffb347', 'left', false); yy += 17 * s; });
      y += 118 * s;
    });
  }

  // ---------------------------------------------------------------- loop
  let ch = {};
  function frame(now) {
    const dt = Math.min(0.05, Math.max(0, (now - S.last) / 1000)); S.last = now;
    if (S.locked || !S.started) ch = update(S.locked ? dt : 0); // paused while the menu is open (after you've started)
    // DXM: vision drops frames like a flipbook (the last picture just stays on screen)
    S.frameN++;
    const stut = Math.round(clamp((ch.stutter || 0) * set.vis, 0, 1.2) * 5);
    if (stut < 1 || S.frameN % (stut + 1) === 0) render(ch);
    drawHUD(ch);
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);

  // test / debug hooks
  window.Garage = { trips: trips, P: P, S: S, world: world, set: set,
    use(id) { const it = world.interact.find((i) => i.id === id); S.target = it; S.cool = 0; S.locked = true; S.started = true; use(); },
    look(x, z, yaw, pitch) { P.x = x; P.z = z; P.yaw = P.tYaw = yaw; P.pitch = P.tPitch = pitch || 0; P.seat = null; },
    step(sec) { const n = Math.round(sec * 60); let c = {}; for (let i = 0; i < n; i++) c = update(1 / 60); ch = c; return c; },
    draw() { render(ch); drawHUD(ch); } };
})();
