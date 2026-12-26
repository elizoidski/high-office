// HIGH OFFICE — move list + tagged strings. TAB / H (gamepad BACK) opens the move list during a fight (it pauses),
// from the pause menu or the How-to screen. Tag strings with J / ENTER; tagged strings are pinned on the fight HUD
// and light up input by input as you actually perform them. Exposes window.MoveList. Wraps UI functions only.
(function () {
  'use strict';

  const KEY = 'highoffice.tags.v1';
  const MAX_TAGS = 6;

  // parts: [{k: keys shown, s: the fighter action that completes this part}]
  // actions come from Combat states: punch kick fpunch bpunch axe roundhouse heavy sweep airp air dive slide charge
  // haymaker dash backdash throw super sp0 sp1 ex0 ex1 taunt
  const P = (k, s) => ({ k: k, s: s });
  const BASE = [
    { cat: 'STRINGS', list: [
      { id: 'jab3', name: 'Jab Chain', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['J'], 'punch')] },
      { id: 'closer', name: 'The Closer (launches)', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['K'], 'kick')] },
      { id: 'spin', name: 'Spin Cycle', parts: [P(['K'], 'kick'), P(['K'], 'roundhouse')] },
      { id: 'lunge', name: 'Lunge Jab', parts: [P(['→', 'J'], 'fpunch')] },
      { id: 'swat', name: 'Swat (anti-air)', parts: [P(['←', 'J'], 'bpunch')] },
      { id: 'axe', name: 'Axe Kick (overhead)', parts: [P(['→', 'K'], 'axe')] },
      { id: 'launch', name: 'Launcher', parts: [P(['↓', 'J'], 'heavy')] },
      { id: 'sweep', name: 'Sweep (low)', parts: [P(['↓', 'K'], 'sweep')] },
      { id: 'jumpin', name: 'Jump-in', parts: [P(['↑', 'J'], 'airp'), P(['K'], 'air')] },
      { id: 'dive', name: 'Dive Kick', parts: [P(['↑', '↓', 'K'], 'dive')] },
      { id: 'flurry', name: 'Gatling Flurry', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['J'], 'punch'), P(['J'], 'flurry')] },
      { id: 'tornado', name: 'Tornado (launches)', parts: [P(['K'], 'kick'), P(['K'], 'roundhouse'), P(['K'], 'tornado')] },
      { id: 'lowrise', name: 'Low Rise (low launch)', parts: [P(['↓', 'K'], 'sweep'), P(['↓', 'K'], 'lowrise')] }
    ] },
    { cat: 'ADVANCED', list: [
      { id: 'hay', name: 'Haymaker', parts: [P(['J'], 'punch'), P(['HOLD'], 'charge'), P(['LET GO'], 'haymaker')] },
      { id: 'slide', name: 'Baseball Slide', parts: [P(['→', '→'], 'dash'), P(['K'], 'slide')] },
      { id: 'shoulder', name: 'Shoulder Check', parts: [P(['→', '→'], 'dash'), P(['J'], 'shoulder')] },
      { id: 'stomp', name: 'Floor Pound (hit them down)', parts: [P(['↓', 'K'], 'stomp')] },
      { id: 'throw', name: 'Throw', parts: [P(['O'], 'throw')] },
      { id: 'rush', name: 'Rush Down (wall bounce)', parts: [P(['→', 'J'], 'fpunch'), P(['→', 'J'], 'fpunch2'), P(['→', 'K'], 'rushfin')] }
    ] },
    { cat: 'AIR', list: [
      { id: 'airchain', name: 'Air Chain', parts: [P(['↑', 'J'], 'airp'), P(['J'], 'airp2'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'airspike', name: 'Air Spike (ground bounce)', parts: [P(['↑', 'J'], 'airp'), P(['J'], 'airp2'), P(['↓', 'J'], 'spike')] },
      { id: 'airdash', name: 'Air Dash', parts: [P(['↑', '→', '→'], 'airdash'), P(['J'], 'airp')] },
      { id: 'moonsault', name: 'Moonsault', parts: [P(['↑', '←', 'K'], 'moonsault')] },
      { id: 'jcancel', name: 'Jump Cancel', parts: [P(['↑', 'J'], 'airp'), P(['K'], 'air'), P(['↑'], 'airjump'), P(['J'], 'airp')] }
    ] },
    { cat: 'COMBOS', list: [
      { id: 'juggle', name: 'Launch & Juggle', parts: [P(['↓', 'J'], 'heavy'), P(['↑', 'J'], 'airp'), P(['K'], 'air')] },
      { id: 'cancel', name: 'Special Cancel', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['U'], 'sp0')] },
      { id: 'closesup', name: 'Closer into Super', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['K'], 'kick'), P(['I'], 'super')] },
      { id: 'spinsp', name: 'Spin into Special', parts: [P(['K'], 'kick'), P(['K'], 'roundhouse'), P(['↓', 'U'], 'sp1')] },
      { id: 'wall', name: 'Wall Bounce Route', parts: [P(['J'], 'punch'), P(['HOLD'], 'charge'), P(['LET GO'], 'haymaker'), P(['↓', 'J'], 'heavy')] },
      { id: 'slidesp', name: 'Slide Cancel', parts: [P(['→', '→'], 'dash'), P(['K'], 'slide'), P(['U'], 'sp0')] },
      { id: 'rushcancel2', name: 'Tornado Sky', parts: [P(['K'], 'kick'), P(['K'], 'roundhouse'), P(['K'], 'tornado'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['J'], 'airp2'), P(['↓', 'J'], 'spike')] },
      { id: 'pound', name: 'Pound & Relaunch', parts: [P(['↓', 'K'], 'stomp'), P(['↓', 'J'], 'heavy'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'flurrysp', name: 'Flurry Cancel', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['J'], 'punch'), P(['J'], 'flurry'), P(['U'], 'sp0')] },
      { id: 'shouldersp', name: 'Shoulder to the Wall', parts: [P(['→', '→'], 'dash'), P(['J'], 'shoulder'), P(['→', '→'], 'dash'), P(['↓', 'J'], 'heavy')] }
    ] },
    { cat: 'AIR COMBOS', list: [
      { id: 'sky', name: 'Sky High', parts: [P(['↓', 'J'], 'heavy'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['J'], 'airp2'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'meteor', name: 'Meteor', parts: [P(['↓', 'J'], 'heavy'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['J'], 'airp2'), P(['↓', 'J'], 'spike')] },
      { id: 'closersky', name: 'Closer to the Sky', parts: [P(['J'], 'punch'), P(['J'], 'punch'), P(['K'], 'kick'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'rushcancel', name: 'Rush Dash Cancel', parts: [P(['→', 'J'], 'fpunch'), P(['→', 'J'], 'fpunch2'), P(['→', '→'], 'dash'), P(['↓', 'J'], 'heavy')] },
      { id: 'bounce', name: 'Bounce & Relaunch', parts: [P(['↓', 'J'], 'heavy'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['↓', 'J'], 'spike'), P(['↓', 'J'], 'heavy'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['J'], 'airp2'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'sweeprise', name: 'Sweep Rise', parts: [P(['↓', 'K'], 'sweep'), P(['↓', 'K'], 'lowrise'), P(['↑'], 'sjump'), P(['J'], 'airp'), P(['J'], 'airp2'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'moonloop', name: 'Moonsault Loop', parts: [P(['↑', 'J'], 'airp'), P(['←', 'K'], 'moonsault'), P(['↑'], 'airjump'), P(['J'], 'airp'), P(['K'], 'air'), P(['K'], 'airspin')] },
      { id: 'restand', name: 'Air Restand', parts: [P(['↑', 'J'], 'airp'), P(['J'], 'airp2'), P(['K'], 'air'), P(['↑'], 'airjump'), P(['J'], 'airp'), P(['J'], 'airp2'), P(['↓', 'J'], 'spike')] }
    ] }
  ];
  function specialsCat() {
    const G = window.G, R = window.ROSTER;
    const f = G && G.player;
    const sps = (f && f.specials) || (R && R.player && R.player.specials) || [];
    const sup = (f && f.superDef) || (R && R.player && R.player.super) || {};
    const nm = (s, d) => String((s && (s.name || s.label)) || d);
    return { cat: 'YOUR MOVES', list: [
      { id: 'sp0', name: nm(sps[0], 'Special 1'), parts: [P(['U'], 'sp0')] },
      { id: 'sp1', name: nm(sps[1], 'Special 2'), parts: [P(['↓', 'U'], 'sp1')] },
      { id: 'ex0', name: 'EX ' + nm(sps[0], 'Special 1'), parts: [P(['L', '+', 'U'], 'ex0')] },
      { id: 'ex1', name: 'EX ' + nm(sps[1], 'Special 2'), parts: [P(['L', '+', '↓', 'U'], 'ex1')] },
      { id: 'super', name: nm(sup, 'Contact High'), parts: [P(['I'], 'super')] }
    ] };
  }
  // nic vape tricks: grab a vape, then E with no pickup in reach. Three different tricks in a row = CLOUD CHASER
  const VAPE = { cat: 'VAPE TRICKS (NIC VAPE)', list: [
    { id: 'vrings', name: 'O-Rings', parts: [P(['E'], 'vrings')] },
    { id: 'vghost', name: 'Ghost (snaps back)', parts: [P(['→', 'E'], 'vghost')] },
    { id: 'vtornado', name: 'Vape Tornado (launches)', parts: [P(['↓', 'E'], 'vtornado')] },
    { id: 'vfrench', name: 'French Inhale (+meter)', parts: [P(['←', 'E'], 'vfrench')] },
    { id: 'vchase', name: 'Cloud Chaser combo', parts: [P(['E'], 'vrings'), P(['→', 'E'], 'vghost'), P(['↓', 'E'], 'vtornado')] }
  ] };
  // page 1: STRINGS+ADVANCED | AIR+YOUR MOVES+VAPE, page 2: COMBOS | AIR COMBOS
  function columns() { return [[BASE[0], BASE[1]], [BASE[2], specialsCat(), VAPE], [BASE[3]], [BASE[4]]]; }
  function allMoves() {
    const out = [];
    columns().forEach((col) => col.forEach((c) => c.list.forEach((m) => out.push(m))));
    return out;
  }
  function byId(id) { return allMoves().find((m) => m.id === id) || null; }

  // ---------- state ----------
  let tags = [];
  try { tags = JSON.parse(localStorage.getItem(KEY) || '[]').filter((x) => typeof x === 'string').slice(0, MAX_TAGS); } catch (e) { tags = []; }
  function saveTags() { try { localStorage.setItem(KEY, JSON.stringify(tags)); } catch (e) { /* */ } }
  let open = false, col = 0, row = 0, openT = 0, pausedBefore = false, note = '', noteT = 0;
  const recent = [];           // performed actions [{s, t}]
  const prog = {};             // id -> {k, doneT, count}
  let lastF = null, lastAct = -1;

  const pressed = (a) => { const I = window.Input; return !!(I && I.pressed && I.pressed(a)); };
  function sfx(n) { try { if (window.SFX) window.SFX.play(n); } catch (e) { /* */ } }

  // ---------- live tracking ----------
  const VICTIM = { hit: 1, launched: 1, down: 1, ko: 1, dizzy: 1, stunned: 1, greenout: 1, blockstun: 1 };
  function stepOf(f) {
    const st = f.state;
    if (st === 'special' && f.sp) {
      let i = (f.specials || []).findIndex((s) => s && f.sp.d && s.name === f.sp.d.name);
      if (i < 0) i = 0;
      return (f.sp.ex ? 'ex' : 'sp') + i;
    }
    if (st === 'jump' && f.jumpTag) return f.jumpTag;
    if (st === 'stash' && f.trick) return 'v' + f.trick;
    return st;
  }
  function progressOf(m) {
    const S = m.parts.map((p) => p.s), n = S.length;
    for (let k = Math.min(n, recent.length); k > 0; k--) {
      let ok = true;
      for (let i = 0; i < k; i++) if (recent[recent.length - k + i].s !== S[i]) { ok = false; break; }
      if (ok) return k;
    }
    return 0;
  }
  function track(G) {
    const f = G.player;
    if (!f) return;
    if (f !== lastF) { lastF = f; lastAct = f.actId; recent.length = 0; for (const k in prog) delete prog[k]; }
    const now = G.t;
    if (VICTIM[f.state] || (recent.length && now - recent[recent.length - 1].t > 1.1)) recent.length = 0;
    if (f.actId !== lastAct) {
      lastAct = f.actId;
      const s = stepOf(f);
      if (s && s !== 'idle') {
        recent.push({ s: s, t: now });
        if (recent.length > 12) recent.shift();
    
        tags.forEach((id) => {
          const m = byId(id); if (!m) return;
          const p = prog[id] || (prog[id] = { k: 0, doneT: -9, count: 0 });
          const k = progressOf(m);
          if (k === m.parts.length) { p.doneT = now; p.count++; sfx('select'); }
        });
      }
    }
    tags.forEach((id) => {
      const m = byId(id); if (!m) return;
      const p = prog[id] || (prog[id] = { k: 0, doneT: -9, count: 0 });
      p.k = now - p.doneT < 0.7 ? m.parts.length : (recent.length ? progressOf(m) : 0);
      if (p.k === m.parts.length && now - p.doneT >= 0.7) p.k = 0; // completed earlier: start over
    });
  }

  // ---------- open / close ----------
  function canOpen(G) {
    if (window.Cheats && window.Cheats.isOpen && window.Cheats.isOpen()) return false;
    if (G.state === 'howto') return true;
    return G.state === 'fight' && G.player && (G.fightPhase === 'fight' || G.fightPhase === 'intro');
  }
  function doOpen(G) {
    open = true; openT = 0;
    pausedBefore = !!G.paused;
    if (G.state === 'fight') G.paused = true;
    sfx('confirm');
  }
  function doClose(G) {
    open = false;
    if (G.state === 'fight' && !pausedBefore) G.paused = false;
    sfx('back');
  }
  function toggleTag(m) {
    const i = tags.indexOf(m.id);
    if (i >= 0) { tags.splice(i, 1); note = 'UNTAGGED ' + m.name.toUpperCase(); }
    else if (tags.length >= MAX_TAGS) { note = 'MAX ' + MAX_TAGS + ' TAGS: UNTAG ONE FIRST'; sfx('back'); noteT = 1.4; return; }
    else { tags.push(m.id); note = 'TAGGED ' + m.name.toUpperCase(); }
    noteT = 1.2; saveTags(); sfx('confirm');
  }
  function colList(c) { const o = []; columns()[c].forEach((cat) => cat.list.forEach((m) => o.push(m))); return o; }

  function menuInput(G) {
    if (G.state === 'fight' && !G.paused) { open = false; return; } // core un-paused on Esc: we're done
    openT += G.dt || 0.016;
    if (openT < 0.12) return;
    if (pressed('moves') || pressed('back')) { doClose(G); return; }
    const L = colList(col);
    if (pressed('up')) { row = (row + L.length - 1) % L.length; sfx('select'); }
    if (pressed('down')) { row = (row + 1) % L.length; sfx('select'); }
    if (pressed('left') || pressed('right')) { col = (col + (pressed('right') ? 1 : 3)) % 4; row = Math.min(row, colList(col).length - 1); sfx('select'); }
    if (pressed('confirm') || pressed('punch')) toggleTag(colList(col)[row]);
    if (pressed('kick')) { tags.length = 0; saveTags(); note = 'ALL TAGS CLEARED'; noteT = 1.2; sfx('back'); }
  }

  // ---------- drawing ----------
  let DRY = false;
  function cap(ctx, label, x, y, h, lit, FD) {
    ctx.font = Math.round(h * 0.55) + 'px ' + FD;
    if (label === '+') { if (!DRY) { ctx.fillStyle = '#9aa0aa'; ctx.textAlign = 'left'; ctx.fillText('+', x + 2, y); } return 14; }
    const w = Math.max(h, ctx.measureText(label).width + 12);
    if (DRY) return w + 4;
    ctx.fillStyle = lit ? '#39ff6a' : '#d8dce3';
    ctx.beginPath(); ctx.roundRect ? ctx.roundRect(x, y - h / 2, w, h, 4) : ctx.rect(x, y - h / 2, w, h); ctx.fill();
    ctx.fillStyle = '#12141a'; ctx.textAlign = 'center'; ctx.fillText(label, x + w / 2, y + 1);
    return w + 4;
  }
  function partsRow(ctx, m, x, y, h, k, FD) {
    let cx = x;
    m.parts.forEach((p, i) => {
      if (i > 0) { if (!DRY) { ctx.fillStyle = i <= k ? '#39ff6a' : '#6d727c'; ctx.font = Math.round(h * 0.6) + 'px ' + FD; ctx.textAlign = 'left'; ctx.fillText('›', cx, y); } cx += Math.max(8, h * 0.6); }
      p.k.forEach((t) => { cx += cap(ctx, t, cx, y, h, i < k, FD); });
    });
    return cx - x;
  }
  // shrink the key caps until a long string fits maxW
  function fitH(ctx, m, h, maxW, FD) {
    DRY = true;
    try { while (h > 8 && partsRow(ctx, m, 0, 0, h, 0, FD) > maxW) h -= 1; } finally { DRY = false; }
    return h;
  }

  function drawPinned(ctx, G) {
    if (!tags.length || open || G.paused || G.state !== 'fight') return;
    const FD = G.FONT_DISPLAY, FB = G.FONT_BODY;
    ctx.save();
    ctx.textBaseline = 'middle';
    let y = 172;
    tags.forEach((id) => {
      const m = byId(id); if (!m) return;
      const p = prog[id] || { k: 0, doneT: -9, count: 0 };
      const done = G.t - p.doneT < 0.7;
      ctx.fillStyle = done ? 'rgba(57,255,106,0.28)' : 'rgba(8,9,13,0.62)';
      const ph = fitH(ctx, m, 15, 360, FD);
      DRY = true; const pw = Math.max(282, partsRow(ctx, m, 0, 0, ph, 0, FD)); DRY = false;
      const bw = pw + 30;
      ctx.fillRect(14, y - 15, bw, 40);
      ctx.fillStyle = done ? '#39ff6a' : '#f5c400'; ctx.fillRect(14, y - 15, 3, 40);
      ctx.font = '600 11px ' + FB; ctx.textAlign = 'left'; ctx.fillStyle = '#cfd3da';
      ctx.fillText(m.name.toUpperCase() + (p.count ? '   ×' + p.count : ''), 24, y - 5);
      partsRow(ctx, m, 24, y + 12, ph, p.k, FD);
      if (done) { ctx.font = '18px ' + FD; ctx.fillStyle = '#39ff6a'; ctx.textAlign = 'right'; ctx.fillText('✓', 14 + bw - 8, y + 4); }
      y += 46;
    });
    ctx.restore();
  }

  function drawList(ctx, G) {
    if (!open) return;
    const FD = G.FONT_DISPLAY, FB = G.FONT_BODY;
    ctx.save();
    ctx.fillStyle = 'rgba(5,6,10,0.9)'; ctx.fillRect(0, 0, 1280, 720);
    ctx.textBaseline = 'middle';
    ctx.font = '34px ' + FD; ctx.textAlign = 'left'; ctx.fillStyle = '#f5c400'; ctx.fillText('MOVE LIST', 48, 46);
    ctx.font = '600 14px ' + FB; ctx.fillStyle = '#aeb4bd';
    ctx.fillText('★ TAG A STRING TO PIN IT ON YOUR HUD (' + tags.length + '/' + MAX_TAGS + ').  → MEANS TOWARD YOUR OPPONENT.', 50, 80);
    const page = col >> 1;
    ctx.font = '600 13px ' + FB; ctx.textAlign = 'right'; ctx.fillStyle = '#f5c400';
    ctx.fillText('PAGE ' + (page + 1) + '/2  •  ' + (page ? 'COMBOS' : 'MOVES') + '   (← → TO FLIP)', 1236, 46);
    columns().forEach((cats, c) => {
      if ((c >> 1) !== page) return;
      const x0 = 40 + (c % 2) * 610;
      let y = 112, i = 0;
      cats.forEach((cat) => {
        ctx.font = '15px ' + FD; ctx.textAlign = 'left'; ctx.fillStyle = c ? '#ff2bd6' : '#39ff6a';
        ctx.fillText(cat.cat, x0 + 6, y); y += 24;
        cat.list.forEach((m) => {
          const on = open && c === col && i === row, tagged = tags.indexOf(m.id) >= 0;
          if (on) { ctx.fillStyle = 'rgba(245,196,0,0.95)'; ctx.fillRect(x0, y - 11, 590, 22); }
          ctx.font = '16px ' + FD; ctx.textAlign = 'left';
          ctx.fillStyle = tagged ? (on ? '#7a5a00' : '#f5c400') : (on ? '#12141a' : '#4a4f58');
          ctx.fillText(tagged ? '★' : '☆', x0 + 8, y + 1);
          ctx.font = '600 14px ' + FB; ctx.fillStyle = on ? '#12141a' : '#e7e9ee';
          ctx.fillText(m.name, x0 + 34, y + 1);
          partsRow(ctx, m, x0 + 250, y + 1, fitH(ctx, m, 18, 332, FD), 0, FD);
          y += 23; i++;
        });
        y += 6;
      });
    });
    ctx.font = '600 13px ' + FB; ctx.textAlign = 'left'; ctx.fillStyle = '#8a8f98';
    ctx.fillText('↑ ↓ PICK   ← → COLUMN   J / ENTER TAG   K CLEAR ALL TAGS   TAB / ESC CLOSE', 48, 694);
    if (noteT > 0) {
      ctx.globalAlpha = Math.min(1, noteT / 0.3);
      ctx.font = '18px ' + FD; ctx.textAlign = 'right'; ctx.fillStyle = '#39ff6a'; ctx.fillText(note, 1236, 694);
    }
    ctx.restore();
  }

  // ---------- touch / mouse inside the list ----------
  function setupPointer() {
    const cv = document.getElementById('game');
    if (!cv) return;
    cv.addEventListener('pointerdown', (ev) => {
      if (!open || !window.G) return;
      const r = cv.getBoundingClientRect();
      const px = (ev.clientX - r.left) * 1280 / r.width, py = (ev.clientY - r.top) * 720 / r.height;
      const c = (col >> 1) * 2 + (px < 640 ? 0 : 1);
      let y = 112, i = 0, hit = null;
      columns()[c].forEach((cat) => { y += 24; cat.list.forEach((m) => { if (Math.abs(py - y) < 11) hit = { m: m, i: i }; y += 23; i++; }); y += 6; });
      if (hit) { col = c; row = hit.i; toggleTag(hit.m); }
      else if (py > 670) doClose(window.G);
    });
  }

  // ---------- hook into UI ----------
  const U = window.UI;
  if (U) {
    const upd = U.update, hud = U.drawHUD, scr = U.drawScreen;
    U.update = function (dt, G) {
      noteT = Math.max(0, noteT - dt);
      if (G && G.state === 'fight' && !G.paused) track(G);
      if (open) { if (G.state !== 'fight' && G.state !== 'howto') open = false; else { menuInput(G); return; } }
      else if (G && pressed('moves') && canOpen(G)) { doOpen(G); return; }
      return upd.call(this, dt, G);
    };
    U.drawHUD = function (ctx, G) {
      hud.call(this, ctx, G);
      try { drawPinned(ctx, G); drawList(ctx, G); } catch (e) { /* never break the frame */ }
    };
    U.drawScreen = function (ctx, G) {
      scr.call(this, ctx, G);
      try { drawList(ctx, G); } catch (e) { /* */ }
    };
  }
  setupPointer();

  window.MoveList = { isOpen: () => open, tags: () => tags.slice(), tag: (id) => { const m = byId(id); if (m && tags.indexOf(id) < 0) toggleTag(m); },
    untag: (id) => { const m = byId(id); if (m && tags.indexOf(id) >= 0) toggleTag(m); }, progress: () => JSON.parse(JSON.stringify(prog)),
    recent: () => recent.map((r) => r.s), moves: allMoves };
})();
