// HIGH OFFICE — UI: menus, ladder, versus, results, fight HUD, touch controls, synthesized SFX + music.
// Exposes window.UI, window.SFX, window.Music. Never touches G/Input/Game at load time.
(function () {
  'use strict';
  const W = 1280, H = 720, TAU = Math.PI * 2;
  let FONT_D = '"Bungee", Impact, sans-serif';
  let FONT_B = '"Rubik", Arial, sans-serif';
  const FD = (px) => px + 'px ' + FONT_D;
  const FB = (px, wt) => (wt || 400) + ' ' + px + 'px ' + FONT_B;
  const FBI = (px) => 'italic 400 ' + px + 'px ' + FONT_B;
  const COL = {
    night: '#0d0f14', c1: '#2a2d33', c2: '#3b3f47', c3: '#555a63', yellow: '#f5c400', green: '#39ff6a',
    magenta: '#ff2bd6', orange: '#ffb347', blue: '#1f6feb', red: '#ff3b5c', gold: '#ffd34d'
  };

  // ---------- small utils ----------
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const lerp = (a, b, t) => a + (b - a) * t;
  const easeOutCubic = (t) => 1 - Math.pow(1 - t, 3);
  const easeInOut = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
  const easeOutBack = (t) => { const c1 = 1.70158, c3 = c1 + 1; return 1 + c3 * Math.pow(t - 1, 3) + c1 * Math.pow(t - 1, 2); };
  const errs = {};
  function logOnce(tag, e) { if (!errs[tag]) { errs[tag] = 1; try { console.warn('[UI:' + tag + ']', e); } catch (_) { /* */ } } }
  function mk(w, h) { const c = document.createElement('canvas'); c.width = Math.max(1, w | 0); c.height = Math.max(1, h | 0); return c; }
  const mctx = mk(4, 4).getContext('2d');

  function hexRgb(h) {
    let s = String(h || '').replace('#', '');
    if (s.length === 3) s = s.split('').map((c) => c + c).join('');
    const n = parseInt(s.slice(0, 6), 16);
    if (isNaN(n)) return [128, 128, 128];
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  function mix(a, b, t) {
    const A = hexRgb(a), B = hexRgb(b);
    return 'rgb(' + Math.round(lerp(A[0], B[0], t)) + ',' + Math.round(lerp(A[1], B[1], t)) + ',' + Math.round(lerp(A[2], B[2], t)) + ')';
  }
  function rgba(hex, a) { const c = hexRgb(hex); return 'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + a + ')'; }

  // ---------- module access (all guarded) ----------
  let GS = null; // last G seen
  const now = () => (GS ? GS.t : 0);
  const R = () => (typeof window.ROSTER !== 'undefined' && window.ROSTER) || null;
  const ladderList = () => { const r = R(); return (r && Array.isArray(r.ladder)) ? r.ladder : []; };
  const playerDef = () => { const r = R(); return (r && r.player) || null; };
  const hasStash = () => (typeof window.Stash !== 'undefined' && window.Stash) || null;
  function callGame(fn) {
    const g = window.Game;
    if (g && typeof g[fn] === 'function') { try { g[fn](); } catch (e) { logOnce('Game.' + fn, e); } }
  }
  const inp = () => window.Input || null;
  function pressed(a) { const I = inp(); return !!(I && I.pressed && I.pressed(a)); }
  function flagCols(def) { return (def && Array.isArray(def.flag) && def.flag.length) ? def.flag : ['#3b3f47', '#555a63']; }
  function shortName(def) { return def ? String(def.short || def.name || '???').toUpperCase() : '???'; }

  // ---------- drawing primitives ----------
  function rr(c, x, y, w, h, r) {
    r = Math.min(r, w / 2, h / 2);
    c.beginPath(); c.moveTo(x + r, y);
    c.arcTo(x + w, y, x + w, y + h, r); c.arcTo(x + w, y + h, x, y + h, r);
    c.arcTo(x, y + h, x, y, r); c.arcTo(x, y, x + w, y, r); c.closePath();
  }
  function slant(c, x, y, w, h, sk) {
    c.beginPath(); c.moveTo(x + sk, y); c.lineTo(x + w, y); c.lineTo(x + w - sk, y + h); c.lineTo(x, y + h); c.closePath();
  }
  function panel(c, x, y, w, h, o) {
    o = o || {};
    const sk = o.skew == null ? 14 : o.skew;
    const g = c.createLinearGradient(0, y, 0, y + h);
    g.addColorStop(0, o.top || 'rgba(38,42,50,0.93)'); g.addColorStop(1, o.bottom || 'rgba(14,16,22,0.93)');
    slant(c, x, y, w, h, sk); c.fillStyle = g; c.fill();
    if (o.accent) {
      c.save(); slant(c, x, y, w, h, sk); c.clip();
      const cols = Array.isArray(o.accent) ? o.accent : [o.accent];
      const seg = w / cols.length;
      cols.forEach((col, i) => { c.fillStyle = col; c.fillRect(x + i * seg, y, seg + 1, 5); });
      c.restore();
    }
    c.lineWidth = o.lw || 2; c.strokeStyle = o.stroke || 'rgba(255,255,255,0.14)';
    slant(c, x, y, w, h, sk); c.stroke();
  }
  function txt(c, s, x, y, font, fill, align, stroke, lw) {
    c.font = font; c.textAlign = align || 'left'; c.textBaseline = 'middle';
    if (stroke) { c.lineJoin = 'round'; c.lineWidth = lw || 4; c.strokeStyle = stroke; c.strokeText(s, x, y); }
    c.fillStyle = fill; c.fillText(s, x, y);
  }
  function fitSize(c, s, maxW, size, min, fontFn) {
    let z = size; c.font = fontFn(z);
    while (z > min && c.measureText(s).width > maxW) { z -= 1; c.font = fontFn(z); }
    return z;
  }
  function wrap(c, s, maxW) {
    const words = String(s || '').split(/\s+/).filter(Boolean);
    const lines = []; let cur = '';
    for (const w of words) {
      const t = cur ? cur + ' ' + w : w;
      if (cur && c.measureText(t).width > maxW) { lines.push(cur); cur = w; } else cur = t;
    }
    if (cur) lines.push(cur);
    return lines;
  }
  function drawFlag(c, flag, x, y, w, h, vertical) {
    const cols = Array.isArray(flag) && flag.length ? flag : ['#555a63'];
    const n = cols.length;
    for (let i = 0; i < n; i++) {
      c.fillStyle = cols[i];
      if (vertical) c.fillRect(x + (i * w) / n, y, w / n + 0.5, h);
      else c.fillRect(x, y + (i * h) / n, w, h / n + 0.5);
    }
    c.strokeStyle = 'rgba(0,0,0,0.5)'; c.lineWidth = 1; c.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);
  }
  function shadowEllipse(c, x, y, rx, ry, a) {
    c.save(); c.fillStyle = 'rgba(0,0,0,' + (a == null ? 0.45 : a) + ')';
    c.beginPath(); c.ellipse(x, y, rx, ry, 0, 0, TAU); c.fill(); c.restore();
  }
  function rays(c, x, y, r, n, rot, col, a) {
    c.save(); c.translate(x, y); c.rotate(rot); c.globalAlpha *= a;
    const g = c.createRadialGradient(0, 0, 10, 0, 0, r);
    g.addColorStop(0, rgba(col, 0.9)); g.addColorStop(1, rgba(col, 0));
    c.fillStyle = g;
    for (let i = 0; i < n; i++) {
      const a0 = (i * TAU) / n, a1 = a0 + (TAU / n) * 0.5;
      c.beginPath(); c.moveTo(0, 0);
      c.lineTo(Math.cos(a0) * r, Math.sin(a0) * r); c.lineTo(Math.cos(a1) * r, Math.sin(a1) * r);
      c.closePath(); c.fill();
    }
    c.restore();
  }
  function crown(c, x, y, s) {
    c.save(); c.translate(x, y); c.scale(s, s);
    c.shadowColor = COL.gold; c.shadowBlur = 16;
    c.beginPath(); c.moveTo(-30, 14); c.lineTo(-34, -14); c.lineTo(-16, 0); c.lineTo(0, -22); c.lineTo(16, 0);
    c.lineTo(34, -14); c.lineTo(30, 14); c.closePath();
    const g = c.createLinearGradient(0, -22, 0, 14); g.addColorStop(0, '#fff1a8'); g.addColorStop(1, '#d99a00');
    c.fillStyle = g; c.fill(); c.shadowBlur = 0;
    c.strokeStyle = '#7a5200'; c.lineWidth = 2; c.stroke();
    c.fillStyle = COL.green; c.beginPath(); c.arc(0, 4, 4, 0, TAU); c.fill();
    c.fillStyle = COL.magenta; c.beginPath(); c.arc(-18, 6, 3, 0, TAU); c.arc(18, 6, 3, 0, TAU); c.fill();
    c.restore();
  }

  // ---------- cached glow text ----------
  const glowCache = new Map();
  function glowSprite(text, size, color, glowCol, blur, outline) {
    const key = text + '|' + size + '|' + color + '|' + glowCol + '|' + blur + '|' + (outline ? 1 : 0);
    let s = glowCache.get(key);
    if (s) return s;
    if (glowCache.size > 260) glowCache.clear();
    const font = FD(size);
    mctx.font = font;
    const tw = Math.ceil(mctx.measureText(text).width);
    const pad = Math.ceil(blur * 1.5 + size * 0.12 + 6);
    const c = mk(tw + pad * 2, Math.ceil(size * 1.3) + pad * 2);
    const x = c.getContext('2d');
    x.font = font; x.textAlign = 'center'; x.textBaseline = 'middle'; x.lineJoin = 'round';
    const cx = c.width / 2, cy = c.height / 2 + size * 0.03;
    if (outline) { x.lineWidth = Math.max(3, size * 0.13); x.strokeStyle = 'rgba(0,0,0,0.75)'; x.strokeText(text, cx, cy); }
    if (blur > 0) {
      x.shadowColor = glowCol; x.shadowBlur = blur; x.fillStyle = glowCol; x.fillText(text, cx, cy);
      x.shadowBlur = blur * 0.4; x.fillText(text, cx, cy); x.shadowBlur = 0;
    }
    x.fillStyle = color; x.fillText(text, cx, cy);
    const hl = x.createLinearGradient(0, cy - size * 0.5, 0, cy);
    hl.addColorStop(0, 'rgba(255,255,255,0.45)'); hl.addColorStop(1, 'rgba(255,255,255,0)');
    x.globalCompositeOperation = 'source-atop'; x.fillStyle = hl; x.fillRect(0, 0, c.width, cy);
    x.globalCompositeOperation = 'source-over';
    s = { c, w: c.width, h: c.height, pad };
    glowCache.set(key, s);
    return s;
  }
  function glow(c, text, x, y, size, color, glowCol, o) {
    o = o || {};
    const s = glowSprite(String(text), Math.round(size), color, glowCol || color, o.blur == null ? Math.round(size * 0.3) : o.blur, o.outline !== false);
    const sc = o.scale || 1;
    let dx = x - (s.w * sc) / 2;
    if (o.align === 'left') dx = x - s.pad * sc;
    else if (o.align === 'right') dx = x - (s.w - s.pad) * sc;
    const a = o.alpha == null ? 1 : o.alpha;
    if (a <= 0) return;
    c.save(); c.globalAlpha *= a;
    c.drawImage(s.c, dx, y - (s.h * sc) / 2, s.w * sc, s.h * sc);
    c.restore();
  }
  // neon sign sprites (title logo)
  const neonCache = {};
  function neonSprite(text, size, col) {
    const key = text + '|' + size + '|' + col;
    if (neonCache[key]) return neonCache[key];
    mctx.font = FD(size);
    const tw = Math.ceil(mctx.measureText(text).width), pad = Math.ceil(size * 0.5);
    const c = mk(tw + pad * 2, Math.ceil(size * 1.3) + pad * 2);
    const x = c.getContext('2d');
    x.font = FD(size); x.textAlign = 'center'; x.textBaseline = 'middle'; x.lineJoin = 'round';
    const cx = c.width / 2, cy = c.height / 2;
    x.fillStyle = rgba(col, 0.2); x.fillText(text, cx, cy);
    x.shadowColor = col; x.shadowBlur = size * 0.35; x.strokeStyle = col; x.lineWidth = Math.max(3, size * 0.055);
    x.strokeText(text, cx, cy); x.shadowBlur = size * 0.15; x.strokeText(text, cx, cy);
    x.shadowBlur = 0; x.strokeStyle = 'rgba(255,255,255,0.85)'; x.lineWidth = Math.max(1, size * 0.018); x.strokeText(text, cx, cy);
    neonCache[key] = { c, w: c.width, h: c.height };
    return neonCache[key];
  }
  let frameImg = null;
  function neonFrame() {
    if (frameImg) return frameImg;
    const c = mk(660, 330), x = c.getContext('2d');
    x.lineJoin = 'round';
    x.shadowColor = COL.orange; x.shadowBlur = 22; x.strokeStyle = COL.orange; x.lineWidth = 5;
    rr(x, 30, 30, 600, 270, 28); x.stroke(); x.shadowBlur = 10; x.stroke();
    x.shadowBlur = 0; x.strokeStyle = 'rgba(255,240,220,0.9)'; x.lineWidth = 1.6; x.stroke();
    x.fillStyle = '#8a8f98';
    [[52, 52], [608, 52], [52, 278], [608, 278]].forEach((p) => { x.beginPath(); x.arc(p[0], p[1], 4, 0, TAU); x.fill(); });
    frameImg = c;
    return c;
  }
  function clearTextCaches() { glowCache.clear(); for (const k in neonCache) delete neonCache[k]; }
  try {
    if (document.fonts && document.fonts.addEventListener) document.fonts.addEventListener('loadingdone', clearTextCaches);
  } catch (e) { /* */ }

  // ---------- portraits & fighters ----------
  const portraitCache = {};
  let portraitMode = null; // 'tl' = (x,y) is the box's top-left, 'c' = box centre
  function detectPortraitMode(def) {
    try {
      const S = 64, c = mk(S * 3, S * 3), x = c.getContext('2d');
      window.drawPortrait(x, def, S, S, S, 1);
      const d = x.getImageData(0, 0, S * 3, S * 3).data;
      let sx = 0, sy = 0, n = 0;
      for (let yy = 0; yy < S * 3; yy += 2) {
        for (let xx = 0; xx < S * 3; xx += 2) {
          if (d[(yy * S * 3 + xx) * 4 + 3] > 20) { sx += xx; sy += yy; n++; }
        }
      }
      if (!n) return 'tl';
      const mx = sx / n, my = sy / n;
      const dTL = Math.abs(mx - 1.5 * S) + Math.abs(my - 1.5 * S);
      const dC = Math.abs(mx - S) + Math.abs(my - S);
      return dTL <= dC ? 'tl' : 'c';
    } catch (e) { logOnce('detectPortrait', e); return 'tl'; }
  }
  function fallbackPortrait(x, def, size) {
    const cols = flagCols(def);
    const g = x.createLinearGradient(0, 0, 0, size);
    g.addColorStop(0, rgba(cols[0], 0.8)); g.addColorStop(1, '#0d0f14');
    x.fillStyle = g; x.fillRect(0, 0, size, size);
    x.fillStyle = '#20242c'; x.beginPath(); x.ellipse(size / 2, size * 1.02, size * 0.42, size * 0.3, 0, 0, TAU); x.fill();
    x.fillStyle = '#c99a74'; x.beginPath(); x.arc(size / 2, size * 0.45, size * 0.22, 0, TAU); x.fill();
    x.fillStyle = '#fff'; x.font = FD(Math.round(size * 0.2)); x.textAlign = 'center'; x.textBaseline = 'middle';
    x.fillText(shortName(def).slice(0, 3), size / 2, size * 0.86);
  }
  function portraitImg(def, size, facing, locked) {
    size = Math.max(8, Math.round(size));
    const key = (def.id || def.name) + '|' + size + '|' + facing + '|' + (locked ? 1 : 0);
    let c = portraitCache[key];
    if (c) return c;
    c = mk(size, size);
    const x = c.getContext('2d');
    if (typeof window.drawPortrait === 'function') {
      if (!portraitMode) portraitMode = detectPortraitMode(def);
      x.save();
      try {
        x.beginPath(); x.rect(0, 0, size, size); x.clip();
        if (portraitMode === 'c') window.drawPortrait(x, def, size / 2, size / 2, size, facing);
        else window.drawPortrait(x, def, 0, 0, size, facing);
      } catch (e) { logOnce('drawPortrait', e); x.restore(); x.save(); x.clearRect(0, 0, size, size); fallbackPortrait(x, def, size); }
      x.restore();
    } else fallbackPortrait(x, def, size);
    if (locked) {
      x.globalCompositeOperation = 'source-atop'; x.fillStyle = '#07080c'; x.fillRect(0, 0, size, size);
      x.globalCompositeOperation = 'source-over';
    }
    portraitCache[key] = c;
    return c;
  }
  function portraitAt(c, def, x, y, size, facing, locked) {
    if (!def) return;
    try { c.drawImage(portraitImg(def, size, facing || 1, !!locked), x, y, size, size); } catch (e) { logOnce('portraitAt', e); }
  }
  function portraitBox(c, def, x, y, size, facing, locked, o) {
    o = o || {};
    c.save();
    c.fillStyle = '#0b0c10'; c.fillRect(x - 2, y - 2, size + 4, size + 4);
    c.beginPath(); c.rect(x, y, size, size); c.clip();
    if (def) {
      c.globalAlpha = locked ? 0.18 : 0.4; drawFlag(c, flagCols(def), x, y, size, size); c.globalAlpha = 1;
      const g = c.createLinearGradient(0, y, 0, y + size);
      g.addColorStop(0, 'rgba(10,11,15,0.1)'); g.addColorStop(1, 'rgba(10,11,15,0.75)');
      c.fillStyle = g; c.fillRect(x, y, size, size);
      portraitAt(c, def, x, y, size, facing, locked);
    }
    if (locked || !def) {
      txt(c, '?', x + size / 2, y + size / 2 + 2, FD(Math.round(size * 0.55)), 'rgba(255,43,214,0.85)', 'center', 'rgba(0,0,0,0.8)', 4);
    }
    c.restore();
    c.lineWidth = o.lw || 2; c.strokeStyle = o.stroke || 'rgba(255,255,255,0.22)';
    c.strokeRect(x - 1, y - 1, size + 2, size + 2);
  }
  function fallbackFighter(c, def, x, y, s, facing, pose, opts) {
    const col = flagCols(def)[0];
    c.globalAlpha *= (opts && opts.alpha != null ? opts.alpha : 1);
    c.translate(x, y); c.scale(s * (facing || 1), s);
    c.fillStyle = 'rgba(0,0,0,0.35)'; c.beginPath(); c.ellipse(0, 0, 50, 10, 0, 0, TAU); c.fill();
    if (pose === 'ko' || pose === 'greenout' || pose === 'sit') { c.rotate(-Math.PI / 2); c.translate(-20, 0); }
    c.fillStyle = '#20242c'; c.fillRect(-28, -100, 22, 100); c.fillRect(6, -100, 22, 100);
    c.fillStyle = col; rr(c, -40, -192, 80, 100, 14); c.fill();
    c.fillStyle = '#c99a74'; c.beginPath(); c.arc(0, -212, 26, 0, TAU); c.fill();
  }
  function fighter(c, def, pose, x, y, scale, facing, opts, t) {
    if (!def) return;
    c.save();
    try {
      if (typeof window.drawFighter === 'function') {
        window.drawFighter(c, def, { name: pose, t: t == null ? 0.5 : t, time: now() }, x, y, scale, facing, opts || {});
      } else fallbackFighter(c, def, x, y, scale, facing, pose, opts);
    } catch (e) {
      logOnce('drawFighter', e);
      c.restore(); c.save();
      try { fallbackFighter(c, def, x, y, scale, facing, pose, opts); } catch (e2) { /* */ }
    }
    c.restore();
  }

  // ---------- stash items ----------
  const ITEM_IDS = ['joint', 'bong', 'bubbler', 'pipe', 'cart', 'vape', 'fatty', 'acid', 'shrooms', 'peyote', 'dmt', 'adderall',
    'coke', 'ketamine', 'molly', 'whippets', 'xanax', 'brownie', 'lean', 'salvia', 'ayahuasca', 'poppers', 'bathsalts', 'booze',
    'absinthe', 'dabs', 'cigar', '2cb', 'toad', 'dxm', 'kratom', 'kava', 'nutmeg', 'spice'];
  const ITEM_FALLBACK = {
    joint: { name: 'Joint', desc: 'Regenerate 20% HP over 6 seconds.', color: '#e8dcc0' },
    bong: { name: 'Bong', desc: '+40 meter and take 40% less damage for 5s, but you move slower.', color: '#39ff6a' },
    bubbler: { name: 'Bubbler', desc: 'Heal 12% instantly and shake off dizziness.', color: '#5ad1ff' },
    pipe: { name: 'Pipe', desc: '+35% damage for 6 seconds.', color: '#c07a3a' },
    cart: { name: 'Cart', desc: '+60 Contact High meter instantly.', color: '#ffb347' },
    vape: { name: 'Vape', desc: 'Move 35% faster for 6 seconds and blow a big cloud.', color: '#ff2bd6' }
  };
  function itemInfo(id) {
    const S = hasStash();
    const it = S && S.ITEMS && S.ITEMS[id];
    const fb = ITEM_FALLBACK[id] || { name: String(id || '?'), desc: '', color: '#aaaaaa' };
    return { name: (it && it.name) || fb.name, desc: (it && it.desc) || fb.desc, color: (it && it.color) || fb.color };
  }
  function itemIcon(c, id, x, y, size) {
    const S = hasStash();
    if (S && typeof S.drawItem === 'function') {
      let ok = false;
      c.save();
      try { S.drawItem(c, id, x, y, size); ok = true; } catch (e) { logOnce('Stash.drawItem', e); }
      c.restore();
      if (ok) return;
    }
    const inf = itemInfo(id);
    c.save();
    c.fillStyle = rgba(inf.color, 0.35); c.beginPath(); c.arc(x, y, size * 0.42, 0, TAU); c.fill();
    c.strokeStyle = inf.color; c.lineWidth = 2; c.stroke();
    txt(c, String(inf.name).charAt(0).toUpperCase(), x, y + 1, FD(Math.round(size * 0.42)), '#fff', 'center');
    c.restore();
  }

  // ---------- smoke wisps & confetti ----------
  let puffImg = null;
  function puffSprite() {
    if (puffImg) return puffImg;
    const c = mk(128, 128), x = c.getContext('2d');
    const blobs = [[64, 64, 56, 0.55], [44, 70, 34, 0.35], [84, 58, 36, 0.35], [60, 44, 30, 0.3], [72, 84, 30, 0.3]];
    for (const b of blobs) {
      const g = x.createRadialGradient(b[0], b[1], 0, b[0], b[1], b[2]);
      g.addColorStop(0, 'rgba(220,230,220,' + b[3] + ')'); g.addColorStop(1, 'rgba(220,230,220,0)');
      x.fillStyle = g; x.fillRect(0, 0, 128, 128);
    }
    puffImg = c;
    return c;
  }
  const wisps = [];
  let wispAcc = 0;
  function addWisp(x, y, o) {
    if (wisps.length > 70) wisps.shift();
    wisps.push({ x, y, vx: o.vx || 0, vy: o.vy || -30, r: o.r || 40, gr: o.gr || 14, a: o.a || 0.4, t: 0, life: o.life || 7, ph: Math.random() * TAU });
  }
  function updateWisps(dt, G) {
    const st = G.state;
    const rate = st === 'title' ? 0.2 : st === 'champion' ? 0.12 : 0.4;
    wispAcc = Math.min(2, wispAcc + dt);
    while (wispAcc > rate) {
      wispAcc -= rate;
      addWisp(Math.random() * W, H + 40, {
        vx: (Math.random() - 0.5) * 20, vy: -(18 + Math.random() * 30), r: 50 + Math.random() * 60,
        gr: 10 + Math.random() * 12, a: 0.14 + Math.random() * 0.16, life: 8 + Math.random() * 6
      });
    }
    if (st === 'title' && Math.random() < dt * 2.4) {
      addWisp(392 + Math.random() * 24, 300 + Math.random() * 24, { vx: 18 + Math.random() * 26, vy: -26 - Math.random() * 22, r: 14, gr: 26, a: 0.42, life: 4 });
    }
    for (let i = wisps.length - 1; i >= 0; i--) {
      const w = wisps[i];
      w.t += dt;
      if (w.t >= w.life) { wisps.splice(i, 1); continue; }
      w.x += (w.vx + Math.sin(w.t * 0.8 + w.ph) * 12) * dt;
      w.y += w.vy * dt; w.r += w.gr * dt;
    }
  }
  function drawWisps(c) {
    const img = puffSprite();
    c.save();
    for (const w of wisps) {
      c.globalAlpha = Math.max(0, w.a * Math.sin(Math.PI * (w.t / w.life)));
      c.drawImage(img, w.x - w.r, w.y - w.r, w.r * 2, w.r * 2);
    }
    c.restore();
  }
  const confetti = [];
  const CONF_COLS = [COL.green, COL.magenta, COL.yellow, COL.orange, '#ffffff', COL.blue];
  function spawnConfetti(n, top) {
    for (let k = 0; k < n; k++) {
      confetti.push({
        x: Math.random() * W, y: top ? -20 - Math.random() * 60 : -20 - Math.random() * H * 0.8,
        vx: (Math.random() - 0.5) * 60, vy: 70 + Math.random() * 120, r: Math.random() * TAU, vr: (Math.random() - 0.5) * 8,
        w: 6 + Math.random() * 8, h: 3 + Math.random() * 5, c: CONF_COLS[(Math.random() * CONF_COLS.length) | 0], ph: Math.random() * TAU
      });
    }
  }
  function updateConfetti(dt, keep) {
    for (let i = confetti.length - 1; i >= 0; i--) {
      const p = confetti[i];
      p.y += p.vy * dt; p.x += (p.vx + Math.sin(now() * 2 + p.ph) * 30) * dt; p.r += p.vr * dt;
      if (p.y > H + 20) {
        if (keep) { p.y = -20; p.x = Math.random() * W; } else confetti.splice(i, 1);
      }
    }
  }
  function drawConfetti(c) {
    c.save();
    for (const p of confetti) {
      c.save(); c.translate(p.x, p.y); c.rotate(p.r);
      c.fillStyle = p.c; c.fillRect(-p.w / 2, -p.h / 2, p.w, p.h * Math.abs(Math.cos(p.r * 1.3)) + 1);
      c.restore();
    }
    c.restore();
  }

  // ---------- hit regions (mouse / touch on menus) ----------
  const hits = [];
  let pendingHit = null, swallowConfirm = false, canvas = null;
  const TAP_CONFIRM = { howto: 1, ladder: 1, versus: 1, victory: 1, champion: 1 };
  function addHit(x, y, w, h, o) { hits.push({ x, y, w, h, select: o.select || null, act: o.act || null, hover: !!o.hover }); }
  function hitAt(px, py) {
    for (let i = hits.length - 1; i >= 0; i--) {
      const r = hits[i];
      if (px >= r.x && px <= r.x + r.w && py >= r.y && py <= r.y + r.h) return r;
    }
    return null;
  }
  function setupPointer() {
    canvas = document.getElementById('game');
    if (!canvas) return;
    const map = (e) => {
      const r = canvas.getBoundingClientRect();
      return { x: ((e.clientX - r.left) * W) / (r.width || W), y: ((e.clientY - r.top) * H) / (r.height || H) };
    };
    // Registered after core's listener: core queues 'confirm' for this tap; we pre-select the item under the
    // pointer and swallow that confirm in UI.update, then run the item's action ourselves (deterministic).
    canvas.addEventListener('pointerdown', (e) => {
      const G = GS;
      if (!G) return;
      const p = map(e);
      const h = hitAt(p.x, p.y);
      if (G.state === 'fight') {
        if (G.paused && h) { if (h.select) h.select(); pendingHit = h; }
        return;
      }
      swallowConfirm = true;
      if (h) { if (h.select) h.select(); pendingHit = h; }
      else if (TAP_CONFIRM[G.state]) swallowConfirm = false;
    });
    canvas.addEventListener('pointermove', (e) => {
      if (e.pointerType !== 'mouse' || !GS) return;
      const p = map(e);
      const h = hitAt(p.x, p.y);
      canvas.style.cursor = h ? 'pointer' : 'default';
      if (h && h.hover && h.select) h.select();
    });
  }

  // ---------- UI state ----------
  let prevState = null;
  let titleSel = 0, defeatSel = 0, pauseSel = 0, rosterSel = 0, pauseT = 0;
  let flowDone = false, versusDone = false;
  let climbFrom = 0, climbPos = 0, climbT = 0, ladScroll = 3, climbLanded = true, ladFromVictory = false;
  let muteToastT = 0;
  let greened = {};
  try { const a = JSON.parse(localStorage.getItem('highoffice.greened') || '[]'); if (Array.isArray(a)) a.forEach((i) => { greened[i] = 1; }); } catch (e) { greened = {}; }
  function saveGreened() { try { localStorage.setItem('highoffice.greened', JSON.stringify(Object.keys(greened).map(Number))); } catch (e) { /* */ } }

  function mkSide() { return { init: false, shown: 1, trail: 1, hold: 0, flash: 0, combo: 0, comboShow: 0, comboPop: 0 }; }
  const hud = { p: mkSide(), e: mkSide() };

  // announcements
  const ann = { cur: null, queue: [] };
  function announce(text, sub, dur) {
    ann.queue.push({ text: String(text == null ? '' : text), sub: String(sub == null ? '' : sub), dur: Math.max(0.5, dur || 1.4), t: 0 });
    if (ann.queue.length > 4) ann.queue.shift();
  }
  function tickAnn(dt, G) {
    if (G.state === 'fight' && G.fightPhase === 'finishPrompt') {
      ann.queue = ann.queue.filter((a) => a.text !== "SMOKE 'EM OUT!");
      if (ann.cur && ann.cur.text === "SMOKE 'EM OUT!") ann.cur = null;
    }
    if (ann.cur) {
      ann.cur.t += dt;
      if (ann.queue.length && ann.cur.t > 0.35 && ann.cur.t < ann.cur.dur - 0.2) ann.cur.t = ann.cur.dur - 0.2;
      if (ann.cur.t >= ann.cur.dur) ann.cur = null;
    }
    if (!ann.cur && ann.queue.length) ann.cur = ann.queue.shift();
  }
  function annStyle(t) {
    const s = t.toUpperCase();
    if (s.indexOf('K.O') >= 0) return { fill: COL.red, glow: COL.magenta };
    if (s.indexOf('GREEN') >= 0) return { fill: COL.green, glow: COL.green };
    if (s.indexOf('SPARK') >= 0) return { fill: COL.orange, glow: COL.magenta };
    if (s.indexOf('TIME') >= 0) return { fill: '#ffffff', glow: COL.blue };
    if (s.indexOf('ROUND') >= 0) return { fill: COL.yellow, glow: COL.orange };
    if (s.indexOf('SPOTLESS') >= 0) return { fill: COL.magenta, glow: COL.magenta };
    return { fill: COL.yellow, glow: COL.magenta };
  }
  function drawAnn(c) {
    const a = ann.cur;
    if (!a || !a.text) return;
    const t = a.t, d = a.dur;
    const tin = clamp(t / 0.28, 0, 1);
    const tout = clamp((d - t) / 0.25, 0, 1);
    const alpha = clamp(t / 0.06, 0, 1) * tout;
    const sc = lerp(2.3, 1, easeOutBack(tin)) * (1 + (1 - tout) * 0.35);
    const sh = t < 0.4 ? (1 - t / 0.4) * 9 : 0;
    const dx = (Math.random() * 2 - 1) * sh, dy = (Math.random() * 2 - 1) * sh;
    const sty = annStyle(a.text);
    const size = Math.min(124, Math.floor(1150 / Math.max(4, a.text.length * 0.86)));
    const cy = 300;
    c.save();
    c.globalAlpha = alpha * 0.7;
    const bw = W * easeOutCubic(tin);
    const g = c.createLinearGradient(W / 2 - bw / 2, 0, W / 2 + bw / 2, 0);
    g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(0.5, 'rgba(0,0,0,0.7)'); g.addColorStop(1, 'rgba(0,0,0,0)');
    c.fillStyle = g;
    const bandH = size * 1.4 + (a.sub ? 44 : 0);
    c.fillRect(W / 2 - bw / 2, cy - size * 0.7, bw, bandH);
    c.fillStyle = rgba(sty.glow === '#ffffff' ? COL.blue : sty.glow, 0.8);
    c.fillRect(W / 2 - bw / 2, cy - size * 0.7, bw, 2); c.fillRect(W / 2 - bw / 2, cy - size * 0.7 + bandH - 2, bw, 2);
    c.restore();
    glow(c, a.text, W / 2 + dx, cy + dy, size, sty.fill, sty.glow, { scale: sc, alpha });
    if (a.sub) {
      const sa = clamp((t - 0.12) / 0.2, 0, 1) * tout;
      c.save(); c.globalAlpha = sa;
      const fs = fitSize(c, a.sub, 900, 26, 14, FD);
      txt(c, a.sub, W / 2, cy + size * 0.62 + 16, FD(fs), '#ffffff', 'center', 'rgba(0,0,0,0.85)', 5);
      c.restore();
    }
  }

  // ---------- shared screen chrome ----------
  let vig = null;
  function backdrop(c, G, dark) {
    let drew = false;
    const S = (typeof window.Stage !== 'undefined' && window.Stage) || null;
    if (S && typeof S.drawMenuBackdrop === 'function') {
      c.save();
      try { S.drawMenuBackdrop(c, G); drew = true; } catch (e) { logOnce('Stage.drawMenuBackdrop', e); }
      c.restore();
    }
    if (!drew) {
      const g = c.createLinearGradient(0, 0, 0, H);
      g.addColorStop(0, '#1b1e25'); g.addColorStop(0.62, '#0d0f14'); g.addColorStop(1, '#2a2d33');
      c.fillStyle = g; c.fillRect(0, 0, W, H);
      c.fillStyle = 'rgba(85,90,99,0.25)';
      for (let i = 0; i < 6; i++) c.fillRect(80 + i * 230, 0, 46, H * 0.78);
      for (let i = 0; i < 5; i++) {
        const lx = 190 + i * 230;
        const lg = c.createRadialGradient(lx, 40, 2, lx, 40, 160);
        lg.addColorStop(0, 'rgba(255,179,71,0.35)'); lg.addColorStop(1, 'rgba(255,179,71,0)');
        c.fillStyle = lg; c.fillRect(lx - 160, 0, 320, 220);
      }
      c.fillStyle = COL.yellow;
      for (let i = 0; i < 9; i++) { c.save(); c.translate(i * 160 - 40, H * 0.86); c.transform(1, 0, -0.8, 1, 0, 0); c.fillRect(0, 0, 14, H * 0.14); c.restore(); }
    }
    if (dark > 0) { c.fillStyle = 'rgba(8,9,13,' + dark + ')'; c.fillRect(0, 0, W, H); }
    if (!vig) {
      vig = c.createRadialGradient(W / 2, H / 2, H * 0.32, W / 2, H / 2, H * 0.98);
      vig.addColorStop(0, 'rgba(0,0,0,0)'); vig.addColorStop(1, 'rgba(0,0,0,0.65)');
    }
    c.fillStyle = vig; c.fillRect(0, 0, W, H);
  }
  function header(c, title, sub) {
    glow(c, title, 48, 52, 40, COL.yellow, COL.orange, { align: 'left', blur: 12 });
    if (sub) txt(c, sub, 52, 88, FB(15, 600), '#aeb4bd', 'left');
  }
  function menuItem(c, x, y, w, h, label, sel, alpha, G, size) {
    c.save(); c.globalAlpha *= alpha;
    const sk = 14;
    const fs = fitSize(c, label, w - 40, size || 22, 12, FD);
    if (sel) {
      const pulse = 0.5 + 0.5 * Math.sin(G.t * 6);
      c.save(); c.shadowColor = COL.yellow; c.shadowBlur = 14 + pulse * 12;
      slant(c, x, y, w, h, sk); c.fillStyle = COL.yellow; c.fill(); c.restore();
      const g = c.createLinearGradient(0, y, 0, y + h);
      g.addColorStop(0, '#ffe56b'); g.addColorStop(1, '#dca300');
      slant(c, x, y, w, h, sk); c.fillStyle = g; c.fill();
      c.fillStyle = 'rgba(255,255,255,0.35)'; c.fillRect(x + sk, y + 3, w - sk * 2, 3);
      const cx = x - 18 + Math.sin(G.t * 8) * 4;
      c.fillStyle = COL.magenta; c.beginPath(); c.moveTo(cx - 10, y + h / 2 - 11); c.lineTo(cx + 6, y + h / 2); c.lineTo(cx - 10, y + h / 2 + 11); c.closePath(); c.fill();
      txt(c, label, x + w / 2, y + h / 2 + 1, FD(fs), '#12141a', 'center');
    } else {
      slant(c, x, y, w, h, sk); c.fillStyle = 'rgba(18,20,26,0.84)'; c.fill();
      c.lineWidth = 2; c.strokeStyle = 'rgba(255,255,255,0.18)'; c.stroke();
      txt(c, label, x + w / 2, y + h / 2 + 1, FD(fs), '#e9ecf1', 'center', 'rgba(0,0,0,0.6)', 3);
    }
    c.restore();
  }
  function keycap(c, label, x, y, size) {
    size = size || 28;
    c.font = FD(Math.round(size * 0.46));
    const w = Math.max(size, c.measureText(label).width + 16);
    c.fillStyle = '#5c616b'; rr(c, x, y - size / 2 + 3, w, size, 6); c.fill();
    const g = c.createLinearGradient(0, y - size / 2, 0, y + size / 2);
    g.addColorStop(0, '#f2f4f7'); g.addColorStop(1, '#b6bcc6');
    c.fillStyle = g; rr(c, x, y - size / 2, w, size - 2, 6); c.fill();
    txt(c, label, x + w / 2, y - 1, FD(Math.round(size * 0.46)), '#15171d', 'center');
    return w;
  }
  function keyRow(c, tokens, x, y, size) {
    let cx = x;
    for (const tk of tokens) {
      if (tk === '/' || tk === '+' || tk === 'or') {
        txt(c, tk, cx + 4, y, FB(13, 600), '#9aa0aa', 'left');
        c.font = FB(13, 600);
        cx += c.measureText(tk).width + 10;
      } else cx += keycap(c, tk, cx, y, size) + 6;
    }
    return cx - x;
  }
  function arrowCap(c, x, y, s, lit, label) {
    c.save();
    if (lit) { c.shadowColor = COL.green; c.shadowBlur = 22; }
    c.fillStyle = lit ? COL.green : 'rgba(20,22,28,0.9)';
    rr(c, x - s / 2, y - s / 2, s, s, 12); c.fill();
    c.shadowBlur = 0;
    c.lineWidth = 3; c.strokeStyle = lit ? '#eaffef' : 'rgba(255,255,255,0.5)'; c.stroke();
    const fg = lit ? '#0d0f14' : '#ffffff';
    if (label === 'down') {
      c.fillStyle = fg; c.beginPath();
      c.moveTo(x - 8, y - s * 0.28); c.lineTo(x + 8, y - s * 0.28); c.lineTo(x + 8, y); c.lineTo(x + 18, y);
      c.lineTo(x, y + s * 0.3); c.lineTo(x - 18, y); c.lineTo(x - 8, y); c.closePath(); c.fill();
    } else txt(c, label, x, y + 2, FD(Math.round(s * 0.5)), fg, 'center');
    c.restore();
  }
  function bubble(c, x, y, w, text, o) {
    o = o || {};
    if (!text) return 0;
    const fsz = o.size || 17;
    c.save();
    c.font = FBI(fsz);
    const lines = wrap(c, '“' + text + '”', w - 32).slice(0, 4);
    const lh = fsz * 1.3, top = o.who ? 26 : 12;
    const h = top + lines.length * lh + 12;
    c.globalAlpha *= (o.alpha == null ? 1 : o.alpha);
    c.fillStyle = 'rgba(0,0,0,0.45)'; rr(c, x + 5, y + 6, w, h, 14); c.fill();
    c.fillStyle = '#f4f1e8'; rr(c, x, y, w, h, 14); c.fill();
    if (o.tail) {
      const tx = o.tail[0], ty = o.tail[1];
      const bx = clamp(tx, x + 26, x + w - 26);
      const by = ty > y + h ? y + h - 2 : y + 2;
      c.beginPath(); c.moveTo(bx - 12, by); c.lineTo(bx + 12, by); c.lineTo(tx, ty); c.closePath(); c.fill();
    }
    if (o.accent) { c.fillStyle = o.accent; c.fillRect(x, y + 12, 5, h - 24); }
    if (o.who) txt(c, o.who, x + 16, y + 16, FD(12), o.accent || COL.blue, 'left');
    c.font = FBI(fsz); c.fillStyle = '#16181d'; c.textAlign = 'left'; c.textBaseline = 'middle';
    lines.forEach((ln, i) => c.fillText(ln, x + 16, y + top + lh * 0.5 + i * lh + 1));
    c.restore();
    return h;
  }
  function stamp(c, text, x, y, col, scale, alpha) {
    c.save(); c.translate(x, y); c.rotate(-0.2); c.scale(scale, scale); c.globalAlpha *= alpha;
    c.font = FD(15);
    const w = c.measureText(text).width + 18;
    c.fillStyle = 'rgba(0,0,0,0.45)'; c.fillRect(-w / 2, -14, w, 28);
    c.strokeStyle = col; c.lineWidth = 3; c.strokeRect(-w / 2, -14, w, 28);
    c.lineWidth = 1; c.strokeRect(-w / 2 + 4, -10, w - 8, 20);
    c.fillStyle = col; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(text, 0, 1);
    c.restore();
  }
  function chip(c, text, x, y, col, fg) {
    c.font = FD(13);
    const w = c.measureText(text).width + 22;
    slant(c, x, y - 13, w, 26, 8); c.fillStyle = col; c.fill();
    txt(c, text, x + w / 2, y + 1, FD(13), fg || '#0d0f14', 'center');
    return w;
  }
  function drawMuteHint(c) {
    const muted = A.muted;
    const label = 'M: SOUND ' + (muted ? 'OFF' : 'ON');
    c.font = FD(13);
    const w = c.measureText(label).width + 40;
    const x = W - w - 16, y = H - 34;
    c.fillStyle = 'rgba(10,11,15,0.6)'; rr(c, x, y, w, 24, 12); c.fill();
    // speaker icon
    c.fillStyle = muted ? '#8a8f98' : COL.green;
    c.beginPath(); c.moveTo(x + 10, y + 9); c.lineTo(x + 14, y + 9); c.lineTo(x + 19, y + 5); c.lineTo(x + 19, y + 19); c.lineTo(x + 14, y + 15); c.lineTo(x + 10, y + 15); c.closePath(); c.fill();
    if (muted) { c.strokeStyle = COL.red; c.lineWidth = 2; c.beginPath(); c.moveTo(x + 8, y + 4); c.lineTo(x + 22, y + 20); c.stroke(); }
    txt(c, label, x + 28, y + 13, FD(13), muted ? '#8a8f98' : '#e9ecf1', 'left');
    addHit(x, y, w, 24, { act: () => toggleMute() });
  }
  function drawToast(c, dt) {
    if (muteToastT <= 0) return;
    c.save(); c.globalAlpha = clamp(muteToastT / 0.3, 0, 1);
    const label = A.muted ? 'SOUND OFF' : 'SOUND ON';
    c.fillStyle = 'rgba(10,11,15,0.8)'; rr(c, W / 2 - 110, 150, 220, 40, 20); c.fill();
    txt(c, label, W / 2, 171, FD(18), A.muted ? '#aeb4bd' : COL.green, 'center');
    c.restore();
  }
  function drawWipe(c, G) {
    const t = G.stateT;
    if (t > 0.4) return;
    const p = easeInOut(clamp(t / 0.4, 0, 1));
    const x0 = -260 + p * (W + 700);
    c.save();
    c.fillStyle = '#0d0f14';
    c.beginPath(); c.moveTo(x0, 0); c.lineTo(W + 500, 0); c.lineTo(W + 500, H); c.lineTo(x0 - 240, H); c.closePath(); c.fill();
    c.fillStyle = COL.magenta;
    c.beginPath(); c.moveTo(x0 - 14, 0); c.lineTo(x0, 0); c.lineTo(x0 - 240, H); c.lineTo(x0 - 254, H); c.closePath(); c.fill();
    c.fillStyle = COL.yellow;
    c.beginPath(); c.moveTo(x0 - 30, 0); c.lineTo(x0 - 22, 0); c.lineTo(x0 - 262, H); c.lineTo(x0 - 270, H); c.closePath(); c.fill();
    c.restore();
  }

  // ---------- TITLE ----------
  // ---- settings (difficulty + stage), saved in localStorage
  const SET_KEY = 'highoffice.settings';
  const DIFFS = ['easy', 'normal', 'hard', 'nightmare'];
  function settings(G) {
    if (!G.settings) {
      let s = null;
      try { s = JSON.parse(localStorage.getItem(SET_KEY) || 'null'); } catch (e) { s = null; }
      G.settings = Object.assign({ difficulty: 'normal', stage: 'ladder' }, s && typeof s === 'object' ? s : {});
    }
    return G.settings;
  }
  function saveSettings(G) { try { localStorage.setItem(SET_KEY, JSON.stringify(settings(G))); } catch (e) { /* */ } }
  function stageOpts() { return ['ladder', 'random'].concat((window.Maps && window.Maps.ORDER) || ['cave']); }
  function stageLabel(v) { return v === 'ladder' ? 'ROTATE' : v === 'random' ? 'RANDOM' : ((window.Maps && window.Maps.NAMES[v]) || String(v).toUpperCase()); }
  function cycleSetting(G, key, list, d) {
    const s = settings(G), i = Math.max(0, list.indexOf(s[key]));
    s[key] = list[(i + d + list.length) % list.length]; saveSettings(G);
  }
  function titleItems(G) {
    const st = settings(G);
    const items = [{ label: 'CLIMB THE LADDER', fn: () => callGame('newRun') }];
    if (G.best > 0) items.push({ label: 'CONTINUE — RUNG ' + (G.best + 1), fn: () => callGame('continueRun') });
    items.push({ label: 'LAN 2-PLAYER', fn: () => { if (window.Net) window.Net.open(); } });
    items.push({ label: 'THE GARAGE (CHILL)', fn: () => { try { location.href = 'garage.html'; } catch (e) { /* */ } } });
    items.push({ label: 'HOW TO PLAY', fn: () => callGame('toHowTo') });
    items.push({ label: 'THE ROSTER', fn: () => callGame('toRoster') });
    items.push({ label: '◂ ' + st.difficulty.toUpperCase() + ' ▸', cycle: (d) => cycleSetting(G, 'difficulty', DIFFS, d), tag: 'DIFFICULTY' });
    items.push({ label: '◂ STAGE: ' + stageLabel(st.stage) + ' ▸', cycle: (d) => cycleSetting(G, 'stage', stageOpts(), d), tag: 'STAGE' });
    items.forEach((it) => { if (it.cycle && !it.fn) it.fn = () => it.cycle(1); });
    return items;
  }
  function drawLogo(c, cx, top, G) {
    const t = G.t;
    const flick = (Math.sin(t * 53.1) + Math.sin(t * 31.7) > 1.86) ? 0.35 : 1;
    c.save(); c.globalAlpha = 0.6; c.fillStyle = '#07080c'; rr(c, cx - 300, top + 30, 600, 270, 28); c.fill(); c.restore();
    const fr = neonFrame();
    c.save(); c.globalAlpha = 0.85 + 0.15 * Math.sin(t * 2.1); c.drawImage(fr, cx - 330, top); c.restore();
    const hi = neonSprite('HIGH', 112, COL.green);
    c.save(); c.globalAlpha = 0.88 + 0.12 * Math.sin(t * 3); c.drawImage(hi.c, cx - hi.w / 2, top + 112 - hi.h / 2); c.restore();
    const of = neonSprite('OFFICE', 84, COL.magenta);
    c.save(); c.globalAlpha = flick; c.drawImage(of.c, cx - of.w / 2, top + 214 - of.h / 2); c.restore();
    glow(c, 'THE MANCAVE LADDER', cx, top + 274, 22, COL.orange, COL.orange, { blur: 10 });
  }
  function drawTitle(c, G) {
    backdrop(c, G, 0.3);
    const sp = c.createRadialGradient(330, 640, 20, 330, 500, 400);
    sp.addColorStop(0, 'rgba(255,179,71,0.32)'); sp.addColorStop(1, 'rgba(255,179,71,0)');
    c.fillStyle = sp; c.fillRect(0, 0, W, H);
    const gr = c.createLinearGradient(560, 0, W, 0);
    gr.addColorStop(0, 'rgba(13,15,20,0)'); gr.addColorStop(0.3, 'rgba(13,15,20,0.55)'); gr.addColorStop(1, 'rgba(13,15,20,0.78)');
    c.fillStyle = gr; c.fillRect(560, 0, W - 560, H);

    const pd = playerDef();
    const enter = easeOutCubic(clamp(G.stateT / 0.6, 0, 1));
    shadowEllipse(c, 330, 702, 150, 20, 0.5);
    fighter(c, pd, 'intro', 330 - (1 - enter) * 220, 702, 2.0, 1, { alpha: enter, shadow: false }, (G.t * 0.5) % 1);
    if (pd) {
      c.save(); c.globalAlpha = enter;
      slant(c, 120, 640, 400, 44, 14); c.fillStyle = 'rgba(31,111,235,0.85)'; c.fill();
      txt(c, 'YOU ARE ' + String(pd.name || 'THE MAYOR').toUpperCase(), 320, 656, FD(fitSize(c, 'YOU ARE ' + String(pd.name || '').toUpperCase(), 360, 17, 10, FD)), '#fff', 'center');
      txt(c, String(pd.title || 'Mayor of New York City'), 320, 676, FB(12, 600), '#dbe7ff', 'center');
      c.restore();
    }
    drawWisps(c);
    drawLogo(c, 880, 28, G);

    const items = titleItems(G);
    if (titleSel >= items.length) titleSel = 0;
    const step = items.length > 8 ? 40 : 46, ih = items.length > 8 ? 34 : 40; // tighter rows when CONTINUE is showing too
    items.forEach((it, i) => {
      const y = 326 + i * step;
      const a = easeOutCubic(clamp((G.stateT - 0.15 - i * 0.07) / 0.35, 0, 1));
      menuItem(c, 680 + (1 - a) * 90, y, 400, ih, it.label, i === titleSel, a, G, it.cycle ? 17 : undefined);
      if (it.tag) txt(c, it.tag, 670 + (1 - a) * 90, y + ih / 2, FD(11), it.tag === 'DIFFICULTY' ? COL.orange : COL.green, 'right');
      addHit(680, y, 400, ih, { select: () => { if (titleSel !== i) { titleSel = i; play('select'); } }, act: it.fn, hover: true });
    });
    const by = 326 + items.length * step + 8;
    if (G.best > 0) txt(c, 'BEST CLIMB: RUNG ' + (G.best + 1) + ' / 20', 880, by, FD(13), COL.orange, 'center');
    txt(c, '↑ ↓ SELECT    ENTER / TAP CONFIRM', 880, by + 24, FB(13, 600), '#8a8f98', 'center');
    txt(c, 'A parody. Cartoon slapstick only — nobody gets hurt, everybody just naps.', 640, H - 12, FB(12), 'rgba(200,205,212,0.6)', 'center');
  }

  // ---------- HOW TO PLAY (3 pages: controls, techniques, stash) ----------
  let howPage = 0;
  const HOW_PAGES = ['CONTROLS', 'TECHNIQUES', 'STASH 1', 'STASH 2', 'STASH 3'];
  const CONTROL_ROWS = [
    [['A', '/', 'D', 'or', '←', '→'], 'Move  (hold back = block)'],
    [['W', '/', 'SPACE', 'or', '↑'], 'Jump  (again in the air = double jump)'],
    [['S', 'or', '↓'], 'Crouch'],
    [['J', '/', 'Z'], 'Punch'],
    [['K', '/', 'X'], 'Kick'],
    [['L', '/', 'SHIFT', '/', 'C'], 'Block (hold)  •  tap = PARRY'],
    [['U', '/', 'V'], 'Special  (S + U = second special)'],
    [['I', '/', 'B'], 'CONTACT HIGH super (full meter)'],
    [['E', '/', 'N'], 'Use the stash item you’re standing on'],
    [['O'], 'Throw  (or J + K together)'],
    [['T'], 'Taunt  (+meter, but you’re wide open)'],
    [['TAB', '/', 'H'], 'Move list: tag strings to pin them on screen'],
    [['ESC', '/', 'P'], 'Pause']
  ];
  const TECH_LEFT = [
    [['J', 'J', 'J', 'J'], 'NEW  Jab chain, 4th J = GATLING FLURRY'],
    [['J', 'J', 'K'], 'String ender: launches them'],
    [['K', 'K', 'K'], 'NEW  Roundhouse, 3rd K = TORNADO launch'],
    [['→', '+', 'J'], 'Lunge jab  •  ← + J anti-air'],
    [['→', '+', 'K'], 'Overhead axe kick (block high)'],
    [['↓', '+', 'J'], 'Launcher uppercut → juggle'],
    [['↓K', '↓K'], 'NEW  Sweep (low), again = LOW RISE launch'],
    [['AIR', 'J', '/', 'K'], 'Jump-ins  •  ↓ + K = dive kick'],
    [['→J', '→J', '→K'], 'NEW  RUSH DOWN: 3 steps in, wall-bounce ender'],
    [['AIR', 'J', 'J', 'K', 'K'], 'NEW  AIR CHAIN  •  ↓ + J = SPIKE (ground bounce)'],
    [['HIT', '→', 'U'], 'Cancel any connected normal into a special'],
    [['L', '+', 'U'], 'EX special: 34 meter, armoured, stronger']
  ];
  const TECH_RIGHT = [
    [['→', '→', '/', '←', '←'], 'Dash  /  backdash (brief invincibility)'],
    [['→', '→', 'K', '/', 'J'], 'NEW  Dash: K = SLIDE, J = SHOULDER CHECK'],
    [['HOLD', 'J'], 'NEW  HAYMAKER: full charge breaks guard'],
    [['TAP', 'L'], 'NEW  PARRY right as a hit lands: stagger'],
    [['', 'HIT', ''], 'NEW  COUNTER: hit their start-up for +20%'],
    [['WALL'], 'NEW  Launch into a wall: it BOUNCES back'],
    [['LAUNCH', '↑'], 'NEW  SUPER JUMP  •  ↑ on an air hit = jump cancel'],
    [['AIR', '→', '→'], 'NEW  AIR DASH  •  ↑ double jump  •  ←K MOONSAULT'],
    [['HIT', '→', '→'], 'NEW  DASH CANCEL a hit (15 meter)'],
    [['DOWNED', '↓', 'K'], 'NEW  FLOOR POUND: hit them on the ground (1/combo)'],
    [['←', '+', 'O'], 'Back throw: switch sides  •  tap O to escape'],
    [['→', '+', 'L'], 'BREAKER while comboed (50 meter)'],
  ];
  function howTabs(c, G) {
    HOW_PAGES.forEach((nm, i) => {
      const x = 428 + i * 168, y = 34;
      menuItem(c, x, y, 160, 40, nm, i === howPage, 1, G, 14);
      addHit(x, y, 160, 40, { act: () => { howPage = i; } });
    });
  }
  function techPanel(c, x, title, rows, col) {
    panel(c, x, 110, 590, 506, { skew: 18, accent: col });
    txt(c, title, x + 32, 140, FD(18), col, 'left');
    rows.forEach((r, i) => {
      const y = 178 + i * 35;
      const toks = r[0].filter((s) => s);
      keyRow(c, toks, x + 32, y, 22);
      const nw = r[1].indexOf('NEW  ') === 0;
      if (nw) txt(c, 'NEW', x + 236, y, FD(12), COL.magenta, 'left');
      txt(c, nw ? r[1].slice(5) : r[1], x + (nw ? 276 : 236), y, FB(14, 600), '#e7e9ee', 'left');
    });
  }
  function drawHowTo(c, G) {
    backdrop(c, G, 0.66);
    header(c, 'HOW TO PLAY', '');
    howTabs(c, G);
    if (howPage === 1) {
      techPanel(c, 40, 'STRINGS & NORMALS', TECH_LEFT, COL.green);
      techPanel(c, 650, 'ADVANCED', TECH_RIGHT, COL.magenta);
    } else if (howPage >= 2) {
      panel(c, 40, 110, 1200, 506, { skew: 18, accent: COL.orange });
      txt(c, 'THE STASH: POWER-UPS DROP FROM THE CEILING. STAND ON ONE AND PRESS E.', 72, 140, FD(15), COL.orange, 'left');
      ITEM_IDS.slice((howPage - 2) * 12, (howPage - 1) * 12).forEach((id, i) => {
        const col = i % 4, row = (i / 4) | 0;
        const x = 58 + col * 296, y = 162 + row * 146;
        const inf = itemInfo(id);
        c.fillStyle = rgba(inf.color, 0.14); c.beginPath(); c.arc(x + 34, y + 40, 34, 0, TAU); c.fill();
        c.strokeStyle = rgba(inf.color, 0.6); c.lineWidth = 2; c.stroke();
        itemIcon(c, id, x + 34, y + 40, 54);
        const nm = String(inf.name).toUpperCase();
        txt(c, nm, x + 78, y + 14, FD(fitSize(c, nm, 200, 15, 9, FD)), inf.color, 'left', 'rgba(0,0,0,0.6)', 3);
        c.font = FB(13);
        wrap(c, inf.desc, 200).slice(0, 6).forEach((ln, k) => txt(c, ln, x + 78, y + 34 + k * 16, FB(13), '#d6d9de', 'left'));
      });
    } else {
      panel(c, 40, 110, 590, 506, { skew: 18, accent: COL.green });
      txt(c, 'CONTROLS', 72, 140, FD(20), COL.green, 'left');
      CONTROL_ROWS.forEach((r, i) => {
        const y = 174 + i * 31;
        keyRow(c, r[0], 72, y, 26);
        txt(c, r[1], 318, y, FB(15, 600), '#e7e9ee', 'left');
      });
      txt(c, 'GAMEPAD SUPPORTED  •  TOUCH BUTTONS ON PHONES  •  M = SOUND', 72, 596, FB(13, 600), '#9aa0aa', 'left');

      panel(c, 660, 110, 580, 160, { skew: 18, accent: COL.blue });
      txt(c, 'GAMEPAD', 690, 140, FD(15), '#7fb4ff', 'left');
      ['A kick  •  X punch  •  Y special  •  B / LT block', 'RB super  •  LB stash  •  RT throw  •  L3 taunt',
        'D-pad / left stick move  •  START pause  •  BACK move list'].forEach((ln, k) => txt(c, ln, 690, 172 + k * 26, FB(14, 600), '#e7e9ee', 'left'));

      panel(c, 660, 284, 580, 160, { skew: 18, accent: COL.red });
      txt(c, 'HIGH GAUGE', 690, 312, FD(14), COL.green, 'left');
      const hv = (G.t * 0.25) % 1.15;
      const hval = clamp(hv, 0, 1);
      const gx = 690, gy = 330, gw = 200, gh = 14;
      slant(c, gx, gy, gw, gh, 6); c.fillStyle = '#0b0c10'; c.fill();
      c.save(); slant(c, gx, gy, gw, gh, 6); c.clip();
      const red = hval > 0.85 ? 0.5 + 0.5 * Math.sin(G.t * 16) : 0;
      c.fillStyle = mix(COL.green, '#ff3b3b', hval > 0.85 ? red : hval > 0.7 ? (hval - 0.7) / 0.3 * 0.6 : 0);
      c.fillRect(gx, gy, gw * hval, gh);
      c.restore();
      slant(c, gx, gy, gw, gh, 6); c.strokeStyle = 'rgba(255,255,255,0.5)'; c.lineWidth = 1.5; c.stroke();
      if (hv >= 1) txt(c, 'GREENED OUT!', gx + gw / 2, gy + 30, FD(12), COL.green, 'center');
      c.font = FB(13, 600);
      wrap(c, 'Every item raises your HIGH. Hit 100 and you are GREENED OUT: dizzy for 2 seconds, wide open. Psychedelics hit hard; Adderall barely moves it.', 320)
        .slice(0, 5).forEach((ln, k) => txt(c, ln, 908, 318 + k * 18, FB(13, 600), '#e7e9ee', 'left'));

      panel(c, 660, 458, 580, 158, { skew: 18, accent: COL.magenta });
      txt(c, 'THE GREENOUT FINISHER', 690, 486, FD(14), COL.magenta, 'left');
      txt(c, 'Win the deciding round, then input', 690, 522, FB(14, 600), '#e7e9ee', 'left');
      c.font = FB(14, 600);
      let kx = 690 + c.measureText('Win the deciding round, then input').width + 10;
      kx += keyRow(c, ['↓', '↓', 'E'], kx, 522, 26) + 6;
      txt(c, 'to SMOKE ’EM OUT.', 690, 558, FB(14, 600), '#e7e9ee', 'left');
    }

    menuItem(c, 40, 640, 200, 46, 'BACK', true, 1, G, 20);
    addHit(40, 640, 200, 46, { act: () => callGame('toTitle') });
    txt(c, '← → PAGES   •   ENTER / ESC — BACK', 262, 663, FB(13, 600), '#8a8f98', 'left');
  }

  // ---------- ROSTER ----------
  function rosterDefs() { const L = ladderList(); return [playerDef()].concat(L).slice(0, 21); }
  function styleCol(s) { return s === 'rushdown' ? '#ff4d6d' : s === 'zoner' ? '#5ad1ff' : s === 'grappler' ? COL.orange : COL.green; }
  function drawRoster(c, G) {
    backdrop(c, G, 0.66);
    header(c, 'THE ROSTER', 'THE 20 MOST POWERFUL PEOPLE ON EARTH. ONE MAN CAVE. ONE MAYOR.');
    const defs = rosterDefs();
    if (rosterSel > 20) rosterSel = 0;
    for (let i = 0; i < 21; i++) {
      const def = defs[i];
      const col = i % 7, row = (i / 7) | 0;
      const s = 112, x = 40 + col * 120, y = 112 + row * 152;
      const locked = i > 0 && (i - 1) > G.best;
      const sel = i === rosterSel;
      const a = easeOutCubic(clamp((G.stateT - i * 0.02) / 0.3, 0, 1));
      c.save(); c.globalAlpha = a;
      c.translate(0, (1 - a) * 20);
      portraitBox(c, def, x, y, s, 1, locked || !def, { stroke: sel ? COL.magenta : 'rgba(255,255,255,0.16)', lw: sel ? 3 : 2 });
      c.fillStyle = sel ? COL.magenta : '#15171d'; c.fillRect(x - 2, y + s, s + 4, 26);
      const nm = def ? shortName(def) : '???';
      const fz = fitSize(c, nm, s - 8, 13, 8, FD);
      txt(c, nm, x + s / 2, y + s + 13, FD(fz), sel ? '#0d0f14' : (locked ? '#8a8f98' : '#ffffff'), 'center');
      const badge = i === 0 ? 'YOU' : '#' + i;
      c.font = FD(11);
      const bw = c.measureText(badge).width + 10;
      c.fillStyle = i === 0 ? COL.blue : 'rgba(0,0,0,0.7)'; c.fillRect(x, y, bw, 18);
      txt(c, badge, x + 5, y + 10, FD(11), '#fff', 'left');
      if (sel) {
        c.save(); c.shadowColor = COL.magenta; c.shadowBlur = 16 + 6 * Math.sin(G.t * 6);
        c.strokeStyle = COL.magenta; c.lineWidth = 3; c.strokeRect(x - 3, y - 3, s + 6, s + 31); c.restore();
      }
      c.restore();
      addHit(x, y, s, s + 26, { select: () => { if (rosterSel !== i) { rosterSel = i; play('select'); } }, hover: true });
    }
    // info panel
    const def = defs[rosterSel];
    const locked = rosterSel > 0 && (rosterSel - 1) > G.best;
    const px = 896, pw = 356;
    panel(c, px, 100, pw, 590, { skew: 14, accent: def ? flagCols(def) : COL.c3 });
    if (!def) {
      txt(c, 'ROSTER NOT LOADED', px + pw / 2, 300, FD(18), '#aeb4bd', 'center');
    } else {
      const cx = px + pw / 2;
      portraitBox(c, def, cx - 90, 120, 180, 1, locked, { stroke: COL.yellow, lw: 2 });
      let y = 326;
      const nm = String(def.name || '').toUpperCase();
      const nfs = fitSize(c, nm, pw - 30, 24, 12, FD);
      txt(c, nm, cx, y, FD(nfs), '#ffffff', 'center', 'rgba(0,0,0,0.7)', 4);
      y += 26;
      c.font = FB(15, 600);
      wrap(c, String(def.title || ''), pw - 40).slice(0, 2).forEach((ln) => { txt(c, ln, cx, y, FB(15, 600), '#cfd3da', 'center'); y += 19; });
      y += 6;
      drawFlag(c, flagCols(def), cx - 60, y, 120, 22);
      y += 36;
      txt(c, String(def.country || ''), cx, y, FB(14, 600), '#aeb4bd', 'center');
      y += 26;
      c.font = FBI(15);
      const bio = locked ? 'LOCKED — reach rung ' + rosterSel + ' on the ladder to scout this one.' : String(def.bio || '');
      wrap(c, bio, pw - 40).slice(0, 4).forEach((ln) => { txt(c, ln, cx, y, FBI(15), locked ? '#ff8bd8' : '#e8e3d0', 'center'); y += 20; });
      y += 10;
      if (!locked) {
        const st = String(def.style || 'balanced').toUpperCase();
        c.font = FD(13);
        const cw = c.measureText(st).width + 22;
        chip(c, st, cx - cw / 2, y, styleCol(def.style));
        y += 30;
        const sp = def.specials || [];
        const moves = [['U', sp[0] && sp[0].name], ['S+U', sp[1] && sp[1].name], ['I', def.super && def.super.name]];
        moves.forEach((m) => {
          if (!m[1]) return;
          const kw = keycap(c, m[0], px + 22, y, 22);
          const fz = fitSize(c, String(m[1]), pw - 60 - kw, 14, 9, (z) => FB(z, 600));
          txt(c, String(m[1]), px + 30 + kw, y, FB(fz, 600), '#e7e9ee', 'left');
          y += 28;
        });
        if (def.favorite && y < 668) {
          itemIcon(c, def.favorite, px + 36, y + 6, 26);
          txt(c, 'FAVORITE STASH: ' + String(itemInfo(def.favorite).name).toUpperCase(), px + 56, y + 6, FD(11), COL.orange, 'left');
        }
      }
    }
    menuItem(c, 40, 610, 200, 46, 'BACK', true, 1, G, 20);
    addHit(40, 610, 200, 46, { act: () => callGame('toTitle') });
    txt(c, '← → ↑ ↓ / TAP BROWSE    ESC BACK', 262, 633, FB(13, 600), '#8a8f98', 'left');
  }

  // ---------- LADDER ----------
  const RUNG_STEP = 92, RUNG_H = 76, RUNG_X = 166, RUNG_W = 338, LAD_CY = 400;
  const SCROLL_MIN = 2.6, SCROLL_MAX = 16.4;
  const rungY = (i) => LAD_CY - (i - ladScroll) * RUNG_STEP;
  function drawRung(c, G, def, i, cy) {
    const cur = i === G.ladderIndex, beaten = i < G.ladderIndex, boss = i === 19;
    const locked = i > Math.max(G.best, G.ladderIndex) && !boss;
    const x = RUNG_X, y = cy - RUNG_H / 2;
    // the physical rung bar
    c.fillStyle = '#4a4f58'; c.fillRect(150, cy - 6, 370, 12);
    c.fillStyle = 'rgba(255,255,255,0.15)'; c.fillRect(150, cy - 6, 370, 3);
    if (cur) {
      c.save(); c.shadowColor = COL.yellow; c.shadowBlur = 18 + 8 * Math.sin(G.t * 5);
      slant(c, x, y, RUNG_W, RUNG_H, 14); c.fillStyle = COL.yellow; c.fill(); c.restore();
    }
    panel(c, x, y, RUNG_W, RUNG_H, {
      skew: 14,
      top: cur ? 'rgba(70,60,20,0.97)' : boss ? 'rgba(60,46,10,0.95)' : 'rgba(34,37,44,0.95)',
      bottom: cur ? 'rgba(30,26,8,0.97)' : 'rgba(14,16,22,0.95)',
      stroke: cur ? COL.yellow : boss ? COL.gold : 'rgba(255,255,255,0.16)', lw: cur || boss ? 3 : 2
    });
    txt(c, '#' + (i + 1), x + 32, cy, FD(19), cur ? COL.yellow : boss ? COL.gold : '#9aa0aa', 'center');
    portraitBox(c, def, x + 56, cy - 31, 62, 1, locked, { stroke: cur ? COL.yellow : 'rgba(255,255,255,0.2)' });
    const nm = shortName(def);
    const fz = fitSize(c, nm, 170, 19, 10, FD);
    txt(c, nm, x + 130, cy - 10, FD(fz), locked ? '#8a8f98' : '#ffffff', 'left', 'rgba(0,0,0,0.6)', 3);
    const tl = def ? String(def.title || '') : '';
    const tz = fitSize(c, tl, 190, 12, 8, (z) => FB(z, 600));
    txt(c, tl, x + 130, cy + 14, FB(tz, 600), locked ? '#6b707a' : '#b9bec7', 'left');
    if (boss) {
      c.font = FD(11);
      const bw = c.measureText('FINAL BOSS').width + 16;
      slant(c, x + RUNG_W - bw - 12, y - 10, bw, 20, 6); c.fillStyle = COL.magenta; c.fill();
      txt(c, 'FINAL BOSS', x + RUNG_W - 12 - bw / 2 - 3, y, FD(11), '#fff', 'center');
    }
    if (beaten) {
      c.fillStyle = 'rgba(0,0,0,0.38)'; slant(c, x, y, RUNG_W, RUNG_H, 14); c.fill();
      const fresh = ladFromVictory && i === G.ladderIndex - 1;
      const st = fresh ? clamp((climbT - 1.1) / 0.25, 0, 1) : 1;
      if (st > 0) {
        const g = !!greened[i];
        stamp(c, g ? 'GREENED' : 'BEAT', x + RUNG_W - 66, cy, g ? COL.green : '#ff4d6d', lerp(2.6, 1, easeOutCubic(st)), st);
      }
    }
  }
  function drawLadder(c, G) {
    backdrop(c, G, 0.55);
    header(c, 'THE LADDER', 'BEAT ALL 20. THE TOP FLOOR HAS THE GOOD COUCH.');
    const L = ladderList();
    const idx = G.ladderIndex;
    c.save();
    c.beginPath(); c.rect(20, 100, 570, H - 100); c.clip();
    // rails
    [150, 520].forEach((rx) => {
      const g = c.createLinearGradient(rx - 9, 0, rx + 9, 0);
      g.addColorStop(0, '#2a2d33'); g.addColorStop(0.45, '#9aa0aa'); g.addColorStop(1, '#2a2d33');
      c.fillStyle = g; c.fillRect(rx - 9, 100, 18, H);
    });
    const topY = rungY(19) - 86;
    if (topY > 60) {
      c.fillStyle = 'rgba(13,15,20,0.9)'; c.fillRect(140, 100, 390, Math.max(0, topY - 60));
      crown(c, 335, topY - 4, 1.1);
      glow(c, 'THE TOP FLOOR', 335, topY + 36, 22, COL.gold, COL.orange, { blur: 10 });
    }
    for (let i = 0; i < L.length; i++) {
      const y = rungY(i);
      if (y < 40 || y > H + 60) continue;
      drawRung(c, G, L[i], i, y);
    }
    // the climbing mayor
    const pd = playerDef();
    const hop = climbLanded ? 0 : Math.abs(Math.sin(climbT * 9)) * 10;
    const cyy = LAD_CY - (climbPos - ladScroll) * RUNG_STEP - hop + Math.sin(G.t * 3) * 3;
    c.save();
    c.shadowColor = COL.blue; c.shadowBlur = 18;
    c.fillStyle = COL.blue; c.beginPath(); c.arc(80, cyy, 44, 0, TAU); c.fill();
    c.restore();
    c.save(); c.beginPath(); c.arc(80, cyy, 40, 0, TAU); c.clip();
    c.fillStyle = '#0b0c10'; c.fillRect(40, cyy - 40, 80, 80);
    if (pd) portraitAt(c, pd, 40, cyy - 40, 80, 1, false);
    c.restore();
    c.fillStyle = COL.blue; c.beginPath(); c.moveTo(124, cyy - 10); c.lineTo(142, cyy); c.lineTo(124, cyy + 10); c.closePath(); c.fill();
    chip(c, 'YOU', 56, cyy + 54, COL.blue, '#fff');
    c.restore();
    // fades
    const ft = c.createLinearGradient(0, 100, 0, 150);
    ft.addColorStop(0, 'rgba(8,9,13,0.9)'); ft.addColorStop(1, 'rgba(8,9,13,0)');
    c.fillStyle = ft; c.fillRect(20, 100, 570, 50);
    const fb = c.createLinearGradient(0, H - 60, 0, H);
    fb.addColorStop(0, 'rgba(8,9,13,0)'); fb.addColorStop(1, 'rgba(8,9,13,0.9)');
    c.fillStyle = fb; c.fillRect(20, H - 60, 570, 60);

    drawLadderInfo(c, G, L[idx] || G.opponent, idx);
    const ba = clamp((G.stateT - 0.2) / 0.3, 0, 1);
    menuItem(c, 640, 656, 260, 46, 'FIGHT ▶', true, ba, G, 22);
    addHit(640, 656, 260, 46, { act: () => callGame('toVersus') });
    menuItem(c, 920, 656, 150, 46, 'BACK', false, ba, G, 18);
    addHit(920, 656, 150, 46, { act: () => callGame('toTitle') });
    txt(c, 'ENTER — FIGHT   ESC — TITLE', 1086, 666, FB(12, 600), '#8a8f98', 'left');
  }
  function drawLadderInfo(c, G, def, idx) {
    const x0 = 630;
    const a = easeOutCubic(clamp(G.stateT / 0.4, 0, 1));
    c.save(); c.globalAlpha = a; c.translate((1 - a) * 60, 0);
    panel(c, 600, 100, 650, 540, { skew: 20, accent: def ? flagCols(def) : COL.c3 });
    if (!def) {
      txt(c, 'ROSTER NOT LOADED', 925, 360, FD(20), '#aeb4bd', 'center');
      c.restore();
      return;
    }
    // fighter preview
    const spg = c.createRadialGradient(1128, 600, 10, 1128, 520, 240);
    spg.addColorStop(0, rgba(flagCols(def)[0], 0.35)); spg.addColorStop(1, 'rgba(0,0,0,0)');
    c.fillStyle = spg; c.fillRect(980, 280, 270, 360);
    shadowEllipse(c, 1128, 628, 80, 12, 0.5);
    fighter(c, def, 'idle', 1128, 628, 1.2, -1, { shadow: false }, (G.t % 1));
    // quote
    if (def.quotes && def.quotes.intro) bubble(c, 1004, 112, 232, def.quotes.intro, { size: 14, tail: [1110, 300] });

    txt(c, 'RUNG ' + (idx + 1) + ' OF 20', x0, 134, FD(18), COL.orange, 'left');
    if (idx === 19) chip(c, 'FINAL BOSS', x0 + 196, 134, COL.magenta, '#fff');
    const nm = String(def.name || '').toUpperCase();
    const nfs = fitSize(c, nm, 360, 34, 14, FD);
    txt(c, nm, x0, 176, FD(nfs), '#ffffff', 'left', 'rgba(0,0,0,0.7)', 5);
    const tz = fitSize(c, String(def.title || ''), 360, 17, 10, (z) => FB(z, 600));
    txt(c, String(def.title || ''), x0, 210, FB(tz, 600), '#cfd3da', 'left');
    drawFlag(c, flagCols(def), x0, 230, 64, 24);
    txt(c, String(def.country || ''), x0 + 76, 243, FB(15, 600), '#aeb4bd', 'left');
    c.font = FBI(16);
    wrap(c, String(def.bio || ''), 360).slice(0, 3).forEach((ln, i) => txt(c, ln, x0, 284 + i * 22, FBI(16), '#e8e3d0', 'left'));
    txt(c, 'STYLE', x0, 366, FD(12), '#8a8f98', 'left');
    chip(c, String(def.style || 'balanced').toUpperCase(), x0 + 76, 366, styleCol(def.style));
    txt(c, 'THREAT', x0, 400, FD(12), '#8a8f98', 'left');
    const filled = Math.ceil((idx + 1) / 2);
    for (let k = 0; k < 10; k++) {
      const px = x0 + 80 + k * 28;
      slant(c, px, 393, 24, 14, 5);
      c.fillStyle = k < filled ? mix(COL.green, '#ff3b3b', k / 9) : 'rgba(255,255,255,0.08)'; c.fill();
      c.strokeStyle = 'rgba(255,255,255,0.25)'; c.lineWidth = 1; c.stroke();
    }
    const st = def.stats || {};
    [['HP', st.hp], ['POWER', st.power], ['SPEED', st.speed]].forEach((s, i) => {
      const y = 432 + i * 26;
      const v = typeof s[1] === 'number' ? s[1] : 1;
      txt(c, s[0], x0, y, FD(12), '#8a8f98', 'left');
      c.fillStyle = 'rgba(255,255,255,0.08)'; c.fillRect(x0 + 80, y - 6, 270, 12);
      const f = clamp((v - 0.7) / 0.7, 0.06, 1);
      const g = c.createLinearGradient(x0 + 80, 0, x0 + 350, 0);
      g.addColorStop(0, COL.blue); g.addColorStop(1, COL.magenta);
      c.fillStyle = g; c.fillRect(x0 + 80, y - 6, 270 * f, 12);
    });
    const sp = def.specials || [];
    const moves = [['U', sp[0] && sp[0].name], ['S+U', sp[1] && sp[1].name], ['I', def.super && def.super.name]];
    let y = 524;
    moves.forEach((m) => {
      if (!m[1]) return;
      const kw = keycap(c, m[0], x0, y, 22);
      const fz = fitSize(c, String(m[1]), 330 - kw, 15, 9, (z) => FB(z, 600));
      txt(c, String(m[1]), x0 + kw + 10, y, FB(fz, 600), '#e7e9ee', 'left');
      y += 30;
    });
    if (def.favorite) {
      itemIcon(c, def.favorite, x0 + 12, 616, 24);
      txt(c, 'FAVORITE STASH: ' + String(itemInfo(def.favorite).name).toUpperCase(), x0 + 30, 616, FD(11), COL.orange, 'left');
    }
    c.restore();
  }

  // ---------- VERSUS ----------
  function drawVersus(c, G) {
    const pd = playerDef(), od = G.opponent;
    const t = G.stateT;
    const a = easeOutCubic(clamp(t / 0.45, 0, 1));
    c.fillStyle = COL.night; c.fillRect(0, 0, W, H);
    const off = (1 - a) * 760;
    const halves = [
      { def: pd, poly: [[0, 0], [720, 0], [560, H], [0, H]], dx: -off, fx: 300, face: 1 },
      { def: od, poly: [[720, 0], [W, 0], [W, H], [560, H]], dx: off, fx: 980, face: -1 }
    ];
    halves.forEach((h, k) => {
      c.save(); c.translate(h.dx, 0);
      c.beginPath(); h.poly.forEach((p, i) => (i ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1]))); c.closePath(); c.clip();
      const bx = k === 0 ? 0 : 560;
      drawFlag(c, flagCols(h.def), bx, 0, 720, H);
      const g = c.createLinearGradient(0, 0, 0, H);
      g.addColorStop(0, 'rgba(8,9,13,0.55)'); g.addColorStop(0.6, 'rgba(8,9,13,0.7)'); g.addColorStop(1, 'rgba(8,9,13,0.92)');
      c.fillStyle = g; c.fillRect(bx, 0, 720, H);
      // speed lines
      c.strokeStyle = 'rgba(255,255,255,0.07)'; c.lineWidth = 3;
      for (let i = 0; i < 16; i++) {
        const ly = ((i * 53 + G.t * (k ? -420 : 420)) % (H + 80) + H + 80) % (H + 80) - 40;
        c.beginPath(); c.moveTo(bx, ly); c.lineTo(bx + 720, ly - 60); c.stroke();
      }
      const sp = c.createRadialGradient(h.fx, 560, 20, h.fx, 460, 360);
      sp.addColorStop(0, 'rgba(255,255,255,0.18)'); sp.addColorStop(1, 'rgba(255,255,255,0)');
      c.fillStyle = sp; c.fillRect(bx, 0, 720, H);
      shadowEllipse(c, h.fx, 650, 130, 18, 0.55);
      fighter(c, h.def, 'intro', h.fx, 650, 1.85, h.face, { shadow: false }, clamp(t / 1.6, 0, 1));
      c.restore();
    });
    // seam
    c.save();
    c.shadowColor = '#ffffff'; c.shadowBlur = 20;
    c.strokeStyle = '#ffffff'; c.lineWidth = 5 * a;
    c.beginPath(); c.moveTo(720, 0); c.lineTo(560, H); c.stroke();
    c.restore();
    // top banner
    const rung = 'RUNG ' + (G.ladderIndex + 1) + ' OF 20';
    slant(c, W / 2 - 170, 14, 340, 40, 14); c.fillStyle = 'rgba(13,15,20,0.9)'; c.fill();
    c.strokeStyle = COL.yellow; c.lineWidth = 2; c.stroke();
    txt(c, rung, W / 2, 35, FD(20), COL.yellow, 'center');
    // name plates
    const plate = (def, left) => {
      if (!def) return;
      const x = left ? -20 : 720, w = 580;
      c.save(); c.translate(left ? -off : off, 0);
      slant(c, x, 600, w, 84, 24);
      const g = c.createLinearGradient(x, 0, x + w, 0);
      const col = left ? COL.blue : flagCols(def)[0];
      g.addColorStop(left ? 0 : 1, rgba(col, 0.95)); g.addColorStop(left ? 1 : 0, 'rgba(13,15,20,0.95)');
      c.fillStyle = g; c.fill();
      c.strokeStyle = 'rgba(255,255,255,0.5)'; c.lineWidth = 2; c.stroke();
      const nm = String(def.name || '').toUpperCase();
      const fs = fitSize(c, nm, 500, 34, 14, FD);
      const tx = left ? 40 : W - 40;
      txt(c, nm, tx, 632, FD(fs), '#ffffff', left ? 'left' : 'right', 'rgba(0,0,0,0.7)', 5);
      const tz = fitSize(c, String(def.title || ''), 500, 16, 10, (z) => FB(z, 600));
      txt(c, String(def.title || ''), tx, 664, FB(tz, 600), '#e6e9ef', left ? 'left' : 'right');
      c.restore();
    };
    plate(pd, true); plate(od, false);
    // quotes
    const qa = clamp((t - 0.8) / 0.3, 0, 1);
    if (qa > 0) {
      if (pd && pd.quotes) bubble(c, 40, 72, 440, pd.quotes.intro, { alpha: qa, who: shortName(pd), accent: COL.blue, tail: [300, 220] });
      if (od && od.quotes) bubble(c, W - 480, 72, 440, od.quotes.intro, { alpha: qa, who: shortName(od), accent: flagCols(od)[0] === '#FFFFFF' ? COL.magenta : flagCols(od)[0], tail: [980, 220] });
    }
    // VS
    const vt = clamp((t - 0.4) / 0.3, 0, 1);
    if (vt > 0) {
      const s = lerp(3, 1, easeOutBack(vt));
      const pulse = 1 + Math.sin(G.t * 6) * 0.03;
      glow(c, 'VS', 640, 380, 150, COL.yellow, COL.magenta, { scale: s * pulse, blur: 40 });
    }
    const fl = t - 0.7;
    if (fl > 0 && fl < 0.18) { c.fillStyle = 'rgba(255,255,255,' + (0.6 * (1 - fl / 0.18)) + ')'; c.fillRect(0, 0, W, H); }
    // progress
    const pr = clamp(t / 3.2, 0, 1);
    c.fillStyle = 'rgba(0,0,0,0.6)'; c.fillRect(W / 2 - 150, 700, 300, 6);
    c.fillStyle = COL.green; c.fillRect(W / 2 - 150, 700, 300 * pr, 6);
    if (t > 0.6 && Math.sin(G.t * 6) > -0.3) txt(c, 'ENTER / TAP TO FIGHT', W / 2, 588, FD(14), '#ffffff', 'center', 'rgba(0,0,0,0.8)', 4);
  }

  // ---------- VICTORY ----------
  function drawVictory(c, G) {
    backdrop(c, G, 0.45);
    const od = G.opponent, pd = playerDef();
    const res = G.lastResult || {};
    const t = G.stateT;
    rays(c, 330, 420, 520, 18, G.t * 0.15, COL.gold, 0.28);
    drawWisps(c);
    shadowEllipse(c, 330, 690, 130, 18, 0.5);
    fighter(c, pd, 'victory', 330, 690, 1.75, 1, { shadow: false }, (G.t % 1.5) / 1.5);
    shadowEllipse(c, 1000, 690, 150, 16, 0.4);
    fighter(c, od, res.greenout ? 'greenout' : 'ko', 1000, 690, 1.25, -1, { green: res.greenout ? 0.6 : 0, shadow: false }, 1);
    const ya = clamp(t / 0.35, 0, 1);
    glow(c, 'YOU WIN', 640, 100, 104, COL.yellow, COL.orange, { scale: lerp(2.4, 1, easeOutBack(ya)), alpha: ya, blur: 30 });
    const badges = [];
    if (res.greenout) badges.push(['GREENOUT', COL.green]);
    if (res.spotless) badges.push(['SPOTLESS SESH', COL.magenta]);
    let bx = 640 - (badges.length - 1) * 130;
    badges.forEach((b, i) => {
      const bt = clamp((t - 0.45 - i * 0.25) / 0.22, 0, 1);
      if (bt > 0) {
        c.save(); c.translate(bx, 182); c.rotate(-0.06); c.scale(lerp(2.2, 1, easeOutCubic(bt)), lerp(2.2, 1, easeOutCubic(bt)));
        c.globalAlpha = bt;
        c.font = FD(22);
        const w = c.measureText(b[0]).width + 40;
        c.shadowColor = b[1]; c.shadowBlur = 18;
        slant(c, -w / 2, -22, w, 44, 12); c.fillStyle = 'rgba(10,11,15,0.9)'; c.fill();
        c.shadowBlur = 0; c.strokeStyle = b[1]; c.lineWidth = 3; c.stroke();
        txt(c, b[0], 0, 1, FD(22), b[1], 'center');
        c.restore();
      }
      bx += 260;
    });
    const qa = clamp((t - 0.6) / 0.3, 0, 1);
    if (pd && pd.quotes && pd.quotes.win) bubble(c, 460, 250, 420, pd.quotes.win, { alpha: qa, who: shortName(pd), accent: COL.blue, tail: [400, 300] });
    if (od && od.quotes && od.quotes.lose) bubble(c, 790, 400, 440, od.quotes.lose, { alpha: clamp((t - 0.9) / 0.3, 0, 1), who: shortName(od), accent: COL.magenta, tail: [990, 560] });
    // next preview
    const L = ladderList();
    const na = clamp((t - 1.0) / 0.3, 0, 1);
    c.save(); c.globalAlpha = na;
    panel(c, 470, 560, 340, 92, { skew: 16, accent: COL.yellow });
    if (G.ladderIndex >= 19) {
      crown(c, 520, 606, 0.8);
      txt(c, 'NEXT: THE CROWN', 556, 594, FD(20), COL.gold, 'left');
      txt(c, 'One more confirm to claim the mancave', 556, 622, FB(13, 600), '#cfd3da', 'left');
    } else {
      const nd = L[G.ladderIndex + 1];
      if (nd) portraitBox(c, nd, 490, 572, 68, 1, false, { stroke: COL.yellow });
      const nn = 'NEXT: ' + shortName(nd);
      txt(c, nn, 574, 596, FD(fitSize(c, nn, 220, 20, 11, FD)), '#ffffff', 'left');
      txt(c, 'RUNG ' + (G.ladderIndex + 2) + ' OF 20', 574, 624, FB(13, 600), COL.orange, 'left');
    }
    c.restore();
    if (t > 0.9 && Math.sin(G.t * 6) > -0.3) txt(c, 'ENTER / TAP — KEEP CLIMBING', 640, 680, FD(15), '#ffffff', 'center', 'rgba(0,0,0,0.8)', 4);
  }

  // ---------- DEFEAT ----------
  const DEFEAT_ITEMS = [
    { label: 'RUN IT BACK', fn: () => callGame('retry') },
    { label: 'BACK TO LADDER', fn: () => callGame('toLadder') },
    { label: 'TITLE', fn: () => callGame('toTitle') }
  ];
  function drawDefeat(c, G) {
    backdrop(c, G, 0.55);
    c.fillStyle = 'rgba(120,0,40,0.18)'; c.fillRect(0, 0, W, H);
    const od = G.opponent, pd = playerDef();
    const t = G.stateT;
    shadowEllipse(c, 960, 682, 130, 18, 0.5);
    fighter(c, od, 'victory', 960, 682, 1.7, -1, { shadow: false }, (G.t % 1.5) / 1.5);
    shadowEllipse(c, 330, 682, 150, 14, 0.4);
    fighter(c, pd, 'ko', 330, 682, 1.35, 1, { shadow: false, alpha: 0.95 }, 1);
    const ha = clamp(t / 0.35, 0, 1);
    glow(c, 'YOU GOT SMOKED', 640, 86, 80, COL.red, COL.magenta, { scale: lerp(2, 1, easeOutBack(ha)), alpha: ha, blur: 26 });
    if (od) txt(c, String(od.name || '').toUpperCase() + ' HOLDS RUNG ' + (G.ladderIndex + 1), 640, 146, FD(16), '#e6e9ef', 'center', 'rgba(0,0,0,0.7)', 4);
    if (od && od.quotes && od.quotes.win) bubble(c, 700, 182, 520, od.quotes.win, { alpha: clamp((t - 0.4) / 0.3, 0, 1), who: shortName(od), accent: COL.magenta, tail: [940, 300] });
    if (defeatSel > 2) defeatSel = 0;
    DEFEAT_ITEMS.forEach((it, i) => {
      const y = 290 + i * 66;
      const a = easeOutCubic(clamp((t - 0.3 - i * 0.08) / 0.3, 0, 1));
      menuItem(c, 110 - (1 - a) * 80, y, 400, 52, it.label, i === defeatSel, a, G);
      addHit(110, y, 400, 52, { select: () => { if (defeatSel !== i) { defeatSel = i; play('select'); } }, act: it.fn, hover: true });
    });
  }

  // ---------- CHAMPION ----------
  function drawChampion(c, G) {
    backdrop(c, G, 0.4);
    const t = G.stateT;
    rays(c, 640, 380, 760, 24, G.t * 0.12, COL.gold, 0.35);
    drawWisps(c);
    const L = ladderList();
    // greened-out leaders, two rows each side, back row first
    for (let row = 0; row < 2; row++) {
      for (let k = 0; k < 20; k++) {
        const def = L[k];
        if (!def) continue;
        const left = k < 10, j = k % 10;
        if ((j < 5 ? 0 : 1) !== row) continue;
        const col = j % 5;
        const off = 70 + col * 104 + row * 46;
        const x = left ? off : W - off;
        const y = row === 0 ? 520 : 662;
        const sc = row === 0 ? 0.42 : 0.5;
        fighter(c, def, 'greenout', x, y, sc, left ? 1 : -1, { green: 0.5, shadow: true }, 1);
      }
    }
    const pa = easeOutCubic(clamp(t / 0.6, 0, 1));
    shadowEllipse(c, 640, 662, 140, 18, 0.5);
    fighter(c, playerDef(), 'victory', 640, 662 + (1 - pa) * 40, 1.7, 1, { alpha: pa, shadow: false }, (G.t % 1.5) / 1.5);
    crown(c, 640, 662 - 1.7 * 230 - 30 + Math.sin(G.t * 3) * 5, 1.2);
    drawConfetti(c);
    const ta = clamp(t / 0.4, 0, 1);
    glow(c, 'MAYOR OF THE MANCAVE', 640, 74, 58, COL.gold, COL.orange, { scale: lerp(2, 1, easeOutBack(ta)), alpha: ta, blur: 24 });
    txt(c, 'ALL 20 LEADERS GREENED OUT. THE LADDER IS YOURS.', 640, 128, FD(18), '#ffffff', 'center', 'rgba(0,0,0,0.8)', 5);
    if (t > 2 && Math.sin(G.t * 5) > -0.3) txt(c, 'ENTER / TAP — BACK TO TITLE', 640, 162, FD(14), COL.green, 'center', 'rgba(0,0,0,0.8)', 4);
    txt(c, 'HIGH OFFICE — a parody fighting game. No leaders were harmed; they are all just napping.', 640, H - 10, FB(12, 600), 'rgba(230,233,239,0.75)', 'center', 'rgba(0,0,0,0.7)', 3);
  }

  // ---------- HUD ----------
  function healthBar(c, x, y, w, h, sk, frac, trail, G) {
    slant(c, x - 4, y - 4, w + 8, h + 8, sk + 2); c.fillStyle = '#0b0c10'; c.fill();
    c.save();
    slant(c, x, y, w, h, sk); c.fillStyle = '#2a0c12'; c.fill(); c.clip();
    const fx = x + w * (1 - frac), tx = x + w * (1 - trail);
    if (trail > frac) { c.fillStyle = '#fff0b3'; c.fillRect(tx, y, fx - tx, h); }
    const low = frac < 0.25;
    const g = c.createLinearGradient(0, y, 0, y + h);
    if (low) {
      const p = 0.5 + 0.5 * Math.sin(G.t * 10);
      g.addColorStop(0, mix('#ffb37a', '#ff8a5c', p)); g.addColorStop(1, mix('#d83a1c', '#a3160a', p));
    } else {
      g.addColorStop(0, '#fff27a'); g.addColorStop(0.5, COL.yellow); g.addColorStop(1, '#c98d00');
    }
    c.fillStyle = g; c.fillRect(fx, y, x + w - fx + sk, h);
    c.fillStyle = 'rgba(255,255,255,0.22)'; c.fillRect(x, y + 3, w, h * 0.26);
    c.fillStyle = 'rgba(0,0,0,0.22)';
    for (let k = 1; k < 10; k++) c.fillRect(x + (w * k) / 10 - 1, y, 2, h);
    c.restore();
    slant(c, x, y, w, h, sk); c.strokeStyle = 'rgba(255,255,255,0.7)'; c.lineWidth = 2; c.stroke();
  }
  function highGauge(c, x, y, w, h, high, G) {
    const v = clamp((high || 0) / 100, 0, 1);
    slant(c, x - 2, y - 2, w + 4, h + 4, 7); c.fillStyle = '#0b0c10'; c.fill();
    c.save(); slant(c, x, y, w, h, 6); c.clip();
    c.fillStyle = 'rgba(255,59,59,0.22)'; c.fillRect(x + w * 0.85, y, w * 0.15, h);
    let col;
    if (v >= 0.85) col = mix(COL.green, '#ff3b3b', 0.5 + 0.5 * Math.sin(G.t * 16));
    else if (v >= 0.7) col = mix(COL.green, COL.orange, (v - 0.7) / 0.15);
    else col = COL.green;
    c.fillStyle = col; c.fillRect(x, y, w * v, h);
    c.fillStyle = 'rgba(255,255,255,0.25)'; c.fillRect(x, y + 1, w * v, h * 0.3);
    c.restore();
    slant(c, x, y, w, h, 6); c.strokeStyle = v >= 0.85 ? '#ff8080' : 'rgba(255,255,255,0.45)'; c.lineWidth = 1.5; c.stroke();
  }
  function meterBar(c, x, y, w, h, sk, v, G) {
    const full = v >= 1;
    if (full) {
      c.save(); c.shadowColor = Math.sin(G.t * 8) > 0 ? COL.magenta : COL.green; c.shadowBlur = 20 + 10 * Math.sin(G.t * 6);
      slant(c, x, y, w, h, sk); c.fillStyle = COL.magenta; c.fill(); c.restore();
    }
    slant(c, x - 3, y - 3, w + 6, h + 6, sk + 2); c.fillStyle = '#0b0c10'; c.fill();
    c.save(); slant(c, x, y, w, h, sk); c.clip();
    c.fillStyle = 'rgba(255,255,255,0.05)'; c.fillRect(x, y, w, h);
    const g = c.createLinearGradient(x, 0, x + w, 0);
    g.addColorStop(0, COL.green); g.addColorStop(1, COL.magenta);
    c.fillStyle = g; c.fillRect(x, y, w * v + (full ? sk : 0), h);
    if (full) {
      const sx = x + ((G.t * 420) % (w + 200)) - 100;
      c.fillStyle = 'rgba(255,255,255,0.4)';
      c.beginPath(); c.moveTo(sx, y); c.lineTo(sx + 30, y); c.lineTo(sx + 10, y + h); c.lineTo(sx - 20, y + h); c.closePath(); c.fill();
    }
    c.fillStyle = 'rgba(0,0,0,0.35)';
    for (let k = 1; k < 4; k++) c.fillRect(x + (w * k) / 4 - 1, y, 2, h);
    c.fillStyle = 'rgba(255,255,255,0.2)'; c.fillRect(x, y + 2, w, h * 0.25);
    c.restore();
    slant(c, x, y, w, h, sk); c.strokeStyle = full ? '#ffffff' : 'rgba(255,255,255,0.5)'; c.lineWidth = 2; c.stroke();
  }
  function num() { for (let i = 0; i < arguments.length; i++) if (typeof arguments[i] === 'number' && isFinite(arguments[i])) return arguments[i]; return null; }
  function buffList(f) {
    const b = f && f.buffs;
    if (!Array.isArray(b)) return [];
    const out = [];
    for (const x of b) {
      if (!x) continue;
      if (typeof x === 'string') { out.push({ id: x, frac: 1 }); continue; }
      const id = x.id || x.item || x.type || x.name;
      if (!id) continue;
      const el = num(x.t, x.time);
      const tot = num(x.dur, x.duration, x.max, x.total, x.len);
      out.push({ id: String(id), frac: x.match ? 1 : (el != null && tot ? clamp(1 - el / tot, 0, 1) : 1) }); // ring = time left
    }
    return out.slice(0, 6);
  }
  function sideHUD(c, G, f, side) {
    const h = hud[side];
    const mir = side === 'e';
    const def = f.def || null;
    const X = (x) => (mir ? W - x : x);
    const al = mir ? 'right' : 'left';
    // ----- mirrored shapes -----
    c.save();
    if (mir) { c.translate(W, 0); c.scale(-1, 1); }
    slant(c, 12, 10, 110, 106, 12); c.fillStyle = '#0b0c10'; c.fill();
    c.save(); slant(c, 16, 14, 102, 98, 10); c.clip();
    if (def) {
      c.globalAlpha = 0.45; drawFlag(c, flagCols(def), 10, 14, 110, 98); c.globalAlpha = 1;
      portraitAt(c, def, 16, 14, 100, 1, false);
    }
    if (h.flash > 0) { c.fillStyle = 'rgba(255,255,255,' + (h.flash * 0.7) + ')'; c.fillRect(10, 10, 112, 104); }
    if (f.stunT > 0 && G.fightPhase === 'fight') { c.fillStyle = 'rgba(57,255,106,' + (0.25 + 0.15 * Math.sin(G.t * 10)) + ')'; c.fillRect(10, 10, 112, 104); }
    c.restore();
    slant(c, 16, 14, 102, 98, 10); c.strokeStyle = def ? flagCols(def)[0] : '#fff'; c.lineWidth = 3; c.stroke();
    healthBar(c, 126, 24, 460, 36, 16, h.shown, h.trail, G);
    highGauge(c, 136, 68, 250, 11, f.high || 0, G);
    const wins = (G.wins && G.wins[side]) || 0;
    for (let k = 0; k < 2; k++) {
      const px = 566 - k * 26, py = 80;
      c.beginPath(); c.arc(px, py, 8, 0, TAU);
      if (wins > k) {
        c.save(); c.shadowColor = COL.green; c.shadowBlur = 12; c.fillStyle = COL.green; c.fill(); c.restore();
      } else { c.fillStyle = 'rgba(10,11,15,0.85)'; c.fill(); }
      c.strokeStyle = 'rgba(255,255,255,0.7)'; c.lineWidth = 2; c.stroke();
    }
    meterBar(c, 36, 668, 400, 22, 12, clamp((f.meter || 0) / 100, 0, 1), G);
    c.restore();
    // ----- screen-space text -----
    if (def) drawFlag(c, flagCols(def), mir ? W - 126 - 34 : 126, 90, 34, 18);
    const nm = shortName(def);
    txt(c, nm, X(170), 99, FD(fitSize(c, nm, 300, 22, 12, FD)), '#ffffff', al, 'rgba(0,0,0,0.85)', 5);
    const hv = f.high || 0;
    txt(c, 'HIGH', X(394), 74, FD(11), hv >= 85 ? '#ff8080' : COL.green, al, 'rgba(0,0,0,0.8)', 3);
    if (hv >= 85 && Math.sin(G.t * 12) > 0) txt(c, 'TOO HIGH!', X(440), 74, FD(11), '#ff5a5a', al, 'rgba(0,0,0,0.8)', 3);
    const full = (f.meter || 0) >= 100;
    txt(c, 'CONTACT HIGH', X(48), 652, FD(14), full ? COL.magenta : '#e6e9ef', al, 'rgba(0,0,0,0.85)', 4);
    if (full && Math.sin(G.t * 8) > -0.4) {
      txt(c, side === 'p' ? 'READY! PRESS I' : 'READY!', X(436), 652, FD(14), COL.green, mir ? 'left' : 'right', 'rgba(0,0,0,0.85)', 4);
    }
    // buffs
    const bl = buffList(f);
    bl.forEach((b, k) => {
      const bx = X(146 + k * 40), by = 138;
      c.save();
      c.fillStyle = 'rgba(10,11,15,0.75)'; c.beginPath(); c.arc(bx, by, 17, 0, TAU); c.fill();
      c.strokeStyle = rgba(itemInfo(b.id).color, 0.9); c.lineWidth = 3;
      c.beginPath(); c.arc(bx, by, 17, -Math.PI / 2, -Math.PI / 2 + TAU * b.frac); c.stroke();
      c.restore();
      itemIcon(c, b.id, bx, by, 24);
    });
  }
  function comboHUD(c, G, side) {
    const h = hud[side];
    if (h.comboShow <= 0 || h.combo < 2) return;
    const a = clamp(h.comboShow / 0.3, 0, 1);
    const s = 1 + h.comboPop * 0.5;
    const x = side === 'p' ? 60 : W - 60;
    const al = side === 'p' ? 'left' : 'right';
    glow(c, h.combo + ' HITS', x, 250, 54, COL.yellow, COL.magenta, { align: al, scale: s, alpha: a, blur: 16 });
    c.save(); c.globalAlpha = a;
    txt(c, 'COMBO', x + (side === 'p' ? 6 : -6), 292, FD(16), '#ffffff', al, 'rgba(0,0,0,0.8)', 4);
    c.restore();
  }
  function timerHUD(c, G) {
    const t = Math.ceil(Math.max(0, G.timer || 0));
    c.beginPath();
    c.moveTo(606, 12); c.lineTo(674, 12); c.lineTo(692, 55); c.lineTo(674, 98); c.lineTo(606, 98); c.lineTo(588, 55); c.closePath();
    const g = c.createLinearGradient(0, 12, 0, 98);
    g.addColorStop(0, '#2b2f37'); g.addColorStop(1, '#0b0c10');
    c.fillStyle = g; c.fill();
    c.strokeStyle = COL.yellow; c.lineWidth = 2.5; c.stroke();
    const low = t <= 10 && G.fightPhase === 'fight';
    const col = low ? (Math.sin(G.t * 10) > 0 ? '#ff4d4d' : '#ffffff') : '#ffffff';
    txt(c, String(t), 640, 58, FD(44), col, 'center', '#000000', 6);
    txt(c, 'ROUND ' + (G.round || 1), 640, 114, FD(13), COL.orange, 'center', 'rgba(0,0,0,0.85)', 4);
  }
  function seqProgress(G) {
    const I = inp();
    if (!I || !Array.isArray(I.history)) return 0;
    const seq = ['down', 'down', 'stash'];
    const start = G.t - G.phaseT - 0.05;
    let k = 0;
    for (const e of I.history) {
      if (!e || e.t < start) continue;
      if (e.a === seq[k]) { k++; if (k >= 3) break; }
    }
    return k;
  }
  function finishPrompt(c, G) {
    const t = G.phaseT || 0;
    const pulse = 0.5 + 0.5 * Math.sin(G.t * 10);
    const vg = c.createRadialGradient(W / 2, H / 2, H * 0.3, W / 2, H / 2, H);
    vg.addColorStop(0, 'rgba(57,255,106,0)'); vg.addColorStop(1, 'rgba(57,255,106,' + (0.12 + pulse * 0.1) + ')');
    c.fillStyle = vg; c.fillRect(0, 0, W, H);
    const pop = t < 0.3 ? (1 - t / 0.3) * 1.2 : 0;
    glow(c, "SMOKE 'EM OUT!", 640, 228, 84, COL.green, COL.magenta, { scale: 1 + pulse * 0.06 + pop, blur: 24 });
    const k = seqProgress(G);
    ['down', 'down', 'E'].forEach((lab, i) => arrowCap(c, 640 + (i - 1) * 112, 340, 84, i < k, lab));
    const frac = clamp(1 - t / 4.2, 0, 1);
    const bw = 520, bx = 640 - bw / 2, by = 404;
    c.fillStyle = 'rgba(10,11,15,0.85)'; rr(c, bx - 4, by - 4, bw + 8, 22, 11); c.fill();
    c.fillStyle = frac < 0.3 ? (pulse > 0.5 ? '#ff3b3b' : COL.orange) : COL.green;
    rr(c, 640 - (bw * frac) / 2, by, Math.max(2, bw * frac), 14, 7); c.fill();
    txt(c, 'PRESS  ↓  ↓  E  BEFORE THE TIMER BURNS OUT', 640, 446, FB(16, 800), '#ffffff', 'center', 'rgba(0,0,0,0.85)', 4);
  }
  const PAUSE_ITEMS = [
    { label: 'RESUME', fn: () => callGame('togglePause') },
    { label: 'QUIT TO LADDER', fn: () => callGame('quitFight') }
  ];
  function drawPause(c, G) {
    c.fillStyle = 'rgba(5,6,10,0.74)'; c.fillRect(0, 0, W, H);
    panel(c, 380, 170, 520, 400, { skew: 22, accent: [COL.green, COL.magenta, COL.yellow] });
    glow(c, 'PAUSED', 640, 236, 70, COL.yellow, COL.orange, { blur: 20 });
    PAUSE_ITEMS.forEach((it, i) => {
      const y = 300 + i * 66;
      menuItem(c, 450, y, 380, 52, it.label, i === pauseSel, 1, G);
      addHit(450, y, 380, 52, { select: () => { if (pauseSel !== i) { pauseSel = i; play('select'); } }, act: it.fn, hover: true });
    });
    txt(c, 'J PUNCH  K KICK  L BLOCK  U SPECIAL  I SUPER  E STASH  O THROW', 640, 450, FB(14, 600), '#cfd3da', 'center');
    txt(c, 'TAP L = PARRY  •  HOLD J = HAYMAKER  •  →→ K = SLIDE  •  ↑↑ = DOUBLE JUMP', 640, 470, FB(13, 600), '#ffb347', 'center');
    txt(c, 'FINISHER: ↓ ↓ E AFTER THE DECIDING ROUND', 640, 488, FB(14, 600), COL.green, 'center');
    txt(c, 'TAB — MOVE LIST & TAGGED STRINGS', 640, 509, FB(13, 600), COL.yellow, 'center');
    txt(c, 'ESC / P — RESUME   •   M — SOUND ' + (A.muted ? 'OFF' : 'ON'), 640, 530, FB(13, 600), '#8a8f98', 'center');
  }

  function drawHUD(c, G) {
    GS = G;
    hits.length = 0;
    c.save();
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.globalAlpha = 1; c.globalCompositeOperation = 'source-over'; c.shadowBlur = 0;
    const p = G.player, e = G.enemy;
    try {
      if (p) sideHUD(c, G, p, 'p');
      if (e) sideHUD(c, G, e, 'e');
      timerHUD(c, G);
      comboHUD(c, G, 'p'); comboHUD(c, G, 'e');
      if (G.fightPhase === 'finishPrompt') finishPrompt(c, G);
      drawAnn(c);
      if (G.paused) drawPause(c, G);
      drawToast(c);
      drawWipe(c, G);
    } catch (err) { logOnce('drawHUD', err); }
    c.restore();
  }

  function drawScreen(c, G) {
    GS = G;
    hits.length = 0;
    c.save();
    try {
      switch (G.state) {
        case 'title': drawTitle(c, G); break;
        case 'howto': drawHowTo(c, G); break;
        case 'roster': drawRoster(c, G); break;
        case 'ladder': drawLadder(c, G); break;
        case 'versus': drawVersus(c, G); break;
        case 'victory': drawVictory(c, G); break;
        case 'defeat': drawDefeat(c, G); break;
        case 'champion': drawChampion(c, G); break;
        default: backdrop(c, G, 0.5); break;
      }
    } catch (err) {
      logOnce('screen:' + G.state, err);
      c.restore(); c.save();
      c.fillStyle = COL.night; c.fillRect(0, 0, W, H);
      txt(c, 'HIGH OFFICE', W / 2, H / 2 - 20, FD(40), COL.green, 'center');
      txt(c, 'Press Enter to continue', W / 2, H / 2 + 24, FB(18), '#cccccc', 'center');
    }
    c.restore();
    c.save();
    try {
      if (G.state !== 'versus') drawMuteHint(c);
      drawAnn(c);
      drawToast(c);
      drawWipe(c, G);
    } catch (err) { logOnce('screenChrome', err); }
    c.restore();
  }

  // ---------- state enter / update ----------
  function onEnter(st, prev, G) {
    if (prev === 'fight' && st !== 'fight') { ann.cur = null; ann.queue.length = 0; }
    switch (st) {
      case 'title': titleSel = 0; break;
      case 'howto': howPage = 0; break;
      case 'roster': rosterSel = 0; break;
      case 'ladder': {
        const idx = G.ladderIndex || 0;
        ladFromVictory = prev === 'victory' && idx > 0;
        climbFrom = ladFromVictory ? idx - 1 : idx;
        climbPos = climbFrom; climbT = 0; climbLanded = !ladFromVictory;
        ladScroll = clamp(climbFrom, SCROLL_MIN, SCROLL_MAX);
        break;
      }
      case 'versus': versusDone = false; break;
      case 'fight': hud.p = mkSide(); hud.e = mkSide(); pauseT = 0; pauseSel = 0; break;
      case 'victory':
        flowDone = false;
        if (G.lastResult && G.lastResult.greenout) { greened[G.ladderIndex] = 1; saveGreened(); }
        break;
      case 'defeat': defeatSel = 0; break;
      case 'champion':
        flowDone = false; confetti.length = 0; spawnConfetti(140, false);
        play('cheer');
        break;
    }
  }
  function updateHUD(dt, G) {
    ['p', 'e'].forEach((side) => {
      const f = side === 'p' ? G.player : G.enemy;
      const h = hud[side];
      if (!f) return;
      const mx = f.maxHp > 0 ? f.maxHp : 1000;
      const frac = clamp((f.hp || 0) / mx, 0, 1);
      if (!h.init) { h.init = true; h.shown = frac; h.trail = frac; h.hold = 0; }
      if (frac < h.shown - 0.0001) { h.hold = 0.6; h.flash = 1; }
      h.shown = frac;
      if (frac >= h.trail) h.trail = frac;
      else if (h.hold > 0) h.hold -= dt;
      else h.trail = Math.max(frac, h.trail - dt * 0.5);
      h.flash = Math.max(0, h.flash - dt * 4);
      const cb = f.combo || 0;
      if (cb >= 2) {
        if (cb !== h.combo) h.comboPop = 1;
        h.combo = cb; h.comboShow = 1.1;
      } else h.comboShow = Math.max(0, h.comboShow - dt);
      h.comboPop = Math.max(0, h.comboPop - dt * 4);
    });
  }
  function update(dt, G) {
    GS = G;
    if (G.FONT_DISPLAY) FONT_D = G.FONT_DISPLAY;
    if (G.FONT_BODY) FONT_B = G.FONT_BODY;
    if (G.state !== prevState) {
      const pr = prevState;
      prevState = G.state;
      try { onEnter(G.state, pr, G); } catch (e) { logOnce('onEnter', e); }
    }
    muteToastT = Math.max(0, muteToastT - dt);
    if (!G.paused) tickAnn(dt, G);
    if (G.state !== 'fight') updateWisps(dt, G);
    if (confetti.length) updateConfetti(dt, G.state === 'champion');
    updateTouch(G);

    let conf = pressed('confirm');
    const back = pressed('back');
    if (swallowConfirm) { conf = false; swallowConfirm = false; }
    const ph = pendingHit;
    pendingHit = null;
    if (ph && ph.act) {
      const okState = G.state !== 'fight' || G.paused;
      if (okState) { play('confirm'); ph.act(); return; }
    }

    switch (G.state) {
      case 'title': {
        const items = titleItems(G);
        if (titleSel >= items.length) titleSel = 0;
        if (pressed('up')) { titleSel = (titleSel + items.length - 1) % items.length; play('select'); }
        if (pressed('down')) { titleSel = (titleSel + 1) % items.length; play('select'); }
        if (items[titleSel].cycle && (pressed('left') || pressed('right'))) { items[titleSel].cycle(pressed('left') ? -1 : 1); play('select'); }
        else if (conf && G.stateT > 0.2) { play('confirm'); items[titleSel].fn(); }
        break;
      }
      case 'howto':
        if (pressed('left')) { howPage = (howPage + HOW_PAGES.length - 1) % HOW_PAGES.length; play('select'); }
        if (pressed('right')) { howPage = (howPage + 1) % HOW_PAGES.length; play('select'); }
        if ((conf || back) && G.stateT > 0.2) { play('back'); callGame('toTitle'); }
        break;
      case 'roster': {
        const n = 21;
        if (pressed('left')) { rosterSel = (rosterSel + n - 1) % n; play('select'); }
        if (pressed('right')) { rosterSel = (rosterSel + 1) % n; play('select'); }
        if (pressed('up') && rosterSel - 7 >= 0) { rosterSel -= 7; play('select'); }
        if (pressed('down') && rosterSel + 7 < n) { rosterSel += 7; play('select'); }
        if (back && G.stateT > 0.2) { play('back'); callGame('toTitle'); }
        break;
      }
      case 'ladder': {
        const idx = G.ladderIndex || 0;
        climbT += dt;
        const k = easeInOut(clamp((climbT - 0.35) / 0.9, 0, 1));
        climbPos = lerp(climbFrom, idx, k);
        if (!climbLanded && k >= 1) { climbLanded = true; play('land'); }
        ladScroll += (clamp(climbPos, SCROLL_MIN, SCROLL_MAX) - ladScroll) * Math.min(1, dt * 8);
        if (conf && G.stateT > 0.3) { play('confirm'); callGame('toVersus'); }
        else if (back && G.stateT > 0.2) { play('back'); callGame('toTitle'); }
        break;
      }
      case 'versus':
        if (!versusDone && (G.stateT > 3.2 || (conf && G.stateT > 0.5))) {
          versusDone = true; hud.p = mkSide(); hud.e = mkSide();
          callGame('startFight');
        }
        else if (!versusDone && back && G.stateT > 0.2) { play('back'); callGame('toLadder'); }
        break;
      case 'victory':
        if (!flowDone && conf && G.stateT > 0.9) { flowDone = true; play('confirm'); callGame('afterVictory'); }
        break;
      case 'defeat':
        if (pressed('up')) { defeatSel = (defeatSel + 2) % 3; play('select'); }
        if (pressed('down')) { defeatSel = (defeatSel + 1) % 3; play('select'); }
        if (conf && G.stateT > 0.6) { play('confirm'); DEFEAT_ITEMS[defeatSel].fn(); }
        else if (back && G.stateT > 0.6) { play('back'); callGame('toLadder'); }
        break;
      case 'champion':
        if (!flowDone && conf && G.stateT > 2) { flowDone = true; play('confirm'); callGame('toTitle'); }
        break;
      case 'fight':
        if (G.paused) {
          if (pauseT === 0) pauseSel = 0;
          pauseT += dt;
          if (pressed('up') || pressed('down')) { pauseSel = 1 - pauseSel; play('select'); }
          if (conf && pauseT > 0.15 && !pressed('pause')) PAUSE_ITEMS[pauseSel].fn();
        } else {
          pauseT = 0;
          updateHUD(dt, G);
        }
        break;
    }
  }

  // ---------- touch controls ----------
  let touchMode = false, touchRoot = null, touchShown = false;
  try { touchMode = !!(window.matchMedia && window.matchMedia('(pointer: coarse)').matches); } catch (e) { touchMode = false; }
  const TOUCH_ACTIONS = ['left', 'right', 'up', 'down', 'punch', 'kick', 'block', 'special', 'super', 'stash', 'throw', 'moves', 'pause'];
  function setV(a, on) { const I = inp(); if (I && typeof I.setVirtual === 'function') { try { I.setVirtual(a, on); } catch (e) { /* */ } } }
  function bindBtn(el, action) {
    const on = (e) => { if (e.cancelable) e.preventDefault(); e.stopPropagation(); unlockAudio(); el.classList.add('on'); setV(action, true); };
    const off = () => { el.classList.remove('on'); setV(action, false); };
    el.addEventListener('pointerdown', on);
    el.addEventListener('pointerup', off);
    el.addEventListener('pointercancel', off);
    el.addEventListener('pointerleave', off);
    el.addEventListener('contextmenu', (e) => e.preventDefault());
  }
  function buildTouch() {
    if (touchRoot) return;
    const host = document.getElementById('touch');
    if (!host) return;
    const st = document.createElement('style');
    st.textContent =
      '.ho-touch{position:absolute;inset:0;pointer-events:none;}' +
      '.ho-btn{position:absolute;aspect-ratio:1/1;pointer-events:auto;touch-action:none;user-select:none;-webkit-user-select:none;' +
      '-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;border-radius:50%;background:rgba(13,15,20,.42);' +
      'border:2px solid rgba(255,255,255,.35);color:#fff;display:flex;flex-direction:column;align-items:center;justify-content:center;' +
      'font:800 clamp(12px,2.2vw,26px)/1 Rubik,Arial,sans-serif;box-shadow:0 0 12px rgba(0,0,0,.4);box-sizing:border-box;}' +
      '.ho-btn span{font-size:clamp(7px,.9vw,11px);font-weight:600;opacity:.85;margin-top:2px;letter-spacing:.05em}' +
      '.ho-btn.dp{border-radius:22%;}' +
      '.ho-btn.on{background:rgba(57,255,106,.45);border-color:#39ff6a;}' +
      '.ho-btn.sup{border-color:rgba(255,43,214,.75)}' +
      '.ho-btn.st{border-color:rgba(255,179,71,.75)}' +
      '.ho-btn.pz{border-radius:18%;font-size:clamp(10px,1.4vw,16px)}';
    document.head.appendChild(st);
    touchRoot = document.createElement('div');
    touchRoot.className = 'ho-touch';
    touchRoot.style.display = 'none';
    const mkBtn = (action, label, sub, css, cls) => {
      const b = document.createElement('div');
      b.className = 'ho-btn ' + (cls || '');
      b.style.cssText = css;
      const s1 = document.createElement('b'); s1.textContent = label; b.appendChild(s1);
      if (sub) { const s2 = document.createElement('span'); s2.textContent = sub; b.appendChild(s2); }
      bindBtn(b, action);
      touchRoot.appendChild(b);
    };
    const S = 'width:7.4%;';
    mkBtn('up', '▲', '', S + 'left:9.6%;bottom:27%;', 'dp');
    mkBtn('down', '▼', '', S + 'left:9.6%;bottom:4%;', 'dp');
    mkBtn('left', '◀', '', S + 'left:2%;bottom:15.5%;', 'dp');
    mkBtn('right', '▶', '', S + 'left:17.2%;bottom:15.5%;', 'dp');
    mkBtn('punch', 'J', 'PUNCH', S + 'right:19%;bottom:4%;', 'ab');
    mkBtn('kick', 'K', 'KICK', S + 'right:10.5%;bottom:4%;', 'ab');
    mkBtn('block', 'L', 'BLOCK', S + 'right:2%;bottom:4%;', 'ab');
    mkBtn('special', 'U', 'SPECIAL', S + 'right:19%;bottom:20%;', 'ab');
    mkBtn('super', 'I', 'SUPER', S + 'right:10.5%;bottom:20%;', 'ab sup');
    mkBtn('stash', 'E', 'STASH', S + 'right:2%;bottom:20%;', 'ab st');
    mkBtn('throw', 'O', 'THROW', S + 'right:27.5%;bottom:4%;', 'ab');
    mkBtn('moves', '≡', 'MOVES', 'width:4.6%;left:56%;top:17%;', 'pz');
    mkBtn('pause', 'II', '', 'width:4.6%;left:50%;top:17%;transform:translateX(-50%);', 'pz');
    host.appendChild(touchRoot);
  }
  function updateTouch(G) {
    if (touchMode && !touchRoot) { try { buildTouch(); } catch (e) { logOnce('buildTouch', e); } }
    const show = !!(touchMode && touchRoot && G.state === 'fight' && !G.paused);
    if (show !== touchShown) {
      touchShown = show;
      if (touchRoot) touchRoot.style.display = show ? 'block' : 'none';
      if (!show) {
        TOUCH_ACTIONS.forEach((a) => setV(a, false));
        if (touchRoot) Array.prototype.forEach.call(touchRoot.querySelectorAll('.on'), (el) => el.classList.remove('on'));
      }
    }
  }
  try { window.addEventListener('touchstart', () => { touchMode = true; }, { passive: true, capture: true }); } catch (e) { /* */ }

  // ======================================================================
  // AUDIO — WebAudio synthesis only. Context created on first user gesture.
  // ======================================================================
  const A = { ctx: null, master: null, sfxBus: null, musicBus: null, noise: null, muted: false, failed: false, last: {} };
  const MASTER = 0.6;
  try { A.muted = localStorage.getItem('highoffice.mute') === '1'; } catch (e) { /* */ }
  function defaultTrack() {
    const G = GS || window.G;
    if (!G) return 'menu';
    if (G.state === 'fight') return (G.ladderIndex || 0) >= 17 ? 'boss' : 'fight';
    if (G.state === 'victory' || G.state === 'champion') return 'victory';
    return 'menu';
  }
  function unlockAudio() {
    if (A.failed) return;
    if (A.ctx) {
      if (A.ctx.state === 'suspended') { try { const p = A.ctx.resume(); if (p && p.catch) p.catch(() => {}); } catch (e) { /* */ } }
      return;
    }
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) { A.failed = true; return; }
    try {
      const c = new AC();
      A.ctx = c;
      const comp = c.createDynamicsCompressor();
      comp.threshold.value = -16; comp.knee.value = 12; comp.ratio.value = 4; comp.attack.value = 0.004; comp.release.value = 0.2;
      A.master = c.createGain(); A.master.gain.value = A.muted ? 0 : MASTER;
      A.master.connect(comp); comp.connect(c.destination); A.comp = comp;
      A.sfxBus = c.createGain(); A.sfxBus.gain.value = 0.85; A.sfxBus.connect(A.master);
      A.musicBus = c.createGain(); A.musicBus.gain.value = 0.34; A.musicBus.connect(A.master);
      const len = Math.floor(c.sampleRate * 1.5);
      const buf = c.createBuffer(1, len, c.sampleRate);
      const d = buf.getChannelData(0);
      for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
      A.noise = buf;
      if (c.state === 'suspended') { const p = c.resume(); if (p && p.catch) p.catch(() => {}); }
    } catch (e) { A.failed = true; A.ctx = null; logOnce('audio', e); return; }
    try { MusicImpl.start(MusicImpl.want || defaultTrack()); } catch (e) { logOnce('music-start', e); }
  }
  ['keydown', 'pointerdown', 'touchstart', 'mousedown'].forEach((ev) => {
    try { window.addEventListener(ev, unlockAudio, { capture: true, passive: true }); } catch (e) { /* */ }
  });
  function toggleMute() {
    A.muted = !A.muted;
    muteToastT = 1.2;
    try { localStorage.setItem('highoffice.mute', A.muted ? '1' : '0'); } catch (e) { /* */ }
    if (A.ctx && A.master) {
      try {
        const n = A.ctx.currentTime;
        A.master.gain.cancelScheduledValues(n);
        A.master.gain.setTargetAtTime(A.muted ? 0 : MASTER, n, 0.03);
      } catch (e) { /* */ }
    }
    if (!A.muted) play('confirm');
  }
  window.addEventListener('keydown', (e) => { if (e.code === 'KeyM' && !e.repeat) toggleMute(); });

  // --- synth helpers ---
  const mtof = (m) => 440 * Math.pow(2, (m - 69) / 12);
  function tone(type, f0, f1, t, dur, vol, out, o) {
    const c = A.ctx;
    o = o || {};
    const osc = c.createOscillator();
    osc.type = type;
    osc.frequency.setValueAtTime(Math.max(1, f0), t);
    if (f1 && f1 !== f0) osc.frequency.exponentialRampToValueAtTime(Math.max(1, f1), t + dur * (o.glide || 1));
    if (o.detune) osc.detune.setValueAtTime(o.detune, t);
    const g = c.createGain();
    const a = o.a || 0.004;
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(Math.max(0.0002, vol), t + a);
    g.gain.exponentialRampToValueAtTime(0.0001, t + Math.max(dur, a + 0.01));
    osc.connect(g); g.connect(out);
    osc.start(t); osc.stop(t + Math.max(dur, a + 0.01) + 0.05);
    return osc;
  }
  function noise(o) {
    const c = A.ctx;
    const t = o.t, dur = o.dur;
    const s = c.createBufferSource();
    s.buffer = A.noise; s.loop = true;
    const f = c.createBiquadFilter();
    f.type = o.type || 'lowpass';
    f.frequency.setValueAtTime(o.f0 || 1000, t);
    if (o.f1) f.frequency.exponentialRampToValueAtTime(o.f1, t + dur);
    f.Q.value = o.Q == null ? 0.8 : o.Q;
    const g = c.createGain();
    const vol = Math.max(0.0002, o.vol || 0.3);
    g.gain.setValueAtTime(0.0001, t);
    if (o.swell) {
      g.gain.linearRampToValueAtTime(vol, t + dur * 0.85);
      g.gain.linearRampToValueAtTime(0.0001, t + dur);
    } else {
      const a = o.a || 0.002;
      g.gain.linearRampToValueAtTime(vol, t + a);
      g.gain.exponentialRampToValueAtTime(0.0001, t + Math.max(dur, a + 0.005));
    }
    s.connect(f); f.connect(g); g.connect(o.dest);
    s.start(t, Math.random() * 1.2); s.stop(t + dur + 0.05);
  }
  function woozy(t, f0, f1, dur, vol, out) {
    const c = A.ctx;
    const o = c.createOscillator(); o.type = 'triangle';
    o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur);
    const lfo = c.createOscillator(); lfo.frequency.value = 5.5;
    const lg = c.createGain(); lg.gain.value = f0 * 0.025;
    lfo.connect(lg); lg.connect(o.frequency);
    const g = c.createGain();
    g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(vol, t + 0.08);
    g.gain.setValueAtTime(vol, t + dur * 0.6); g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g); g.connect(out);
    o.start(t); lfo.start(t); o.stop(t + dur + 0.05); lfo.stop(t + dur + 0.05);
  }

  const SFX_DEFS = {
    hit(t, o) {
      noise({ t, dur: 0.09, vol: 0.7, type: 'lowpass', f0: 2200, f1: 500, dest: o });
      tone('sine', 180, 55, t, 0.13, 0.8, o); tone('square', 90, 60, t, 0.05, 0.12, o);
    },
    heavy(t, o) {
      noise({ t, dur: 0.18, vol: 0.9, type: 'lowpass', f0: 1600, f1: 200, dest: o });
      tone('sine', 140, 38, t, 0.28, 1.0, o); tone('sawtooth', 70, 40, t, 0.12, 0.2, o);
    },
    block(t, o) {
      tone('square', 820, 760, t, 0.07, 0.16, o); tone('square', 1230, 1100, t, 0.09, 0.1, o);
      noise({ t, dur: 0.06, vol: 0.4, type: 'highpass', f0: 2500, dest: o }); tone('triangle', 2400, 2300, t, 0.15, 0.07, o);
    },
    whiff(t, o) { noise({ t, dur: 0.14, vol: 0.3, type: 'bandpass', f0: 500, f1: 2200, Q: 1.5, a: 0.03, dest: o }); },
    jump(t, o) { tone('triangle', 240, 560, t, 0.13, 0.2, o); noise({ t, dur: 0.06, vol: 0.1, type: 'highpass', f0: 1500, dest: o }); },
    land(t, o) { tone('sine', 100, 48, t, 0.1, 0.45, o); noise({ t, dur: 0.07, vol: 0.25, type: 'lowpass', f0: 500, dest: o }); },
    ko(t, o) {
      tone('sine', 90, 28, t, 1.1, 1.0, o); noise({ t, dur: 0.9, vol: 0.7, type: 'lowpass', f0: 600, f1: 80, dest: o });
      tone('sawtooth', 55, 30, t, 0.5, 0.22, o); noise({ t, dur: 0.05, vol: 0.6, type: 'highpass', f0: 1500, dest: o });
    },
    round(t, o) {
      tone('sine', 220, 218, t, 1.3, 0.4, o); tone('sine', 331, 329, t, 1.0, 0.25, o);
      tone('triangle', 660, 655, t, 0.6, 0.12, o); noise({ t, dur: 0.3, vol: 0.15, type: 'bandpass', f0: 3000, dest: o });
    },
    fight(t, o) {
      [57, 64, 69, 73].forEach((m) => tone('sawtooth', mtof(m) * 0.75, mtof(m), t, 0.55, 0.08, o, { glide: 0.2, a: 0.02 }));
      noise({ t, dur: 0.7, vol: 0.3, type: 'highpass', f0: 4000, dest: o }); tone('sine', 120, 40, t, 0.4, 0.8, o);
    },
    special(t, o) {
      noise({ t, dur: 0.3, vol: 0.4, type: 'bandpass', f0: 400, f1: 3000, Q: 2, a: 0.05, dest: o });
      tone('sawtooth', 300, 900, t, 0.25, 0.1, o); tone('sine', 600, 1200, t, 0.2, 0.14, o);
    },
    super(t, o) {
      noise({ t, dur: 0.9, vol: 0.5, type: 'bandpass', f0: 200, f1: 4000, Q: 1.2, swell: true, dest: o });
      [0, 4, 7].forEach((k) => tone('sawtooth', mtof(45 + k), mtof(57 + k), t, 0.9, 0.08, o, { a: 0.05 }));
      tone('sine', 80, 30, t + 0.85, 0.6, 0.9, o);
    },
    select(t, o) { tone('square', 660, 660, t, 0.05, 0.1, o); },
    confirm(t, o) { tone('square', 660, 660, t, 0.06, 0.1, o); tone('square', 990, 990, t + 0.06, 0.09, 0.1, o); },
    back(t, o) { tone('square', 520, 520, t, 0.06, 0.09, o); tone('square', 350, 350, t + 0.06, 0.09, 0.09, o); },
    bubble(t, o) {
      for (let i = 0; i < 14; i++) {
        const tt = t + i * 0.045 + Math.random() * 0.02, f = 220 + Math.random() * 380;
        tone('sine', f, f * 1.9, tt, 0.05 + Math.random() * 0.03, 0.16 + Math.random() * 0.12, o);
      }
      noise({ t, dur: 0.7, vol: 0.12, type: 'lowpass', f0: 500, dest: o });
    },
    lighter(t, o) {
      noise({ t, dur: 0.012, vol: 0.8, type: 'highpass', f0: 3500, dest: o });
      noise({ t: t + 0.07, dur: 0.012, vol: 0.7, type: 'highpass', f0: 3500, dest: o });
      tone('square', 3000, 2500, t, 0.012, 0.08, o);
      noise({ t: t + 0.09, dur: 0.55, vol: 0.22, type: 'bandpass', f0: 2600, Q: 0.7, a: 0.04, dest: o });
      noise({ t: t + 0.09, dur: 0.5, vol: 0.15, type: 'lowpass', f0: 400, a: 0.05, dest: o });
    },
    inhale(t, o) { noise({ t, dur: 1.0, vol: 0.5, type: 'bandpass', f0: 700, f1: 1700, Q: 1.2, swell: true, dest: o }); },
    cough(t, o) {
      for (let i = 0; i < 3; i++) {
        const tt = t + i * 0.2 + Math.random() * 0.04;
        noise({ t: tt, dur: 0.13, vol: 0.6, type: 'bandpass', f0: 600 + Math.random() * 300, Q: 1.4, a: 0.008, dest: o });
        tone('sawtooth', 170 + Math.random() * 40, 120, tt, 0.1, 0.07, o);
      }
    },
    cheer(t, o) {
      noise({ t, dur: 1.6, vol: 0.35, type: 'bandpass', f0: 1100, Q: 0.6, a: 0.25, dest: o });
      noise({ t, dur: 1.4, vol: 0.2, type: 'bandpass', f0: 2200, Q: 0.9, a: 0.3, dest: o });
      for (let i = 0; i < 10; i++) {
        const tt = t + Math.random() * 1.2, f = 600 + Math.random() * 900;
        tone('triangle', f, f * (0.9 + Math.random() * 0.4), tt, 0.12 + Math.random() * 0.2, 0.03, o);
      }
      for (let i = 0; i < 14; i++) noise({ t: t + Math.random() * 1.3, dur: 0.02, vol: 0.12, type: 'bandpass', f0: 1500, Q: 1, dest: o });
    },
    greenout(t, o) {
      [64, 67, 71, 74].forEach((m, i) => woozy(t + i * 0.05, mtof(m), mtof(m - 14), 2.2, 0.1, o));
      noise({ t, dur: 1.5, vol: 0.15, type: 'lowpass', f0: 800, f1: 200, dest: o });
    },
    parry(t, o) {
      tone('triangle', 1800, 2600, t, 0.12, 0.22, o); tone('square', 900, 1350, t, 0.08, 0.1, o);
      noise({ t, dur: 0.05, vol: 0.4, type: 'highpass', f0: 4000, dest: o }); tone('sine', 3200, 3100, t + 0.04, 0.3, 0.08, o);
    },
    trip(t, o) {
      [60, 63, 67, 70].forEach((m, i) => woozy(t + i * 0.07, mtof(m + 12), mtof(m + 5), 1.4, 0.07, o));
      tone('sine', 220, 880, t, 0.6, 0.08, o, { glide: 0.5 });
    },
    gulp(t, o) {
      tone('sine', 300, 120, t, 0.12, 0.35, o); tone('sine', 260, 110, t + 0.16, 0.1, 0.25, o);
      tone('square', 880, 1320, t + 0.32, 0.08, 0.06, o);
    },
    drop(t, o) {
      tone('sine', 1400, 380, t, 0.35, 0.1, o);
      tone('sine', 110, 50, t + 0.33, 0.12, 0.5, o);
      noise({ t: t + 0.33, dur: 0.08, vol: 0.3, type: 'lowpass', f0: 900, dest: o });
    }
  };
  function play(name) {
    if (!A.ctx || A.muted || !A.noise) return;
    const c = A.ctx;
    const t = c.currentTime;
    if (A.last[name] != null && t - A.last[name] < 0.03) return;
    A.last[name] = t;
    const fn = SFX_DEFS[name] || SFX_DEFS.select;
    try { fn(t + 0.005, A.sfxBus); } catch (e) { logOnce('sfx:' + name, e); }
  }

  // --- music instruments ---
  function mKick(t, v, out) { tone('sine', 155, 42, t, 0.3, v, out, { glide: 0.42 }); noise({ t, dur: 0.012, vol: v * 0.2, type: 'highpass', f0: 3000, dest: out }); }
  function mSnare(t, v, out, soft) {
    noise({ t, dur: soft ? 0.14 : 0.2, vol: v * 0.55, type: 'bandpass', f0: soft ? 1400 : 1900, Q: 0.7, dest: out });
    tone('triangle', 210, 150, t, 0.09, v * 0.3, out);
  }
  function mHat(t, v, open, out) { noise({ t, dur: open ? 0.16 : 0.03, vol: v, type: 'highpass', f0: 7600, dest: out }); }
  function mTom(t, v, f, out) { tone('sine', f, f * 0.55, t, 0.28, v, out); }
  function mCrackle(t, out) { noise({ t: t + Math.random() * 0.1, dur: 0.004 + Math.random() * 0.004, vol: 0.04 + Math.random() * 0.06, type: 'highpass', f0: 2500, dest: out }); }
  function mKeys(t, notes, dur, v, out) {
    const c = A.ctx;
    const lp = c.createBiquadFilter(); lp.type = 'lowpass';
    lp.frequency.setValueAtTime(1500, t); lp.frequency.exponentialRampToValueAtTime(700, t + dur);
    lp.connect(out);
    notes.forEach((m, i) => {
      const f = mtof(m);
      tone('sine', f, f, t + i * 0.012, dur, v, lp, { a: 0.012 });
      tone('triangle', f * 2, f * 2, t + i * 0.012, dur * 0.5, v * 0.18, lp, { a: 0.005 });
    });
    setTimeout(() => { try { lp.disconnect(); } catch (e) { /* */ } }, (dur + 1) * 1000 + (t - c.currentTime) * 1000);
  }
  function mBass(t, m, dur, v, out, type, cut, thick) {
    const c = A.ctx;
    const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.setValueAtTime(cut || 600, t); lp.Q.value = 2;
    lp.connect(out);
    const f = mtof(m);
    tone(type || 'sine', f, f, t, dur, v, lp, { a: 0.006 });
    if (thick) tone(type || 'sawtooth', f, f, t, dur, v * 0.7, lp, { a: 0.006, detune: 12 });
  }
  function mStab(t, notes, dur, v, out) {
    const c = A.ctx;
    const lp = c.createBiquadFilter(); lp.type = 'lowpass';
    lp.frequency.setValueAtTime(2600, t); lp.frequency.exponentialRampToValueAtTime(500, t + dur);
    lp.connect(out);
    notes.forEach((m) => { const f = mtof(m); tone('sawtooth', f, f, t, dur, v, lp, { a: 0.004, detune: (Math.random() * 2 - 1) * 8 }); });
  }
  function mPad(t, notes, dur, v, out, type) {
    const c = A.ctx;
    const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 900;
    lp.connect(out);
    notes.forEach((m) => {
      const o = c.createOscillator(); o.type = type || 'sawtooth';
      o.frequency.value = mtof(m); o.detune.value = (Math.random() * 2 - 1) * 10;
      const g = c.createGain();
      g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(v, t + dur * 0.25);
      g.gain.setValueAtTime(v, t + dur * 0.7); g.gain.linearRampToValueAtTime(0.0001, t + dur);
      o.connect(g); g.connect(lp); o.start(t); o.stop(t + dur + 0.05);
    });
  }
  function mBell(t, m, v, out) { const f = mtof(m); tone('sine', f, f, t, 1.6, v, out); tone('sine', f * 2.76, f * 2.76, t, 0.7, v * 0.4, out); }
  function mBrass(t, m, dur, v, out) {
    const c = A.ctx;
    const f = mtof(m);
    const lp = c.createBiquadFilter(); lp.type = 'lowpass';
    lp.frequency.setValueAtTime(700, t); lp.frequency.linearRampToValueAtTime(2600, t + 0.06); lp.frequency.exponentialRampToValueAtTime(1200, t + dur);
    lp.connect(out);
    tone('sawtooth', f, f, t, dur, v, lp, { a: 0.02, detune: -7 });
    tone('sawtooth', f, f, t, dur, v, lp, { a: 0.02, detune: 7 });
    tone('square', f / 2, f / 2, t, dur, v * 0.3, lp, { a: 0.02 });
  }

  const TRACKS = {
    // laid-back lo-fi hip-hop: boom-bap, swung hats, mellow 9th chords, vinyl crackle
    menu: {
      bpm: 84, swing: 0.18,
      play(s, t, out, spb) {
        const bar = Math.floor(s / 16) % 4, st = s % 16;
        const chords = [[50, 53, 57, 60, 64], [43, 53, 57, 59, 64], [48, 52, 55, 59, 62], [45, 48, 52, 55, 59]];
        const roots = [38, 43, 36, 45];
        if (st === 0) mKeys(t, chords[bar], spb * 14, 0.07, out);
        if (st === 10) mKeys(t, chords[bar].slice(1), spb * 5, 0.04, out);
        if (st === 0) mBass(t, roots[bar], spb * 8, 0.38, out, 'sine', 400);
        if (st === 10) mBass(t, roots[bar], spb * 5, 0.3, out, 'sine', 400);
        if (st === 0 || st === 7 || st === 10) mKick(t, st === 7 ? 0.5 : 0.8, out);
        if (st === 4 || st === 12) mSnare(t, 0.42, out, true);
        if (st % 2 === 0) mHat(t, st % 4 === 0 ? 0.14 : 0.08, false, out);
        if (Math.random() < 0.14) mCrackle(t, out);
      }
    },
    // driving fight beat: four-on-the-floor, octave bass, stabs, arpeggio on the back half
    fight: {
      bpm: 132, swing: 0,
      play(s, t, out, spb) {
        const bar = Math.floor(s / 16) % 4, st = s % 16;
        const roots = [45, 41, 43, 40];
        const ch = [[57, 60, 64], [53, 57, 60], [55, 59, 62], [52, 55, 59]];
        if (st % 4 === 0) mKick(t, 0.95, out);
        if (st === 4 || st === 12) mSnare(t, 0.65, out);
        mHat(t, st % 2 ? 0.05 : 0.09, st % 4 === 2, out);
        if (st % 2 === 0) mBass(t, roots[bar] - 12 + (st % 4 === 2 ? 12 : 0), spb * 1.6, 0.3, out, 'sawtooth', 750);
        if (st === 0 || st === 6 || st === 10) mStab(t, ch[bar], spb * 1.5, 0.05, out);
        if (bar >= 2 && st % 2 === 0) { const f = mtof(ch[bar][(st / 2) % 3] + 12); tone('square', f, f, t, spb * 1.4, 0.035, out); }
      }
    },
    // heavier, darker: phrygian bass, broken kicks, half-time snare, ominous pad + bell
    boss: {
      bpm: 140, swing: 0,
      play(s, t, out, spb) {
        const bar = Math.floor(s / 16) % 4, st = s % 16;
        const roots = [40, 41, 40, 38];
        if (st === 0 || st === 3 || st === 6 || st === 8 || st === 11 || st === 14) mKick(t, 1, out);
        if (st === 8) mSnare(t, 0.9, out);
        if (st === 4 && bar % 2 === 1) mSnare(t, 0.45, out);
        if (st % 2 === 0) mHat(t, 0.07, false, out);
        if (st % 2 === 0) mBass(t, roots[bar] - 12, spb * 1.8, 0.3, out, 'sawtooth', 420, true);
        if (st === 0) { mPad(t, [roots[bar] + 12, roots[bar] + 15, roots[bar] + 19, roots[bar] + 13], spb * 16, 0.035, out); mBell(t, roots[bar] + 36, 0.05, out); }
        if (bar === 3 && st >= 12) mTom(t, 0.55, 190 - (st - 12) * 25, out);
      }
    },
    // short triumphant fanfare loop (2 bars)
    victory: {
      bpm: 120, swing: 0,
      play(s, t, out, spb) {
        const st = s % 32;
        const mel = { 0: [67, 2], 2: [72, 2], 4: [76, 2], 6: [79, 6], 12: [76, 2], 14: [79, 2], 16: [77, 4], 20: [81, 4], 24: [79, 8] };
        const m = mel[st];
        if (m) mBrass(t, m[0], spb * m[1], 0.06, out);
        if (st === 0) mPad(t, [48, 55, 60, 64], spb * 16, 0.04, out, 'triangle');
        if (st === 16) mPad(t, [53, 57, 60, 65], spb * 8, 0.04, out, 'triangle');
        if (st === 24) mPad(t, [55, 59, 62, 67], spb * 8, 0.04, out, 'triangle');
        if (st % 8 === 0) mKick(t, 0.8, out);
        if (st % 8 === 4) mSnare(t, 0.5, out);
        if (st >= 28) mSnare(t, 0.2 + (st - 28) * 0.1, out);
        if (st % 2 === 0) mHat(t, 0.07, false, out);
        if (st % 4 === 0) mBass(t, [36, 36, 41, 43][Math.floor(st / 8)], spb * 3, 0.3, out, 'triangle', 800);
      }
    }
  };

  const MusicImpl = {
    want: null, track: null, timer: null, bus: null, nextT: 0, step: 0,
    start(name) {
      this.want = name;
      if (!A.ctx || !TRACKS[name]) return;
      if (this.track === name && this.timer) return;
      this._halt();
      const c = A.ctx;
      const bus = c.createGain();
      bus.gain.setValueAtTime(0.0001, c.currentTime);
      bus.gain.linearRampToValueAtTime(1, c.currentTime + 0.5);
      bus.connect(A.musicBus);
      this.bus = bus; this.track = name; this.step = 0; this.nextT = c.currentTime + 0.1;
      this.timer = setInterval(() => this._tick(), 25);
    },
    stop() { this.want = null; this._halt(); },
    _halt() {
      if (this.timer) clearInterval(this.timer);
      this.timer = null;
      const b = this.bus;
      this.bus = null; this.track = null;
      if (b && A.ctx) {
        const n = A.ctx.currentTime;
        try { b.gain.cancelScheduledValues(n); b.gain.setValueAtTime(b.gain.value, n); b.gain.linearRampToValueAtTime(0.0001, n + 0.35); } catch (e) { /* */ }
        setTimeout(() => { try { b.disconnect(); } catch (e) { /* */ } }, 900);
      }
    },
    _tick() {
      const c = A.ctx;
      const tr = TRACKS[this.track];
      if (!c || !tr || !this.bus) return;
      const spb = 60 / tr.bpm / 4;
      if (this.nextT < c.currentTime - 0.25) this.nextT = c.currentTime + 0.05;
      let guard = 0;
      while (this.nextT < c.currentTime + 0.14 && guard++ < 32) {
        let t = this.nextT;
        if (tr.swing && this.step % 2 === 1) t += spb * tr.swing;
        try { tr.play(this.step, t, this.bus, spb); } catch (e) { logOnce('music:' + this.track, e); }
        this.nextT += spb;
        this.step++;
      }
    }
  };

  // ---------- init & exports ----------
  function init(G) {
    GS = G;
    if (G && G.FONT_DISPLAY) FONT_D = G.FONT_DISPLAY;
    if (G && G.FONT_BODY) FONT_B = G.FONT_BODY;
    clearTextCaches();
    setupPointer();
    if (touchMode) { try { buildTouch(); } catch (e) { logOnce('buildTouch', e); } }
  }

  window.UI = { init, update, drawScreen, drawHUD, announce };
  // LAN play streams the game's sound to player 2 alongside the picture
  function audioStream() {
    unlockAudio();
    if (!A.ctx || !A.comp || !A.ctx.createMediaStreamDestination) return null;
    if (!A.netDest) { A.netDest = A.ctx.createMediaStreamDestination(); A.comp.connect(A.netDest); }
    return A.netDest.stream;
  }
  window.SFX = { play, toggleMute, unlock: unlockAudio, isMuted: () => A.muted, audioStream: audioStream };
  window.Music = { start: (n) => MusicImpl.start(n), stop: () => MusicImpl.stop() };
})();
