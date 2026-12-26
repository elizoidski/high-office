// HIGH OFFICE — js/roster.js  (Agent ROSTER)
// Fighter data (player + the 20-person ladder) and the procedural Canvas-2D caricature renderer.
// Globals exposed: window.ROSTER, window.drawFighter, window.drawPortrait
// Everything is drawn with paths: chunky 3px outlines, cel shading, big heads. No images.
(function () {
  'use strict';

  const PI = Math.PI, TAU = PI * 2;
  const OUT = '#17131d';
  // skeleton lengths (local units; scale 1 => ~235px tall standing fighter)
  const T_LEN = 62, THIGH = 50, SHIN = 48, UARM = 36, FARM = 34;

  /* =====================================================================
   * colour helpers
   * ===================================================================*/
  const rgbCache = Object.create(null);
  function rgb(hex) {
    let v = rgbCache[hex];
    if (v) return v;
    let h = String(hex).replace('#', '');
    if (h.length === 3) h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
    const n = parseInt(h.slice(0, 6), 16);
    v = isNaN(n) ? [128, 128, 128] : [(n >> 16) & 255, (n >> 8) & 255, n & 255];
    rgbCache[hex] = v;
    return v;
  }
  function hx2(x) {
    x = x < 0 ? 0 : x > 255 ? 255 : Math.round(x);
    return (x < 16 ? '0' : '') + x.toString(16);
  }
  function toHex(r, g, b) { return '#' + hx2(r) + hx2(g) + hx2(b); }
  const shadeCache = Object.create(null);
  // amt < 0 darkens toward black, amt > 0 lightens toward white
  function shade(hex, amt) {
    const k = hex + '/' + amt;
    let v = shadeCache[k];
    if (v) return v;
    const c = rgb(hex);
    v = amt < 0
      ? toHex(c[0] * (1 + amt), c[1] * (1 + amt), c[2] * (1 + amt))
      : toHex(c[0] + (255 - c[0]) * amt, c[1] + (255 - c[1]) * amt, c[2] + (255 - c[2]) * amt);
    shadeCache[k] = v;
    return v;
  }
  function mix(a, b, k) {
    const x = rgb(a), y = rgb(b);
    return toHex(x[0] + (y[0] - x[0]) * k, x[1] + (y[1] - x[1]) * k, x[2] + (y[2] - x[2]) * k);
  }

  // current draw tint (green-out / hit flash), quantised so the cache stays small
  let TG = 0, TF = 0, LO = false;
  const tintCache = Object.create(null);
  function C(hex) {
    if (!TG && !TF) return hex;
    const k = hex + '|' + TG + '|' + TF;
    let v = tintCache[k];
    if (v) return v;
    const c = rgb(hex);
    let r = c[0], g = c[1], b = c[2];
    if (TG) { const m = 0.55 * TG; r += (60 - r) * m; g += (215 - g) * m; b += (95 - b) * m; }
    if (TF) { const m = 0.85 * TF; r += (255 - r) * m; g += (255 - g) * m; b += (255 - b) * m; }
    v = toHex(r, g, b);
    tintCache[k] = v;
    return v;
  }

  /* =====================================================================
   * math helpers
   * ===================================================================*/
  function clamp01(x) { return x < 0 ? 0 : x > 1 ? 1 : x; }
  function lerp(a, b, k) { return a + (b - a) * k; }
  function ease(x) { x = clamp01(x); return x * x * (3 - 2 * x); }
  // attack curve: small wind-up, full extension around t = 0.4..0.7, recover
  function strike(t) {
    if (t < 0.15) return -0.25 * (t / 0.15);
    if (t < 0.4) return -0.25 + 1.25 * ease((t - 0.15) / 0.25);
    if (t < 0.7) return 1;
    return 1 - ease((t - 0.7) / 0.3);
  }
  // two-bone IK. bend +1 = elbow below/behind, -1 = knee forward. returns [ax,ay, jx,jy, ex,ey]
  function ik(ax, ay, tx, ty, l1, l2, bend) {
    let dx = tx - ax, dy = ty - ay;
    let d = Math.sqrt(dx * dx + dy * dy);
    const maxd = l1 + l2 - 0.5, mind = Math.abs(l1 - l2) + 2;
    if (d < 0.001) { dx = 0; dy = mind; d = mind; }
    if (d > maxd) { const k = maxd / d; dx *= k; dy *= k; d = maxd; }
    else if (d < mind) { const k = mind / d; dx *= k; dy *= k; d = mind; }
    const base = Math.atan2(dy, dx);
    const ca = (l1 * l1 + d * d - l2 * l2) / (2 * l1 * d);
    const a = Math.acos(ca < -1 ? -1 : ca > 1 ? 1 : ca);
    const ang = base + bend * a;
    return [ax, ay, ax + Math.cos(ang) * l1, ay + Math.sin(ang) * l1, ax + dx, ay + dy];
  }
  function hash(s) {
    let h = 7;
    for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0;
    return Math.abs(h);
  }

  /* =====================================================================
   * drawing primitives
   * ===================================================================*/
  function strokeOut(ctx, lw) { ctx.strokeStyle = C(OUT); ctx.lineWidth = lw; ctx.stroke(); }
  function fillOut(ctx, col, lw) {
    ctx.fillStyle = C(col); ctx.fill();
    ctx.strokeStyle = C(OUT); ctx.lineWidth = lw; ctx.stroke();
  }
  function dot(ctx, x, y, r, col) {
    ctx.beginPath(); ctx.arc(x, y, r, 0, TAU); ctx.fillStyle = C(col); ctx.fill();
  }
  function rrect(ctx, x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y); ctx.lineTo(x + w - r, y); ctx.quadraticCurveTo(x + w, y, x + w, y + r);
    ctx.lineTo(x + w, y + h - r); ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
    ctx.lineTo(x + r, y + h); ctx.quadraticCurveTo(x, y + h, x, y + h - r);
    ctx.lineTo(x, y + r); ctx.quadraticCurveTo(x, y, x + r, y);
    ctx.closePath();
  }
  function poly(ctx, p, ox, oy) {
    ctx.beginPath(); ctx.moveTo(p[0] + ox, p[1] + oy);
    for (let i = 2; i < p.length; i += 2) ctx.lineTo(p[i] + ox, p[i + 1] + oy);
  }
  // thick rounded limb (polyline) with outline + cel shadow + rim highlight
  function limb(ctx, p, w, col, lw) {
    ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    poly(ctx, p, 0, 0);
    ctx.strokeStyle = C(OUT); ctx.lineWidth = w + lw * 2; ctx.stroke();
    ctx.strokeStyle = C(col); ctx.lineWidth = w; ctx.stroke();
    if (LO) return;
    const n = p.length;
    const dx = p[n - 2] - p[0], dy = p[n - 1] - p[1];
    const len = Math.sqrt(dx * dx + dy * dy) || 1;
    let nx = -dy / len, ny = dx / len;
    if (nx * -0.5 + ny * 0.85 < 0) { nx = -nx; ny = -ny; } // shadow side = away from front-top light
    const o = w * 0.27;
    poly(ctx, p, nx * o, ny * o);
    ctx.strokeStyle = C(shade(col, -0.26)); ctx.lineWidth = w * 0.38; ctx.stroke();
    const oh = w * 0.24;
    poly(ctx, p, -nx * oh, -ny * oh);
    ctx.strokeStyle = C(shade(col, 0.17)); ctx.lineWidth = w * 0.13; ctx.stroke();
  }

  /* =====================================================================
   * cast data
   * ===================================================================*/
  const LOOK_DEFAULT = {
    skin: '#e8b48f', hair: '#2a1f1a', hairStyle: 'neat', v: 0, hl: 0, bobShort: false,
    brow: null, browW: 3.3, beard: null, beardCol: null, stache: false, bigStache: false,
    eye: '#3b2a1f', glasses: null, glassCol: '#1c1c1c',
    outfit: 'suit', jacket: '#232a3a', pants: null, shirt: '#f4f4f2', tie: null, open: false,
    shoes: '#1b1614', build: 1, h: 1, female: false, lips: null, jaw: 0,
    mood: 'flat', brows: 'neutral', introMouth: 'smirk', introBrow: 'neutral',
    pin: null, pocket: null, pearls: false, earring: false, trim: null,
    vest: '#c46a1f', bisht: '#2a1d14', trimCol: '#d4a73c',
    intro: 'point', victory: 'pump', prop: null
  };
  function look(o) {
    const L = Object.assign({}, LOOK_DEFAULT, o || {});
    if (!L.pants) L.pants = L.jacket;
    if (!L.sleeve) L.sleeve = (L.outfit === 'kurta' || L.outfit === 'thobe') ? L.shirt : L.jacket;
    if (L.cuff === undefined) L.cuff = (L.outfit === 'suit' || L.outfit === 'blazer') ? L.shirt : null;
    if (!L.brow) L.brow = shade(L.hair, -0.15);
    if (!L.beardCol) L.beardCol = L.hair;
    L.shaved = mix(L.skin, L.hair, 0.4);
    L._ok = true;
    return L;
  }
  function mkDef(o) {
    o.look = look(o.look);
    o.look.phase = (hash(o.id) % 97) / 97 * 6;
    return o;
  }

  const PLAYER = mkDef({
    id: 'mamdani', name: 'Zohran Mamdani', short: 'MAMDANI', title: 'Mayor of New York City',
    country: 'New York City', flag: ['#003884', '#FFFFFF', '#FF6319'],
    bio: 'Ran on free buses and frozen rent. Now running the man cave.',
    style: 'balanced', stats: { hp: 1.0, power: 1.0, speed: 1.05 },
    look: {
      skin: '#b98a66', hair: '#1b1512', hairStyle: 'tousled', v: 1, beard: 'short', stache: true,
      eye: '#2b1d14', jacket: '#1b2846', shirt: '#f6f6f3', tie: null, pocket: '#1f6feb', pin: '#1f6feb',
      build: 0.94, mood: 'grin', introMouth: 'grin', intro: 'hold', prop: 'bus', victory: 'pump'
    },
    specials: [
      { type: 'projectile', name: 'Free Bus', label: 'FREE BUS', shape: 'bus', color: '#1f6feb', dmg: 80, speed: 560 },
      { type: 'slam', name: 'Rent Freeze', label: 'RENT FREEZE', color: '#8fe3ff', dmg: 95 }
    ],
    super: { name: 'Contact High: Tax the Rich', color: '#1f6feb', lines: ['FREE BUSES', 'FROZEN RENT', 'TAX THE RICH'] },
    favorite: 'joint',
    quotes: {
      intro: 'Free buses, frozen rent, and a fully funded sesh.',
      win: "Rent's frozen. So are you. Next stop: the top.",
      lose: 'Even the M15 local gets there faster than me.'
    }
  });

  const LADDER = [
    mkDef({
      id: 'carney', name: 'Mark Carney', short: 'CARNEY', title: 'Prime Minister of Canada',
      country: 'Canada', flag: ['#FF0000', '#FFFFFF', '#FF0000'],
      bio: 'Ex-central banker. Will lower your rates, then your health bar.',
      style: 'balanced', stats: { hp: 0.88, power: 0.86, speed: 0.92 },
      look: {
        skin: '#efc9ab', hair: '#a3a5a9', hairStyle: 'neat', v: 0, brow: '#7d7f84', eye: '#4a5f78',
        jacket: '#262d3d', tie: '#c8102e', pin: '#d52b1e', mood: 'smile', build: 0.95,
        intro: 'elbows', victory: 'pump'
      },
      specials: [
        { type: 'dash', name: 'Elbows Up', label: 'ELBOWS UP', color: '#d52b1e', dmg: 75 },
        { type: 'projectile', name: 'Counter-Tariff', label: 'COUNTER-TARIFF', shape: 'coin', color: '#ff5a4f', dmg: 70, speed: 540 }
      ],
      super: { name: 'Contact High: Elbows Up', color: '#d52b1e', lines: ['MAPLE', 'LOONIE', 'ELBOWS UP'] },
      favorite: 'joint',
      quotes: {
        intro: 'Elbows up. Also, this is perfectly legal back home.',
        win: 'Sorry about that. Not sorry about the counter-tariffs.',
        lose: "I'll need to consult the Bank of Canada on this."
      }
    }),
    mkDef({
      id: 'burnham', name: 'Andy Burnham', short: 'BURNHAM', title: 'Prime Minister of the United Kingdom',
      country: 'United Kingdom', flag: ['#012169', '#FFFFFF', '#C8102E'],
      bio: 'The King of the North finally moved south. Still talks about buses.',
      style: 'rushdown', stats: { hp: 0.9, power: 0.88, speed: 0.98 },
      look: {
        skin: '#efc6a3', hair: '#2b2019', hairStyle: 'neat', v: 2, browW: 4, eye: '#3d4a5a',
        jacket: '#272b33', tie: '#c8102e', mood: 'smile', intro: 'point', victory: 'arms'
      },
      specials: [
        { type: 'projectile', name: 'Bee Network', label: 'BEE NETWORK', shape: 'bus', color: '#f5c400', dmg: 70, speed: 580 },
        { type: 'uppercut', name: 'Mayor of the North', label: 'KING OF THE NORTH', color: '#c8102e', dmg: 85 }
      ],
      super: { name: 'Contact High: Northern Powerhouse', color: '#f5c400', lines: ['BEE', 'NETWORK', 'KING OF THE NORTH'] },
      favorite: 'pipe',
      quotes: {
        intro: 'Proper man cave, this. Bit damp. Feels like Manchester.',
        win: 'Buses regulated. Opponent regulated. Sorted.',
        lose: 'Right. Back on the Bee Network, then.'
      }
    }),
    mkDef({
      id: 'meloni', name: 'Giorgia Meloni', short: 'MELONI', title: 'Prime Minister of Italy',
      country: 'Italy', flag: ['#009246', '#FFFFFF', '#CE2B37'],
      bio: 'Youth activist turned PM. Can win a debate with hand gestures alone.',
      style: 'rushdown', stats: { hp: 0.9, power: 0.92, speed: 1.06 },
      look: {
        skin: '#f0c6a2', hair: '#e3c27a', hairStyle: 'bob', female: true, lips: '#b5525a', browW: 2.5,
        brow: '#8a6a3a', eye: '#4a3a2a', outfit: 'blazer', jacket: '#1d1d24', shirt: '#f5f5f5',
        h: 0.93, build: 0.86, jaw: -2, mood: 'smirk', intro: 'point', victory: 'wave', earring: true
      },
      specials: [
        { type: 'teleport', name: 'Coalition Shuffle', label: 'COALITION SHUFFLE', color: '#009246', dmg: 80 },
        { type: 'dash', name: 'Vespa Charge', label: 'VESPA!', color: '#CE2B37', dmg: 85 }
      ],
      super: { name: 'Contact High: Dolce Vita', color: '#009246', lines: ['ESPRESSO', 'VESPA', 'CIAO!'] },
      favorite: 'vape',
      quotes: {
        intro: 'I am Giorgia, I am a mother, and I am extremely relaxed.',
        win: 'Ciao! The coalition holds. Unlike your guard.',
        lose: 'Mamma mia. Somebody call a confidence vote.'
      }
    }),
    mkDef({
      id: 'lee', name: 'Lee Jae-myung', short: 'LEE', title: 'President of South Korea',
      country: 'South Korea', flag: ['#FFFFFF', '#CD2E3A', '#0047A0', '#000000'],
      bio: 'Ex-human-rights lawyer. Objects to every combo on procedural grounds.',
      style: 'balanced', stats: { hp: 0.95, power: 0.93, speed: 0.97 },
      look: {
        skin: '#efcba5', hair: '#3b3634', hairStyle: 'neat', v: 1, hl: 2, glasses: 'rect', glassCol: '#2a2a2a',
        jacket: '#232a3c', tie: '#1f5fbf', pin: '#CD2E3A', mood: 'smile', intro: 'hold', prop: 'doc', victory: 'pump'
      },
      specials: [
        { type: 'projectile', name: 'K-Wave', label: 'K-WAVE', shape: 'wave', color: '#CD2E3A', dmg: 75, speed: 520 },
        { type: 'shield', name: 'Emergency Veto', label: 'VETOED', color: '#0047A0' }
      ],
      super: { name: 'Contact High: Hallyu Overload', color: '#CD2E3A', lines: ['K-POP', 'K-DRAMA', 'K.O.'] },
      favorite: 'cart',
      quotes: {
        intro: 'Objection! That bong is leading the witness.',
        win: 'The court rules: you are thoroughly baked.',
        lose: 'Appeal filed. Snack recess first.'
      }
    }),
    mkDef({
      id: 'merz', name: 'Friedrich Merz', short: 'MERZ', title: 'Chancellor of Germany',
      country: 'Germany', flag: ['#000000', '#DD0000', '#FFCE00'],
      bio: 'Tall, precise, licensed pilot. Rolls joints to DIN standard.',
      style: 'zoner', stats: { hp: 1.0, power: 0.95, speed: 0.9 },
      look: {
        skin: '#f1cdb2', hair: '#b5a690', hairStyle: 'balding', brow: '#8b7f6c', eye: '#5a7a9a',
        glasses: 'thin', glassCol: '#55575c', jacket: '#2a3346', tie: '#6f86b0',
        h: 1.08, build: 0.95, mood: 'flat', intro: 'adjust', victory: 'clap'
      },
      specials: [
        { type: 'projectile', name: 'Beer-Mat Tax Return', label: 'BEER-MAT TAX', shape: 'card', color: '#FFCE00', dmg: 75, speed: 600 },
        { type: 'slam', name: 'Debt Brake', label: 'DEBT BRAKE', color: '#DD0000', dmg: 95 }
      ],
      super: { name: 'Contact High: Zeitenwende', color: '#FFCE00', lines: ['ORDNUNG', 'PÜNKTLICH', 'ZEITENWENDE'] },
      favorite: 'bubbler',
      quotes: {
        intro: 'We proceed in an orderly fashion. Puff, puff, pass. Left.',
        win: 'Efficient. Punctual. You have been filed.',
        lose: 'This was not in the coalition agreement.'
      }
    }),
    mkDef({
      id: 'lula', name: 'Luiz Inácio Lula da Silva', short: 'LULA', title: 'President of Brazil',
      country: 'Brazil', flag: ['#009C3B', '#FFDF00', '#002776'],
      bio: 'Third term, first sesh. Comebacks are his cardio.',
      style: 'grappler', stats: { hp: 1.04, power: 1.0, speed: 0.9 },
      look: {
        skin: '#e3b38c', hair: '#c4c4c4', hairStyle: 'neat', hl: 5, v: -1, beard: 'full', beardCol: '#bdbdbd',
        stache: true, brow: '#8f8f8f', jacket: '#2b2c34', tie: '#d1242a', pin: '#d1242a',
        build: 1.12, h: 0.95, mood: 'grin', introMouth: 'grin', intro: 'wave', victory: 'arms'
      },
      specials: [
        { type: 'grab', name: 'Abraço do Povo', label: 'BEAR HUG', color: '#009C3B', dmg: 100 },
        { type: 'summon', name: 'BRICS Delivery', label: 'BRICS', shape: 'crate', color: '#FFDF00', dmg: 90 }
      ],
      super: { name: 'Contact High: The Comeback', color: '#009C3B', lines: ['SAMBA', 'FEIJOADA', 'COMEBACK'] },
      favorite: 'bong',
      quotes: {
        intro: 'Relax, companheiro. Everybody gets a turn on the bong.',
        win: 'Another comeback! I collect them like football shirts.',
        lose: 'No problem. I always come back. Ask anyone.'
      }
    }),
    mkDef({
      id: 'sheinbaum', name: 'Claudia Sheinbaum', short: 'SHEINBAUM', title: 'President of Mexico',
      country: 'Mexico', flag: ['#006847', '#FFFFFF', '#CE1126'],
      bio: 'Climate scientist turned president. Peer-reviews your hotbox.',
      style: 'zoner', stats: { hp: 0.98, power: 1.0, speed: 1.0 },
      look: {
        skin: '#d9a57f', hair: '#2b1e19', hairStyle: 'pulled', female: true, lips: '#9c4a4a', browW: 2.5,
        outfit: 'blazer', jacket: '#7a1f3a', shirt: '#f6efe6', trim: ['#e84a5f', '#f7c548', '#2a9d8f', '#ffffff'],
        h: 0.95, build: 0.86, jaw: -2, mood: 'smile', introMouth: 'smile', intro: 'point', victory: 'wave'
      },
      specials: [
        { type: 'beam', name: 'Peer-Reviewed Beam', label: 'PEER REVIEWED', color: '#00b37a', dmg: 85 },
        { type: 'shield', name: 'La Mañanera', label: 'MAÑANERA', color: '#CE1126' }
      ],
      super: { name: 'Contact High: Peer Review', color: '#00a36c', lines: ['HYPOTHESIS', 'DATA', 'CONCLUSION'] },
      favorite: 'vape',
      quotes: {
        intro: "Good morning. Today's briefing topic: your defeat.",
        win: 'Peer reviewed and replicated: you lost.',
        lose: 'Let me revise my methodology.'
      }
    }),
    mkDef({
      id: 'takaichi', name: 'Sanae Takaichi', short: 'TAKAICHI', title: 'Prime Minister of Japan',
      country: 'Japan', flag: ['#FFFFFF', '#BC002D', '#FFFFFF'],
      bio: 'Former heavy-metal drummer. Now PM. Still hits like a blast beat.',
      style: 'rushdown', stats: { hp: 0.98, power: 1.04, speed: 1.1 },
      look: {
        skin: '#f1cfae', hair: '#201b1b', hairStyle: 'bob', bobShort: true, female: true, lips: '#a5474f',
        browW: 2.5, outfit: 'blazer', jacket: '#1f2c5a', shirt: '#ffffff', pearls: true,
        h: 0.93, build: 0.86, jaw: -2, mood: 'smile', introMouth: 'grin', intro: 'drum', victory: 'pump'
      },
      specials: [
        { type: 'dash', name: 'Blast Beat', label: 'BLAST BEAT', color: '#BC002D', dmg: 90 },
        { type: 'uppercut', name: 'Drum Solo', label: 'DRUM SOLO', color: '#ff5470', dmg: 95 }
      ],
      super: { name: 'Contact High: Work Work Work', color: '#BC002D', lines: ['WORK', 'WORK', 'WORK!'] },
      favorite: 'cart',
      quotes: {
        intro: 'I will work, work, work, work, and work. Then smoke.',
        win: 'Sticks down. No encore for you.',
        lose: 'I only rehearsed the drum solo.'
      }
    }),
    mkDef({
      id: 'macron', name: 'Emmanuel Macron', short: 'MACRON', title: 'President of France',
      country: 'France', flag: ['#0055A4', '#FFFFFF', '#EF4135'],
      bio: 'Will invite you to a summit, then win the handshake by force.',
      style: 'balanced', stats: { hp: 1.04, power: 1.06, speed: 1.06 },
      look: {
        skin: '#f1c9a7', hair: '#4c3526', hairStyle: 'wavy', eye: '#3c6fa8',
        jacket: '#1b2347', tie: '#18214a', h: 0.98, mood: 'smirk', intro: 'adjust', victory: 'arms'
      },
      specials: [
        { type: 'projectile', name: 'Summit Invite', label: 'SUMMIT', shape: 'doc', color: '#0055A4', dmg: 80, speed: 620 },
        { type: 'dash', name: 'En Marche!', label: 'EN MARCHE', color: '#EF4135', dmg: 95 }
      ],
      super: { name: 'Contact High: Article 49.3', color: '#0055A4', lines: ['VETO', 'DECREE', '49.3'] },
      favorite: 'pipe',
      quotes: {
        intro: 'We must be very relaxed and, at the same time, very strong.',
        win: 'Magnifique. I will host a summit about this.',
        lose: 'I hereby dissolve this match. New one in three weeks.'
      }
    }),
    mkDef({
      id: 'vonderleyen', name: 'Ursula von der Leyen', short: 'VON DER LEYEN', title: 'President of the European Commission',
      country: 'European Union', flag: ['#003399', '#FFCC00', '#003399'],
      bio: 'Runs a 27-country club. Brought paperwork to the man cave.',
      style: 'zoner', stats: { hp: 1.08, power: 1.08, speed: 0.98 },
      look: {
        skin: '#f3d3bc', hair: '#e7cf98', hairStyle: 'updo', female: true, lips: '#c0606b', browW: 2.4,
        brow: '#a68b55', eye: '#3c6fa8', outfit: 'blazer', jacket: '#eab0c3', pants: '#3a3f55', shirt: '#ffffff',
        pearls: true, earring: true, h: 0.96, build: 0.88, jaw: -2, mood: 'smile', introMouth: 'smile',
        intro: 'hold', prop: 'doc', victory: 'clap'
      },
      specials: [
        { type: 'beam', name: 'Regulation', label: 'REGULATION', color: '#FFCC00', dmg: 95 },
        { type: 'summon', name: 'Sanctions Package', label: 'SANCTIONS PKG', shape: 'crate', color: '#003399', dmg: 100 }
      ],
      super: { name: 'Contact High: Qualified Majority', color: '#FFCC00', lines: ['DRAFT', 'AMEND', 'ADOPT'] },
      favorite: 'bubbler',
      quotes: {
        intro: 'This bong complies with all 27 member states.',
        win: 'Your appeal has been forwarded to Brussels.',
        lose: 'Please submit this defeat in triplicate.'
      }
    }),
    mkDef({
      id: 'zelensky', name: 'Volodymyr Zelensky', short: 'ZELENSKY', title: 'President of Ukraine',
      country: 'Ukraine', flag: ['#0057B7', '#FFD700'],
      bio: "Ex-comedian, full-time president. Still won't wear the suit.",
      style: 'rushdown', stats: { hp: 1.06, power: 1.1, speed: 1.12 },
      look: {
        skin: '#eac5a3', hair: '#3b2b22', hairStyle: 'buzz', beard: 'stubble', stache: true, eye: '#5a6a48',
        outfit: 'sweat', jacket: '#4f5a36', pants: '#3f4730', shoes: '#2a2620', h: 0.95,
        mood: 'flat', intro: 'fist', victory: 'thumbs'
      },
      specials: [
        { type: 'projectile', name: 'Drone Swarm', label: 'DRONE SWARM', shape: 'rocket', color: '#FFD700', dmg: 90, speed: 640 },
        { type: 'teleport', name: 'Plot Twist', label: 'PLOT TWIST', color: '#0057B7', dmg: 95 }
      ],
      super: { name: 'Contact High: Servant of the People', color: '#FFD700', lines: ['DRONES', 'COMEDY', 'RESOLVE'] },
      favorite: 'joint',
      quotes: {
        intro: 'I need ammunition, not a ride. Okay, maybe one hit.',
        win: 'Thank you for your support. Next!',
        lose: "Fine. I'm still not wearing the suit."
      }
    }),
    mkDef({
      id: 'erdogan', name: 'Recep Tayyip Erdoğan', short: 'ERDOGAN', title: 'President of Turkey',
      country: 'Turkey', flag: ['#E30A17', '#FFFFFF'],
      bio: 'Ex-footballer. In charge since flip phones were cool.',
      style: 'grappler', stats: { hp: 1.14, power: 1.14, speed: 0.96 },
      look: {
        skin: '#e8be98', hair: '#a3a3a3', hairStyle: 'neat', hl: 7, v: -2, stache: true, bigStache: true,
        beardCol: '#8f8f8f', brow: '#6f6f6f', jacket: '#2a2f3a', tie: '#7b1d2b', pin: '#E30A17',
        h: 1.04, build: 1.06, mood: 'flat', intro: 'raise', victory: 'wave'
      },
      specials: [
        { type: 'grab', name: 'One Minute!', label: 'ONE MINUTE!', color: '#E30A17', dmg: 110 },
        { type: 'dash', name: 'Free Kick', label: 'FREE KICK', color: '#ff8080', dmg: 95 }
      ],
      super: { name: 'Contact High: One More Term', color: '#E30A17', lines: ['ONE', 'MORE', 'TERM'] },
      favorite: 'bubbler',
      quotes: {
        intro: 'One minute! One minute! It is MY turn on the bubbler.',
        win: 'Referendum passed. My victory is now extended.',
        lose: 'I demand a recount of that combo.'
      }
    }),
    mkDef({
      id: 'mbs', name: 'Mohammed bin Salman', short: 'MBS', title: 'Crown Prince & Prime Minister of Saudi Arabia',
      country: 'Saudi Arabia', flag: ['#006C35', '#FFFFFF', '#006C35'],
      bio: 'Building a 170 km city in a straight line. Fights the same way.',
      style: 'zoner', stats: { hp: 1.12, power: 1.15, speed: 1.04 },
      look: {
        skin: '#c8946b', hair: '#1a1410', hairStyle: 'shemagh', beard: 'short', stache: true, brow: '#1a1410',
        outfit: 'thobe', shirt: '#f6f6f2', pants: '#f6f6f2', bisht: '#2a1d14', trimCol: '#d4a73c',
        shoes: '#3a2a1e', h: 1.04, build: 1.04, mood: 'smile', introMouth: 'smile', intro: 'fold', victory: 'thumbs'
      },
      specials: [
        { type: 'beam', name: 'The Line', label: 'THE LINE', color: '#7fffd4', dmg: 100 },
        { type: 'summon', name: 'Sovereign Fund', label: 'ACQUIRED', shape: 'coin', color: '#d4a73c', dmg: 100 }
      ],
      super: { name: 'Contact High: Vision 2030', color: '#d4a73c', lines: ['VISION', '20', '30'] },
      favorite: 'vape',
      quotes: {
        intro: 'I bought this man cave on the way in. Relax.',
        win: 'Your franchise has been acquired.',
        lose: 'Fine. Add a rematch to the 2030 roadmap.'
      }
    }),
    mkDef({
      id: 'kim', name: 'Kim Jong Un', short: 'KIM', title: 'Supreme Leader of North Korea',
      country: 'North Korea', flag: ['#024FA2', '#FFFFFF', '#ED1C27', '#FFFFFF', '#024FA2'],
      bio: 'Supreme Leader, supreme haircut, supreme number of test launches.',
      style: 'zoner', stats: { hp: 1.2, power: 1.16, speed: 0.94 },
      look: {
        skin: '#f2cfa8', hair: '#141212', hairStyle: 'flattop', outfit: 'mao', jacket: '#1d1d1f',
        build: 1.25, h: 0.93, mood: 'smile', introMouth: 'smile', intro: 'binoc', victory: 'clap', jaw: 2
      },
      specials: [
        { type: 'projectile', name: 'Test Launch', label: 'TEST LAUNCH', shape: 'rocket', color: '#ED1C27', dmg: 100, speed: 680 },
        { type: 'shield', name: 'Hermit Mode', label: 'HERMIT MODE', color: '#024FA2' }
      ],
      super: { name: 'Contact High: Parade Day', color: '#ED1C27', lines: ['MARCH', 'SALUTE', 'LAUNCH'] },
      favorite: 'bong',
      quotes: {
        intro: 'I have inspected this bong. It is supreme.',
        win: 'Everyone clap. Louder. LOUDER!',
        lose: 'That launch was only a test. Only a test.'
      }
    }),
    mkDef({
      id: 'modi', name: 'Narendra Modi', short: 'MODI', title: 'Prime Minister of India',
      country: 'India', flag: ['#FF9933', '#FFFFFF', '#138808'],
      bio: 'Selfie champion of every summit. Make in India, smoke in the man cave.',
      style: 'balanced', stats: { hp: 1.18, power: 1.18, speed: 1.0 },
      look: {
        skin: '#c99a72', hair: '#ececec', hairStyle: 'neat', hl: 8, v: -2, beard: 'full', beardCol: '#efefef',
        stache: true, brow: '#d4d4d4', glasses: 'thin', glassCol: '#8a7a5a', outfit: 'kurta',
        shirt: '#f3ead6', vest: '#d9762b', pants: '#f6f1e4', shoes: '#4a3424', pocket: '#ffffff',
        h: 0.98, build: 1.05, mood: 'smile', introMouth: 'smile', intro: 'namaste', victory: 'wave'
      },
      specials: [
        { type: 'projectile', name: 'Make in India', label: 'MAKE IN INDIA', shape: 'crate', color: '#FF9933', dmg: 100, speed: 560 },
        { type: 'uppercut', name: 'Moon Shot', label: 'CHANDRAYAAN', color: '#138808', dmg: 110 }
      ],
      super: { name: 'Contact High: Mann Ki Baat', color: '#FF9933', lines: ['MITRON', 'SELFIE', 'LANDSLIDE'] },
      favorite: 'pipe',
      quotes: {
        intro: "Mitron! Today's address: how I win in one round.",
        win: 'Big win. Bigger selfie. Let me get the angle.',
        lose: 'This will be discussed on my next radio address.'
      }
    }),
    mkDef({
      id: 'rubio', name: 'Marco Rubio', short: 'RUBIO', title: 'U.S. Secretary of State',
      country: 'United States', flag: ['#B22234', '#FFFFFF', '#3C3B6E'],
      bio: 'Secretary of State, adviser, archivist, and now your opponent.',
      style: 'rushdown', stats: { hp: 1.16, power: 1.2, speed: 1.1 },
      look: {
        skin: '#e2b48e', hair: '#1f1814', hairStyle: 'neat', v: 1, jacket: '#1c2440', tie: '#2f5ea8',
        pin: '#b22234', h: 0.97, mood: 'smile', intro: 'hold', prop: 'doc', victory: 'point'
      },
      specials: [
        { type: 'projectile', name: 'Visa Revoked', label: 'VISA REVOKED', shape: 'card', color: '#3d7bd9', dmg: 100, speed: 650 },
        { type: 'teleport', name: 'Acting Everything', label: 'ACTING ARCHIVIST', color: '#b22234', dmg: 105 }
      ],
      super: { name: 'Contact High: Acting Everything', color: '#3d7bd9', lines: ['SECRETARY', 'ADVISER', 'ARCHIVIST'] },
      favorite: 'cart',
      quotes: {
        intro: 'I have six job titles and one of them is beating you.',
        win: 'Visa revoked. Please exit the man cave.',
        lose: "I'll add 'loser' to my list of acting roles."
      }
    }),
    mkDef({
      id: 'vance', name: 'JD Vance', short: 'VANCE', title: 'Vice President of the United States',
      country: 'United States', flag: ['#B22234', '#FFFFFF', '#3C3B6E'],
      bio: 'Vice President, bestselling author, professional tie-breaker.',
      style: 'grappler', stats: { hp: 1.2, power: 1.22, speed: 1.08 },
      look: {
        skin: '#f0cdb0', hair: '#3a2a20', hairStyle: 'neat', v: 2, beard: 'short', stache: true, eye: '#3c6fa8',
        jacket: '#1f2738', tie: '#b3202a', pin: '#b22234', build: 1.04, mood: 'flat',
        intro: 'hold', prop: 'gavel', victory: 'pump'
      },
      specials: [
        { type: 'grab', name: 'Three-Hour Podcast', label: 'PODCAST TOUR', color: '#3c3b6e', dmg: 115 },
        { type: 'slam', name: 'Tie-Breaking Vote', label: 'TIE-BREAKER', color: '#b22234', dmg: 110 }
      ],
      super: { name: 'Contact High: Deciding Vote', color: '#b22234', lines: ['YEA', 'NAY', 'TIE-BREAK'] },
      favorite: 'pipe',
      quotes: {
        intro: "I'm here to break the tie. And your guard.",
        win: 'Tie broken. Senate adjourned. Pass the pipe.',
        lose: "I'll explain this loss on a three-hour podcast."
      }
    }),
    mkDef({
      id: 'putin', name: 'Vladimir Putin', short: 'PUTIN', title: 'President of Russia',
      country: 'Russia', flag: ['#FFFFFF', '#0039A6', '#D52B1E'],
      bio: 'Judo black belt. Prefers long tables and longer stare-downs.',
      style: 'grappler', stats: { hp: 1.24, power: 1.25, speed: 1.04 },
      look: {
        skin: '#f0c9aa', hair: '#c4ab86', hairStyle: 'receding', brow: '#b39a77', eye: '#6c8fb3',
        jacket: '#2b2f36', tie: '#7a1f2b', h: 0.94, build: 0.95, mood: 'flat', introMouth: 'flat',
        introBrow: 'angry', intro: 'adjust', victory: 'fold'
      },
      specials: [
        { type: 'grab', name: 'Pipeline Shutoff', label: 'PIPELINE SHUTOFF', color: '#5a8fd6', dmg: 120 },
        { type: 'beam', name: 'Very Long Table', label: 'LONG TABLE', color: '#e8dcc0', dmg: 110 }
      ],
      super: { name: 'Contact High: Very Long Table', color: '#5a8fd6', lines: ['JUDO', 'GAS', 'TABLE'] },
      favorite: 'bong',
      quotes: {
        intro: 'Sit at the far end of my table. Very far.',
        win: 'Your gas has been shut off.',
        lose: 'This match did not happen. Check state TV.'
      }
    }),
    mkDef({
      id: 'xi', name: 'Xi Jinping', short: 'XI', title: 'President of China',
      country: 'China', flag: ['#DE2910', '#FFDE00', '#DE2910'],
      bio: 'Plans five years ahead. Scheduled this combo back in 2019.',
      style: 'zoner', stats: { hp: 1.28, power: 1.26, speed: 1.02 },
      look: {
        skin: '#efc8a0', hair: '#151414', hairStyle: 'neat', v: 3, hl: 3, jacket: '#1f1f22', tie: '#c8102e',
        build: 1.12, mood: 'smile', introMouth: 'smile', intro: 'wave', victory: 'clap'
      },
      specials: [
        { type: 'beam', name: 'Belt & Road', label: 'BELT & ROAD', color: '#c8102e', dmg: 115 },
        { type: 'shield', name: 'Great Firewall', label: 'FIREWALL', color: '#ffde00' }
      ],
      super: { name: 'Contact High: Five-Year Plan', color: '#c8102e', lines: ['PLAN', 'BUILD', 'EXPORT'] },
      favorite: 'pipe',
      quotes: {
        intro: 'This is a five-year plan. You have five seconds.',
        win: 'Harmonious outcome achieved. Please applaud.',
        lose: 'Belt and Road... and couch.'
      }
    }),
    mkDef({
      id: 'trump', name: 'Donald Trump', short: 'TRUMP', title: 'President of the United States',
      country: 'United States', flag: ['#B22234', '#FFFFFF', '#3C3B6E'],
      bio: 'Final boss. Tariffs everything, including your health bar.',
      style: 'grappler', stats: { hp: 1.35, power: 1.3, speed: 1.0 },
      look: {
        skin: '#f0b383', hair: '#f0c75e', hairStyle: 'swoop', brow: '#d9b25a', eye: '#4a6c8c',
        jacket: '#1a2442', tie: '#d0202a', open: true, shirt: '#ffffff', pin: '#b22234',
        build: 1.22, h: 1.05, jaw: 2, mood: 'pout', introMouth: 'pout', introBrow: 'angry',
        intro: 'point', victory: 'dance'
      },
      specials: [
        { type: 'projectile', name: 'Tariff', label: 'TARIFF', shape: 'crate', color: '#d0202a', dmg: 110, speed: 600 },
        { type: 'summon', name: 'Executive Order', label: 'EXECUTIVE ORDER', shape: 'doc', color: '#f2c94c', dmg: 125 }
      ],
      super: { name: 'Contact High: Liberation Day', color: '#d0202a', lines: ['TARIFFS', 'BIGLY', "YOU'RE FIRED"] },
      favorite: 'cart',
      quotes: {
        intro: 'Tremendous man cave. Biggest bong. People are saying it.',
        win: "Nobody's ever been greener than you. Believe me.",
        lose: 'Rigged! Totally rigged. Many people are saying so.'
      }
    })
  ];

  const byId = Object.create(null);
  byId[PLAYER.id] = PLAYER;
  LADDER.forEach((d) => { byId[d.id] = d; });

  window.ROSTER = { player: PLAYER, ladder: LADDER, byId: byId };

  /* =====================================================================
   * poses
   * ===================================================================*/
  const POSES = {
    idle: 1, walk: 1, jump: 1, crouch: 1, punch: 1, kick: 1, heavy: 1, crouchPunch: 1, block: 1,
    crouchBlock: 1, hit: 1, air: 1, ko: 1, dizzy: 1, special: 1, super: 1, stash: 1, victory: 1,
    intro: 1, sit: 1, greenout: 1, portrait: 1
  };
  const ALIAS = {
    stunned: 'dizzy', walkBack: 'walk', walkback: 'walk', walkFwd: 'walk', run: 'walk', dash: 'special',
    fall: 'hit', hurt: 'hit', crouchHit: 'hit', land: 'crouch', getup: 'crouch', knockdown: 'ko', dead: 'ko',
    lose: 'ko', grab: 'special', throw: 'special', uppercut: 'heavy', taunt: 'intro', win: 'victory',
    jumpKick: 'air', airKick: 'air', airAttack: 'air', blockstun: 'block', sleep: 'greenout', seat: 'sit',
    finisher: 'stash', projectile: 'special', beam: 'special', summon: 'special', slam: 'special',
    teleport: 'special', shield: 'special'
  };

  function crouchBase(P, bob) {
    P.hy = -62 + bob * 0.5; P.fF = [26, -10]; P.fB = [-22, -10]; P.lean = 0.24; P.tilt = -0.12;
    P.aF = [24, -26]; P.aB = [32, -20];
  }

  function victoryPose(P, kind, time) {
    const bounce = Math.abs(Math.sin(time * 5)) * 3;
    P.hy = -102 - bounce; P.lean = 0; P.fF = [14, -10]; P.fB = [-16, -10];
    switch (kind) {
      case 'dance': {
        const s = Math.sin(time * 6);
        P.hy = -101; P.hx = s * 4; P.lean = s * 0.07;
        P.aF = [36, -8 + s * 14]; P.aB = [22, -8 - s * 14];
        break;
      }
      case 'wave':
        P.aF = [26 + Math.sin(time * 9) * 9, -58]; P.hF = 'open'; P.aB = [4, 58]; P.hB = 'open';
        break;
      case 'arms': P.aF = [-6, -66]; P.aB = [24, -60]; break;
      case 'clap': {
        const c = Math.abs(Math.sin(time * 9));
        P.hy = -102; P.aF = [36, -6 - c * 8]; P.aB = [8, -4 + c * 6]; P.hF = P.hB = 'open';
        break;
      }
      case 'thumbs': P.aF = [50, -12]; P.aB = [32, -16]; P.hF = P.hB = 'thumb'; break;
      case 'point': P.aF = [80, -16]; P.hF = 'point'; P.aB = [-6, 40]; break;
      case 'fold': P.hy = -102; P.aF = [36, 16]; P.aB = [-6, 18]; P.tilt = -0.1; break;
      default: // pump
        P.aF = [20, -62 + Math.sin(time * 10) * 5]; P.aB = [-6, 40];
    }
  }

  function introPose(P, kind, time, L) {
    P.lean = 0.02; P.fF = [14, -10]; P.fB = [-18, -10]; P.hy = -102 + Math.sin(time * 3) * 1;
    switch (kind) {
      case 'point': P.aF = [80, -16]; P.hF = 'point'; P.aB = [-6, 40]; P.tilt = -0.06; break;
      case 'raise': P.aF = [24, -50]; P.hF = 'point'; P.aB = [4, 56]; P.hB = 'open'; break;
      case 'hold': P.aF = [30, -46]; P.propF = L.prop || 'doc'; P.aB = [-6, 40]; P.tilt = -0.05; break;
      case 'adjust':
        P.aF = [23, -9 + Math.sin(time * 5) * 2]; P.hF = 'open'; P.aB = [6, 56]; P.hB = 'open'; P.tilt = -0.1;
        break;
      case 'fold': P.aF = [36, 16]; P.aB = [-6, 18]; P.tilt = -0.08; break;
      case 'wave':
        P.aF = [26 + Math.sin(time * 7) * 9, -58]; P.hF = 'open'; P.aB = [4, 58]; P.hB = 'open';
        break;
      case 'namaste': P.aF = [30, 12]; P.aB = [2, 14]; P.hF = P.hB = 'open'; P.tilt = 0.08; break;
      case 'thumbs': P.aF = [50, -12]; P.aB = [32, -16]; P.hF = P.hB = 'thumb'; break;
      case 'fist': P.aF = [16, -62]; P.aB = [4, 56]; P.hB = 'open'; P.tilt = -0.05; break;
      case 'elbows': P.aF = [-4, -36]; P.aB = [-4, -38]; P.tilt = -0.05; break;
      case 'binoc': P.toEyes = true; P.propF = 'binoc'; P.lean = 0.06; break;
      case 'drum': {
        const s = Math.sin(time * 16);
        P.aF = [50, 2 + s * 10]; P.aB = [30, 0 - s * 10]; P.propF = 'stick'; P.propB = 'stick';
        P.hy = -102 + Math.abs(s) * 1.5;
        break;
      }
      default: P.aF = [22, -24];
    }
  }

  // ---- item use animations: each way of taking something gets its own motion (t runs 0..1 over the use time)
  const USE_METHOD = { joint: 'smoke', pipe: 'smoke', fatty: 'smoke', dmt: 'smoke', salvia: 'smoke', bong: 'bong', bubbler: 'bong',
    vape: 'vape', cart: 'vape', acid: 'tab', adderall: 'pill', molly: 'pill', xanax: 'pill', coke: 'snort', ketamine: 'snort',
    bathsalts: 'snort', poppers: 'sniff', whippets: 'balloon', shrooms: 'eat', peyote: 'eat', brownie: 'eat',
    lean: 'drink', ayahuasca: 'drink', booze: 'drink' };
  const seg = (t, a, b) => clamp01((t - a) / (b - a));
  function itemColor(id) { const S = window.Stash; return (S && S.ITEMS && S.ITEMS[id] && S.ITEMS[id].color) || '#ffffff'; }
  function usePose(P, t, time, bob, item, trick) {
    const m = trick ? 'trick' : (window.Stash && window.Stash.method ? window.Stash.method(item) : USE_METHOD[item]) || 'smoke';
    P.hy = -102 + bob * 0.5; P.lean = 0; P.aB = [6, 58]; P.hB = 'open'; P.hF = 'fist';
    P.item = item;
    const exhale = (k, big) => { P.smoke = k; P.smokeBig = big || 1; P.mouthDrop = 12 * ease(Math.min(1, k * 3)); };
    switch (m) {
      case 'smoke': { // flick the lighter, long pull, then let it out
        if (t < 0.68) {
          P.toMouth = true; P.lighter = t < 0.4 ? 1 : 0; P.flame = t > 0.08 && t < 0.4;
          P.tilt = -0.16 * ease(seg(t, 0.3, 0.55));
          return t < 0.3 ? { eyes: 'half', brows: 'neutral', mouth: 'puff' } : { eyes: 'closed', brows: 'raised', mouth: 'puff' };
        }
        P.aF = [30, -20]; P.itemHold = true; exhale(seg(t, 0.68, 1)); P.tilt = -0.08;
        return { eyes: 'half', brows: 'neutral', mouth: 'o', blush: true };
      }
      case 'bong': { // lean in over the bowl, rip it (bubbles), head back and a huge cloud
        if (t < 0.66) {
          P.toMouth = true; P.mouthDrop = 4; P.lean = 0.14; P.tilt = 0.18; P.hy = -98;
          P.lighter = 1; P.lighterLow = true; P.flame = t > 0.06; P.bubbles = seg(t, 0.12, 0.66);
          return { eyes: 'closed', brows: 'raised', mouth: 'puff' };
        }
        P.aF = [34, 8]; P.itemHold = true; P.tilt = -0.32 * ease(seg(t, 0.66, 0.8)); P.lean = -0.08;
        exhale(seg(t, 0.68, 1), 1.8);
        return { eyes: 'half', brows: 'raised', mouth: 'o', blush: true };
      }
      case 'vape': { // pull, hold, push it out in a big sweet cloud
        if (t < 0.5) { P.toMouth = true; P.tilt = -0.1 * ease(seg(t, 0, 0.5)); return { eyes: 'half', brows: 'neutral', mouth: 'puff' }; }
        P.aF = [30, -16]; P.itemHold = true; P.tilt = -0.22; exhale(seg(t, 0.5, 1), 1.6);
        return { eyes: 'closed', brows: 'raised', mouth: 'o' };
      }
      case 'trick': { // vape tricks: short pull then shape the cloud
        if (t < 0.35) { P.toMouth = true; return { eyes: 'half', brows: 'neutral', mouth: 'puff' }; }
        P.aF = [28, -18]; P.itemHold = true; P.item = 'vape';
        if (trick === 'french') { P.tilt = -0.2; P.aB = [24, -40]; P.hB = 'open'; return { eyes: 'closed', brows: 'raised', mouth: 'open' }; }
        if (trick === 'tornado') { P.lean = 0.2; P.tilt = 0.25; P.aB = [36, 30]; P.hB = 'open'; }
        else P.aB = [46, -20];
        return { eyes: 'open', brows: 'raised', mouth: 'o' };
      }
      case 'tab':
      case 'pill': { // show it, flick it up into your mouth, swallow
        P.item = null; P.pill = m === 'tab' ? -1 : 1; P.pillCol = itemColor(item);
        if (t < 0.3) { P.aF = [34, -44 * ease(seg(t, 0, 0.3))]; P.pillK = 0; return { eyes: 'open', brows: 'raised', mouth: 'smirk' }; }
        if (t < 0.62) {
          P.aF = [34, -44 + 10 * seg(t, 0.3, 0.4)]; P.hF = 'open'; P.pillK = seg(t, 0.32, 0.62); P.tilt = -0.28 * ease(seg(t, 0.3, 0.55));
          return { eyes: 'open', brows: 'raised', mouth: 'open' };
        }
        P.pillK = -1; P.tilt = -0.28 + 0.36 * ease(seg(t, 0.62, 0.8)); P.hF = 'fist'; P.aF = [24, -20];
        return { eyes: t < 0.8 ? 'closed' : 'wide', brows: 'raised', mouth: 'flat' };
      }
      case 'snort': { // lean down to it, sharp sniff, head snaps back, shake it off
        if (t < 0.45) { P.toNose = true; P.lean = 0.12; P.tilt = 0.12; P.hF = 'fist'; return { eyes: 'half', brows: 'neutral', mouth: 'flat' }; }
        if (t < 0.6) { P.toNose = true; P.tilt = -0.38 * ease(seg(t, 0.45, 0.6)); P.lean = -0.05; return { eyes: 'wide', brows: 'raised', mouth: 'grit' }; }
        P.aF = [26, -16]; P.itemHold = true; P.tilt = -0.2 + Math.sin(time * 38) * 0.12 * (1 - seg(t, 0.6, 1));
        return { eyes: 'wide', brows: 'angry', mouth: 'grit' };
      }
      case 'sniff': { // bottle under the nose, flush, head swims
        if (t < 0.5) { P.toNose = true; P.tilt = 0.05; return { eyes: 'half', brows: 'neutral', mouth: 'flat' }; }
        P.aF = [26, -12]; P.itemHold = true; P.tilt = -0.25 + Math.sin(time * 9) * 0.08; P.lean = -0.06;
        return { eyes: 'wide', brows: 'raised', mouth: 'open', blush: true };
      }
      case 'balloon': { // suck the balloon down, then the wah-wah wobble
        P.item = null;
        if (t < 0.6) { P.toMouth = true; P.balloon = 1 - 0.75 * seg(t, 0, 0.6); return { eyes: 'half', brows: 'raised', mouth: 'puff' }; }
        P.aF = [26, -10]; P.hF = 'open'; P.balloon = 0.25; P.balloonHand = true; P.tilt = Math.sin(time * 20) * 0.1; P.lean = Math.sin(time * 10) * 0.05;
        return { eyes: 'half', brows: 'neutral', mouth: 'o' };
      }
      case 'eat': { // bite, chew chew chew, swallow
        if (t < 0.3) { P.toMouth = true; return { eyes: 'open', brows: 'raised', mouth: 'open' }; }
        P.item = null; P.aF = [24, -12]; P.hF = 'open';
        const chew = Math.sin(time * 22);
        P.hy += Math.abs(chew) * 1.5; P.tilt = t > 0.85 ? -0.15 : 0.04 * chew;
        return { eyes: t > 0.85 ? 'closed' : 'half', brows: 'neutral', mouth: t > 0.85 ? 'flat' : chew > 0 ? 'puff' : 'flat' };
      }
      case 'drink': { // tip it back and chug, then wipe the mouth with the other hand
        if (t < 0.18) { P.toMouth = true; P.itemRot = -0.4 * seg(t, 0, 0.18); return { eyes: 'open', brows: 'raised', mouth: 'o' }; }
        if (t < 0.7) {
          P.toMouth = true; P.mouthDrop = -2; P.tilt = -0.42; P.lean = -0.1; P.itemRot = -1.15;
          P.hy += Math.sin(time * 26) * 1.2; // gulp gulp
          return { eyes: 'closed', brows: 'raised', mouth: 'o' };
        }
        P.aF = [30, 4]; P.itemHold = true; P.wipe = seg(t, 0.7, 1); P.tilt = -0.05;
        return { eyes: 'half', brows: 'neutral', mouth: item === 'booze' ? 'grin' : 'grit', blush: item === 'booze' };
      }
    }
    return { eyes: 'half', brows: 'neutral', mouth: 'o' };
  }

  function buildPose(name, t, time, L, def, opts) {
    const P = {
      hx: 0, hy: -102, lean: 0.07, tilt: 0,
      fF: [16, -10], fB: [-18, -10],
      aF: [22, -24], aB: [32, -20],
      hF: 'fist', hB: 'fist',
      rot: 0, ox: 0, oy: 0, legOver: false,
      toMouth: false, toEyes: false, mouthDrop: 0, propF: null, propB: null,
      item: null, itemHold: false, aura: 0, glow: 0, smoke: -1,
      stars: false, zs: false, ex: null
    };
    const ph = L.phase || 0;
    const bob = Math.sin(time * 3.2 + ph) * 1.6;
    const blink = ((time + ph) % 4.3) < 0.11;
    const attack = { eyes: 'open', brows: 'angry', mouth: 'grit' };
    let ex = { eyes: blink ? 'closed' : 'open', brows: L.brows, mouth: L.mood };

    switch (name) {
      case 'idle':
        P.hy += bob; P.aF[1] += bob * 0.6; P.aB[1] += bob * 0.4;
        break;

      case 'walk': {
        const p = time * 8 + ph, s = Math.sin(p), c = Math.cos(p);
        P.fF = [8 + s * 18, -10 - Math.max(0, c) * 9];
        P.fB = [-10 - s * 18, -10 - Math.max(0, -c) * 9];
        P.hy = -101 + Math.abs(s) * 2.5;
        P.lean = 0.1; P.aF = [22 + s * 3, -24]; P.aB = [32 - s * 3, -20];
        break;
      }

      case 'jump': {
        const tk = 0.55 + 0.45 * Math.sin(t * PI);
        P.hy = -104; P.fF = [16, -10 - 30 * tk]; P.fB = [-8, -10 - 20 * tk];
        P.aF = [14, -46]; P.aB = [34, -34]; P.lean = 0.04;
        break;
      }

      case 'crouch':
        crouchBase(P, bob);
        break;

      case 'punch': {
        const e = strike(t), E = Math.max(0, e);
        P.hx = 5 * E; P.lean = 0.08 + 0.16 * E; P.fF = [20 + 8 * E, -10];
        P.aF = [22 + 58 * e, -24 + 20 * E]; P.aB = [22, -32];
        ex = { eyes: 'open', brows: 'angry', mouth: E > 0.5 ? 'yell' : 'grit' };
        break;
      }

      case 'kick': {
        const ground = [16, -10], chamber = [24, -48], ext = [98, -102];
        let foot, E;
        if (t < 0.15) { const k = ease(t / 0.15); foot = [lerp(ground[0], chamber[0], k), lerp(ground[1], chamber[1], k)]; E = 0; }
        else if (t < 0.4) { const k = ease((t - 0.15) / 0.25); foot = [lerp(chamber[0], ext[0], k), lerp(chamber[1], ext[1], k)]; E = k; }
        else if (t < 0.7) { foot = ext; E = 1; }
        else { const k = ease((t - 0.7) / 0.3); foot = [lerp(ext[0], ground[0], k), lerp(ext[1], ground[1], k)]; E = 1 - k; }
        P.legOver = true; P.hx = -5 * E; P.lean = 0.06 - 0.3 * E; P.tilt = 0.12 * E;
        P.fF = foot; P.fB = [-16, -10];
        P.aF = [18, -30]; P.aB = [-6, 26 * E + 4];
        ex = { eyes: 'open', brows: 'angry', mouth: E > 0.5 ? 'yell' : 'grit' };
        break;
      }

      case 'heavy': { // rising uppercut
        let hy, ax, ay, lean;
        if (t < 0.25) {
          const k = ease(t / 0.25);
          hy = lerp(-102, -78, k); ax = lerp(22, 8, k); ay = lerp(-24, 8, k); lean = lerp(0.07, 0.3, k);
        } else if (t < 0.55) {
          const k = ease((t - 0.25) / 0.3);
          hy = lerp(-78, -108, k); ax = lerp(8, 26, k); ay = lerp(8, -64, k); lean = lerp(0.3, -0.16, k);
        } else {
          const k = ease((t - 0.55) / 0.45);
          hy = lerp(-108, -102, k); ax = lerp(26, 22, k); ay = lerp(-64, -24, k); lean = lerp(-0.16, 0.07, k);
        }
        P.hy = hy; P.aF = [ax, ay]; P.lean = lean; P.aB = [18, -14]; P.fF = [20, -10]; P.fB = [-20, -10];
        if (t > 0.3 && t < 0.7) P.fF = [22, -16];
        P.tilt = lean < 0 ? -0.18 : 0.05;
        ex = { eyes: 'open', brows: 'angry', mouth: t > 0.25 && t < 0.7 ? 'yell' : 'grit' };
        break;
      }

      case 'crouchPunch': {
        crouchBase(P, 0);
        const e = strike(t), E = Math.max(0, e);
        P.aF = [24 + 44 * e, -26 + 34 * E]; P.lean = 0.24 + 0.12 * E;
        ex = attack;
        break;
      }

      case 'block':
        P.hx = -3; P.lean = -0.06; P.tilt = 0.08;
        P.aF = [18, -42]; P.aB = [26, -38]; P.fF = [14, -10]; P.fB = [-22, -10];
        ex = attack;
        break;

      case 'crouchBlock':
        crouchBase(P, 0);
        P.aF = [16, -40]; P.aB = [24, -36]; P.tilt = 0;
        ex = attack;
        break;

      case 'hit': {
        const r = 1 - 0.6 * ease(t);
        P.hx = -10 * r; P.lean = -0.34 * r; P.tilt = -0.3 * r;
        P.aF = [-18, -34 * r + 10]; P.aB = [26, -46 * r]; P.hF = P.hB = 'open';
        P.fF = [24, -10 - 14 * r]; P.fB = [-22, -10];
        ex = { eyes: 'squeeze', brows: 'worried', mouth: 'o' };
        break;
      }

      case 'air': {
        const E = ease(Math.min(1, t / 0.2));
        P.legOver = true; P.hy = -104; P.lean = -0.22 * E; P.tilt = 0.12;
        P.fF = [lerp(20, 88, E), lerp(-40, -48, E)]; P.fB = [-12, -50];
        P.aF = [-14, 6]; P.aB = [26, -34];
        ex = { eyes: 'open', brows: 'angry', mouth: 'yell' };
        break;
      }

      case 'ko': {
        P.hy = -102; P.lean = 0; P.tilt = -0.15;
        P.fF = [-10, -10]; P.fB = [-16, -12];
        P.aF = [-18, -60]; P.aB = [24, -56]; P.hF = P.hB = 'open';
        P.rot = -PI / 2; P.ox = 98; P.oy = -24;
        if (t > 0 && t < 0.3) P.oy -= Math.sin((t / 0.3) * PI) * 12;
        ex = { eyes: 'x', brows: 'worried', mouth: 'open' };
        break;
      }

      case 'dizzy': {
        const w = Math.sin(time * 3.2);
        P.hx = w * 6; P.lean = 0.05 + w * 0.13; P.tilt = -w * 0.22 + 0.1;
        P.aF = [6 + w * 8, 60]; P.aB = [12 - w * 6, 58]; P.hF = P.hB = 'open';
        P.fF = [14, -10]; P.fB = [-14, -10]; P.hy = -100 + Math.abs(w) * 2;
        P.stars = true;
        ex = { eyes: 'spiral', brows: 'worried', mouth: 'wavy' };
        break;
      }

      case 'special': {
        const e = strike(t), E = Math.max(0, e);
        P.aF = [24 + 44 * e, -22 + 14 * E]; P.aB = [30 + 34 * e, -26 + 12 * E];
        P.hF = P.hB = E > 0.2 ? 'open' : 'fist';
        P.lean = 0.04 + 0.16 * E; P.hx = 4 * E; P.fF = [24 + 6 * E, -10]; P.fB = [-24, -10];
        P.glow = E;
        ex = { eyes: 'open', brows: 'angry', mouth: 'yell' };
        break;
      }

      case 'super': {
        const p = ease(Math.min(1, t * 3));
        const tr = Math.sin(time * 40) * 0.8 * p;
        P.hy = -98 + tr; P.lean = -0.1 * p; P.tilt = -0.22 * p;
        P.fF = [28, -10]; P.fB = [-28, -10];
        P.aF = [lerp(22, -16, p), lerp(-24, -58, p)]; P.aB = [lerp(32, 40, p), lerp(-20, -52, p)];
        P.aura = Math.max(0.35, p);
        ex = { eyes: 'wide', brows: 'angry', mouth: 'yell' };
        break;
      }

      case 'stash':
        ex = usePose(P, t, time, bob, (opts && opts.item) || def.favorite || 'joint', opts && opts.trick);
        break;

      case 'victory':
        victoryPose(P, L.victory, time);
        ex = { eyes: 'happy', brows: 'raised', mouth: 'grin', blush: true };
        break;

      case 'intro':
        introPose(P, L.intro, time, L);
        ex = { eyes: blink ? 'closed' : 'open', brows: L.introBrow || 'neutral', mouth: L.introMouth || 'smirk' };
        break;

      case 'sit': {
        const br = Math.sin(time * 2 + ph) * 0.8;
        P.hx = 0; P.hy = -52 + br * 0.3; P.lean = -0.2; P.tilt = 0.08 + br * 0.02;
        P.fF = [50, -10]; P.fB = [42, -10];
        P.aF = [36, 34]; P.hF = 'open'; P.aB = [-22, 14]; P.hB = 'open';
        if (opts && opts.item) { P.aF = [30, 4]; P.hF = 'fist'; P.item = opts.item; P.itemHold = true; }
        ex = { eyes: blink ? 'closed' : 'half', brows: 'neutral', mouth: 'smile', blush: true };
        break;
      }

      case 'greenout': {
        const br = Math.sin(time * 1.6);
        P.hy = -24; P.hx = -4; P.lean = -0.04 + br * 0.03; P.tilt = 0.5 + br * 0.04;
        P.fF = [64, -9]; P.fB = [54, -8];
        P.aF = [18, 74]; P.aB = [10, 74]; P.hF = P.hB = 'open';
        P.zs = true;
        ex = { eyes: 'closed', brows: 'worried', mouth: 'snore' };
        break;
      }

      case 'portrait':
        P.lean = 0.03; P.aF = [4, 60]; P.aB = [10, 58]; P.hF = P.hB = 'open';
        ex = { eyes: 'open', brows: L.brows, mouth: L.mood }; // never blink: UI caches portraits
        break;

      default:
        P.hy += bob;
    }
    P.ex = ex;
    return P;
  }

  /* =====================================================================
   * body parts
   * ===================================================================*/
  function drawHand(ctx, L, x, y, dx, dy, lw, mode) {
    const skin = L.skin;
    if (mode === 'point') {
      ctx.lineCap = 'round';
      ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x + dx * 13, y + dy * 13);
      ctx.strokeStyle = C(OUT); ctx.lineWidth = 5 + lw * 1.6; ctx.stroke();
      ctx.strokeStyle = C(skin); ctx.lineWidth = 5; ctx.stroke();
    } else if (mode === 'thumb') {
      ctx.beginPath(); ctx.ellipse(x + 1, y - 8, 3.2, 5, 0, 0, TAU);
      fillOut(ctx, skin, lw * 0.7);
    }
    ctx.beginPath();
    if (mode === 'open') ctx.ellipse(x + dx * 2, y + dy * 2, 8.5, 6.5, Math.atan2(dy, dx), 0, TAU);
    else ctx.arc(x, y, 7.8, 0, TAU);
    fillOut(ctx, skin, lw * 0.85);
    if (!LO) {
      const a = Math.atan2(dy, dx);
      ctx.beginPath();
      if (mode === 'open') { ctx.moveTo(x + dx * 5 - dy * 2, y + dy * 5 + dx * 2); ctx.lineTo(x + dx * 9 - dy * 2, y + dy * 9 + dx * 2); }
      else ctx.arc(x, y, 4.6, a - 0.9, a + 0.9);
      ctx.strokeStyle = C(shade(skin, -0.35)); ctx.lineWidth = lw * 0.4; ctx.stroke();
    }
  }

  function drawArm(ctx, L, p, lw, mode, back, hook) {
    const w = 15 * Math.sqrt(L.build || 1);
    const col = back ? shade(L.sleeve, -0.14) : L.sleeve;
    limb(ctx, p, w, col, lw);
    let dx = p[4] - p[2], dy = p[5] - p[3];
    const len = Math.sqrt(dx * dx + dy * dy) || 1;
    dx /= len; dy /= len;
    if (L.cuff) {
      ctx.beginPath(); ctx.arc(p[4] - dx * 2, p[5] - dy * 2, 6.3, 0, TAU);
      fillOut(ctx, back ? shade(L.cuff, -0.12) : L.cuff, lw * 0.6);
    }
    if (hook) hook(p[4] + dx * 3, p[5] + dy * 3, dx, dy);
    drawHand(ctx, L, p[4] + dx * 3, p[5] + dy * 3, dx, dy, lw, mode);
  }

  function drawLeg(ctx, L, p, lw, back) {
    const w = 18 * Math.sqrt(L.build || 1);
    const col = back ? shade(L.pants, -0.14) : L.pants;
    limb(ctx, p, w, col, lw);
    let sx = p[4] - p[2], sy = p[5] - p[3];
    const len = Math.sqrt(sx * sx + sy * sy) || 1;
    sx /= len; sy /= len;
    const fx = sy, fy = -sx; // toe direction
    const cx = p[4] + fx * 7 + sx * 3, cy = p[5] + fy * 7 + sy * 3;
    const sc = back ? shade(L.shoes, -0.1) : L.shoes;
    const ang = Math.atan2(fy, fx);
    ctx.beginPath(); ctx.ellipse(cx, cy, 14, 7, ang, 0, TAU);
    fillOut(ctx, sc, lw);
    if (!LO) {
      ctx.beginPath(); ctx.ellipse(cx + fx * 4 - sx * 2.5, cy + fy * 4 - sy * 2.5, 4.5, 1.7, ang, 0, TAU);
      ctx.fillStyle = C(shade(sc, 0.35)); ctx.fill();
    }
  }

  function torsoPath(ctx, sw, ww, hw, hem, T) {
    ctx.beginPath();
    ctx.moveTo(-sw + 1, -T + 8);
    ctx.quadraticCurveTo(-sw - 1, -T - 3, -sw + 10, -T - 4);
    ctx.lineTo(sw - 8, -T - 4);
    ctx.quadraticCurveTo(sw + 3, -T - 3, sw + 2, -T + 8);
    ctx.quadraticCurveTo(ww + 5, -T * 0.45, ww + 1, -2);
    ctx.lineTo(hw, hem);
    ctx.lineTo(-hw, hem);
    ctx.lineTo(-ww - 1, -2);
    ctx.quadraticCurveTo(-ww - 4, -T * 0.45, -sw + 1, -T + 8);
    ctx.closePath();
  }

  // torso is drawn in torso space: origin at the hip centre, up = -y, chest centre-line at x = 5
  function drawTorso(ctx, L, lw) {
    const b = L.build || 1, T = T_LEN, of = L.outfit, cx = 5;
    const long = of === 'kurta' || of === 'thobe';
    const sw = 24 * b, ww = 18 * b;
    const hem = long ? 50 : of === 'sweat' ? 10 : 14;
    const hw = long ? ww + 9 : ww + 2;
    const base = long ? L.shirt : L.jacket;

    torsoPath(ctx, sw, ww, hw, hem, T);
    ctx.fillStyle = C(base); ctx.fill();
    ctx.save(); ctx.clip();
    ctx.fillStyle = C(shade(base, -0.22));
    ctx.fillRect(-sw - 8, -T - 8, 14 * b, T + hem + 20);
    ctx.fillStyle = C(shade(base, 0.13));
    ctx.fillRect(sw - 10 * b, -T - 2, 5, T * 0.55);
    if (of === 'sweat') {
      ctx.fillStyle = C(shade(base, -0.12));
      ctx.fillRect(-hw - 2, hem - 7, hw * 2 + 4, 7);
    }
    if (long && !LO) {
      ctx.strokeStyle = C(shade(base, -0.18)); ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.moveTo(cx - 6, 8); ctx.lineTo(cx - 10, hem); ctx.moveTo(cx + 10, 10); ctx.lineTo(cx + 14, hem);
      ctx.stroke();
    }
    ctx.restore();
    torsoPath(ctx, sw, ww, hw, hem, T);
    strokeOut(ctx, lw);

    if (of === 'suit' || of === 'blazer') suitDetails(ctx, L, lw, sw, hem, T, b);
    else if (of === 'mao') maoDetails(ctx, L, lw, sw, hem, T);
    else if (of === 'sweat') sweatDetails(ctx, L, lw, T);
    else if (of === 'kurta') kurtaDetails(ctx, L, lw, sw, ww, T, b);
    else if (of === 'thobe') thobeDetails(ctx, L, lw, sw, ww, hw, hem, T);
  }

  function suitDetails(ctx, L, lw, sw, hem, T, b) {
    const cx = 5, blazer = L.outfit === 'blazer', open = !!L.open;
    const vb = blazer ? -T + 24 : -T + 27;
    // shirt / blouse
    ctx.beginPath();
    ctx.moveTo(cx - 8, -T - 4); ctx.lineTo(cx + 10, -T - 4);
    if (open) { ctx.lineTo(cx + 7, hem); ctx.lineTo(cx - 4, hem); } else ctx.lineTo(cx + 1, vb);
    ctx.closePath();
    ctx.fillStyle = C(L.shirt); ctx.fill();
    ctx.fillStyle = C(shade(L.shirt, -0.13));
    ctx.beginPath(); ctx.moveTo(cx - 6, -T - 4); ctx.lineTo(cx + 8, -T - 4); ctx.lineTo(cx + 1, -T + 4); ctx.closePath(); ctx.fill();
    // tie
    if (L.tie) {
      const end = open ? hem - 2 : vb + 2;
      ctx.beginPath();
      ctx.moveTo(cx - 1.5, -T + 2); ctx.lineTo(cx + 3.5, -T + 2); ctx.lineTo(cx + 6, end - 5);
      ctx.lineTo(cx + 1.5, end); ctx.lineTo(cx - 3, end - 5); ctx.closePath();
      fillOut(ctx, L.tie, lw * 0.6);
      if (!LO) {
        ctx.beginPath(); ctx.moveTo(cx + 3.4, -T + 6); ctx.lineTo(cx + 4.6, end - 7);
        ctx.strokeStyle = C(shade(L.tie, 0.28)); ctx.lineWidth = 1.4; ctx.stroke();
      }
      ctx.beginPath();
      ctx.moveTo(cx - 3, -T - 4); ctx.lineTo(cx + 5, -T - 4); ctx.lineTo(cx + 3.5, -T + 3); ctx.lineTo(cx - 1.5, -T + 3);
      ctx.closePath();
      fillOut(ctx, shade(L.tie, -0.15), lw * 0.6);
    }
    // collar points
    ctx.beginPath(); ctx.moveTo(cx - 9, -T - 5); ctx.lineTo(cx - 2, -T + 6); ctx.lineTo(cx, -T - 3); ctx.closePath();
    fillOut(ctx, L.shirt, lw * 0.5);
    ctx.beginPath(); ctx.moveTo(cx + 11, -T - 5); ctx.lineTo(cx + 4, -T + 6); ctx.lineTo(cx + 2, -T - 3); ctx.closePath();
    fillOut(ctx, L.shirt, lw * 0.5);
    // lapels
    const lap = shade(L.jacket, -0.1);
    const by = open ? -T + 30 : vb;
    const bxL = open ? cx - 3 : cx + 1, bxR = open ? cx + 6 : cx + 1;
    ctx.beginPath(); ctx.moveTo(cx - 8, -T - 4); ctx.lineTo(cx - 14, -T + 8); ctx.lineTo(cx - 9, -T + 11); ctx.lineTo(bxL, by); ctx.closePath();
    fillOut(ctx, lap, lw * 0.55);
    ctx.beginPath(); ctx.moveTo(cx + 10, -T - 4); ctx.lineTo(cx + 16, -T + 8); ctx.lineTo(cx + 12, -T + 11); ctx.lineTo(bxR, by); ctx.closePath();
    fillOut(ctx, lap, lw * 0.55);
    if (open) {
      ctx.beginPath(); ctx.moveTo(bxL, by); ctx.lineTo(cx - 4, hem); ctx.moveTo(bxR, by); ctx.lineTo(cx + 7, hem);
      strokeOut(ctx, lw * 0.55);
    } else {
      ctx.beginPath(); ctx.moveTo(cx + 1, vb); ctx.lineTo(cx + 2, hem); strokeOut(ctx, lw * 0.45);
      dot(ctx, cx + 3.6, vb + 7, 1.9, shade(L.jacket, -0.5));
      if (vb + 19 < hem - 3) dot(ctx, cx + 3.8, vb + 19, 1.9, shade(L.jacket, -0.5));
    }
    // embroidered trim
    if (L.trim && L.trim.length) {
      for (let i = 0; i < 6; i++) {
        const k = (i + 0.5) / 6;
        dot(ctx, lerp(cx - 8, bxL, k) - 2.5, lerp(-T - 4, by, k), 1.7, L.trim[i % L.trim.length]);
        dot(ctx, lerp(cx + 10, bxR, k) + 2.5, lerp(-T - 4, by, k), 1.7, L.trim[(i + 1) % L.trim.length]);
      }
    }
    // pearls
    if (L.pearls) {
      for (let i = 0; i <= 6; i++) {
        const k = i / 6;
        ctx.beginPath(); ctx.arc(lerp(cx - 7, cx + 9, k), -T - 2 + Math.sin(k * PI) * 9, 1.9, 0, TAU);
        fillOut(ctx, '#fbf8f0', 0.8);
      }
    }
    // pocket square + pin
    if (L.pocket) {
      const px = -sw + 10 * b, py = -T + 20;
      ctx.beginPath(); ctx.moveTo(px - 4, py); ctx.lineTo(px - 2, py - 5); ctx.lineTo(px + 1, py - 2); ctx.lineTo(px + 3, py - 6); ctx.lineTo(px + 5, py);
      ctx.closePath(); fillOut(ctx, L.pocket, lw * 0.45);
      ctx.beginPath(); ctx.moveTo(px - 6, py); ctx.lineTo(px + 7, py); strokeOut(ctx, lw * 0.45);
    }
    if (L.pin) {
      ctx.beginPath(); ctx.arc(cx + 13, -T + 6, 2.3, 0, TAU); fillOut(ctx, L.pin, 1);
    }
  }

  function maoDetails(ctx, L, lw, sw, hem, T) {
    const cx = 5;
    ctx.beginPath(); ctx.moveTo(cx - 9, -T - 6); ctx.lineTo(cx + 11, -T - 6); ctx.lineTo(cx + 10, -T + 1); ctx.lineTo(cx - 8, -T + 1); ctx.closePath();
    fillOut(ctx, shade(L.jacket, 0.1), lw * 0.6);
    ctx.beginPath(); ctx.moveTo(cx + 1, -T + 1); ctx.lineTo(cx + 2, hem); strokeOut(ctx, lw * 0.5);
    for (let i = 0; i < 4; i++) dot(ctx, cx + 3.5, -T + 9 + i * 12, 1.9, shade(L.jacket, 0.45));
    ctx.strokeStyle = C(shade(L.jacket, 0.28)); ctx.lineWidth = 1.4;
    ctx.strokeRect(-sw + 9, -T + 14, 12, 10); ctx.strokeRect(cx + 7, -T + 14, 10, 10);
    ctx.strokeRect(-sw + 9, -T + 40, 13, 12); ctx.strokeRect(cx + 7, -T + 40, 11, 12);
  }

  function sweatDetails(ctx, L, lw, T) {
    const cx = 5;
    ctx.lineCap = 'round';
    ctx.beginPath(); ctx.moveTo(cx - 10, -T - 4); ctx.quadraticCurveTo(cx + 1, -T + 7, cx + 12, -T - 4);
    ctx.strokeStyle = C(OUT); ctx.lineWidth = 6 + lw; ctx.stroke();
    ctx.strokeStyle = C(shade(L.jacket, -0.14)); ctx.lineWidth = 6; ctx.stroke();
    // small trident emblem
    const ex0 = cx + 12, ey0 = -T + 17;
    ctx.strokeStyle = C('#f2c230'); ctx.lineWidth = 1.7; ctx.lineJoin = 'round';
    ctx.beginPath();
    ctx.moveTo(ex0, ey0 - 5); ctx.lineTo(ex0, ey0 + 5);
    ctx.moveTo(ex0 - 4, ey0 - 4); ctx.lineTo(ex0 - 4, ey0 + 2); ctx.lineTo(ex0, ey0 + 5); ctx.lineTo(ex0 + 4, ey0 + 2); ctx.lineTo(ex0 + 4, ey0 - 4);
    ctx.stroke();
    if (!LO) {
      ctx.strokeStyle = C(shade(L.jacket, -0.22)); ctx.lineWidth = 1.3;
      ctx.beginPath(); ctx.moveTo(-8, -T + 30); ctx.quadraticCurveTo(0, -T + 34, 6, -T + 30); ctx.moveTo(-4, -T + 44); ctx.quadraticCurveTo(4, -T + 47, 10, -T + 43); ctx.stroke();
    }
  }

  function kurtaDetails(ctx, L, lw, sw, ww, T, b) {
    const cx = 5, vc = L.vest;
    const vestPath = () => {
      ctx.beginPath();
      ctx.moveTo(-sw + 6, -T + 12);
      ctx.quadraticCurveTo(-sw + 4, -T - 3, -sw + 12, -T - 4);
      ctx.lineTo(sw - 10, -T - 4);
      ctx.quadraticCurveTo(sw - 2, -T - 3, sw - 3, -T + 12);
      ctx.lineTo(ww + 2, 8);
      ctx.lineTo(-ww - 2, 8);
      ctx.closePath();
    };
    vestPath();
    ctx.fillStyle = C(vc); ctx.fill();
    ctx.save(); ctx.clip();
    ctx.fillStyle = C(shade(vc, -0.2)); ctx.fillRect(-sw, -T - 6, 12 * b, T + 20);
    ctx.restore();
    vestPath(); strokeOut(ctx, lw * 0.8);
    // stand collar
    ctx.beginPath(); ctx.moveTo(cx - 8, -T - 6); ctx.lineTo(cx + 10, -T - 6); ctx.lineTo(cx + 9, -T); ctx.lineTo(cx - 7, -T); ctx.closePath();
    fillOut(ctx, vc, lw * 0.5);
    ctx.beginPath(); ctx.moveTo(cx + 1, -T); ctx.lineTo(cx + 1, 8); strokeOut(ctx, lw * 0.45);
    for (let i = 0; i < 4; i++) dot(ctx, cx + 3.2, -T + 7 + i * 14, 1.7, '#f1e2b8');
    if (L.pocket) {
      const px = -sw + 12, py = -T + 20;
      ctx.beginPath(); ctx.moveTo(px - 3, py); ctx.lineTo(px, py - 4); ctx.lineTo(px + 3, py); ctx.closePath(); fillOut(ctx, L.pocket, 1);
      ctx.beginPath(); ctx.moveTo(px - 6, py); ctx.lineTo(px + 6, py); strokeOut(ctx, lw * 0.4);
    }
  }

  function thobeDetails(ctx, L, lw, sw, ww, hw, hem, T) {
    const cx = 5, bc = L.bisht;
    ctx.beginPath(); ctx.moveTo(cx - 8, -T - 4); ctx.quadraticCurveTo(cx + 1, -T + 4, cx + 10, -T - 4); strokeOut(ctx, lw * 0.6);
    ctx.beginPath(); ctx.moveTo(cx + 1, -T + 1); ctx.lineTo(cx + 1, -T + 22); strokeOut(ctx, lw * 0.45);
    const backPanel = () => {
      ctx.beginPath();
      ctx.moveTo(-sw - 2, -T + 6);
      ctx.quadraticCurveTo(-sw - 2, -T - 5, -sw + 9, -T - 6);
      ctx.lineTo(cx - 7, -T - 6);
      ctx.quadraticCurveTo(cx - 10, -T + 30, cx - 8, hem + 3);
      ctx.lineTo(-hw - 4, hem + 3);
      ctx.quadraticCurveTo(-ww - 6, -T * 0.4, -sw - 2, -T + 6);
      ctx.closePath();
    };
    const frontPanel = () => {
      ctx.beginPath();
      ctx.moveTo(cx + 11, -T - 6);
      ctx.lineTo(sw - 7, -T - 6);
      ctx.quadraticCurveTo(sw + 4, -T - 4, sw + 3, -T + 8);
      ctx.quadraticCurveTo(ww + 7, -T * 0.4, hw + 4, hem + 3);
      ctx.lineTo(cx + 12, hem + 3);
      ctx.quadraticCurveTo(cx + 14, -T + 30, cx + 11, -T - 6);
      ctx.closePath();
    };
    backPanel(); fillOut(ctx, shade(bc, -0.1), lw);
    frontPanel(); fillOut(ctx, bc, lw);
    ctx.strokeStyle = C(L.trimCol); ctx.lineWidth = 3; ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(cx - 7, -T - 5); ctx.quadraticCurveTo(cx - 10, -T + 30, cx - 8, hem + 2);
    ctx.moveTo(cx + 11, -T - 5); ctx.quadraticCurveTo(cx + 14, -T + 30, cx + 12, hem + 2);
    ctx.stroke();
  }

  /* ---------------- head ---------------- */
  function headPath(ctx, j) {
    ctx.beginPath();
    ctx.moveTo(-23, 2);
    ctx.bezierCurveTo(-25, -20, -14, -30, 1, -30);
    ctx.bezierCurveTo(16, -30, 25, -20, 25, -2);
    ctx.bezierCurveTo(25 + j, 12 + j, 20 + j, 26, 9, 30);
    ctx.quadraticCurveTo(2, 32, -6, 28);
    ctx.bezierCurveTo(-16 - j, 22, -22, 14, -23, 2);
    ctx.closePath();
  }

  function hairFill(ctx, L, lw) {
    ctx.fillStyle = C(L.hair); ctx.fill();
    ctx.strokeStyle = C(OUT); ctx.lineWidth = lw; ctx.stroke();
  }
  function hairStroke(ctx, col, p, w) {
    if (LO) return;
    ctx.lineCap = 'round';
    ctx.beginPath(); ctx.moveTo(p[0], p[1]); ctx.quadraticCurveTo(p[2], p[3], p[4], p[5]);
    ctx.strokeStyle = C(col); ctx.lineWidth = w; ctx.stroke();
  }
  function hairShine(ctx, L, p, w) { hairStroke(ctx, shade(L.hair, 0.32), p, w || 2.6); }
  function hairLine(ctx, L, p, w) { hairStroke(ctx, shade(L.hair, -0.32), p, w || 1.4); }

  // red-and-white checked cloth (shemagh)
  function checkedCloth(ctx, lw, build) {
    build();
    ctx.fillStyle = C('#f7f4ef'); ctx.fill();
    if (!LO) {
      ctx.save(); ctx.clip();
      ctx.strokeStyle = C('#c8202f'); ctx.lineWidth = 1.7;
      ctx.beginPath();
      for (let i = -90; i <= 90; i += 7) {
        ctx.moveTo(i - 70, -70); ctx.lineTo(i + 70, 70);
        ctx.moveTo(i + 70, -70); ctx.lineTo(i - 70, 70);
      }
      ctx.stroke();
      ctx.restore();
      build();
    }
    strokeOut(ctx, lw);
  }

  function hairBack(ctx, L, lw) {
    switch (L.hairStyle) {
      case 'bob': {
        const s = L.bobShort ? 9 : 0;
        ctx.beginPath();
        ctx.moveTo(4, -34);
        ctx.bezierCurveTo(-28, -38, -38, -6, -33, 22 - s);
        ctx.quadraticCurveTo(-30, 38 - s, -14, 38 - s);
        ctx.quadraticCurveTo(0, 38 - s, 8, 30 - s);
        ctx.closePath();
        ctx.fillStyle = C(shade(L.hair, -0.15)); ctx.fill(); strokeOut(ctx, lw);
        break;
      }
      case 'updo':
        ctx.beginPath(); ctx.ellipse(-26, -12, 11, 13, -0.3, 0, TAU);
        ctx.fillStyle = C(shade(L.hair, -0.12)); ctx.fill(); strokeOut(ctx, lw);
        hairLine(ctx, L, [-32, -16, -26, -22, -20, -14], 1.4);
        break;
      case 'pulled':
        ctx.beginPath(); ctx.ellipse(-27, 2, 9, 10, 0.2, 0, TAU);
        ctx.fillStyle = C(shade(L.hair, -0.1)); ctx.fill(); strokeOut(ctx, lw);
        hairShine(ctx, L, [-31, -2, -28, -6, -24, -3], 1.6);
        break;
      case 'shemagh':
        checkedCloth(ctx, lw, () => {
          ctx.beginPath();
          ctx.moveTo(2, -40);
          ctx.bezierCurveTo(-34, -40, -42, 4, -40, 56);
          ctx.lineTo(-8, 58);
          ctx.quadraticCurveTo(-20, 24, -14, 4);
          ctx.closePath();
        });
        break;
    }
  }

  function hairFront(ctx, L, lw) {
    const v = L.v || 0, hl = L.hl || 0;
    switch (L.hairStyle) {
      case 'neat': case 'tousled': case 'buzz': {
        const tous = L.hairStyle === 'tousled', buzz = L.hairStyle === 'buzz';
        const vv = buzz ? -3 : v;
        ctx.beginPath();
        ctx.moveTo(-22, 8);
        ctx.bezierCurveTo(-29, -6, -28, -30, -6, -34 - vv);
        ctx.bezierCurveTo(12, -37 - vv, 27, -31 - vv, 27, -17 - hl * 0.3);
        if (tous) {
          ctx.lineTo(25, -11); ctx.lineTo(21, -15); ctx.lineTo(17, -10); ctx.lineTo(13, -15);
          ctx.lineTo(8, -12); ctx.lineTo(4, -17); ctx.lineTo(-3, -15);
        } else {
          ctx.quadraticCurveTo(25, -12 - hl, 19, -13 - hl);
          ctx.quadraticCurveTo(8, -20 - hl, -3, -15 - hl);
        }
        ctx.quadraticCurveTo(-9, -11, -10, 0);
        ctx.lineTo(-13, 8);
        ctx.closePath();
        hairFill(ctx, L, lw);
        if (!buzz) hairLine(ctx, L, [0, -34 - vv, 6, -28 - vv, 11, -21 - hl], 1.4);
        hairShine(ctx, L, [-17, -24, -6, -33 - vv, 10, -32 - vv], buzz ? 1.6 : 2.6);
        if (tous) hairLine(ctx, L, [6, -26, 12, -22, 16, -14], 1.2);
        break;
      }
      case 'wavy': {
        ctx.beginPath();
        ctx.moveTo(-22, 8);
        ctx.bezierCurveTo(-29, -6, -29, -26, -14, -31);
        ctx.quadraticCurveTo(-10, -37, -3, -34);
        ctx.quadraticCurveTo(3, -39, 10, -35);
        ctx.quadraticCurveTo(17, -37, 21, -31);
        ctx.quadraticCurveTo(28, -28, 26, -18);
        ctx.quadraticCurveTo(24, -13, 19, -14);
        ctx.quadraticCurveTo(9, -20, -2, -15);
        ctx.quadraticCurveTo(-9, -11, -10, 0);
        ctx.lineTo(-13, 8);
        ctx.closePath();
        hairFill(ctx, L, lw);
        hairLine(ctx, L, [-6, -30, 2, -27, 8, -22], 1.3);
        hairLine(ctx, L, [8, -31, 15, -27, 19, -20], 1.3);
        hairShine(ctx, L, [-18, -24, -10, -32, -2, -32], 2.4);
        break;
      }
      case 'swoop': {
        ctx.beginPath();
        ctx.moveTo(-23, 10);
        ctx.bezierCurveTo(-35, -8, -31, -38, -6, -41);
        ctx.bezierCurveTo(14, -44, 33, -37, 34, -24);
        ctx.quadraticCurveTo(36, -13, 27, -11);
        ctx.quadraticCurveTo(21, -19, 9, -17);
        ctx.quadraticCurveTo(-2, -16, -7, -10);
        ctx.quadraticCurveTo(-11, -3, -10, 4);
        ctx.lineTo(-13, 10);
        ctx.closePath();
        hairFill(ctx, L, lw);
        hairLine(ctx, L, [-24, -18, -8, -34, 20, -33], 1.5);
        hairLine(ctx, L, [-20, -6, -4, -24, 26, -22], 1.3);
        hairShine(ctx, L, [-18, -30, 2, -40, 24, -35], 3);
        hairShine(ctx, L, [6, -26, 22, -30, 31, -20], 1.8);
        break;
      }
      case 'flattop': {
        ctx.beginPath();
        ctx.moveTo(-20, -16);
        ctx.lineTo(-22, -36);
        ctx.quadraticCurveTo(0, -42, 22, -38);
        ctx.quadraticCurveTo(31, -34, 28, -23);
        ctx.quadraticCurveTo(24, -16, 16, -18);
        ctx.quadraticCurveTo(6, -21, -4, -19);
        ctx.closePath();
        hairFill(ctx, L, lw);
        hairShine(ctx, L, [-16, -33, 2, -39, 20, -35], 2.6);
        hairLine(ctx, L, [-14, -24, 4, -30, 22, -27], 1.2);
        break;
      }
      case 'receding': {
        ctx.beginPath();
        ctx.moveTo(-22, 8);
        ctx.bezierCurveTo(-29, -6, -28, -24, -16, -29);
        ctx.quadraticCurveTo(-10, -24, -9, -13);
        ctx.quadraticCurveTo(-10, -3, -10, 2);
        ctx.lineTo(-13, 8);
        ctx.closePath();
        hairFill(ctx, L, lw);
        if (!LO) {
          ctx.save(); ctx.globalAlpha *= 0.7;
          ctx.strokeStyle = C(L.hair); ctx.lineWidth = 1.6; ctx.lineCap = 'round';
          ctx.beginPath();
          ctx.moveTo(-14, -29); ctx.quadraticCurveTo(-2, -33, 12, -28);
          ctx.moveTo(-12, -26); ctx.quadraticCurveTo(0, -30, 14, -24);
          ctx.stroke();
          ctx.restore();
        }
        break;
      }
      case 'balding': {
        ctx.beginPath();
        ctx.moveTo(-22, 8);
        ctx.bezierCurveTo(-28, -4, -27, -18, -20, -24);
        ctx.quadraticCurveTo(-13, -17, -11, -7);
        ctx.lineTo(-10, 2);
        ctx.lineTo(-13, 8);
        ctx.closePath();
        hairFill(ctx, L, lw);
        if (!LO) {
          ctx.save(); ctx.globalAlpha *= 0.45;
          ctx.strokeStyle = C(L.hair); ctx.lineWidth = 1.3; ctx.lineCap = 'round';
          ctx.beginPath(); ctx.moveTo(-16, -27); ctx.quadraticCurveTo(-4, -31, 8, -28); ctx.stroke();
          ctx.restore();
        }
        break;
      }
      case 'bob': {
        const s = L.bobShort ? 1 : 0;
        ctx.beginPath();
        ctx.moveTo(-21, 14 - s * 4);
        ctx.bezierCurveTo(-31, -10, -24, -35, 0, -36);
        ctx.bezierCurveTo(19, -37, 30, -26, 29, -8);
        ctx.quadraticCurveTo(30, 8 - s * 6, 27, 22 - s * 10);
        ctx.quadraticCurveTo(22, 6, 21, -6);
        if (s) { ctx.quadraticCurveTo(14, -10, 8, -9); ctx.quadraticCurveTo(-2, -16, -8, -12); }
        else { ctx.quadraticCurveTo(12, -11, 4, -20); ctx.quadraticCurveTo(-6, -14, -10, -4); }
        ctx.quadraticCurveTo(-13, 4, -13, 14 - s * 4);
        ctx.closePath();
        hairFill(ctx, L, lw);
        hairShine(ctx, L, [-16, -26, 0, -35, 18, -31], 3);
        hairLine(ctx, L, [6, -30, 14, -22, 20, -8], 1.3);
        break;
      }
      case 'updo': {
        ctx.beginPath();
        ctx.moveTo(-21, 6);
        ctx.bezierCurveTo(-34, -6, -32, -37, -6, -42);
        ctx.bezierCurveTo(16, -46, 33, -34, 28, -19);
        ctx.quadraticCurveTo(25, -12, 18, -15);
        ctx.quadraticCurveTo(8, -23, -2, -18);
        ctx.quadraticCurveTo(-9, -12, -10, 0);
        ctx.lineTo(-13, 6);
        ctx.closePath();
        hairFill(ctx, L, lw);
        hairLine(ctx, L, [20, -18, 4, -34, -20, -28], 1.3);
        hairLine(ctx, L, [16, -22, -2, -30, -24, -16], 1.3);
        hairShine(ctx, L, [-14, -34, 4, -43, 22, -38], 3);
        break;
      }
      case 'pulled': {
        ctx.beginPath();
        ctx.moveTo(-21, 6);
        ctx.bezierCurveTo(-28, -12, -21, -33, 0, -33);
        ctx.bezierCurveTo(16, -33, 26, -25, 25.5, -14);
        ctx.quadraticCurveTo(13, -21, 1, -17);
        ctx.quadraticCurveTo(-8, -12, -10, 0);
        ctx.lineTo(-13, 6);
        ctx.closePath();
        hairFill(ctx, L, lw);
        hairLine(ctx, L, [20, -20, 0, -28, -20, -16], 1.2);
        hairShine(ctx, L, [-12, -28, 4, -33, 18, -28], 2.4);
        break;
      }
      // 'shemagh': handled by shemaghFront()
    }
  }

  function shemaghFront(ctx, lw) {
    checkedCloth(ctx, lw, () => {
      ctx.beginPath();
      ctx.moveTo(-15, 34);
      ctx.bezierCurveTo(-29, 6, -31, -40, 2, -41);
      ctx.bezierCurveTo(29, -42, 35, -18, 31, 2);
      ctx.quadraticCurveTo(33, 26, 31, 50);
      ctx.lineTo(23, 52);
      ctx.quadraticCurveTo(25, 18, 23, -4);
      ctx.quadraticCurveTo(20, -14, 6, -15);
      ctx.quadraticCurveTo(-8, -15, -12, -6);
      ctx.quadraticCurveTo(-15, 12, -10, 34);
      ctx.closePath();
    });
    // agal: double black cord ring around the crown
    for (let i = 0; i < 2; i++) {
      ctx.beginPath(); ctx.ellipse(4, -24 + i * 5, 27, 7, -0.04, 0, TAU);
      ctx.strokeStyle = C(OUT); ctx.lineWidth = 5.5; ctx.stroke();
      ctx.strokeStyle = C('#2b2b2e'); ctx.lineWidth = 3; ctx.stroke();
    }
  }

  function drawEar(ctx, L, lw) {
    ctx.beginPath(); ctx.ellipse(-14.5, 3, 5.5, 8, -0.12, 0, TAU);
    fillOut(ctx, L.skin, lw * 0.8);
    ctx.beginPath(); ctx.arc(-14, 3, 3, -1.9, 1.9);
    ctx.strokeStyle = C(shade(L.skin, -0.3)); ctx.lineWidth = lw * 0.45; ctx.stroke();
    if (L.earring) { ctx.beginPath(); ctx.arc(-14.5, 12.5, 2.2, 0, TAU); fillOut(ctx, '#fbf8f0', 0.8); }
  }

  function drawBeard(ctx, L, lw) {
    const kind = L.beard;
    const f = kind === 'full' ? 5 : kind === 'short' ? 1 : 0;
    ctx.beginPath();
    ctx.moveTo(-11, -3);
    ctx.lineTo(-12.5, 8);
    ctx.bezierCurveTo(-12, 25 + f, -1, 32 + f, 9, 32.5 + f);
    ctx.bezierCurveTo(21, 32 + f, 27, 18, 26, 1);
    ctx.quadraticCurveTo(21, 11, 14, 10.5);
    ctx.quadraticCurveTo(8, 9, 1, 10);
    ctx.quadraticCurveTo(-6, 8, -11, -3);
    ctx.closePath();
    if (kind === 'stubble') {
      ctx.save(); ctx.globalAlpha *= 0.3; ctx.fillStyle = C(L.beardCol); ctx.fill(); ctx.restore();
      return;
    }
    ctx.fillStyle = C(L.beardCol); ctx.fill();
    ctx.strokeStyle = C(OUT); ctx.lineWidth = lw * 0.8; ctx.stroke();
    hairStroke(ctx, shade(L.beardCol, 0.25), [0, 26 + f, 10, 31 + f, 20, 22], 1.5);
  }

  function drawStache(ctx, L, lw) {
    const big = L.bigStache ? 2.5 : 0;
    ctx.beginPath();
    ctx.moveTo(1 - big * 0.4, 14.5);
    ctx.quadraticCurveTo(8, 8 - big, 17 + big * 0.4, 13);
    ctx.quadraticCurveTo(18 + big * 0.4, 16 + big * 0.4, 15, 16);
    ctx.quadraticCurveTo(8, 13 + big * 0.3, 3, 16.5 + big * 0.3);
    ctx.closePath();
    if (L.beard === 'stubble') {
      ctx.save(); ctx.globalAlpha *= 0.35; ctx.fillStyle = C(L.beardCol); ctx.fill(); ctx.restore();
      return;
    }
    ctx.fillStyle = C(L.beardCol); ctx.fill();
    ctx.strokeStyle = C(OUT); ctx.lineWidth = lw * 0.55; ctx.stroke();
  }

  function drawGlasses(ctx, L) {
    const thin = L.glasses === 'thin';
    ctx.strokeStyle = C(L.glassCol); ctx.lineWidth = thin ? 1.5 : 2.6; ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    rrect(ctx, -9.5, -9, 15, 12, 3.5); ctx.stroke();
    rrect(ctx, 9.5, -9, 12, 12, 3.5); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(5.5, -5); ctx.quadraticCurveTo(7.5, -7, 9.5, -5); ctx.moveTo(-9.5, -5); ctx.lineTo(-15, -3); ctx.stroke();
    if (!LO) {
      ctx.strokeStyle = 'rgba(255,255,255,0.55)'; ctx.lineWidth = 1.2;
      ctx.beginPath(); ctx.moveTo(-6, 0); ctx.lineTo(-2, -6); ctx.moveTo(12, 0); ctx.lineTo(15.5, -6); ctx.stroke();
    }
  }

  function drawEye(ctx, x, y, far, type, L, lw, time) {
    const k = far ? 0.84 : 1;
    const ink = C(OUT);
    ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    ctx.strokeStyle = ink;
    switch (type) {
      case 'closed':
        ctx.beginPath(); ctx.moveTo(x - 5 * k, y); ctx.quadraticCurveTo(x, y + 3.5, x + 5 * k, y);
        ctx.lineWidth = lw * 0.7; ctx.stroke();
        return;
      case 'happy':
        ctx.beginPath(); ctx.moveTo(x - 5 * k, y + 2); ctx.quadraticCurveTo(x, y - 5, x + 5 * k, y + 2);
        ctx.lineWidth = lw * 0.75; ctx.stroke();
        return;
      case 'squeeze': {
        const d = far ? -1 : 1;
        ctx.beginPath(); ctx.moveTo(x - 4 * d, y - 4); ctx.lineTo(x + 4 * d, y); ctx.lineTo(x - 4 * d, y + 4);
        ctx.lineWidth = lw * 0.75; ctx.stroke();
        return;
      }
      case 'x':
        ctx.beginPath();
        ctx.moveTo(x - 4 * k, y - 4); ctx.lineTo(x + 4 * k, y + 4);
        ctx.moveTo(x + 4 * k, y - 4); ctx.lineTo(x - 4 * k, y + 4);
        ctx.lineWidth = lw * 0.75; ctx.stroke();
        return;
      case 'spiral': {
        ctx.beginPath(); ctx.ellipse(x, y, 5.4 * k, 6, 0, 0, TAU);
        ctx.fillStyle = C('#ffffff'); ctx.fill(); ctx.lineWidth = lw * 0.5; ctx.stroke();
        const rot = time * 8 * (far ? -1 : 1);
        ctx.beginPath();
        for (let i = 0; i <= 22; i++) {
          const a = (i / 22) * PI * 4 + rot;
          const r = (0.3 + i * 0.21) * k;
          const px = x + Math.cos(a) * r, py = y + Math.sin(a) * r * 1.1;
          if (i) ctx.lineTo(px, py); else ctx.moveTo(px, py);
        }
        ctx.lineWidth = 1.3; ctx.stroke();
        return;
      }
      default: { // open / wide / half
        const wide = type === 'wide';
        const rx = 5 * k * (wide ? 1.15 : 1), ry = 6 * (wide ? 1.2 : 1);
        ctx.beginPath(); ctx.ellipse(x, y, rx, ry, 0, 0, TAU);
        ctx.fillStyle = C('#ffffff'); ctx.fill();
        ctx.lineWidth = lw * 0.5; ctx.stroke();
        const ir = (wide ? 2.2 : 3) * k;
        const iy = type === 'half' ? y + 1.6 : y + 0.6;
        ctx.beginPath(); ctx.arc(x + 1.4, iy, ir, 0, TAU); ctx.fillStyle = C(L.eye); ctx.fill();
        ctx.beginPath(); ctx.arc(x + 1.6, iy + 0.2, ir * 0.5, 0, TAU); ctx.fillStyle = C('#0b0b0f'); ctx.fill();
        ctx.beginPath(); ctx.arc(x + 0.5, iy - 1.4, 0.95, 0, TAU); ctx.fillStyle = '#ffffff'; ctx.fill();
        if (type === 'half') {
          ctx.beginPath(); ctx.ellipse(x, y, rx + 0.6, ry + 0.6, 0, PI, TAU); ctx.closePath();
          ctx.fillStyle = C(shade(L.skin, -0.08)); ctx.fill();
          ctx.beginPath(); ctx.moveTo(x - rx - 0.5, y); ctx.lineTo(x + rx + 0.5, y);
          ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.8; ctx.stroke();
        } else {
          ctx.beginPath(); ctx.ellipse(x, y, rx, ry, 0, PI * 1.1, PI * 1.9);
          ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.9; ctx.stroke();
        }
        if (L.female) {
          const ox = far ? x + rx * 0.7 : x - rx * 0.7, sgn = far ? 1 : -1;
          ctx.beginPath(); ctx.moveTo(ox, y - ry * 0.6); ctx.lineTo(ox + sgn * 3, y - ry - 0.5);
          ctx.strokeStyle = ink; ctx.lineWidth = 1.3; ctx.stroke();
        }
      }
    }
  }

  function drawBrows(ctx, L, type) {
    let a, b;
    switch (type) {
      case 'angry': a = [-8, -14, 4, -9]; b = [11, -9, 21, -13]; break;
      case 'worried': a = [-8, -9, 3, -14]; b = [11, -14, 20, -9.5]; break;
      case 'raised': a = [-8, -15, 3, -16.5]; b = [11, -16.5, 20, -15]; break;
      default: a = [-8, -11, 3, -12.5]; b = [11, -12.5, 20, -11];
    }
    ctx.strokeStyle = C(L.brow); ctx.lineWidth = L.browW || 3.3; ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(a[0], a[1]); ctx.quadraticCurveTo((a[0] + a[2]) / 2, Math.min(a[1], a[3]) - 1.5, a[2], a[3]);
    ctx.moveTo(b[0], b[1]); ctx.quadraticCurveTo((b[0] + b[2]) / 2, Math.min(b[1], b[3]) - 1.5, b[2], b[3]);
    ctx.stroke();
  }

  function drawMouth(ctx, L, type, lw, time) {
    const mx = 8, my = 18, ink = C(OUT);
    const lip = L.lips ? C(L.lips) : null;
    const lineW = lw * (lip ? 0.95 : 0.7);
    ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    switch (type) {
      case 'smile':
        ctx.beginPath(); ctx.moveTo(mx - 6, my - 2); ctx.quadraticCurveTo(mx + 1, my + 5, mx + 8, my - 3);
        ctx.strokeStyle = lip || ink; ctx.lineWidth = lineW; ctx.stroke();
        break;
      case 'grin': {
        const path = () => {
          ctx.beginPath(); ctx.moveTo(mx - 7, my - 3); ctx.quadraticCurveTo(mx + 1, my - 1, mx + 9, my - 4);
          ctx.quadraticCurveTo(mx + 3, my + 10, mx - 7, my - 3); ctx.closePath();
        };
        path(); ctx.fillStyle = C('#5b1a22'); ctx.fill();
        ctx.save(); ctx.clip();
        ctx.fillStyle = C('#ffffff'); ctx.fillRect(mx - 8, my - 6, 18, 4.6);
        ctx.fillStyle = C('#e0707a'); ctx.beginPath(); ctx.ellipse(mx + 2, my + 6, 5, 3, 0, 0, TAU); ctx.fill();
        ctx.restore();
        path(); ctx.strokeStyle = lip || ink; ctx.lineWidth = lw * 0.6; ctx.stroke();
        break;
      }
      case 'pout':
        ctx.beginPath(); ctx.ellipse(mx + 1, my, 4.4, 3.4, 0, 0, TAU);
        ctx.fillStyle = C(shade(L.skin, -0.22)); ctx.fill();
        ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.55; ctx.stroke();
        ctx.beginPath(); ctx.moveTo(mx - 2, my + 0.5); ctx.lineTo(mx + 4, my + 0.5); ctx.stroke();
        break;
      case 'smirk':
        ctx.beginPath(); ctx.moveTo(mx - 5, my); ctx.quadraticCurveTo(mx + 3, my + 2, mx + 9, my - 4);
        ctx.strokeStyle = lip || ink; ctx.lineWidth = lineW; ctx.stroke();
        break;
      case 'o':
        ctx.beginPath(); ctx.ellipse(mx + 1, my + 1, 3.8, 4.8, 0, 0, TAU);
        ctx.fillStyle = C('#4a1219'); ctx.fill(); ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.55; ctx.stroke();
        break;
      case 'open':
        ctx.beginPath(); ctx.ellipse(mx + 1, my + 2, 6, 4.2, 0.1, 0, TAU);
        ctx.fillStyle = C('#4a1219'); ctx.fill();
        ctx.beginPath(); ctx.ellipse(mx + 3, my + 4.2, 3, 1.8, 0, 0, TAU);
        ctx.fillStyle = C('#e0707a'); ctx.fill();
        ctx.beginPath(); ctx.ellipse(mx + 1, my + 2, 6, 4.2, 0.1, 0, TAU);
        ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.55; ctx.stroke();
        break;
      case 'yell': {
        const path = () => {
          ctx.beginPath(); ctx.moveTo(mx - 6, my - 3); ctx.quadraticCurveTo(mx + 2, my - 5, mx + 10, my - 3);
          ctx.quadraticCurveTo(mx + 9, my + 9, mx + 2, my + 9); ctx.quadraticCurveTo(mx - 6, my + 8, mx - 6, my - 3);
          ctx.closePath();
        };
        path(); ctx.fillStyle = C('#4a1219'); ctx.fill();
        ctx.save(); ctx.clip();
        ctx.fillStyle = C('#ffffff'); ctx.fillRect(mx - 7, my - 6, 18, 4.2);
        ctx.fillStyle = C('#e0707a'); ctx.beginPath(); ctx.ellipse(mx + 2, my + 8, 5, 3, 0, 0, TAU); ctx.fill();
        ctx.restore();
        path(); ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.6; ctx.stroke();
        break;
      }
      case 'grit':
        rrect(ctx, mx - 6, my - 4, 15, 7.5, 2.5);
        ctx.fillStyle = C('#ffffff'); ctx.fill(); ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.55; ctx.stroke();
        ctx.beginPath();
        ctx.moveTo(mx - 5, my - 0.3); ctx.lineTo(mx + 8, my - 0.3);
        ctx.moveTo(mx - 1, my - 4); ctx.lineTo(mx - 1, my + 3.5);
        ctx.moveTo(mx + 4, my - 4); ctx.lineTo(mx + 4, my + 3.5);
        ctx.lineWidth = lw * 0.3; ctx.stroke();
        break;
      case 'wavy': {
        ctx.beginPath();
        const w = Math.cos(time * 6);
        for (let i = 0; i <= 6; i++) {
          const px = mx - 6 + i * 2.6, py = my + (i % 2 ? -1.6 : 1.6) * w;
          if (i) ctx.lineTo(px, py); else ctx.moveTo(px, py);
        }
        ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.6; ctx.stroke();
        break;
      }
      case 'snore': {
        const k = 0.75 + 0.25 * Math.sin(time * 1.6);
        ctx.beginPath(); ctx.ellipse(mx + 1, my + 1, 2.6 * k, 3.4 * k, 0, 0, TAU);
        ctx.fillStyle = C('#4a1219'); ctx.fill(); ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.5; ctx.stroke();
        ctx.beginPath(); ctx.moveTo(mx + 3, my + 3); ctx.quadraticCurveTo(mx + 5, my + 8, mx + 4, my + 10 + 2 * k);
        ctx.strokeStyle = 'rgba(190,230,255,0.85)'; ctx.lineWidth = 1.6; ctx.stroke();
        break;
      }
      case 'puff':
        ctx.beginPath(); ctx.ellipse(21, 10, 6.5, 7, 0, 0, TAU);
        ctx.fillStyle = C(L.skin); ctx.fill();
        ctx.beginPath(); ctx.ellipse(21, 10, 6.5, 7, 0, -1.3, 1.3);
        ctx.strokeStyle = ink; ctx.lineWidth = lw * 0.6; ctx.stroke();
        ctx.beginPath(); ctx.ellipse(mx + 3, my, 2.4, 2, 0, 0, TAU);
        ctx.fillStyle = C('#4a1219'); ctx.fill();
        break;
      default: // flat
        ctx.beginPath(); ctx.moveTo(mx - 5, my); ctx.quadraticCurveTo(mx + 2, my + 1, mx + 8, my - 0.5);
        ctx.strokeStyle = lip || ink; ctx.lineWidth = lineW; ctx.stroke();
    }
  }

  function drawFace(ctx, L, ex, time, lw) {
    drawEye(ctx, -2, -3, false, ex.eyes || 'open', L, lw, time);
    drawEye(ctx, 15, -3, true, ex.eyes || 'open', L, lw, time);
    drawBrows(ctx, L, ex.brows || 'neutral');
    ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    ctx.beginPath(); ctx.moveTo(9.5, -1); ctx.quadraticCurveTo(16, 6, 13.5, 9.5); ctx.quadraticCurveTo(11, 11, 8, 9.5);
    ctx.strokeStyle = C(shade(L.skin, -0.42)); ctx.lineWidth = lw * 0.55; ctx.stroke();
    drawMouth(ctx, L, ex.mouth || 'flat', lw, time);
  }

  // head is drawn in head space: centre (0,0), face looks toward +x (3/4 view)
  function drawHead(ctx, L, ex, time, lw) {
    const st = L.hairStyle;
    headPath(ctx, L.jaw || 0);
    ctx.fillStyle = C(L.skin); ctx.fill();
    ctx.save(); ctx.clip();
    ctx.fillStyle = C(shade(L.skin, -0.17));
    ctx.beginPath(); ctx.ellipse(-25, 6, 12, 36, 0, 0, TAU); ctx.fill();
    ctx.beginPath(); ctx.ellipse(8, 36, 24, 8, 0, 0, TAU); ctx.fill();
    ctx.fillStyle = C(shade(L.skin, 0.14));
    ctx.beginPath(); ctx.ellipse(13, -17, 9, 5, -0.25, 0, TAU); ctx.fill();
    if (st === 'receding' || st === 'balding') {
      ctx.beginPath(); ctx.ellipse(2, -24, 11, 4.5, -0.1, 0, TAU); ctx.fill();
    }
    if (st === 'flattop') {
      ctx.beginPath(); ctx.moveTo(-26, 6); ctx.bezierCurveTo(-28, -10, -22, -18, -16, -21);
      ctx.lineTo(-5, -21); ctx.quadraticCurveTo(-10, -8, -9, 6); ctx.closePath();
      ctx.fillStyle = C(L.shaved); ctx.fill();
    }
    if (L.beard === 'stubble') drawBeard(ctx, L, lw);
    ctx.restore();
    headPath(ctx, L.jaw || 0); strokeOut(ctx, lw);

    if (L.beard && L.beard !== 'stubble') drawBeard(ctx, L, lw);
    if (L.stache) drawStache(ctx, L, lw);
    if (ex.blush || L.female) {
      ctx.save(); ctx.globalAlpha *= 0.22; ctx.fillStyle = C('#e0606a');
      ctx.beginPath(); ctx.ellipse(-5, 9, 5, 3, 0, 0, TAU); ctx.fill();
      ctx.beginPath(); ctx.ellipse(20, 9, 3.5, 3, 0, 0, TAU); ctx.fill();
      ctx.restore();
    }
    hairFront(ctx, L, lw);
    if (st !== 'bob' && st !== 'shemagh') drawEar(ctx, L, lw);
    drawFace(ctx, L, ex, time, lw);
    if (L.glasses) drawGlasses(ctx, L);
    if (st === 'shemagh') shemaghFront(ctx, lw);
  }

  /* ---------------- props / items / fx ---------------- */
  function fallbackItem(ctx, id, x, y, s) {
    ctx.save();
    ctx.translate(x, y);
    const k = s / 40;
    ctx.scale(k, k);
    ctx.lineWidth = 2.5; ctx.strokeStyle = OUT; ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    if (id === 'bong' || id === 'bubbler') {
      rrect(ctx, -6, -20, 12, 32, 4); ctx.fillStyle = 'rgba(120,220,170,0.85)'; ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.ellipse(0, 14, 11, 7, 0, 0, TAU); ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(5, 6); ctx.lineTo(14, -2); ctx.stroke();
      ctx.beginPath(); ctx.arc(15, -3, 3.5, 0, TAU); ctx.fillStyle = '#6b4a2b'; ctx.fill(); ctx.stroke();
    } else if (id === 'pipe') {
      ctx.beginPath(); ctx.moveTo(-14, 0); ctx.lineTo(6, 2); ctx.lineWidth = 6; ctx.stroke();
      ctx.strokeStyle = '#8a5a2b'; ctx.lineWidth = 3.5; ctx.stroke();
      ctx.strokeStyle = OUT; ctx.lineWidth = 2.5;
      rrect(ctx, 4, -8, 11, 13, 4); ctx.fillStyle = '#8a5a2b'; ctx.fill(); ctx.stroke();
    } else if (id === 'joint') {
      ctx.beginPath(); ctx.moveTo(-14, 2); ctx.lineTo(12, -2); ctx.lineWidth = 7; ctx.stroke();
      ctx.strokeStyle = '#f4f1e6'; ctx.lineWidth = 4.5; ctx.stroke();
      ctx.beginPath(); ctx.arc(13, -2, 3, 0, TAU); ctx.fillStyle = '#ff7a2a'; ctx.fill();
    } else {
      rrect(ctx, -4, -14, 8, 26, 3); ctx.fillStyle = id === 'cart' ? '#d9a93a' : '#3a3f4a'; ctx.fill(); ctx.stroke();
      rrect(ctx, -2.5, -20, 5, 7, 2); ctx.fillStyle = '#222'; ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.arc(0, 6, 1.6, 0, TAU); ctx.fillStyle = '#39ff6a'; ctx.fill();
    }
    ctx.restore();
  }

  function drawItemAt(ctx, id, x, y, s) {
    const S = window.Stash;
    ctx.save();
    try {
      if (S && typeof S.drawItem === 'function') S.drawItem(ctx, id, x, y, s);
      else fallbackItem(ctx, id, x, y, s);
    } catch (e) {
      try { fallbackItem(ctx, id, x, y, s); } catch (e2) { /* ignore */ }
    }
    ctx.restore();
  }

  function drawHeldItem(ctx, id, x, y, hold) {
    const big = id === 'bong' || id === 'bubbler';
    const s = big ? 44 : id === 'pipe' ? 30 : 26;
    if (hold) drawItemAt(ctx, id, x + 4, y - (big ? 16 : 9), s);
    else drawItemAt(ctx, id, x + 6, y + (big ? 15 : 0), s);
  }

  function drawProp(ctx, kind, x, y, dx, dy, lw) {
    ctx.save();
    ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    switch (kind) {
      case 'doc': {
        ctx.translate(x + 2, y - 22); ctx.rotate(-0.12);
        rrect(ctx, -12, -17, 24, 32, 2); fillOut(ctx, '#fbfaf3', lw * 0.7);
        ctx.strokeStyle = C('#9aa0a8'); ctx.lineWidth = 1.3; ctx.beginPath();
        for (let i = 0; i < 4; i++) { ctx.moveTo(-8, -11 + i * 6); ctx.lineTo(i === 3 ? 2 : 8, -11 + i * 6); }
        ctx.stroke();
        ctx.strokeStyle = C('#1b2a6b'); ctx.lineWidth = 1.6; ctx.beginPath();
        ctx.moveTo(-8, 10); ctx.lineTo(-5, 6); ctx.lineTo(-3, 11); ctx.lineTo(0, 6); ctx.lineTo(2, 11); ctx.lineTo(5, 6); ctx.lineTo(8, 10);
        ctx.stroke();
        break;
      }
      case 'bus': {
        ctx.translate(x + 2, y - 17);
        rrect(ctx, -19, -9, 38, 17, 4); fillOut(ctx, '#1f6feb', lw * 0.7);
        ctx.fillStyle = C('#dfefff');
        for (let i = 0; i < 4; i++) ctx.fillRect(-15 + i * 8, -6, 6, 6);
        ctx.fillStyle = C('#f5c400'); ctx.fillRect(-18, 2, 36, 2.5);
        ctx.beginPath(); ctx.arc(-11, 9, 4, 0, TAU); fillOut(ctx, '#222222', lw * 0.5);
        ctx.beginPath(); ctx.arc(11, 9, 4, 0, TAU); fillOut(ctx, '#222222', lw * 0.5);
        break;
      }
      case 'gavel': {
        ctx.beginPath(); ctx.moveTo(x, y + 4); ctx.lineTo(x + 6, y - 28);
        ctx.strokeStyle = C(OUT); ctx.lineWidth = 5 + lw; ctx.stroke();
        ctx.strokeStyle = C('#8a5a2b'); ctx.lineWidth = 5; ctx.stroke();
        ctx.translate(x + 6, y - 31); ctx.rotate(0.18);
        rrect(ctx, -12, -6, 24, 12, 3); fillOut(ctx, '#6b4220', lw * 0.7);
        ctx.fillStyle = C('#d4a73c'); ctx.fillRect(-8, -6, 3, 12); ctx.fillRect(5, -6, 3, 12);
        break;
      }
      case 'stick': {
        const ex = x + dx * 6 + 26, ey = y + dy * 6 + 12;
        ctx.beginPath(); ctx.moveTo(x - 6, y - 3); ctx.lineTo(ex, ey);
        ctx.strokeStyle = C(OUT); ctx.lineWidth = 4 + lw; ctx.stroke();
        ctx.strokeStyle = C('#e8c890'); ctx.lineWidth = 4; ctx.stroke();
        break;
      }
      case 'binoc': {
        ctx.translate(x - 2, y - 7);
        rrect(ctx, -16, -10, 22, 9, 3); fillOut(ctx, '#2a2c30', lw * 0.7);
        rrect(ctx, -13, -3, 22, 9, 3); fillOut(ctx, '#33363b', lw * 0.7);
        ctx.fillStyle = C('#8fb6d8'); ctx.fillRect(3, -9, 2.2, 7); ctx.fillRect(6, -2, 2.2, 7);
        break;
      }
      case 'coin': {
        ctx.beginPath(); ctx.arc(x + 2, y - 18, 10, 0, TAU); fillOut(ctx, '#e8b833', lw * 0.7);
        ctx.beginPath(); ctx.arc(x + 2, y - 18, 6, 0, TAU); ctx.strokeStyle = C('#a8801a'); ctx.lineWidth = 1.5; ctx.stroke();
        break;
      }
    }
    ctx.restore();
  }

  function drawExhale(ctx, x, y, k, big) {
    const s = big || 1;
    for (let i = 0; i < 4; i++) {
      const a = 0.55 * (1 - k) - i * 0.08;
      if (a <= 0) continue;
      ctx.beginPath();
      ctx.arc(x + 8 + (i * 9 + k * 40) * s, y - (i * 5 + k * 26) * s, (4 + i * 3 + k * 10) * s, 0, TAU);
      ctx.fillStyle = 'rgba(220,230,220,' + a.toFixed(3) + ')';
      ctx.fill();
    }
  }
  function drawLighter(ctx, x, y, flame, time, lw) {
    ctx.save(); ctx.translate(x + 2, y - 10);
    rrect(ctx, -5, -3, 10, 16, 2); fillOut(ctx, '#e23b3b', lw * 0.5);
    ctx.fillStyle = C('#c9ced6'); ctx.fillRect(-5, -6, 10, 4);
    if (flame) {
      const f = 1 + Math.sin(time * 40) * 0.15;
      ctx.beginPath(); ctx.ellipse(1, -14 * f, 3.2, 7 * f, 0, 0, TAU); ctx.fillStyle = 'rgba(255,170,40,0.9)'; ctx.fill();
      ctx.beginPath(); ctx.ellipse(1, -12 * f, 1.6, 3.5 * f, 0, 0, TAU); ctx.fillStyle = 'rgba(255,255,210,0.95)'; ctx.fill();
    }
    ctx.restore();
  }
  function drawBubbles(ctx, x, y, k, time) {
    ctx.save(); ctx.strokeStyle = 'rgba(200,240,255,0.9)'; ctx.lineWidth = 1.5;
    for (let i = 0; i < 5; i++) {
      const ph = (time * 3 + i * 0.37) % 1;
      ctx.globalAlpha = k * (1 - ph);
      ctx.beginPath(); ctx.arc(x + Math.sin(i * 2.1 + time * 6) * 6, y - ph * 26, 2 + (i % 3), 0, TAU); ctx.stroke();
    }
    ctx.restore();
  }
  function drawPill(ctx, x, y, tab, col, rot, lw) {
    ctx.save(); ctx.translate(x, y); ctx.rotate(rot);
    if (tab) { ctx.fillStyle = C('#fff5fb'); ctx.fillRect(-5, -5, 10, 10); ctx.fillStyle = C(col); ctx.fillRect(-3, -3, 6, 6); ctx.strokeStyle = C(OUT); ctx.lineWidth = lw * 0.35; ctx.strokeRect(-5, -5, 10, 10); }
    else { rrect(ctx, -7, -3.5, 14, 7, 3.5); fillOut(ctx, col, lw * 0.4); ctx.fillStyle = C('#ffffff'); ctx.fillRect(0, -3, 6, 6); }
    ctx.restore();
  }
  function drawBalloon(ctx, x, y, k, lw) {
    ctx.save(); ctx.translate(x, y);
    ctx.beginPath(); ctx.ellipse(10 * k, -4 * k, 16 * k + 3, 13 * k + 3, -0.3, 0, TAU); fillOut(ctx, '#c9d6e6', lw * 0.45);
    ctx.fillStyle = 'rgba(255,255,255,0.5)'; ctx.beginPath(); ctx.ellipse(4 * k, -10 * k, 4 * k + 1, 2.5 * k + 1, -0.4, 0, TAU); ctx.fill();
    ctx.restore();
  }

  function drawAura(ctx, col, cx, cy, time, k) {
    ctx.save();
    ctx.globalAlpha *= 0.28 * k;
    ctx.fillStyle = col; ctx.strokeStyle = col;
    ctx.beginPath();
    const n = 22;
    for (let i = 0; i <= n; i++) {
      const a = (i / n) * TAU;
      const r = i % 2 ? 0.9 : 1.12 + 0.14 * Math.sin(time * 18 + i * 1.7);
      const px = cx + Math.cos(a) * 72 * r, py = cy + Math.sin(a) * 128 * r;
      if (i) ctx.lineTo(px, py); else ctx.moveTo(px, py);
    }
    ctx.closePath(); ctx.fill();
    ctx.lineWidth = 5; ctx.lineJoin = 'round'; ctx.stroke();
    ctx.restore();
  }

  function drawStar(ctx, x, y, r, rot) {
    ctx.beginPath();
    for (let i = 0; i < 10; i++) {
      const rr = i % 2 ? r * 0.45 : r;
      const a = rot + (i * PI) / 5 - PI / 2;
      const px = x + Math.cos(a) * rr, py = y + Math.sin(a) * rr;
      if (i) ctx.lineTo(px, py); else ctx.moveTo(px, py);
    }
    ctx.closePath();
    ctx.fillStyle = '#ffe14d'; ctx.fill();
    ctx.strokeStyle = OUT; ctx.lineWidth = Math.max(1, r * 0.25); ctx.lineJoin = 'round'; ctx.stroke();
  }

  function drawStars(ctx, x, y, s, time, alpha) {
    ctx.save();
    ctx.globalAlpha *= alpha;
    for (let i = 0; i < 3; i++) {
      const a = time * 4 + (i * TAU) / 3;
      drawStar(ctx, x + Math.cos(a) * 28 * s, y + Math.sin(a) * 7 * s, 7 * s, a);
    }
    ctx.restore();
  }

  function drawZs(ctx, x, y, s, time, facing, alpha) {
    ctx.save();
    ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    const font = (window.G && window.G.FONT_DISPLAY) || 'Impact, sans-serif';
    const base = ctx.globalAlpha * alpha;
    for (let i = 0; i < 3; i++) {
      const ph = (time * 0.55 + i / 3) % 1;
      const px = x + facing * (14 + ph * 34 + Math.sin(ph * 9 + i) * 5) * s;
      const py = y - (24 + ph * 70) * s;
      const fs = Math.max(8, (13 + ph * 12) * s);
      ctx.globalAlpha = base * (ph < 0.15 ? ph / 0.15 : 1 - (ph - 0.15) / 0.85);
      ctx.font = Math.round(fs) + 'px ' + font;
      ctx.lineWidth = Math.max(2, 3 * s); ctx.strokeStyle = '#0d0f14'; ctx.lineJoin = 'round';
      const ch = i === 1 ? 'Z' : 'z';
      ctx.strokeText(ch, px, py);
      ctx.fillStyle = '#9dffb0'; ctx.fillText(ch, px, py);
    }
    ctx.restore();
  }

  /* =====================================================================
   * skeleton -> drawing
   * ===================================================================*/
  // draws the full figure in local space (feet at 0,0, facing +x). returns head centre in local space.
  function renderBody(ctx, def, L, P, time, lw) {
    ctx.translate(P.ox, P.oy);
    if (P.rot) ctx.rotate(P.rot);
    const T = T_LEN, b = L.build || 1;
    const cl = Math.cos(P.lean), sl = Math.sin(P.lean);
    const hx = P.hx, hy = P.hy;
    const tp = (lx, ly) => [hx + lx * cl - ly * sl, hy + lx * sl + ly * cl];
    const sw = 24 * b;
    const shF = tp(-sw + 10, -T + 6), shB = tp(sw - 8, -T + 5);
    const nk = tp(5, -T - 3);
    const ha = P.lean * 0.5 + P.tilt;
    const ch = Math.cos(ha), shh = Math.sin(ha);
    const head = [nk[0] + shh * 30 + ch * 1, nk[1] - ch * 30 + shh * 1];
    const toPose = (x, y) => [head[0] + x * ch - y * shh, head[1] + x * shh + y * ch];

    let tF = [shF[0] + P.aF[0], shF[1] + P.aF[1]];
    let tB = [shB[0] + P.aB[0], shB[1] + P.aB[1]];
    if (P.toMouth) { const m = toPose(13, 17 + P.mouthDrop); tF = [m[0] + 7, m[1] + 2]; }
    if (P.toNose) { const n = toPose(19, 9); tF = [n[0] + 6, n[1] + 4]; }
    if (P.toEyes) { const e = toPose(8, -2); tF = [e[0] + 16, e[1] + 6]; tB = [e[0] + 20, e[1] + 2]; }
    if (P.lighter) tB = P.lighterLow ? [tF[0] + 22, tF[1] + 34] : [tF[0] + 20, tF[1] + 8]; // lighter up to the tip / bowl
    if (P.wipe > 0) { const m = toPose(15, 18); const k = Math.sin(P.wipe * Math.PI); tB = [m[0] + 4 + 22 * (1 - k), m[1] + 4 + 30 * (1 - k)]; }
    const armF = ik(shF[0], shF[1], tF[0], tF[1], UARM, FARM, 1);
    const armB = ik(shB[0], shB[1], tB[0], tB[1], UARM, FARM, 1);
    const rF = tp(5, 3), rB = tp(-6, 3);
    const legF = ik(rF[0], rF[1], P.fF[0], P.fF[1], THIGH, SHIN, -1);
    const legB = ik(rB[0], rB[1], P.fB[0], P.fB[1], THIGH, SHIN, -1);

    if (P.aura > 0) drawAura(ctx, (def.super && def.super.color) || '#39ff6a', hx, hy - 20, time, P.aura);

    // hair / headdress behind the body
    ctx.save(); ctx.translate(head[0], head[1]); ctx.rotate(ha); hairBack(ctx, L, lw); ctx.restore();

    // back arm (lead arm in stance), legs
    drawArm(ctx, L, armB, lw, P.hB, true,
      P.propB ? (x, y, dx, dy) => drawProp(ctx, P.propB, x, y, dx, dy, lw) : null);
    drawLeg(ctx, L, legB, lw, true);
    if (!P.legOver) drawLeg(ctx, L, legF, lw, false);

    // neck, torso
    const nTop = toPose(2, 20);
    limb(ctx, [nk[0], nk[1] + 6, nTop[0], nTop[1]], 15 * Math.sqrt(b), L.skin, lw);
    ctx.save(); ctx.translate(hx, hy); ctx.rotate(P.lean); drawTorso(ctx, L, lw); ctx.restore();
    if (P.legOver) drawLeg(ctx, L, legF, lw, false);

    // head
    ctx.save(); ctx.translate(head[0], head[1]); ctx.rotate(ha); drawHead(ctx, L, P.ex || {}, time, lw); ctx.restore();

    // front arm (+ held item / prop)
    let hook = null;
    if (P.item) hook = (x, y) => {
      if (P.itemRot) { ctx.save(); ctx.translate(x, y); ctx.rotate(P.itemRot); ctx.translate(-x, -y); drawHeldItem(ctx, P.item, x, y, P.itemHold); ctx.restore(); }
      else drawHeldItem(ctx, P.item, x, y, P.itemHold);
      if (P.bubbles > 0) drawBubbles(ctx, x + 8, y + 22, P.bubbles, time);
    };
    else if (P.propF) hook = (x, y, dx, dy) => drawProp(ctx, P.propF, x, y, dx, dy, lw);
    drawArm(ctx, L, armF, lw, P.hF, false, hook);

    if (P.lighter) drawLighter(ctx, armB[4], armB[5], P.flame, time, lw);
    if (P.pill) {
      const hand = [armF[4] + 4, armF[5] - 10], mo = toPose(12, 18);
      if (P.pillK >= 0) {
        const k = P.pillK, x = hand[0] + (mo[0] - hand[0]) * k, y = hand[1] + (mo[1] - hand[1]) * k - Math.sin(k * Math.PI) * 60;
        drawPill(ctx, x, y, P.pill < 0, P.pillCol, k * 9, lw);
      }
    }
    if (P.balloon > 0) {
      const at = P.balloonHand ? [armF[4] + 6, armF[5] - 14] : toPose(32, 20);
      drawBalloon(ctx, at[0], at[1], P.balloon, lw);
    }
    if (P.smoke >= 0) { const m = toPose(14, 18); drawExhale(ctx, m[0], m[1], P.smoke, P.smokeBig); }
    if (P.glow > 0.2) {
      const sp = def.specials && def.specials[0];
      ctx.save();
      ctx.globalAlpha *= 0.55 * P.glow;
      ctx.fillStyle = (sp && sp.color) || '#39ff6a';
      ctx.beginPath(); ctx.arc(armF[4] + 12, armF[5], 10 + 8 * P.glow + Math.sin(time * 30) * 2, 0, TAU); ctx.fill();
      ctx.restore();
    }

    const cr = Math.cos(P.rot), sr = Math.sin(P.rot);
    return [P.ox + head[0] * cr - head[1] * sr, P.oy + head[0] * sr + head[1] * cr];
  }

  const lookCache = typeof WeakMap !== 'undefined' ? new WeakMap() : null;
  function getLook(def) {
    if (def.look && def.look._ok) return def.look;
    let L = lookCache && lookCache.get(def);
    if (!L) { L = look(def.look || {}); if (lookCache) lookCache.set(def, L); }
    return L;
  }
  function nowSec() {
    if (window.G && typeof window.G.t === 'number') return window.G.t;
    return (typeof performance !== 'undefined' ? performance.now() : Date.now()) / 1000;
  }
  let errOnce = false;

  /**
   * drawFighter(ctx, def, pose, x, y, scale, facing, opts)
   * (x, y) = bottom-centre between the feet. pose = {name, t, time}. opts = {flash, alpha, green, item, shadow}
   */
  function drawFighter(ctx, def, pose, x, y, scale, facing, opts) {
    if (!ctx || !def) return;
    pose = pose || {}; opts = opts || {};
    let name = pose.name || 'idle';
    if (ALIAS[name]) name = ALIAS[name];
    if (!POSES[name]) name = 'idle';
    const t = clamp01(+pose.t || 0);
    let time = +pose.time;
    if (!isFinite(time)) time = nowSec();
    const L = getLook(def);
    const sc = (+scale || 1) * (L.h || 1);
    const f = facing < 0 ? -1 : 1;
    const alpha = opts.alpha == null ? 1 : clamp01(+opts.alpha);
    if (alpha <= 0) return;

    const pG = TG, pF = TF, pL = LO;
    let green = +opts.green || 0;
    if (name === 'greenout') green = Math.max(green, 0.5);
    TG = Math.round(clamp01(green) * 10) / 10;
    TF = Math.round(clamp01(+opts.flash || 0) * 10) / 10;
    LO = sc < 0.45;

    let hp = null, P = null;
    ctx.save();
    try {
      P = buildPose(name, t, time, L, def, opts);
      if (alpha < 1) ctx.globalAlpha *= alpha;
      ctx.translate(x, y);
      ctx.scale(sc * f, sc);
      if (opts.shadow) {
        const lying = !!P.rot;
        ctx.beginPath();
        ctx.ellipse(lying ? P.ox - 96 : 2, 1, lying ? 118 : 46, 9, 0, 0, TAU);
        ctx.fillStyle = 'rgba(0,0,0,0.35)'; ctx.fill();
      }
      hp = renderBody(ctx, def, L, P, time, Math.max(3, 1.15 / sc));
    } catch (e) {
      if (!errOnce) { errOnce = true; console.error('[drawFighter]', e); }
    } finally {
      ctx.restore();
      TG = pG; TF = pF; LO = pL;
    }
    if (hp && P) {
      const wx = x + f * sc * hp[0], wy = y + sc * hp[1];
      if (P.stars) drawStars(ctx, wx, wy - 40 * sc, sc, time, alpha);
      if (P.zs) drawZs(ctx, wx, wy, sc, time, f, alpha);
    }
  }

  /**
   * drawPortrait(ctx, def, x, y, size, facing)
   * Head-and-shoulders bust inside the size x size box whose TOP-LEFT corner is (x, y). Clipped to the box.
   */
  function drawPortrait(ctx, def, x, y, size, facing) {
    if (!ctx || !def || !(size > 0)) return;
    const L = getLook(def);
    const f = facing < 0 ? -1 : 1;
    const time = nowSec();
    const pG = TG, pF = TF, pL = LO;
    TG = 0; TF = 0;
    const s = size / 128;
    LO = s < 0.45;
    ctx.save();
    try {
      ctx.beginPath(); ctx.rect(x, y, size, size); ctx.clip();
      const P = buildPose('portrait', 0, time, L, def, {});
      ctx.translate(x + size / 2, y + size / 2);
      ctx.scale(s * f, s);
      ctx.translate(-6, 176);
      renderBody(ctx, def, L, P, time, Math.max(3, 1.15 / s));
    } catch (e) {
      if (!errOnce) { errOnce = true; console.error('[drawPortrait]', e); }
    } finally {
      ctx.restore();
      TG = pG; TF = pF; LO = pL;
    }
  }

  window.drawFighter = drawFighter;
  window.drawPortrait = drawPortrait;
})();
