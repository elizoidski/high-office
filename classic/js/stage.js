// HIGH OFFICE — js/stage.js (Agent STAGE)
// THE CAVE: a multi-level parking garage turned into the G20's luxury man cave. Exposes window.Stage.
// All procedural Canvas 2D. Static layers are pre-rendered to offscreen canvases; only small animated
// bits (neon flicker, TV channels, arcade screens, haze drift, dust, spectators) are drawn per frame.
(function () {
  'use strict';

  // ---------------------------------------------------------------- constants
  const W = 1280, H = 720;
  const M = 40;                                   // horizontal safety margin (shake / zoom)
  const P_FAR = 0.2, P_MID = 0.5, P_CEIL = 0.75, P_FRONT = 1.3;
  const CAM_MAX = 720;
  const FLOOR_Y = 600;                            // = G.FLOOR_Y (feet line)
  const DECK_Y = 298;                             // upper VIP deck surface (spectators' feet)
  const DECK_B = 344;                             // underside of the deck slab
  const BACK_Y = 480;                             // ground floor meets the back wall
  const HZ = 360;                                 // floor perspective vanishing row
  const TAU = Math.PI * 2;

  const FAR_W = W + Math.ceil(CAM_MAX * P_FAR) + 2 * M, FAR_H = 360;
  const MID_W = W + Math.ceil(CAM_MAX * P_MID) + 2 * M, MIDB_H = 330, MIDF_H = 490;
  const CEIL_W = W + Math.ceil(CAM_MAX * P_CEIL) + 2 * M, CEIL_H = 500;

  // ---------------------------------------------------------------- small helpers
  function mk(w, h) { const c = document.createElement('canvas'); c.width = Math.max(1, Math.ceil(w)); c.height = Math.max(1, Math.ceil(h)); return c; }
  function fDisp(sz) { const g = window.G; return sz + 'px ' + ((g && g.FONT_DISPLAY) || 'Impact, sans-serif'); }
  function fBody(sz) { const g = window.G; return sz + 'px ' + ((g && g.FONT_BODY) || 'Arial, sans-serif'); }
  function rng(seed) { let s = (seed >>> 0) || 1; return function () { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s / 4294967296; }; }
  function hash(n) { const s = Math.sin(n * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s); }
  function clamp(v, a, b) { return v < a ? a : v > b ? b : v; }
  function rgbOf(hex) {
    let h = String(hex).replace('#', '');
    if (h.length === 3) h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
    const n = parseInt(h, 16) || 0;
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  function hexA(hex, a) { const c = rgbOf(hex); return 'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + a + ')'; }
  function shade(hex, f) {
    const c = rgbOf(hex);
    return 'rgb(' + Math.min(255, Math.round(c[0] * f)) + ',' + Math.min(255, Math.round(c[1] * f)) + ',' + Math.min(255, Math.round(c[2] * f)) + ')';
  }
  function rr(q, x, y, w, h, r) {
    r = Math.max(0, Math.min(r, w / 2, h / 2));
    q.beginPath();
    q.moveTo(x + r, y);
    q.arcTo(x + w, y, x + w, y + h, r);
    q.arcTo(x + w, y + h, x, y + h, r);
    q.arcTo(x, y + h, x, y, r);
    q.arcTo(x, y, x + w, y, r);
    q.closePath();
  }
  function star(q, cx, cy, r) {
    q.beginPath();
    for (let i = 0; i < 10; i++) {
      const a = -Math.PI / 2 + i * Math.PI / 5, rad = i % 2 ? r * 0.45 : r;
      if (i === 0) q.moveTo(cx + Math.cos(a) * rad, cy + Math.sin(a) * rad);
      else q.lineTo(cx + Math.cos(a) * rad, cy + Math.sin(a) * rad);
    }
    q.closePath(); q.fill();
  }
  function radial(q, x, y, r, col, a0) {
    const g = q.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, hexA(col, a0)); g.addColorStop(1, hexA(col, 0));
    q.fillStyle = g; q.fillRect(x - r, y - r, r * 2, r * 2);
  }
  function fitText(q, text, cx, cy, maxW) {
    const tw = q.measureText(text).width;
    if (tw <= maxW) { q.fillText(text, cx, cy); return; }
    q.save(); q.translate(cx, cy); q.scale(maxW / tw, 1); q.fillText(text, 0, 0); q.restore();
  }
  function hazard(q, X, Y, w, h, a) {
    q.save(); q.globalAlpha = a == null ? 1 : a;
    q.beginPath(); q.rect(X, Y, w, h); q.clip();
    q.fillStyle = '#f5c400'; q.fillRect(X, Y, w, h);
    q.fillStyle = '#15161a';
    for (let i = -h - 14; i < w + h; i += 14) {
      q.beginPath(); q.moveTo(X + i, Y + h); q.lineTo(X + i + 7, Y + h); q.lineTo(X + i + 7 + h, Y); q.lineTo(X + i + h, Y); q.closePath(); q.fill();
    }
    q.restore();
  }

  // ---------------------------------------------------------------- flags (simplified, for banners & bunting)
  const FLAGS = {
    canada: { v: ['#d52b1e', '#ffffff', '#d52b1e'], w: [1, 2, 1], emb: 'leaf', ec: '#d52b1e' },
    uk: { uk: true },
    italy: { v: ['#009246', '#ffffff', '#ce2b37'] },
    skorea: { bg: '#ffffff', emb: 'taeguk' },
    germany: { h: ['#111111', '#dd0000', '#ffce00'] },
    brazil: { bg: '#009c3b', emb: 'brazil' },
    mexico: { v: ['#006847', '#ffffff', '#ce1126'], emb: 'dot', ec: '#8a5a2b' },
    japan: { bg: '#ffffff', emb: 'disc', ec: '#bc002d' },
    france: { v: ['#0055a4', '#ffffff', '#ef4135'] },
    eu: { bg: '#003399', emb: 'ring', ec: '#ffcc00' },
    ukraine: { h: ['#0057b7', '#ffd700'] },
    turkey: { bg: '#e30a17', emb: 'crescent' },
    saudi: { bg: '#006c35', emb: 'bar', ec: '#ffffff' },
    nkorea: { h: ['#024fa2', '#ffffff', '#ed1c27', '#ffffff', '#024fa2'], w: [5, 1, 14, 1, 5] },
    india: { h: ['#ff9933', '#ffffff', '#138808'], emb: 'wheel', ec: '#000080' },
    usa: { usa: true },
    russia: { h: ['#ffffff', '#0039a6', '#d52b1e'] },
    china: { bg: '#de2910', emb: 'star', ec: '#ffde00' },
    nyc: { v: ['#003884', '#ffffff', '#ff6319'] }
  };
  const FLAG_ORDER = ['canada', 'uk', 'italy', 'skorea', 'germany', 'brazil', 'mexico', 'japan', 'france', 'eu',
    'ukraine', 'turkey', 'saudi', 'nkorea', 'india', 'usa', 'russia', 'china', 'nyc'];
  const BANNER_FLAGS = ['usa', 'china', 'eu', 'nyc', 'uk', 'france', 'india', 'germany'];

  function drawFlag(q, f, X, Y, w, h) {
    if (!f) return;
    if (f.v || f.h) {
      const cols = f.v || f.h, ws = f.w || cols.map(function () { return 1; });
      const tot = ws.reduce(function (a, b) { return a + b; }, 0);
      let acc = 0;
      for (let i = 0; i < cols.length; i++) {
        q.fillStyle = cols[i];
        if (f.v) q.fillRect(X + w * acc / tot, Y, w * ws[i] / tot + 0.5, h);
        else q.fillRect(X, Y + h * acc / tot, w, h * ws[i] / tot + 0.5);
        acc += ws[i];
      }
    } else if (f.uk) {
      q.fillStyle = '#012169'; q.fillRect(X, Y, w, h);
      q.save(); q.beginPath(); q.rect(X, Y, w, h); q.clip();
      const m = Math.min(w, h);
      q.beginPath(); q.moveTo(X, Y); q.lineTo(X + w, Y + h); q.moveTo(X + w, Y); q.lineTo(X, Y + h);
      q.strokeStyle = '#ffffff'; q.lineWidth = m * 0.2; q.stroke();
      q.strokeStyle = '#c8102e'; q.lineWidth = m * 0.07; q.stroke();
      q.restore();
      const t = m * 0.3, t2 = m * 0.17;
      q.fillStyle = '#ffffff'; q.fillRect(X + w / 2 - t / 2, Y, t, h); q.fillRect(X, Y + h / 2 - t / 2, w, t);
      q.fillStyle = '#c8102e'; q.fillRect(X + w / 2 - t2 / 2, Y, t2, h); q.fillRect(X, Y + h / 2 - t2 / 2, w, t2);
    } else if (f.usa) {
      for (let i = 0; i < 13; i++) { q.fillStyle = i % 2 ? '#ffffff' : '#b22234'; q.fillRect(X, Y + h * i / 13, w, h / 13 + 0.5); }
      q.fillStyle = '#3c3b6e'; q.fillRect(X, Y, w * 0.45, h * 0.54);
      q.fillStyle = '#ffffff';
      for (let r = 0; r < 4; r++) for (let c = 0; c < 3; c++) q.fillRect(X + w * 0.07 + c * w * 0.13, Y + h * 0.06 + r * h * 0.12, 1.2, 1.2);
    } else {
      q.fillStyle = f.bg || '#888'; q.fillRect(X, Y, w, h);
    }
    const cx = X + w / 2, cy = Y + h / 2, m = Math.min(w, h);
    switch (f.emb) {
      case 'leaf':
        q.fillStyle = f.ec; star(q, cx, cy, m * 0.2); break;
      case 'taeguk':
        q.fillStyle = '#cd2e3a'; q.beginPath(); q.arc(cx, cy, m * 0.22, Math.PI, TAU); q.fill();
        q.fillStyle = '#0047a0'; q.beginPath(); q.arc(cx, cy, m * 0.22, 0, Math.PI); q.fill();
        q.fillStyle = '#111';
        q.fillRect(X + w * 0.12, Y + h * 0.12, m * 0.12, m * 0.06); q.fillRect(X + w * 0.76, Y + h * 0.12, m * 0.12, m * 0.06);
        q.fillRect(X + w * 0.12, Y + h * 0.82, m * 0.12, m * 0.06); q.fillRect(X + w * 0.76, Y + h * 0.82, m * 0.12, m * 0.06);
        break;
      case 'brazil':
        q.fillStyle = '#ffdf00'; q.beginPath();
        q.moveTo(X + w * 0.08, cy); q.lineTo(cx, Y + h * 0.1); q.lineTo(X + w * 0.92, cy); q.lineTo(cx, Y + h * 0.9); q.closePath(); q.fill();
        q.fillStyle = '#002776'; q.beginPath(); q.arc(cx, cy, m * 0.2, 0, TAU); q.fill();
        break;
      case 'dot':
        q.fillStyle = f.ec; q.beginPath(); q.arc(cx, cy, m * 0.1, 0, TAU); q.fill(); break;
      case 'disc':
        q.fillStyle = f.ec; q.beginPath(); q.arc(cx, cy, m * 0.27, 0, TAU); q.fill(); break;
      case 'ring':
        q.fillStyle = f.ec;
        for (let i = 0; i < 12; i++) { const a = i * TAU / 12; q.beginPath(); q.arc(cx + Math.cos(a) * m * 0.3, cy + Math.sin(a) * m * 0.3, Math.max(0.8, m * 0.035), 0, TAU); q.fill(); }
        break;
      case 'crescent':
        q.fillStyle = '#ffffff'; q.beginPath(); q.arc(cx - m * 0.06, cy, m * 0.24, 0, TAU); q.fill();
        q.fillStyle = f.bg; q.beginPath(); q.arc(cx, cy, m * 0.19, 0, TAU); q.fill();
        q.fillStyle = '#ffffff'; star(q, cx + m * 0.22, cy, m * 0.08);
        break;
      case 'bar':
        q.fillStyle = f.ec; q.fillRect(X + w * 0.22, cy + h * 0.14, w * 0.56, Math.max(1, m * 0.05));
        q.globalAlpha = 0.8; q.fillRect(X + w * 0.26, cy - h * 0.1, w * 0.48, Math.max(1, m * 0.07)); q.globalAlpha = 1;
        break;
      case 'wheel':
        q.strokeStyle = f.ec; q.lineWidth = Math.max(0.8, m * 0.03); q.beginPath(); q.arc(cx, cy, m * 0.1, 0, TAU); q.stroke(); break;
      case 'star':
        q.fillStyle = f.ec; star(q, X + w * 0.27, Y + h * 0.27, m * 0.14); break;
      default: break;
    }
  }

  // ---------------------------------------------------------------- layout
  const PILLARS = [
    { x: 140, band: 'P2', color: '#1f6feb', vert: 'COMPACT ONLY', vcol: '#1f6feb' },
    { x: 560, band: 'LEVEL 4', color: '#b8322a', vert: 'NO IDLING', vcol: '#b8322a' },
    { x: 980, band: 'P2', color: '#1f6feb', vert: 'RESERVED: G20', vcol: '#a7790a' },
    { x: 1400, band: 'LEVEL 4', color: '#b8322a', vert: 'COMPACT ONLY', vcol: '#2e8b57' }
  ];
  const PILLAR_W = 74;
  const BAYS = [177, 597, 1017];
  const SEAT = 38, ARM = 12;
  const COUCH_COLS = ['#5b3420', '#7a1f2b', '#26344f', '#3d5530', '#6a4424', '#4a2340', '#2c2c31'];
  const COUCHES = [], SEATS = [], SEAT_FACE = [], TABLES = [];
  (function layoutSeats() {
    let ci = 0;
    function couch(x0, n) {
      COUCHES.push({ x0: x0, n: n, color: COUCH_COLS[ci++ % COUCH_COLS.length] });
      for (let k = 0; k < n; k++) { SEATS.push(x0 + ARM + SEAT / 2 + k * SEAT); SEAT_FACE.push(k < n / 2 ? 1 : -1); }
      return x0 + n * SEAT + 2 * ARM;
    }
    BAYS.forEach(function (b, i) {
      const e = couch(b + 16, 4);
      TABLES.push({ x: e + 15, bong: i === 1 });
      couch(e + 30, 2);
    });
    const e = couch(1467, 3);
    TABLES.push({ x: e + 18, bong: true });
  })();
  // 21 seats: ladder 0..19 then the player (#20, menus only)

  const TVS = [];
  for (let r = 0; r < 2; r++) for (let c = 0; c < 4; c++) TVS.push({ x: 607 + c * 82, y: 350 + r * 50, w: 76, h: 45 });
  const TV_CX = 770;
  const ARCADES = [1046, 1090, 1134];
  const TENT_CX = 1507;
  const POPCORN_CX = 1612;

  const LAMPS = [];
  for (let lx = 170; lx < CEIL_W; lx += 300) LAMPS.push(lx);
  const FLICKER_LAMP = 3;
  const STRING_SPANS = [[170, 470], [470, 770], [1070, 1370]];
  const BUNTING_SPANS = [[20, 300], [560, 860], [1180, 1440], [1700, 1890]];
  const BULBS = [];

  const SIGNS = [
    { text: 'THE CAVE', color: '#ff2bd6', size: 24, layer: 'mid', x: TV_CX, y: 321, seed: 1, dim: 1 },
    { text: 'G20 LOUNGE', color: '#39ff6a', size: 16, layer: 'mid', x: 1190, y: 321, seed: 2, dim: 1 },
    { text: 'PUFF PUFF PASS', color: '#3fd7ff', size: 13, layer: 'mid', x: 313, y: 360, seed: 3, dim: 0.8 },
    { text: 'OPEN 24/7', color: '#ffb347', size: 10, layer: 'mid', x: 1600, y: 364, seed: 5, dim: 0.8 },
    { text: 'NO PARKING — SESH ONLY', color: '#ff5a3c', size: 13, layer: 'ceil', x: 1000, y: 150, seed: 4, dim: 1 }
  ];

  const STALL_LABELS = ['G7', 'NATO', 'G20', 'BRICS', 'UN', 'MAYOR', 'EU', 'OPEC', 'APEC', 'DAVOS', 'G20'];
  const FRONT_P = [-130, 650, 1430, 2210], FP_W = 170;

  // ---------------------------------------------------------------- state
  const L = {};
  let ready = false, failed = false, frame = 0;
  let tickerW = 0;
  const specCache = [];
  const SPR_W = 110, SPR_H = 150, SPR_AX = 55, SPR_AY = 140;
  let dfBroken = false;

  // ---------------------------------------------------------------- sprites
  function makeGlow(col) {
    const c = mk(128, 128), q = c.getContext('2d');
    const g = q.createRadialGradient(64, 64, 0, 64, 64, 64);
    g.addColorStop(0, hexA(col, 1)); g.addColorStop(0.35, hexA(col, 0.45)); g.addColorStop(1, hexA(col, 0));
    q.fillStyle = g; q.fillRect(0, 0, 128, 128);
    return c;
  }
  function makeStreak(col) {
    // vertical reflection streak: bright at top, fading down & sideways
    const c = mk(64, 128), q = c.getContext('2d');
    q.save(); q.scale(1, 2);
    const g = q.createRadialGradient(32, 2, 0, 32, 2, 62);
    g.addColorStop(0, hexA(col, 0.9)); g.addColorStop(0.4, hexA(col, 0.3)); g.addColorStop(1, hexA(col, 0));
    q.fillStyle = g; q.fillRect(0, 0, 64, 64);
    q.restore();
    return c;
  }
  function makeHaze(seed) {
    const c = mk(1024, 256), q = c.getContext('2d'), R = rng(seed);
    for (let i = 0; i < 48; i++) {
      const bx = R() * 1024, by = 50 + R() * 156, r = 40 + R() * 110, a = 0.05 + R() * 0.08;
      for (let k = -1; k <= 1; k++) {
        const x = bx + k * 1024;
        if (x + r < 0 || x - r > 1024) continue;
        const g = q.createRadialGradient(x, by, 0, x, by, r);
        g.addColorStop(0, 'rgba(220,230,220,' + a + ')'); g.addColorStop(1, 'rgba(220,230,220,0)');
        q.fillStyle = g; q.fillRect(x - r, by - r, r * 2, r * 2);
      }
    }
    // soft vertical fade so tiles never show a hard top/bottom edge
    q.globalCompositeOperation = 'destination-in';
    const f = q.createLinearGradient(0, 0, 0, 256);
    f.addColorStop(0, 'rgba(0,0,0,0)'); f.addColorStop(0.3, 'rgba(0,0,0,1)'); f.addColorStop(0.7, 'rgba(0,0,0,1)'); f.addColorStop(1, 'rgba(0,0,0,0)');
    q.fillStyle = f; q.fillRect(0, 0, 1024, 256);
    q.globalCompositeOperation = 'source-over';
    return c;
  }
  function makeNeon(sg) {
    const fnt = fDisp(sg.size);
    const mq = mk(4, 4).getContext('2d'); mq.font = fnt;
    const tw = Math.ceil(mq.measureText(sg.text).width);
    const bw = tw + sg.size * 0.9, bh = sg.size * 1.5;
    const pad = Math.round(sg.size * 1.6);
    const w = Math.ceil(bw + pad * 2), h = Math.ceil(bh + pad * 2);
    const off = mk(w, h), on = mk(w, h);
    // OFF: backing board + dead tubes
    let q = off.getContext('2d');
    rr(q, pad, pad, bw, bh, 5); q.fillStyle = 'rgba(10,10,14,0.88)'; q.fill();
    q.strokeStyle = 'rgba(255,255,255,0.09)'; q.lineWidth = 1; q.stroke();
    q.fillStyle = 'rgba(200,200,200,0.35)';
    q.fillRect(pad + 3, pad + 3, 2, 2); q.fillRect(pad + bw - 5, pad + 3, 2, 2);
    q.fillRect(pad + 3, pad + bh - 5, 2, 2); q.fillRect(pad + bw - 5, pad + bh - 5, 2, 2);
    q.font = fnt; q.textAlign = 'center'; q.textBaseline = 'middle';
    const ty = h / 2 + sg.size * 0.05;
    q.lineWidth = Math.max(1, sg.size * 0.08); q.strokeStyle = hexA(sg.color, 0.3); q.strokeText(sg.text, w / 2, ty);
    // ON: halo + glowing tubes (shadowBlur only here, once)
    q = on.getContext('2d');
    q.save(); q.translate(w / 2, h / 2); q.scale(w / 2, h / 2);
    const g = q.createRadialGradient(0, 0, 0, 0, 0, 1);
    g.addColorStop(0, hexA(sg.color, 0.28)); g.addColorStop(0.5, hexA(sg.color, 0.09)); g.addColorStop(1, hexA(sg.color, 0));
    q.fillStyle = g; q.beginPath(); q.arc(0, 0, 1, 0, TAU); q.fill();
    q.restore();
    q.font = fnt; q.textAlign = 'center'; q.textBaseline = 'middle';
    q.shadowColor = sg.color; q.shadowBlur = sg.size * 0.7;
    if (sg.size >= 16) {
      q.strokeStyle = sg.color; q.lineWidth = sg.size * 0.1;
      q.strokeText(sg.text, w / 2, ty); q.strokeText(sg.text, w / 2, ty);
      q.shadowBlur = 0; q.strokeStyle = 'rgba(255,255,255,0.85)'; q.lineWidth = Math.max(0.8, sg.size * 0.035);
      q.strokeText(sg.text, w / 2, ty);
    } else {
      q.fillStyle = sg.color; q.fillText(sg.text, w / 2, ty); q.fillText(sg.text, w / 2, ty);
      q.shadowBlur = 0; q.fillStyle = 'rgba(255,255,255,0.45)'; q.fillText(sg.text, w / 2, ty);
    }
    return { off: off, on: on, w: w, h: h };
  }

  // ---------------------------------------------------------------- FAR layer (0.2x): deep garage, spiral ramp, skyline
  function renderFar() {
    const c = mk(FAR_W, FAR_H), q = c.getContext('2d'), R = rng(7);
    let gr = q.createLinearGradient(0, 0, 0, FAR_H);
    gr.addColorStop(0, '#07080b'); gr.addColorStop(0.3, '#101116'); gr.addColorStop(0.72, '#1f1a15'); gr.addColorStop(1, '#2a221a');
    q.fillStyle = gr; q.fillRect(0, 0, FAR_W, FAR_H);

    // open side of the garage: the city at night, far away
    const ox = 1040, oy = 140, ow = 300, oh = 156;
    gr = q.createLinearGradient(0, oy, 0, oy + oh);
    gr.addColorStop(0, '#070b24'); gr.addColorStop(0.55, '#1d1640'); gr.addColorStop(1, '#4a2238');
    q.fillStyle = gr; q.fillRect(ox, oy, ow, oh);
    q.fillStyle = 'rgba(255,255,255,0.55)';
    for (let i = 0; i < 26; i++) q.fillRect(ox + R() * ow, oy + R() * oh * 0.4, 1, 1);
    radial(q, ox + 236, oy + 34, 40, '#ffecc8', 0.25);
    q.fillStyle = '#f3ead2'; q.beginPath(); q.arc(ox + 236, oy + 34, 10, 0, TAU); q.fill();
    // needle-topped tower
    const tx = ox + 118;
    q.fillStyle = '#0c0e1a';
    q.fillRect(tx - 11, oy + 40, 22, oh - 40); q.fillRect(tx - 7, oy + 22, 14, 20); q.fillRect(tx - 3, oy + 8, 6, 16); q.fillRect(tx - 1, oy - 4, 2, 14);
    q.fillStyle = 'rgba(255,60,60,0.9)'; q.fillRect(tx - 1, oy - 6, 2, 2);
    q.fillStyle = 'rgba(255,210,130,0.8)';
    for (let wy = oy + 46; wy < oy + oh - 4; wy += 6) for (let wx = tx - 8; wx < tx + 8; wx += 4) if (R() < 0.4) q.fillRect(wx, wy, 2, 2);
    let bx = ox - 4;
    while (bx < ox + ow) {
      const bw = 12 + R() * 22, bh = 26 + R() * 70;
      if (Math.abs(bx + bw / 2 - tx) > 22) {
        q.fillStyle = '#0a0c17'; q.fillRect(bx, oy + oh - bh, bw, bh);
        q.fillStyle = 'rgba(255,205,120,0.75)';
        for (let wy = oy + oh - bh + 5; wy < oy + oh - 4; wy += 6)
          for (let wx = bx + 3; wx < bx + bw - 3; wx += 5) if (R() < 0.3) q.fillRect(wx, wy, 2, 2);
      }
      bx += bw + 1;
    }
    q.fillStyle = 'rgba(60,40,40,0.22)'; q.fillRect(ox, oy, ow, oh);
    q.fillStyle = '#141519'; q.fillRect(ox - 8, oy - 8, ow + 16, 8); q.fillRect(ox - 8, oy + oh, ow + 16, 10);

    // far ceiling with rows of distant lamps
    q.fillStyle = '#0b0c0f'; q.fillRect(0, 0, FAR_W, 98);
    q.fillStyle = '#1a1b20'; q.fillRect(0, 96, FAR_W, 5);
    for (let lx = 14; lx < FAR_W; lx += 52) { radial(q, lx, 104, 12, '#ffaa50', 0.5); q.fillStyle = '#ffd59a'; q.fillRect(lx - 3, 102, 6, 2); }
    for (let lx = 0; lx < FAR_W; lx += 34) { q.fillStyle = 'rgba(255,190,110,0.35)'; q.fillRect(lx, 122, 4, 1); }

    // spiral ramp shaft opening in the far ceiling
    const rcx = 520, base = 300, R0 = 120, ry = 16, pitch = 12, th1 = Math.PI * 6.2;
    q.fillStyle = '#040405'; q.beginPath(); q.ellipse(rcx, 99, R0 + 22, 10, 0, 0, TAU); q.fill();

    // distant pillar rows
    for (let px = 10; px < FAR_W; px += 64) {
      q.fillStyle = '#1b1a1b'; q.fillRect(px, 118, 9, 176);
      q.fillStyle = 'rgba(255,170,90,0.12)'; q.fillRect(px + 7, 118, 2, 176);
    }
    for (let px = 40; px < FAR_W; px += 150) {
      gr = q.createLinearGradient(px, 0, px + 22, 0);
      gr.addColorStop(0, '#121316'); gr.addColorStop(0.6, '#24262a'); gr.addColorStop(1, '#17181b');
      q.fillStyle = gr; q.fillRect(px, 100, 22, 200);
      q.fillStyle = 'rgba(255,170,90,0.16)'; q.fillRect(px + 19, 100, 2, 200);
      q.fillStyle = 'rgba(245,196,0,0.25)'; q.fillRect(px, 250, 22, 6);
    }
    // light pools on the distant floor
    for (let lx = 60; lx < FAR_W; lx += 200) {
      q.save(); q.translate(lx, 294); q.scale(1, 0.12);
      radial(q, 0, 0, 90, '#ffa850', 0.22); q.restore();
    }

    // spiral ramp
    gr = q.createLinearGradient(rcx - 24, 0, rcx + 24, 0);
    gr.addColorStop(0, '#111214'); gr.addColorStop(0.55, '#2a2b2f'); gr.addColorStop(1, '#141517');
    function helix(front, col, lw, dy) {
      q.strokeStyle = col; q.lineWidth = lw; q.beginPath();
      let pen = false;
      for (let th = 0; th <= th1; th += 0.04) {
        const s = Math.sin(th), isF = s < 0;
        const px = rcx + R0 * Math.cos(th), py = base - th * pitch + ry * s + dy;
        if (isF === front) { if (!pen) { q.moveTo(px, py); pen = true; } else q.lineTo(px, py); } else pen = false;
      }
      q.stroke();
    }
    helix(false, '#19181a', 10, 0);
    q.fillStyle = gr; q.fillRect(rcx - 24, 60, 48, base - 60);
    q.fillStyle = '#1d7a3a'; q.fillRect(rcx - 12, 238, 24, 11);
    q.fillStyle = '#e8ffe8'; q.font = fBody(8); q.textAlign = 'center'; q.textBaseline = 'middle'; q.fillText('UP ▲', rcx, 244);
    helix(true, '#3a342d', 10, 0);
    helix(true, '#141312', 2, 6);
    helix(true, 'rgba(255,179,71,0.55)', 1.5, -6);
    for (let th = 0.3; th < th1; th += 0.55) {
      if (Math.sin(th) >= 0) continue;
      const px = rcx + R0 * Math.cos(th), py = base - th * pitch + ry * Math.sin(th) - 6;
      radial(q, px, py, 7, '#ffb347', 0.7);
    }

    // atmospheric haze: far things wash into sodium murk
    gr = q.createLinearGradient(0, 120, 0, FAR_H);
    gr.addColorStop(0, 'rgba(140,110,80,0)'); gr.addColorStop(0.6, 'rgba(150,110,70,0.12)'); gr.addColorStop(1, 'rgba(120,90,60,0.2)');
    q.fillStyle = gr; q.fillRect(0, 120, FAR_W, FAR_H - 120);
    return c;
  }

  // ---------------------------------------------------------------- MID layer (0.5x) — back part: banners, couches
  function drawCouch(q, x0, n, fy, color) {
    const w = n * SEAT + 2 * ARM;
    const dk = shade(color, 0.6), lt = shade(color, 1.35);
    q.fillStyle = 'rgba(0,0,0,0.45)'; q.beginPath(); q.ellipse(x0 + w / 2, fy, w / 2 + 6, 4, 0, 0, TAU); q.fill();
    q.fillStyle = '#111'; q.fillRect(x0 + 6, fy - 6, 5, 6); q.fillRect(x0 + w - 11, fy - 6, 5, 6);
    rr(q, x0 + 4, fy - 66, w - 8, 46, 9); q.fillStyle = dk; q.fill();
    for (let k = 0; k < n; k++) {
      const sx = x0 + ARM + k * SEAT;
      const g = q.createLinearGradient(0, fy - 62, 0, fy - 28);
      g.addColorStop(0, lt); g.addColorStop(1, color);
      rr(q, sx + 2, fy - 62, SEAT - 4, 34, 8); q.fillStyle = g; q.fill();
      q.fillStyle = dk;
      q.beginPath(); q.arc(sx + SEAT / 2 - 8, fy - 48, 1.4, 0, TAU); q.arc(sx + SEAT / 2 + 8, fy - 48, 1.4, 0, TAU); q.fill();
    }
    rr(q, x0 + 2, fy - 30, w - 4, 24, 6); q.fillStyle = color; q.fill();
    for (let k = 0; k < n; k++) {
      rr(q, x0 + ARM + k * SEAT + 1, fy - 31, SEAT - 2, 9, 4); q.fillStyle = lt; q.fill();
    }
    q.fillStyle = 'rgba(0,0,0,0.25)'; q.fillRect(x0 + 3, fy - 16, w - 6, 10);
    for (let s = 0; s < 2; s++) {
      const ax = s ? x0 + w - ARM - 4 : x0;
      rr(q, ax, fy - 46, ARM + 4, 40, 7); q.fillStyle = color; q.fill();
      rr(q, ax, fy - 46, ARM + 4, 9, 5); q.fillStyle = lt; q.fill();
    }
    q.fillStyle = 'rgba(255,220,170,0.10)'; q.fillRect(x0 + 8, fy - 65, w - 16, 2);
  }
  function drawSideTable(q, x, fy, bong) {
    q.fillStyle = '#2a1c14'; q.fillRect(x - 11, fy - 26, 22, 4); q.fillRect(x - 9, fy - 22, 3, 22); q.fillRect(x + 6, fy - 22, 3, 22);
    const lx = x - 4;
    radial(q, lx, fy - 50, 36, '#ffd696', 0.32);
    q.fillStyle = '#c9a46a'; q.fillRect(lx - 1, fy - 44, 2, 18); q.fillRect(lx - 4, fy - 28, 8, 2);
    q.beginPath(); q.moveTo(lx - 9, fy - 44); q.lineTo(lx + 9, fy - 44); q.lineTo(lx + 6, fy - 56); q.lineTo(lx - 6, fy - 56); q.closePath();
    q.fillStyle = '#f1d6a0'; q.fill();
    if (bong) {
      const bx = x + 6;
      q.fillStyle = 'rgba(120,220,200,0.55)';
      q.fillRect(bx - 2, fy - 50, 4, 20);
      q.beginPath(); q.ellipse(bx, fy - 30, 6, 4, 0, 0, TAU); q.fill();
      q.strokeStyle = 'rgba(120,220,200,0.7)'; q.lineWidth = 1.2; q.beginPath(); q.moveTo(bx - 3, fy - 32); q.lineTo(bx - 8, fy - 38); q.stroke();
      q.fillStyle = 'rgba(255,255,255,0.5)'; q.fillRect(bx - 1, fy - 48, 1, 14);
    }
  }
  function drawBanner(q, cx, f) {
    const w = 42, h = 96, top = 70, x0 = cx - w / 2;
    q.strokeStyle = 'rgba(30,30,34,0.9)'; q.lineWidth = 1;
    q.beginPath(); q.moveTo(x0 + 4, 0); q.lineTo(x0 + 4, top); q.moveTo(x0 + w - 4, 0); q.lineTo(x0 + w - 4, top); q.stroke();
    q.fillStyle = '#2a2a2e'; q.fillRect(x0 - 3, top - 3, w + 6, 4);
    q.save();
    q.beginPath(); q.moveTo(x0, top); q.lineTo(x0 + w, top); q.lineTo(x0 + w, top + h); q.lineTo(cx, top + h - 14); q.lineTo(x0, top + h); q.closePath(); q.clip();
    drawFlag(q, f, x0, top, w, h);
    for (let k = 0; k < 4; k++) { q.fillStyle = k % 2 ? 'rgba(0,0,0,0.2)' : 'rgba(255,255,255,0.06)'; q.fillRect(x0 + k * w / 4, top, w / 8, h); }
    q.fillStyle = 'rgba(8,8,12,0.38)'; q.fillRect(x0, top, w, h);
    const g = q.createLinearGradient(0, top + h - 40, 0, top + h);
    g.addColorStop(0, 'rgba(255,179,71,0)'); g.addColorStop(1, 'rgba(255,179,71,0.14)');
    q.fillStyle = g; q.fillRect(x0, top + h - 40, w, 40);
    q.restore();
  }
  function renderMidBack() {
    const c = mk(MID_W, MIDB_H), q = c.getContext('2d');
    const bxs = [];
    BAYS.forEach(function (b) { bxs.push(b + 70, b + 276); });
    bxs.push(1437 + 70, 1437 + 200);
    bxs.forEach(function (x, i) { drawBanner(q, x, FLAGS[BANNER_FLAGS[i % BANNER_FLAGS.length]]); });
    // potted palm on the left end of the deck
    q.fillStyle = '#3a2a1e'; q.fillRect(62, DECK_Y - 22, 22, 22);
    q.strokeStyle = '#1f3a22'; q.lineWidth = 3;
    for (let i = 0; i < 6; i++) {
      const a = -Math.PI / 2 + (i - 2.5) * 0.4;
      q.beginPath(); q.moveTo(73, DECK_Y - 22); q.quadraticCurveTo(73 + Math.cos(a) * 20, DECK_Y - 22 + Math.sin(a) * 34, 73 + Math.cos(a) * 34, DECK_Y - 30 + Math.sin(a) * 26); q.stroke();
    }
    COUCHES.forEach(function (cc) { drawCouch(q, cc.x0, cc.n, DECK_Y, cc.color); });
    TABLES.forEach(function (t) { drawSideTable(q, t.x, DECK_Y, t.bong); });
    return c;
  }

  // ---------------------------------------------------------------- MID layer (0.5x) — front part: deck, under-deck lounge, pillars
  function drawPillar(q, cx, top, bot, w, o) {
    const x0 = cx - w / 2;
    let g = q.createLinearGradient(x0, 0, x0 + w, 0);
    g.addColorStop(0, '#1c1e23'); g.addColorStop(0.18, '#3b3f47'); g.addColorStop(0.5, '#555a63'); g.addColorStop(0.82, '#40444c'); g.addColorStop(1, '#202227');
    q.fillStyle = g; q.fillRect(x0, top, w, bot - top);
    q.beginPath(); q.moveTo(x0 - 10, top); q.lineTo(x0 + w + 10, top); q.lineTo(x0 + w, top + 22); q.lineTo(x0, top + 22); q.closePath(); q.fill();
    q.fillStyle = 'rgba(255,179,71,0.22)'; q.fillRect(x0 + w - 5, top, 3, bot - top);
    q.fillStyle = 'rgba(120,150,255,0.06)'; q.fillRect(x0 + 2, top, 3, bot - top);
    q.fillStyle = 'rgba(0,0,0,0.18)';
    for (let yy = top + 40; yy < bot; yy += 64) q.fillRect(x0, yy, w, 1);
    const R = rng((cx * 7 + w) | 0);
    const nSpeck = Math.floor(w * (bot - top) / 90);
    for (let i = 0; i < nSpeck; i++) {
      q.fillStyle = R() < 0.5 ? 'rgba(0,0,0,0.12)' : 'rgba(255,255,255,0.05)';
      q.fillRect(x0 + R() * w, top + R() * (bot - top), 1 + R() * 2, 1 + R() * 2);
    }
    for (let i = 0; i < 3; i++) {
      const sx = x0 + 6 + R() * (w - 12), sy = top + 30 + R() * 60, sh = 60 + R() * 90;
      const g2 = q.createLinearGradient(0, sy, 0, sy + sh);
      g2.addColorStop(0, 'rgba(0,0,0,0.16)'); g2.addColorStop(1, 'rgba(0,0,0,0)');
      q.fillStyle = g2; q.fillRect(sx, sy, 3 + R() * 4, sh);
    }
    if (o.band) {
      q.fillStyle = o.color; q.fillRect(x0, o.bandY, w, o.bandH);
      q.fillStyle = 'rgba(255,255,255,0.15)'; q.fillRect(x0, o.bandY, w, 2);
      q.fillStyle = 'rgba(0,0,0,0.25)'; q.fillRect(x0, o.bandY + o.bandH - 2, w, 2);
      q.fillStyle = '#ffffff'; q.font = fDisp(o.bandSize); q.textAlign = 'center'; q.textBaseline = 'middle';
      fitText(q, o.band, cx, o.bandY + o.bandH / 2 + 1, w - 10);
    }
    if (o.vert) {
      q.save(); q.translate(cx, o.vertY); q.rotate(-Math.PI / 2);
      q.font = fDisp(o.vertSize);
      const tw = Math.min(q.measureText(o.vert).width, o.vertMax);
      q.fillStyle = hexA(o.vcol, 0.75); q.fillRect(-tw / 2 - 6, -o.vertSize * 0.75, tw + 12, o.vertSize * 1.5);
      q.fillStyle = 'rgba(255,255,255,0.85)'; q.textAlign = 'center'; q.textBaseline = 'middle';
      fitText(q, o.vert, 0, 1, o.vertMax);
      q.restore();
    }
    if (o.guard) hazard(q, x0, bot - o.guard, w, o.guard, 0.9);
    g = q.createLinearGradient(0, bot - 50, 0, bot);
    g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(0,0,0,0.35)');
    q.fillStyle = g; q.fillRect(x0, bot - 50, w, 50);
  }
  function fanLeaf(q, cx, cy, r) {
    for (let j = -3; j <= 3; j++) {
      const a = -Math.PI / 2 + j * 0.42, len = r * (1 - Math.abs(j) * 0.18);
      q.save(); q.translate(cx, cy); q.rotate(a);
      q.beginPath(); q.ellipse(len / 2, 0, len / 2, len * 0.11 + 0.8, 0, 0, TAU); q.fill();
      q.restore();
    }
  }
  function plant(q, bx, by, s) {
    q.fillStyle = '#2a1d16'; q.fillRect(bx - 7 * s, by - 10 * s, 14 * s, 10 * s);
    q.strokeStyle = '#0d2a14'; q.lineWidth = 2;
    q.beginPath(); q.moveTo(bx, by - 10 * s); q.lineTo(bx, by - 70 * s); q.stroke();
    q.fillStyle = '#0f3a1a';
    for (let k = 0; k < 4; k++) fanLeaf(q, bx + (k % 2 ? 4 : -4) * s, by - (24 + k * 13) * s, (18 - k * 3) * s);
  }
  function renderMidFront() {
    const c = mk(MID_W, MIDF_H), q = c.getContext('2d'), R = rng(99);
    // under-deck back wall
    let g = q.createLinearGradient(0, DECK_B, 0, BACK_Y);
    g.addColorStop(0, '#15171b'); g.addColorStop(1, '#20232a');
    q.fillStyle = g; q.fillRect(0, DECK_B, MID_W, BACK_Y - DECK_B);
    q.fillStyle = 'rgba(0,0,0,0.3)';
    for (let x = 30; x < MID_W; x += 120) q.fillRect(x, DECK_B, 1, BACK_Y - DECK_B);
    q.fillStyle = 'rgba(31,111,235,0.35)'; q.fillRect(0, 446, MID_W, 7);
    q.fillStyle = 'rgba(245,196,0,0.22)'; q.fillRect(0, 455, MID_W, 2);
    q.fillStyle = '#0f1013'; q.fillRect(0, BACK_Y - 8, MID_W, 8);
    q.fillStyle = '#3a3d43'; q.fillRect(0, 352, MID_W, 3);
    q.fillStyle = 'rgba(255,255,255,0.08)'; q.fillRect(0, 352, MID_W, 1);
    // recessed under-deck lights
    for (let x = 70; x < MID_W; x += 140) {
      q.fillStyle = '#ffcf8a'; q.fillRect(x - 8, DECK_B, 16, 2);
      g = q.createLinearGradient(0, DECK_B, 0, 430);
      g.addColorStop(0, 'rgba(255,200,130,0.16)'); g.addColorStop(1, 'rgba(255,200,130,0)');
      q.fillStyle = g; q.beginPath(); q.moveTo(x - 8, DECK_B); q.lineTo(x + 8, DECK_B); q.lineTo(x + 40, 430); q.lineTo(x - 40, 430); q.closePath(); q.fill();
    }

    // --- vending machine (left end)
    rr(q, 46, 372, 54, 108, 3); q.fillStyle = '#1c2a4a'; q.fill();
    q.fillStyle = 'rgba(160,210,255,0.35)'; q.fillRect(51, 388, 34, 78);
    const snack = ['#e74c3c', '#f1c40f', '#2ecc71', '#e67e22', '#9b59b6'];
    for (let r = 0; r < 5; r++) for (let k = 0; k < 4; k++) { q.fillStyle = snack[(r + k) % 5]; q.fillRect(53 + k * 8, 392 + r * 15, 6, 9); }
    q.fillStyle = '#0d1424'; q.fillRect(88, 392, 9, 30); q.fillStyle = '#39ff6a'; q.fillRect(89, 394, 7, 3);
    q.fillStyle = '#c0392b'; q.fillRect(48, 375, 50, 11);
    q.fillStyle = '#fff'; q.font = fDisp(7); q.textAlign = 'center'; q.textBaseline = 'middle'; fitText(q, 'MUNCHIES', 73, 381, 46);

    // --- bar (bay A)
    g = q.createLinearGradient(0, 372, 0, 430);
    g.addColorStop(0, 'rgba(255,170,80,0.10)'); g.addColorStop(1, 'rgba(255,170,80,0.28)');
    q.fillStyle = '#1a120d'; q.fillRect(190, 372, 246, 60);
    q.fillStyle = g; q.fillRect(192, 374, 242, 56);
    const BOTTLES = ['#3f8f4f', '#a0522d', '#d4a017', '#6b8e9f', '#8b1a1a', '#e8e8d0'];
    for (let s = 0; s < 2; s++) {
      const sy = 398 + s * 22;
      q.fillStyle = '#3a2618'; q.fillRect(194, sy, 238, 3);
      for (let bx = 198; bx < 426; bx += 7 + R() * 4) {
        const bh = 10 + R() * 8, bw = 4 + R() * 2;
        q.fillStyle = BOTTLES[(R() * 6) | 0]; q.fillRect(bx, sy - bh, bw, bh); q.fillRect(bx + bw / 2 - 1, sy - bh - 4, 2, 4);
        q.fillStyle = 'rgba(255,255,255,0.25)'; q.fillRect(bx + 1, sy - bh + 2, 1, bh - 4);
      }
    }
    q.fillStyle = '#7a5230'; q.fillRect(184, 430, 258, 6);
    q.fillStyle = 'rgba(255,230,190,0.35)'; q.fillRect(184, 430, 258, 1);
    q.fillStyle = '#2a1a12'; q.fillRect(188, 436, 250, 44);
    q.fillStyle = 'rgba(0,0,0,0.3)'; for (let x = 196; x < 436; x += 12) q.fillRect(x, 438, 2, 38);
    g = q.createLinearGradient(0, 466, 0, 480);
    g.addColorStop(0, 'rgba(63,215,255,0)'); g.addColorStop(1, 'rgba(63,215,255,0.45)');
    q.fillStyle = g; q.fillRect(188, 466, 250, 14);
    q.fillStyle = '#9fe9ff'; q.fillRect(188, 478, 250, 1);
    for (let k = 0; k < 3; k++) { const tx = 300 + k * 12; q.fillStyle = '#b8bcc4'; q.fillRect(tx, 418, 3, 12); q.fillStyle = '#222'; q.fillRect(tx - 1, 415, 5, 4); }
    for (let k = 0; k < 4; k++) {
      const sx = 214 + k * 58;
      q.fillStyle = '#18181b'; q.fillRect(sx - 1, 448, 3, 32); q.fillRect(sx - 7, 466, 15, 2); q.fillRect(sx - 8, 478, 17, 2);
      q.fillStyle = '#8e1b1b'; q.beginPath(); q.ellipse(sx, 447, 11, 4, 0, 0, TAU); q.fill();
      q.fillStyle = 'rgba(255,255,255,0.15)'; q.fillRect(sx - 7, 444, 10, 1);
    }
    // beer fridge
    rr(q, 448, 370, 62, 110, 4); q.fillStyle = '#202328'; q.fill();
    g = q.createLinearGradient(0, 378, 0, 470);
    g.addColorStop(0, '#d8efff'); g.addColorStop(1, '#6f9fd0');
    q.fillStyle = g; q.fillRect(454, 378, 50, 92);
    const CANS = ['#c0392b', '#bdc3c7', '#2980b9', '#27ae60', '#f39c12'];
    for (let s = 0; s < 4; s++) {
      q.fillStyle = 'rgba(40,60,80,0.6)'; q.fillRect(454, 398 + s * 20, 50, 2);
      for (let k = 0; k < 6; k++) { q.fillStyle = CANS[(s * 2 + k) % 5]; q.fillRect(456 + k * 8, 386 + s * 20, 6, 12); }
    }
    q.fillStyle = 'rgba(255,255,255,0.22)'; q.beginPath(); q.moveTo(458, 378); q.lineTo(470, 378); q.lineTo(456, 440); q.lineTo(454, 440); q.closePath(); q.fill();
    q.fillStyle = '#9aa0a8'; q.fillRect(500, 400, 2, 30);
    q.fillStyle = '#fff'; q.font = fDisp(7); q.textAlign = 'center'; q.textBaseline = 'middle'; q.fillText('COLD', 479, 374);

    // --- TV wall (bay B) + low sectional facing it
    q.fillStyle = '#1b1410'; q.fillRect(600, 344, 340, 108);
    q.fillStyle = 'rgba(255,255,255,0.03)'; for (let x = 602; x < 940; x += 8) q.fillRect(x, 344, 1, 108);
    TVS.forEach(function (tv) {
      rr(q, tv.x, tv.y, tv.w, tv.h, 3); q.fillStyle = '#0b0b0d'; q.fill();
      q.fillStyle = '#05070a'; q.fillRect(tv.x + 3, tv.y + 3, tv.w - 6, tv.h - 6);
      q.fillStyle = '#ff3b3b'; q.fillRect(tv.x + tv.w - 6, tv.y + tv.h - 2, 2, 1);
    });
    g = q.createLinearGradient(0, 452, 0, 480);
    g.addColorStop(0, '#4a2f1d'); g.addColorStop(1, '#25170e');
    rr(q, 618, 452, 304, 30, 10); q.fillStyle = g; q.fill();
    for (let k = 0; k < 6; k++) { rr(q, 624 + k * 49, 449, 46, 12, 6); q.fillStyle = '#563622'; q.fill(); }
    q.fillStyle = 'rgba(120,170,255,0.18)'; q.fillRect(620, 449, 300, 2);

    // --- arcade cabinets (bay C)
    const AC = ['#ff2bd6', '#39ff6a', '#3fd7ff'], AN = ['VETO', 'POLLS', 'SUMMIT'];
    ARCADES.forEach(function (cx, i) {
      q.fillStyle = '#16171c'; q.fillRect(cx - 19, 372, 38, 108);
      q.fillStyle = hexA(AC[i], 0.35); q.fillRect(cx - 19, 372, 3, 108); q.fillRect(cx + 16, 372, 3, 108);
      q.fillStyle = AC[i]; q.fillRect(cx - 17, 375, 34, 11);
      radial(q, cx, 380, 26, AC[i], 0.25);
      q.fillStyle = '#0b0b0d'; q.font = fDisp(7); q.textAlign = 'center'; q.textBaseline = 'middle'; fitText(q, AN[i], cx, 381, 30);
      q.fillStyle = '#050507'; q.fillRect(cx - 15, 391, 30, 26);
      q.fillStyle = '#2a2c33'; q.beginPath(); q.moveTo(cx - 19, 422); q.lineTo(cx + 19, 422); q.lineTo(cx + 22, 432); q.lineTo(cx - 22, 432); q.closePath(); q.fill();
      q.fillStyle = '#111'; q.fillRect(cx - 9, 418, 2, 6);
      q.fillStyle = '#e74c3c'; q.beginPath(); q.arc(cx - 8, 418, 2.5, 0, TAU); q.fill();
      q.fillStyle = '#f1c40f'; q.beginPath(); q.arc(cx + 4, 427, 2, 0, TAU); q.fill();
      q.fillStyle = '#3498db'; q.beginPath(); q.arc(cx + 10, 427, 2, 0, TAU); q.fill();
      q.fillStyle = '#0e0f12'; q.fillRect(cx - 9, 446, 18, 18);
      q.fillStyle = '#ff7a1a'; q.fillRect(cx - 5, 451, 3, 6); q.fillRect(cx + 2, 451, 3, 6);
    });
    // pool table + billiard lamp
    q.strokeStyle = '#111'; q.lineWidth = 1;
    q.beginPath(); q.moveTo(1230, DECK_B); q.lineTo(1230, 402); q.moveTo(1296, DECK_B); q.lineTo(1296, 402); q.stroke();
    g = q.createLinearGradient(0, 412, 0, 446);
    g.addColorStop(0, 'rgba(255,240,190,0.22)'); g.addColorStop(1, 'rgba(255,240,190,0.04)');
    q.fillStyle = g; q.beginPath(); q.moveTo(1206, 412); q.lineTo(1320, 412); q.lineTo(1348, 446); q.lineTo(1178, 446); q.closePath(); q.fill();
    rr(q, 1200, 400, 126, 12, 4); q.fillStyle = '#1e5a34'; q.fill();
    q.fillStyle = '#fff2c4'; q.fillRect(1206, 411, 114, 2);
    q.fillStyle = '#1f7a45'; q.fillRect(1182, 439, 162, 7);
    const BALLS = ['#f1c40f', '#2980b9', '#c0392b', '#8e44ad', '#e67e22', '#27ae60', '#111', '#fff'];
    for (let k = 0; k < 8; k++) { q.fillStyle = BALLS[k]; q.beginPath(); q.arc(1210 + k * 16 + (k > 5 ? 18 : 0), 437, 3.2, 0, TAU); q.fill(); }
    q.fillStyle = '#5a3a1e'; q.fillRect(1176, 445, 174, 16);
    q.fillStyle = 'rgba(255,220,160,0.25)'; q.fillRect(1176, 445, 174, 1);
    q.fillStyle = '#3d2714'; q.fillRect(1182, 461, 10, 19); q.fillRect(1334, 461, 10, 19); q.fillRect(1258, 461, 10, 19);
    q.strokeStyle = '#c8a878'; q.lineWidth = 2; q.beginPath(); q.moveTo(1356, 480); q.lineTo(1362, 380); q.stroke();

    // --- grow tent (right bay)
    const tx0 = 1452, tx1 = 1562, tt = 358;
    q.fillStyle = '#4a4d55'; q.fillRect(tx0 + 40, DECK_B, 14, tt - DECK_B);
    q.fillStyle = '#17171b'; q.fillRect(tx0, tt, tx1 - tx0, BACK_Y - tt);
    q.strokeStyle = 'rgba(200,200,210,0.25)'; q.lineWidth = 1; q.strokeRect(tx0 + 0.5, tt + 0.5, tx1 - tx0 - 1, BACK_Y - tt - 1);
    const ix0 = tx0 + 14, ix1 = tx1 - 14, iy0 = tt + 14;
    g = q.createLinearGradient(0, iy0, 0, BACK_Y);
    g.addColorStop(0, '#ffd2ff'); g.addColorStop(0.15, '#ff4fd8'); g.addColorStop(0.7, '#9b2cff'); g.addColorStop(1, '#3b0f5a');
    q.fillStyle = g; q.fillRect(ix0, iy0, ix1 - ix0, BACK_Y - 2 - iy0);
    q.fillStyle = '#fff0ff'; q.fillRect(ix0 + 6, iy0 + 3, ix1 - ix0 - 12, 3);
    plant(q, ix0 + 16, BACK_Y - 3, 0.95); plant(q, (ix0 + ix1) / 2 + 2, BACK_Y - 3, 1.1); plant(q, ix1 - 15, BACK_Y - 3, 0.9);
    rr(q, ix0 - 2, iy0 - 7, ix1 - ix0 + 4, 9, 4); q.fillStyle = '#222228'; q.fill();
    q.fillStyle = '#1d1d22'; q.beginPath(); q.moveTo(ix1 - 2, iy0); q.lineTo(ix1 + 10, iy0); q.lineTo(ix1 + 13, BACK_Y); q.lineTo(ix1 - 8, BACK_Y); q.closePath(); q.fill();
    q.fillStyle = 'rgba(230,200,255,0.25)'; q.fillRect(ix0, iy0, 1, BACK_Y - iy0);

    // --- popcorn machine
    const px0 = POPCORN_CX - 24;
    q.fillStyle = '#8e1b1b'; q.fillRect(px0, 446, 48, 28);
    q.fillStyle = '#f5c400'; q.fillRect(px0, 452, 48, 2); q.fillRect(px0, 466, 48, 2);
    q.fillStyle = '#111'; q.beginPath(); q.arc(px0 + 8, 476, 4, 0, TAU); q.arc(px0 + 40, 476, 4, 0, TAU); q.fill();
    q.fillStyle = '#a32020'; q.fillRect(px0 - 2, 400, 52, 6);
    q.fillStyle = 'rgba(255,214,120,0.45)'; q.fillRect(px0 + 2, 406, 44, 40);
    q.fillStyle = '#fff2c4';
    for (let k = 0; k < 40; k++) { q.beginPath(); q.arc(px0 + 4 + R() * 40, 446 - R() * 9, 1.6, 0, TAU); q.fill(); }
    q.fillStyle = '#b8bcc4'; q.beginPath(); q.arc(POPCORN_CX, 415, 6, 0, TAU); q.fill();
    q.fillStyle = '#a32020'; q.fillRect(px0, 406, 2, 40); q.fillRect(px0 + 46, 406, 2, 40);
    q.fillStyle = '#f5c400'; q.fillRect(px0 + 4, 391, 40, 9);
    q.fillStyle = '#a32020'; q.font = fDisp(7); q.textAlign = 'center'; q.textBaseline = 'middle'; fitText(q, 'POPCORN', POPCORN_CX, 396, 38);

    // shadow cast by the deck onto everything below it
    g = q.createLinearGradient(0, DECK_B, 0, DECK_B + 40);
    g.addColorStop(0, 'rgba(0,0,0,0.55)'); g.addColorStop(1, 'rgba(0,0,0,0)');
    q.fillStyle = g; q.fillRect(0, DECK_B, MID_W, 40);
    // floor contact shadow at the wall base
    g = q.createLinearGradient(0, BACK_Y - 16, 0, BACK_Y);
    g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(0,0,0,0.4)');
    q.fillStyle = g; q.fillRect(0, BACK_Y - 16, MID_W, 16);

    // --- deck slab (fascia)
    g = q.createLinearGradient(0, DECK_Y, 0, DECK_B);
    g.addColorStop(0, '#41454d'); g.addColorStop(0.5, '#33363d'); g.addColorStop(1, '#24272c');
    q.fillStyle = g; q.fillRect(0, DECK_Y, MID_W, DECK_B - DECK_Y);
    q.fillStyle = '#6a6f78'; q.fillRect(0, DECK_Y, MID_W, 2);
    hazard(q, 0, DECK_Y + 3, MID_W, 6, 0.85);
    q.fillStyle = 'rgba(0,0,0,0.35)'; q.fillRect(0, DECK_B - 3, MID_W, 3);
    for (let i = 0; i < 160; i++) { q.fillStyle = R() < 0.5 ? 'rgba(0,0,0,0.15)' : 'rgba(255,255,255,0.05)'; q.fillRect(R() * MID_W, DECK_Y + 10 + R() * 32, 2, 1); }
    q.font = fDisp(11); q.textAlign = 'center'; q.textBaseline = 'middle'; q.fillStyle = 'rgba(235,235,225,0.35)';
    q.fillText('P2 · VIP DECK', 360, 327); q.fillText('P2 · VIP DECK', 1560, 327);

    // --- glass railing in front of the couches
    q.fillStyle = 'rgba(150,190,215,0.06)'; q.fillRect(0, DECK_Y - 30, MID_W, 30);
    q.fillStyle = '#5d626b'; q.fillRect(0, DECK_Y - 32, MID_W, 3);
    q.fillStyle = 'rgba(255,220,170,0.35)'; q.fillRect(0, DECK_Y - 32, MID_W, 1);
    q.fillStyle = 'rgba(200,220,235,0.08)';
    for (let x = 0; x < MID_W; x += 90) { q.beginPath(); q.moveTo(x + 10, DECK_Y - 29); q.lineTo(x + 22, DECK_Y - 29); q.lineTo(x + 8, DECK_Y); q.lineTo(x - 4, DECK_Y); q.closePath(); q.fill(); }
    q.fillStyle = '#3e4249';
    for (let x = 28; x < MID_W; x += 64) q.fillRect(x, DECK_Y - 30, 3, 30);

    // --- pillars (last: they pass in front of the deck)
    PILLARS.forEach(function (p) {
      drawPillar(q, p.x, 34, BACK_Y + 2, PILLAR_W, {
        band: p.band, color: p.color, bandY: 192, bandH: 32, bandSize: 12,
        vert: p.vert, vcol: p.vcol, vertY: 404, vertSize: 10, vertMax: 96, guard: 22
      });
    });
    return c;
  }

  // ---------------------------------------------------------------- CEILING layer (0.75x)
  function catenary(a, b, y0, sag, s) { return { x: a + (b - a) * s, y: y0 + sag * 4 * s * (1 - s) }; }
  function renderCeil() {
    const c = mk(CEIL_W, CEIL_H), q = c.getContext('2d');
    let g = q.createLinearGradient(0, 0, 0, 64);
    g.addColorStop(0, '#0f1014'); g.addColorStop(1, '#23262c');
    q.fillStyle = g; q.fillRect(0, 0, CEIL_W, 64);
    q.fillStyle = 'rgba(0,0,0,0.25)'; for (let i = 0; i < CEIL_W; i += 46) q.fillRect(i, 0, 1, 64);
    q.fillStyle = 'rgba(255,179,71,0.10)'; q.fillRect(0, 62, CEIL_W, 2);
    // sprinkler main
    q.fillStyle = '#7a1c1c'; q.fillRect(0, 46, CEIL_W, 5);
    q.fillStyle = 'rgba(255,255,255,0.12)'; q.fillRect(0, 46, CEIL_W, 1);
    for (let x = 75; x < CEIL_W; x += 150) { q.fillStyle = '#8b6b2f'; q.fillRect(x - 1, 51, 3, 6); q.fillRect(x - 4, 57, 9, 2); }
    // transverse beams
    for (let bx = 60; bx < CEIL_W; bx += 260) {
      g = q.createLinearGradient(bx, 0, bx + 56, 0);
      g.addColorStop(0, '#1a1c21'); g.addColorStop(0.5, '#30343b'); g.addColorStop(1, '#1d1f24');
      q.fillStyle = g; q.fillRect(bx, 0, 56, 98);
      q.fillStyle = 'rgba(255,179,71,0.18)'; q.fillRect(bx, 95, 56, 3);
      q.fillStyle = 'rgba(0,0,0,0.35)'; q.fillRect(bx + 52, 0, 4, 98);
    }
    // big round duct (in front of beams)
    for (let x = 30; x < CEIL_W; x += 190) { q.fillStyle = '#3a3d43'; q.fillRect(x, 56, 3, 12); }
    g = q.createLinearGradient(0, 66, 0, 92);
    g.addColorStop(0, '#2b2f35'); g.addColorStop(0.35, '#7b8189'); g.addColorStop(0.55, '#5a5f67'); g.addColorStop(1, '#1e2126');
    q.fillStyle = g; q.fillRect(0, 66, CEIL_W, 26);
    for (let i = 20; i < CEIL_W; i += 64) {
      q.fillStyle = 'rgba(0,0,0,0.3)'; q.fillRect(i, 66, 2, 26);
      q.fillStyle = 'rgba(255,255,255,0.08)'; q.fillRect(i + 2, 66, 1, 26);
    }
    q.fillStyle = 'rgba(255,179,71,0.12)'; q.fillRect(0, 90, CEIL_W, 2);
    // conduit
    q.fillStyle = '#4a4d53'; q.fillRect(0, 95, CEIL_W, 2);

    // lamp fixtures
    LAMPS.forEach(function (lx) {
      q.fillStyle = '#16181c'; q.fillRect(lx - 14, 92, 2, 12); q.fillRect(lx + 12, 92, 2, 12);
      q.beginPath(); q.moveTo(lx - 26, 104); q.lineTo(lx + 26, 104); q.lineTo(lx + 20, 112); q.lineTo(lx - 20, 112); q.closePath();
      q.fillStyle = '#2b2d31'; q.fill();
      q.fillStyle = 'rgba(255,255,255,0.1)'; q.fillRect(lx - 25, 104, 50, 1);
      q.fillStyle = '#ffd08a'; q.fillRect(lx - 19, 111, 38, 3);
    });

    // bunting: little flags of every nation in the room
    let fi = 0;
    BUNTING_SPANS.forEach(function (sp) {
      const a = sp[0], b = Math.min(sp[1], CEIL_W - 4);
      q.strokeStyle = '#141414'; q.lineWidth = 1; q.beginPath();
      for (let s = 0; s <= 1.0001; s += 0.05) { const p = catenary(a, b, 100, 18, s); if (s === 0) q.moveTo(p.x, p.y); else q.lineTo(p.x, p.y); }
      q.stroke();
      const n = Math.floor((b - a) / 26);
      for (let k = 1; k < n; k++) {
        const p = catenary(a, b, 100, 18, k / n);
        drawFlag(q, FLAGS[FLAG_ORDER[fi++ % FLAG_ORDER.length]], p.x - 7, p.y, 14, 10);
        q.fillStyle = 'rgba(0,0,0,0.3)'; q.fillRect(p.x - 7, p.y, 14, 10);
      }
    });

    // string lights (static glow; a few twinkle per frame)
    const bulbGlow = makeGlow('#ffd98a');
    STRING_SPANS.forEach(function (sp) {
      const a = sp[0], b = sp[1];
      q.strokeStyle = '#0e0e0e'; q.lineWidth = 1; q.beginPath();
      for (let s = 0; s <= 1.0001; s += 0.04) { const p = catenary(a, b, 114, 26, s); if (s === 0) q.moveTo(p.x, p.y); else q.lineTo(p.x, p.y); }
      q.stroke();
      const n = 14;
      for (let k = 1; k < n; k++) {
        const p = catenary(a, b, 114, 26, k / n);
        BULBS.push({ x: p.x, y: p.y + 3 });
        q.globalAlpha = 0.55; q.drawImage(bulbGlow, p.x - 9, p.y - 6, 18, 18); q.globalAlpha = 1;
        q.fillStyle = '#fff2c8'; q.beginPath(); q.arc(p.x, p.y + 3, 1.8, 0, TAU); q.fill();
      }
    });

    // chains for the hanging neon sign
    const sg = SIGNS[4];
    q.strokeStyle = 'rgba(120,120,125,0.7)'; q.lineWidth = 1; q.setLineDash([2, 2]);
    q.beginPath(); q.moveTo(sg.x - 70, 92); q.lineTo(sg.x - 70, sg.y - 10); q.moveTo(sg.x + 70, 92); q.lineTo(sg.x + 70, sg.y - 10); q.stroke();
    q.setLineDash([]);

    // clearance bar
    const cbx = 1560;
    q.strokeStyle = 'rgba(120,120,125,0.7)'; q.setLineDash([2, 2]);
    q.beginPath(); q.moveTo(cbx - 70, 92); q.lineTo(cbx - 70, 118); q.moveTo(cbx + 70, 92); q.lineTo(cbx + 70, 118); q.stroke();
    q.setLineDash([]);
    hazard(q, cbx - 84, 118, 168, 14, 1);
    q.fillStyle = '#f5c400'; q.fillRect(cbx - 46, 117, 92, 16);
    q.fillStyle = '#111'; q.font = fDisp(9); q.textAlign = 'center'; q.textBaseline = 'middle'; fitText(q, 'CLEARANCE: HIGH', cbx, 125.5, 86);
    q.fillStyle = 'rgba(0,0,0,0.3)'; q.fillRect(cbx - 84, 130, 168, 2);
    return c;
  }
  function drawCone(q, lx, a) {
    const top = 112, bot = 486;
    const widths = [200, 145, 90], alphas = [0.09, 0.08, 0.08];
    for (let i = 0; i < 3; i++) {
      const g = q.createLinearGradient(0, top, 0, bot);
      g.addColorStop(0, 'rgba(255,179,71,' + (alphas[i] * 2.2 * a) + ')');
      g.addColorStop(0.45, 'rgba(255,160,60,' + (alphas[i] * 0.8 * a) + ')');
      g.addColorStop(1, 'rgba(255,160,60,0)');
      q.fillStyle = g;
      q.beginPath(); q.moveTo(lx - 19, top); q.lineTo(lx + 19, top); q.lineTo(lx + widths[i], bot); q.lineTo(lx - widths[i], bot); q.closePath(); q.fill();
    }
    const g2 = q.createRadialGradient(lx, 112, 0, lx, 112, 70);
    g2.addColorStop(0, 'rgba(255,205,130,' + (0.6 * a) + ')'); g2.addColorStop(1, 'rgba(255,205,130,0)');
    q.fillStyle = g2; q.fillRect(lx - 70, 42, 140, 140);
  }
  function renderCones() {
    const c = mk(CEIL_W, CEIL_H), q = c.getContext('2d');
    LAMPS.forEach(function (lx, i) { if (i !== FLICKER_LAMP) drawCone(q, lx, 1); });
    const one = mk(420, CEIL_H);
    drawCone(one.getContext('2d'), 210, 1);
    L.cone1 = one;
    return c;
  }

  // ---------------------------------------------------------------- foreground sprites
  function renderEdgePillar(label, vert, vcol) {
    const c = mk(150, 670), q = c.getContext('2d');
    drawPillar(q, 75, 0, 664, 128, {
      band: label, color: '#1f6feb', bandY: 250, bandH: 46, bandSize: 20,
      vert: vert, vcol: vcol, vertY: 470, vertSize: 15, vertMax: 160, guard: 54
    });
    // it's close to us: deepen the shading a touch
    const g = q.createLinearGradient(11, 0, 139, 0);
    g.addColorStop(0, 'rgba(0,0,0,0.35)'); g.addColorStop(0.5, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(0,0,0,0.3)');
    q.fillStyle = g; q.fillRect(11, 0, 128, 664);
    return c;
  }
  function renderFrontPillar() {
    const c = mk(FP_W, 800), q = c.getContext('2d');
    const g = q.createLinearGradient(0, 0, FP_W, 0);
    g.addColorStop(0, 'rgba(5,6,8,0)'); g.addColorStop(0.1, 'rgba(5,6,8,0.92)'); g.addColorStop(0.5, 'rgba(10,11,14,0.96)');
    g.addColorStop(0.86, 'rgba(14,13,12,0.94)'); g.addColorStop(0.92, 'rgba(70,45,20,0.7)'); g.addColorStop(1, 'rgba(5,6,8,0)');
    q.fillStyle = g; q.fillRect(0, 0, FP_W, 800);
    q.save(); q.globalAlpha = 0.18; hazard(q, FP_W * 0.1, 640, FP_W * 0.8, 70, 1); q.restore();
    q.fillStyle = 'rgba(31,111,235,0.14)'; q.fillRect(FP_W * 0.1, 260, FP_W * 0.8, 40);
    return c;
  }
  function renderVignette() {
    const c = mk(W, H), q = c.getContext('2d');
    let g = q.createRadialGradient(W / 2, H * 0.56, 260, W / 2, H * 0.56, 860);
    g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(0,0,0,0.55)');
    q.fillStyle = g; q.fillRect(0, 0, W, H);
    g = q.createLinearGradient(0, 0, 0, 90);
    g.addColorStop(0, 'rgba(0,0,0,0.38)'); g.addColorStop(1, 'rgba(0,0,0,0)');
    q.fillStyle = g; q.fillRect(0, 0, W, 90);
    g = q.createLinearGradient(0, 630, 0, H);
    g.addColorStop(0, 'rgba(210,220,210,0)'); g.addColorStop(1, 'rgba(210,220,210,0.05)');
    q.fillStyle = g; q.fillRect(0, 630, W, H - 630);
    return c;
  }

  // ---------------------------------------------------------------- build
  function build() {
    L.far = renderFar();
    L.midBack = renderMidBack();
    L.midFront = renderMidFront();
    L.ceil = renderCeil();
    L.cones = renderCones();
    L.haze1 = makeHaze(3);
    L.haze2 = makeHaze(21);
    L.glowBlue = makeGlow('#5aa0ff');
    L.glowPink = makeGlow('#ff4fd8');
    L.glowWarm = makeGlow('#ffd98a');
    L.streakWarm = makeStreak('#ffb347');
    L.streakBlue = makeStreak('#5aa0ff');
    L.streakPink = makeStreak('#ff4fd8');
    SIGNS.forEach(function (sg) { sg.sp = makeNeon(sg); sg.streak = makeStreak(sg.color); });
    L.edgeL = renderEdgePillar('LEVEL 4', 'COMPACT ONLY', '#b8322a');
    L.edgeR = renderEdgePillar('P2', 'RESERVED: G20', '#a7790a');
    L.frontPillar = renderFrontPillar();
    L.vig = renderVignette();
  }
  function ensure() {
    if (ready) return true;
    if (failed) return false;
    try { build(); ready = true; } catch (e) { failed = true; console.error('[Stage.init]', e); }
    return ready;
  }
  function fallback(ctx) {
    const g = ctx.createLinearGradient(0, 0, 0, H);
    g.addColorStop(0, '#0d0f14'); g.addColorStop(0.8, '#2a2d33'); g.addColorStop(1, '#3b3f47');
    ctx.fillStyle = g; ctx.fillRect(-60, -60, W + 120, H + 120);
  }

  // ---------------------------------------------------------------- animation helpers
  function flicker(t, seed) {
    const k = Math.floor(t * 14);
    const h1 = hash(k * 0.73 + seed * 17.1);
    const burst = hash(Math.floor(t * 0.5) * 1.31 + seed * 3.3);
    if (burst > 0.84 && h1 < 0.45) return 0.15 + h1;
    return 0.9 + 0.1 * Math.sin(t * 9 + seed);
  }
  function lampFlicker(t) {
    const burst = hash(Math.floor(t * 0.7) * 1.7 + 9) > 0.72;
    if (burst) return hash(Math.floor(t * 18) * 1.37) > 0.5 ? 1 : 0.2;
    return 0.95 + 0.05 * Math.sin(t * 50);
  }
  function drawHaze(ctx, img, off, y, h, a) {
    const tw = 1434;
    let x = -M - (((off % tw) + tw) % tw);
    ctx.globalAlpha = a;
    for (; x < W + M; x += tw) ctx.drawImage(img, x, y, tw, h);
    ctx.globalAlpha = 1;
  }

  const TICKER = 'BREAKING: TARIFFS ON TARIFFS  •  SUMMIT RUNS 9 HRS LATE  •  RENT FREEZE: STILL FROZEN  •  G20 COMMUNIQUE SAYS "VIBES"  •  ';
  const BARS = ['#c0c0c0', '#c0c000', '#00c0c0', '#00c000', '#c000c0', '#c00000', '#0000c0'];
  function drawTV(ctx, x, y, w, h, i, t, G) {
    const ch = (Math.floor(t / 6 + i * 0.61) + i * 2) % 7;
    ctx.save();
    ctx.beginPath(); ctx.rect(x, y, w, h); ctx.clip();
    switch (ch) {
      case 0: {
        const bw = w / 7;
        for (let k = 0; k < 7; k++) { ctx.fillStyle = BARS[k]; ctx.fillRect(x + k * bw, y, bw + 0.5, h * 0.72); }
        ctx.fillStyle = '#111'; ctx.fillRect(x, y + h * 0.72, w, h * 0.28);
        ctx.fillStyle = '#ddd'; ctx.fillRect(x + w * 0.1, y + h * 0.8, w * 0.2, h * 0.12);
        break;
      }
      case 1: {
        ctx.fillStyle = '#0e2a66'; ctx.fillRect(x, y, w, h);
        ctx.fillStyle = '#0a1a40'; ctx.fillRect(x + w * 0.32, y + h * 0.38, w * 0.36, h * 0.4);
        ctx.fillStyle = '#d9b08c'; ctx.beginPath(); ctx.arc(x + w / 2, y + h * 0.3, h * 0.13, 0, TAU); ctx.fill();
        ctx.fillStyle = '#c81e1e'; ctx.fillRect(x, y + h * 0.7, w, h * 0.3);
        ctx.fillStyle = '#fff'; ctx.font = fBody(7); ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
        if (!tickerW) tickerW = Math.max(100, ctx.measureText(TICKER).width);
        const off = (t * 26 + i * 40) % tickerW;
        ctx.fillText(TICKER, x + 2 - off, y + h - 3);
        ctx.fillText(TICKER, x + 2 - off + tickerW, y + h - 3);
        break;
      }
      case 2: {
        ctx.fillStyle = '#1f7a3a'; ctx.fillRect(x, y, w, h);
        ctx.fillStyle = '#23883f'; for (let k = 0; k < w; k += 12) ctx.fillRect(x + k, y, 6, h);
        ctx.strokeStyle = 'rgba(255,255,255,0.7)'; ctx.lineWidth = 1;
        ctx.beginPath(); ctx.moveTo(x + w / 2, y); ctx.lineTo(x + w / 2, y + h); ctx.stroke();
        ctx.beginPath(); ctx.arc(x + w / 2, y + h / 2, h * 0.22, 0, TAU); ctx.stroke();
        const bx = x + w / 2 + Math.sin(t * 1.7 + i) * w * 0.38, by = y + h / 2 + Math.sin(t * 2.3 + i) * h * 0.32;
        ctx.fillStyle = '#e33'; ctx.fillRect(bx - 6 + Math.sin(t * 3) * 3, by - 3, 3, 3); ctx.fillRect(bx + 8, by + 4 + Math.sin(t * 2) * 3, 3, 3);
        ctx.fillStyle = '#36f'; ctx.fillRect(bx + 4, by - 7, 3, 3); ctx.fillRect(bx - 10, by + 5, 3, 3);
        ctx.fillStyle = '#fff'; ctx.fillRect(bx, by, 2, 2);
        break;
      }
      case 3: {
        ctx.fillStyle = '#2a2a2a'; ctx.fillRect(x, y, w, h);
        const fr = Math.floor(t * 24);
        for (let k = 0; k < 16; k++) {
          const v = hash(k * 3.7 + fr * 1.3 + i);
          ctx.fillStyle = v > 0.5 ? '#9a9a9a' : '#4a4a4a';
          ctx.fillRect(x + hash(k + fr * 0.7 + i * 5) * w, y + v * h, 3 + v * 14, 1 + (k % 3));
        }
        break;
      }
      case 4: {
        ctx.fillStyle = '#06140c'; ctx.fillRect(x, y, w, h);
        ctx.fillStyle = 'rgba(57,255,106,0.12)'; for (let k = 1; k < 4; k++) ctx.fillRect(x, y + k * h / 4, w, 1);
        ctx.strokeStyle = '#39ff6a'; ctx.lineWidth = 1.2; ctx.beginPath();
        const base = Math.floor(t * 1.5) + i * 7;
        for (let k = 0; k <= 10; k++) {
          const v = 0.25 + 0.5 * hash(base + k) - k * 0.03;
          const px = x + 3 + k * (w - 6) / 10, py = y + 8 + clamp(v, 0, 1) * (h - 12);
          if (k === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
        }
        ctx.stroke();
        ctx.fillStyle = '#39ff6a'; ctx.font = fBody(6); ctx.textAlign = 'left'; ctx.textBaseline = 'top';
        ctx.fillText('BONG IDX ▲', x + 2, y + 1);
        break;
      }
      case 5: {
        ctx.fillStyle = '#101018'; ctx.fillRect(x, y, w, h);
        if (G && G.state === 'fight' && G.player && G.enemy && G.player.maxHp && G.enemy.maxHp) {
          const a = clamp(G.player.hp / G.player.maxHp, 0, 1), b = clamp(G.enemy.hp / G.enemy.maxHp, 0, 1);
          ctx.fillStyle = '#333'; ctx.fillRect(x + 4, y + h * 0.45, w * 0.4, 5); ctx.fillRect(x + w * 0.56, y + h * 0.45, w * 0.4, 5);
          ctx.fillStyle = '#1f6feb'; ctx.fillRect(x + 4 + w * 0.4 * (1 - a), y + h * 0.45, w * 0.4 * a, 5);
          ctx.fillStyle = '#ffb347'; ctx.fillRect(x + w * 0.56, y + h * 0.45, w * 0.4 * b, 5);
          ctx.fillStyle = '#ddd'; ctx.font = fDisp(7); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
          ctx.fillText('VS', x + w / 2, y + h * 0.47);
        } else {
          ctx.fillStyle = 'rgba(57,255,106,' + (0.6 + 0.4 * Math.sin(t * 3)) + ')';
          ctx.font = fDisp(14); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
          ctx.fillText('G20', x + w / 2, y + h / 2 + 2);
        }
        if (Math.sin(t * 5) > 0) { ctx.fillStyle = '#ff2b2b'; ctx.beginPath(); ctx.arc(x + 5, y + 5, 2, 0, TAU); ctx.fill(); }
        ctx.fillStyle = '#fff'; ctx.font = fBody(6); ctx.textAlign = 'left'; ctx.textBaseline = 'middle'; ctx.fillText('LIVE', x + 9, y + 5.5);
        break;
      }
      default: {
        ctx.fillStyle = '#1a0802'; ctx.fillRect(x, y, w, h);
        for (let k = 0; k < 5; k++) {
          const fx = x + w * (0.2 + k * 0.15), fh = h * (0.35 + 0.25 * Math.abs(Math.sin(t * (3 + k) + k * 1.7)));
          ctx.fillStyle = k % 2 ? '#ff7a1a' : '#ffb347';
          ctx.beginPath(); ctx.ellipse(fx, y + h - fh / 2, 5, fh / 2, 0, 0, TAU); ctx.fill();
        }
        ctx.fillStyle = '#ffe08a'; ctx.fillRect(x + w * 0.3, y + h - 5, w * 0.4, 3);
        break;
      }
    }
    ctx.fillStyle = 'rgba(255,255,255,0.05)'; ctx.fillRect(x, y, w, h * 0.4);
    ctx.restore();
  }

  function drawMidAnim(ctx, G, lx, t) {
    for (let i = 0; i < TVS.length; i++) {
      const tv = TVS[i], sx = tv.x + lx;
      if (sx > W + 20 || sx + tv.w < -20) continue;
      drawTV(ctx, sx + 3, tv.y + 3, tv.w - 6, tv.h - 6, i, t, G);
    }
    for (let i = 0; i < ARCADES.length; i++) {
      const cx = ARCADES[i] + lx;
      if (cx < -30 || cx > W + 30) continue;
      const sx = cx - 13, sy = 393;
      ctx.fillStyle = '#02030a'; ctx.fillRect(sx, sy, 26, 22);
      if (i === 0) {
        ctx.fillStyle = '#39ff6a';
        const ox = Math.sin(t * 2) * 2.5;
        for (let r = 0; r < 2; r++) for (let c = 0; c < 4; c++) ctx.fillRect(sx + 3 + c * 6 + ox, sy + 3 + r * 5 + (Math.floor(t) % 4), 3, 2);
        ctx.fillStyle = '#fff'; ctx.fillRect(sx + 11 + Math.sin(t * 3.1) * 9, sy + 18, 4, 2);
      } else if (i === 1) {
        ctx.fillStyle = '#fff';
        const ph = (t * 0.9) % 2, bxp = ph < 1 ? ph : 2 - ph;
        const by = sy + 11 + Math.sin(t * 4.1) * 8;
        ctx.fillRect(sx + 2, by - 4 + Math.sin(t * 3) * 2, 2, 7); ctx.fillRect(sx + 22, by - 3 + Math.cos(t * 3) * 2, 2, 7);
        ctx.fillRect(sx + 4 + bxp * 17, by, 2, 2);
      } else {
        ctx.fillStyle = 'hsl(' + ((t * 90) % 360) + ',90%,55%)'; ctx.fillRect(sx + 3, sy + 6, 20, 6);
        ctx.fillStyle = 'hsl(' + ((t * 90 + 120) % 360) + ',90%,55%)'; ctx.fillRect(sx + 6, sy + 14, 14, 3);
      }
    }
    // popcorn popping
    const pcx = POPCORN_CX + lx;
    if (pcx > -40 && pcx < W + 40) {
      ctx.fillStyle = '#fff6d8';
      for (let k = 0; k < 4; k++) {
        const ph = (t * 1.3 + k * 0.29) % 1;
        ctx.fillRect(pcx - 18 + hash(k + Math.floor(t * 1.3 + k * 0.29)) * 34, 440 - Math.sin(ph * Math.PI) * 26, 2, 2);
      }
    }
    // additive glows (TV wall light, grow tent, string lights)
    ctx.globalCompositeOperation = 'lighter';
    const tvx = TV_CX + lx;
    if (tvx > -260 && tvx < W + 260) {
      ctx.globalAlpha = 0.2 + 0.05 * Math.sin(t * 3.1) + 0.04 * Math.sin(t * 7.3);
      ctx.drawImage(L.glowBlue, tvx - 240, 320, 480, 200);
    }
    const gx2 = TENT_CX + lx;
    if (gx2 > -160 && gx2 < W + 160) {
      ctx.globalAlpha = 0.3 + 0.08 * Math.sin(t * 1.6);
      ctx.drawImage(L.glowPink, gx2 - 150, 330, 300, 190);
    }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
  }

  function drawSigns(ctx, layer, lx, t) {
    for (let i = 0; i < SIGNS.length; i++) {
      const sg = SIGNS[i], sp = sg.sp;
      if (sg.layer !== layer || !sp) continue;
      const sx = sg.x + lx;
      if (sx + sp.w / 2 < -20 || sx - sp.w / 2 > W + 20) continue;
      const dx = Math.round(sx - sp.w / 2), dy = Math.round(sg.y - sp.h / 2);
      ctx.drawImage(sp.off, dx, dy);
      ctx.globalAlpha = clamp(flicker(t, sg.seed) * sg.dim, 0, 1);
      ctx.drawImage(sp.on, dx, dy);
      ctx.globalAlpha = 1;
    }
  }

  function drawDust(ctx, t, lxC) {
    ctx.fillStyle = '#ffdcaa';
    for (let i = 0; i < 48; i++) {
      const sx0 = LAMPS[i % LAMPS.length] + lxC;
      if (sx0 < -220 || sx0 > W + 220) continue;
      const h1 = hash(i * 3.1), h2 = hash(i * 7.7 + 1), h3 = hash(i * 1.3 + 5);
      const fy = (h2 * 340 + t * (5 + h3 * 9)) % 340;
      const spread = 20 + (fy / 340) * 170;
      const x = sx0 + (h1 * 2 - 1) * spread + Math.sin(t * (0.4 + h3) + i) * 8;
      const a = (0.25 + 0.35 * Math.sin(t * (1 + h1 * 2) + i * 2)) * (1 - fy / 380);
      if (a <= 0.02) continue;
      ctx.globalAlpha = a; ctx.fillRect(x, 130 + fy, 2, 2);
    }
    ctx.globalAlpha = 1;
  }

  // ---------------------------------------------------------------- spectators (the rest of the G20, lounging)
  function drawSilhouette(ctx, def, x, y, s, pose, facing, seed, t) {
    const col = (def && def.flag && def.flag[0]) || ['#3a3f4a', '#4a3a3a', '#2f3f35'][seed % 3];
    const green = pose === 'greenout';
    ctx.save();
    ctx.translate(x, y); ctx.scale(s * facing, s);
    if (green) ctx.rotate(-0.22);
    ctx.strokeStyle = '#1b1d22'; ctx.lineWidth = 16; ctx.lineCap = 'round';
    ctx.beginPath(); ctx.moveTo(-4, -62); ctx.lineTo(30, -58); ctx.lineTo(34, -4); ctx.stroke();
    ctx.fillStyle = col; rr(ctx, -26, -142, 44, 88, 14); ctx.fill();
    ctx.fillStyle = 'rgba(0,0,0,0.25)'; rr(ctx, -26, -142, 44, 88, 14); ctx.fill();
    ctx.fillStyle = green ? '#a8c79a' : '#c9a27e';
    ctx.beginPath(); ctx.arc(-4 + (green ? 10 : 0), -162, 20, 0, TAU); ctx.fill();
    ctx.restore();
    if (green) {
      ctx.fillStyle = 'rgba(57,255,106,0.7)'; ctx.font = fDisp(9); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
      const ph = (t * 0.6 + seed * 0.37) % 1;
      ctx.globalAlpha = 1 - ph; ctx.fillText('z', x + 10 + ph * 8, y - 80 - ph * 22); ctx.globalAlpha = 1;
    }
  }
  function drawSpectators(ctx, G, lx, t) {
    const R = window.ROSTER;
    const ladder = R && R.ladder;
    const df = (!dfBroken && typeof window.drawFighter === 'function') ? window.drawFighter : null;
    const fight = G.state === 'fight';
    const champ = G.state === 'champion';
    const li = typeof G.ladderIndex === 'number' ? G.ladderIndex : 0;
    for (let s = 0; s < SEATS.length; s++) {
      const sx = SEATS[s] + lx;
      if (sx < -60 || sx > W + 60) continue;
      let def = null, pose = 'sit';
      if (s < 20) {
        if (fight && s === li) continue;                 // they're in the ring right now
        if (champ || s < li) pose = 'greenout';          // already beaten: passed out on the couch
        def = ladder ? ladder[s] : null;
        if (ladder && !def) continue;
      } else {
        if (fight) continue;                             // the mayor is busy fighting
        def = R ? R.player : null;
        if (R && !def) continue;
      }
      const face = SEAT_FACE[s];
      if (df && def) {
        let e = specCache[s];
        if (!e) { e = specCache[s] = { c: mk(SPR_W, SPR_H), key: '' }; }
        const key = (def.id || s) + ':' + pose;
        if (e.key !== key || (frame + s) % 3 === 0) {
          const q = e.c.getContext('2d');
          q.setTransform(1, 0, 0, 1, 0, 0);
          q.clearRect(0, 0, SPR_W, SPR_H);
          q.save();
          try {
            df(q, def, { name: pose, t: 0, time: t + s * 0.37 }, SPR_AX, SPR_AY, 0.42, face,
              { shadow: false, alpha: 1, flash: 0, green: pose === 'greenout' ? 0.5 : 0 });
          } catch (err) {
            dfBroken = true;
            console.error('[Stage] drawFighter failed, using silhouettes', err);
          }
          q.restore();
          e.key = key;
        }
        if (!dfBroken) { ctx.drawImage(e.c, Math.round(sx - SPR_AX), DECK_Y - SPR_AY); continue; }
      }
      drawSilhouette(ctx, def, sx, DECK_Y, 0.42, pose, face, s, t);
    }
  }

  // ---------------------------------------------------------------- floor (screen-space math, world-aligned)
  function pAt(y) { return (y - HZ) / (FLOOR_Y - HZ); }
  function gx(X, y, camX) { return W / 2 + (X - camX - W / 2) * pAt(y); }
  function onFloor(ctx, X, y, camX, squash, fn) {
    const p0 = pAt(y), D = X - camX - W / 2, sx = W / 2 + D * p0;
    if (sx < -320 || sx > W + 320) return;
    ctx.save();
    ctx.translate(sx, y);
    ctx.transform(p0, 0, D / (FLOOR_Y - HZ), 1, 0, 0);
    ctx.scale(1, squash);
    fn(ctx);
    ctx.restore();
  }
  function drawTrafficCone(ctx, x, y, s) {
    ctx.fillStyle = 'rgba(0,0,0,0.35)'; ctx.beginPath(); ctx.ellipse(x, y, 16 * s, 3 * s, 0, 0, TAU); ctx.fill();
    ctx.fillStyle = '#1b1b1b'; ctx.fillRect(x - 13 * s, y - 3 * s, 26 * s, 3 * s);
    ctx.fillStyle = '#e8641a';
    ctx.beginPath(); ctx.moveTo(x - 9 * s, y - 3 * s); ctx.lineTo(x + 9 * s, y - 3 * s); ctx.lineTo(x + 2 * s, y - 32 * s); ctx.lineTo(x - 2 * s, y - 32 * s); ctx.closePath(); ctx.fill();
    ctx.fillStyle = '#e9e9e2'; ctx.fillRect(x - 6 * s, y - 18 * s, 12 * s, 5 * s);
    ctx.fillStyle = 'rgba(255,200,140,0.3)'; ctx.fillRect(x + 1 * s, y - 30 * s, 2 * s, 26 * s);
  }
  function drawFloor(ctx, G, camX) {
    const t = G.t || 0;
    let g = ctx.createLinearGradient(0, BACK_Y, 0, H);
    g.addColorStop(0, '#111317'); g.addColorStop(0.45, '#22252b'); g.addColorStop(0.55, '#272a31'); g.addColorStop(1, '#30343c');
    ctx.fillStyle = g; ctx.fillRect(-80, BACK_Y, W + 160, H - BACK_Y + 80);

    // polished-concrete reflections (additive)
    const lxC = -M - camX * P_CEIL, lxM = -M - camX * P_MID;
    ctx.globalCompositeOperation = 'lighter';
    for (let i = 0; i < LAMPS.length; i++) {
      const sx = LAMPS[i] + lxC;
      if (sx < -160 || sx > W + 160) continue;
      ctx.globalAlpha = 0.16 * (i === FLICKER_LAMP ? lampFlicker(t) : 1);
      ctx.drawImage(L.streakWarm, sx - 70, BACK_Y + 4, 140, 210);
    }
    for (let i = 0; i < SIGNS.length; i++) {
      const sg = SIGNS[i];
      if (sg.layer !== 'mid' || !sg.streak) continue;
      const sx = sg.x + lxM;
      if (sx < -120 || sx > W + 120) continue;
      ctx.globalAlpha = 0.22 * flicker(t, sg.seed) * sg.dim;
      ctx.drawImage(sg.streak, sx - 60, BACK_Y + 2, 120, 120);
    }
    let sx = TV_CX + lxM;
    if (sx > -200 && sx < W + 200) { ctx.globalAlpha = 0.16 + 0.04 * Math.sin(t * 3.1); ctx.drawImage(L.streakBlue, sx - 170, BACK_Y, 340, 110); }
    sx = TENT_CX + lxM;
    if (sx > -120 && sx < W + 120) { ctx.globalAlpha = 0.22 + 0.06 * Math.sin(t * 1.6); ctx.drawImage(L.streakPink, sx - 80, BACK_Y, 160, 110); }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';

    // contact shadow at the back wall
    g = ctx.createLinearGradient(0, BACK_Y, 0, BACK_Y + 26);
    g.addColorStop(0, 'rgba(0,0,0,0.55)'); g.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = g; ctx.fillRect(-80, BACK_Y, W + 160, 26);

    // slab joints
    ctx.lineWidth = 1;
    ctx.strokeStyle = 'rgba(0,0,0,0.35)';
    ctx.beginPath();
    for (let X = -600; X <= 2600; X += 250) {
      const x1 = gx(X, BACK_Y, camX), x2 = gx(X, H + 40, camX);
      if (Math.max(x1, x2) < -60 || Math.min(x1, x2) > W + 60) continue;
      ctx.moveTo(x1, BACK_Y); ctx.lineTo(x2, H + 40);
    }
    ctx.moveTo(-80, 522.5); ctx.lineTo(W + 80, 522.5);
    ctx.moveTo(-80, 590.5); ctx.lineTo(W + 80, 590.5);
    ctx.moveTo(-80, 680.5); ctx.lineTo(W + 80, 680.5);
    ctx.stroke();
    ctx.strokeStyle = 'rgba(255,255,255,0.035)';
    ctx.beginPath();
    ctx.moveTo(-80, 523.5); ctx.lineTo(W + 80, 523.5);
    ctx.moveTo(-80, 591.5); ctx.lineTo(W + 80, 591.5);
    ctx.moveTo(-80, 681.5); ctx.lineTo(W + 80, 681.5);
    ctx.stroke();

    // parking stalls behind the fighters
    const y0 = BACK_Y + 6, y1 = 584, p0 = pAt(y0), p1 = pAt(y1);
    ctx.fillStyle = 'rgba(245,196,0,0.42)';
    ctx.beginPath();
    for (let k = 0; k < 12; k++) {
      const X = 30 + k * 170;
      const a0 = gx(X, y0, camX), a1 = gx(X, y1, camX);
      if (Math.max(a0, a1) < -20 || Math.min(a0, a1) > W + 20) continue;
      const w0 = 2.2 * p0, w1 = 2.2 * p1;
      ctx.moveTo(a0 - w0, y0); ctx.lineTo(a0 + w0, y0); ctx.lineTo(a1 + w1, y1); ctx.lineTo(a1 - w1, y1); ctx.closePath();
    }
    ctx.fill();
    for (let k = 0; k < 11; k++) {
      const Xc = 30 + k * 170 + 85;
      const cxs = gx(Xc, 540, camX);
      if (cxs < -140 || cxs > W + 140) continue;
      // oil stain
      if (hash(k * 3.3) > 0.4) {
        const yy = 532 + hash(k * 1.9) * 30, pp = pAt(yy);
        ctx.fillStyle = 'rgba(0,0,0,0.2)';
        ctx.beginPath(); ctx.ellipse(gx(Xc + (hash(k) - 0.5) * 60, yy, camX), yy, 26 * pp, 4.5 * pp, 0, 0, TAU); ctx.fill();
      }
      // wheel stop
      const xl = gx(Xc - 34, 499, camX), xr = gx(Xc + 34, 499, camX);
      ctx.fillStyle = '#3d4047'; ctx.fillRect(xl, 494, xr - xl, 9);
      ctx.fillStyle = 'rgba(245,196,0,0.5)'; ctx.fillRect(xl, 494, xr - xl, 2);
      ctx.fillStyle = 'rgba(0,0,0,0.35)'; ctx.fillRect(xl, 503, xr - xl, 2);
      // stall label (summit acronyms)
      const label = STALL_LABELS[k];
      onFloor(ctx, Xc, 552, camX, 0.42, function (c) {
        c.font = fDisp(18); c.textAlign = 'center'; c.textBaseline = 'middle';
        c.fillStyle = label === 'MAYOR' ? 'rgba(90,160,255,0.42)' : 'rgba(245,196,0,0.32)';
        c.fillText(label, 0, 0);
      });
    }
    // traffic cones near the edge pillars
    let cs = gx(150, 572, camX);
    if (cs > -40 && cs < W + 40) drawTrafficCone(ctx, cs, 572, pAt(572));
    cs = gx(1850, 572, camX);
    if (cs > -40 && cs < W + 40) drawTrafficCone(ctx, cs, 572, pAt(572));

    // driving lane under the fighters: double line, dashed centre line, arrows, stencil
    ctx.fillStyle = 'rgba(245,196,0,0.34)';
    ctx.fillRect(-80, 612, W + 160, 3); ctx.fillRect(-80, 619, W + 160, 3);
    ctx.fillStyle = 'rgba(245,196,0,0.38)';
    const yL = 660;
    for (let X = -150; X < 2150; X += 150) {
      const a = gx(X, yL, camX), b = gx(X + 75, yL, camX);
      if (b < -10 || a > W + 10) continue;
      ctx.fillRect(a, yL - 3, b - a, 6);
    }
    function arrow(dir) {
      return function (c) {
        c.scale(dir, 1);
        c.fillStyle = 'rgba(232,232,222,0.2)';
        c.beginPath();
        c.moveTo(-70, -9); c.lineTo(20, -9); c.lineTo(20, -24); c.lineTo(64, 0); c.lineTo(20, 24); c.lineTo(20, 9); c.lineTo(-70, 9);
        c.closePath(); c.fill();
      };
    }
    onFloor(ctx, 400, 696, camX, 0.36, arrow(1));
    onFloor(ctx, 1600, 696, camX, 0.36, arrow(-1));
    onFloor(ctx, 1000, 698, camX, 0.36, function (c) {
      c.font = fDisp(46); c.textAlign = 'center'; c.textBaseline = 'middle';
      c.fillStyle = 'rgba(245,196,0,0.24)'; c.fillText('SESH ZONE', 0, 0);
    });
    // soft sheen band where the lamps graze the floor
    g = ctx.createLinearGradient(0, 590, 0, 650);
    g.addColorStop(0, 'rgba(255,179,71,0)'); g.addColorStop(0.5, 'rgba(255,179,71,0.035)'); g.addColorStop(1, 'rgba(255,179,71,0)');
    ctx.fillStyle = g; ctx.fillRect(-80, 590, W + 160, 60);

    // arena-edge pillars at fighter depth
    const edges = [[-20, L.edgeL], [2020, L.edgeR]];
    for (let i = 0; i < 2; i++) {
      const ex = edges[i][0] - camX;
      if (ex < -120 || ex > W + 120) continue;
      ctx.fillStyle = 'rgba(0,0,0,0.45)'; ctx.beginPath(); ctx.ellipse(ex, 606, 92, 10, 0, 0, TAU); ctx.fill();
      ctx.drawImage(edges[i][1], ex - 75, -60);
    }
  }

  // ---------------------------------------------------------------- layer drivers
  function drawBackAt(ctx, G, camX) {
    frame++;
    const t = G.t || 0;
    const lxF = -M - camX * P_FAR, lxM = -M - camX * P_MID, lxC = -M - camX * P_CEIL;
    ctx.save();
    ctx.fillStyle = '#0d0f14'; ctx.fillRect(-60, -60, W + 120, H + 120);
    ctx.drawImage(L.far, lxF, 0);
    drawHaze(ctx, L.haze1, t * 7 + camX * 0.25, 110, 220, 0.5);
    ctx.drawImage(L.midBack, lxM, 0);
    drawSpectators(ctx, G, lxM, t);
    ctx.drawImage(L.midFront, lxM, 0);
    drawMidAnim(ctx, G, lxM, t);
    // keep the zone behind the fighters darker / lower contrast
    const dg = ctx.createLinearGradient(0, 150, 0, BACK_Y);
    dg.addColorStop(0, 'rgba(6,7,10,0)'); dg.addColorStop(0.3, 'rgba(6,7,10,0.14)'); dg.addColorStop(0.55, 'rgba(6,7,10,0.22)');
    dg.addColorStop(0.7, 'rgba(6,7,10,0.36)'); dg.addColorStop(1, 'rgba(6,7,10,0.46)');
    ctx.fillStyle = dg; ctx.fillRect(-60, 150, W + 120, BACK_Y - 150 + 2);
    drawSigns(ctx, 'mid', lxM, t);
    drawHaze(ctx, L.haze2, t * 12 + camX * 0.5, 200, 280, 0.35);
    // ceiling, light cones, dust
    ctx.drawImage(L.ceil, lxC, 0);
    ctx.globalCompositeOperation = 'lighter';
    ctx.globalAlpha = 0.85; ctx.drawImage(L.cones, lxC, 0);
    ctx.globalAlpha = 0.85 * lampFlicker(t); ctx.drawImage(L.cone1, LAMPS[FLICKER_LAMP] - 210 + lxC, 0);
    // string-light twinkle
    for (let i = 0; i < BULBS.length; i += 3) {
      const b = BULBS[i], bx = b.x + lxC;
      if (bx < -20 || bx > W + 20) continue;
      const tw = Math.sin(t * (1.3 + hash(i) * 2) + i * 1.7);
      if (tw < 0.6) continue;
      ctx.globalAlpha = (tw - 0.6) * 1.6;
      ctx.drawImage(L.glowWarm, bx - 12, b.y - 12, 24, 24);
    }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
    drawSigns(ctx, 'ceil', lxC, t);
    drawDust(ctx, t, lxC);
    ctx.restore();
  }
  function drawFrontAt(ctx, G, camX) {
    const t = G.t || 0;
    ctx.save();
    for (let i = 0; i < FRONT_P.length; i++) {
      const sx = FRONT_P[i] - camX * P_FRONT;
      if (sx > W + 10 || sx + FP_W < -10) continue;
      const d = Math.abs(sx + FP_W / 2 - W / 2);
      const a = clamp((d - 430) / 160, 0, 1);         // only ever near the screen edges
      if (a <= 0) continue;
      ctx.globalAlpha = a;
      ctx.drawImage(L.frontPillar, sx, -40);
    }
    ctx.globalAlpha = 1;
    drawHaze(ctx, L.haze1, t * 18 + camX * 1.3, -30, 190, 0.16);
    ctx.drawImage(L.vig, -M, -M / 2, W + 2 * M, H + M);
    ctx.restore();
  }

  // ---------------------------------------------------------------- public API
  function camOf(G) { return Math.round((G && G.cam && G.cam.x) || 0); }

  const Stage = {
    init: function () { ensure(); },
    drawBack: function (ctx, G) {
      if (!ensure()) { fallback(ctx); return; }
      drawBackAt(ctx, G, camOf(G));
    },
    drawMid: function (ctx, G) {
      if (!ensure()) return;
      const camX = camOf(G);
      ctx.save();
      ctx.translate(camX, 0);                         // undo core's world translate: we work in screen space
      drawFloor(ctx, G, camX);
      ctx.restore();
    },
    drawFront: function (ctx, G) {
      if (!ensure()) return;
      drawFrontAt(ctx, G, camOf(G));
    },
    drawMenuBackdrop: function (ctx, G) {
      if (!ensure()) { fallback(ctx); return; }
      const t = (G && G.t) || 0;
      const camX = CAM_MAX / 2 + Math.sin(t * 0.07) * (CAM_MAX / 2);
      ctx.save();
      drawBackAt(ctx, G, camX);
      drawFloor(ctx, G, camX);
      drawFrontAt(ctx, G, camX);
      ctx.fillStyle = 'rgba(6,7,11,0.36)'; ctx.fillRect(-60, -60, W + 120, H + 120);
      ctx.restore();
    }
  };
  window.Stage = Stage;
})();
