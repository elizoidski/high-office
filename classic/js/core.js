// HIGH OFFICE — core: state, input, loop, fight flow. Loads LAST.
(function () {
  'use strict';
  const W = 1280, H = 720;
  const canvas = document.getElementById('game');
  const ctx = canvas.getContext('2d');

  // ---------- error-isolated module calls ----------
  const errored = {};
  function safe(tag, fn) {
    try { return fn(); } catch (e) {
      if (!errored[tag]) { errored[tag] = 1; console.error('[' + tag + ']', e); }
    }
  }
  const has = (n) => typeof window[n] !== 'undefined' && window[n];

  // ---------- Input ----------
  const KEYMAP = {
    ArrowLeft: 'left', KeyA: 'left', ArrowRight: 'right', KeyD: 'right',
    ArrowUp: 'up', KeyW: 'up', Space: 'up', ArrowDown: 'down', KeyS: 'down',
    KeyJ: 'punch', KeyK: 'kick', KeyL: 'block', KeyU: 'special', KeyI: 'super', KeyE: 'stash',
    KeyO: 'throw', KeyT: 'taunt', Tab: 'moves', KeyH: 'moves', ShiftLeft: 'block', ShiftRight: 'block',
    // arrow-key players: right-hand cluster on Z X C V B N
    KeyZ: 'punch', KeyX: 'kick', KeyC: 'block', KeyV: 'special', KeyB: 'super', KeyN: 'stash',
    Enter: 'confirm', NumpadEnter: 'confirm', Escape: 'back', KeyP: 'pause', Backspace: 'back'
  };
  const PAD = { 0: ['kick', 'confirm'], 1: ['block', 'back'], 2: ['punch'], 3: ['special'], 4: ['stash'],
    5: ['super'], 6: ['block'], 7: ['throw'], 8: ['moves'], 9: ['pause', 'confirm'], 10: ['taunt'], 11: ['super'],
    12: ['up'], 13: ['down'], 14: ['left'], 15: ['right'] };

  const Input = {
    _key: {}, _virt: {}, _pad: {}, _padPrev: {}, _queue: [], _pressed: {}, history: [],
    down(a) { return !!(this._key[a] || this._virt[a] || this._pad[a]); },
    pressed(a) { return !!this._pressed[a]; },
    anyPressed() { return Object.keys(this._pressed).length > 0; },
    setVirtual(a, on) { if (on && !this._virt[a]) this._queue.push(a); this._virt[a] = !!on; },
    tap(a) { this._queue.push(a); },
    seq(list, win) {
      const h = this.history; let i = list.length - 1;
      const now = G.t;
      for (let k = h.length - 1; k >= 0 && i >= 0; k--) {
        if (now - h[k].t > win) break;
        if (h[k].a === list[i]) i--; // lenient: other presses in between are ignored
      }
      return i < 0;
    },
    clearHistory() { this.history.length = 0; },
    _beginFrame() {
      // gamepad
      const pads = navigator.getGamepads ? navigator.getGamepads() : [];
      const now = {};
      for (const p of pads) {
        if (!p) continue;
        p.buttons.forEach((b, i) => { if (b && b.pressed && PAD[i]) PAD[i].forEach((a) => (now[a] = 1)); });
        const ax = p.axes[0] || 0, ay = p.axes[1] || 0;
        if (ax < -0.5) now.left = 1; if (ax > 0.5) now.right = 1;
        if (ay < -0.6) now.up = 1; if (ay > 0.6) now.down = 1;
      }
      for (const a in now) if (!this._padPrev[a]) this._queue.push(a);
      this._padPrev = now; this._pad = now;
      this._pressed = {};
      for (const a of this._queue) { this._pressed[a] = 1; this.history.push({ a, t: G.t }); }
      this._queue.length = 0;
      if (this.history.length > 40) this.history.splice(0, this.history.length - 40);
    }
  };
  addEventListener('keydown', (e) => {
    const a = KEYMAP[e.code];
    if (!a) return;
    e.preventDefault();
    if (!e.repeat) Input._queue.push(a);
    Input._key[a] = 1;
  });
  addEventListener('keyup', (e) => { const a = KEYMAP[e.code]; if (a) { Input._key[a] = 0; } });
  addEventListener('blur', () => { Input._key = {}; Input._virt = {}; });

  // ---------- state ----------
  const G = {
    W, H, FLOOR_Y: 600, ARENA_W: 2000,
    FONT_DISPLAY: '"Bungee", Impact, sans-serif',
    FONT_BODY: '"Rubik", Arial, sans-serif',
    t: 0, dt: 0, state: 'title', stateT: 0,
    ladderIndex: 0, best: 0, opponent: null,
    player: null, enemy: null, round: 1, wins: { p: 0, e: 0 }, timer: 99,
    fightPhase: 'intro', phaseT: 0, controlsEnabled: false, paused: false,
    cam: { x: 360, shake: 0, zoom: 1, zoomTarget: 1 },
    hitstop: 0, slowmo: 1, lastResult: null, matchTaken: 0,
    shake(px) { this.cam.shake = Math.max(this.cam.shake, px); },
    addHitstop(s) { this.hitstop = Math.max(this.hitstop, Math.min(s, 0.25)); },
    announce(text, sub, dur) { if (has('UI')) safe('UI.announce', () => UI.announce(text, sub || '', dur || 1.4)); },
    sfx(n) { if (has('SFX')) safe('SFX', () => SFX.play(n)); }
  };
  window.G = G;
  window.Input = Input;

  // ---------- persistence ----------
  function save() {
    try { localStorage.setItem('highoffice.best', String(G.best)); } catch (e) {}
  }
  try { G.best = Math.min(19, parseInt(localStorage.getItem('highoffice.best') || '0', 10) || 0); } catch (e) {}
  const hot = window.claude && window.claude.hot;
  if (hot && hot.snapshot) hot.snapshot(() => ({ best: G.best, ladderIndex: G.ladderIndex }));
  function applyHot(d) {
    if (d && typeof d.best === 'number') G.best = Math.max(G.best, Math.min(19, d.best | 0));
    if (d && typeof d.ladderIndex === 'number') G.ladderIndex = Math.min(19, d.ladderIndex | 0);
  }

  // ---------- flow ----------
  function setState(s) { G.state = s; G.stateT = 0; G.paused = false; }
  function setPhase(p) { G.fightPhase = p; G.phaseT = 0; }
  function music(track) { if (has('Music')) safe('Music', () => Music.start(track)); }
  function ladder() { return (has('ROSTER') && ROSTER.ladder) || []; }

  const Game = {
    toTitle() { setState('title'); music('menu'); },
    toHowTo() { setState('howto'); },
    toRoster() { setState('roster'); },
    toLadder() { G.opponent = ladder()[G.ladderIndex] || null; setState('ladder'); music('menu'); },
    newRun() { G.ladderIndex = 0; Game.toLadder(); },
    continueRun() { G.ladderIndex = G.best; Game.toLadder(); },
    toVersus() { G.opponent = ladder()[G.ladderIndex] || null; setState('versus'); G.sfx('select'); },
    // LAN versus: the host is P1 (keyboard), player 2 drives the right-hand fighter through Net.remote
    startVersus(d1, d2) {
      if (!has('Combat') || !d1 || !d2) return;
      G.versus = true;
      if (G._ladderSave == null) G._ladderSave = G.ladderIndex;
      G.ladderIndex = (Math.random() * 20) | 0; // a different stage each match when STAGE is set to ROTATE
      G.opponent = d2;
      G.player = Combat.createFighter(d1, 'p', 0, false);
      G.player.ctrl = Input;
      G.enemy = Combat.createFighter(d2, 'e', 0, false);
      G.enemy.ctrl = has('Net') ? Net.remote : null;
      G.round = 1; G.wins = { p: 0, e: 0 }; G.matchTaken = 0; G.lastResult = null;
      setState('fight');
      music('fight');
      startRound();
    },
    startFight() {
      if (!has('Combat') || !has('ROSTER')) { console.error('Combat/ROSTER missing'); return; }
      G.versus = false;
      G.opponent = ladder()[G.ladderIndex];
      G.player = Combat.createFighter(ROSTER.player, 'p', 0, false);
      G.player.ctrl = Input;
      G.enemy = Combat.createFighter(G.opponent, 'e', G.ladderIndex, true);
      G.round = 1; G.wins = { p: 0, e: 0 }; G.matchTaken = 0; G.lastResult = null;
      setState('fight');
      music(G.ladderIndex >= 17 ? 'boss' : 'fight');
      startRound();
    },
    afterVictory() {
      if (G.ladderIndex >= 19) { setState('champion'); music('victory'); return; }
      G.ladderIndex++;
      G.best = Math.max(G.best, G.ladderIndex); save();
      Game.toLadder();
    },
    retry() { Game.toVersus(); },
    togglePause() { if (G.state === 'fight') { G.paused = !G.paused; G.sfx(G.paused ? 'back' : 'confirm'); } },
    quitFight() { G.paused = false; if (G.versus && has('Net')) Net.toSelect(); else Game.toLadder(); }
  };
  window.Game = Game;

  function startRound() {
    safe('Combat.resetRound', () => Combat.resetRound(G));
    if (has('Stash')) safe('Stash.reset', () => Stash.reset(G));
    G.timer = 99; G.slowmo = 1; G.hitstop = 0; G.cam.zoomTarget = 1;
    G.controlsEnabled = false;
    G.player.taken = 0; G.enemy.taken = 0;
    G.cam.x = clampCam((G.player.x + G.enemy.x) / 2 - W / 2);
    setPhase('intro');
    G.announce('ROUND ' + G.round, G.round === 3 ? 'TIEBREAKER' : (G.opponent ? G.opponent.name.toUpperCase() : ''), 1.2);
    G.sfx('round');
    Input.clearHistory();
  }

  function clampCam(x) { return Math.max(0, Math.min(G.ARENA_W - W, x)); }

  let lastHp = { p: 0 };
  function updateFight(dt) {
    G.phaseT += dt;
    const p = G.player, e = G.enemy;
    if (!p || !e) return;
    const before = p.hp;

    // simulation
    const simDt = dt * G.slowmo;
    safe('Combat.update', () => Combat.update(simDt, G));
    if (has('Stash')) safe('Stash.update', () => Stash.update(simDt, G));
    if (p.hp < before) G.matchTaken += before - p.hp;

    // camera
    const target = clampCam((p.x + e.x) / 2 - W / 2);
    G.cam.x += (target - G.cam.x) * Math.min(1, dt * 6);

    switch (G.fightPhase) {
      case 'intro':
        if (G.phaseT > 1.3 && !G._fightCalled) {
          G._fightCalled = true;
          G.announce('SPARK IT!', '', 0.9); G.sfx('fight');
        }
        if (G.phaseT > 2.1) { setPhase('fight'); G.controlsEnabled = true; G._fightCalled = false; }
        break;
      case 'fight': {
        G.timer = Math.max(0, G.timer - dt);
        const pDown = p.hp <= 0, eDown = e.hp <= 0, timeUp = G.timer <= 0;
        if (pDown || eDown || timeUp) {
          G.controlsEnabled = false;
          let winner;
          if (pDown && eDown) winner = p.hp >= e.hp ? 'p' : 'e';
          else if (eDown) winner = 'p';
          else if (pDown) winner = 'e';
          else winner = (p.hp / p.maxHp) >= (e.hp / e.maxHp) ? 'p' : 'e';
          G.roundWinner = winner;
          G.wins[winner]++;
          G.slowmo = timeUp ? 1 : 0.35;
          G.announce(timeUp ? 'TIME!' : 'K.O.', '', 1.6);
          G.sfx(timeUp ? 'round' : 'ko');
          G.shake(timeUp ? 0 : 18);
          setPhase('roundEnd');
        }
        break;
      }
      case 'roundEnd':
        if (G.phaseT > 0.9) G.slowmo = 1;
        if (G.phaseT > 2.6) {
          if (G.versus && (G.wins.p >= 2 || G.wins.e >= 2)) { // LAN match over: no finisher, straight to the result
            const p1 = G.wins.p >= 2, w = p1 ? p : e;
            G.lastResult = { won: p1, versus: true, winner: p1 ? 1 : 2 };
            safe('setState', () => w.setState('victory'));
            G.announce((p1 ? 'PLAYER 1' : 'PLAYER 2') + ' WINS', String((w.def && w.def.name) || '').toUpperCase(), 2);
            G.sfx('cheer');
            G._overDelay = 2.4;
            setPhase('over');
          } else if (G.wins.p >= 2) {
            // deciding round won by player -> finisher chance
            e.hp = 0;
            safe('setState', () => e.setState('dizzy'));
            e.stunT = 99;
            safe('setState', () => p.setState('idle'));
            Input.clearHistory();
            G.announce("SMOKE 'EM OUT!", 'PICK A FINISHER  •  ↓  ↓  E', 1.8);
            G.sfx('cheer');
            setPhase('finishPrompt');
          } else if (G.wins.e >= 2) {
            endFight(false, false);
          } else {
            G.round++;
            startRound();
          }
        }
        break;
      case 'finishPrompt':
        if (has('Finishers')) { // drug finisher picker
          const r = safe('Finishers.prompt', () => Finishers.prompt(G));
          if (r === 'start') { setPhase('finisher'); safe('Finishers.start', () => Finishers.start(G)); }
          else if (r === 'timeout') { safe('setState', () => e.setState('ko')); e.stunT = 0; G.sfx('ko'); endFight(true, false, 1.6); }
          break;
        }
        if (Input.seq(['down', 'down', 'stash'], 1.6)) {
          setPhase('finisher');
          safe('setState', () => p.setState('stash'));
          p.stashItem = 'bong';
          G.sfx('bubble');
          G.cam.zoomTarget = 1.15;
        } else if (G.phaseT > 4.2) {
          safe('setState', () => e.setState('ko'));
          e.stunT = 0;
          G.sfx('ko');
          endFight(true, false, 1.6);
        }
        break;
      case 'finisher':
        if (has('Finishers') && Finishers.active()) {
          if (safe('Finishers.update', () => Finishers.update(G, dt))) { G.cam.zoomTarget = 1; endFight(true, true, 0); }
          break;
        }
        if (G.phaseT < 1.7 && p.state !== 'stash') { safe('setState', () => p.setState('stash')); p.stashItem = 'bong'; }
        if (G.phaseT > 0.7 && !G._hotboxed) {
          G._hotboxed = true;
          if (has('Stash')) safe('Stash.hotbox', () => Stash.hotbox(G, e.x, G.FLOOR_Y - 100));
          G.sfx('inhale');
        }
        if (G.phaseT > 1.9 && !G._greened) {
          G._greened = true;
          safe('setState', () => e.setState('greenout'));
          e.stunT = 99;
          safe('setState', () => p.setState('victory'));
          G.announce('GREENOUT!', (G.opponent ? G.opponent.short : '') + ' IS ON THE COUCH NOW', 2.4);
          G.sfx('greenout');
          G.shake(10);
        }
        if (G.phaseT > 5) { G._hotboxed = G._greened = false; G.cam.zoomTarget = 1; endFight(true, true, 0); }
        break;
      case 'over':
        if (G.phaseT > G._overDelay && G.versus) { setState('vsresult'); music('victory'); break; }
        if (G.phaseT > G._overDelay) {
          setState(G.lastResult.won ? 'victory' : 'defeat');
          music(G.lastResult.won ? 'victory' : 'menu');
        }
        break;
    }
  }

  function endFight(won, greenout, delay) {
    G.controlsEnabled = false;
    G.lastResult = { won, greenout, spotless: won && G.matchTaken <= 0 };
    if (won && G.lastResult.spotless && !greenout) G.announce('SPOTLESS SESH', 'NOT ONE HIT TAKEN', 1.6);
    if (won) { G.best = Math.max(G.best, Math.min(19, G.ladderIndex + 1)); save(); }
    if (won) safe('setState', () => G.player.setState('victory'));
    else safe('setState', () => G.enemy.setState('victory'));
    G._overDelay = delay == null ? 2.2 : delay;
    setPhase('over');
  }

  // ---------- render ----------
  function drawFight() {
    const z = G.cam.zoom;
    const sx = G.cam.shake ? (Math.random() * 2 - 1) * G.cam.shake : 0;
    const sy = G.cam.shake ? (Math.random() * 2 - 1) * G.cam.shake * 0.6 : 0;
    ctx.save();
    if (z !== 1) {
      const fy = G.FLOOR_Y - 150;
      ctx.translate(W / 2, fy); ctx.scale(z, z); ctx.translate(-W / 2, -fy);
    }
    ctx.translate(sx, sy);
    if (has('Stage')) safe('Stage.drawBack', () => Stage.drawBack(ctx, G));
    ctx.save();
    ctx.translate(-Math.round(G.cam.x), 0);
    if (has('Stage')) safe('Stage.drawMid', () => Stage.drawMid(ctx, G));
    if (has('Stash')) safe('Stash.drawWorldBack', () => Stash.drawWorldBack(ctx, G));
    safe('Combat.drawWorld', () => Combat.drawWorld(ctx, G));
    if (has('Finishers')) safe('Finishers.drawWorld', () => Finishers.drawWorld(ctx, G));
    if (has('Stash')) safe('Stash.drawWorldFront', () => Stash.drawWorldFront(ctx, G));
    ctx.restore();
    if (has('Stage')) safe('Stage.drawFront', () => Stage.drawFront(ctx, G));
    ctx.restore();
    if (has('Combat') && Combat.drawScreen) safe('Combat.drawScreen', () => Combat.drawScreen(ctx, G));
    if (has('Stash')) safe('Stash.drawScreen', () => Stash.drawScreen(ctx, G));
    if (has('Finishers')) safe('Finishers.drawScreen', () => Finishers.drawScreen(ctx, G));
    if (has('UI')) safe('UI.drawHUD', () => UI.drawHUD(ctx, G));
  }

  function drawFallback(msg) {
    ctx.fillStyle = '#0d0f14'; ctx.fillRect(0, 0, W, H);
    ctx.fillStyle = '#39ff6a'; ctx.font = '40px ' + G.FONT_DISPLAY; ctx.textAlign = 'center';
    ctx.fillText('HIGH OFFICE', W / 2, H / 2 - 20);
    ctx.fillStyle = '#ccc'; ctx.font = '18px ' + G.FONT_BODY; ctx.fillText(msg, W / 2, H / 2 + 24);
  }

  // ---------- loop ----------
  let last = performance.now();
  function frame(now) {
    let dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    G.t += dt; G.dt = dt; G.stateT += dt;
    Input._beginFrame();

    if (G.state === 'fight' && (Input.pressed('pause') || Input.pressed('back')) &&
        G.fightPhase !== 'over') Game.togglePause();

    const net = has('Net') && Net.owns(G.state);
    if (has('Net')) safe('Net.tick', () => Net.tick(dt));
    if (net) safe('Net.update', () => Net.update(dt));
    else if (has('UI')) safe('UI.update', () => UI.update(dt, G));

    if (G.state === 'fight' && !G.paused) {
      if (G.hitstop > 0) { G.hitstop -= dt; }
      else updateFight(dt);
      G.cam.shake = Math.max(0, G.cam.shake - dt * 40);
      G.cam.zoom += ((G.cam.zoomTarget || 1) - G.cam.zoom) * Math.min(1, dt * 5);
    } else if (G.state !== 'fight') {
      G.cam.zoom = 1; G.cam.shake = 0;
    }

    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, W, H);
    if (G.state === 'fight' && G.player) drawFight();
    else if (has('Net') && Net.owns(G.state)) safe('Net.draw', () => Net.draw(ctx));
    else if (has('UI')) safe('UI.drawScreen', () => UI.drawScreen(ctx, G));
    else drawFallback('Loading…');
    if (has('Net')) safe('Net.endFrame', () => Net.endFrame());
    requestAnimationFrame(frame);
  }

  // canvas click/tap -> confirm (UI may also add its own touch overlay)
  canvas.addEventListener('pointerdown', () => { if (G.state !== 'fight') Input.tap('confirm'); });

  function boot(data) {
    applyHot(data || {});
    if (has('Stage')) safe('Stage.init', () => Stage.init());
    if (has('UI')) safe('UI.init', () => UI.init(G));
    G.opponent = ladder()[G.ladderIndex] || null;
    requestAnimationFrame((t) => { last = t; requestAnimationFrame(frame); });
  }
  const fontsReady = (document.fonts && document.fonts.load)
    ? Promise.all([document.fonts.load('40px Bungee'), document.fonts.load('16px Rubik')]).catch(() => {})
    : Promise.resolve();
  Promise.race([fontsReady, new Promise((r) => setTimeout(r, 2500))]).then(() => {
    if (hot && hot.ready) hot.ready(boot); else boot((hot && hot.data) || {});
  });
})();
