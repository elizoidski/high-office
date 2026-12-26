// HIGH OFFICE — stash: cartoon power-up pickups, buffs, high meter, smoke FX. Exposes window.Stash.
(function () {
  'use strict';

  const TAU = Math.PI * 2;

  // ---------------------------------------------------------------------------
  // Item data
  // ---------------------------------------------------------------------------
  const ITEMS = {
    bong:    { name: 'Bong',    color: '#39ff6a', rgb: '57,255,106',  high: 34, dur: 5,
               desc: 'Big rip: +40 meter, take 40% less damage for 5s, but move slower' },
    bubbler: { name: 'Bubbler', color: '#4fc3ff', rgb: '79,195,255',  high: 22, dur: 0,
               desc: 'Smooth hit: heal 12% instantly and shake off dizziness' },
    pipe:    { name: 'Pipe',    color: '#ffb347', rgb: '255,179,71',  high: 25, dur: 6,
               desc: 'Packed bowl: +35% damage for 6s' },
    joint:   { name: 'Joint',   color: '#b6f25a', rgb: '182,242,90',  high: 24, dur: 6,
               desc: 'Slow burn: regenerate 20% health over 6s' },
    cart:    { name: 'Cart',    color: '#ffd34d', rgb: '255,211,77',  high: 30, dur: 0,
               desc: 'Concentrate: +60 Contact High meter' },
    vape:    { name: 'Nic Vape', short: 'NIC VAPE', color: '#ff2bd6', rgb: '255,43,214',  high: 0, dur: 6,
               desc: 'Nicotine buzz: +25% speed for 6s, plus 4 hits of juice for VAPE TRICKS (E with no pickup near)' },
    fatty:   { name: "Snoop's Fattiest Fatty", short: 'FATTIEST FATTY', color: '#39ff6a', rgb: '57,255,106', high: 38, dur: 12,
               desc: 'The legend: bigger, +20% speed, +30% damage, +25% max HP and a big heal for 12s' },
    acid:    { name: 'Acid',    color: '#ff5ad1', rgb: '255,90,209', high: 28, dur: 8,
               desc: 'Time melts: your opponent moves 25% slower and you build meter 50% faster for 8s' },
    shrooms: { name: 'Shrooms', color: '#c58bff', rgb: '197,139,255', high: 26, dur: 8,
               desc: 'Phase out: 30% of hits pass right through you for 8s (you hit 10% softer)' },
    peyote:  { name: 'Peyote',  color: '#ffa24d', rgb: '255,162,77', high: 30, dur: 8,
               desc: 'Spirit guide: a spirit coyote charges your opponent every 2.3s for 8s (crouch-block it)' },
    adderall: { name: 'Adderall', color: '#ff8c1a', rgb: '255,140,26', high: 8, dur: 0,
               desc: 'Locked in until the match ends: attacks 10% faster, +15% meter gain, +5% walk speed' },
    coke:    { name: 'Coke', color: '#eef3ff', rgb: '238,243,255', high: 26, dur: 6,
               desc: 'Rocket fuel: +45% speed, attacks 25% faster for 6s. Then a 4s CRASH: slow, weak meter' },
    ketamine: { name: 'Ketamine', color: '#8fd3ff', rgb: '143,211,255', high: 30, dur: 7,
               desc: "Dissociate: take 50% less damage and can't get dizzy for 7s, but move 35% slower" },
    dmt:     { name: 'DMT', color: '#a678ff', rgb: '166,120,255', high: 36, dur: 5,
               desc: 'Breakthrough: your opponent moves at HALF speed for 5s. Short and very loud' },
    molly:   { name: 'Molly', color: '#ff7ab8', rgb: '255,122,184', high: 22, dur: 8,
               desc: 'Love drug: regenerate 18% health over 8s and heal 25% of the damage you deal' },
    whippets: { name: 'Whippets', color: '#c9d6e6', rgb: '201,214,230', high: 14, dur: 4,
               desc: 'Wah-wah: your hits knock 80% harder and heavy hits send them flying for 4s' },
    xanax:   { name: 'Xanax', color: '#f3e7b8', rgb: '243,231,184', high: 0, dur: 10,
               desc: 'Chill pill: drops your high by 45 and doubles your parry window for 10s (8% slower)' },
    brownie: { name: 'Mystery Brownie', short: 'BROWNIE', color: '#c98a4b', rgb: '201,138,75', high: 34, dur: 14,
               desc: 'Nothing happens for 4s... then +30% damage, take 25% less and regen for 10s' },
    lean:    { name: 'Lean', color: '#b04dff', rgb: '176,77,255', high: 24, dur: 8,
               desc: 'Syrup time: the WHOLE fight slows to 80% and you take 30% less damage for 8s' },
    salvia:  { name: 'Salvia', color: '#3fd99a', rgb: '63,217,154', high: 32, dur: 5,
               desc: 'Reality folds: you swap sides with your opponent and they freeze for 1.2s' },
    ayahuasca: { name: 'Ayahuasca', color: '#4caf50', rgb: '76,175,80', high: 30, dur: 6,
               desc: 'Spirit vine: heal 25% now plus 5% more, and cleanse crash and dizziness' },
    poppers: { name: 'Poppers', color: '#ff3b3b', rgb: '255,59,59', high: 12, dur: 3,
               desc: 'Head rush: attacks 50% faster and +20% damage, but only for 3s' },
    bathsalts: { name: 'Bath Salts', color: '#ff6a00', rgb: '255,106,0', high: 30, dur: 7,
               desc: "Feral: +40% damage and +15% speed for 7s, but you can't block at all" },
    booze:   { name: 'Whiskey', color: '#e0a32a', rgb: '224,163,42', high: 6, dur: 10,
               desc: 'Liquid courage: +20% damage, take 15% less for 10s. Drinks stack: the 3rd one BLACKS YOU OUT' },
    absinthe: { name: 'Absinthe', color: '#7dff4d', rgb: '125,255,77', high: 10, dur: 8,
               desc: 'The green fairy: +30% damage for 8s, but it counts as TWO drinks toward a blackout' },
    dabs:    { name: 'Dab Rig', color: '#ffcf33', rgb: '255,207,51', high: 36, dur: 6,
               desc: 'One huge hit of wax: +70 meter and +10% damage for 6s. Expect coughing' },
    cigar:   { name: 'Cigar', color: '#b07a4a', rgb: '176,122,74', high: 0, dur: 8,
               desc: 'Boss mode: +15% damage and take 10% less for 8s. Nicotine only, no high' },
    '2cb':   { name: '2C-B', color: '#ff9de2', rgb: '255,157,226', high: 26, dur: 8,
               desc: 'Rainbow body: +15% damage, +10% speed and 40% faster meter for 8s' },
    toad:    { name: 'Toad (5-MeO)', short: '5-MEO', color: '#f4f1e6', rgb: '244,241,230', high: 38, dur: 4,
               desc: 'White-out: your opponent freezes for 1.6s and you heal 20%. Over in seconds' },
    dxm:     { name: 'Robo (DXM)', short: 'DXM', color: '#ff4d6d', rgb: '255,77,109', high: 28, dur: 8,
               desc: 'Robo-walk: take 40% less damage for 8s, but move 20% slower' },
    kratom:  { name: 'Kratom', color: '#8bbf5a', rgb: '139,191,90', high: 10, dur: 8,
               desc: 'Leaf tea: regenerate 12% health over 8s and +10% speed' },
    kava:    { name: 'Kava', color: '#c9a86a', rgb: '201,168,106', high: 0, dur: 8,
               desc: 'Calm bowl: drops your high by 25, take 15% less and a 50% bigger parry window for 8s' },
    nutmeg:  { name: 'Nutmeg', color: '#a0522d', rgb: '160,82,45', high: 20, dur: 14,
               desc: 'Nothing for 6s... then +25% damage but 15% slower for 8s. Almost never worth it' },
    spice:   { name: 'Spice (K2)', short: 'SPICE', color: '#9be15d', rgb: '155,225,93', high: 40, dur: 7,
               desc: 'Zombie mode: take 45% less, +25% damage, but 40% slower and you randomly freeze in place' }
  };
  // how each thing is taken (drives the fighter's use animation) and how long that takes
  const METHOD = { joint: 'smoke', pipe: 'smoke', fatty: 'smoke', dmt: 'smoke', salvia: 'smoke', bong: 'bong', bubbler: 'bong',
    vape: 'vape', cart: 'vape', acid: 'tab', adderall: 'pill', molly: 'pill', xanax: 'pill', coke: 'snort', ketamine: 'snort',
    bathsalts: 'snort', poppers: 'sniff', whippets: 'balloon', shrooms: 'eat', peyote: 'eat', brownie: 'eat',
    lean: 'drink', ayahuasca: 'drink', booze: 'drink', absinthe: 'drink', dabs: 'bong', cigar: 'smoke', '2cb': 'pill', toad: 'smoke',
    dxm: 'drink', kratom: 'drink', kava: 'drink', nutmeg: 'eat', spice: 'smoke' };
  const USE_TIME = { smoke: 0.75, bong: 0.85, vape: 0.6, tab: 0.6, pill: 0.6, snort: 0.65, sniff: 0.55, balloon: 0.7, eat: 0.7, drink: 0.75 };
  function method(id) { return METHOD[id] || 'smoke'; }
  function useTime(id) { return USE_TIME[method(id)] || 0.6; }
  const VAPE_JUICE = 4;      // vape-trick charges you get with a nic vape
  const BLACKOUT_AT = 3;    // drinks in a row (they wear off one at a time) before you black out
  const DRINK_FADE = 14;     // seconds for one drink to wear off
  const BLACKOUT_STUN = 2.8; // seconds out cold
  const CRASH = { id: 'crash', dur: 4, speed: 0.7, atkSpeed: 0.85, meterGain: 0.5 };
  const ORDER = ['joint', 'vape', 'pipe', 'bubbler', 'cart', 'bong', 'acid', 'shrooms', 'peyote', 'dmt', 'coke', 'ketamine', 'molly',
    'whippets', 'xanax', 'brownie', 'lean', 'salvia', 'ayahuasca', 'poppers', 'bathsalts', 'booze', 'absinthe', 'dabs', 'cigar', '2cb',
    'toad', 'dxm', 'kratom', 'kava', 'nutmeg', 'spice', 'adderall', 'fatty'];
  const WEIGHTS = { joint: 26, vape: 23, pipe: 14, bubbler: 12, cart: 7, bong: 6, acid: 6, shrooms: 7, peyote: 6, adderall: 4, fatty: 3,
    coke: 4, ketamine: 5, dmt: 3, molly: 5, whippets: 6, xanax: 5,
    brownie: 5, lean: 5, salvia: 4, ayahuasca: 3, poppers: 5, bathsalts: 3, booze: 9,
    absinthe: 5, dabs: 6, cigar: 6, '2cb': 4, toad: 3, dxm: 4, kratom: 5, kava: 5, nutmeg: 3, spice: 3 };
  const LIT = { bong: 1, bubbler: 1, pipe: 1, joint: 1, fatty: 1, dmt: 1, salvia: 1, dabs: 1, cigar: 1, toad: 1, spice: 1 };
  const SMOKELESS = { acid: 1, shrooms: 1, peyote: 1, adderall: 1, coke: 1, ketamine: 1, molly: 1, whippets: 1, xanax: 1,
    brownie: 1, lean: 1, ayahuasca: 1, poppers: 1, bathsalts: 1, booze: 1, absinthe: 1, '2cb': 1, dxm: 1, kratom: 1, kava: 1, nutmeg: 1 }; // no exhale
  const SMOKELESS_SFX = { adderall: 'gulp', molly: 'gulp', xanax: 'gulp', coke: 'inhale', ketamine: 'inhale', whippets: 'inhale',
    brownie: 'gulp', lean: 'gulp', ayahuasca: 'gulp', poppers: 'inhale', bathsalts: 'inhale', booze: 'gulp',
    absinthe: 'gulp', '2cb': 'gulp', dxm: 'gulp', kratom: 'gulp', kava: 'gulp', nutmeg: 'gulp' };

  // exhale cloud per item: duration, particles/s, forward speed, max size, colour
  const SMOKE = 'rgb(224,232,224)';
  const SMOKE_THICK = 'rgb(238,242,236)';
  const VAPE_CLOUD = 'rgb(240,228,250)';
  const HOT = 'rgb(206,236,198)';
  const GREEN_PUFF = 'rgb(190,238,178)';
  const DUST = 'rgb(150,142,128)';
  const EX = {
    bong:    { dur: 1.2,  rate: 55, v: 240, s: 135, color: SMOKE_THICK },
    bubbler: { dur: 0.9,  rate: 42, v: 200, s: 110, color: SMOKE },
    pipe:    { dur: 0.75, rate: 34, v: 180, s: 95,  color: SMOKE },
    joint:   { dur: 0.75, rate: 32, v: 170, s: 95,  color: SMOKE },
    cart:    { dur: 0.7,  rate: 30, v: 190, s: 90,  color: 'rgb(242,238,228)' },
    vape:    { dur: 1.1,  rate: 55, v: 260, s: 140, color: VAPE_CLOUD },
    fatty:   { dur: 1.9,  rate: 70, v: 270, s: 175, color: SMOKE_THICK },
    dmt:     { dur: 0.9,  rate: 40, v: 200, s: 110, color: 'rgb(226,214,250)' },
    salvia:  { dur: 0.9,  rate: 40, v: 200, s: 110, color: 'rgb(200,240,220)' },
    dabs:    { dur: 1.5,  rate: 60, v: 250, s: 150, color: 'rgb(246,242,226)' },
    cigar:   { dur: 1.3,  rate: 40, v: 150, s: 130, color: 'rgb(200,196,186)' },
    toad:    { dur: 0.8,  rate: 36, v: 190, s: 110, color: 'rgb(250,250,246)' },
    spice:   { dur: 0.9,  rate: 40, v: 200, s: 115, color: 'rgb(210,236,190)' }
  };

  const PICK_SIZE = 58;      // world size of a pickup icon
  const PICK_RADIUS = 70;    // use distance
  const MAX_PICKUPS = 2;
  const PICK_LIFE = 12;      // seconds on the floor
  const OL = '#12151c';      // icon outline colour

  // ---------------------------------------------------------------------------
  // State
  // ---------------------------------------------------------------------------
  let clock = 0;             // simulation seconds (pauses with the game)
  let spawnT = 6;
  const pickups = [];
  let hb = null;             // hotbox {x, y, t, acc}
  let flash = 0;             // screen smoke flash 0..1
  const timers = [];

  // ---------------------------------------------------------------------------
  // Helpers
  // ---------------------------------------------------------------------------
  function rand(a, b) { return a + Math.random() * (b - a); }
  function clamp(v, a, b) { return v < a ? a : v > b ? b : v; }
  function gref(G) { return G || window.G || null; }
  function floorY(G) { return (G && G.FLOOR_Y) || 600; }
  function fontD(G) { return (G && G.FONT_DISPLAY) || '"Bungee", Impact, sans-serif'; }
  function now() {
    const g = window.G;
    return (g && typeof g.t === 'number') ? g.t : performance.now() / 1000;
  }
  function sfx(n) {
    try { if (window.SFX && typeof window.SFX.play === 'function') window.SFX.play(n); } catch (e) { /* ignore */ }
  }
  function announce(G, text, sub, dur) {
    try { if (G && typeof G.announce === 'function') G.announce(text, sub, dur); } catch (e) { /* ignore */ }
  }
  function shake(G, px) {
    try { if (G && typeof G.shake === 'function') G.shake(px); } catch (e) { /* ignore */ }
  }
  function later(delay, fn) { timers.push({ t: delay, fn: fn }); }
  function makeCanvas(w, h) { const c = document.createElement('canvas'); c.width = w; c.height = h; return c; }
  function ensure(f) {
    if (!f) return;
    if (!Array.isArray(f.buffs)) f.buffs = [];
    if (typeof f.high !== 'number' || isNaN(f.high)) f.high = 0;
    if (typeof f._stashLast !== 'number') f._stashLast = -99;
  }

  // ---------------------------------------------------------------------------
  // Smoke sprites (pre-rendered, tinted, cached per colour)
  // ---------------------------------------------------------------------------
  const SPR = 128;
  const spriteCache = {};
  let spriteCount = 0;

  function makeSprite(color, seed) {
    const c = makeCanvas(SPR, SPR);
    const g = c.getContext('2d');
    let s = seed * 7919 + 17;
    const rnd = () => { s = (s * 9301 + 49297) % 233280; return s / 233280; };
    const blobs = [[64, 66, 42]];
    for (let i = 0; i < 4; i++) {
      const a = rnd() * TAU, d = 12 + rnd() * 12;
      blobs.push([64 + Math.cos(a) * d, 64 + Math.sin(a) * d * 0.8, 20 + rnd() * 12]);
    }
    for (let i = 0; i < blobs.length; i++) {
      const b = blobs[i];
      const gr = g.createRadialGradient(b[0], b[1], 0, b[0], b[1], b[2]);
      gr.addColorStop(0, 'rgba(255,255,255,0.55)');
      gr.addColorStop(0.55, 'rgba(255,255,255,0.28)');
      gr.addColorStop(1, 'rgba(255,255,255,0)');
      g.fillStyle = gr;
      g.beginPath(); g.arc(b[0], b[1], b[2], 0, TAU); g.fill();
    }
    // tint keeping alpha
    g.globalCompositeOperation = 'source-in';
    g.fillStyle = color;
    g.fillRect(0, 0, SPR, SPR);
    // soft volumetric shading
    g.globalCompositeOperation = 'source-atop';
    const sh = g.createLinearGradient(0, 14, 0, 118);
    sh.addColorStop(0, 'rgba(255,255,255,0.25)');
    sh.addColorStop(1, 'rgba(0,0,0,0.16)');
    g.fillStyle = sh;
    g.fillRect(0, 0, SPR, SPR);
    g.globalCompositeOperation = 'source-over';
    return c;
  }

  function getSprites(color) {
    const key = color || SMOKE;
    let arr = spriteCache[key];
    if (arr) return arr;
    if (spriteCount > 24 && key !== SMOKE) return getSprites(SMOKE);
    arr = [makeSprite(key, 1), makeSprite(key, 2), makeSprite(key, 3)];
    spriteCache[key] = arr;
    spriteCount++;
    return arr;
  }

  let fogCanvas = null;
  function getFog() {
    if (fogCanvas) return fogCanvas;
    const c = makeCanvas(256, 256), g = c.getContext('2d');
    const gr = g.createRadialGradient(128, 128, 0, 128, 128, 128);
    gr.addColorStop(0, 'rgba(218,240,210,0.96)');
    gr.addColorStop(0.45, 'rgba(206,234,198,0.82)');
    gr.addColorStop(0.75, 'rgba(196,228,188,0.4)');
    gr.addColorStop(1, 'rgba(190,225,185,0)');
    g.fillStyle = gr; g.fillRect(0, 0, 256, 256);
    fogCanvas = c;
    return c;
  }

  let vigG = null, vigW = null;
  function makeVig(inner, outer, edgeA) {
    const c = makeCanvas(320, 180), g = c.getContext('2d');
    const gr = g.createRadialGradient(160, 90, 45, 160, 90, 190);
    gr.addColorStop(0, 'rgba(' + inner + ',0)');
    gr.addColorStop(0.55, 'rgba(' + inner + ',' + (edgeA * 0.28) + ')');
    gr.addColorStop(1, 'rgba(' + outer + ',' + edgeA + ')');
    g.fillStyle = gr; g.fillRect(0, 0, 320, 180);
    return c;
  }
  function ensureScreen() {
    if (!vigG) vigG = makeVig('24,120,50', '8,70,28', 0.9);
    if (!vigW) vigW = makeVig('205,255,70', '150,235,40', 0.75);
  }

  // ---------------------------------------------------------------------------
  // Particle pool
  // ---------------------------------------------------------------------------
  const CAP = 400;
  const parts = [];
  for (let i = 0; i < CAP; i++) {
    parts.push({ x: 0, y: 0, vx: 0, vy: 0, age: 0, life: 1, s0: 10, s1: 40, a: 1, drag: 1.4, lift: 18, spr: null });
  }
  let nParts = 0;

  function emit(x, y, vx, vy, life, s0, s1, a, color, drag, lift) {
    if (!isFinite(x) || !isFinite(y)) return null;
    let p;
    if (nParts < CAP) p = parts[nParts++];
    else p = parts[(Math.random() * CAP) | 0];
    const sp = getSprites(color);
    p.x = x; p.y = y; p.vx = vx; p.vy = vy;
    p.age = 0; p.life = life > 0.05 ? life : 0.05;
    p.s0 = s0; p.s1 = s1; p.a = a;
    p.drag = drag == null ? 1.4 : drag;
    p.lift = lift == null ? 18 : lift;
    p.spr = sp[(Math.random() * sp.length) | 0];
    return p;
  }

  function updateParts(dt) {
    for (let i = nParts - 1; i >= 0; i--) {
      const p = parts[i];
      p.age += dt;
      if (p.age >= p.life) {
        nParts--;
        parts[i] = parts[nParts];
        parts[nParts] = p;
        continue;
      }
      const d = 1 - Math.min(0.9, p.drag * dt);
      p.vx *= d;
      p.vy = p.vy * d - p.lift * dt;
      p.x += p.vx * dt;
      p.y += p.vy * dt;
    }
  }

  function drawParts(ctx, G) {
    if (!nParts) return;
    const cx = (G && G.cam && typeof G.cam.x === 'number') ? G.cam.x : 0;
    const W = (G && G.W) || 1280;
    const ga = ctx.globalAlpha;
    for (let i = 0; i < nParts; i++) {
      const p = parts[i];
      const k = p.age / p.life;
      const e = 1 - (1 - k) * (1 - k);
      const s = p.s0 + (p.s1 - p.s0) * e;
      const h = s * 0.5;
      if (p.x + h < cx - 60 || p.x - h > cx + W + 60) continue;
      let a = p.a * (1 - k);
      if (p.age < 0.15) a *= p.age / 0.15;
      if (a <= 0.01) continue;
      ctx.globalAlpha = ga * a;
      ctx.drawImage(p.spr, p.x - h, p.y - h, s, s);
    }
    ctx.globalAlpha = ga;
  }

  // public: emit a smoke puff (world coords)
  function puff(x, y, n, color) {
    n = clamp((n | 0) || 8, 1, 150);
    for (let i = 0; i < n; i++) {
      const a = Math.random() * TAU, sp = rand(20, 95);
      emit(x + rand(-12, 12), y + rand(-12, 12),
        Math.cos(a) * sp, Math.sin(a) * sp * 0.6 - rand(10, 40),
        rand(1.3, 2.6), rand(18, 36), rand(70, 140), rand(0.45, 0.75), color || SMOKE);
    }
  }

  // ---------------------------------------------------------------------------
  // Hotbox (finisher)
  // ---------------------------------------------------------------------------
  function fogAlpha(t) {
    if (t < 0.4) return t / 0.4;
    if (t < 3) return 1;
    return Math.max(0, 1 - (t - 3) / 3.5);
  }

  function hotbox(G, x, y) {
    G = gref(G);
    const fy = floorY(G);
    if (typeof x !== 'number' || !isFinite(x)) x = (G && G.enemy) ? G.enemy.x : 1000;
    if (typeof y !== 'number' || !isFinite(y)) y = fy - 100;
    hb = { x: x, y: y, t: 0, acc: 0 };
    flash = Math.max(flash, 0.85);
    for (let i = 0; i < 55; i++) {
      const a = Math.random() * TAU, d = rand(0, 150);
      const c = Math.cos(a), s = Math.sin(a);
      emit(x + c * d, y + s * d * 0.7, c * rand(40, 160), s * rand(30, 110) - 20,
        rand(2.8, 4.4), rand(80, 150), rand(220, 330), rand(0.55, 0.85), i % 3 ? HOT : SMOKE_THICK, 0.9, 10);
    }
    shake(G, 6);
  }

  function updateHotbox(dt) {
    if (!hb) return;
    hb.t += dt;
    if (hb.t < 3) {
      hb.acc += dt * 20;
      while (hb.acc >= 1) {
        hb.acc -= 1;
        const a = Math.random() * TAU, d = rand(20, 190);
        const c = Math.cos(a), s = Math.sin(a);
        emit(hb.x + c * d, hb.y + s * d * 0.6 + 30, c * rand(20, 90), -rand(10, 60),
          rand(2.4, 3.8), rand(90, 140), rand(200, 300), rand(0.45, 0.75), HOT, 0.9, 10);
      }
    }
    if (hb.t > 7) hb = null;
  }

  function drawHotbox(ctx) {
    if (!hb) return;
    const a = fogAlpha(hb.t);
    if (a <= 0) return;
    const fog = getFog();
    const size = 520 + 420 * Math.min(1, hb.t / 0.8) + (hb.t > 3 ? (hb.t - 3) * 80 : 0);
    const ga = ctx.globalAlpha;
    ctx.globalAlpha = ga * 0.92 * a;
    ctx.drawImage(fog, hb.x - size / 2, hb.y - size * 0.45, size, size * 0.9);
    ctx.globalAlpha = ga;
  }

  // ---------------------------------------------------------------------------
  // Buffs / effects
  // ---------------------------------------------------------------------------
  function removeBuff(f, id) {
    if (f && Array.isArray(f.buffs)) f.buffs = f.buffs.filter((b) => !b || b.id !== id);
  }
  function addBuff(f, b) {
    ensure(f);
    for (let i = 0; i < f.buffs.length; i++) {
      if (f.buffs[i] && f.buffs[i].id === b.id) {
        b.t = 0;
        f.buffs[i] = b;
        return b;
      }
    }
    b.t = 0;
    f.buffs.push(b);
    return b;
  }

  function mouthX(f) { return f.x + (f.facing || 1) * 25; }
  function mouthY(f) { return f.y - 195; }

  function greenOut(f, G) {
    f.high = 40;
    f.stunT = 2.0;
    f._exT = 0; f._exDelay = 0;
    const name = f.def ? (f.def.name || f.def.short || '') : '';
    announce(G, 'GREENED OUT', name, 1.2);
    sfx('cough');
    const hx = f.x, hy = f.y - 200;
    for (let i = 0; i < 42; i++) {
      const a = Math.random() * TAU, sp = rand(40, 170);
      emit(hx + rand(-20, 20), hy + rand(-20, 20), Math.cos(a) * sp, Math.sin(a) * sp * 0.7 - 30,
        rand(1.6, 3), rand(30, 60), rand(120, 200), rand(0.5, 0.8), i % 2 ? GREEN_PUFF : SMOKE, 1.2, 22);
    }
    if (G && f === G.player) flash = Math.max(flash, 0.45);
    shake(G, 5);
  }

  // Whiskey: the 3rd drink before they wear off knocks you out cold. Out on your feet, screen goes black.
  function blackOut(f, G) {
    f.drinks = 0; f._drinkT = 0;
    removeBuff(f, 'booze'); removeBuff(f, 'absinthe');
    f.stunT = Math.max(f.stunT || 0, BLACKOUT_STUN);
    f._blackT = BLACKOUT_STUN + 0.6;
    f._exT = 0; f._exDelay = 0;
    const name = f.def ? (f.def.name || f.def.short || '') : '';
    announce(G, 'BLACKED OUT', name, 1.4);
    pop(f, 'zzz...', '#e0a32a');
    shake(G, 8);
  }

  function applyItem(f, id, G) {
    const maxHp = f.maxHp || 1000;
    switch (id) {
      case 'joint':
        addBuff(f, { id: 'joint', dur: 6, regen: maxHp * 0.2 / 6 });
        break;
      case 'bong':
        f.meter = clamp((f.meter || 0) + 40, 0, 100);
        addBuff(f, { id: 'bong', dur: 5, taken: 0.6, speed: 0.8 });
        break;
      case 'bubbler':
        f.hp = Math.min(maxHp, (f.hp || 0) + maxHp * 0.12);
        f.stunT = 0;
        addBuff(f, { id: 'bubbler', dur: 1.2, instant: true });
        break;
      case 'pipe':
        addBuff(f, { id: 'pipe', dur: 6, dmg: 1.35 });
        break;
      case 'cart':
        f.meter = clamp((f.meter || 0) + 60, 0, 100);
        addBuff(f, { id: 'cart', dur: 1.2, instant: true });
        break;
      case 'vape': // nicotine: a quick buzz, and you keep the vape for tricks until the juice runs out
        addBuff(f, { id: 'vape', dur: 6, speed: 1.25 });
        f.vapeJuice = VAPE_JUICE;
        puff(mouthX(f) + (f.facing || 1) * 30, mouthY(f) + 10, 10, VAPE_CLOUD);
        pop(f, 'NIC BUZZ  •  TRICKS READY', '#ff2bd6');
        break;
      case 'fatty': {
        // health upgrade: +25% max HP while it lasts, plus a heal of the same amount
        if (typeof f._baseMaxHp !== 'number') f._baseMaxHp = maxHp;
        const base = f._baseMaxHp;
        f.maxHp = Math.round(base * 1.25);
        f.hp = Math.min(f.maxHp, (f.hp || 0) + base * 0.25);
        addBuff(f, { id: 'fatty', dur: 12, speed: 1.2, dmg: 1.3, size: 1.3 });
        announce(G, "SNOOP'S FATTIEST FATTY", 'BIGGER  •  FASTER  •  STRONGER', 1.5);
        shake(G, 6);
        break;
      }
      case 'acid':
        addBuff(f, { id: 'acid', dur: 8, foeTime: 0.75, meterGain: 1.5 });
        pop(f, 'TIME IS MELTING', '#ff5ad1');
        break;
      case 'shrooms':
        addBuff(f, { id: 'shrooms', dur: 8, dodge: 0.3, dmg: 0.9 });
        pop(f, 'PHASING OUT', '#c58bff');
        break;
      case 'peyote':
        addBuff(f, { id: 'peyote', dur: 8 });
        pop(f, 'SPIRIT GUIDE', '#ffa24d');
        break;
      case 'adderall':
        // lasts until the match ends (kept across rounds by reset), refreshes instead of stacking
        addBuff(f, { id: 'adderall', dur: 0, match: true, atkSpeed: 1.1, meterGain: 1.15, speed: 1.05 });
        pop(f, 'LOCKED IN', '#ff8c1a');
        break;
      case 'coke':
        removeBuff(f, 'crash');
        addBuff(f, { id: 'coke', dur: 6, speed: 1.45, atkSpeed: 1.25 });
        pop(f, 'ROCKET FUEL', '#eef3ff');
        break;
      case 'ketamine':
        f.stunT = 0;
        addBuff(f, { id: 'ketamine', dur: 7, taken: 0.5, speed: 0.65 });
        pop(f, 'K-HOLE', '#8fd3ff');
        break;
      case 'dmt':
        addBuff(f, { id: 'dmt', dur: 5, foeTime: 0.5 });
        announce(G, 'BREAKTHROUGH', 'THE MACHINE ELVES SAY HI', 1.1);
        break;
      case 'molly':
        addBuff(f, { id: 'molly', dur: 8, regen: maxHp * 0.18 / 8, steal: 0.25 });
        pop(f, 'LOVE YOU MAN', '#ff7ab8');
        break;
      case 'whippets':
        addBuff(f, { id: 'whippets', dur: 4, kb: 1.8, dmg: 1.1 });
        pop(f, 'WAH-WAH-WAH', '#c9d6e6');
        break;
      case 'brownie':
        addBuff(f, { id: 'brownie', dur: 14, delay: 4, dmg: 1.3, taken: 0.75, regen: maxHp * 0.1 / 10 });
        pop(f, '...NOTHING YET', '#c98a4b');
        break;
      case 'lean':
        addBuff(f, { id: 'lean', dur: 8, taken: 0.7, selfTime: 0.8, foeTime: 0.8 });
        pop(f, 'SLOOOW DOWN', '#b04dff');
        break;
      case 'salvia': {
        const o = f.opp;
        if (o && typeof o.x === 'number' && o.hp > 0) {
          const x = f.x; f.x = o.x; o.x = x;
          if (typeof f.facing === 'number') { f.facing = -f.facing; o.facing = -o.facing; }
          o.stunT = Math.max(o.stunT || 0, 1.2);
          pop(o, 'WHERE AM I', '#3fd99a');
        }
        addBuff(f, { id: 'salvia', dur: 5 });
        shake(G, 8);
        break;
      }
      case 'ayahuasca':
        f.hp = Math.min(maxHp, (f.hp || 0) + maxHp * 0.25);
        f.stunT = 0;
        removeBuff(f, 'crash');
        addBuff(f, { id: 'ayahuasca', dur: 6, regen: maxHp * 0.05 / 6 });
        pop(f, 'THE VINE PROVIDES', '#4caf50');
        break;
      case 'poppers':
        addBuff(f, { id: 'poppers', dur: 3, atkSpeed: 1.5, dmg: 1.2 });
        pop(f, 'HEAD RUSH', '#ff3b3b');
        break;
      case 'bathsalts':
        addBuff(f, { id: 'bathsalts', dur: 7, dmg: 1.4, speed: 1.15, noBlock: true });
        pop(f, 'FERAL', '#ff6a00');
        shake(G, 6);
        break;
      case 'xanax':
        f.high = Math.max(0, (f.high || 0) - 45);
        addBuff(f, { id: 'xanax', dur: 10, parry: 2, speed: 0.92 });
        pop(f, 'CHILLED OUT', '#f3e7b8');
        break;
      case 'booze':
        f.drinks = (f.drinks || 0) + 1;
        f._drinkT = 0;
        if (f.drinks >= BLACKOUT_AT) { blackOut(f, G); break; }
        addBuff(f, { id: 'booze', dur: 10, dmg: 1.2, taken: 0.85, speed: f.drinks >= 2 ? 0.94 : 1 });
        pop(f, f.drinks >= 2 ? 'ONE MORE...?' : 'LIQUID COURAGE', '#e0a32a');
        break;
      case 'absinthe': // strong stuff: two drinks' worth
        f.drinks = (f.drinks || 0) + 2;
        f._drinkT = 0;
        if (f.drinks >= BLACKOUT_AT) { blackOut(f, G); break; }
        addBuff(f, { id: 'absinthe', dur: 8, dmg: 1.3, speed: 0.95 });
        pop(f, 'THE GREEN FAIRY SAYS HI', '#7dff4d');
        break;
      case 'dabs':
        f.meter = clamp((f.meter || 0) + 70, 0, 100);
        addBuff(f, { id: 'dabs', dur: 6, dmg: 1.1 });
        pop(f, 'COUGH COUGH COUGH', '#ffcf33');
        later(0.9, () => sfx('inhale'));
        break;
      case 'cigar':
        addBuff(f, { id: 'cigar', dur: 8, dmg: 1.15, taken: 0.9 });
        pop(f, 'BOSS MODE', '#b07a4a');
        break;
      case '2cb':
        addBuff(f, { id: '2cb', dur: 8, dmg: 1.15, speed: 1.1, meterGain: 1.4 });
        pop(f, 'RAINBOW BODY', '#ff9de2');
        break;
      case 'toad': {
        const o = f.opp;
        if (o && o.hp > 0) { o.stunT = Math.max(o.stunT || 0, 1.6); pop(o, '...WHITE...', '#ffffff'); }
        f.hp = Math.min(maxHp, (f.hp || 0) + maxHp * 0.2);
        addBuff(f, { id: 'toad', dur: 4 });
        announce(G, 'WHITE-OUT', 'EGO: TEMPORARILY UNAVAILABLE', 1.1);
        shake(G, 6);
        break;
      }
      case 'dxm':
        addBuff(f, { id: 'dxm', dur: 8, taken: 0.6, speed: 0.8 });
        pop(f, 'ROBO-WALK ENGAGED', '#ff4d6d');
        break;
      case 'kratom':
        addBuff(f, { id: 'kratom', dur: 8, regen: maxHp * 0.12 / 8, speed: 1.1 });
        pop(f, 'LEAF TEA BUZZ', '#8bbf5a');
        break;
      case 'kava':
        f.high = Math.max(0, (f.high || 0) - 25);
        addBuff(f, { id: 'kava', dur: 8, taken: 0.85, parry: 1.5 });
        pop(f, 'NUMB LIPS, CALM MIND', '#c9a86a');
        break;
      case 'nutmeg':
        addBuff(f, { id: 'nutmeg', dur: 14, delay: 6, dmg: 1.25, speed: 0.85 });
        pop(f, '...STILL NOTHING', '#a0522d');
        break;
      case 'spice':
        addBuff(f, { id: 'spice', dur: 7, taken: 0.55, dmg: 1.25, speed: 0.6 });
        pop(f, 'ZOMBIE MODE', '#9be15d');
        shake(G, 5);
        break;
    }

    // sounds
    if (SMOKELESS[id]) {
      sfx(SMOKELESS_SFX[id] || 'trip');
    } else if (LIT[id]) {
      sfx('lighter');
      const second = (id === 'bong' || id === 'bubbler') ? 'bubble' : 'inhale';
      later(0.18, () => sfx(second));
    } else {
      sfx('inhale');
    }

    // exhale after the hit (nothing to exhale for pills / tabs / buttons)
    f.stashItem = id;
    f.lastItem = id;
    f._exItem = id;
    f._exDelay = SMOKELESS[id] ? 0 : 0.5;
    f._exT = 0;
    f._exAcc = 0;

    // high
    const it = ITEMS[id];
    const gain = id === 'xanax' || id === 'booze' || id === 'vape' || id === 'cigar' || id === 'kava' || id === 'absinthe' ? 0 : clamp((it ? it.high : 25) + rand(-3, 3), id === 'adderall' ? 5 : id === 'whippets' ? 10 : 20, 40);
    f.high = Math.min(100, (f.high || 0) + gain);
    f._stashLast = clock;
    if (f.high >= 100) greenOut(f, G);
  }

  function tryUse(f, G) {
    G = gref(G);
    if (!f) return false;
    ensure(f);
    if (!f.onGround) return false;
    if (typeof f.hp === 'number' && f.hp <= 0) return false;
    let best = -1, bd = PICK_RADIUS + 0.001;
    for (let i = 0; i < pickups.length; i++) {
      const p = pickups[i];
      if (!p.landed) continue;
      const d = Math.abs(p.x - f.x);
      if (d <= bd) { bd = d; best = i; }
    }
    if (best < 0) return false;
    const p = pickups.splice(best, 1)[0];
    applyItem(f, p.id, G);
    return true;
  }

  function nearest(f) {
    if (!f || !pickups.length) return null;
    let best = null, bd = Infinity, fall = null, fd = Infinity;
    for (let i = 0; i < pickups.length; i++) {
      const p = pickups[i];
      const d = Math.abs(p.x - f.x);
      if (p.landed) { if (d < bd) { bd = d; best = p; } }
      else if (d < fd) { fd = d; fall = p; }
    }
    if (best) return { x: best.x, id: best.id, landed: true, dist: bd };
    if (fall) return { x: fall.x, id: fall.id, landed: false, dist: fd };
    return null;
  }

  function pop(f, text, color) {
    try { if (window.Combat && typeof window.Combat.pop === 'function') window.Combat.pop(f.x, f.y - 280, text, color); } catch (e) { /* ignore */ }
  }

  // multipliers Combat applies. size/atkSpeed/meterGain/foeTime multiply; dodge takes the best one
  function mods(f) {
    const m = { dmg: 1, taken: 1, speed: 1, size: 1, atkSpeed: 1, meterGain: 1, foeTime: 1, dodge: 0, kb: 1, steal: 0, parry: 1,
      selfTime: 1, noBlock: false };
    if (!f) return m;
    if (!Array.isArray(f.buffs)) { f.buffs = []; return m; }
    for (let i = 0; i < f.buffs.length; i++) {
      const b = f.buffs[i];
      if (!b) continue;
      if (b.delay && (b.t || 0) < b.delay) continue; // brownie: not kicked in yet
      if (typeof b.selfTime === 'number') m.selfTime *= b.selfTime;
      if (b.noBlock) m.noBlock = true;
      if (typeof b.dmg === 'number') m.dmg *= b.dmg;
      if (typeof b.taken === 'number') m.taken *= b.taken;
      if (typeof b.speed === 'number') m.speed *= b.speed;
      if (typeof b.size === 'number') m.size *= b.size;
      if (typeof b.atkSpeed === 'number') m.atkSpeed *= b.atkSpeed;
      if (typeof b.meterGain === 'number') m.meterGain *= b.meterGain;
      if (typeof b.foeTime === 'number') m.foeTime *= b.foeTime;
      if (typeof b.dodge === 'number') m.dodge = Math.max(m.dodge, b.dodge);
      if (typeof b.kb === 'number') m.kb *= b.kb;
      if (typeof b.steal === 'number') m.steal = Math.max(m.steal, b.steal);
      if (typeof b.parry === 'number') m.parry *= b.parry;
    }
    return m;
  }

  function endFatty(f) {
    if (typeof f._baseMaxHp === 'number') {
      f.maxHp = f._baseMaxHp;
      if (typeof f.hp === 'number') f.hp = Math.min(f.hp, f.maxHp);
      delete f._baseMaxHp;
    }
  }

  function tickFighter(f, dt, G) {
    ensure(f);
    const fighting = G && G.fightPhase === 'fight';

    // buffs + regen
    for (let i = f.buffs.length - 1; i >= 0; i--) {
      const b = f.buffs[i];
      if (!b) { f.buffs.splice(i, 1); continue; }
      b.t = (b.t || 0) + dt;
      if (b.delay && !b.kicked && b.t >= b.delay) { b.kicked = true; pop(f, b.id === 'nutmeg' ? 'OH NO. IT HIT.' : 'IT HIT.', b.id === 'nutmeg' ? '#a0522d' : '#c98a4b'); f.high = Math.min(99, (f.high || 0) + 20); shake(G, 4); }
      if (b.regen && fighting && typeof f.hp === 'number' && f.hp > 0 && !(b.delay && b.t < b.delay)) f.hp += b.regen * dt;
      if (!b.match && b.t >= (b.dur || 0)) {
        f.buffs.splice(i, 1);
        if (b.id === 'fatty') endFatty(f);
        if (b.id === 'coke' && !b.cheat) { addBuff(f, Object.assign({}, CRASH)); pop(f, 'CRASHING...', '#9aa3b0'); }
      }
    }
    if (hasBuff(f, 'ketamine') && f.stunT > 0 && !(f._blackT > 0)) f.stunT = 0;
    // spice: every so often you just... stop, staring at nothing
    if (hasBuff(f, 'spice') && fighting && !(f.stunT > 0) && Math.random() < dt * 0.35) { f.stunT = 0.6; pop(f, '...', '#9be15d'); }
    // drinks wear off one at a time; the blackout screen fades back in
    if (f.drinks > 0) { f._drinkT = (f._drinkT || 0) + dt; if (f._drinkT >= DRINK_FADE) { f.drinks--; f._drinkT = 0; } }
    if (f._blackT > 0) f._blackT = Math.max(0, f._blackT - dt);
    if (typeof f.maxHp === 'number' && typeof f.hp === 'number' && f.hp > f.maxHp) f.hp = f.maxHp;
    if (typeof f.meter === 'number') f.meter = clamp(f.meter, 0, 100);

    // high decay / greenout
    if (clock - f._stashLast > 3) f.high = Math.max(0, f.high - 6 * dt);
    if (f.high >= 100) greenOut(f, G);

    if (typeof f.x !== 'number' || typeof f.y !== 'number') return;
    const fc = f.facing || 1;

    // exhale sequence
    if (f._exDelay > 0) {
      f._exDelay -= dt;
      if (LIT[f._exItem] && Math.random() < dt * 14) {
        emit(mouthX(f) + fc * 22, mouthY(f) + 8, rand(-10, 10), rand(-45, -20),
          rand(0.8, 1.4), 6, rand(24, 40), 0.35, SMOKE);
      }
      if (f._exDelay <= 0) {
        const cfg = EX[f._exItem] || EX.joint;
        f._exT = cfg.dur;
        f._exAcc = 0;
        if (f.high > 60 && Math.random() < 0.45) {
          sfx('cough');
          puff(mouthX(f), mouthY(f), 6, cfg.color);
        }
      }
    } else if (f._exT > 0) {
      f._exT -= dt;
      const cfg = EX[f._exItem] || EX.joint;
      f._exAcc = (f._exAcc || 0) + dt * cfg.rate;
      const mx = mouthX(f), my = mouthY(f), fvx = (f.vx || 0) * 0.3;
      while (f._exAcc >= 1) {
        f._exAcc -= 1;
        emit(mx, my + rand(-4, 4),
          fc * rand(cfg.v * 0.55, cfg.v) + fvx, rand(-50, -5),
          rand(1.2, 2.2), rand(10, 18), rand(cfg.s * 0.6, cfg.s), rand(0.4, 0.65), cfg.color, 1.6, 20);
      }
    }

    // ambient head haze when very high
    if (f.high > 55 && Math.random() < dt * ((f.high - 55) / 45) * 3) {
      emit(f.x + rand(-18, 18), f.y - 232, rand(-12, 12), rand(-35, -20),
        rand(1.4, 2.2), 10, rand(40, 60), 0.22, GREEN_PUFF, 1, 12);
    }
  }

  // ---------------------------------------------------------------------------
  // Pickups
  // ---------------------------------------------------------------------------
  function hasBuff(f, id) {
    return !!(f && Array.isArray(f.buffs) && f.buffs.some((b) => b && b.id === id));
  }
  function pickId(G) {
    // no point dropping Adderall once both fighters are already locked in
    const skip = {};
    if (G && hasBuff(G.player, 'adderall') && hasBuff(G.enemy, 'adderall')) skip.adderall = 1;
    let tot = 0;
    for (let i = 0; i < ORDER.length; i++) if (!skip[ORDER[i]]) tot += WEIGHTS[ORDER[i]];
    let r = Math.random() * tot;
    for (let i = 0; i < ORDER.length; i++) {
      if (skip[ORDER[i]]) continue;
      r -= WEIGHTS[ORDER[i]];
      if (r <= 0) return ORDER[i];
    }
    return 'joint';
  }

  function spawnPickup(G) {
    const cx = (G.cam && typeof G.cam.x === 'number') ? G.cam.x : 0;
    const AW = G.ARENA_W || 2000;
    let x = clamp(rand(cx + 120, cx + 1160), 80, AW - 80);
    for (let tries = 0; tries < 6; tries++) {
      let ok = true;
      for (let i = 0; i < pickups.length; i++) if (Math.abs(pickups[i].x - x) < 140) ok = false;
      if (ok) break;
      x = clamp(rand(cx + 120, cx + 1160), 80, AW - 80);
    }
    const chute = Math.random() < 0.55;
    pickups.push({
      id: pickId(G), x: x, y: -70, vy: chute ? 60 : 0,
      rot: rand(-0.4, 0.4), vr: chute ? 0 : rand(-6, 6),
      chute: chute, chuteT: 0, landed: false, touched: false,
      life: PICK_LIFE, age: 0, landT: 0, seed: Math.random() * 10
    });
  }

  function updatePickups(dt, G) {
    const fy = floorY(G);
    for (let i = pickups.length - 1; i >= 0; i--) {
      const p = pickups[i];
      p.age += dt;
      if (p.chuteT > 0) p.chuteT = Math.max(0, p.chuteT - dt);
      if (!p.landed) {
        if (p.chute) {
          p.vy += (170 - p.vy) * Math.min(1, dt * 3);
          p.x += Math.sin(p.age * 2.2 + p.seed) * 30 * dt;
          p.rot = Math.sin(p.age * 2.2 + p.seed) * 0.25;
        } else {
          p.vy += 1500 * dt;
          p.rot += p.vr * dt;
        }
        p.y += p.vy * dt;
        if (p.y >= fy) {
          p.y = fy;
          if (!p.touched) {
            p.touched = true;
            sfx('drop');
            for (let k = 0; k < 5; k++) {
              emit(p.x + rand(-22, 22), fy - 4, rand(-60, 60), rand(-40, -10),
                rand(0.5, 0.9), 8, rand(26, 42), 0.35, DUST, 3, 0);
            }
          }
          if (p.chute) {
            p.chute = false;
            p.chuteT = 1.2;
            p.vy = -130;
            p.vr = rand(-2, 2);
          } else if (p.vy > 220) {
            p.vy = -p.vy * 0.42;
            p.vr *= 0.5;
          } else {
            p.landed = true;
            p.vy = 0;
            p.landT = 0;
          }
        }
      } else {
        p.landT += dt;
        p.life -= dt;
        p.rot *= 1 - Math.min(1, dt * 10);
        if (p.life <= 0) {
          puff(p.x, fy - 30, 5, SMOKE);
          pickups.splice(i, 1);
        }
      }
    }
  }

  function drawChute(c, S, it) {
    const cy = -S * 0.5 - 38;
    c.lineCap = 'round'; c.lineJoin = 'round';
    c.strokeStyle = 'rgba(235,235,235,0.85)';
    c.lineWidth = 1.3;
    line(c, -S * 0.28, -S * 0.36, -38, cy);
    line(c, S * 0.28, -S * 0.36, 38, cy);
    line(c, -S * 0.1, -S * 0.42, -13, cy);
    line(c, S * 0.1, -S * 0.42, 13, cy);
    c.beginPath();
    c.moveTo(-40, cy);
    c.bezierCurveTo(-40, cy - 34, 40, cy - 34, 40, cy);
    for (let i = 0; i < 4; i++) {
      const x0 = 40 - i * 20, x1 = x0 - 20;
      c.quadraticCurveTo((x0 + x1) / 2, cy - 7, x1, cy);
    }
    c.closePath();
    c.fillStyle = it.color;
    c.fill();
    c.strokeStyle = OL; c.lineWidth = 2.2; c.stroke();
    c.strokeStyle = 'rgba(0,0,0,0.3)'; c.lineWidth = 1.5;
    const gx = [-20, 0, 20];
    for (let i = 0; i < gx.length; i++) {
      c.beginPath(); c.moveTo(gx[i] * 0.3, cy - 25); c.quadraticCurveTo(gx[i] * 0.9, cy - 20, gx[i], cy - 3); c.stroke();
    }
    c.strokeStyle = 'rgba(255,255,255,0.6)'; c.lineWidth = 2;
    c.beginPath(); c.moveTo(-31, cy - 8); c.quadraticCurveTo(-27, cy - 21, -12, cy - 24); c.stroke();
  }

  // ---------------------------------------------------------------------------
  // Icon drawing (100x100 unit box centred at 0,0)
  // ---------------------------------------------------------------------------
  function line(c, x1, y1, x2, y2) { c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2, y2); c.stroke(); }
  function rr(c, x, y, w, h, r) {
    c.beginPath();
    c.moveTo(x + r, y);
    c.lineTo(x + w - r, y); c.quadraticCurveTo(x + w, y, x + w, y + r);
    c.lineTo(x + w, y + h - r); c.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
    c.lineTo(x + r, y + h); c.quadraticCurveTo(x, y + h, x, y + h - r);
    c.lineTo(x, y + r); c.quadraticCurveTo(x, y, x + r, y);
    c.closePath();
  }
  function glow(c, x, y, r, rgb, a) {
    const g = c.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, 'rgba(' + rgb + ',' + a + ')');
    g.addColorStop(1, 'rgba(' + rgb + ',0)');
    c.fillStyle = g;
    c.beginPath(); c.arc(x, y, r, 0, TAU); c.fill();
  }
  function tube(c, x1, y1, x2, y2, w, lw, col) {
    c.strokeStyle = OL; c.lineWidth = w + lw * 2; line(c, x1, y1, x2, y2);
    c.strokeStyle = col; c.lineWidth = w; line(c, x1, y1, x2, y2);
  }
  function wisp(c, x, y, t, lw) {
    const s = Math.sin(t * 2.3) * 4;
    c.strokeStyle = 'rgba(228,236,228,0.5)';
    c.lineWidth = lw * 0.75;
    c.beginPath();
    c.moveTo(x, y);
    c.bezierCurveTo(x + 6 + s, y - 8, x - 6 - s, y - 15, x + 2 + s * 0.5, y - 25);
    c.stroke();
  }
  function silverGrad(c, x0, x1) {
    const g = c.createLinearGradient(x0, 0, x1, 0);
    g.addColorStop(0, '#6f7884'); g.addColorStop(0.35, '#f1f4f8');
    g.addColorStop(0.7, '#a6afba'); g.addColorStop(1, '#58606b');
    return g;
  }

  // --- BONG ---
  function bongGlass(c) {
    c.beginPath();
    c.moveTo(-13, -49); c.lineTo(13, -49); c.lineTo(9, -41); c.lineTo(9, -2);
    c.lineTo(29, 36); c.quadraticCurveTo(33, 47, 22, 47);
    c.lineTo(-22, 47); c.quadraticCurveTo(-33, 47, -29, 36);
    c.lineTo(-9, -2); c.lineTo(-9, -41);
    c.closePath();
  }
  function drawBong(c, lw, t) {
    // downstem
    tube(c, -3, 33, -24, 5, 6, lw, '#8fcfc3');
    // glass
    bongGlass(c);
    const gg = c.createLinearGradient(-30, 0, 30, 0);
    gg.addColorStop(0, 'rgba(205,245,255,0.45)');
    gg.addColorStop(0.5, 'rgba(160,225,245,0.2)');
    gg.addColorStop(1, 'rgba(205,245,255,0.4)');
    c.fillStyle = gg; c.fill();
    // water
    c.save();
    bongGlass(c); c.clip();
    c.beginPath(); c.moveTo(-40, 50);
    for (let x = -40; x <= 40; x += 8) c.lineTo(x, 21 + Math.sin(x * 0.22 + t * 3) * 1.6);
    c.lineTo(40, 50); c.closePath();
    const wg = c.createLinearGradient(0, 20, 0, 48);
    wg.addColorStop(0, 'rgba(90,240,160,0.85)');
    wg.addColorStop(1, 'rgba(18,128,92,0.92)');
    c.fillStyle = wg; c.fill();
    c.strokeStyle = 'rgba(225,255,238,0.85)'; c.lineWidth = lw * 0.6;
    c.beginPath();
    for (let x = -40; x <= 40; x += 8) {
      const yy = 21 + Math.sin(x * 0.22 + t * 3) * 1.6;
      if (x === -40) c.moveTo(x, yy); else c.lineTo(x, yy);
    }
    c.stroke();
    c.strokeStyle = 'rgba(235,255,245,0.9)'; c.lineWidth = lw * 0.45;
    for (let i = 0; i < 4; i++) {
      const ph = (t * 0.9 + i * 0.27) % 1;
      const by = 43 - ph * 20;
      const bx = -4 + (i - 1.5) * 5 + Math.sin(t * 5 + i * 2) * 1.5;
      c.beginPath(); c.arc(bx, by, 1.6 + (i % 2) * 1.1, 0, TAU); c.stroke();
    }
    c.restore();
    // neck band
    c.fillStyle = '#39ff6a'; c.fillRect(-9, -33, 18, 5);
    c.strokeStyle = OL; c.lineWidth = lw * 0.6; c.strokeRect(-9, -33, 18, 5);
    // outline
    bongGlass(c); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // ice pinches
    c.lineWidth = lw * 0.8;
    line(c, -9, -17, -5, -15); line(c, 9, -17, 5, -15);
    // highlights
    c.strokeStyle = 'rgba(255,255,255,0.78)'; c.lineWidth = lw * 0.8;
    line(c, -5, -44, -5, -8);
    line(c, -23, 38, -12, 15);
    c.fillStyle = 'rgba(255,255,255,0.85)';
    c.beginPath(); c.arc(20, 38, 1.8, 0, TAU); c.fill();
    // bowl
    c.save();
    c.translate(-27, 2); c.rotate(-0.5);
    c.beginPath(); c.moveTo(-11, -8); c.lineTo(11, -8); c.lineTo(4, 5); c.lineTo(-4, 5); c.closePath();
    const bg = c.createLinearGradient(-11, 0, 11, 0);
    bg.addColorStop(0, '#eef1f5'); bg.addColorStop(1, '#7d8592');
    c.fillStyle = bg; c.fill();
    c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.beginPath(); c.ellipse(0, -8, 10, 5, 0, Math.PI, 0); c.closePath();
    c.fillStyle = '#5aa83a'; c.fill(); c.stroke();
    c.fillStyle = '#2f6e1f';
    c.beginPath(); c.arc(-4, -10, 1.4, 0, TAU); c.arc(3, -11, 1.2, 0, TAU); c.fill();
    c.restore();
  }

  // --- BUBBLER ---
  function drawBubbler(c, lw, t) {
    tube(c, 10, 0, 35, -33, 11, lw, '#86b6e4');
    c.beginPath(); c.ellipse(37, -36, 8, 5, -0.9, 0, TAU);
    c.fillStyle = '#a6cff3'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    tube(c, -16, -2, -24, -18, 10, lw, '#86b6e4');
    // foot
    c.beginPath(); c.ellipse(-4, 43, 17, 5, 0, 0, TAU);
    c.fillStyle = 'rgba(190,220,255,0.75)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // body
    const body = () => { c.beginPath(); c.arc(-4, 17, 26, 0, TAU); };
    body();
    const bg = c.createRadialGradient(-12, 6, 2, -4, 17, 26);
    bg.addColorStop(0, 'rgba(230,242,255,0.55)');
    bg.addColorStop(1, 'rgba(150,175,240,0.3)');
    c.fillStyle = bg; c.fill();
    // water
    c.save(); body(); c.clip();
    c.beginPath(); c.moveTo(-32, 48);
    for (let x = -32; x <= 24; x += 7) c.lineTo(x, 24 + Math.sin(x * 0.25 + t * 3.2) * 1.5);
    c.lineTo(24, 48); c.closePath();
    const wg = c.createLinearGradient(0, 22, 0, 44);
    wg.addColorStop(0, 'rgba(80,205,235,0.85)'); wg.addColorStop(1, 'rgba(22,108,170,0.92)');
    c.fillStyle = wg; c.fill();
    c.strokeStyle = 'rgba(235,250,255,0.9)'; c.lineWidth = lw * 0.45;
    for (let i = 0; i < 3; i++) {
      const ph = (t * 1.1 + i * 0.33) % 1;
      c.beginPath(); c.arc(-8 + i * 5 + Math.sin(t * 6 + i) * 1.2, 40 - ph * 15, 1.5 + (i % 2), 0, TAU); c.stroke();
    }
    c.restore();
    // fumed swirls
    c.lineWidth = lw * 0.9;
    c.strokeStyle = 'rgba(255,43,214,0.9)';
    c.beginPath(); c.arc(-4, 17, 19, -0.3, 0.9); c.stroke();
    c.beginPath(); c.arc(-4, 17, 19, 2.6, 3.4); c.stroke();
    c.strokeStyle = 'rgba(57,255,106,0.85)';
    c.beginPath(); c.arc(-4, 17, 12, 3.9, 5.0); c.stroke();
    body(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // highlights
    c.strokeStyle = 'rgba(255,255,255,0.8)'; c.lineWidth = lw * 0.8;
    c.beginPath(); c.arc(-4, 17, 20, 3.5, 4.4); c.stroke();
    c.lineWidth = lw * 0.6;
    line(c, 13, -7, 29, -29);
    // bowl cup
    c.save();
    c.translate(-26, -22); c.rotate(-0.45);
    c.beginPath(); c.moveTo(-12, -6); c.quadraticCurveTo(0, 15, 12, -6); c.closePath();
    const cg = c.createLinearGradient(-12, 0, 12, 0);
    cg.addColorStop(0, '#cfe6fb'); cg.addColorStop(1, '#6f9cc8');
    c.fillStyle = cg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.beginPath(); c.ellipse(0, -6, 11, 4.5, 0, Math.PI, 0); c.closePath();
    c.fillStyle = '#5aa83a'; c.fill(); c.stroke();
    c.restore();
  }

  // --- PIPE (glass spoon) ---
  function pipeShaft(c) {
    c.moveTo(-44, 2);
    c.quadraticCurveTo(-20, -4, 4, -12);
    c.lineTo(8, 24);
    c.quadraticCurveTo(-20, 20, -44, 15);
    c.quadraticCurveTo(-50, 8.5, -44, 2);
    c.closePath();
  }
  function pipeHead(c) {
    c.moveTo(46, 6);
    c.ellipse(18, 6, 28, 21, 0, 0, TAU);
    c.closePath();
  }
  function marble(c, x, y, r, col, lw) {
    c.beginPath(); c.arc(x, y, r, 0, TAU);
    c.fillStyle = col; c.fill();
    c.strokeStyle = OL; c.lineWidth = lw * 0.6; c.stroke();
    c.fillStyle = 'rgba(255,255,255,0.85)';
    c.beginPath(); c.arc(x - r * 0.35, y - r * 0.35, r * 0.35, 0, TAU); c.fill();
  }
  function drawPipe(c, lw, t) {
    c.save();
    c.rotate(-0.12);
    // outline pass (double width, fills cover the inner half -> union outline)
    c.strokeStyle = OL; c.lineWidth = lw * 2;
    c.beginPath(); pipeShaft(c); c.stroke();
    c.beginPath(); pipeHead(c); c.stroke();
    const g = c.createLinearGradient(0, -16, 0, 28);
    g.addColorStop(0, '#ffd27a'); g.addColorStop(0.55, '#f08a22'); g.addColorStop(1, '#b85310');
    c.fillStyle = g;
    c.beginPath(); pipeShaft(c); pipeHead(c); c.fill();
    // swirls
    c.save();
    c.beginPath(); pipeShaft(c); pipeHead(c); c.clip();
    c.lineWidth = lw * 1.2;
    c.strokeStyle = 'rgba(255,255,255,0.45)';
    c.beginPath(); c.moveTo(-42, 11); c.bezierCurveTo(-22, 1, -2, 19, 22, -6); c.stroke();
    c.strokeStyle = 'rgba(57,200,255,0.75)';
    c.beginPath(); c.moveTo(-4, 21); c.bezierCurveTo(10, 31, 30, 25, 46, 5); c.stroke();
    c.beginPath(); c.moveTo(-40, 15); c.bezierCurveTo(-30, 9, -20, 17, -8, 12); c.stroke();
    c.restore();
    // bowl
    c.beginPath(); c.ellipse(20, -5, 12, 6.5, 0, 0, TAU);
    c.fillStyle = '#2a160b'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.8; c.stroke();
    c.beginPath(); c.ellipse(20, -4.5, 9, 4.2, 0, 0, TAU);
    c.fillStyle = '#4f8f2a'; c.fill();
    const fl = 0.6 + 0.4 * Math.sin(t * 7);
    glow(c, 21, -5, 10, '255,120,40', 0.5 * fl);
    c.fillStyle = '#ff8a2a';
    c.beginPath(); c.arc(18, -5, 1.7, 0, TAU); c.arc(23.5, -4, 1.4, 0, TAU); c.fill();
    c.fillStyle = '#ffe08a';
    c.beginPath(); c.arc(21, -5.8, 1.1, 0, TAU); c.fill();
    // marbles
    marble(c, 0, 18, 4, '#39ff6a', lw);
    marble(c, 40, 15, 3.6, '#ff2bd6', lw);
    // highlights
    c.strokeStyle = 'rgba(255,255,255,0.78)'; c.lineWidth = lw * 0.8;
    c.beginPath(); c.ellipse(18, 6, 22, 15, 0, 3.6, 4.4); c.stroke();
    c.beginPath(); c.moveTo(-40, 4.5); c.quadraticCurveTo(-22, -1, -4, -7); c.stroke();
    wisp(c, 20, -12, t, lw);
    c.restore();
  }

  // --- JOINT ---
  function jointBody(c) {
    c.beginPath();
    c.moveTo(-48, -5.5); c.lineTo(36, -10.5); c.lineTo(36, 10.5); c.lineTo(-48, 5.5);
    c.quadraticCurveTo(-50.5, 0, -48, -5.5);
    c.closePath();
  }
  function drawJoint(c, lw, t) {
    const fl = 0.75 + 0.2 * Math.sin(t * 9) + 0.05 * Math.sin(t * 23);
    c.save();
    c.rotate(-0.6);
    jointBody(c);
    const pg = c.createLinearGradient(0, -10, 0, 10);
    pg.addColorStop(0, '#ffffff'); pg.addColorStop(0.5, '#f0e7d3'); pg.addColorStop(1, '#cdbf9f');
    c.fillStyle = pg; c.fill();
    // crutch + twist marks
    c.save();
    jointBody(c); c.clip();
    c.fillStyle = '#d8b27a'; c.fillRect(-52, -12, 14, 24);
    c.strokeStyle = 'rgba(120,80,30,0.7)'; c.lineWidth = lw * 0.5;
    c.beginPath(); c.moveTo(-49, -5); c.lineTo(-45, 0); c.lineTo(-49, 5); c.stroke();
    c.beginPath(); c.moveTo(-44, -5); c.lineTo(-40, 0); c.lineTo(-44, 5); c.stroke();
    c.strokeStyle = 'rgba(150,130,100,0.4)'; c.lineWidth = lw * 0.45;
    const xs = [-24, -8, 8, 22];
    for (let i = 0; i < xs.length; i++) {
      const hw = 5.5 + (xs[i] + 48) / 84 * 5;
      line(c, xs[i] - 3, -hw, xs[i] + 3, hw);
    }
    c.strokeStyle = 'rgba(120,100,70,0.25)';
    line(c, -36, 2, 34, 4);
    c.restore();
    c.strokeStyle = 'rgba(110,80,40,0.7)'; c.lineWidth = lw * 0.5;
    line(c, -38, -6, -38, 6);
    jointBody(c); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // glow, ash, cherry
    glow(c, 42, 0, 22, '255,130,40', 0.42 * fl);
    c.beginPath(); c.ellipse(38.5, 0, 4.5, 10.2, 0, 0, TAU);
    c.fillStyle = '#9a9a96'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.7; c.stroke();
    c.fillStyle = '#6d6d6a';
    c.beginPath(); c.arc(37.5, -4, 1.1, 0, TAU); c.arc(39.5, 3, 1.2, 0, TAU); c.fill();
    c.beginPath(); c.ellipse(42.5, 0, 3.6, 8, 0, 0, TAU);
    const cg = c.createRadialGradient(42, 0, 0, 42, 0, 9);
    cg.addColorStop(0, '#fff3b0'); cg.addColorStop(0.5, '#ff8a2a'); cg.addColorStop(1, '#d4300f');
    c.fillStyle = cg; c.fill();
    c.strokeStyle = 'rgba(70,14,0,0.85)'; c.lineWidth = lw * 0.5; c.stroke();
    c.restore();
    wisp(c, 37, -27, t, lw);
  }

  // --- CART ---
  function drawCart(c, lw, t) {
    const sg = silverGrad(c, -20, 20);
    // threaded base
    rr(c, -13, 34, 26, 14, 2);
    c.fillStyle = sg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(35,40,50,0.65)'; c.lineWidth = lw * 0.5;
    line(c, -12, 38.5, 12, 38.5); line(c, -12, 42, 12, 42); line(c, -12, 45.5, 12, 45.5);
    // glass window
    rr(c, -18, -21, 36, 50, 4);
    c.fillStyle = 'rgba(210,235,255,0.28)'; c.fill();
    c.save();
    rr(c, -18, -21, 36, 50, 4); c.clip();
    c.beginPath(); c.moveTo(-20, -12); c.quadraticCurveTo(0, -9, 20, -12); c.lineTo(20, 32); c.lineTo(-20, 32); c.closePath();
    const og = c.createLinearGradient(0, -12, 0, 30);
    og.addColorStop(0, 'rgba(255,215,102,0.96)'); og.addColorStop(0.5, 'rgba(240,160,32,0.96)');
    og.addColorStop(1, 'rgba(184,101,10,0.97)');
    c.fillStyle = og; c.fill();
    c.fillStyle = 'rgba(110,70,15,0.55)'; c.fillRect(-3.5, -21, 7, 52);
    c.fillStyle = 'rgba(255,240,200,0.5)'; c.fillRect(-2.5, -21, 1.6, 52);
    c.strokeStyle = 'rgba(255,250,230,0.9)'; c.lineWidth = lw * 0.45;
    const bph = (t * 0.15) % 1;
    c.beginPath(); c.arc(9, 24 - bph * 32, 2.8, 0, TAU); c.stroke();
    c.beginPath(); c.arc(-10, 20, 1.8, 0, TAU); c.stroke();
    c.restore();
    rr(c, -18, -21, 36, 50, 4); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(255,255,255,0.82)'; c.lineWidth = lw * 0.9;
    line(c, -13, -16, -13, 24);
    c.strokeStyle = 'rgba(255,255,255,0.45)'; c.lineWidth = lw * 0.6;
    line(c, 13, -16, 13, -4);
    // base ring
    rr(c, -19, 27, 38, 9, 2);
    c.fillStyle = sg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // collar
    rr(c, -20, -27, 40, 8, 2);
    c.fillStyle = sg; c.fill(); c.stroke();
    // gold mouthpiece
    c.beginPath();
    c.moveTo(-14, -27); c.lineTo(-10, -46); c.quadraticCurveTo(0, -50, 10, -46); c.lineTo(14, -27);
    c.closePath();
    const gg = c.createLinearGradient(-14, 0, 14, 0);
    gg.addColorStop(0, '#7a5510'); gg.addColorStop(0.35, '#ffe58f');
    gg.addColorStop(0.7, '#d9a52e'); gg.addColorStop(1, '#80590f');
    c.fillStyle = gg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.beginPath(); c.ellipse(0, -46.3, 4, 1.5, 0, 0, TAU); c.fillStyle = '#3a2806'; c.fill();
    c.strokeStyle = 'rgba(255,255,255,0.75)'; c.lineWidth = lw * 0.7;
    line(c, -8, -30, -5.5, -42);
  }

  // --- VAPE (pen with LED) ---
  function drawVape(c, lw, t) {
    const pulse = 0.6 + 0.4 * Math.sin(t * 4);
    c.save();
    c.rotate(0.42);
    // battery body
    rr(c, -13, -13, 26, 60, 6);
    const bg = c.createLinearGradient(-13, 0, 13, 0);
    bg.addColorStop(0, '#5c0a4b'); bg.addColorStop(0.3, '#ff5fe0');
    bg.addColorStop(0.65, '#c21aa6'); bg.addColorStop(1, '#4a0a3e');
    c.fillStyle = bg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // LED ring
    glow(c, 0, 39, 18, '80,255,240', 0.35 * pulse);
    c.fillStyle = 'rgba(120,255,245,' + (0.55 + 0.45 * pulse).toFixed(3) + ')';
    c.fillRect(-12.5, 37, 25, 3.6);
    c.strokeStyle = 'rgba(18,21,28,0.8)'; c.lineWidth = lw * 0.4;
    line(c, -12.5, 37, 12.5, 37); line(c, -12.5, 40.6, 12.5, 40.6);
    // button LED
    glow(c, 0, 6, 13, '57,255,106', 0.5 * pulse);
    c.beginPath(); c.arc(0, 6, 5.5, 0, TAU);
    c.fillStyle = '#2a0f24'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.7; c.stroke();
    c.beginPath(); c.arc(0, 6, 3, 0, TAU); c.fillStyle = '#b6ffcb'; c.fill();
    // body highlight
    c.strokeStyle = 'rgba(255,255,255,0.55)'; c.lineWidth = lw * 0.9;
    line(c, -7, -8, -7, 0); line(c, -7, 12, -7, 32);
    // tank
    rr(c, -11, -33, 22, 21, 3);
    c.fillStyle = 'rgba(210,240,255,0.3)'; c.fill();
    c.save();
    rr(c, -11, -33, 22, 21, 3); c.clip();
    const lg = c.createLinearGradient(0, -27, 0, -12);
    lg.addColorStop(0, 'rgba(90,215,255,0.95)'); lg.addColorStop(1, 'rgba(31,111,235,0.95)');
    c.fillStyle = lg;
    c.beginPath(); c.moveTo(-12, -26 + Math.sin(t * 2) * 0.8); c.lineTo(12, -26 - Math.sin(t * 2) * 0.8);
    c.lineTo(12, -11); c.lineTo(-12, -11); c.closePath(); c.fill();
    c.fillStyle = 'rgba(30,40,60,0.6)'; c.fillRect(-2, -33, 4, 22);
    c.restore();
    rr(c, -11, -33, 22, 21, 3); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(255,255,255,0.8)'; c.lineWidth = lw * 0.7;
    line(c, -7, -30, -7, -15);
    // caps
    const sg = silverGrad(c, -13, 13);
    rr(c, -12.5, -36, 25, 5, 1.5); c.fillStyle = sg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.8; c.stroke();
    rr(c, -12.5, -15, 25, 4, 1.5); c.fillStyle = sg; c.fill(); c.stroke();
    // drip tip
    c.beginPath();
    c.moveTo(-7, -36); c.lineTo(-5, -47); c.quadraticCurveTo(0, -49, 5, -47); c.lineTo(7, -36);
    c.closePath();
    const dg = c.createLinearGradient(-7, 0, 7, 0);
    dg.addColorStop(0, '#0d0f14'); dg.addColorStop(0.4, '#4a5060'); dg.addColorStop(1, '#14161d');
    c.fillStyle = dg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.restore();
  }

  // --- SNOOP'S FATTIEST FATTY (a giant cone blunt with a gold band and a glowing cherry) ---
  function drawFatty(c, lw, t) {
    c.save();
    c.rotate(-0.55);
    // cone body: wide lit end on the right, narrow mouth end on the left
    c.beginPath();
    c.moveTo(-50, -8); c.lineTo(36, -19); c.quadraticCurveTo(46, 0, 36, 19); c.lineTo(-50, 8); c.quadraticCurveTo(-54, 0, -50, -8);
    c.closePath();
    const bg = c.createLinearGradient(0, -19, 0, 19);
    bg.addColorStop(0, '#9a6a3a'); bg.addColorStop(0.35, '#c99a5e'); bg.addColorStop(0.7, '#7a4f27'); bg.addColorStop(1, '#4e3016');
    c.fillStyle = bg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    // leaf wrap seams
    c.strokeStyle = 'rgba(60,34,12,0.7)'; c.lineWidth = lw * 0.5;
    for (let i = 0; i < 4; i++) { const x = -34 + i * 18; line(c, x, -10 - i * 2.3, x + 10, 9 + i * 2.3); }
    // gold band
    c.beginPath(); c.moveTo(-34, -10.5); c.lineTo(-24, -12); c.lineTo(-24, 12); c.lineTo(-34, 10.5); c.closePath();
    const gb = c.createLinearGradient(0, -12, 0, 12);
    gb.addColorStop(0, '#fff3a6'); gb.addColorStop(0.5, '#f5c400'); gb.addColorStop(1, '#9a7400');
    c.fillStyle = gb; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.7; c.stroke();
    // cherry
    const pulse = 0.65 + 0.35 * Math.sin(t * 6);
    glow(c, 42, 0, 30, '255,120,40', 0.55 * pulse);
    c.beginPath(); c.ellipse(41, 0, 6, 17, 0, 0, TAU);
    c.fillStyle = 'rgb(255,' + (110 + 60 * pulse | 0) + ',40)'; c.fill(); c.strokeStyle = '#3a2a22'; c.lineWidth = lw * 0.7; c.stroke();
    c.fillStyle = 'rgba(80,80,80,0.8)'; c.beginPath(); c.ellipse(43, -9, 3, 6, 0, 0, TAU); c.fill(); // ash
    // highlight
    c.strokeStyle = 'rgba(255,255,255,0.45)'; c.lineWidth = lw * 0.8; line(c, -18, -11, 26, -16);
    c.restore();
    wisp(c, 26, -40, t, lw);
  }

  // --- ACID (a perforated blotter tab with a swirling sun) ---
  function drawAcid(c, lw, t) {
    c.save();
    c.rotate(0.18 + Math.sin(t * 1.5) * 0.06);
    rr(c, -34, -34, 68, 68, 4);
    c.fillStyle = '#fbf6ea'; c.fill();
    c.save(); rr(c, -34, -34, 68, 68, 4); c.clip();
    const hues = 7;
    for (let i = hues; i > 0; i--) {
      c.beginPath(); c.arc(0, 0, i * 7.5, 0, TAU);
      c.fillStyle = 'hsl(' + (((t * 90) + i * 50) % 360 | 0) + ',90%,62%)'; c.fill();
    }
    c.strokeStyle = 'rgba(255,255,255,0.85)'; c.lineWidth = lw * 0.8;
    for (let i = 0; i < 6; i++) { // sun rays spiral
      const a = t * 1.2 + (i / 6) * TAU;
      c.beginPath(); c.moveTo(Math.cos(a) * 8, Math.sin(a) * 8);
      c.quadraticCurveTo(Math.cos(a + 0.6) * 22, Math.sin(a + 0.6) * 22, Math.cos(a + 0.3) * 40, Math.sin(a + 0.3) * 40); c.stroke();
    }
    c.beginPath(); c.arc(0, 0, 9, 0, TAU); c.fillStyle = '#fff6a0'; c.fill();
    c.restore();
    // perforations
    c.fillStyle = 'rgba(18,21,28,0.55)';
    for (let i = -28; i <= 28; i += 8) {
      c.beginPath(); c.arc(i, -34, 1.6, 0, TAU); c.arc(i, 34, 1.6, 0, TAU); c.fill();
      c.beginPath(); c.arc(-34, i, 1.6, 0, TAU); c.arc(34, i, 1.6, 0, TAU); c.fill();
    }
    rr(c, -34, -34, 68, 68, 4); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.restore();
  }

  // --- SHROOMS (two little caps) ---
  function mushroom(c, x, y, s, lw, hue) {
    c.save(); c.translate(x, y); c.scale(s, s);
    c.beginPath(); // stem
    c.moveTo(-7, -4); c.quadraticCurveTo(-10, 20, -8, 30); c.lineTo(8, 30); c.quadraticCurveTo(10, 20, 7, -4); c.closePath();
    const sg = c.createLinearGradient(-9, 0, 9, 0);
    sg.addColorStop(0, '#d8cbb0'); sg.addColorStop(0.5, '#fbf4e2'); sg.addColorStop(1, '#bfae8a');
    c.fillStyle = sg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.beginPath(); // cap
    c.moveTo(-30, 0); c.quadraticCurveTo(-28, -30, 0, -32); c.quadraticCurveTo(28, -30, 30, 0);
    c.quadraticCurveTo(0, 8, -30, 0); c.closePath();
    const cg = c.createRadialGradient(-8, -22, 2, 0, -12, 34);
    cg.addColorStop(0, hue[0]); cg.addColorStop(0.6, hue[1]); cg.addColorStop(1, hue[2]);
    c.fillStyle = cg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = 'rgba(255,248,230,0.92)';
    [[-14, -14, 4.5], [2, -22, 4], [15, -10, 5], [-2, -8, 3]].forEach((d) => { c.beginPath(); c.arc(d[0], d[1], d[2], 0, TAU); c.fill(); });
    c.restore();
  }
  function drawShrooms(c, lw, t) {
    glow(c, 0, -4, 52, '197,139,255', 0.35 + 0.15 * Math.sin(t * 3));
    mushroom(c, 16, 6, 0.95, lw / 0.95, ['#e2b8ff', '#9a5ce0', '#5b2b94']);
    mushroom(c, -14, -8 + Math.sin(t * 2.5) * 1.5, 1.15, lw / 1.15, ['#f3d49a', '#c9913d', '#7a4f1d']);
  }

  // --- PEYOTE (a ribbed blue-green cactus button with a pink flower) ---
  function drawPeyote(c, lw, t) {
    glow(c, 0, 0, 50, '255,162,77', 0.3 + 0.12 * Math.sin(t * 2.4));
    c.beginPath(); c.ellipse(0, 6, 40, 30, 0, 0, TAU);
    const bg = c.createRadialGradient(-10, -6, 4, 0, 6, 44);
    bg.addColorStop(0, '#b6e6c8'); bg.addColorStop(0.6, '#5fa79a'); bg.addColorStop(1, '#2f6a66');
    c.fillStyle = bg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(30,70,66,0.75)'; c.lineWidth = lw * 0.6; // ribs
    for (let i = -2; i <= 2; i++) { c.beginPath(); c.moveTo(i * 3, -18); c.quadraticCurveTo(i * 17, 4, i * 12, 34); c.stroke(); }
    c.fillStyle = '#f6f1e2'; // woolly tufts
    [[-22, 0], [-8, -6], [8, -6], [22, 0], [-14, 16], [14, 16]].forEach((p) => { c.beginPath(); c.arc(p[0], p[1], 3, 0, TAU); c.fill(); });
    for (let i = 0; i < 6; i++) { // flower
      const a = (i / 6) * TAU + t * 0.4;
      c.beginPath(); c.ellipse(Math.cos(a) * 8, -22 + Math.sin(a) * 5, 7, 4, a, 0, TAU);
      c.fillStyle = '#ff8fc8'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.5; c.stroke();
    }
    c.beginPath(); c.arc(0, -22, 4, 0, TAU); c.fillStyle = '#ffd34d'; c.fill();
  }

  // --- ADDERALL (an orange capsule and a round tablet) ---
  function drawAdderall(c, lw, t) {
    // round tablet behind
    c.beginPath(); c.arc(-16, 14, 20, 0, TAU);
    const tg = c.createRadialGradient(-22, 8, 2, -16, 14, 22);
    tg.addColorStop(0, '#ffd0a0'); tg.addColorStop(1, '#f0832a');
    c.fillStyle = tg; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(120,50,0,0.6)'; c.lineWidth = lw * 0.6; line(c, -30, 14, -2, 14); // score line
    // capsule
    c.save();
    c.translate(10, -8); c.rotate(-0.6 + Math.sin(t * 2) * 0.05);
    c.save();
    rr(c, -34, -13, 68, 26, 13); c.clip();
    c.fillStyle = '#ff8c1a'; c.fillRect(-34, -13, 34, 26);
    c.fillStyle = '#ffd9a8'; c.fillRect(0, -13, 34, 26);
    c.fillStyle = 'rgba(255,255,255,0.45)'; c.fillRect(-30, -9, 60, 5);
    c.fillStyle = 'rgba(0,0,0,0.15)'; c.fillRect(-34, 6, 68, 7);
    c.restore();
    rr(c, -34, -13, 68, 26, 13); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    line(c, 0, -13, 0, 13);
    c.restore();
  }

  function drawCoke(c, lw, t) {
    // zip baggie of white powder
    c.save(); c.rotate(-0.12 + Math.sin(t * 2) * 0.04);
    rr(c, -30, -34, 60, 72, 8);
    c.fillStyle = 'rgba(220,235,255,0.35)'; c.fill();
    c.save(); rr(c, -30, -34, 60, 72, 8); c.clip();
    c.fillStyle = '#f7f9ff'; c.beginPath(); c.moveTo(-30, 38); c.lineTo(-30, 6); c.quadraticCurveTo(0, -6, 30, 8); c.lineTo(30, 38); c.closePath(); c.fill();
    c.fillStyle = 'rgba(160,180,210,0.5)'; for (let i = 0; i < 6; i++) c.fillRect(-22 + i * 8, 14 + (i % 3) * 7, 3, 3);
    c.fillStyle = 'rgba(255,255,255,0.6)'; c.fillRect(-24, -28, 7, 50);
    c.restore();
    rr(c, -30, -34, 60, 72, 8); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#ff4d5e'; c.fillRect(-30, -26, 60, 6); c.strokeRect(-30, -26, 60, 6);
    c.restore();
  }
  function drawKetamine(c, lw, t) {
    // little glass vial with a pale blue label
    c.save(); c.rotate(0.25);
    rr(c, -16, -40, 32, 80, 10);
    c.fillStyle = 'rgba(200,230,255,0.35)'; c.fill();
    c.save(); rr(c, -16, -40, 32, 80, 10); c.clip();
    c.fillStyle = '#e6f4ff'; c.fillRect(-16, 10 + Math.sin(t * 3) * 2, 32, 40);
    c.fillStyle = '#8fd3ff'; c.fillRect(-16, -14, 32, 22);
    c.restore();
    rr(c, -16, -40, 32, 80, 10); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#2d3748'; rr(c, -18, -50, 36, 14, 4); c.fill(); c.stroke();
    c.fillStyle = OL; c.font = 'bold 20px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('K', 0, -2);
    c.restore();
  }
  function drawDmt(c, lw, t) {
    // glowing hex crystal with an eye in it
    c.save(); c.rotate(t * 0.6);
    const g = c.createRadialGradient(0, 0, 4, 0, 0, 42);
    g.addColorStop(0, '#f1e6ff'); g.addColorStop(0.5, '#a678ff'); g.addColorStop(1, '#4b1fb0');
    c.beginPath(); for (let i = 0; i < 6; i++) { const a = i * Math.PI / 3; c[i ? 'lineTo' : 'moveTo'](Math.cos(a) * 40, Math.sin(a) * 40); } c.closePath();
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(255,255,255,0.75)'; c.lineWidth = lw * 0.5;
    c.beginPath(); for (let i = 0; i < 3; i++) { const a = i * 2 * Math.PI / 3 - Math.PI / 2; c[i ? 'lineTo' : 'moveTo'](Math.cos(a) * 30, Math.sin(a) * 30); } c.closePath(); c.stroke();
    c.beginPath(); for (let i = 0; i < 3; i++) { const a = i * 2 * Math.PI / 3 + Math.PI / 2; c[i ? 'lineTo' : 'moveTo'](Math.cos(a) * 30, Math.sin(a) * 30); } c.closePath(); c.stroke();
    c.restore();
    c.fillStyle = '#ffffff'; c.beginPath(); c.ellipse(0, 0, 13, 8, 0, 0, TAU); c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.7; c.stroke();
    c.fillStyle = '#2a0f66'; c.beginPath(); c.arc(Math.sin(t * 2) * 4, 0, 5, 0, TAU); c.fill();
  }
  function drawMolly(c, lw, t) {
    // pink pressed pill with a heart stamp
    const s = 1 + Math.sin(t * 6) * 0.04;
    c.save(); c.scale(s, s);
    c.beginPath(); c.arc(0, 0, 36, 0, TAU);
    const g = c.createRadialGradient(-10, -12, 4, 0, 0, 38);
    g.addColorStop(0, '#ffd1e6'); g.addColorStop(1, '#ff5ca8');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = 'rgba(160,20,90,0.55)';
    c.beginPath(); c.moveTo(0, 16); c.bezierCurveTo(-26, -2, -14, -24, 0, -10); c.bezierCurveTo(14, -24, 26, -2, 0, 16); c.fill();
    c.restore();
  }
  function drawWhippets(c, lw, t) {
    // balloon + a silver charger
    const bob = Math.sin(t * 2.5) * 3;
    c.beginPath(); c.ellipse(10, -16 + bob, 26, 30, 0.2, 0, TAU);
    const g = c.createRadialGradient(2, -26 + bob, 3, 10, -16 + bob, 32);
    g.addColorStop(0, '#ffffff'); g.addColorStop(1, '#7fb4ff');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = OL; c.lineWidth = lw * 0.6; c.beginPath(); c.moveTo(4, 13 + bob); c.quadraticCurveTo(-6, 26, 2, 40); c.stroke();
    c.save(); c.translate(-22, 22); c.rotate(-0.5);
    rr(c, -10, -22, 20, 44, 10);
    const m = c.createLinearGradient(-10, 0, 10, 0);
    m.addColorStop(0, '#8a96a6'); m.addColorStop(0.45, '#f4f7fb'); m.addColorStop(1, '#6d7887');
    c.fillStyle = m; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#5b6575'; c.fillRect(-4, -28, 8, 8);
    c.restore();
  }
  function drawXanax(c, lw, t) {
    // a scored "bar"
    c.save(); c.rotate(-0.35 + Math.sin(t * 1.5) * 0.03);
    rr(c, -44, -13, 88, 26, 12);
    const g = c.createLinearGradient(0, -13, 0, 13);
    g.addColorStop(0, '#fffaf0'); g.addColorStop(1, '#e7d9a6');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(110,90,40,0.6)'; c.lineWidth = lw * 0.6;
    for (let i = -1; i <= 1; i++) line(c, i * 22, -10, i * 22, 10);
    c.restore();
  }

  function drawBrownie(c, lw, t) {
    c.save(); c.rotate(-0.08);
    c.fillStyle = '#5a3418'; rr(c, -38, -16, 76, 44, 6); c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#7a4a24'; rr(c, -38, -26, 76, 18, 6); c.fill(); c.stroke();
    c.fillStyle = 'rgba(255,255,255,0.18)'; c.fillRect(-30, -22, 40, 4);
    c.fillStyle = '#3a200c'; for (let i = 0; i < 5; i++) { c.beginPath(); c.arc(-26 + i * 13, 4 + (i % 2) * 10, 3.2, 0, TAU); c.fill(); }
    c.fillStyle = '#39ff6a'; c.globalAlpha = 0.6 + 0.4 * Math.sin(t * 3);
    c.beginPath(); c.moveTo(22, -44); c.lineTo(28, -34); c.lineTo(16, -34); c.closePath(); c.fill();
    c.restore();
  }
  function drawLean(c, lw, t) {
    // white foam cup with purple drank
    c.beginPath(); c.moveTo(-28, -38); c.lineTo(28, -38); c.lineTo(20, 40); c.lineTo(-20, 40); c.closePath();
    c.fillStyle = '#f4f4f6'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#b04dff'; c.beginPath(); c.ellipse(0, -36, 26, 6, 0, 0, TAU); c.fill(); c.stroke();
    c.fillStyle = 'rgba(176,77,255,0.85)'; c.beginPath(); c.arc(-12, -30 + ((t * 18) % 40), 4, 0, TAU); c.fill();
    c.strokeStyle = 'rgba(0,0,0,0.12)'; c.lineWidth = lw * 0.6; line(c, -24, -10, 24, -10);
    c.strokeStyle = '#ff2bd6'; c.lineWidth = lw * 0.9; line(c, 8, -38, 22, -60);
  }
  function drawSalvia(c, lw, t) {
    // leafy sprig, slowly folding
    c.save(); c.scale(Math.cos(t * 1.4) * 0.25 + 0.85, 1);
    for (let i = 0; i < 5; i++) {
      const a = -1.2 + i * 0.6, x = Math.cos(a) * 22, y = Math.sin(a) * 22 - 6;
      c.save(); c.translate(x, y); c.rotate(a + Math.PI / 2);
      c.beginPath(); c.ellipse(0, -14, 10, 20, 0, 0, TAU);
      c.fillStyle = i % 2 ? '#3fd99a' : '#2bb37c'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.8; c.stroke();
      c.strokeStyle = 'rgba(0,60,30,0.5)'; c.lineWidth = lw * 0.4; line(c, 0, -30, 0, 4);
      c.restore();
    }
    c.strokeStyle = '#1f6b47'; c.lineWidth = lw; line(c, 0, 6, 0, 44);
    c.restore();
  }
  function drawAyahuasca(c, lw, t) {
    // clay bowl of brown brew with a vine curling out
    c.beginPath(); c.moveTo(-40, -6); c.quadraticCurveTo(0, 50, 40, -6); c.closePath();
    c.fillStyle = '#b5602c'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#4a2a12'; c.beginPath(); c.ellipse(0, -6, 40, 9, 0, 0, TAU); c.fill(); c.stroke();
    c.strokeStyle = '#4caf50'; c.lineWidth = lw * 1.1;
    c.beginPath(); c.moveTo(10, -8); c.bezierCurveTo(30, -40, -10, -40, 6, -58 + Math.sin(t * 2) * 3); c.stroke();
    c.fillStyle = '#6fd46f'; c.beginPath(); c.ellipse(20, -34, 8, 4, 0.6, 0, TAU); c.fill(); c.beginPath(); c.ellipse(-2, -46, 7, 4, -0.5, 0, TAU); c.fill();
  }
  function drawPoppers(c, lw, t) {
    // small brown bottle with a red label
    const s = 1 + Math.max(0, Math.sin(t * 8)) * 0.06;
    c.save(); c.scale(s, s);
    rr(c, -20, -24, 40, 62, 8); c.fillStyle = '#6b3a16'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#ff3b3b'; c.fillRect(-20, -6, 40, 26); c.strokeRect(-20, -6, 40, 26);
    c.fillStyle = '#fff'; c.font = 'bold 13px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('RUSH', 0, 7);
    c.fillStyle = '#d9d9d9'; rr(c, -14, -40, 28, 16, 4); c.fill(); c.stroke();
    c.restore();
  }
  function drawBathsalts(c, lw, t) {
    // a jar of orange "bath salts" with a skull-free warning label
    rr(c, -30, -30, 60, 70, 10); c.fillStyle = 'rgba(255,220,190,0.35)'; c.fill();
    c.save(); rr(c, -30, -30, 60, 70, 10); c.clip();
    c.fillStyle = '#ff8a2a'; c.fillRect(-30, 0, 60, 40);
    c.fillStyle = '#ffd0a0'; for (let i = 0; i < 9; i++) c.fillRect(-26 + (i * 13) % 52, 4 + ((i * 7) % 30), 5, 5);
    c.restore();
    rr(c, -30, -30, 60, 70, 10); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#2b2f38'; rr(c, -32, -42, 64, 14, 4); c.fill(); c.stroke();
    c.fillStyle = '#ffe14d'; c.fillRect(-18, -22, 36, 16); c.fillStyle = OL; c.font = 'bold 12px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText(Math.sin(t * 9) > 0 ? '!!' : '!?', 0, -14);
  }

  function drawBooze(c, lw, t) {
    // squat amber whiskey bottle with a cork and a sloshing level
    c.save(); c.rotate(Math.sin(t * 2.2) * 0.08);
    c.beginPath(); c.moveTo(-26, -4); c.quadraticCurveTo(-26, -20, -10, -26); c.lineTo(-10, -44); c.lineTo(10, -44); c.lineTo(10, -26);
    c.quadraticCurveTo(26, -20, 26, -4); c.lineTo(26, 36); c.quadraticCurveTo(26, 42, 20, 42); c.lineTo(-20, 42); c.quadraticCurveTo(-26, 42, -26, 36); c.closePath();
    c.fillStyle = 'rgba(255,236,200,0.35)'; c.fill();
    c.save(); c.clip();
    const lv = 2 + Math.sin(t * 3) * 3;
    c.fillStyle = '#c8841a'; c.beginPath(); c.moveTo(-30, lv); c.quadraticCurveTo(0, lv + Math.sin(t * 4) * 5, 30, lv); c.lineTo(30, 50); c.lineTo(-30, 50); c.closePath(); c.fill();
    c.restore();
    c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#f2e6c8'; c.fillRect(-20, 8, 40, 20); c.strokeRect(-20, 8, 40, 20);
    c.fillStyle = OL; c.font = 'bold 11px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('XXX', 0, 18);
    c.fillStyle = '#8a5a2b'; rr(c, -8, -56, 16, 14, 3); c.fill(); c.stroke();
    c.fillStyle = 'rgba(255,255,255,0.35)'; c.fillRect(-20, -14, 5, 44);
    c.restore();
  }

  function drawAbsinthe(c, lw, t) {
    // tall green bottle with a tiny fairy on the label and a sugar spoon
    c.save(); c.rotate(Math.sin(t * 1.8) * 0.05);
    c.beginPath(); c.moveTo(-18, -10); c.quadraticCurveTo(-18, -26, -8, -30); c.lineTo(-8, -50); c.lineTo(8, -50); c.lineTo(8, -30);
    c.quadraticCurveTo(18, -26, 18, -10); c.lineTo(18, 40); c.lineTo(-18, 40); c.closePath();
    const g = c.createLinearGradient(-18, 0, 18, 0); g.addColorStop(0, '#2fae2a'); g.addColorStop(0.5, '#8dff5c'); g.addColorStop(1, '#2a8f26');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#fff4cf'; c.fillRect(-14, 2, 28, 26); c.strokeRect(-14, 2, 28, 26);
    const fx = Math.sin(t * 3) * 3;
    c.fillStyle = '#39c43a'; c.beginPath(); c.arc(fx, 12, 4, 0, TAU); c.fill();
    c.fillStyle = 'rgba(120,255,120,0.7)'; c.beginPath(); c.ellipse(fx - 6, 9, 6, 3, -0.6 + Math.sin(t * 20) * 0.3, 0, TAU); c.ellipse(fx + 6, 9, 6, 3, 0.6 - Math.sin(t * 20) * 0.3, 0, TAU); c.fill();
    c.fillStyle = '#7a4a24'; rr(c, -7, -60, 14, 12, 3); c.fill(); c.stroke();
    c.restore();
    c.save(); c.translate(26, -18); c.rotate(0.5); c.fillStyle = '#c9ced6'; c.fillRect(-4, -4, 26, 8); c.strokeStyle = OL; c.lineWidth = lw * 0.6; c.strokeRect(-4, -4, 26, 8);
    c.fillStyle = '#ffffff'; c.fillRect(4, -9, 10, 7); c.strokeRect(4, -9, 10, 7); c.restore();
  }
  function drawDabs(c, lw, t) {
    // glass rig with a quartz banger and a little torch flame
    c.beginPath(); c.ellipse(-6, 22, 26, 20, 0, 0, TAU);
    c.fillStyle = 'rgba(190,235,255,0.45)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = 'rgba(80,170,230,0.45)'; c.beginPath(); c.ellipse(-6, 30, 22, 9, 0, 0, TAU); c.fill();
    c.fillStyle = 'rgba(190,235,255,0.45)'; rr(c, -14, -46, 16, 52, 6); c.fill(); c.stroke();
    c.beginPath(); c.moveTo(12, 14); c.lineTo(30, -2); c.strokeStyle = OL; c.lineWidth = lw * 1.8; c.stroke();
    c.strokeStyle = '#e8f4ff'; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#f2f7fb'; rr(c, 24, -14, 16, 14, 4); c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.8; c.stroke();
    c.fillStyle = '#ffcf33'; c.beginPath(); c.arc(32, -9, 4, 0, TAU); c.fill(); // the wax
    const fl = 0.8 + 0.2 * Math.sin(t * 30);
    c.fillStyle = 'rgba(80,160,255,0.85)'; c.beginPath(); c.moveTo(46, -2); c.quadraticCurveTo(54, -12 * fl, 46, -26 * fl); c.quadraticCurveTo(40, -12, 46, -2); c.fill();
    c.fillStyle = '#d9a640'; c.beginPath(); c.arc(-4, -32, 3, 0, TAU); c.fill();
  }
  function drawCigar(c, lw, t) {
    c.save(); c.rotate(-0.3);
    rr(c, -46, -9, 86, 18, 9); const g = c.createLinearGradient(0, -9, 0, 9); g.addColorStop(0, '#c08a58'); g.addColorStop(1, '#6e4524');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#d4202b'; c.fillRect(-26, -9, 14, 18); c.strokeRect(-26, -9, 14, 18);
    c.fillStyle = '#ffd34d'; c.fillRect(-22, -3, 6, 6);
    c.fillStyle = '#8f8f8f'; c.fillRect(38, -8, 6, 16);
    c.fillStyle = 'rgba(255,110,40,' + (0.6 + 0.4 * Math.sin(t * 8)) + ')'; c.fillRect(42, -7, 4, 14);
    c.restore();
    c.fillStyle = 'rgba(220,220,220,0.5)'; c.beginPath(); c.arc(38 + Math.sin(t * 2) * 4, -32 - ((t * 20) % 16), 6, 0, TAU); c.fill();
  }
  function draw2cb(c, lw, t) {
    // pink pill with a rainbow ring around it
    c.save(); c.rotate(t * 0.8);
    for (let i = 0; i < 12; i++) { c.fillStyle = 'hsl(' + (i * 30) + ',95%,62%)'; c.beginPath(); c.arc(0, 0, 44, i * TAU / 12, (i + 1) * TAU / 12); c.lineTo(0, 0); c.fill(); }
    c.restore();
    c.beginPath(); c.arc(0, 0, 32, 0, TAU); const g = c.createRadialGradient(-8, -10, 3, 0, 0, 34); g.addColorStop(0, '#ffe3f5'); g.addColorStop(1, '#ff7fd0');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = 'rgba(150,20,110,0.6)'; c.font = 'bold 20px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('2C', 0, 1);
  }
  function drawToad(c, lw, t) {
    // a very calm toad on a white glow (the stuff is usually synthetic these days)
    const g = c.createRadialGradient(0, 0, 6, 0, 0, 50); g.addColorStop(0, 'rgba(255,255,255,0.95)'); g.addColorStop(1, 'rgba(255,255,255,0)');
    c.fillStyle = g; c.beginPath(); c.arc(0, 0, 50, 0, TAU); c.fill();
    c.fillStyle = '#7a8a3a'; c.beginPath(); c.ellipse(0, 10, 36, 24, 0, 0, TAU); c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#5f6e2a'; [[-16, 6], [10, 16], [18, 2], [-4, 22]].forEach((p) => { c.beginPath(); c.arc(p[0], p[1], 4, 0, TAU); c.fill(); });
    [-14, 14].forEach((x) => { c.fillStyle = '#8c9c44'; c.beginPath(); c.arc(x, -10, 10, 0, TAU); c.fill(); c.stroke(); c.fillStyle = '#111'; c.beginPath(); c.ellipse(x, -10, 5, 2 + Math.abs(Math.sin(t * 0.7)) * 3, 0, 0, TAU); c.fill(); });
    c.strokeStyle = OL; c.lineWidth = lw * 0.6; c.beginPath(); c.arc(0, 6, 12, 0.2, Math.PI - 0.2); c.stroke();
  }
  function drawDxm(c, lw, t) {
    // red cough-syrup bottle with a measuring cup
    rr(c, -24, -26, 48, 66, 8); c.fillStyle = '#c4122f'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = 'rgba(255,255,255,0.25)'; c.fillRect(-18, -20, 6, 52);
    c.fillStyle = '#fff'; c.fillRect(-20, -4, 40, 26); c.strokeRect(-20, -4, 40, 26);
    c.fillStyle = '#c4122f'; c.font = 'bold 12px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('ROBO', 0, 4); c.font = 'bold 8px sans-serif'; c.fillText('COUGH', 0, 15);
    c.fillStyle = '#f2f2f2'; c.beginPath(); c.moveTo(-18, -26); c.lineTo(18, -26); c.lineTo(14, -46); c.lineTo(-14, -46); c.closePath(); c.fill(); c.stroke();
    const k = Math.sin(t * 4) > 0.6 ? 2 : 0; // robotic twitch
    c.fillStyle = '#ff4d6d'; c.fillRect(-8 + k, -40, 16, 6);
  }
  function drawKratom(c, lw, t) {
    // mug of green tea with leaves
    rr(c, -30, -16, 50, 52, 8); c.fillStyle = '#e9e4d8'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.beginPath(); c.arc(24, 8, 13, -Math.PI / 2, Math.PI / 2); c.lineWidth = lw * 1.4; c.stroke();
    c.fillStyle = '#6f9a3a'; c.beginPath(); c.ellipse(-5, -14, 24, 6, 0, 0, TAU); c.fill(); c.lineWidth = lw; c.stroke();
    c.fillStyle = '#8bbf5a'; [[-30, -34, -0.6], [-8, -40, 0.3], [14, -32, 0.9]].forEach((p) => { c.save(); c.translate(p[0], p[1]); c.rotate(p[2]); c.beginPath(); c.ellipse(0, 0, 13, 6, 0, 0, TAU); c.fill(); c.strokeStyle = OL; c.lineWidth = lw * 0.6; c.stroke(); c.restore(); });
    c.strokeStyle = 'rgba(255,255,255,0.5)'; c.lineWidth = lw * 0.6; c.beginPath(); c.moveTo(-10, -22); c.quadraticCurveTo(-16 + Math.sin(t * 2) * 4, -34, -10, -46); c.stroke();
  }
  function drawKava(c, lw, t) {
    // coconut-shell bowl of muddy kava
    c.beginPath(); c.moveTo(-42, -4); c.quadraticCurveTo(0, 46, 42, -4); c.closePath(); c.fillStyle = '#6b4a2e'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = '#4a321e'; for (let i = 0; i < 6; i++) c.fillRect(-30 + i * 11, 6 + (i % 2) * 6, 6, 3);
    c.fillStyle = '#b89a6a'; c.beginPath(); c.ellipse(0, -4, 42, 9, 0, 0, TAU); c.fill(); c.stroke();
    c.fillStyle = 'rgba(255,255,255,0.35)'; c.beginPath(); c.ellipse(-12 + Math.sin(t) * 4, -6, 10, 3, 0, 0, TAU); c.fill();
  }
  function drawNutmeg(c, lw, t) {
    // whole nutmeg + a jar of ground spice and a clock (it takes HOURS)
    c.fillStyle = '#8a4a26'; c.beginPath(); c.ellipse(-16, 14, 24, 18, 0.3, 0, TAU); c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.strokeStyle = 'rgba(60,25,10,0.6)'; c.lineWidth = lw * 0.5; for (let i = 0; i < 4; i++) { c.beginPath(); c.arc(-16, 14, 6 + i * 4, i, i + 2); c.stroke(); }
    c.fillStyle = '#f4ecdc'; c.beginPath(); c.arc(22, -20, 18, 0, TAU); c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.save(); c.translate(22, -20); c.rotate(t * 2); c.beginPath(); c.moveTo(0, 0); c.lineTo(0, -13); c.stroke(); c.restore();
    c.save(); c.translate(22, -20); c.rotate(t * 0.2); c.beginPath(); c.moveTo(0, 0); c.lineTo(9, 0); c.stroke(); c.restore();
  }
  function drawSpice(c, lw, t) {
    // a garish foil packet of "herbal incense"
    c.save(); c.rotate(0.12 + Math.sin(t * 5) * 0.03);
    rr(c, -30, -40, 60, 80, 6); const g = c.createLinearGradient(-30, -40, 30, 40); g.addColorStop(0, '#d4ff4d'); g.addColorStop(0.5, '#3ad17a'); g.addColorStop(1, '#1b6fd6');
    c.fillStyle = g; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
    c.fillStyle = 'rgba(255,255,255,0.3)'; c.fillRect(-30, -40, 60, 8);
    c.fillStyle = '#111'; c.font = 'bold 15px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('K2', 0, -12);
    c.font = 'bold 7px sans-serif'; c.fillText('NOT FOR HUMAN', 0, 10); c.fillText('CONSUMPTION', 0, 19);
    c.fillStyle = '#ffde00'; c.beginPath(); for (let i = 0; i < 10; i++) { const a = i * Math.PI / 5, r = i % 2 ? 6 : 13; c.lineTo(14 + Math.cos(a) * r, -28 + Math.sin(a) * r); } c.closePath(); c.fill();
    c.restore();
  }

  const DRAW = { absinthe: drawAbsinthe, dabs: drawDabs, cigar: drawCigar, '2cb': draw2cb, toad: drawToad, dxm: drawDxm, kratom: drawKratom,
    kava: drawKava, nutmeg: drawNutmeg, spice: drawSpice, booze: drawBooze, bong: drawBong, bubbler: drawBubbler, pipe: drawPipe, joint: drawJoint, cart: drawCart, vape: drawVape,
    fatty: drawFatty, acid: drawAcid, shrooms: drawShrooms, peyote: drawPeyote, adderall: drawAdderall,
    coke: drawCoke, ketamine: drawKetamine, dmt: drawDmt, molly: drawMolly, whippets: drawWhippets, xanax: drawXanax,
    brownie: drawBrownie, lean: drawLean, salvia: drawSalvia, ayahuasca: drawAyahuasca, poppers: drawPoppers, bathsalts: drawBathsalts };

  function drawItem(ctx, id, x, y, size) {
    if (!ctx) return;
    size = (typeof size === 'number' && size > 0) ? size : 40;
    const fn = DRAW[id] || DRAW.joint;
    const k = size / 100;
    ctx.save();
    try {
      ctx.translate(x || 0, y || 0);
      ctx.scale(k, k);
      ctx.lineJoin = 'round';
      ctx.lineCap = 'round';
      const lw = Math.max(3.4, 1.3 / k);
      fn(ctx, lw, now());
    } catch (e) {
      // never break the caller's frame
    }
    ctx.restore();
  }

  // ---------------------------------------------------------------------------
  // Public update / draw
  // ---------------------------------------------------------------------------
  function reset(G) {
    G = gref(G);
    pickups.length = 0;
    nParts = 0;
    hb = null;
    flash = 0;
    timers.length = 0;
    spawnT = rand(5, 7);
    const fs = G ? [G.player, G.enemy] : [];
    for (let i = 0; i < fs.length; i++) {
      const f = fs[i];
      if (!f) continue;
      // match-long buffs (Adderall) survive between rounds; everything else wears off
      if (Array.isArray(f.buffs)) f.buffs = f.buffs.filter((b) => b && b.match); else f.buffs = [];
      if (typeof f._baseMaxHp === 'number') { endFatty(f); f.hp = f.maxHp; } // round reset already refilled hp
      f.high = 0;
      f._stashLast = -99;
      f._exDelay = 0; f._exT = 0; f._exAcc = 0; f._exItem = null;
      f.drinks = 0; f._drinkT = 0; f._blackT = 0;
      f.vapeJuice = 0; f.trickChain = 0; f.lastTrick = null;
    }
  }

  function update(dt, G) {
    G = gref(G);
    if (!G) return;
    if (!(dt > 0)) dt = 0;
    if (dt > 0.1) dt = 0.1;
    clock += dt;

    // delayed callbacks
    for (let i = timers.length - 1; i >= 0; i--) {
      timers[i].t -= dt;
      if (timers[i].t <= 0) {
        const fn = timers[i].fn;
        timers.splice(i, 1);
        try { fn(); } catch (e) { /* ignore */ }
      }
    }

    // spawning
    if (G.fightPhase === 'fight') {
      spawnT -= dt;
      if (spawnT <= 0) {
        if (pickups.length < MAX_PICKUPS) { spawnPickup(G); spawnT = rand(7, 11); }
        else spawnT = 1.5;
      }
    }

    if (G.player) tickFighter(G.player, dt, G);
    if (G.enemy) tickFighter(G.enemy, dt, G);

    updatePickups(dt, G);
    updateHotbox(dt);
    updateParts(dt);
    if (flash > 0) flash = Math.max(0, flash - dt * 1.2);
  }

  function drawWorldBack(ctx, G) {
    G = gref(G);
    if (!ctx || !pickups.length) return;
    const fy = floorY(G);
    const S = PICK_SIZE;
    const pl = G && G.player;
    ctx.save();
    for (let i = 0; i < pickups.length; i++) {
      const p = pickups[i];
      const it = ITEMS[p.id] || ITEMS.joint;
      if (p.landed && p.life < 2.5 && ((p.life * 9) | 0) % 2 === 0) continue;

      if (p.landed) {
        const la = Math.min(1, p.landT / 0.35);
        const pulse = 0.5 + 0.5 * Math.sin(clock * 5 + p.seed);
        // light column
        const bg = ctx.createLinearGradient(0, fy, 0, fy - 190);
        bg.addColorStop(0, 'rgba(' + it.rgb + ',' + (0.22 * la).toFixed(3) + ')');
        bg.addColorStop(1, 'rgba(' + it.rgb + ',0)');
        ctx.fillStyle = bg;
        ctx.beginPath();
        ctx.moveTo(p.x - 36, fy); ctx.lineTo(p.x - 20, fy - 190);
        ctx.lineTo(p.x + 20, fy - 190); ctx.lineTo(p.x + 36, fy);
        ctx.closePath(); ctx.fill();
        // pulsing ring
        ctx.beginPath(); ctx.ellipse(p.x, fy + 2, 40 + pulse * 6, 10 + pulse * 1.5, 0, 0, TAU);
        ctx.fillStyle = 'rgba(' + it.rgb + ',' + ((0.16 + 0.1 * pulse) * la).toFixed(3) + ')';
        ctx.fill();
        ctx.strokeStyle = 'rgba(' + it.rgb + ',' + (0.8 * la).toFixed(3) + ')';
        ctx.lineWidth = 3; ctx.stroke();
        const e = (clock * 0.9 + p.seed) % 1;
        ctx.beginPath(); ctx.ellipse(p.x, fy + 2, 40 + e * 34, 10 + e * 8, 0, 0, TAU);
        ctx.strokeStyle = 'rgba(' + it.rgb + ',' + ((1 - e) * 0.6 * la).toFixed(3) + ')';
        ctx.lineWidth = 2; ctx.stroke();
      } else {
        const k = clamp(1 - (fy - p.y) / 700, 0.15, 1);
        ctx.fillStyle = 'rgba(0,0,0,' + (0.35 * k).toFixed(3) + ')';
        ctx.beginPath(); ctx.ellipse(p.x, fy + 2, 28 * k, 7 * k, 0, 0, TAU); ctx.fill();
      }

      // detached parachute drifting away
      if (p.chuteT > 0) {
        const a = p.chuteT / 1.2;
        ctx.save();
        ctx.globalAlpha = a;
        ctx.translate(p.x + (1 - a) * 40, p.y - S * 0.5 - (1 - a) * 60);
        ctx.rotate((1 - a) * 0.8);
        drawChute(ctx, S, it);
        ctx.restore();
      }

      const bob = p.landed ? Math.sin(clock * 3 + p.seed) * 3 - 4 : 0;
      ctx.save();
      ctx.translate(p.x, p.y - S * 0.5 + bob);
      ctx.rotate(p.rot || 0);
      if (p.chute) drawChute(ctx, S, it);
      drawItem(ctx, p.id, 0, 0, S);
      ctx.restore();

      // floating label
      if (p.landed) {
        const la = Math.min(1, p.landT / 0.35);
        const ly = fy - S - 22 + Math.sin(clock * 2.2 + p.seed) * 4;
        const label = (it.short || it.name).toUpperCase();
        ctx.globalAlpha = la;
        ctx.font = '16px ' + fontD(G);
        ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.lineJoin = 'round';
        ctx.lineWidth = 5; ctx.strokeStyle = 'rgba(8,10,14,0.9)';
        ctx.strokeText(label, p.x, ly);
        ctx.fillStyle = it.color;
        ctx.fillText(label, p.x, ly);
        if (pl && typeof pl.x === 'number' && Math.abs(pl.x - p.x) <= PICK_RADIUS && G && G.fightPhase === 'fight') {
          const by = ly - 27;
          rr(ctx, p.x - 12, by - 12, 24, 24, 5);
          ctx.fillStyle = '#f5c400'; ctx.fill();
          ctx.lineWidth = 2.5; ctx.strokeStyle = '#0d0f14'; ctx.stroke();
          ctx.fillStyle = '#0d0f14'; ctx.font = '15px ' + fontD(G);
          ctx.fillText('E', p.x, by + 1);
        }
        ctx.globalAlpha = 1;
      }
    }
    ctx.restore();
  }

  function drawWorldFront(ctx, G) {
    G = gref(G);
    if (!ctx) return;
    ctx.save();
    drawHotbox(ctx);
    drawParts(ctx, G);
    ctx.restore();
  }

  // 0..1 strength of a buff on f (fades in over 0.4s and out over the last 1s)
  function buffLeft(f, id) {
    if (!f || !Array.isArray(f.buffs)) return 0;
    for (let i = 0; i < f.buffs.length; i++) {
      const b = f.buffs[i];
      if (b && b.id === id) return clamp(Math.min((b.t || 0) / 0.4, ((b.dur || 0) - (b.t || 0)) / 1), 0, 1);
    }
    return 0;
  }

  // psychedelic screen FX, only for the player's own trip
  function drawTrip(ctx, W, H, t, k) {
    const cv = ctx.canvas;
    if (k.shrooms > 0 && cv && cv.width) { // wavy "breathing" strips
      const n = 12, sh = H / n, sw = cv.height / n;
      ctx.globalAlpha = 0.35 * k.shrooms;
      for (let i = 0; i < n; i++) {
        const dx = Math.sin(t * 2.2 + i * 0.7) * 9 * k.shrooms;
        try { ctx.drawImage(cv, 0, i * sw, cv.width, sw, dx, i * sh, W, sh); } catch (e) { /* ignore */ }
      }
      const v = ctx.createRadialGradient(W / 2, H / 2, H * 0.3, W / 2, H / 2, H * 0.85);
      v.addColorStop(0, 'rgba(197,139,255,0)');
      v.addColorStop(1, 'rgba(120,60,200,' + (0.35 * k.shrooms * (0.75 + 0.25 * Math.sin(t * 1.6))).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
    }
    if (k.acid > 0) { // rolling rainbow bands + hue wash
      ctx.globalCompositeOperation = 'soft-light';
      const off = (t * 220) % (W * 2);
      const g = ctx.createLinearGradient(-W + off, 0, off, H);
      for (let i = 0; i <= 6; i++) g.addColorStop(i / 6, 'hsl(' + (i * 60) + ',100%,55%)');
      ctx.globalAlpha = 0.55 * k.acid; ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'hue';
      ctx.globalAlpha = 0.18 * k.acid; ctx.fillStyle = 'hsl(' + ((t * 60) % 360 | 0) + ',90%,50%)'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
      if (cv && cv.width) { // chromatic ghost
        ctx.globalAlpha = 0.12 * k.acid;
        try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, Math.sin(t * 3) * 10, Math.cos(t * 2.3) * 6, W, H); } catch (e) { /* ignore */ }
      }
    }
    if (k.peyote > 0) { // warm desert dusk with slow sun rays
      const g = ctx.createLinearGradient(0, H, 0, 0);
      g.addColorStop(0, 'rgba(255,140,50,' + (0.28 * k.peyote).toFixed(3) + ')');
      g.addColorStop(0.6, 'rgba(255,90,120,' + (0.1 * k.peyote).toFixed(3) + ')');
      g.addColorStop(1, 'rgba(80,40,140,' + (0.16 * k.peyote).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      ctx.translate(W / 2, -60);
      ctx.rotate(Math.sin(t * 0.3) * 0.2);
      for (let i = 0; i < 9; i++) {
        const a = -Math.PI / 2 + Math.PI * (i + 0.5) / 9 + Math.PI / 2;
        ctx.globalAlpha = 0.05 * k.peyote * (0.6 + 0.4 * Math.sin(t * 1.3 + i));
        ctx.fillStyle = '#ffb347';
        ctx.beginPath(); ctx.moveTo(0, 0);
        ctx.lineTo(Math.cos(a - 0.06) * 1400, Math.sin(a - 0.06) * 1400); ctx.lineTo(Math.cos(a + 0.06) * 1400, Math.sin(a + 0.06) * 1400);
        ctx.closePath(); ctx.fill();
      }
      ctx.restore();
    }
    if (k.ketamine > 0) { // cold tunnel vision, the world goes far away
      ctx.globalCompositeOperation = 'saturation';
      ctx.globalAlpha = 0.6 * k.ketamine; ctx.fillStyle = '#808080'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
      const v = ctx.createRadialGradient(W / 2, H / 2, H * 0.18, W / 2, H / 2, H * 0.75);
      v.addColorStop(0, 'rgba(10,20,40,0)'); v.addColorStop(1, 'rgba(10,20,40,' + (0.8 * k.ketamine).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
      ctx.fillStyle = 'rgba(143,211,255,' + (0.08 * k.ketamine).toFixed(3) + ')'; ctx.fillRect(0, 0, W, H);
    }
    if (k.dmt > 0) { // rotating sacred-geometry kaleidoscope
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      ctx.translate(W / 2, H / 2);
      for (let r = 0; r < 3; r++) {
        ctx.save(); ctx.rotate(t * (r % 2 ? -0.5 : 0.35) + r);
        ctx.strokeStyle = 'hsl(' + ((t * 80 + r * 90) % 360 | 0) + ',95%,65%)';
        ctx.globalAlpha = 0.22 * k.dmt; ctx.lineWidth = 3;
        const R = 180 + r * 170 + Math.sin(t * 2 + r) * 30;
        for (let i = 0; i < 12; i++) {
          const a = i * Math.PI / 6;
          ctx.beginPath(); ctx.arc(Math.cos(a) * R * 0.5, Math.sin(a) * R * 0.5, R * 0.5, 0, TAU); ctx.stroke();
        }
        ctx.restore();
      }
      ctx.restore();
      ctx.globalCompositeOperation = 'hue';
      ctx.globalAlpha = 0.25 * k.dmt; ctx.fillStyle = 'hsl(' + ((260 + Math.sin(t) * 40) | 0) + ',90%,50%)'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }
    if (k.molly > 0) { // warm pink pulse with floating hearts
      const pulse = 0.5 + 0.5 * Math.sin(t * 7.5);
      const v = ctx.createRadialGradient(W / 2, H / 2, H * 0.35, W / 2, H / 2, H * 0.9);
      v.addColorStop(0, 'rgba(255,122,184,0)'); v.addColorStop(1, 'rgba(255,90,170,' + ((0.18 + 0.14 * pulse) * k.molly).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
      ctx.fillStyle = '#ff7ab8';
      for (let i = 0; i < 10; i++) {
        const x = (i * 137 + Math.sin(t + i) * 30) % W, y = H - ((t * 60 + i * 97) % (H + 60));
        const sz = 10 + (i % 3) * 5;
        ctx.globalAlpha = 0.35 * k.molly;
        ctx.beginPath(); ctx.moveTo(x, y + sz * 0.6);
        ctx.bezierCurveTo(x - sz, y - sz * 0.2, x - sz * 0.5, y - sz, x, y - sz * 0.35);
        ctx.bezierCurveTo(x + sz * 0.5, y - sz, x + sz, y - sz * 0.2, x, y + sz * 0.6); ctx.fill();
      }
    }
    if (k.whippets > 0) { // wah-wah: pulsing rings and a throbbing squeeze
      const cv = ctx.canvas, ph = (t * 4) % 1;
      if (cv && cv.width) {
        const sq = 1 + 0.025 * Math.sin(t * 25) * k.whippets;
        ctx.globalAlpha = 0.3 * k.whippets;
        try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, W * (1 - sq) / 2, H * (1 - sq) / 2, W * sq, H * sq); } catch (e) { /* ignore */ }
      }
      ctx.strokeStyle = '#ffffff'; ctx.lineWidth = 6;
      for (let i = 0; i < 3; i++) {
        const r = ((ph + i / 3) % 1) * W * 0.7;
        ctx.globalAlpha = 0.16 * k.whippets * (1 - r / (W * 0.7));
        ctx.beginPath(); ctx.arc(W / 2, H / 2, r, 0, TAU); ctx.stroke();
      }
    }
    if (k.coke > 0) { // sharp, twitchy edges and sparkles
      const v = ctx.createRadialGradient(W / 2, H / 2, H * 0.45, W / 2, H / 2, H * 0.95);
      v.addColorStop(0, 'rgba(255,255,255,0)'); v.addColorStop(1, 'rgba(235,245,255,' + ((0.14 + 0.1 * Math.random()) * k.coke).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
      ctx.fillStyle = '#ffffff';
      for (let i = 0; i < 14; i++) {
        ctx.globalAlpha = Math.random() * 0.6 * k.coke;
        const x = Math.random() * W, y = Math.random() * H, s2 = 2 + Math.random() * 3;
        ctx.fillRect(x - s2 * 3, y - 1, s2 * 6, 2); ctx.fillRect(x - 1, y - s2 * 3, 2, s2 * 6);
      }
    }
    if (k.brownie > 0) { // it hit: warm golden haze, slow breathing zoom and falling crumbs
      const cv = ctx.canvas, br = 1 + 0.03 * Math.sin(t * 1.5) * k.brownie;
      if (cv && cv.width) { ctx.globalAlpha = 0.35 * k.brownie; try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, W * (1 - br) / 2, H * (1 - br) / 2, W * br, H * br); } catch (e) { /* */ } }
      ctx.globalCompositeOperation = 'soft-light'; ctx.globalAlpha = 0.5 * k.brownie; ctx.fillStyle = '#ffb35c'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over'; ctx.fillStyle = '#7a4a24';
      for (let i = 0; i < 18; i++) { ctx.globalAlpha = 0.5 * k.brownie; ctx.fillRect((i * 173 + Math.sin(t + i) * 20) % W, (t * 90 + i * 61) % H, 5, 5); }
    }
    if (k.lean > 0) { // purple syrup: drips from the top, sticky ghosting
      const cv = ctx.canvas;
      if (cv && cv.width) { ctx.globalAlpha = 0.28 * k.lean; try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, 0, 12 + Math.sin(t * 1.2) * 6, W, H); } catch (e) { /* */ } }
      ctx.globalCompositeOperation = 'color'; ctx.globalAlpha = 0.3 * k.lean; ctx.fillStyle = '#9b3dff'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over'; ctx.fillStyle = 'rgba(140,40,220,' + (0.75 * k.lean).toFixed(3) + ')'; ctx.globalAlpha = 1;
      ctx.beginPath(); ctx.moveTo(0, 0);
      for (let x = 0; x <= W; x += 40) {
        const d = 18 + 70 * Math.max(0, Math.sin(x * 0.013 + 1.7) * Math.sin(t * 0.7 + x * 0.05)) + 30 * Math.max(0, Math.sin(t * 1.3 + x));
        ctx.lineTo(x, d * k.lean);
      }
      ctx.lineTo(W, 0); ctx.closePath(); ctx.fill();
    }
    if (k.salvia > 0) { // reality folds: mirrored ghost world and a glowing fold seam
      const cv = ctx.canvas, f = 0.5 + 0.5 * Math.sin(t * 2.2);
      if (cv && cv.width) {
        ctx.save(); ctx.globalAlpha = 0.42 * k.salvia; ctx.translate(W, 0); ctx.scale(-1, 1);
        try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, 0, 0, W, H); } catch (e) { /* */ }
        ctx.restore();
      }
      const sx = W / 2 + Math.sin(t * 0.9) * 120;
      const g = ctx.createLinearGradient(sx - 40, 0, sx + 40, 0);
      g.addColorStop(0, 'rgba(63,217,154,0)'); g.addColorStop(0.5, 'rgba(200,255,230,' + (0.55 * k.salvia * f).toFixed(3) + ')'); g.addColorStop(1, 'rgba(63,217,154,0)');
      ctx.globalAlpha = 1; ctx.fillStyle = g; ctx.fillRect(sx - 40, 0, 80, H);
      ctx.globalCompositeOperation = 'hue'; ctx.globalAlpha = 0.2 * k.salvia; ctx.fillStyle = '#3fd99a'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }
    if (k.ayahuasca > 0) { // vines creeping in from the edges, fireflies
      ctx.strokeStyle = '#2e7d32'; ctx.lineCap = 'round';
      for (let i = 0; i < 10; i++) {
        const left = i % 2 === 0, x0 = left ? -10 : W + 10, y0 = 60 + i * 66, reach = (140 + (i * 37) % 120) * k.ayahuasca;
        const x1 = left ? reach : W - reach, sway = Math.sin(t * 1.1 + i) * 30;
        ctx.globalAlpha = 0.85; ctx.lineWidth = 9;
        ctx.beginPath(); ctx.moveTo(x0, y0); ctx.bezierCurveTo(x0 + (left ? 80 : -80), y0 - 60 + sway, x1 + (left ? -40 : 40), y0 + 40, x1, y0 + sway); ctx.stroke();
        ctx.fillStyle = '#5fcf5f'; ctx.beginPath(); ctx.ellipse(x1, y0 + sway, 14, 7, i, 0, TAU); ctx.fill();
      }
      for (let i = 0; i < 16; i++) {
        ctx.globalAlpha = (0.4 + 0.6 * Math.max(0, Math.sin(t * 3 + i * 1.7))) * k.ayahuasca;
        ctx.fillStyle = '#d9ff7a'; ctx.beginPath(); ctx.arc((i * 211 + Math.sin(t * 0.7 + i) * 60) % W, (i * 97 + Math.cos(t * 0.5 + i) * 40) % H, 3, 0, TAU); ctx.fill();
      }
      ctx.globalCompositeOperation = 'soft-light'; ctx.globalAlpha = 0.4 * k.ayahuasca; ctx.fillStyle = '#4caf50'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }
    if (k.poppers > 0) { // heartbeat: red throb and a zoom kick on every beat
      const ph = (t * 2.4) % 1, beat = Math.max(0, 1 - ph * 4) + 0.6 * Math.max(0, 1 - Math.abs(ph - 0.3) * 6);
      const cv = ctx.canvas, z = 1 + 0.035 * beat * k.poppers;
      if (cv && cv.width) { ctx.globalAlpha = 0.5 * beat * k.poppers; try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, W * (1 - z) / 2, H * (1 - z) / 2, W * z, H * z); } catch (e) { /* */ } }
      const v = ctx.createRadialGradient(W / 2, H / 2, H * 0.3, W / 2, H / 2, H * 0.85);
      v.addColorStop(0, 'rgba(255,40,40,0)'); v.addColorStop(1, 'rgba(255,20,40,' + ((0.25 + 0.4 * beat) * k.poppers).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
    }
    if (k.bathsalts > 0) { // feral: red veins crawling in, twitchy contrast
      const cv = ctx.canvas;
      if (cv && cv.width) { ctx.globalAlpha = 0.25 * k.bathsalts; try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, (Math.random() - 0.5) * 14, (Math.random() - 0.5) * 8, W, H); } catch (e) { /* */ } }
      ctx.strokeStyle = '#c4001d'; ctx.lineCap = 'round';
      for (let i = 0; i < 12; i++) {
        let x = i < 6 ? 0 : W, y = (i % 6) * 130 + 30, dir = i < 6 ? 1 : -1;
        ctx.globalAlpha = 0.6 * k.bathsalts; ctx.lineWidth = 4;
        ctx.beginPath(); ctx.moveTo(x, y);
        for (let j = 0; j < 6; j++) { x += dir * (24 + ((i * 7 + j * 13) % 20)) * k.bathsalts; y += Math.sin(i * 3 + j * 2 + t * 4) * 18; ctx.lineTo(x, y); }
        ctx.stroke();
      }
      ctx.globalCompositeOperation = 'overlay'; ctx.globalAlpha = 0.35 * k.bathsalts; ctx.fillStyle = '#ff2a00'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }
    if (k['2cb'] > 0) { // rainbow edges: colour-split ghosts and a slowly turning rainbow wash
      const cv = ctx.canvas;
      if (cv && cv.width) {
        ctx.globalCompositeOperation = 'lighter';
        [[-1, '#ff3b8a'], [1, '#3bc8ff']].forEach((s) => {
          ctx.globalAlpha = 0.16 * k['2cb'];
          try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, s[0] * (6 + 4 * Math.sin(t * 2)), 0, W, H); } catch (e) { /* */ }
        });
      }
      ctx.globalCompositeOperation = 'soft-light';
      const g = ctx.createRadialGradient(W / 2, H / 2, 40, W / 2, H / 2, W * 0.7);
      for (let i = 0; i <= 6; i++) g.addColorStop(i / 6, 'hsl(' + ((i * 60 + t * 90) % 360 | 0) + ',100%,60%)');
      ctx.globalAlpha = 0.45 * k['2cb']; ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }
    if (k.dxm > 0) { // choppy "strobing" vision and a cold red cast
      const cv = ctx.canvas;
      if (cv && cv.width && ((t * 8) | 0) % 2) { ctx.globalAlpha = 0.45 * k.dxm; try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, -10, 4, W, H); } catch (e) { /* */ } }
      ctx.globalCompositeOperation = 'color'; ctx.globalAlpha = 0.18 * k.dxm; ctx.fillStyle = '#ff4d6d'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }
    if (k.spice > 0) { // flat, grey, frozen: the life drains out of the picture
      ctx.globalCompositeOperation = 'saturation'; ctx.globalAlpha = 0.7 * k.spice; ctx.fillStyle = '#808080'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
      const v = ctx.createRadialGradient(W / 2, H / 2, H * 0.2, W / 2, H / 2, H * 0.8);
      v.addColorStop(0, 'rgba(20,40,10,0)'); v.addColorStop(1, 'rgba(20,40,10,' + (0.7 * k.spice).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
    }
    if (k.absinthe > 0) { // a little green fairy flits across the screen
      ctx.globalCompositeOperation = 'soft-light'; ctx.globalAlpha = 0.35 * k.absinthe; ctx.fillStyle = '#5dff3a'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
      const fx = W / 2 + Math.sin(t * 0.9) * W * 0.35, fy = H * 0.35 + Math.sin(t * 2.3) * 80;
      const fg = ctx.createRadialGradient(fx, fy, 2, fx, fy, 60); fg.addColorStop(0, 'rgba(200,255,170,0.9)'); fg.addColorStop(1, 'rgba(90,255,60,0)');
      ctx.globalAlpha = k.absinthe; ctx.fillStyle = fg; ctx.beginPath(); ctx.arc(fx, fy, 60, 0, TAU); ctx.fill();
      ctx.fillStyle = 'rgba(160,255,140,0.8)'; const fl = Math.sin(t * 30) * 0.4;
      ctx.beginPath(); ctx.ellipse(fx - 14, fy - 6, 16, 7, -0.5 + fl, 0, TAU); ctx.ellipse(fx + 14, fy - 6, 16, 7, 0.5 - fl, 0, TAU); ctx.fill();
      ctx.fillStyle = '#eaffdf'; ctx.beginPath(); ctx.arc(fx, fy, 6, 0, TAU); ctx.fill();
    }
    if (k.nutmeg > 0) { // it finally hit, and it is not fun: grey, heavy, faintly sick
      ctx.globalCompositeOperation = 'color'; ctx.globalAlpha = 0.25 * k.nutmeg; ctx.fillStyle = '#8a7a3a'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
      const cv = ctx.canvas;
      if (cv && cv.width) { ctx.globalAlpha = 0.22 * k.nutmeg; try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, Math.sin(t * 0.8) * 14, Math.cos(t * 0.6) * 8, W, H); } catch (e) { /* */ } }
    }
    if (k.toad > 0) { // white-out: everything dissolves into white light
      const v = ctx.createRadialGradient(W / 2, H / 2, 10, W / 2, H / 2, W * 0.6);
      v.addColorStop(0, 'rgba(255,255,255,' + (0.95 * k.toad).toFixed(3) + ')'); v.addColorStop(1, 'rgba(255,252,240,' + (0.6 * k.toad).toFixed(3) + ')');
      ctx.globalAlpha = 1; ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
    }
    if (k.crash > 0) { // grey comedown
      ctx.globalCompositeOperation = 'saturation';
      ctx.globalAlpha = 0.55 * k.crash; ctx.fillStyle = '#808080'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
      ctx.globalAlpha = 0.18 * k.crash; ctx.fillStyle = '#1a1d24'; ctx.fillRect(0, 0, W, H);
    }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
  }

  function drawScreen(ctx, G) {
    G = gref(G);
    if (!ctx || !G) return;
    if (G.versus) return; // LAN versus: both players watch the same picture, so no one-sided full-screen trips
    const W = G.W || 1280, H = G.H || 720;
    const p = G.player;
    const high = (p && typeof p.high === 'number' && isFinite(p.high)) ? clamp(p.high, 0, 100) : 0;
    const hbA = hb ? fogAlpha(hb.t) : 0;
    const trip = {};
    ['acid', 'shrooms', 'peyote', 'ketamine', 'dmt', 'molly', 'whippets', 'coke', 'crash', 'lean', 'salvia', 'ayahuasca', 'poppers', 'bathsalts', '2cb', 'dxm', 'spice', 'absinthe', 'toad'].forEach((id) => { trip[id] = buffLeft(p, id); });
    ['brownie', 'nutmeg'].forEach((id) => { trip[id] = hasBuff(p, id) && p.buffs.some((b) => b && b.id === id && b.kicked) ? buffLeft(p, id) : 0; });
    const tripping = Object.keys(trip).some((id) => trip[id] > 0);
    const drunk = p && p.drinks > 0 ? Math.min(1, p.drinks / 2) : 0, black = p && p._blackT > 0 ? p._blackT : 0;
    if (high <= 30 && flash <= 0.01 && hbA <= 0 && !tripping && !drunk && !black) return;
    const t = clock;
    ensureScreen();
    ctx.save();
    ctx.globalCompositeOperation = 'source-over';
    if (tripping) drawTrip(ctx, W, H, t, trip);
    if (drunk > 0) { // wobbly double vision with a warm amber cast
      const cv = ctx.canvas;
      if (cv && cv.width) {
        ctx.globalAlpha = 0.18 + 0.17 * drunk;
        try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, Math.sin(t * 1.3) * (8 + 14 * drunk), Math.sin(t * 0.9) * 5 * drunk, W, H); } catch (e) { /* */ }
      }
      ctx.globalCompositeOperation = 'soft-light'; ctx.globalAlpha = 0.3 * drunk; ctx.fillStyle = '#e0a32a'; ctx.fillRect(0, 0, W, H);
      ctx.globalCompositeOperation = 'source-over';
    }

    if (high > 60) {
      const k = (high - 60) / 40;
      // gentle double-vision wobble
      const cv = ctx.canvas;
      if (cv && cv.width) {
        ctx.globalAlpha = 0.07 + 0.09 * k;
        const dx = Math.sin(t * 1.9) * (3 + 5 * k), dy = Math.cos(t * 1.4) * (2 + 2 * k);
        try { ctx.drawImage(cv, 0, 0, cv.width, cv.height, dx, dy, W, H); } catch (e) { /* ignore */ }
      }
      // hue haze
      ctx.globalAlpha = 1;
      ctx.fillStyle = 'hsla(' + (((t * 35) % 360) | 0) + ',85%,60%,' + (0.03 + 0.04 * k).toFixed(3) + ')';
      ctx.fillRect(0, 0, W, H);
      // drifting smoke wisps
      const spr = getSprites(SMOKE);
      for (let i = 0; i < 7; i++) {
        const sp = 14 + i * 6;
        const x = ((i * 311 + t * sp) % (W + 700)) - 350;
        const y = H * (0.15 + ((i * 0.37) % 1) * 0.7) + Math.sin(t * 0.5 + i * 1.7) * 40;
        const s = 360 + i * 45;
        ctx.globalAlpha = (0.05 + 0.06 * k) * (0.6 + 0.4 * Math.sin(t * 0.7 + i));
        ctx.drawImage(spr[i % spr.length], x - s / 2, y - s * 0.35, s, s * 0.7);
      }
    }

    if (high > 30 && vigG) {
      ctx.globalAlpha = Math.min(1, (high - 30) / 70) * 0.8;
      ctx.drawImage(vigG, 0, 0, W, H);
    }
    if (high > 85 && vigW) {
      const pulse = 0.5 + 0.5 * Math.sin(t * 9);
      ctx.globalAlpha = Math.min(1, (high - 85) / 15) * (0.2 + 0.45 * pulse);
      ctx.drawImage(vigW, 0, 0, W, H);
    }
    if (hbA > 0) {
      ctx.globalAlpha = 1;
      ctx.fillStyle = 'rgba(206,236,198,' + (0.2 * hbA).toFixed(3) + ')';
      ctx.fillRect(0, 0, W, H);
    }
    if (flash > 0.01) {
      ctx.globalAlpha = 1;
      ctx.fillStyle = 'rgba(228,242,226,' + (flash * 0.75).toFixed(3) + ')';
      ctx.fillRect(0, 0, W, H);
    }
    if (black > 0) { // the whole screen cuts to black, then you blink back in
      const total = BLACKOUT_STUN + 0.6, el = total - black;
      const a = el < 0.35 ? el / 0.35 : black < 0.9 ? black / 0.9 : 1;
      ctx.globalAlpha = clamp(a, 0, 1) * 0.97; ctx.fillStyle = '#000'; ctx.fillRect(0, 0, W, H);
      ctx.globalAlpha = clamp(a, 0, 1);
      ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
      ctx.font = '44px ' + fontD(G); ctx.fillStyle = '#e0a32a'; ctx.fillText('YOU BLACKED OUT', W / 2, H / 2 - 20);
      ctx.font = '18px "Rubik", sans-serif'; ctx.fillStyle = '#cfd3da'; ctx.fillText('Three whiskeys was one too many. Where did the last few seconds go?', W / 2, H / 2 + 26);
    }
    ctx.restore();
  }

  window.Stash = {
    ITEMS: ITEMS,
    ORDER: ORDER,
    method: method,
    useTime: useTime,
    VAPE_JUICE: VAPE_JUICE,
    reset: reset,
    update: update,
    tryUse: tryUse,
    nearest: nearest,
    mods: mods,
    drawWorldBack: drawWorldBack,
    drawWorldFront: drawWorldFront,
    drawScreen: drawScreen,
    drawItem: drawItem,
    puff: puff,
    hotbox: hotbox,
    get pickups() { return pickups; }
  };
})();
