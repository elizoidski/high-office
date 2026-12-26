// HIGH OFFICE — LAN 2-player. Exposes window.Net.
// The HOST's browser runs the whole game; player 2 (the GUEST) sees a live video stream of the host's screen and
// sends their key presses back. Both browsers find each other through the small LAN server (lan/lan-server.ps1,
// started with "Start LAN Server.cmd"), then talk directly with WebRTC: picture + sound one way, inputs the other.
(function () {
  'use strict';
  const W = 1280, H = 720;
  const OWN = { lan: 1, vsselect: 1, vsresult: 1, netguest: 1 };
  const SEND = ['left', 'right', 'up', 'down', 'punch', 'kick', 'block', 'special', 'super', 'stash', 'throw', 'taunt', 'confirm', 'pause'];
  const GREEN = '#39ff6a', PINK = '#ff2bd6', ORANGE = '#ffb347';

  let mode = null;            // 'host' | 'guest' | null
  let ws = null, pc = null, dc = null, info = null, checked = false;
  let status = '', err = '', sel = 0, video = null, note = null, leaveT = -9;
  let roster = [], cur = [0, 1], locked = [false, false], startT = -1, result = null;
  let lastSent = '', lastSendT = 0;

  // player 2's controller on the host: same shape as Input (down / pressed / history)
  const remote = {
    held: {}, frame: {}, history: [], lastT: 0,
    down(a) { return !!this.held[a]; },
    pressed(a) { return !!this.frame[a]; },
    reset() { this.held = {}; this.frame = {}; this.history.length = 0; }
  };

  const g = () => window.G;
  const In = () => window.Input;
  function sfx(n) { try { if (window.SFX) window.SFX.play(n); } catch (e) { /* */ } }
  function setState(s) { const G = g(); G.state = s; G.stateT = 0; G.paused = false; }
  function font(px) { return px + 'px ' + ((g() && g().FONT_DISPLAY) || 'Impact, sans-serif'); }
  function body(px) { return px + 'px ' + ((g() && g().FONT_BODY) || 'Arial, sans-serif'); }

  // ---------------------------------------------------------------- lobby
  function open() {
    err = ''; status = ''; sel = 0; checked = false; info = null;
    setState('lan');
    if (location.protocol === 'http:' || location.protocol === 'https:') {
      fetch('/lan-info', { cache: 'no-store' }).then((r) => (r.ok ? r.json() : null)).then((j) => { info = j; checked = true; })
        .catch(() => { checked = true; });
    } else checked = true;
  }
  function lobbyItems() {
    if (mode) return [{ label: 'CANCEL', fn: () => { teardown(); err = ''; } }];
    const out = [];
    if (info) { out.push({ label: 'HOST A MATCH', fn: hostMatch }); out.push({ label: 'JOIN A MATCH', fn: joinMatch }); }
    out.push({ label: 'BACK', fn: leaveToTitle });
    return out;
  }
  function leaveToTitle() { teardown(); if (window.Game) window.Game.toTitle(); }

  function connect(role) {
    const url = (location.protocol === 'https:' ? 'wss://' : 'ws://') + location.host + '/ws?role=' + role;
    try { ws = new WebSocket(url); } catch (e) { err = 'Could not reach the LAN server.'; mode = null; return; }
    ws.onmessage = (e) => { let m = null; try { m = JSON.parse(e.data); } catch (x) { return; } onSignal(m); };
    ws.onerror = () => { if (!dcOpen()) { err = 'Could not reach the LAN server. Is "Start LAN Server" still running?'; teardown(true); } };
    ws.onclose = () => { ws = null; };
  }
  function hostMatch() { mode = 'host'; err = ''; status = 'WAITING FOR PLAYER 2...'; sfx('confirm'); connect('host'); }
  function joinMatch() { mode = 'guest'; err = ''; status = 'LOOKING FOR THE HOST...'; sfx('confirm'); connect('guest'); }
  function sig(o) { if (ws && ws.readyState === 1) ws.send(JSON.stringify(o)); }
  function dcOpen() { return !!(dc && dc.readyState === 'open'); }

  function onSignal(m) {
    switch (m.t) {
      case 'busy': err = mode === 'host' ? 'Someone is already hosting on this server.' : 'That match is already full.'; teardown(true); break;
      case 'no-host': status = 'NO HOST YET. WAITING FOR THEM TO PICK HOST...'; break;
      case 'host-ready': status = 'HOST FOUND. CONNECTING...'; break;
      case 'peer-joined': if (mode === 'host' && !pc) startHost(); break;
      case 'peer-left': peerLeft(); break;
      case 'offer': if (mode === 'guest') startGuest(m.sdp); break;
      case 'answer': if (pc && mode === 'host') pc.setRemoteDescription(m.sdp).then(tuneSender).catch(fail); break;
      case 'ice': if (pc && m.c) pc.addIceCandidate(m.c).catch(() => {}); break;
    }
  }
  function fail(e) { err = 'Connection failed: ' + ((e && e.message) || e); teardown(true); }

  // the host knows its own LAN address, so it swaps Chrome's private ".local" names for it: works even where mDNS is blocked
  function expand(c) {
    const out = [c];
    if (mode === 'host' && info && info.ips && /\s[0-9a-f-]+\.local\s/i.test(c.candidate)) {
      info.ips.forEach((ip) => out.push({ candidate: c.candidate.replace(/\s[0-9a-f-]+\.local\s/i, ' ' + ip + ' '), sdpMid: c.sdpMid, sdpMLineIndex: c.sdpMLineIndex }));
    }
    return out;
  }
  function newPeer() {
    pc = new RTCPeerConnection({ iceServers: [] });
    pc.onicecandidate = (e) => { if (e.candidate) expand(e.candidate.toJSON ? e.candidate.toJSON() : e.candidate).forEach((c) => sig({ t: 'ice', c: c })); };
    pc.onconnectionstatechange = () => {
      if (!pc) return;
      if (pc.connectionState === 'failed') { err = 'Could not connect directly. Both devices need to be on the same network.'; teardown(true); }
    };
  }
  async function startHost() {
    status = 'PLAYER 2 FOUND. CONNECTING...';
    try {
      newPeer();
      const canvas = document.getElementById('game');
      const stream = canvas.captureStream(60);
      stream.getVideoTracks().forEach((t) => { try { t.contentHint = 'motion'; } catch (e) { /* */ } pc.addTrack(t, stream); });
      try { const as = window.SFX && window.SFX.audioStream && window.SFX.audioStream(); if (as) as.getAudioTracks().forEach((t) => pc.addTrack(t, stream)); } catch (e) { /* */ }
      dc = pc.createDataChannel('input', { ordered: true });
      wire();
      await pc.setLocalDescription(await pc.createOffer());
      sig({ t: 'offer', sdp: pc.localDescription });
    } catch (e) { fail(e); }
  }
  function tuneSender() {
    try {
      pc.getSenders().forEach((s) => {
        if (!s.track || s.track.kind !== 'video') return;
        const p = s.getParameters(); if (!p.encodings || !p.encodings.length) p.encodings = [{}];
        p.encodings[0].maxBitrate = 8000000; p.encodings[0].maxFramerate = 60; p.degradationPreference = 'maintain-framerate';
        s.setParameters(p).catch(() => {});
      });
    } catch (e) { /* */ }
  }
  async function startGuest(sdp) {
    try {
      newPeer();
      pc.ontrack = (e) => { showVideo(e.streams && e.streams[0] ? e.streams[0] : new MediaStream([e.track])); try { e.receiver.playoutDelayHint = 0; e.receiver.jitterBufferTarget = 0; } catch (x) { /* */ } };
      pc.ondatachannel = (e) => { dc = e.channel; wire(); };
      await pc.setRemoteDescription(sdp);
      await pc.setLocalDescription(await pc.createAnswer());
      sig({ t: 'answer', sdp: pc.localDescription });
    } catch (e) { fail(e); }
  }
  function wire() {
    dc.onopen = () => {
      sfx('fight');
      if (mode === 'host') toSelect();
      else { setState('netguest'); status = ''; try { if (window.Music) window.Music.stop(); } catch (e) { /* */ } }
    };
    dc.onclose = () => peerLeft();
    dc.onmessage = (e) => { if (mode === 'host') onRemote(e.data); };
  }
  function onRemote(data) {
    let m = null; try { m = JSON.parse(data); } catch (e) { return; }
    const G = g(), held = {};
    (m.d || []).forEach((a) => { if (SEND.indexOf(a) >= 0) held[a] = 1; });
    remote.held = held;
    (m.p || []).forEach((a) => {
      if (SEND.indexOf(a) < 0) return;
      remote.frame[a] = 1;
      const t = Math.max(G.t, remote.lastT + 1e-6); remote.lastT = t;
      remote.history.push({ a: a, t: t });
    });
    if (remote.history.length > 40) remote.history.splice(0, remote.history.length - 40);
  }
  function peerLeft() {
    if (!mode) return;
    const was = mode;
    teardown(true);
    err = was === 'host' ? 'PLAYER 2 LEFT THE MATCH.' : 'THE HOST LEFT THE MATCH.';
    setState('lan');
  }
  function teardown(keepErr) {
    try { if (dc) { dc.onclose = null; dc.close(); } } catch (e) { /* */ }
    try { if (pc) pc.close(); } catch (e) { /* */ }
    try { if (ws) { ws.onclose = null; ws.close(); } } catch (e) { /* */ }
    dc = pc = ws = null; mode = null; status = ''; if (!keepErr) err = '';
    remote.reset(); hideVideo();
    const G = g();
    if (G) { G.versus = false; if (G._ladderSave != null) { G.ladderIndex = G._ladderSave; G._ladderSave = null; } }
  }

  // ---------------------------------------------------------------- guest: video + sending inputs
  function showVideo(stream) {
    const wrap = document.getElementById('wrap') || document.body;
    if (!video) {
      video = document.createElement('video');
      video.autoplay = true; video.playsInline = true;
      Object.assign(video.style, { position: 'absolute', inset: '0', width: '100%', height: '100%', objectFit: 'contain', background: '#000', zIndex: 5, pointerEvents: 'none' });
      wrap.appendChild(video);
      note = document.createElement('div');
      Object.assign(note.style, { position: 'absolute', left: '50%', bottom: '2%', transform: 'translateX(-50%)', zIndex: 6, pointerEvents: 'none',
        font: '600 13px Rubik, Arial, sans-serif', color: '#dfe3ea', background: 'rgba(7,8,11,0.7)', padding: '6px 12px', borderRadius: '8px' });
      wrap.appendChild(note);
    }
    if (video.srcObject !== stream) video.srcObject = stream;
    video.muted = false;
    const p = video.play();
    if (p && p.catch) p.catch(() => { video.muted = true; video.play().catch(() => {}); });
    setNote('YOU ARE PLAYER 2 (RIGHT SIDE)  •  ESC TWICE TO LEAVE');
  }
  function setNote(t) { if (note) { note.textContent = t; note.style.display = t ? 'block' : 'none'; } }
  function hideVideo() {
    if (video) { try { video.srcObject = null; } catch (e) { /* */ } video.remove(); video = null; }
    if (note) { note.remove(); note = null; }
  }
  function guestTick() {
    const I = In(), G = g();
    if (video && video.muted && I.anyPressed()) { video.muted = false; }
    if (I.pressed('back')) { // Esc twice leaves
      if (G.t - leaveT < 1.5) { leaveToTitle(); return; }
      leaveT = G.t; setNote('PRESS ESC AGAIN TO LEAVE THE MATCH');
    } else if (leaveT > 0 && G.t - leaveT > 1.5) { leaveT = -9; setNote('YOU ARE PLAYER 2 (RIGHT SIDE)  •  ESC TWICE TO LEAVE'); }
    if (!dcOpen()) return;
    const d = SEND.filter((a) => I.down(a));
    const p = SEND.filter((a) => I.pressed(a));
    const key = d.join(',');
    if (p.length || key !== lastSent || G.t - lastSendT > 0.2) {
      try { dc.send(JSON.stringify({ d: d, p: p })); } catch (e) { /* */ }
      lastSent = key; lastSendT = G.t;
    }
  }

  // ---------------------------------------------------------------- host: character select + results
  function list() {
    const R = window.ROSTER;
    return R ? [R.player].concat(R.ladder || []).filter(Boolean) : [];
  }
  function toSelect() {
    roster = list(); locked = [false, false]; startT = -1;
    if (cur[1] >= roster.length) cur = [0, 1];
    setState('vsselect');
    try { if (window.Music) window.Music.start('menu'); } catch (e) { /* */ }
  }
  const COLS = 7;
  function moveCur(i, a) {
    if (locked[i]) return;
    const n = roster.length, c = cur[i];
    let nx = c;
    if (a === 'left') nx = c % COLS === 0 ? Math.min(n - 1, c + COLS - 1) : c - 1;
    if (a === 'right') nx = (c % COLS === COLS - 1 || c === n - 1) ? c - (c % COLS) : c + 1;
    if (a === 'up') nx = c - COLS >= 0 ? c - COLS : c;
    if (a === 'down') nx = c + COLS < n ? c + COLS : c;
    if (nx !== c) { cur[i] = nx; sfx('select'); }
  }
  function selectTick() {
    const I = In(), G = g();
    const srcs = [(a) => I.pressed(a), (a) => remote.pressed(a)];
    for (let i = 0; i < 2; i++) {
      ['left', 'right', 'up', 'down'].forEach((a) => { if (srcs[i](a)) moveCur(i, a); });
      if (srcs[i]('confirm') || srcs[i]('punch')) { if (!locked[i]) { locked[i] = true; sfx('confirm'); } }
      if (i === 1 && (srcs[1]('block') || srcs[1]('kick'))) { if (locked[1]) { locked[1] = false; startT = -1; sfx('back'); } }
    }
    if (I.pressed('back')) {
      if (locked[0]) { locked[0] = false; startT = -1; sfx('back'); }
      else { leaveToTitle(); return; }
    }
    if (locked[0] && locked[1]) {
      if (startT < 0) startT = G.t;
      else if (G.t - startT > 0.8) { startT = -1; if (window.Game && window.Game.startVersus) window.Game.startVersus(roster[cur[0]], roster[cur[1]]); }
    } else startT = -1;
  }
  function resultTick() {
    const I = In();
    if (I.pressed('confirm') || remote.pressed('confirm')) { sfx('confirm'); toSelect(); }
    else if (I.pressed('back')) leaveToTitle();
  }

  // ---------------------------------------------------------------- drawing
  function bg(c, G) {
    const gr = c.createLinearGradient(0, 0, 0, H);
    gr.addColorStop(0, '#120a1f'); gr.addColorStop(1, '#05060a');
    c.fillStyle = gr; c.fillRect(0, 0, W, H);
    c.globalAlpha = 0.08; c.strokeStyle = PINK; c.lineWidth = 1;
    for (let x = ((G.t * 30) % 64) - 64; x < W; x += 64) { c.beginPath(); c.moveTo(x, 0); c.lineTo(x + 200, H); c.stroke(); }
    c.globalAlpha = 1;
  }
  function text(c, s, x, y, f, col, align) { c.font = f; c.textAlign = align || 'center'; c.textBaseline = 'middle'; c.fillStyle = col; c.fillText(s, x, y); }
  function drawLobby(c, G) {
    bg(c, G);
    text(c, 'LAN 2-PLAYER', W / 2, 110, font(54), GREEN);
    text(c, 'TWO DEVICES ON THE SAME WI-FI OR NETWORK. ONE HOSTS, THE OTHER JOINS.', W / 2, 160, body(18), '#cfd3da');
    let y = 230;
    if (!checked) text(c, 'CHECKING FOR THE LAN SERVER...', W / 2, y, body(20), '#cfd3da');
    else if (!info) {
      const lines = ['LAN play needs the little server that comes with the game.',
        '1. On the host PC, open the high-office folder and double-click  "Start LAN Server".',
        '2. It opens the game at http://localhost:8777 and prints an address like http://192.168.x.x:8777.',
        '3. Player 2 opens that address on their PC, picks LAN 2-PLAYER, then JOIN.'];
      lines.forEach((l, i) => text(c, l, W / 2, y + i * 34, body(i ? 18 : 20), i ? '#e4e6ea' : ORANGE));
      y += lines.length * 34 + 20;
    } else {
      const ips = (info.ips || []).map((ip) => 'http://' + ip + ':' + info.port);
      text(c, 'PLAYER 2 OPENS:  ' + (ips.join('   or   ') || '(no network address found)'), W / 2, y, font(22), PINK);
      text(c, 'then picks LAN 2-PLAYER  →  JOIN. Keep this window visible while you play.', W / 2, y + 36, body(17), '#cfd3da');
      y += 90;
    }
    if (status) text(c, status, W / 2, y + 10, font(24), GREEN), y += 50;
    if (err) text(c, err, W / 2, y + 10, body(19), '#ff6a6a'), y += 44;
    const items = lobbyItems();
    if (sel >= items.length) sel = items.length - 1;
    items.forEach((it, i) => {
      const yy = 470 + i * 62, on = i === sel;
      c.fillStyle = on ? 'rgba(57,255,106,0.18)' : 'rgba(255,255,255,0.05)';
      c.fillRect(W / 2 - 220, yy - 24, 440, 48);
      if (on) { c.strokeStyle = GREEN; c.lineWidth = 3; c.strokeRect(W / 2 - 220, yy - 24, 440, 48); }
      text(c, it.label, W / 2, yy, font(24), on ? '#ffffff' : '#aab0bb');
    });
  }
  function drawSelect(c, G) {
    bg(c, G);
    text(c, 'LAN VERSUS: PICK YOUR FIGHTER', W / 2, 52, font(34), GREEN);
    text(c, 'P1: ARROWS/WASD + ENTER (ESC BACK)   •   P2: SAME KEYS ON THEIR PC (K UNPICKS)', W / 2, 90, body(15), '#aab0bb');
    const S = 112, gap = 10, x0 = (W - (COLS * S + (COLS - 1) * gap)) / 2, y0 = 118;
    roster.forEach((d, i) => {
      const x = x0 + (i % COLS) * (S + gap), y = y0 + ((i / COLS) | 0) * (S + gap);
      c.fillStyle = '#1a1c24'; c.fillRect(x, y, S, S);
      try { window.drawPortrait(c, d, x, y, S, 1); } catch (e) { /* */ }
      for (let p = 0; p < 2; p++) {
        if (cur[p] !== i) continue;
        c.strokeStyle = p ? PINK : GREEN; c.lineWidth = locked[p] ? 7 : 4;
        const o = p ? 4 : -2; c.strokeRect(x + o, y + o, S - o * 2, S - o * 2);
        text(c, p ? 'P2' : 'P1', x + (p ? S - 16 : 16), y + 14, font(14), p ? PINK : GREEN);
      }
    });
    for (let p = 0; p < 2; p++) {
      const d = roster[cur[p]]; if (!d) continue;
      const x = p ? W - 250 : 250, col = p ? PINK : GREEN;
      try { window.drawFighter(c, d, { name: locked[p] ? 'victory' : 'idle', t: 0.5, time: G.t }, x, 690, 0.62, p ? -1 : 1, {}); } catch (e) { /* */ }
      text(c, (p ? 'PLAYER 2' : 'PLAYER 1'), x, 498, font(18), col);
      text(c, String(d.name || '').toUpperCase(), x, 524, font(16), '#ffffff');
      text(c, locked[p] ? 'READY!' : 'CHOOSING...', x, 548, body(15), locked[p] ? col : '#aab0bb');
    }
    if (locked[0] && locked[1]) text(c, 'FIGHT!', W / 2, 600, font(60), ORANGE);
    else text(c, 'VS', W / 2, 600, font(60), '#ffffff');
  }
  function drawResult(c, G) {
    bg(c, G);
    const r = G.lastResult || {}, p2 = r.winner === 2, col = p2 ? PINK : GREEN;
    const f = p2 ? G.enemy : G.player;
    if (f && f.def) try { window.drawFighter(c, f.def, { name: 'victory', t: 0.5, time: G.t }, W / 2, 640, 0.9, p2 ? -1 : 1, {}); } catch (e) { /* */ }
    text(c, (p2 ? 'PLAYER 2' : 'PLAYER 1') + ' WINS', W / 2, 110, font(64), col);
    if (f && f.def) text(c, String(f.def.name || '').toUpperCase(), W / 2, 170, font(26), '#ffffff');
    text(c, 'ENTER (EITHER PLAYER): REMATCH   •   ESC: QUIT TO TITLE', W / 2, 690, body(18), '#cfd3da');
  }
  function drawGuest(c, G) {
    c.fillStyle = '#000'; c.fillRect(0, 0, W, H);
    text(c, 'CONNECTED. WAITING FOR THE HOST\'S PICTURE...', W / 2, H / 2, font(22), GREEN);
  }

  // ---------------------------------------------------------------- hooks for core
  function owns(state) { return !!OWN[state]; }
  function update(dt) {
    const G = g(), I = In();
    switch (G.state) {
      case 'lan': {
        const items = lobbyItems();
        if (I.pressed('up')) { sel = (sel + items.length - 1) % items.length; sfx('select'); }
        if (I.pressed('down')) { sel = (sel + 1) % items.length; sfx('select'); }
        if (I.pressed('confirm') || I.pressed('punch')) { const it = items[Math.min(sel, items.length - 1)]; if (it) it.fn(); }
        else if (I.pressed('back')) leaveToTitle();
        break;
      }
      case 'vsselect': selectTick(); break;
      case 'vsresult': resultTick(); break;
      case 'netguest': guestTick(); break;
    }
  }
  function draw(c) {
    const G = g();
    switch (G.state) {
      case 'lan': drawLobby(c, G); break;
      case 'vsselect': drawSelect(c, G); break;
      case 'vsresult': drawResult(c, G); break;
      case 'netguest': drawGuest(c, G); break;
    }
  }
  // every frame, whatever the state: player 2 may pause the fight; their per-frame presses then clear
  function tick() {
    const G = g();
    if (mode === 'host' && G.state === 'fight' && G.versus && remote.frame.pause && window.Game) window.Game.togglePause();
  }
  function endFrame() { remote.frame = {}; }

  window.Net = { open: open, owns: owns, update: update, draw: draw, tick: tick, endFrame: endFrame, remote: remote, toSelect: toSelect,
    leave: leaveToTitle, mode: () => mode, connected: dcOpen };
})();
