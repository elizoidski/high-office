// HIGH OFFICE — js/finishers.js: one finisher per stash item. After you win the deciding round, pick a drug with
// ← → in the carousel and input ↓ ↓ E. Defaults to the last thing you used this match. Exposes window.Finishers.
// Core calls prompt/start/update and the two draw hooks; victims are animated through fighter.fx (see combat.js).
(function () {
  'use strict';
  const TAU = Math.PI * 2, FLOOR = 600;

  let sel = 'bong', promptFor = null, lastMove = 0;
  let cur = null;                // { id, T, c: {p, e, G, dir, data} }
  const parts = [];

  // only items that have their own finisher (newer pickups fall back to the bong one)
  const ids = () => { const L = (window.Stash && Array.isArray(window.Stash.ORDER)) ? window.Stash.ORDER.filter((id) => FIN[id]) : []; return L.length ? L : ['bong']; };
  const info = (id) => (window.Stash && window.Stash.ITEMS && window.Stash.ITEMS[id]) || { name: id, color: '#39ff6a' };
  const FX = () => (window.Combat && window.Combat.fx) || {};
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const ramp = (T, a, b) => clamp((T - a) / (b - a), 0, 1);
  const ease = (u) => u * u * (3 - 2 * u);
  function sfx(n) { try { window.G.sfx(n); } catch (e) { /* */ } }
  function shake(n) { try { window.G.shake(n); } catch (e) { /* */ } }
  function fx(name) { const f = FX()[name]; if (typeof f === 'function') { try { f.apply(null, Array.prototype.slice.call(arguments, 1)); } catch (e) { /* */ } } }
  function part(o) {
    parts.push(Object.assign({ t: 0, life: 1, vx: 0, vy: 0, g: 0, rot: 0, vr: 0, size: 10, color: '#fff', kind: 'dot' }, o));
    if (parts.length > 500) parts.shift();
  }
  function trip(p, id, dur) { // show the drug's own screen trip during its finisher
    if (!p) return;
    p.buffs = (Array.isArray(p.buffs) ? p.buffs : []).filter((b) => b && b.id !== id);
    p.buffs.push({ id: id, dur: dur || 8, t: 0, kicked: true });
  }
  const V = (c) => c.e.fx || (c.e.fx = {});
  const once = (c, k) => (c.data[k] ? false : (c.data[k] = true));
  const head = (c) => ({ x: c.e.x + fin(V(c).dx), y: c.e.y + fin(V(c).dy) - 230 * fin(V(c).sy, 1) });
  function fin(v, d) { return typeof v === 'number' && isFinite(v) ? v : (d || 0); }

  // ---------------------------------------------------------------- the finishers
  // title / sub / end time, plus step (logic) world (drawn in world space) and screen (drawn over everything)
  const FIN = {
    bong: { title: 'GREENOUT!', sub: (n) => n + ' IS ON THE COUCH NOW', end: 5,
      step(c, T) {
        if (T > 0.7 && once(c, 'hb')) { try { window.Stash.hotbox(c.G, c.e.x, FLOOR - 100); } catch (e) { /* */ } sfx('inhale'); }
        if (T > 1.9 && once(c, 'go')) { c.e.setState('greenout'); c.e.stunT = 99; sfx('greenout'); shake(10); }
      } },
    joint: { title: 'SMOKE RING LASSO', sub: () => 'TIED UP IN SMOKE', end: 5.2,
      step(c, T, dt) {
        c.data.rt = fin(c.data.rt) - dt;
        if (T > 0.8 && T < 2 && c.data.rt <= 0) {
          c.data.rt = 0.22;
          part({ kind: 'ring', x: c.p.x + c.dir * 30, y: c.p.y - 205, vx: c.dir * 520, life: 0.7, size: 14, color: 'rgba(235,240,235,0.9)', grow: 40 });
        }
        const v = V(c);
        if (T < 3.2) { v.dy = -Math.min(140, Math.max(0, T - 1.2) * 120); v.rot = Math.sin(T * 3) * 0.15; }
        else { v.dy = Math.min(0, fin(v.dy) + 900 * dt); v.rot = 0; if (once(c, 'drop')) { c.e.setState('greenout'); c.e.stunT = 99; sfx('land'); shake(8); } }
      },
      world(ctx, c, T) {
        if (T < 1.2 || T > 3.2) return;
        const h = head(c), a = ramp(T, 1.2, 1.5);
        ctx.save(); ctx.globalAlpha = 0.85 * a; ctx.strokeStyle = '#eef3ee'; ctx.lineWidth = 16;
        ctx.beginPath(); ctx.ellipse(h.x, h.y + 120, 95, 34, Math.sin(T * 2) * 0.2, 0, TAU); ctx.stroke(); ctx.restore();
      } },
    bubbler: { title: 'BUBBLE TROUBLE', sub: () => 'POP GOES THE POLITICIAN', end: 5,
      step(c, T) {
        const v = V(c);
        if (T > 1.8 && T < 3.6) v.dy = -Math.pow(T - 1.8, 2) * 150;
        if (T > 3.6 && once(c, 'pop')) {
          v.alpha = 0; sfx('bubble'); shake(8);
          const h = head(c);
          fx('impact', h.x, h.y + 110, 70);
          for (let i = 0; i < 26; i++) { const a = Math.random() * TAU; part({ kind: 'bubble', x: h.x, y: h.y + 110, vx: Math.cos(a) * 320, vy: Math.sin(a) * 320, life: 0.9, size: 6 + Math.random() * 12, color: '#9fe3ff' }); }
        }
      },
      world(ctx, c, T) {
        if (T < 1 || c.data.pop) return;
        const h = head(c), R = 150 * ease(ramp(T, 1, 1.6)) + Math.sin(T * 9) * 4;
        ctx.save();
        const g = ctx.createRadialGradient(h.x - R * 0.3, h.y + 110 - R * 0.3, R * 0.1, h.x, h.y + 110, R);
        g.addColorStop(0, 'rgba(255,255,255,0.25)'); g.addColorStop(0.8, 'rgba(120,210,255,0.12)'); g.addColorStop(1, 'rgba(160,230,255,0.55)');
        ctx.fillStyle = g; ctx.beginPath(); ctx.arc(h.x, h.y + 110, R, 0, TAU); ctx.fill();
        ctx.strokeStyle = 'rgba(220,245,255,0.8)'; ctx.lineWidth = 3; ctx.stroke();
        ctx.fillStyle = 'rgba(255,255,255,0.7)'; ctx.beginPath(); ctx.ellipse(h.x - R * 0.45, h.y + 110 - R * 0.45, R * 0.16, R * 0.08, -0.7, 0, TAU); ctx.fill();
        ctx.restore();
      } },
    pipe: { title: 'TOASTED', sub: () => 'EXTRA CRISPY', end: 5,
      step(c, T) {
        const v = V(c), h = head(c);
        if (T > 0.8 && T < 2.4 && Math.random() < 0.6) part({ kind: 'spark', x: h.x + (Math.random() - 0.5) * 140, y: h.y - 60, vy: 260, life: 0.8, color: Math.random() < 0.5 ? '#ffb347' : '#ff5a1f', size: 4 });
        const k = ramp(T, 1, 2.4);
        v.filter = 'grayscale(' + k.toFixed(2) + ') brightness(' + (1 - 0.55 * k).toFixed(2) + ')';
        const u = ramp(T, 2.6, 3.6);
        v.sy = 1 - 0.92 * ease(u); v.sx = 1 + 0.3 * u;
        if (u > 0 && u < 1 && Math.random() < 0.8) part({ kind: 'dot', x: c.e.x + (Math.random() - 0.5) * 90, y: FLOOR - 200 * v.sy * Math.random(), vy: 120, vx: (Math.random() - 0.5) * 80, g: 300, life: 0.8, color: '#6b6b6b', size: 4 });
        if (u >= 1 && once(c, 'ash')) { sfx('land'); shake(6); }
      } },
    cart: { title: 'CONCENTRATED BEAM', sub: () => 'DABBED INTO ORBIT', end: 5,
      step(c, T) {
        const v = V(c);
        if (T > 1.4 && once(c, 'fire')) { fx('impact', c.p.x + c.dir * 80, c.p.y - 170, 90); sfx('super'); shake(14); }
        if (T > 1.5) { const u = T - 1.5; v.dx = c.dir * u * u * 900; v.dy = -u * 120; v.rot = c.dir * u * 5; v.alpha = 1 - ramp(T, 2.6, 3.1); }
      },
      world(ctx, c, T) {
        const hx = c.p.x + c.dir * 60, hy = c.p.y - 170;
        if (T > 0.8 && T < 1.5) {
          const R = 20 + 50 * ramp(T, 0.8, 1.4) + Math.sin(T * 40) * 5;
          ctx.save(); ctx.globalCompositeOperation = 'lighter';
          const g = ctx.createRadialGradient(hx, hy, 2, hx, hy, R); g.addColorStop(0, '#fff8d0'); g.addColorStop(1, 'rgba(255,211,77,0)');
          ctx.fillStyle = g; ctx.beginPath(); ctx.arc(hx, hy, R, 0, TAU); ctx.fill(); ctx.restore();
        }
        if (T > 1.4 && T < 2.9) {
          const a = 1 - ramp(T, 2.4, 2.9), th = 70 + Math.sin(T * 50) * 8;
          ctx.save(); ctx.globalCompositeOperation = 'lighter'; ctx.globalAlpha = a;
          const x0 = hx, x1 = hx + c.dir * 2400;
          const g = ctx.createLinearGradient(0, hy - th, 0, hy + th);
          g.addColorStop(0, 'rgba(255,211,77,0)'); g.addColorStop(0.35, 'rgba(255,211,77,0.9)'); g.addColorStop(0.5, '#ffffff'); g.addColorStop(0.65, 'rgba(255,211,77,0.9)'); g.addColorStop(1, 'rgba(255,211,77,0)');
          ctx.fillStyle = g; ctx.fillRect(Math.min(x0, x1), hy - th, Math.abs(x1 - x0), th * 2); ctx.restore();
        }
      } },
    vape: { title: 'CLOUD CHASER', sub: () => 'WHERE DID THEY GO?', end: 5,
      step(c, T, dt) {
        c.data.pt = fin(c.data.pt) - dt;
        if (T > 0.8 && T < 2.2 && c.data.pt <= 0) {
          c.data.pt = 0.08;
          try { window.Stash.puff(c.e.x + (Math.random() - 0.5) * 400, FLOOR - 60 - Math.random() * 300, 10, 'rgb(240,200,250)'); } catch (e) { /* */ }
        }
        if (T > 2.4) V(c).alpha = 0;
      },
      world(ctx, c, T) {
        if (T < 2.8) return;
        ctx.save(); ctx.globalAlpha = ramp(T, 2.8, 3.2); ctx.fillStyle = '#ff2bd6'; ctx.font = '90px ' + (window.G.FONT_DISPLAY || 'Impact');
        ctx.textAlign = 'center'; ctx.fillText('?', c.e.x, FLOOR - 40 + Math.sin(T * 4) * 6); ctx.restore();
      },
      screen(ctx, c, T) {
        const a = T < 2.6 ? 0.95 * ramp(T, 1.2, 2.1) : 0.95 * (1 - ramp(T, 2.6, 3.5));
        if (a <= 0) return;
        const g = ctx.createRadialGradient(640, 400, 60, 640, 400, 760);
        g.addColorStop(0, 'rgba(255,235,252,' + a + ')'); g.addColorStop(1, 'rgba(240,190,250,' + a * 0.9 + ')');
        ctx.fillStyle = g; ctx.fillRect(0, 0, 1280, 720);
      } },
    fatty: { title: 'THE FATTIEST', sub: () => 'FLATTENED LIKE A POLICY', end: 5.4,
      step(c, T) {
        const pf = c.p.fx || (c.p.fx = {}), v = V(c);
        const g = ease(ramp(T, 0.8, 1.8));
        pf.sx = pf.sy = 1 + 1.1 * g;
        if (T > 1.8 && T < 2.3) { c.p.x += (c.e.x - c.dir * 40 - c.p.x) * 0.2; pf.dy = -Math.sin(ramp(T, 1.8, 2.3) * Math.PI) * 220; }
        if (T > 2.3 && once(c, 'stomp')) { pf.dy = 0; v.sy = 0.12; v.sx = 1.7; fx('impact', c.e.x, FLOOR - 40, 110); fx('ring', c.e.x, FLOOR, '#39ff6a', 320); fx('dust', c.e.x, FLOOR, 16); shake(22); sfx('heavy'); }
        if (T > c.def.end - 0.2) c.p.fx = null;
      } },
    acid: { title: 'MELTDOWN', sub: () => 'TASTE THE RAINBOW PUDDLE', end: 5, trip: 'acid',
      step(c, T) {
        const v = V(c), u = ease(ramp(T, 0.9, 3.6));
        v.filter = 'hue-rotate(' + ((T * 400) % 360 | 0) + 'deg) saturate(2.4)';
        v.sy = 1 - 0.9 * u; v.sx = 1 + 0.9 * u;
        if (u > 0 && u < 1 && Math.random() < 0.7) part({ kind: 'drip', x: c.e.x + (Math.random() - 0.5) * 120 * v.sx, y: FLOOR - 200 * v.sy, vy: 80, g: 500, life: 0.6, color: 'hsl(' + (Math.random() * 360 | 0) + ',100%,60%)', size: 7 });
      },
      world(ctx, c, T) {
        const u = ease(ramp(T, 0.9, 3.6)); if (u <= 0) return;
        ctx.save();
        const g = ctx.createLinearGradient(c.e.x - 200, 0, c.e.x + 200, 0);
        for (let i = 0; i <= 6; i++) g.addColorStop(i / 6, 'hsl(' + ((i * 60 + T * 200) % 360 | 0) + ',100%,55%)');
        ctx.globalAlpha = 0.75; ctx.fillStyle = g;
        ctx.beginPath(); ctx.ellipse(c.e.x, FLOOR + 4, 40 + 190 * u, 10 + 16 * u, 0, 0, TAU); ctx.fill(); ctx.restore();
      } },
    shrooms: { title: 'FUN-SIZED', sub: () => 'SHRUNK DOWN TO SIZE', end: 5, trip: 'shrooms',
      step(c, T, dt) {
        const v = V(c), u = ease(ramp(T, 0.8, 2.4));
        v.sx = v.sy = 1 - 0.72 * u;
        if (T > 2.6) { c.e.facing = -c.dir; v.dx = fin(v.dx) + (-c.dir) * 130 * dt; v.dy = -Math.abs(Math.sin(T * 12)) * 8; v.alpha = 1 - ramp(T, 4.2, 4.8); }
      },
      world(ctx, c, T) {
        const u = ease(ramp(T, 1.4, 2.4)); if (u <= 0) return;
        const h = head(c), v = V(c), s = (0.4 + 0.6 * u) * Math.max(0.5, fin(v.sx, 1) * 1.6);
        ctx.save(); ctx.translate(h.x, h.y + 6); ctx.scale(s, s); ctx.globalAlpha = fin(v.alpha, 1);
        ctx.fillStyle = '#e0303a'; ctx.beginPath(); ctx.ellipse(0, 0, 60, 34, 0, Math.PI, TAU); ctx.fill();
        ctx.strokeStyle = '#12151c'; ctx.lineWidth = 4; ctx.stroke();
        ctx.fillStyle = '#fff'; [[-30, -14, 9], [6, -24, 11], [32, -10, 7]].forEach((d) => { ctx.beginPath(); ctx.arc(d[0], d[1], d[2], 0, TAU); ctx.fill(); });
        ctx.restore();
      } },
    peyote: { title: 'SPIRIT STAMPEDE', sub: () => 'CARRIED OFF BY THE PACK', end: 5, trip: 'peyote',
      step(c, T) {
        const v = V(c);
        if (T > 1.0 && once(c, 'howl')) sfx('special');
        if (T > 1.55) { const u = T - 1.55; v.dx = c.dir * u * 820; v.dy = -Math.sin(Math.min(1, u * 1.4) * Math.PI) * 140 - u * 40; v.rot = c.dir * u * 7; v.alpha = 1 - ramp(T, 2.8, 3.3); if (once(c, 'hit')) { fx('impact', c.e.x, FLOOR - 120, 70); shake(10); } }
      },
      world(ctx, c, T) {
        if (T < 1 || T > 3.4) return;
        for (let i = 0; i < 7; i++) {
          const x = c.p.x - c.dir * 700 + c.dir * (T - 1 - i * 0.09) * 1100, y = FLOOR - 30 - (i % 3) * 24 - Math.abs(Math.sin(T * 14 + i)) * 18;
          coyote(ctx, x, y, c.dir, 0.55 + (i % 2) * 0.15, T + i);
        }
      } },
    dmt: { title: 'BREAKTHROUGH', sub: () => 'SEE YOU ON THE OTHER SIDE', end: 5, trip: 'dmt',
      step(c, T) {
        const v = V(c), u = ease(ramp(T, 1.6, 3.4));
        v.dy = -u * (c.e.y - 250 - 60); v.rot = u * 7; v.sx = v.sy = 1 - 0.85 * u;
        if (T > 3.4 && once(c, 'gone')) { v.alpha = 0; fx('impact', c.e.x, 250, 90); sfx('super'); shake(10); }
      },
      world(ctx, c, T) {
        const R = 170 * ease(ramp(T, 0.8, 1.6)) * (1 - ramp(T, 3.6, 4.2));
        if (R <= 1) return;
        ctx.save(); ctx.translate(c.e.x, 250); ctx.globalCompositeOperation = 'lighter';
        for (let r = 0; r < 4; r++) {
          ctx.save(); ctx.rotate(T * (r % 2 ? -1.6 : 1.1));
          ctx.strokeStyle = 'hsl(' + ((T * 120 + r * 70) % 360 | 0) + ',95%,65%)'; ctx.lineWidth = 4; ctx.globalAlpha = 0.8;
          const rr = R * (1 - r * 0.2);
          ctx.beginPath(); for (let i = 0; i <= 12; i++) { const a = i / 12 * TAU, q = i % 2 ? rr * 0.55 : rr; ctx[i ? 'lineTo' : 'moveTo'](Math.cos(a) * q, Math.sin(a) * q); } ctx.stroke();
          ctx.restore();
        }
        const g = ctx.createRadialGradient(0, 0, 4, 0, 0, R * 0.6); g.addColorStop(0, '#ffffff'); g.addColorStop(1, 'rgba(166,120,255,0)');
        ctx.fillStyle = g; ctx.beginPath(); ctx.arc(0, 0, R * 0.6, 0, TAU); ctx.fill();
        ctx.restore();
      } },
    coke: { title: 'MACH SNIFF', sub: () => 'FIFTY HITS IN TWO SECONDS', end: 5,
      step(c, T, dt) {
        const v = V(c);
        c.data.zt = fin(c.data.zt) - dt;
        if (T > 0.8 && T < 2.6 && c.data.zt <= 0) {
          c.data.zt = 0.11;
          const side = Math.random() < 0.5 ? -1 : 1;
          c.p.x = c.e.x + side * (70 + Math.random() * 60); c.p.facing = -side; c.p.y = FLOOR - Math.random() * 120;
          c.p.ghostT = 0.25;
          const mv = ['flurry', 'roundhouse', 'fpunch2', 'rushfin', 'tornado', 'airspin'][(Math.random() * 6) | 0];
          try { c.p.startAttack(mv); } catch (e) { /* */ }
          fx('star', c.e.x + (Math.random() - 0.5) * 60, FLOOR - 120 - Math.random() * 100, '#eef3ff', 0.8);
          v.dx = (Math.random() - 0.5) * 16; sfx('hit');
        }
        if ((T > 1.4 && once(c, 'i1')) || (T > 2 && once(c, 'i2'))) { fx('impact', c.e.x, FLOOR - 130, 60); shake(10); }
        if (T > 2.6) {
          if (once(c, 'launch')) { c.p.x = c.e.x - c.dir * 110; c.p.y = FLOOR; c.p.facing = c.dir; fx('impact', c.e.x, FLOOR - 130, 110); sfx('heavy'); shake(20); }
          const u = T - 2.6; v.dy = -u * 1100; v.rot = u * 10; v.alpha = 1 - ramp(T, 3.1, 3.4);
        }
      },
      world(ctx, c, T) {
        if (T < 3.3 || T > 4.6) return;
        const a = Math.sin(ramp(T, 3.3, 4.6) * Math.PI);
        ctx.save(); ctx.fillStyle = '#ffffff'; ctx.globalAlpha = a; ctx.translate(c.e.x, 90); ctx.rotate(T * 3);
        for (let i = 0; i < 4; i++) { ctx.rotate(Math.PI / 2); ctx.beginPath(); ctx.moveTo(0, -34); ctx.lineTo(5, 0); ctx.lineTo(-5, 0); ctx.closePath(); ctx.fill(); }
        ctx.restore();
      } },
    ketamine: { title: 'K-HOLE', sub: () => 'LOST SOMEWHERE BELOW', end: 5, trip: 'ketamine',
      step(c, T) {
        const v = V(c), u = ramp(T, 1.6, 3.4);
        v.clipY = FLOOR + 4; v.dy = u * u * 280;
        if (u >= 1 && once(c, 'gone')) { v.alpha = 0; sfx('land'); }
      },
      world(ctx, c, T) {
        const w = 120 * ease(ramp(T, 0.8, 1.6)) * (1 - ramp(T, 3.6, 4.2));
        if (w <= 1) return;
        ctx.save();
        ctx.fillStyle = '#04060c'; ctx.beginPath(); ctx.ellipse(c.e.x, FLOOR + 2, w, w * 0.22, 0, 0, TAU); ctx.fill();
        ctx.strokeStyle = 'rgba(143,211,255,0.8)'; ctx.lineWidth = 4; ctx.stroke();
        ctx.restore();
      } },
    molly: { title: 'GROUP HUG', sub: () => 'THEY FLOATED AWAY HAPPY', end: 5, trip: 'molly',
      step(c, T) {
        const v = V(c);
        if (T > 0.8 && T < 1.6) c.p.x += (c.e.x - c.dir * 75 - c.p.x) * 0.12;
        if (T > 1.6 && once(c, 'hug')) { sfx('confirm'); for (let i = 0; i < 30; i++) { const a = Math.random() * TAU; part({ kind: 'heart', x: c.e.x - c.dir * 30, y: FLOOR - 150, vx: Math.cos(a) * 260, vy: Math.sin(a) * 260 - 80, life: 1.2, size: 10 + Math.random() * 10, color: '#ff7ab8' }); } }
        if (T > 2) {
          const u = T - 2; v.dy = -u * u * 70; v.dx = Math.sin(u * 2) * 30; v.alpha = 1 - ramp(T, 3.8, 4.4);
          if (Math.random() < 0.4) { const h = head(c); part({ kind: 'heart', x: h.x + (Math.random() - 0.5) * 80, y: h.y + 220, vy: -60, life: 1, size: 9, color: '#ff9fcb' }); }
        }
      } },
    whippets: { title: 'BALLOON MODE', sub: () => 'POPPED', end: 5,
      step(c, T, dt) {
        const v = V(c);
        if (T < 3) { const u = ease(ramp(T, 0.8, 2.2)); v.sx = 1 + 0.9 * u + Math.sin(T * 11) * 0.05 * u; v.sy = 1 + 0.7 * u; v.dy = T > 2.2 ? -(T - 2.2) * 300 : 0; }
        if (T > 3 && once(c, 'pop')) { const h = head(c); fx('impact', h.x, h.y + 120, 80); fx('star', h.x, h.y + 120, '#c9d6e6', 1.3); sfx('heavy'); shake(12); v.sx = v.sy = 0.75; c.data.vx = c.dir * 600; c.data.vy = -500; }
        if (T > 3) {
          c.data.vx += (Math.random() - 0.5) * 6000 * dt; c.data.vy += (Math.random() - 0.5) * 6000 * dt;
          v.dx = fin(v.dx) + c.data.vx * dt; v.dy = fin(v.dy) + c.data.vy * dt; v.rot = fin(v.rot) + 14 * dt;
          v.sx = v.sy = Math.max(0.2, fin(v.sx, 1) - 0.4 * dt); v.alpha = 1 - ramp(T, 3.8, 4.3);
        }
      } },
    xanax: { title: 'NIGHT NIGHT', sub: () => 'NAPTIME IS MANDATORY', end: 5.2,
      step(c, T, dt) {
        const v = V(c), u = ease(ramp(T, 1.0, 1.8));
        v.rot = c.e.facing * -Math.PI / 2 * u * 0.94; v.dy = -22 * u;
        if (u >= 1 && once(c, 'thud')) { sfx('land'); shake(5); }
        c.data.zt = fin(c.data.zt) - dt;
        if (T > 1.8 && c.data.zt <= 0) { c.data.zt = 0.45; part({ kind: 'z', x: c.e.x - c.e.facing * 120, y: FLOOR - 70, vy: -60, vx: 20, life: 1.6, size: 26, color: '#bfe6ff' }); }
      } },
    adderall: { title: 'FILED AND STAMPED', sub: () => 'BURIED IN PAPERWORK', end: 5.2,
      step(c, T) {
        if (T > 0.8 && T < 3 && Math.random() < 0.9) part({ kind: 'paper', x: c.e.x + (Math.random() - 0.5) * 260, y: -40, vy: 200 + Math.random() * 200, vx: (Math.random() - 0.5) * 60, vr: (Math.random() - 0.5) * 8, life: 1.8, size: 26, color: '#ffffff' });
        if (T > 3.2 && once(c, 'stamp')) { fx('impact', c.e.x, FLOOR - 150, 90); sfx('heavy'); shake(16); }
      },
      world(ctx, c, T) {
        const hgt = 280 * ease(ramp(T, 1.1, 3.0));
        if (hgt <= 0) return;
        ctx.save();
        for (let y = 0, i = 0; y < hgt; y += 7, i++) {
          ctx.fillStyle = i % 5 ? '#f4f4f0' : '#e2e2da'; ctx.strokeStyle = 'rgba(0,0,0,0.15)';
          const w = 170 - y * 0.12, off = Math.sin(i * 2.3) * 10;
          ctx.fillRect(c.e.x - w / 2 + off, FLOOR - y - 7, w, 7); ctx.strokeRect(c.e.x - w / 2 + off, FLOOR - y - 7, w, 7);
        }
        ctx.restore();
      },
      screen(ctx, c, T) {
        if (T < 3.2) return;
        const a = ramp(T, 3.2, 3.35), s = 1 + (1 - a) * 2;
        ctx.save(); ctx.translate(640, 330); ctx.rotate(-0.18); ctx.scale(s, s); ctx.globalAlpha = 0.9 * a * (1 - ramp(T, 4.6, 5.1));
        ctx.strokeStyle = '#d0142c'; ctx.lineWidth = 10; ctx.strokeRect(-250, -60, 500, 120);
        ctx.fillStyle = '#d0142c'; ctx.font = '84px ' + (window.G.FONT_DISPLAY || 'Impact'); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.fillText('APPROVED', 0, 6); ctx.restore();
      } },
    brownie: { title: 'MUNCHIES', sub: () => 'WENT TO GET SNACKS', end: 5.2,
      step(c, T, dt) {
        const v = V(c);
        if (T > 2.2 && once(c, 'growl')) { shake(6); sfx('cough'); }
        if (T > 2.5) {
          c.e.facing = -c.dir; const u = T - 2.5; v.dx = -c.dir * u * u * 500; v.dy = -Math.abs(Math.sin(T * 14)) * 10; v.alpha = 1 - ramp(T, 4.2, 4.7);
          if (Math.random() < 0.5) part({ kind: 'dot', x: c.e.x + v.dx, y: FLOOR - 120, vx: c.dir * 40, vy: -40, g: 600, life: 0.6, color: '#7a4a24', size: 5 });
        }
      },
      world(ctx, c, T) {
        const h = head(c);
        ctx.save(); ctx.font = '40px ' + (window.G.FONT_DISPLAY || 'Impact'); ctx.textAlign = 'center';
        if (T > 0.9 && T < 2.2) { ctx.fillStyle = '#c98a4b'; ctx.fillText('.'.repeat(1 + ((T * 3) | 0) % 3), h.x, h.y - 20); }
        if (T > 2.2 && T < 3.2) { ctx.fillStyle = '#ffd34d'; ctx.fillText('*GRRRUMBLE*', h.x, h.y - 20 + Math.sin(T * 40) * 3); }
        ctx.restore();
      } },
    lean: { title: 'SLOW DRIP', sub: () => 'SIPPED TOO SLOW', end: 5.4, trip: 'lean',
      step(c, T) {
        const v = V(c), u = ease(ramp(T, 1.2, 4.2));
        c.G.slowmo = T < c.def.end - 0.3 ? 0.55 : 1;
        v.filter = 'sepia(1) hue-rotate(225deg) saturate(' + (1 + 2.5 * ramp(T, 0.9, 1.6)).toFixed(2) + ')';
        v.sy = 1 - 0.94 * u; v.sx = 1 + 0.6 * u;
        if (u > 0 && u < 1 && Math.random() < 0.5) part({ kind: 'drip', x: c.e.x + (Math.random() - 0.5) * 110 * v.sx, y: FLOOR - 200 * v.sy, vy: 30, g: 260, life: 0.9, color: '#b04dff', size: 8 });
      },
      world(ctx, c, T) {
        const u = ease(ramp(T, 1.2, 4.2)); if (u <= 0) return;
        ctx.save(); ctx.globalAlpha = 0.85; ctx.fillStyle = '#7a1fc4';
        ctx.beginPath(); ctx.ellipse(c.e.x, FLOOR + 4, 30 + 170 * u, 8 + 14 * u, 0, 0, TAU); ctx.fill(); ctx.restore();
      } },
    salvia: { title: 'REALITY FOLD', sub: () => 'FOLDED OUT OF EXISTENCE', end: 5, trip: 'salvia',
      step(c, T) {
        const v = V(c);
        const u = ramp(T, 1.0, 2.4);
        v.sx = Math.cos(u * Math.PI * 2); v.rot = Math.sin(u * Math.PI) * 0.3;
        const w = ease(ramp(T, 2.4, 3.2));
        if (w > 0) { v.sx = (1 - w) * 0.9; v.sy = 1 - w; v.dy = -120 * w; }
        if (w >= 1 && once(c, 'gone')) { v.alpha = 0; fx('impact', c.e.x, FLOOR - 120, 80); sfx('special'); shake(9); }
      } },
    ayahuasca: { title: 'ROOTED', sub: () => 'RETURNED TO THE EARTH', end: 5, trip: 'ayahuasca',
      step(c, T) {
        const v = V(c), u = ramp(T, 2.2, 4.0);
        v.clipY = FLOOR + 4; v.dy = u * u * 300;
        if (u > 0 && Math.random() < 0.5) part({ kind: 'leaf', x: c.e.x + (Math.random() - 0.5) * 160, y: FLOOR - Math.random() * 200, vx: (Math.random() - 0.5) * 120, vy: -60, g: 120, vr: 4, life: 1.2, color: '#5fcf5f', size: 9 });
        if (u >= 1 && once(c, 'gone')) v.alpha = 0;
      },
      world(ctx, c, T) {
        const g = ease(ramp(T, 0.8, 2.2)) * (1 - ramp(T, 4.0, 4.6));
        if (g <= 0) return;
        ctx.save(); ctx.lineCap = 'round';
        for (let i = 0; i < 7; i++) {
          const x0 = c.e.x + (i - 3) * 32, top = FLOOR - 280 * g * (0.7 + 0.3 * ((i * 37) % 10) / 10);
          ctx.strokeStyle = i % 2 ? '#2e7d32' : '#43a047'; ctx.lineWidth = 12;
          ctx.beginPath(); ctx.moveTo(x0, FLOOR);
          ctx.bezierCurveTo(x0 + 60 * Math.sin(i + T), FLOOR - 90 * g, x0 - 60 * Math.cos(i * 2 + T), top + 80, c.e.x + Math.sin(i * 1.3 + T * 2) * 40, top);
          ctx.stroke();
          ctx.fillStyle = '#6fd46f'; ctx.beginPath(); ctx.ellipse(c.e.x + Math.sin(i * 1.3 + T * 2) * 40, top, 14, 7, i, 0, TAU); ctx.fill();
        }
        ctx.restore();
      } },
    poppers: { title: 'HEADRUSH', sub: () => 'BLOOD WENT STRAIGHT UP', end: 5, trip: 'poppers',
      step(c, T) {
        const v = V(c);
        let beat = 0;
        [1.0, 1.6, 2.2].forEach((b, i) => { const d = T - b; if (d >= 0 && d < 0.3) beat = Math.max(beat, 1 - d / 0.3); if (d >= 0 && once(c, 'b' + i)) { const h = head(c); fx('ring', h.x, h.y + 60, '#ff3b3b', 160 + i * 60); sfx('hit'); shake(4 + i * 3); } });
        if (T < 2.6) { v.sx = v.sy = 1 + 0.22 * beat; }
        const u = ease(ramp(T, 2.6, 3.2));
        if (u > 0) { v.sx = v.sy = 1; v.rot = c.e.facing * Math.PI / 2 * 0.94 * u; v.dy = -22 * u; if (u >= 1 && once(c, 'faint')) { sfx('land'); shake(7); } }
      } },
    bathsalts: { title: 'FERAL', sub: () => 'WENT FULL ANIMAL', end: 5, trip: 'bathsalts',
      step(c, T) {
        const v = V(c);
        c.p.x += (Math.random() - 0.5) * 6;
        [1.0, 1.4, 1.8].forEach((b, i) => { if (T > b && once(c, 's' + i)) { fx('impact', c.e.x, FLOOR - 150, 55); fx('star', c.e.x, FLOOR - 150, '#ff6a00', 1); sfx('heavy'); shake(12); v.dx = c.dir * (8 + i * 10); try { c.p.startAttack(i === 1 ? 'roundhouse' : 'flurry'); } catch (e) { /* */ } } });
        if (T > 2.2) { const u = T - 2.2; v.dx = c.dir * u * 900; v.dy = -Math.sin(Math.min(1, u * 1.3) * Math.PI) * 260 + u * 40; v.rot = c.dir * u * 9; v.alpha = 1 - ramp(T, 3.0, 3.5); }
      },
      screen(ctx, c, T) {
        [1.0, 1.4, 1.8].forEach((b, i) => {
          const d = T - b; if (d < 0 || d > 0.9) return;
          const a = 1 - d / 0.9, grow = Math.min(1, d * 8);
          ctx.save(); ctx.translate(640, 360); ctx.rotate(i === 1 ? 0.75 : -0.6 + i * 0.2);
          for (let k = -1; k <= 1; k++) {
            ctx.fillStyle = 'rgba(255,40,0,' + (0.85 * a) + ')';
            ctx.beginPath(); ctx.moveTo(-520 * grow, k * 46); ctx.lineTo(0, k * 46 - 12); ctx.lineTo(520 * grow, k * 46); ctx.lineTo(0, k * 46 + 12); ctx.closePath(); ctx.fill();
          }
          ctx.restore();
        });
      } }
  };

  function coyote(ctx, x, y, dir, s, t) {
    ctx.save(); ctx.translate(x, y); ctx.scale(dir * s, s); ctx.globalCompositeOperation = 'lighter';
    ctx.fillStyle = 'rgba(255,162,77,0.75)'; ctx.strokeStyle = 'rgba(255,230,180,0.9)'; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.ellipse(0, -40, 70, 26, 0, 0, TAU); ctx.fill();
    ctx.beginPath(); ctx.moveTo(55, -55); ctx.lineTo(110, -62); ctx.lineTo(70, -30); ctx.closePath(); ctx.fill();
    ctx.beginPath(); ctx.moveTo(70, -62); ctx.lineTo(80, -90); ctx.lineTo(90, -60); ctx.closePath(); ctx.fill();
    ctx.beginPath(); ctx.moveTo(-65, -48); ctx.quadraticCurveTo(-120, -70, -125, -30); ctx.quadraticCurveTo(-100, -45, -65, -35); ctx.fill();
    const k = Math.sin(t * 18) * 18;
    ctx.lineWidth = 9; ctx.strokeStyle = 'rgba(255,162,77,0.8)';
    [[-40, k], [-20, -k], [30, -k], [50, k]].forEach((l) => { ctx.beginPath(); ctx.moveTo(l[0], -25); ctx.lineTo(l[0] + l[1], 0); ctx.stroke(); });
    ctx.restore();
  }

  // ---------------------------------------------------------------- particles
  function updateParts(dt) {
    for (let i = parts.length - 1; i >= 0; i--) {
      const q = parts[i];
      q.t += dt; q.vy += q.g * dt; q.x += q.vx * dt; q.y += q.vy * dt; q.rot += q.vr * dt;
      if (q.grow) q.size += q.grow * dt;
      if (q.kind === 'paper' && q.y > FLOOR - 10) { q.y = FLOOR - 10; q.vy = 0; q.vx = 0; q.vr = 0; }
      if (q.t >= q.life) parts.splice(i, 1);
    }
  }
  function drawParts(ctx) {
    for (let i = 0; i < parts.length; i++) {
      const q = parts[i], a = 1 - q.t / q.life;
      ctx.save(); ctx.globalAlpha = Math.max(0, a); ctx.translate(q.x, q.y); ctx.rotate(q.rot);
      const s = q.size;
      switch (q.kind) {
        case 'heart':
          ctx.fillStyle = q.color; ctx.beginPath(); ctx.moveTo(0, s * 0.6);
          ctx.bezierCurveTo(-s, -s * 0.2, -s * 0.5, -s, 0, -s * 0.35); ctx.bezierCurveTo(s * 0.5, -s, s, -s * 0.2, 0, s * 0.6); ctx.fill(); break;
        case 'ring': ctx.strokeStyle = q.color; ctx.lineWidth = 6; ctx.beginPath(); ctx.ellipse(0, 0, s, s * 0.45, 0, 0, TAU); ctx.stroke(); break;
        case 'bubble': ctx.strokeStyle = q.color; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(0, 0, s, 0, TAU); ctx.stroke(); break;
        case 'paper': ctx.fillStyle = q.color; ctx.fillRect(-s / 2, -s * 0.65, s, s * 1.3); ctx.fillStyle = 'rgba(0,0,0,0.25)'; for (let k = 0; k < 4; k++) ctx.fillRect(-s * 0.35, -s * 0.45 + k * 7, s * 0.7, 2); break;
        case 'z': ctx.fillStyle = q.color; ctx.font = s + 'px ' + (window.G.FONT_DISPLAY || 'Impact'); ctx.textAlign = 'center'; ctx.fillText('Z', 0, 0); break;
        case 'leaf': ctx.fillStyle = q.color; ctx.beginPath(); ctx.ellipse(0, 0, s, s * 0.45, 0, 0, TAU); ctx.fill(); break;
        case 'drip': ctx.fillStyle = q.color; ctx.beginPath(); ctx.arc(0, 0, s * 0.5, 0, TAU); ctx.moveTo(-s * 0.5, 0); ctx.lineTo(0, -s * 1.2); ctx.lineTo(s * 0.5, 0); ctx.fill(); break;
        case 'spark': ctx.strokeStyle = q.color; ctx.lineWidth = 3; ctx.beginPath(); ctx.moveTo(0, 0); ctx.lineTo(-q.vx * 0.03, -q.vy * 0.03); ctx.stroke(); break;
        default: ctx.fillStyle = q.color; ctx.fillRect(-s / 2, -s / 2, s, s);
      }
      ctx.restore();
    }
  }

  // ---------------------------------------------------------------- picker + flow (called by core)
  function cycle(d) {
    const L = ids(); let i = L.indexOf(sel); if (i < 0) i = 0;
    sel = L[(i + d + L.length) % L.length];
  }
  const Finishers = {
    FIN: FIN,
    prompt(G) { // during finishPrompt: returns 'start', 'timeout' or null
      const I = window.Input;
      if (promptFor !== G.player) {
        promptFor = G.player; lastMove = 0;
        const last = G.player && G.player.lastItem;
        sel = last && FIN[last] ? last : 'bong';
      }
      if (I.pressed('left')) { cycle(-1); lastMove = G.phaseT; sfx('select'); }
      if (I.pressed('right')) { cycle(1); lastMove = G.phaseT; sfx('select'); }
      if (I.seq(['down', 'down', 'stash'], 1.6)) return 'start';
      if (G.phaseT > 4.2 && G.phaseT - lastMove > 3) return 'timeout';
      return null;
    },
    start(G, id) {
      id = id || sel;
      const def = FIN[id] || FIN.bong;
      const p = G.player, e = G.enemy;
      const dir = e.x >= p.x ? 1 : -1;
      cur = { id: FIN[id] ? id : 'bong', T: 0, c: { p: p, e: e, G: G, dir: dir, data: {}, def: def } };
      parts.length = 0;
      e.fx = {}; p.fx = null;
      try { p.setState('stash'); } catch (err) { /* */ }
      p.stashItem = cur.id; p.facing = dir;
      const it = info(cur.id);
      if (def.trip) trip(p, def.trip, def.end + 1);
      sfx(['acid', 'shrooms', 'peyote', 'dmt', 'salvia'].indexOf(cur.id) >= 0 ? 'trip' : ['molly', 'xanax', 'adderall', 'brownie', 'lean', 'ayahuasca'].indexOf(cur.id) >= 0 ? 'gulp' : 'inhale');
      G.cam.zoomTarget = 1.12;
      cur.color = it.color;
    },
    active() { return !!cur; },
    update(G, dt) { // returns true when the finisher is over
      if (!cur) return true;
      const c = cur.c, def = c.def;
      cur.T += dt;
      const T = cur.T;
      try { def.step(c, T, dt); } catch (err) { if (!cur.err) { cur.err = 1; console.error('[finisher ' + cur.id + ']', err); } }
      if (T > 0.8 && c.p.state === 'stash' && cur.id !== 'coke') { try { c.p.setState('idle'); } catch (err) { /* */ } }
      if (T > 1.45 && !c.data._ann) {
        c.data._ann = true;
        G.announce(def.title, def.sub((G.opponent && G.opponent.short) || 'THEY'), 2.4);
        if (cur.id !== 'bong') sfx('greenout');
      }
      if (T > def.end - 1.6 && !c.data._vic) { c.data._vic = true; try { c.p.setState('victory'); } catch (err) { /* */ } c.p.fx = null; G.cam.zoomTarget = 1; }
      updateParts(dt);
      if (T >= def.end) { G.slowmo = 1; c.p.fx = null; cur = null; promptFor = null; return true; }
      return false;
    },
    drawWorld(ctx, G) {
      if (!cur) return;
      const c = cur.c;
      try { if (c.def.world) c.def.world(ctx, c, cur.T); } catch (err) { /* */ }
      drawParts(ctx);
    },
    drawScreen(ctx, G) {
      if (cur) { try { if (cur.c.def.screen) cur.c.def.screen(ctx, cur.c, cur.T); } catch (err) { /* */ } return; }
      if (G.state !== 'fight' || G.fightPhase !== 'finishPrompt') return;
      // ---- picker carousel
      const L = ids(), i0 = Math.max(0, L.indexOf(sel)), FD = G.FONT_DISPLAY || 'Impact', FB = G.FONT_BODY || 'Arial';
      ctx.save();
      const g = ctx.createLinearGradient(0, 520, 0, 720); g.addColorStop(0, 'rgba(5,6,10,0)'); g.addColorStop(0.35, 'rgba(5,6,10,0.8)'); g.addColorStop(1, 'rgba(5,6,10,0.92)');
      ctx.fillStyle = g; ctx.fillRect(0, 520, 1280, 200);
      for (let d = -4; d <= 4; d++) {
        const id = L[(i0 + d + L.length * 4) % L.length], it = info(id), x = 640 + d * 118, big = d === 0;
        const sz = big ? 92 : 56 - Math.abs(d) * 4;
        ctx.globalAlpha = big ? 1 : 0.75 - Math.abs(d) * 0.13;
        ctx.fillStyle = 'rgba(' + (it.rgb || '57,255,106') + ',' + (big ? 0.28 : 0.12) + ')';
        ctx.beginPath(); ctx.arc(x, 612, sz * 0.62, 0, TAU); ctx.fill();
        if (big) { ctx.strokeStyle = it.color; ctx.lineWidth = 3; ctx.stroke(); }
        try { window.Stash.drawItem(ctx, id, x, 612, sz); } catch (err) { /* */ }
      }
      ctx.globalAlpha = 1; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
      const it = info(sel), f = FIN[sel] || FIN.bong;
      ctx.font = '30px ' + FD; ctx.fillStyle = it.color; ctx.fillText(f.title, 640, 540);
      ctx.font = '600 13px ' + FB; ctx.fillStyle = '#cfd3da';
      ctx.fillText(String(it.short || it.name).toUpperCase() + ' FINISHER   •   ← → PICK   •   ↓ ↓ E TO FINISH THEM', 640, 690);
      ctx.restore();
    }
  };
  window.Finishers = Finishers;
})();
