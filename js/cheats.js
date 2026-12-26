// HIGH OFFICE — cheats: a hidden "BACK ROOM" cheat menu, opened by a secret 12-input code on the title
// screen or the pause menu. Wraps UI / Combat / Stash functions instead of editing them, so the game works
// exactly as before when no cheat is on. Exposes window.Cheats. Never touches G/Input/Game at load time.
(function () {
  'use strict';

  // The code (directions also work on WASD, E also on N): ← ← → → E ↓ ↑ J K J U E
  const CODE = ['left', 'left', 'right', 'right', 'stash', 'down', 'up', 'punch', 'kick', 'punch', 'special', 'stash'];
  const CODE_WINDOW = 9; // seconds to type it
  const KEY = 'highoffice.cheats';

  const ITEMS = () => (window.Stash && Array.isArray(window.Stash.ORDER)) ? window.Stash.ORDER :
    ['joint', 'vape', 'pipe', 'bubbler', 'cart', 'bong', 'acid', 'shrooms', 'peyote', 'adderall', 'fatty'];
  const itemName = (id) => {
    const it = window.Stash && window.Stash.ITEMS && window.Stash.ITEMS[id];
    return String((it && (it.short || it.name)) || id).toUpperCase();
  };

  // ---------- state ----------
  const C = {
    god: false, meter: false, oneHit: false, noGreen: false, timer: false, freezeAI: false,
    speed: 1, lowGrav: false, airJumps: false, size: 'normal', trip: false, rain: 'off', hitboxes: false,
    giveItem: 'fatty', unlocked: false
  };
  try { Object.assign(C, JSON.parse(localStorage.getItem(KEY) || '{}')); } catch (e) { /* fresh */ }
  function save() { try { localStorage.setItem(KEY, JSON.stringify(C)); } catch (e) { /* */ } }
  function anyOn() {
    return C.god || C.meter || C.oneHit || C.noGreen || C.timer || C.freezeAI || C.speed !== 1 || C.lowGrav ||
      C.airJumps || C.size !== 'normal' || C.trip || C.rain !== 'off' || C.hitboxes;
  }

  let open = false, sel = 0, openT = 0, toast = 0, toastText = '', lastCodeT = -99, rainT = 0;
  const g = () => window.G;
  const inp = () => window.Input;
  const pressed = (a) => { const I = inp(); return !!(I && I.pressed && I.pressed(a)); };
  function sfx(n) { try { if (window.SFX) window.SFX.play(n); } catch (e) { /* */ } }
  function say(t) { toastText = t; toast = 1.6; }

  const cyc = (list, v, d) => list[(list.indexOf(v) + d + list.length) % list.length];
  const SPEEDS = [0.5, 0.75, 1, 1.5, 2];
  const SIZES = ['tiny', 'normal', 'giant'];
  const onoff = (v) => (v ? 'ON' : 'OFF');

  function giveNow() {
    const G = g(), p = G && G.player, S = window.Stash;
    if (!G || G.state !== 'fight' || !p || !S || !S.pickups) { say('ONLY DURING A FIGHT'); sfx('back'); return; }
    S.pickups.push(mkPickup(C.giveItem, p.x, G.FLOOR_Y, true));
    const ok = S.tryUse(p, G);
    if (!ok) S.pickups.pop();
    say(ok ? itemName(C.giveItem) + ' — ENJOY' : 'CAN’T USE IT RIGHT NOW');
  }
  function unlockRungs() {
    const G = g(); if (!G) return;
    G.best = 19;
    try { localStorage.setItem('highoffice.best', '19'); } catch (e) { /* */ }
    say('ALL 20 RUNGS UNLOCKED'); sfx('cheer');
  }
  function resetAll() {
    Object.assign(C, { god: false, meter: false, oneHit: false, noGreen: false, timer: false, freezeAI: false, speed: 1,
      lowGrav: false, airJumps: false, size: 'normal', trip: false, rain: 'off', hitboxes: false });
    setTrip(false); save(); say('ALL CHEATS OFF');
  }

  // rows: [label, value(), change(dir)]  (dir 0 = confirm)
  const ROWS = [
    ['GOD MODE', () => onoff(C.god), () => { C.god = !C.god; }],
    ['INFINITE CONTACT HIGH', () => onoff(C.meter), () => { C.meter = !C.meter; }],
    ['ONE-HIT KO', () => onoff(C.oneHit), () => { C.oneHit = !C.oneHit; }],
    ['NEVER GREEN OUT', () => onoff(C.noGreen), () => { C.noGreen = !C.noGreen; }],
    ['FREEZE THE CLOCK', () => onoff(C.timer), () => { C.timer = !C.timer; }],
    ['FREEZE OPPONENT', () => onoff(C.freezeAI), () => { C.freezeAI = !C.freezeAI; }],
    ['GAME SPEED', () => C.speed + 'x', (d) => { C.speed = cyc(SPEEDS, C.speed, d || 1); }],
    ['LOW GRAVITY', () => onoff(C.lowGrav), () => { C.lowGrav = !C.lowGrav; }],
    ['INFINITE AIR JUMPS', () => onoff(C.airJumps), () => { C.airJumps = !C.airJumps; }],
    ['PLAYER SIZE', () => C.size.toUpperCase(), (d) => { C.size = cyc(SIZES, C.size, d || 1); }],
    ['PERMA-TRIP', () => onoff(C.trip), () => { C.trip = !C.trip; setTrip(C.trip); }],
    ['ITEM RAIN', () => C.rain === 'off' ? 'OFF' : C.rain === 'random' ? 'RANDOM' : itemName(C.rain),
      (d) => { C.rain = cyc(['off', 'random'].concat(ITEMS()), C.rain, d || 1); }],
    ['GIVE ITEM NOW', () => '◀ ' + itemName(C.giveItem) + ' ▶', (d) => { if (d) C.giveItem = cyc(ITEMS(), C.giveItem, d); else giveNow(); }],
    ['SHOW HITBOXES', () => onoff(C.hitboxes), () => { C.hitboxes = !C.hitboxes; }],
    ['UNLOCK ALL RUNGS', () => '', (d) => { if (!d) unlockRungs(); }],
    ['ALL CHEATS OFF', () => '', (d) => { if (!d) resetAll(); }],
    ['CLOSE', () => '', (d) => { if (!d) close(); }]
  ];

  function close() { open = false; save(); sfx('back'); }

  // ---------- secret code (strict: the last 12 presses, in order, within the window) ----------
  function codeEntered() {
    const I = inp(), G = g();
    if (!I || !Array.isArray(I.history) || !G) return false;
    const h = I.history, n = CODE.length;
    if (h.length < n) return false;
    const tail = h.slice(h.length - n);
    if (tail[n - 1].t !== G.t && G.t - tail[n - 1].t > 0.05) return false; // only on the frame it completes
    if (tail[n - 1].t - tail[0].t > CODE_WINDOW || tail[n - 1].t <= lastCodeT) return false;
    for (let i = 0; i < n; i++) if (tail[i].a !== CODE[i]) return false;
    lastCodeT = tail[n - 1].t;
    return true;
  }

  // ---------- effects ----------
  const TRIP_BUFFS = [
    { id: 'acid', foeTime: 0.75, meterGain: 1.5 },
    { id: 'shrooms', dodge: 0.3, dmg: 0.9 },
    { id: 'peyote' }
  ];
  function setTrip(on) {
    const G = g(), p = G && G.player;
    if (!p || !Array.isArray(p.buffs)) return;
    p.buffs = p.buffs.filter((b) => !(b && b.cheat));
    if (on) TRIP_BUFFS.forEach((b) => p.buffs.push(Object.assign({ dur: 99999, t: 0.5, match: true, cheat: true }, b)));
  }
  function mkPickup(id, x, y, landed) {
    return { id: id, x: x, y: y, vy: 0, rot: 0, vr: (Math.random() - 0.5) * 6, chute: false, chuteT: 0,
      landed: !!landed, touched: !!landed, life: 12, age: 0, landT: landed ? 1 : 0, seed: Math.random() * 10 };
  }

  function preSim(G) {
    const p = G.player, e = G.enemy;
    if (!p || !e) return;
    p.dmgScale = C.oneHit ? 60 : 1;
    if (C.timer) G.timer = 99;
    if (C.trip && !(p.buffs || []).some((b) => b && b.cheat)) setTrip(true);
    if (!C.trip && (p.buffs || []).some((b) => b && b.cheat)) setTrip(false);
    if (window.Combat) window.Combat.debug = !!C.hitboxes;
  }
  function postSim(G, dt) {
    const p = G.player, e = G.enemy;
    if (!p || !e) return;
    if (C.god && p.hp > 0) p.hp = p.maxHp;
    if (C.meter) p.meter = 100;
    if (C.noGreen) p.high = 0;
    if (C.airJumps && p.state === 'jump') p.dj = false;
    if ((C.airJumps || C.lowGrav) && p.y < 90) { p.y = 90; if (p.vy < 0) p.vy = 0; } // ceiling: stay on screen
    if (C.lowGrav) [p, e].forEach((f) => { if (!f.onGround && f.state !== 'ko') f.vy -= 1450 * dt; });
  }

  // ---------- wrap the modules (they exist: cheats.js loads after ui.js, before core.js) ----------
  const Cb = window.Combat, St = window.Stash, U = window.UI;
  if (Cb && typeof Cb.update === 'function') {
    const orig = Cb.update;
    Cb.update = function (dt, G) {
      G = G || g();
      if (G) preSim(G);
      orig.call(this, dt * C.speed, G);
      if (G) postSim(G, dt * C.speed);
    };
    const AIp = Cb.AIController && Cb.AIController.prototype;
    if (AIp && typeof AIp.think === 'function') {
      const think = AIp.think;
      AIp.think = function (dt, on) {
        if (C.freezeAI) { this.held = {}; this.press = {}; this.plan = null; return; }
        return think.call(this, dt, on);
      };
    }
  }
  if (St) {
    if (typeof St.update === 'function') {
      const orig = St.update;
      St.update = function (dt, G) {
        G = G || g();
        orig.call(this, dt * C.speed, G);
        if (!G) return;
        if (C.god && G.player && G.player.hp > 0) G.player.hp = G.player.maxHp; // after regen/fatty clamps
        if (C.noGreen && G.player) G.player.high = 0;
        if (C.rain !== 'off' && G.fightPhase === 'fight' && St.pickups) {
          rainT -= dt * C.speed;
          if (rainT <= 0 && St.pickups.length < 5) {
            rainT = 1.4;
            const list = ITEMS();
            const id = C.rain === 'random' ? list[(Math.random() * list.length) | 0] : C.rain;
            const cx = (G.cam && G.cam.x) || 0;
            St.pickups.push(mkPickup(id, Math.max(80, Math.min((G.ARENA_W || 2000) - 80, cx + 120 + Math.random() * 1040)), -70, false));
          }
        }
      };
    }
    if (typeof St.mods === 'function') {
      const orig = St.mods;
      St.mods = function (f) {
        const m = orig.call(this, f);
        const G = g();
        if (C.size !== 'normal' && G && f && f === G.player && m) {
          const out = Object.assign({}, m);
          out.size = (out.size || 1) * (C.size === 'giant' ? 1.5 : 0.65);
          return out;
        }
        return m;
      };
    }
    if (typeof St.reset === 'function') {
      const orig = St.reset;
      St.reset = function (G) { orig.call(this, G); rainT = 1.5; };
    }
  }
  if (U) {
    const upd = U.update, hud = U.drawHUD, scr = U.drawScreen;
    U.update = function (dt, G) {
      toast = Math.max(0, toast - dt);
      if (open) { openT += dt; menuInput(G); return; }
      const canEnter = G && (G.state === 'title' || (G.state === 'fight' && G.paused));
      if (canEnter && codeEntered()) {
        open = true; sel = 0; openT = 0;
        if (!C.unlocked) { C.unlocked = true; save(); }
        sfx('super'); say('WELCOME TO THE BACK ROOM');
        return;
      }
      return upd.call(this, dt, G);
    };
    U.drawHUD = function (ctx, G) {
      hud.call(this, ctx, G);
      if (anyOn() && !open) {
        ctx.save();
        ctx.font = '12px ' + ((G && G.FONT_DISPLAY) || 'Impact');
        ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.lineWidth = 4; ctx.strokeStyle = 'rgba(0,0,0,0.85)'; ctx.strokeText('CHEATS ACTIVE', 640, 704);
        ctx.fillStyle = '#ff2bd6'; ctx.fillText('CHEATS ACTIVE', 640, 704);
        ctx.restore();
      }
      drawMenu(ctx, G);
    };
    U.drawScreen = function (ctx, G) { scr.call(this, ctx, G); drawMenu(ctx, G); };
  }

  function menuInput(G) {
    // core toggles pause on Esc/P during a fight before we run: that also closes the menu
    if (G.state === 'fight' && !G.paused) { open = false; save(); return; }
    if (openT < 0.15) return;
    if (pressed('back')) { close(); return; }
    if (pressed('up')) { sel = (sel + ROWS.length - 1) % ROWS.length; sfx('select'); }
    if (pressed('down')) { sel = (sel + 1) % ROWS.length; sfx('select'); }
    let d = null;
    if (pressed('left')) d = -1; else if (pressed('right')) d = 1; else if (pressed('confirm') || pressed('punch')) d = 0;
    if (d !== null) {
      const r = ROWS[sel];
      const before = r[1]();
      r[2](d);
      if (r[0] !== 'CLOSE') { sfx(r[1]() !== before || d === 0 ? 'confirm' : 'select'); save(); }
    }
  }

  // ---------- drawing ----------
  function drawMenu(ctx, G) {
    const FD = (G && G.FONT_DISPLAY) || 'Impact, sans-serif', FB = (G && G.FONT_BODY) || 'Arial, sans-serif';
    if (toast > 0) {
      ctx.save();
      ctx.globalAlpha = Math.min(1, toast / 0.3);
      ctx.font = '22px ' + FD; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
      ctx.lineWidth = 6; ctx.strokeStyle = '#0d0f14'; ctx.strokeText(toastText, 640, open ? 676 : 640);
      ctx.fillStyle = '#39ff6a'; ctx.fillText(toastText, 640, open ? 676 : 640);
      ctx.restore();
    }
    if (!open) return;
    const t = (G && G.t) || 0;
    ctx.save();
    ctx.fillStyle = 'rgba(4,5,9,0.86)'; ctx.fillRect(0, 0, 1280, 720);
    const x = 300, y = 40, w = 680, h = 610;
    ctx.fillStyle = '#12141b'; ctx.fillRect(x, y, w, h);
    const hue = (t * 80) % 360;
    ctx.strokeStyle = 'hsl(' + hue + ',100%,60%)'; ctx.lineWidth = 3; ctx.strokeRect(x, y, w, h);
    ctx.textBaseline = 'middle';
    ctx.font = '34px ' + FD; ctx.textAlign = 'center';
    ctx.fillStyle = 'hsl(' + hue + ',100%,65%)'; ctx.fillText('THE BACK ROOM', 640, y + 36);
    ctx.font = '600 13px ' + FB; ctx.fillStyle = '#8a8f98';
    ctx.fillText('NOBODY SAW YOU COME IN HERE.   ↑ ↓ PICK   ← → / ENTER CHANGE   ESC CLOSE', 640, y + 66);
    const rh = 30;
    ROWS.forEach((r, i) => {
      const ry = y + 96 + i * rh;
      const on = i === sel;
      if (on) {
        ctx.fillStyle = 'rgba(245,196,0,0.95)'; ctx.fillRect(x + 20, ry - rh / 2 + 2, w - 40, rh - 4);
      }
      ctx.textAlign = 'left'; ctx.font = '16px ' + FD;
      ctx.fillStyle = on ? '#12141a' : '#e7e9ee'; ctx.fillText(r[0], x + 36, ry);
      const v = r[1]();
      if (v) {
        ctx.textAlign = 'right';
        ctx.fillStyle = on ? '#12141a' : (v === 'OFF' ? '#6d727c' : '#39ff6a');
        ctx.fillText(v, x + w - 36, ry);
      }
    });
    ctx.restore();
  }

  window.Cheats = { state: C, isOpen: () => open, open: () => { open = true; sel = 0; openT = 0; }, close: close, CODE: CODE.slice() };
})();
