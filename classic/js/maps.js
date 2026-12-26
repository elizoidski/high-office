// HIGH OFFICE — js/maps.js: six extra stages on top of THE CAVE (stage.js). Wraps Stage.drawBack/drawMid/drawFront;
// when the current map is 'cave' it hands straight back to stage.js. Exposes window.Maps.
// Which map: G.settings.stage = 'ladder' (rotates with the ladder), 'random' (new pick each fight) or a map id.
(function () {
  'use strict';
  const W = 1280, H = 720, M = 40, CAM_MAX = 720, FLOOR_Y = 600, TAU = Math.PI * 2;
  const P_FAR = 0.2, P_MID = 0.5;
  const FAR_W = W + Math.ceil(CAM_MAX * P_FAR) + 2 * M, MID_W = W + Math.ceil(CAM_MAX * P_MID) + 2 * M;

  function mk(w, h) { const c = document.createElement('canvas'); c.width = w; c.height = h; return c; }
  function rng(seed) { let s = seed >>> 0 || 1; return () => { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s / 4294967296; }; }
  const FD = (n) => n + 'px ' + ((window.G && window.G.FONT_DISPLAY) || 'Impact, sans-serif');
  function grad(q, y0, y1, stops) { const g = q.createLinearGradient(0, y0, 0, y1); stops.forEach((s) => g.addColorStop(s[0], s[1])); return g; }
  function rect(q, c, x, y, w, h) { q.fillStyle = c; q.fillRect(x, y, w, h); }
  function glow(q, x, y, r, col) { const g = q.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, col); g.addColorStop(1, 'rgba(0,0,0,0)'); q.fillStyle = g; q.fillRect(x - r, y - r, r * 2, r * 2); }
  // simple perspective floor: horizon row hz, near row H, lines converge to the screen centre and slide with the camera
  function persp(ctx, camX, hz, top, cols, lines, lineCol, spacing) {
    ctx.fillStyle = grad(ctx, hz, H, cols); ctx.fillRect(-M, hz, W + 2 * M, H - hz + M);
    if (!lines) return;
    ctx.strokeStyle = lineCol; ctx.lineWidth = 2;
    const sp = spacing || 160;
    for (let wx = -sp * 2; wx < 2000 + sp * 2; wx += sp) {
      const sx = wx - camX; const bx = W / 2 + (sx - W / 2) * 1.9;
      ctx.beginPath(); ctx.moveTo(W / 2 + (sx - W / 2) * 0.62, top); ctx.lineTo(bx, H + M); ctx.stroke();
    }
    for (let i = 1; i < 6; i++) { const y = top + (H - top) * Math.pow(i / 6, 1.6); ctx.beginPath(); ctx.moveTo(-M, y); ctx.lineTo(W + M, y); ctx.stroke(); }
  }

  // ---------------------------------------------------------------- the maps
  const MAPS = {
    rooftop: {
      name: 'THE PENTHOUSE ROOF', sub: 'NO HELICOPTERS WERE HARMED',
      far(q, R) {
        q.fillStyle = grad(q, 0, 520, [[0, '#060a1c'], [0.6, '#16204a'], [1, '#3a2f5c']]); q.fillRect(0, 0, FAR_W, H);
        for (let i = 0; i < 160; i++) { q.globalAlpha = 0.3 + R() * 0.7; rect(q, '#fff', R() * FAR_W, R() * 330, 2, 2); }
        q.globalAlpha = 1; q.fillStyle = '#f4f1dc'; q.beginPath(); q.arc(FAR_W * 0.78, 110, 44, 0, TAU); q.fill();
        q.fillStyle = '#16204a'; q.beginPath(); q.arc(FAR_W * 0.78 + 16, 100, 40, 0, TAU); q.fill();
        for (let x = 0; x < FAR_W;) { // distant skyline
          const w = 40 + R() * 70, h = 90 + R() * 200;
          rect(q, '#151a33', x, 520 - h, w, h);
          for (let wy = 520 - h + 10; wy < 510; wy += 14) for (let wx = x + 6; wx < x + w - 6; wx += 11) if (R() < 0.3) rect(q, R() < 0.5 ? '#ffd98a' : '#9fc4ff', wx, wy, 5, 7);
          x += w + 4;
        }
      },
      mid(q, R) {
        for (let x = -20; x < MID_W;) { // nearer towers
          const w = 120 + R() * 120, h = 220 + R() * 220;
          q.fillStyle = grad(q, 500 - h, 500, [[0, '#232a4a'], [1, '#0d1024']]); q.fillRect(x, 500 - h, w, h);
          for (let wy = 500 - h + 16; wy < 490; wy += 22) for (let wx = x + 10; wx < x + w - 12; wx += 18) if (R() < 0.38) rect(q, R() < 0.6 ? '#ffcf6b' : '#7fb0ff', wx, wy, 9, 12);
          if (R() < 0.5) { rect(q, '#0d1024', x + w / 2 - 2, 500 - h - 60, 4, 60); }
          x += w + 30 + R() * 60;
        }
        rect(q, '#2a2d38', 0, 470, MID_W, 40); rect(q, '#3b3f4d', 0, 466, MID_W, 6); // parapet
        for (let x = 30; x < MID_W; x += 260) { rect(q, '#5c616e', x, 420, 90, 50); rect(q, '#454955', x + 8, 428, 74, 34); for (let k = 0; k < 4; k++) rect(q, '#2b2e37', x + 12, 432 + k * 8, 66, 3); }
      },
      floor(ctx, camX, t) {
        persp(ctx, camX, 500, 500, [[0, '#3a3d48'], [1, '#1d1f26']], true, 'rgba(255,255,255,0.05)', 220);
        const cx = 1000 - camX; ctx.save(); ctx.strokeStyle = 'rgba(255,214,77,0.55)'; ctx.lineWidth = 6;
        ctx.beginPath(); ctx.ellipse(cx, 640, 300, 60, 0, 0, TAU); ctx.stroke();
        ctx.fillStyle = 'rgba(255,214,77,0.5)'; ctx.font = FD(70); ctx.textAlign = 'center'; ctx.save(); ctx.translate(cx, 660); ctx.scale(1, 0.35); ctx.fillText('H', 0, 0); ctx.restore();
        ctx.restore();
      },
      anim(ctx, camX, t) {
        ctx.save(); ctx.globalCompositeOperation = 'lighter';
        [[200, 0.35, 0.7], [1500, -0.25, 0.9]].forEach((s, i) => {
          const bx = s[0] - camX * P_MID, a = s[1] + Math.sin(t * s[2] + i) * 0.55;
          ctx.save(); ctx.translate(bx, 520); ctx.rotate(a);
          const g = ctx.createLinearGradient(0, 0, 0, -900); g.addColorStop(0, 'rgba(200,220,255,0.28)'); g.addColorStop(1, 'rgba(200,220,255,0)');
          ctx.fillStyle = g; ctx.beginPath(); ctx.moveTo(-14, 0); ctx.lineTo(-120, -900); ctx.lineTo(120, -900); ctx.lineTo(14, 0); ctx.fill(); ctx.restore();
        });
        ctx.restore();
        if (Math.sin(t * 3) > 0.6) for (let i = 0; i < 5; i++) { const x = (i * 433 + 120) - camX * P_MID; glow(ctx, x, 140 + (i % 3) * 40, 10, 'rgba(255,40,40,0.9)'); }
      }
    },
    dispensary: {
      name: 'THE DISPENSARY', sub: 'PLEASE HAVE ID READY',
      far(q, R) {
        q.fillStyle = grad(q, 0, H, [[0, '#14231a'], [1, '#0a120d']]); q.fillRect(0, 0, FAR_W, H);
        for (let x = 0; x < FAR_W; x += 46) rect(q, 'rgba(255,255,255,0.025)', x, 0, 22, H); // wallpaper stripes
      },
      mid(q, R) {
        const jarCols = ['#39ff6a', '#ffd34d', '#b04dff', '#ff7ab8', '#9fe3ff', '#ff8a2a'];
        for (let s = 0; s < 3; s++) {
          const x0 = 60 + s * 560;
          rect(q, '#3a2616', x0, 130, 440, 340); rect(q, '#24170d', x0 + 10, 140, 420, 320);
          for (let row = 0; row < 4; row++) {
            const y = 150 + row * 80; rect(q, '#5a3a20', x0 + 10, y + 62, 420, 8);
            for (let j = 0; j < 7; j++) {
              const jx = x0 + 24 + j * 58, col = jarCols[(row * 7 + j + s) % jarCols.length];
              q.fillStyle = 'rgba(220,240,230,0.25)'; q.fillRect(jx, y + 18, 40, 44);
              q.fillStyle = col; q.globalAlpha = 0.75; q.fillRect(jx + 4, y + 34, 32, 26); q.globalAlpha = 1;
              rect(q, '#1c1c1c', jx - 2, y + 12, 44, 8); rect(q, '#fff', jx + 8, y + 40, 24, 10);
            }
          }
        }
        rect(q, '#2b1b10', 0, 400, MID_W, 90); rect(q, '#6b4a2a', 0, 396, MID_W, 10); // counter
        rect(q, 'rgba(160,230,255,0.15)', 0, 340, MID_W, 56);
      },
      floor(ctx, camX) {
        persp(ctx, camX, 490, 490, [[0, '#2a3a2e'], [1, '#121a14']], false);
        ctx.save();
        for (let r = 0; r < 6; r++) {
          const y0 = 490 + (H - 490) * Math.pow(r / 6, 1.5), y1 = 490 + (H - 490) * Math.pow((r + 1) / 6, 1.5);
          for (let c = -2; c < 22; c++) {
            if ((r + c) % 2) continue;
            const wx = c * 110 - camX, f0 = 0.62 + 1.28 * (y0 - 490) / (H - 490), f1 = 0.62 + 1.28 * (y1 - 490) / (H - 490);
            const p = (x, f) => W / 2 + (x - W / 2) * f;
            ctx.fillStyle = 'rgba(240,240,230,0.08)';
            ctx.beginPath(); ctx.moveTo(p(wx, f0), y0); ctx.lineTo(p(wx + 110, f0), y0); ctx.lineTo(p(wx + 110, f1), y1); ctx.lineTo(p(wx, f1), y1); ctx.fill();
          }
        }
        ctx.restore();
      },
      anim(ctx, camX, t) {
        const x = 1000 - camX * P_MID, on = Math.sin(t * 7) > -0.85;
        ctx.save(); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.font = FD(64); ctx.shadowBlur = on ? 30 : 0; ctx.shadowColor = '#39ff6a';
        ctx.fillStyle = on ? '#b8ffcc' : '#2f4a37'; ctx.fillText('OPEN', x - 70, 70);
        ctx.shadowColor = '#ff2bd6'; ctx.fillStyle = '#ffc2f2'; ctx.fillText('4:20', x + 110, 70);
        ctx.restore();
      }
    },
    mesa: {
      name: 'SUNDOWN MESA', sub: 'THE COYOTES ARE WATCHING',
      far(q, R) {
        q.fillStyle = grad(q, 0, 500, [[0, '#2b1748'], [0.45, '#c2456b'], [0.8, '#ff9a4d'], [1, '#ffd38a']]); q.fillRect(0, 0, FAR_W, H);
        q.fillStyle = '#fff1b8'; q.beginPath(); q.arc(FAR_W * 0.55, 470, 90, 0, TAU); q.fill();
        q.fillStyle = '#7a2f4c';
        q.beginPath(); q.moveTo(0, 500);
        for (let x = 0; x <= FAR_W; x += 30) q.lineTo(x, 430 - Math.max(0, Math.sin(x * 0.006 + 1) * 110) - (x % 300 < 200 ? 20 : 0));
        q.lineTo(FAR_W, 500); q.fill();
      },
      mid(q, R) {
        q.fillStyle = '#4a1f2e';
        [[80, 260, 330], [700, 380, 260], [1300, 300, 300]].forEach((m) => { q.beginPath(); q.moveTo(m[0], 500); q.lineTo(m[0] + 40, m[2]); q.lineTo(m[0] + m[1] - 40, m[2]); q.lineTo(m[0] + m[1], 500); q.fill(); });
        for (let i = 0; i < 6; i++) { // cacti
          const x = 140 + i * 280 + R() * 80, h = 90 + R() * 70;
          q.fillStyle = '#2b3d26'; q.fillRect(x, 500 - h, 18, h);
          q.fillRect(x - 24, 500 - h * 0.6, 24, 12); q.fillRect(x - 24, 500 - h * 0.85, 12, h * 0.25 + 12);
          q.fillRect(x + 18, 500 - h * 0.45, 22, 12); q.fillRect(x + 28, 500 - h * 0.7, 12, h * 0.25 + 12);
        }
      },
      floor(ctx, camX) {
        persp(ctx, camX, 496, 496, [[0, '#c9824a'], [1, '#7a4426']], false);
        ctx.fillStyle = 'rgba(80,40,20,0.25)';
        for (let i = 0; i < 40; i++) { const wx = (i * 211) % 2000, sx = wx - camX, y = 520 + (i * 37) % 180; ctx.fillRect(W / 2 + (sx - W / 2) * (0.7 + (y - 496) / 200), y, 6, 3); }
      },
      anim(ctx, camX, t) {
        const fx = 1000 - camX; // campfire on the world floor (behind fighters)
        glow(ctx, fx, 560, 160 + Math.sin(t * 13) * 10, 'rgba(255,140,40,0.35)');
        ctx.fillStyle = '#4a2a14'; ctx.fillRect(fx - 40, 560, 80, 10);
        for (let i = 0; i < 3; i++) {
          const h = 40 + Math.sin(t * 11 + i * 2) * 10;
          ctx.fillStyle = ['#ff5a1f', '#ffb347', '#fff1b8'][i];
          ctx.beginPath(); ctx.moveTo(fx - 26 + i * 8, 562); ctx.quadraticCurveTo(fx + Math.sin(t * 9 + i) * 8, 562 - h * (1.4 - i * 0.3), fx + 26 - i * 8, 562); ctx.fill();
        }
        const tw = ((t * 140) % 2600) - 300 - camX; // tumbleweed
        ctx.save(); ctx.translate(tw, 560 - Math.abs(Math.sin(t * 4)) * 30); ctx.rotate(t * 5);
        ctx.strokeStyle = '#8a6a3a'; ctx.lineWidth = 2;
        for (let i = 0; i < 6; i++) { ctx.beginPath(); ctx.arc(0, 0, 22, i, i + 2.4); ctx.stroke(); }
        ctx.restore();
      }
    },
    rave: {
      name: 'WAREHOUSE RAVE', sub: 'THE BASS IS A HEALTH HAZARD',
      far(q, R) {
        q.fillStyle = '#07060c'; q.fillRect(0, 0, FAR_W, H);
        for (let x = 0; x < FAR_W; x += 120) { rect(q, '#14121e', x, 0, 8, 480); }
        for (let y = 60; y < 480; y += 90) rect(q, '#14121e', 0, y, FAR_W, 6);
      },
      mid(q, R) {
        const cx = MID_W / 2;
        rect(q, '#191624', cx - 260, 300, 520, 180); rect(q, '#24203a', cx - 270, 290, 540, 14); // DJ booth
        for (let s = -1; s <= 1; s += 2) { // speaker stacks
          for (let k = 0; k < 3; k++) {
            const x = cx + s * 420 - 70, y = 220 + k * 90;
            rect(q, '#121018', x, y, 140, 86); q.strokeStyle = '#2b2838'; q.lineWidth = 4; q.strokeRect(x, y, 140, 86);
            q.fillStyle = '#05040a'; q.beginPath(); q.arc(x + 70, y + 43, 32, 0, TAU); q.fill(); q.strokeStyle = '#3a3650'; q.stroke();
          }
        }
        q.fillStyle = '#0c0a14';
        for (let i = 0; i < 40; i++) { const x = R() * MID_W, s = 0.8 + R() * 0.4; q.beginPath(); q.arc(x, 455 - 40 * s, 14 * s, 0, TAU); q.fill(); q.fillRect(x - 18 * s, 455 - 28 * s, 36 * s, 60); }
      },
      floor(ctx, camX, t) {
        persp(ctx, camX, 490, 490, [[0, '#15121f'], [1, '#07060c']], true, 'rgba(176,77,255,0.12)', 160);
      },
      anim(ctx, camX, t) {
        const beat = Math.max(0, 1 - ((t * 2.1) % 1) * 3);
        ctx.save(); ctx.globalCompositeOperation = 'lighter';
        const cx = MID_W / 2 - M - camX * P_MID;
        const cols = ['rgba(57,255,106,', 'rgba(255,43,214,', 'rgba(77,182,255,'];
        for (let i = 0; i < 9; i++) {
          const a = Math.PI / 2 + Math.sin(t * (0.8 + i * 0.13) + i) * 1.1;
          ctx.strokeStyle = cols[i % 3] + (0.35 + 0.4 * beat) + ')'; ctx.lineWidth = 3;
          ctx.beginPath(); ctx.moveTo(cx + (i - 4) * 30, 300); ctx.lineTo(cx + (i - 4) * 30 + Math.cos(a) * 1600, 300 + Math.sin(a) * 1600); ctx.stroke();
        }
        glow(ctx, cx, 300, 200, 'rgba(176,77,255,' + (0.25 + 0.3 * beat) + ')');
        // crowd bob (heads and arms over the prerendered crowd)
        ctx.globalCompositeOperation = 'source-over'; ctx.fillStyle = '#0c0a14';
        for (let i = 0; i < 26; i++) { const x = ((i * 97) % MID_W) - M - camX * P_MID, b = Math.abs(Math.sin(t * 4.2 + i)) * 10; ctx.beginPath(); ctx.arc(x, 405 - b, 13, 0, TAU); ctx.fill(); if (i % 3 === 0) ctx.fillRect(x + 8, 360 - b * 2, 5, 44); }
        ctx.restore();
        if (beat > 0.85) { ctx.fillStyle = 'rgba(255,255,255,0.05)'; ctx.fillRect(-M, -M, W + 2 * M, H + 2 * M); }
      }
    },
    yacht: {
      name: 'THE SUPERYACHT', sub: 'INTERNATIONAL WATERS, INTERNATIONAL RULES',
      far(q, R) {
        q.fillStyle = grad(q, 0, 420, [[0, '#3b2a6a'], [0.5, '#ff6f61'], [1, '#ffcf7a']]); q.fillRect(0, 0, FAR_W, 420);
        q.fillStyle = '#fff3c4'; q.beginPath(); q.arc(FAR_W * 0.4, 380, 70, 0, TAU); q.fill();
        q.fillStyle = grad(q, 410, H, [[0, '#ff8f6b'], [0.25, '#2a4d7a'], [1, '#0f2240']]); q.fillRect(0, 410, FAR_W, H - 410);
        q.fillStyle = '#3a2d4a'; q.beginPath(); q.moveTo(FAR_W * 0.75, 412); q.quadraticCurveTo(FAR_W * 0.82, 360, FAR_W * 0.9, 412); q.fill();
      },
      mid(q, R) {
        rect(q, '#e9e4da', 0, 300, MID_W, 170); // cabin wall
        for (let x = 40; x < MID_W; x += 160) { rect(q, '#1b2a3e', x, 330, 120, 60); rect(q, 'rgba(255,207,122,0.35)', x + 6, 336, 50, 48); }
        rect(q, '#c9c2b4', 0, 296, MID_W, 8); rect(q, '#b8b1a3', 0, 460, MID_W, 12);
        q.strokeStyle = '#d8dee6'; q.lineWidth = 5;
        for (let y = 430; y <= 470; y += 20) { q.beginPath(); q.moveTo(0, y); q.lineTo(MID_W, y); q.stroke(); }
        for (let x = 0; x < MID_W; x += 90) { q.beginPath(); q.moveTo(x, 420); q.lineTo(x, 480); q.stroke(); }
        for (let x = 300; x < MID_W; x += 700) { q.strokeStyle = '#ff5a3c'; q.lineWidth = 12; q.beginPath(); q.arc(x, 445, 26, 0, TAU); q.stroke(); q.strokeStyle = '#fff'; q.lineWidth = 12; for (let k = 0; k < 4; k++) { q.beginPath(); q.arc(x, 445, 26, k * Math.PI / 2, k * Math.PI / 2 + 0.4); q.stroke(); } }
      },
      floor(ctx, camX) {
        persp(ctx, camX, 480, 480, [[0, '#a56a3c'], [1, '#5e3a20']], false);
        ctx.strokeStyle = 'rgba(40,20,10,0.45)'; ctx.lineWidth = 2;
        for (let i = 1; i < 14; i++) { const y = 480 + (H - 480) * Math.pow(i / 14, 1.4); ctx.beginPath(); ctx.moveTo(-M, y); ctx.lineTo(W + M, y); ctx.stroke(); }
      },
      anim(ctx, camX, t) {
        ctx.save(); ctx.globalAlpha = 0.5; ctx.fillStyle = '#ffe0a0';
        for (let i = 0; i < 30; i++) { const x = ((i * 59 + t * 20 * (1 + (i % 3))) % FAR_W) - M - camX * P_FAR; ctx.fillRect(x, 420 + (i % 5) * 6, 18 + (i % 4) * 6, 2); }
        ctx.globalAlpha = 1; ctx.strokeStyle = '#1b1b24'; ctx.lineWidth = 3;
        for (let i = 0; i < 3; i++) { const x = ((t * 40 + i * 400) % 1800) - 200 - camX * 0.3, y = 120 + i * 50 + Math.sin(t * 2 + i) * 10, f = Math.sin(t * 8 + i) * 8; ctx.beginPath(); ctx.moveTo(x - 16, y + f); ctx.quadraticCurveTo(x - 8, y - 6, x, y); ctx.quadraticCurveTo(x + 8, y - 6, x + 16, y + f); ctx.stroke(); }
        ctx.restore();
      }
    },
    summit: {
      name: 'THE SUMMIT HALL', sub: 'THE PRESS IS ROLLING',
      far(q, R) {
        q.fillStyle = grad(q, 0, H, [[0, '#2a1f18'], [1, '#120c08']]); q.fillRect(0, 0, FAR_W, H);
        q.fillStyle = 'rgba(255,214,140,0.12)'; for (let x = 60; x < FAR_W; x += 220) { q.beginPath(); q.arc(x, 0, 90, 0, Math.PI); q.fill(); }
      },
      mid(q, R) {
        const flagCols = [['#2457b8', '#fff', '#c8102e'], ['#1d8a4a', '#fff', '#e07a1f'], ['#111', '#d00', '#f6c200'], ['#5aa0e0', '#fff', '#5aa0e0'], ['#8a1538', '#fff', '#8a1538'], ['#007a5e', '#f6c200', '#c8102e']];
        for (let i = 0; i < 8; i++) {
          const x = 70 + i * 200, f = flagCols[i % flagCols.length];
          rect(q, '#3a2b1e', x + 70, 60, 6, 410);
          for (let k = 0; k < 3; k++) rect(q, f[k], x, 80 + k * 40, 70, 40); // tricolour summit banners
          rect(q, 'rgba(0,0,0,0.2)', x + 50, 80, 20, 120);
        }
        for (let i = 0; i < 5; i++) { const x = 160 + i * 340; q.fillStyle = grad(q, 0, 480, [[0, '#d8c6a4'], [1, '#8a7656']]); q.fillRect(x, 30, 50, 450); rect(q, '#e6d8bc', x - 8, 30, 66, 16); rect(q, '#e6d8bc', x - 8, 464, 66, 16); }
        rect(q, '#5a1420', MID_W / 2 - 60, 360, 120, 120); rect(q, '#7a1c2c', MID_W / 2 - 70, 350, 140, 14); // podium
        q.fillStyle = '#d4af37'; q.beginPath(); q.arc(MID_W / 2, 410, 22, 0, TAU); q.fill();
      },
      floor(ctx, camX) {
        persp(ctx, camX, 486, 486, [[0, '#4a1018'], [1, '#22070b']], false);
        ctx.fillStyle = 'rgba(212,175,55,0.35)'; ctx.fillRect(-M, 486, W + 2 * M, 4);
        const cx = 1000 - camX; ctx.fillStyle = 'rgba(160,20,40,0.5)';
        ctx.beginPath(); ctx.moveTo(cx - 140, 490); ctx.lineTo(cx + 140, 490); ctx.lineTo(cx + 420, H + M); ctx.lineTo(cx - 420, H + M); ctx.fill();
      },
      anim(ctx, camX, t) {
        for (let i = 0; i < 12; i++) { // camera flashes from the press pit
          const ph = (t * (0.7 + (i % 5) * 0.21) + i * 0.37) % 1;
          if (ph > 0.06) continue;
          const x = ((i * 173) % MID_W) - M - camX * P_MID, y = 420 + (i % 3) * 20;
          glow(ctx, x, y, 60, 'rgba(255,255,255,' + (0.9 - ph * 12) + ')');
        }
      },
      front(ctx, camX, t) {
        ctx.fillStyle = '#08060a';
        for (let i = 0; i < 14; i++) { const x = ((i * 157) % 2200) - camX * 1.3 - 100, h = 22 + (i % 3) * 10; ctx.beginPath(); ctx.arc(x, H + 10 - h, 30, 0, TAU); ctx.fill(); }
      }
    }
  };
  const ORDER = ['cave', 'rooftop', 'dispensary', 'mesa', 'rave', 'yacht', 'summit'];
  const NAMES = { cave: 'THE CAVE' };
  Object.keys(MAPS).forEach((k) => { NAMES[k] = MAPS[k].name; });

  const layers = {};
  function ensure(id) {
    if (layers[id]) return layers[id];
    const m = MAPS[id], L = { far: mk(FAR_W, H), mid: mk(MID_W, H) };
    try { m.far(L.far.getContext('2d'), rng(id.length * 977 + 13)); m.mid(L.mid.getContext('2d'), rng(id.length * 131 + 7)); }
    catch (err) { console.error('[maps ' + id + ']', err); }
    const v = mk(W, H), q = v.getContext('2d'), g = q.createRadialGradient(W / 2, H / 2, H * 0.35, W / 2, H / 2, H * 0.95);
    g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(0,0,0,0.55)'); q.fillStyle = g; q.fillRect(0, 0, W, H);
    L.vig = v;
    return (layers[id] = L);
  }

  // ---------------------------------------------------------------- choosing the map
  let fightKey = null, chosen = 'cave';
  function current(G) {
    if (!G || G.state === 'title' || G.state === 'howto' || G.state === 'roster') return 'cave';
    const want = (G.settings && G.settings.stage) || 'ladder';
    if (G.enemy !== fightKey) {
      fightKey = G.enemy;
      if (want === 'random') chosen = ORDER[(Math.random() * ORDER.length) | 0];
      else if (want === 'ladder') chosen = ORDER[(G.ladderIndex | 0) % ORDER.length];
      else chosen = ORDER.indexOf(want) >= 0 ? want : 'cave';
    }
    return chosen;
  }
  const cam = (G) => Math.round((G && G.cam && G.cam.x) || 0);
  const now = (G) => (G && G.t) || 0;

  function install() {
    const S = window.Stage;
    if (!S || S._maps) return;
    S._maps = true;
    const base = { drawBack: S.drawBack, drawMid: S.drawMid, drawFront: S.drawFront };
    S.drawBack = function (ctx, G) {
      const id = current(G); if (id === 'cave') return base.drawBack.call(S, ctx, G);
      const L = ensure(id), cx = cam(G), m = MAPS[id];
      ctx.drawImage(L.far, -M - Math.round(cx * P_FAR), 0);
      ctx.drawImage(L.mid, -M - Math.round(cx * P_MID), 0);
    };
    S.drawMid = function (ctx, G) {
      const id = current(G); if (id === 'cave') return base.drawMid.call(S, ctx, G);
      const cx = cam(G), m = MAPS[id];
      ctx.save(); ctx.translate(cx, 0); // core has translated into world space: we draw in screen space
      try { m.floor(ctx, cx, now(G)); if (m.anim) m.anim(ctx, cx, now(G)); } catch (err) { /* */ }
      ctx.restore();
    };
    S.drawFront = function (ctx, G) {
      const id = current(G); if (id === 'cave') return base.drawFront.call(S, ctx, G);
      const cx = cam(G), m = MAPS[id];
      try { if (m.front) m.front(ctx, cx, now(G)); } catch (err) { /* */ }
      ctx.drawImage(ensure(id).vig, 0, 0);
      if (G && G.state === 'fight' && G.fightPhase === 'intro' && G.phaseT < 1.6) { // stage title card
        const a = Math.min(1, G.phaseT * 4) * Math.min(1, (1.6 - G.phaseT) * 3);
        ctx.save(); ctx.globalAlpha = a; ctx.textAlign = 'center';
        ctx.font = FD(30); ctx.fillStyle = '#fff'; ctx.fillText(m.name, W / 2, 664);
        ctx.font = '600 13px ' + ((G.FONT_BODY) || 'Arial'); ctx.fillStyle = '#cfd3da'; ctx.fillText(m.sub, W / 2, 688);
        ctx.restore();
      }
    };
  }
  install();
  window.Maps = { ORDER: ORDER, NAMES: NAMES, MAPS: MAPS, current: current, install: install };
})();
