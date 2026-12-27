// HIGH OFFICE — the page around the Rust game: canvas size, keyboard, mouse, touch buttons, gamepads and sound output.
// The game itself is high_office_bg.wasm (built from rust/src by rust/build-web.ps1).
import init, * as hof from './high_office.js';

const canvas = document.getElementById('game');
const msg = document.getElementById('msg');
const touch = document.getElementById('touch');
let mode = 'menu';
let dead = false;
let ready = false; // nothing may call into the game before it has loaded: a mouse move during the download used to kill it

function say(text) { msg.textContent = text; msg.hidden = !text; }
function stop(e) {
  if (dead) return;
  dead = true;
  console.error(e);
  say('THE GAME STOPPED. RELOAD THE PAGE TO PLAY AGAIN.');
}
/** Call into the game; if it crashes, stop cleanly instead of failing again every frame. */
function game(f) { if (dead || !ready) return undefined; try { return f(); } catch (e) { stop(e); return undefined; } }

// ---------------------------------------------------------------- picture size
const MAX_W = 1920; // more pixels than this cost speed and add little to flat cartoon art
function resize() {
  const w = innerWidth, h = innerHeight, picture = Math.min(w, h * 16 / 9);
  const s = Math.min(devicePixelRatio || 1, MAX_W / picture);
  canvas.width = Math.max(1, Math.round(w * s));
  canvas.height = Math.max(1, Math.round(h * s));
  touch.style.width = picture + 'px';
  touch.style.height = picture * 9 / 16 + 'px';
  touch.style.left = (w - picture) / 2 + 'px';
  touch.style.top = (h - picture * 9 / 16) / 2 + 'px';
}
const at = (e) => [e.clientX * canvas.width / innerWidth, e.clientY * canvas.height / innerHeight];

// ---------------------------------------------------------------- sound: queue short blocks a little ahead of the clock
const AC = window.AudioContext || window.webkitAudioContext;
const audio = AC ? new AC({ latencyHint: 'interactive' }) : null;
const BLOCK = 512;
const block = new Float32Array(BLOCK);
let nextT = 0, lead = 0.06;
function unlockSound() { if (audio && audio.state !== 'running' && !document.hidden) audio.resume().catch(() => {}); }
function pumpSound() {
  if (!audio || audio.state !== 'running') return;
  const now = audio.currentTime;
  if (nextT < now) { if (nextT > 0) lead = Math.min(0.16, lead + 0.02); nextT = now + 0.01; } // fell behind: keep more in hand
  while (nextT < now + lead) {
    hof.sound(block);
    const b = audio.createBuffer(1, BLOCK, audio.sampleRate);
    b.copyToChannel(block, 0);
    const s = audio.createBufferSource();
    s.buffer = b;
    s.connect(audio.destination);
    s.start(nextT);
    nextT += BLOCK / audio.sampleRate;
  }
}

// ---------------------------------------------------------------- keyboard
let escapeUntil = 0; // Esc also makes the browser free the mouse: do not let the game see it twice
addEventListener('keydown', (e) => {
  unlockSound();
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.code === 'Escape' && performance.now() < escapeUntil) return;
  if (game(() => hof.key(e.code, true, e.repeat))) e.preventDefault();
});
addEventListener('keyup', (e) => { game(() => hof.key(e.code, false, false)); });

// ---------------------------------------------------------------- mouse + touch on the picture
// The garage captures the mouse like the Windows version. Where the browser refuses (or has not agreed yet),
// dragging looks around and a click without dragging uses things; every click asks for the mouse again.
let wantLock = false, noLock = false, drag = null;
function askLock() {
  const no = () => { noLock = true; };
  if (!canvas.requestPointerLock) { no(); return; }
  try { const p = canvas.requestPointerLock(); if (p && p.catch) p.catch(no); } catch (e) { no(); }
}
const locked = () => document.pointerLockElement === canvas;
document.addEventListener('pointerlockerror', () => { noLock = true; });
document.addEventListener('pointerlockchange', () => {
  if (locked()) { noLock = false; drag = null; return; }
  if (wantLock) { escapeUntil = performance.now() + 300; game(() => hof.focus_lost()); }
});
canvas.addEventListener('pointerdown', (e) => {
  unlockSound();
  canvas.focus();
  if (e.pointerType !== 'mouse') touchMode = true;
  if (e.button !== 0) return;
  if (mode !== 'garage') { game(() => hof.pointer_down(...at(e))); return; }
  if (locked()) { game(() => hof.use_click()); return; } // held until pointerup
  if (!drag) {
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, far: 0, use: e.pointerType !== 'mouse' || noLock };
    try { canvas.setPointerCapture(e.pointerId); } catch (x) { /* the drag still works inside the picture */ }
  }
  if (e.pointerType === 'mouse') askLock();
});
canvas.addEventListener('pointermove', (e) => {
  if (locked()) return;
  if (drag && drag.id === e.pointerId) {
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
    drag.x = e.clientX; drag.y = e.clientY; drag.far += Math.abs(dx) + Math.abs(dy);
    game(() => hof.look(dx * 1.8, dy * 1.8));
  } else if (e.pointerType === 'mouse') game(() => hof.pointer_move(...at(e)));
});
function endDrag(e) {
  if (e.button === 0) game(() => hof.use_release());
  if (!drag || drag.id !== e.pointerId) return;
  if (e.type === 'pointerup' && drag.far < 8 && drag.use) game(() => { hof.use_click(); hof.use_release(); });
  drag = null;
}
canvas.addEventListener('pointerup', endDrag);
canvas.addEventListener('pointercancel', endDrag);
document.addEventListener('mousemove', (e) => { if (locked()) game(() => hof.look(e.movementX, e.movementY)); });
canvas.addEventListener('contextmenu', (e) => e.preventDefault());

// ---------------------------------------------------------------- on-screen buttons
let touchMode = matchMedia('(pointer: coarse)').matches;
const down = new Map();
function addButton(action, label, sub, css, cls) {
  const b = document.createElement('div');
  b.className = cls; b.style.cssText = css; b.textContent = label;
  if (sub) { const s = document.createElement('span'); s.textContent = sub; b.append(s); }
  b.addEventListener('pointerdown', (e) => { e.preventDefault(); unlockSound(); b.classList.add('on'); down.set(b, action); game(() => hof.button(action, true)); });
  const off = () => { if (!down.delete(b)) return; b.classList.remove('on'); game(() => hof.button(action, false)); };
  for (const ev of ['pointerup', 'pointercancel', 'lostpointercapture']) b.addEventListener(ev, off);
  b.addEventListener('contextmenu', (e) => e.preventDefault());
  touch.append(b);
}
const both = 'dp fight garage';
addButton('up', '▲', '', 'left:9.6%;bottom:27%', both);
addButton('down', '▼', '', 'left:9.6%;bottom:4%', both);
addButton('left', '◀', '', 'left:2%;bottom:15.5%', both);
addButton('right', '▶', '', 'left:17.2%;bottom:15.5%', both);
addButton('throw', 'O', 'THROW', 'right:27.5%;bottom:4%', 'fight');
addButton('punch', 'J', 'PUNCH', 'right:19%;bottom:4%', 'fight');
addButton('kick', 'K', 'KICK', 'right:10.5%;bottom:4%', 'fight');
addButton('block', 'L', 'BLOCK', 'right:2%;bottom:4%', 'fight');
addButton('special', 'U', 'SPECIAL', 'right:19%;bottom:20%', 'fight');
addButton('super', 'I', 'SUPER', 'right:10.5%;bottom:20%', 'fight');
addButton('stash', 'E', 'STASH', 'right:2%;bottom:20%', 'fight');
addButton('stash', 'E', 'USE', 'right:3%;bottom:8%', 'garage');
addButton('moves', '≡', 'JOURNAL', 'right:12%;bottom:8%', 'garage');
addButton('moves', '≡', '', 'left:56%;top:17%', 'sq fight');
addButton('pause', 'II', '', 'left:47.3%;top:17%', 'sq fight');
addButton('pause', 'II', '', 'left:47.3%;top:2%', 'sq garage');
addButton('back', '✕', '', 'left:1.5%;top:2%', 'sq menu');
function releaseAll() { for (const [b, a] of down) { b.classList.remove('on'); game(() => hof.button(a, false)); } down.clear(); }

// ---------------------------------------------------------------- focus
addEventListener('blur', () => { releaseAll(); game(() => hof.focus_lost()); });
document.addEventListener('visibilitychange', () => { if (!audio) return; if (document.hidden) audio.suspend().catch(() => {}); else if (nextT > 0) unlockSound(); });
canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); stop(new Error('graphics context lost')); });

// ---------------------------------------------------------------- frames
const NO_PADS = new Float32Array(0);
function readPads() {
  let list = [];
  try { list = navigator.getGamepads ? [...navigator.getGamepads()].filter((p) => p && p.connected && p.mapping === 'standard') : []; } catch (e) { /* blocked */ }
  if (!list.length) return NO_PADS;
  const out = new Float32Array(21 * list.length);
  list.forEach((p, i) => {
    for (let b = 0; b < 17; b++) out[i * 21 + b] = p.buttons[b] ? p.buttons[b].value : 0;
    for (let a = 0; a < 4; a++) out[i * 21 + 17 + a] = p.axes[a] || 0;
  });
  return out;
}
let last = 0;
function frame(t) {
  if (dead) return;
  game(() => {
    hof.frame(last ? (t - last) / 1000 : 0, canvas.width, canvas.height, readPads());
    pumpSound();
    const m = hof.mode();
    if (m !== mode) {
      mode = m; releaseAll(); drag = null;
      const want = m === 'garage';
      if (want !== wantLock) { wantLock = want; if (want) { if (!touchMode) askLock(); } else if (locked()) document.exitPointerLock(); }
      canvas.style.cursor = m === 'fight' ? 'none' : 'default';
    }
    touch.hidden = !touchMode;
    touch.dataset.mode = mode;
  });
  last = t;
  requestAnimationFrame(frame);
}

resize();
addEventListener('resize', resize);
try {
  await init();
  hof.boot(canvas, audio ? audio.sampleRate : 48000, location.hash === '#garage');
  ready = true;
  say('');
  canvas.focus();
  requestAnimationFrame(frame);
} catch (e) {
  dead = true;
  console.error(e);
  say(String(e).includes('WebGL') ? 'HIGH OFFICE NEEDS WEBGL 2, WHICH THIS BROWSER DID NOT PROVIDE.' : 'HIGH OFFICE COULD NOT START IN THIS BROWSER.');
}
