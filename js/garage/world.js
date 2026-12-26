// HIGH OFFICE — THE GARAGE: js/garage/world.js
// Builds the man cave: procedural textures, furniture, lights, colliders, interactables and item billboards.
// Room: x -8..8, z -6..6, ceiling 3.4 m. The roll-up door is on the z = -6 wall. Exposes window.GarageWorld.
(function () {
  'use strict';
  const TAU = Math.PI * 2, OL = '#12151c';
  const RW = 8, RD = 6, RH = 3.4;

  function rnd(seed) { let s = seed >>> 0 || 1; return () => { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s / 4294967296; }; }
  function hex(c, a) { const n = parseInt(c.slice(1), 16); return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255, a == null ? 1 : a]; }
  function rr(q, x, y, w, h, r) { q.beginPath(); q.moveTo(x + r, y); q.arcTo(x + w, y, x + w, y + h, r); q.arcTo(x + w, y + h, x, y + h, r); q.arcTo(x, y + h, x, y, r); q.arcTo(x, y, x + w, y, r); q.closePath(); }
  function speck(q, w, h, n, R, cols, smin, smax) { for (let i = 0; i < n; i++) { q.fillStyle = cols[(R() * cols.length) | 0]; const s = smin + R() * (smax - smin); q.fillRect(R() * w, R() * h, s, s); } }

  // ---------------------------------------------------------------- textures
  const T = {
    concrete(q, w, h) {
      const R = rnd(11); q.fillStyle = '#77756f'; q.fillRect(0, 0, w, h);
      speck(q, w, h, 9000, R, ['rgba(0,0,0,0.08)', 'rgba(255,255,255,0.06)', 'rgba(60,50,40,0.1)'], 1, 3);
      for (let i = 0; i < 7; i++) { const g = q.createRadialGradient(R() * w, R() * h, 2, R() * w, R() * h, 30 + R() * 70); g.addColorStop(0, 'rgba(20,18,16,0.35)'); g.addColorStop(1, 'rgba(20,18,16,0)'); q.fillStyle = g; q.fillRect(0, 0, w, h); }
      q.strokeStyle = 'rgba(30,28,26,0.35)'; q.lineWidth = 1.5;
      for (let i = 0; i < 5; i++) { let x = R() * w, y = R() * h; q.beginPath(); q.moveTo(x, y); for (let k = 0; k < 8; k++) { x += (R() - 0.5) * 40; y += R() * 30; q.lineTo(x, y); } q.stroke(); }
      q.strokeStyle = 'rgba(0,0,0,0.25)'; q.lineWidth = 3; q.strokeRect(0, 0, w, h); // slab joints
    },
    block(q, w, h) {
      const R = rnd(7); q.fillStyle = '#6e7279'; q.fillRect(0, 0, w, h);
      const bw = w / 5, bh = h / 10;
      for (let r = 0; r < 10; r++) for (let c = -1; c < 6; c++) {
        const x = c * bw + (r % 2) * bw / 2, y = r * bh, v = 128 + R() * 16;
        q.fillStyle = 'rgb(' + (v - 6) + ',' + v + ',' + (v + 10) + ')'; q.fillRect(x + 3, y + 3, bw - 6, bh - 6);
      }
      speck(q, w, h, 3000, R, ['rgba(0,0,0,0.07)', 'rgba(255,255,255,0.05)'], 1, 2);
      const g = q.createLinearGradient(0, h * 0.75, 0, h); g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(10,10,14,0.35)'); q.fillStyle = g; q.fillRect(0, 0, w, h);
    },
    ceiling(q, w, h) { const R = rnd(3); q.fillStyle = '#2b2d33'; q.fillRect(0, 0, w, h); speck(q, w, h, 3000, R, ['rgba(0,0,0,0.2)', 'rgba(255,255,255,0.04)'], 1, 3); },
    door(q, w, h) {
      q.fillStyle = '#9da3ab'; q.fillRect(0, 0, w, h);
      for (let i = 0; i < 5; i++) {
        const y = i * h / 5; const g = q.createLinearGradient(0, y, 0, y + h / 5); g.addColorStop(0, '#b7bcc3'); g.addColorStop(0.5, '#9da3ab'); g.addColorStop(1, '#6d737b');
        q.fillStyle = g; q.fillRect(0, y, w, h / 5); q.fillStyle = '#3d4249'; q.fillRect(0, y + h / 5 - 3, w, 3);
        for (let k = 1; k < 4; k++) { q.fillStyle = 'rgba(0,0,0,0.12)'; q.fillRect(0, y + k * h / 20, w, 2); }
      }
      const R = rnd(5); speck(q, w, h, 1500, R, ['rgba(80,60,40,0.12)', 'rgba(0,0,0,0.08)'], 1, 4);
      q.fillStyle = '#2b2f36'; q.fillRect(w / 2 - 30, h - 40, 60, 10);
    },
    wood(q, w, h) {
      const R = rnd(9); q.fillStyle = '#6b4426'; q.fillRect(0, 0, w, h);
      for (let i = 0; i < 4; i++) { q.fillStyle = 'rgba(' + (90 + R() * 30 | 0) + ',' + (55 + R() * 20 | 0) + ',30,0.6)'; q.fillRect(0, i * h / 4, w, h / 4 - 2); }
      q.strokeStyle = 'rgba(40,22,10,0.35)'; for (let i = 0; i < 60; i++) { q.lineWidth = 1 + R(); const y = R() * h; q.beginPath(); q.moveTo(0, y); q.bezierCurveTo(w * 0.3, y + (R() - 0.5) * 10, w * 0.6, y + (R() - 0.5) * 10, w, y + (R() - 0.5) * 6); q.stroke(); }
    },
    fabric(q, w, h) { const R = rnd(13); q.fillStyle = '#ffffff'; q.fillRect(0, 0, w, h); for (let y = 0; y < h; y += 2) { q.fillStyle = 'rgba(0,0,0,' + (0.04 + R() * 0.05) + ')'; q.fillRect(0, y, w, 1); } speck(q, w, h, 2000, R, ['rgba(0,0,0,0.08)', 'rgba(255,255,255,0.2)'], 1, 2); },
    rug(q, w, h) {
      q.fillStyle = '#5a1a22'; q.fillRect(0, 0, w, h);
      q.strokeStyle = '#d9a441'; q.lineWidth = 10; q.strokeRect(18, 18, w - 36, h - 36);
      q.strokeStyle = '#1f3557'; q.lineWidth = 16; q.strokeRect(40, 40, w - 80, h - 80);
      const cx = w / 2, cy = h / 2;
      for (let r = 6; r > 0; r--) { q.fillStyle = r % 2 ? '#1f3557' : '#d9a441'; q.beginPath(); for (let i = 0; i <= 16; i++) { const a = i / 16 * TAU, rad = r * 30 * (i % 2 ? 0.75 : 1); q[i ? 'lineTo' : 'moveTo'](cx + Math.cos(a) * rad * 1.3, cy + Math.sin(a) * rad); } q.fill(); }
      const R = rnd(17); speck(q, w, h, 6000, R, ['rgba(0,0,0,0.12)', 'rgba(255,255,255,0.05)'], 1, 2);
    },
    felt(q, w, h) { const R = rnd(19); q.fillStyle = '#1f6b3c'; q.fillRect(0, 0, w, h); speck(q, w, h, 4000, R, ['rgba(0,0,0,0.1)', 'rgba(255,255,255,0.05)'], 1, 2); },
    pegboard(q, w, h) {
      q.fillStyle = '#b48a5a'; q.fillRect(0, 0, w, h);
      q.fillStyle = 'rgba(40,25,10,0.6)'; for (let y = 8; y < h; y += 16) for (let x = 8; x < w; x += 16) { q.beginPath(); q.arc(x, y, 2.2, 0, TAU); q.fill(); }
      q.fillStyle = '#c0392b'; rr(q, 40, 40, 20, 90, 6); q.fill(); q.fillStyle = '#9aa3ad'; q.fillRect(44, 130, 12, 70);   // screwdriver
      q.fillStyle = '#2c3e50'; q.fillRect(110, 50, 16, 110); q.fillStyle = '#9aa3ad'; q.fillRect(95, 40, 46, 24);          // hammer
      q.strokeStyle = '#9aa3ad'; q.lineWidth = 12; q.beginPath(); q.arc(220, 90, 34, 0.3, 5.9); q.stroke();                     // wrench-ish ring
      q.fillStyle = '#f1c40f'; rr(q, 300, 50, 70, 50, 8); q.fill(); q.fillStyle = OL; q.fillRect(330, 100, 10, 60);            // tape measure
      q.fillStyle = '#e67e22'; rr(q, 400, 40, 60, 120, 10); q.fill();                                                          // drill
    },
    glassFridge(q, w, h) {
      q.fillStyle = '#0c1a26'; q.fillRect(0, 0, w, h);
      const g = q.createLinearGradient(0, 0, w, 0); g.addColorStop(0, 'rgba(160,220,255,0.35)'); g.addColorStop(0.5, 'rgba(160,220,255,0.08)'); g.addColorStop(1, 'rgba(160,220,255,0.3)');
      q.fillStyle = g; q.fillRect(0, 0, w, h);
      for (let s = 1; s < 4; s++) { q.fillStyle = '#d9eef9'; q.fillRect(0, s * h / 4 - 3, w, 3); }
      q.strokeStyle = '#e6f6ff'; q.lineWidth = 8; q.strokeRect(4, 4, w - 8, h - 8);
    },
    jukebox(q, w, h) {
      q.fillStyle = '#1a0f0a'; q.fillRect(0, 0, w, h);
      const cols = ['#ff2bd6', '#ffd34d', '#39ff6a', '#4db6ff'];
      cols.forEach((c, i) => { q.strokeStyle = c; q.lineWidth = 10; q.beginPath(); q.arc(w / 2, h * 0.45, w * 0.42 - i * 14, Math.PI, 0); q.lineTo(w / 2 + w * 0.42 - i * 14, h * 0.95); q.moveTo(w / 2 - (w * 0.42 - i * 14), h * 0.45); q.lineTo(w / 2 - (w * 0.42 - i * 14), h * 0.95); q.stroke(); });
      q.fillStyle = '#ffe9b0'; q.font = 'bold 26px sans-serif'; q.textAlign = 'center'; q.fillText('TUNES', w / 2, h * 0.62);
    }
  };
  function neon(text, col, w, h, font) {
    return (q) => {
      q.fillStyle = '#07070b'; rr(q, 4, 4, w - 8, h - 8, 18); q.fill();
      q.strokeStyle = 'rgba(255,255,255,0.08)'; q.lineWidth = 4; q.stroke();
      q.font = font || ('bold ' + (h * 0.5 | 0) + 'px sans-serif'); q.textAlign = 'center'; q.textBaseline = 'middle';
      for (let k = 4; k >= 0; k--) { q.shadowColor = col; q.shadowBlur = 8 + k * 8; q.fillStyle = k ? col : '#ffffff'; q.globalAlpha = k ? 0.55 : 1; q.fillText(text, w / 2, h / 2 + 2); }
      q.globalAlpha = 1; q.shadowBlur = 0;
    };
  }
  function poster(kind) {
    return (q, w, h) => {
      if (kind === 'logo') {
        q.fillStyle = '#0b0c12'; q.fillRect(0, 0, w, h);
        q.textAlign = 'center'; q.font = 'bold 92px sans-serif'; q.shadowBlur = 24;
        q.shadowColor = '#39ff6a'; q.fillStyle = '#b8ffcc'; q.fillText('HIGH', w / 2, 150);
        q.shadowColor = '#ff2bd6'; q.fillStyle = '#ffc2f2'; q.fillText('OFFICE', w / 2, 260);
        q.shadowBlur = 0; q.fillStyle = '#ffd34d'; q.font = 'bold 26px sans-serif'; q.fillText('THE MANCAVE LADDER', w / 2, 330);
        q.fillStyle = '#9aa3ad'; q.font = '20px sans-serif'; q.fillText('NOW SHOWING IN YOUR GARAGE', w / 2, 460);
      } else if (kind === 'band') {
        const g = q.createLinearGradient(0, 0, 0, h); g.addColorStop(0, '#ff6f3c'); g.addColorStop(1, '#5b1a6b'); q.fillStyle = g; q.fillRect(0, 0, w, h);
        q.fillStyle = '#ffe14d'; q.beginPath(); q.arc(w / 2, h * 0.42, 120, 0, TAU); q.fill();
        q.fillStyle = '#1b1024'; for (let i = 0; i < 6; i++) q.fillRect(i * w / 6, h * 0.42 + Math.sin(i) * 20, w / 6 - 6, 300);
        q.textAlign = 'center'; q.fillStyle = '#fff'; q.font = 'bold 52px sans-serif'; q.fillText('THE DIPLOMATS', w / 2, 80);
        q.font = 'bold 26px sans-serif'; q.fillText('LIVE AT THE SUMMIT', w / 2, 120); q.fillText('ONE NIGHT ONLY • NO VETOES', w / 2, h - 30);
      } else {
        q.fillStyle = '#f2e8d5'; q.fillRect(0, 0, w, h);
        q.fillStyle = '#c0392b'; q.fillRect(0, 0, w, 110); q.fillStyle = '#fff'; q.font = 'bold 70px sans-serif'; q.textAlign = 'center'; q.fillText('VOTE', w / 2, 82);
        q.fillStyle = '#1f3557'; q.font = 'bold 150px sans-serif'; q.fillText('NAPS', w / 2, 290);
        q.font = 'bold 30px sans-serif'; q.fillText('A NAP IN EVERY OFFICE', w / 2, 360); q.font = '22px sans-serif'; q.fillText('PAID FOR BY THE COMMITTEE TO STAY HORIZONTAL', w / 2, h - 30);
      }
    };
  }

  // ---------------------------------------------------------------- snack and drink icons (-50..50 space, like the stash icons)
  function line(c, a, b, x, y) { c.beginPath(); c.moveTo(a, b); c.lineTo(x, y); c.stroke(); }
  const SNACK_DRAW = {
    chips(c, lw) {
      c.beginPath(); c.moveTo(-34, -44); c.lineTo(34, -44); c.lineTo(30, 44); c.lineTo(-30, 44); c.closePath();
      c.fillStyle = '#ffcf3a'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#d6332f'; c.fillRect(-32, -14, 64, 26); c.fillStyle = '#fff'; c.font = 'bold 15px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('CHIPZ', 0, -1);
      c.strokeStyle = OL; c.lineWidth = lw * 0.6; for (let x = -30; x <= 30; x += 6) { line(c, x, -44, x + 3, -50); line(c, x, 44, x + 3, 50); }
    },
    pizza(c, lw) {
      c.beginPath(); c.moveTo(0, 46); c.lineTo(-40, -30); c.quadraticCurveTo(0, -50, 40, -30); c.closePath();
      c.fillStyle = '#ffd36b'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#c98a3d'; c.beginPath(); c.moveTo(-40, -30); c.quadraticCurveTo(0, -50, 40, -30); c.lineTo(36, -22); c.quadraticCurveTo(0, -40, -36, -22); c.fill(); c.stroke();
      c.fillStyle = '#c0392b'; [[-10, -10], [12, -6], [0, 14], [-18, -24]].forEach((p) => { c.beginPath(); c.arc(p[0], p[1], 7, 0, TAU); c.fill(); });
    },
    donut(c, lw) {
      c.fillStyle = '#d9a05b'; c.beginPath(); c.arc(0, 0, 42, 0, TAU); c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#ff7ab8'; c.beginPath(); for (let i = 0; i <= 24; i++) { const a = i / 24 * TAU, r = 36 + (i % 2) * 4; c[i ? 'lineTo' : 'moveTo'](Math.cos(a) * r, Math.sin(a) * r); } c.fill();
      c.fillStyle = '#0b0c12'; c.beginPath(); c.arc(0, 0, 12, 0, TAU); c.fill(); c.stroke();
      const cs = ['#fff', '#4db6ff', '#ffe14d', '#39ff6a']; for (let i = 0; i < 16; i++) { const a = i * 2.4, r = 20 + (i % 3) * 5; c.save(); c.translate(Math.cos(a) * r, Math.sin(a) * r); c.rotate(a); c.fillStyle = cs[i % 4]; c.fillRect(-4, -1.5, 8, 3); c.restore(); }
    },
    gummies(c, lw) {
      const bear = (x, y, col) => {
        c.fillStyle = col; c.strokeStyle = OL; c.lineWidth = lw * 0.7;
        c.beginPath(); c.ellipse(x, y + 8, 12, 15, 0, 0, TAU); c.fill(); c.stroke();
        c.beginPath(); c.arc(x, y - 12, 10, 0, TAU); c.fill(); c.stroke();
        c.beginPath(); c.arc(x - 8, y - 20, 4, 0, TAU); c.arc(x + 8, y - 20, 4, 0, TAU); c.fill();
        c.fillStyle = 'rgba(255,255,255,0.45)'; c.beginPath(); c.arc(x - 4, y - 14, 3, 0, TAU); c.fill();
      };
      bear(-24, 10, '#ff3b3b'); bear(0, -6, '#39d96a'); bear(24, 12, '#ffc531');
    },
    nachos(c, lw) {
      c.fillStyle = '#2b2f38'; rr(c, -44, 10, 88, 30, 8); c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      for (let i = 0; i < 7; i++) { const x = -34 + i * 11, up = (i % 2) * 8; c.fillStyle = '#f4c542'; c.beginPath(); c.moveTo(x - 12, 14); c.lineTo(x + 2, -26 - up); c.lineTo(x + 14, 14); c.closePath(); c.fill(); c.stroke(); }
      c.strokeStyle = '#ffb300'; c.lineWidth = 6; c.beginPath(); c.moveTo(-36, -2); c.bezierCurveTo(-10, -16, 10, 10, 36, -6); c.stroke();
    },
    popcorn(c, lw) {
      c.beginPath(); c.moveTo(-30, -16); c.lineTo(30, -16); c.lineTo(22, 46); c.lineTo(-22, 46); c.closePath(); c.fillStyle = '#fff'; c.fill();
      c.save(); c.clip(); c.fillStyle = '#d6332f'; for (let x = -30; x < 30; x += 14) c.fillRect(x, -20, 7, 70); c.restore();
      c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#fff6d0'; for (let i = 0; i < 9; i++) { c.beginPath(); c.arc(-24 + (i % 5) * 12, -24 - ((i / 5) | 0) * 12 + (i % 2) * 4, 9, 0, TAU); c.fill(); c.lineWidth = lw * 0.5; c.stroke(); }
    },
    water(c, lw) {
      rr(c, -16, -30, 32, 76, 10); c.fillStyle = 'rgba(170,220,255,0.85)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#4db6ff'; c.fillRect(-16, -4, 32, 20); c.fillStyle = '#fff'; c.font = 'bold 11px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('H2O', 0, 6);
      c.fillStyle = '#2b78c2'; rr(c, -9, -42, 18, 12, 3); c.fill(); c.stroke();
    },
    soda(c, lw) {
      rr(c, -22, -40, 44, 82, 8); c.fillStyle = '#d6332f'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#c9c9c9'; c.fillRect(-22, -40, 44, 8); c.fillStyle = '#fff'; c.font = 'bold 16px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('FIZZ', 0, 4);
      c.strokeStyle = '#fff'; c.lineWidth = 3; c.beginPath(); c.moveTo(-18, 22); c.bezierCurveTo(-6, 12, 6, 32, 18, 20); c.stroke();
    },
    energy(c, lw) {
      rr(c, -18, -44, 36, 90, 8); c.fillStyle = '#16181f'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#c9c9c9'; c.fillRect(-18, -44, 36, 7);
      c.fillStyle = '#7dff3a'; c.beginPath(); c.moveTo(4, -30); c.lineTo(-10, 4); c.lineTo(0, 4); c.lineTo(-6, 34); c.lineTo(10, -4); c.lineTo(0, -4); c.closePath(); c.fill();
      c.fillStyle = '#fff'; c.font = 'bold 10px sans-serif'; c.textAlign = 'center'; c.fillText('VOLT', 0, 42);
    },
    beer(c, lw) {
      c.beginPath(); c.moveTo(-14, 46); c.lineTo(-14, -6); c.quadraticCurveTo(-14, -18, -6, -24); c.lineTo(-6, -44); c.lineTo(6, -44); c.lineTo(6, -24); c.quadraticCurveTo(14, -18, 14, -6); c.lineTo(14, 46); c.closePath();
      c.fillStyle = '#8a4b12'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#f2e3b3'; c.fillRect(-14, 6, 28, 24); c.fillStyle = '#8a1538'; c.font = 'bold 9px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('LAGER', 0, 18);
    },
    shot(c, lw) {
      c.beginPath(); c.moveTo(-20, -16); c.lineTo(20, -16); c.lineTo(15, 42); c.lineTo(-15, 42); c.closePath();
      c.fillStyle = 'rgba(230,240,250,0.55)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#f2c94c'; c.beginPath(); c.moveTo(-18, -2); c.lineTo(18, -2); c.lineTo(15, 36); c.lineTo(-15, 36); c.closePath(); c.fill();
      c.fillStyle = '#9be15d'; c.beginPath(); c.arc(14, -18, 12, Math.PI, 0); c.closePath(); c.fill(); c.stroke();
      c.fillStyle = '#fff'; c.font = 'bold 10px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('TEQ', 0, 18);
    },
    whiskey(c, lw) {
      c.beginPath(); c.moveTo(-28, -18); c.lineTo(28, -18); c.lineTo(26, 40); c.lineTo(-26, 40); c.closePath();
      c.fillStyle = 'rgba(230,240,250,0.5)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#c8841a'; c.fillRect(-25, 6, 50, 32);
      c.fillStyle = 'rgba(220,245,255,0.85)'; rr(c, -18, -2, 18, 18, 3); c.fill(); rr(c, 2, 4, 16, 16, 3); c.fill();
      c.fillStyle = OL; c.font = 'bold 9px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('DOUBLE', 0, 32);
    },
    wine(c, lw) {
      c.beginPath(); c.moveTo(-24, -40); c.quadraticCurveTo(-26, 0, 0, 6); c.quadraticCurveTo(26, 0, 24, -40); c.closePath();
      c.fillStyle = 'rgba(230,240,250,0.5)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#7a1f2b'; c.beginPath(); c.moveTo(-23, -20); c.quadraticCurveTo(-22, 2, 0, 5); c.quadraticCurveTo(22, 2, 23, -20); c.closePath(); c.fill();
      c.strokeStyle = OL; line(c, 0, 6, 0, 38); line(c, -16, 42, 16, 42);
    },
    rumcola(c, lw) {
      rr(c, -22, -34, 44, 78, 6); c.fillStyle = 'rgba(230,240,250,0.5)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#4a2210'; c.fillRect(-19, -16, 38, 57);
      c.fillStyle = '#9be15d'; c.beginPath(); c.arc(-18, -34, 13, 0, TAU); c.fill(); c.stroke();
      c.strokeStyle = '#ff2bd6'; c.lineWidth = 5; line(c, 6, -34, 16, -58);
    },
    coffee(c, lw) {
      c.beginPath(); c.moveTo(-24, -30); c.lineTo(24, -30); c.lineTo(17, 44); c.lineTo(-17, 44); c.closePath();
      c.fillStyle = 'rgba(240,240,240,0.9)'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#7a4a24'; c.beginPath(); c.moveTo(-22, -12); c.lineTo(22, -12); c.lineTo(17, 42); c.lineTo(-17, 42); c.fill();
      c.fillStyle = '#d9c2a0'; c.fillRect(-21, -12, 42, 10);
      c.fillStyle = '#fff'; c.beginPath(); c.ellipse(0, -30, 26, 7, 0, 0, TAU); c.fill(); c.stroke();
      c.strokeStyle = '#2bb37c'; c.lineWidth = 5; line(c, 6, -30, 14, -54);
    },
    oj(c, lw) {
      c.beginPath(); c.moveTo(-24, -20); c.lineTo(0, -44); c.lineTo(24, -20); c.lineTo(24, 46); c.lineTo(-24, 46); c.closePath();
      c.fillStyle = '#ff9a1f'; c.fill(); c.strokeStyle = OL; c.lineWidth = lw; c.stroke();
      c.fillStyle = '#ffd24d'; c.beginPath(); c.arc(0, 14, 15, 0, TAU); c.fill(); c.stroke();
      c.strokeStyle = '#ff9a1f'; c.lineWidth = 2; for (let i = 0; i < 6; i++) { const a = i / 6 * TAU; line(c, 0, 14, Math.cos(a) * 14, 14 + Math.sin(a) * 14); }
      c.fillStyle = '#fff'; c.font = 'bold 10px sans-serif'; c.textAlign = 'center'; c.fillText('SUNNY', 0, -6);
    }
  };
  SNACK_DRAW.absinthe = (c) => { try { window.Stash.drawItem(c, 'absinthe', 0, 0, 100); } catch (e) { /* */ } };
  // aquarium: gravel, and the glass (a faint water tint with caustic streaks, redrawn every frame)
  T.sand = function (q, w, h) {
    const R = rnd(31); q.fillStyle = '#d8c79a'; q.fillRect(0, 0, w, h);
    speck(q, w, h, 3000, R, ['#c2ad7a', '#efe0b6', '#a8946a', '#f6f0dc', '#8fb7c9', '#d97a5a'], 2, 6);
  };
  function drawGlass(q, w, h, t, psy) {
    q.clearRect(0, 0, w, h);
    const g = q.createLinearGradient(0, 0, 0, h);
    g.addColorStop(0, 'rgba(120,220,255,1)'); g.addColorStop(1, 'rgba(20,90,170,1)');
    q.fillStyle = g; q.fillRect(0, 0, w, h);
    q.globalCompositeOperation = 'lighter';
    for (let i = 0; i < 14; i++) { // wobbling caustic lines
      const x0 = ((i * 53 + t * 18) % (w + 60)) - 30;
      q.strokeStyle = 'rgba(200,255,255,' + (0.16 + 0.08 * Math.sin(t * 2 + i)) + ')'; q.lineWidth = 2 + (i % 3);
      q.beginPath(); for (let y = 0; y <= h; y += 8) q.lineTo(x0 + Math.sin(y * 0.09 + t * 1.6 + i) * 10, y); q.stroke();
    }
    if (psy > 0.05) { // tripping: the water shimmers with colour
      q.globalAlpha = Math.min(1, psy) * 0.6;
      for (let i = 0; i < 6; i++) { q.fillStyle = 'hsl(' + ((t * 40 + i * 60) % 360 | 0) + ',100%,60%)'; q.fillRect(0, (i / 6) * h, w, h / 6); }
      q.globalAlpha = 1;
    }
    q.globalCompositeOperation = 'source-over';
    q.fillStyle = 'rgba(255,255,255,0.5)'; q.fillRect(0, 0, w, 3); // waterline glint
  }
  function drawSnack(ctx, id, x, y, size) {
    const f = SNACK_DRAW[id]; if (!f) return;
    ctx.save(); ctx.translate(x, y); ctx.scale(size / 100, size / 100); ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    try { f(ctx, 5, 0); } catch (e) { /* */ }
    ctx.restore();
  }
  function iconCanvas(kind, id) {
    return window.GX.canvas(256, 256, (q) => {
      if (kind === 'drug') { try { window.Stash.drawItem(q, id, 128, 128, 200); } catch (e) { q.fillStyle = '#39ff6a'; q.fillRect(80, 80, 96, 96); } }
      else drawSnack(q, id, 128, 128, 210);
    });
  }

  // ---------------------------------------------------------------- build
  function build(GX) {
    const mats = {};
    function mat(name, canvasOrTex, o) {
      if (!mats[name]) {
        let tex = GX.white;
        if (canvasOrTex && canvasOrTex.getContext) tex = GX.texture(canvasOrTex, o);
        else if (canvasOrTex) tex = canvasOrTex;
        mats[name] = { mb: new GX.MB(), tex: tex, emis: !!(o && o.emis), glass: o && o.glass, name: name };
      }
      return mats[name].mb;
    }
    const C = (w, h, f) => GX.canvas(w, h, f);
    const tex = {
      concrete: C(512, 512, T.concrete), block: C(512, 512, T.block), ceil: C(256, 256, T.ceiling), door: C(512, 512, T.door),
      wood: C(256, 256, T.wood), fabric: C(128, 128, T.fabric), rug: C(512, 512, T.rug), felt: C(128, 128, T.felt), peg: C(512, 256, T.pegboard),
      fridge: C(256, 512, T.glassFridge), juke: C(256, 384, T.jukebox)
    };
    const W = (n) => hex(n);
    const colliders = [], interact = [], billboards = [], lights = [];
    const solid = (x0, z0, x1, z1) => colliders.push({ x0: x0, z0: z0, x1: x1, z1: z1 });

    // ---- shell
    mat('floor', tex.concrete, { repeat: true }).quad([-RW, 0, RD], [RW, 0, RD], [RW, 0, -RD], [-RW, 0, -RD], [1, 1, 1, 1], 16 / 3, 12 / 3);
    mat('ceil', tex.ceil, { repeat: true }).quad([-RW, RH, -RD], [RW, RH, -RD], [RW, RH, RD], [-RW, RH, RD], [1, 1, 1, 1], 8, 6);
    const wall = mat('wall', tex.block, { repeat: true }), wc = [1, 1, 1, 1];
    wall.quad([-RW, 0, -RD], [RW, 0, -RD], [RW, RH, -RD], [-RW, RH, -RD], wc, 16 / 2.4, RH / 2.4);
    wall.quad([RW, 0, RD], [-RW, 0, RD], [-RW, RH, RD], [RW, RH, RD], wc, 16 / 2.4, RH / 2.4);
    wall.quad([-RW, 0, RD], [-RW, 0, -RD], [-RW, RH, -RD], [-RW, RH, RD], wc, 12 / 2.4, RH / 2.4);
    wall.quad([RW, 0, -RD], [RW, 0, RD], [RW, RH, RD], [RW, RH, -RD], wc, 12 / 2.4, RH / 2.4);
    mat('door', tex.door).quad([-3.4, 0, -RD + 0.03], [3.4, 0, -RD + 0.03], [3.4, 2.9, -RD + 0.03], [-3.4, 2.9, -RD + 0.03], [1, 1, 1, 1]);
    const plain = mat('plain', null);
    plain.box(-3.6, 0, -RD, -3.4, 3.0, -RD + 0.12, W('#3d4249')).box(3.4, 0, -RD, 3.6, 3.0, -RD + 0.12, W('#3d4249')).box(-3.6, 2.9, -RD, 3.6, 3.05, -RD + 0.12, W('#3d4249'));
    for (let i = 0; i < 4; i++) plain.box(-RW, RH - 0.28, -4.5 + i * 3, RW, RH, -4.2 + i * 3, W('#3a3d45')); // ceiling beams
    // floor paint: parking lines + kerb
    const paint = mat('paint', null);
    [-4.2, 1.2, 5.6].forEach((x) => paint.quad([x - 0.06, 0.004, -2.6], [x + 0.06, 0.004, -2.6], [x + 0.06, 0.004, -RD], [x - 0.06, 0.004, -RD], W('#e0b33a')));
    paint.box(-RW, 0, RD - 0.05, RW, 0.12, RD, W('#2b2d33'));
    // fluorescent fixtures + string lights (emissive)
    const glow = mat('glow', null, { emis: true });
    [[-3, -1], [3, 1], [-5, 3.6], [4, -3.5]].forEach((p) => { plain.box(p[0] - 0.75, RH - 0.34, p[1] - 0.13, p[0] + 0.75, RH - 0.28, p[1] + 0.13, W('#50545c')); glow.box(p[0] - 0.7, RH - 0.37, p[1] - 0.07, p[0] + 0.7, RH - 0.34, p[1] + 0.07, W('#eaf4ff')); });
    const bulbCols = ['#ff5b5b', '#ffd34d', '#39ff6a', '#4db6ff', '#ff2bd6'];
    let bi = 0;
    for (let x = -7.6; x <= 7.6; x += 0.55) { glow.sphere(x, 3.0 + Math.sin(x * 2.1) * 0.06, RD - 0.15, 0.04, 0.05, 0.04, 6, W(bulbCols[bi++ % 5])); glow.sphere(x, 3.0 + Math.cos(x * 1.7) * 0.06, -RD + 0.15, 0.04, 0.05, 0.04, 6, W(bulbCols[bi++ % 5])); }
    for (let z = -5.6; z <= 5.6; z += 0.55) { glow.sphere(-RW + 0.15, 3.0 + Math.sin(z * 2.3) * 0.06, z, 0.04, 0.05, 0.04, 6, W(bulbCols[bi++ % 5])); glow.sphere(RW - 0.15, 3.0 + Math.cos(z * 2) * 0.06, z, 0.04, 0.05, 0.04, 6, W(bulbCols[bi++ % 5])); }

    // ---- lounge: rug, couch, coffee table, TV, lamps, beanbags
    mat('rug', tex.rug).quad([-2.3, 0.008, 3.3], [2.3, 0.008, 3.3], [2.3, 0.008, -1.3], [-2.3, 0.008, -1.3], [1, 1, 1, 1]);
    const fab = mat('fabric', tex.fabric, { repeat: true }), couch = W('#4a2a20'), cush = W('#5b3626');
    fab.box(-2.1, 0.08, 2.3, 2.1, 0.45, 3.3, couch, { tile: 0.5 }).box(-2.1, 0.45, 3.0, 2.1, 1.05, 3.3, couch, { tile: 0.5 });
    fab.box(-2.3, 0.08, 2.3, -2.0, 0.75, 3.3, couch, { tile: 0.5 }).box(2.0, 0.08, 2.3, 2.3, 0.75, 3.3, couch, { tile: 0.5 });
    [-1.3, 0, 1.3].forEach((x) => { fab.box(x - 0.62, 0.45, 2.35, x + 0.62, 0.56, 3.0, cush, { tile: 0.5 }); fab.box(x - 0.6, 0.56, 2.86, x + 0.6, 1.0, 3.04, cush, { tile: 0.5 }); });
    fab.box(-1.75, 0.58, 2.88, -1.3, 0.9, 2.98, W('#c9a227'), { tile: 0.3 }).box(1.35, 0.58, 2.88, 1.8, 0.9, 2.98, W('#2f6f9e'), { tile: 0.3 }); // throw pillows
    solid(-2.3, 2.3, 2.3, 3.4);
    [-1.3, 0, 1.3].forEach((x, i) => interact.push({ kind: 'seat', label: 'Couch', verb: 'Sit down', x: x, y: 0.7, z: 2.6, r: 0.5, seat: { x: x, z: 2.65, yaw: 0 } }));
    const wood = mat('wood', tex.wood, { repeat: true });
    wood.box(-0.85, 0.38, 0.55, 0.85, 0.44, 1.45, W('#ffffff'), { tile: 0.8 });
    [[-0.78, 0.62], [0.72, 0.62], [-0.78, 1.38], [0.72, 1.38]].forEach((p) => wood.box(p[0], 0, p[1] - 0.04, p[0] + 0.06, 0.38, p[1] + 0.02, W('#cccccc')));
    solid(-0.85, 0.55, 0.85, 1.45);
    // TV + stand + speakers
    wood.box(-1.35, 0, -2.65, 1.35, 0.55, -2.1, W('#5a5a5a'), { tile: 0.8 });
    plain.box(-1.08, 0.7, -2.48, 1.08, 1.98, -2.36, W('#0c0d10')).box(-0.12, 0.55, -2.46, 0.12, 0.72, -2.38, W('#0c0d10'));
    plain.box(-1.9, 0, -2.6, -1.5, 1.1, -2.2, W('#1a1b20')).box(1.5, 0, -2.6, 1.9, 1.1, -2.2, W('#1a1b20'));
    [-1.7, 1.7].forEach((x) => { plain.cyl(x, 0.75, -2.19, 0.13, 0.01, 16, W('#2c2e36'), { cap: false }); });
    solid(-1.95, -2.65, 1.95, -2.1);
    const tvCanvas = C(320, 180), tvTex = GX.texture(tvCanvas, { mips: false });
    mat('tv', tvTex, { emis: true }).quad([-1.0, 0.76, -2.355], [1.0, 0.76, -2.355], [1.0, 1.92, -2.355], [-1.0, 1.92, -2.355], [1, 1, 1, 1]);
    interact.push({ kind: 'tv', label: 'TV', verb: 'Change channel', x: 0, y: 1.35, z: -2.3, r: 0.75 });
    // floor lamp + lava lamp
    plain.cyl(-2.75, 0, 3.0, 0.16, 0.04, 16, W('#20232a')).cyl(-2.75, 0.04, 3.0, 0.025, 1.45, 8, W('#20232a'));
    mat('shade', null, { emis: true }).cyl(-2.75, 1.42, 3.0, 0.3, 0.32, 18, W('#ffc98a'), { r1: 0.18, cap: false });
    solid(-2.95, 2.8, -2.55, 3.2);
    wood.cyl(2.75, 0, 3.0, 0.3, 0.55, 18, W('#bbbbbb'));
    plain.cyl(2.75, 0.55, 3.0, 0.09, 0.08, 14, W('#c9c9c9'), { r1: 0.06 });
    const lava = mat('lava', null, { emis: true }); lava.cyl(2.75, 0.63, 3.0, 0.06, 0.3, 14, [1, 1, 1, 1], { r1: 0.075 }); lava.sphere(2.75, 0.78, 3.0, 0.045, 0.06, 0.045, 8, [1, 1, 1, 1]);
    solid(2.45, 2.7, 3.05, 3.3);
    // beanbags
    fab.sphere(-3.3, 0.28, 0.3, 0.55, 0.32, 0.55, 14, W('#7a1f6b')).sphere(3.3, 0.28, 0.3, 0.55, 0.32, 0.55, 14, W('#1f5c7a'));
    solid(-3.75, -0.15, -2.85, 0.75); solid(2.85, -0.15, 3.75, 0.75);
    interact.push({ kind: 'seat', label: 'Beanbag', verb: 'Sink in', x: -3.3, y: 0.4, z: 0.3, r: 0.55, seat: { x: -3.3, z: 0.35, yaw: -0.9, low: true } });
    interact.push({ kind: 'seat', label: 'Beanbag', verb: 'Sink in', x: 3.3, y: 0.4, z: 0.3, r: 0.55, seat: { x: 3.3, z: 0.35, yaw: 0.9, low: true } });

    // ---- THE AQUARIUM BAR (right): the whole bar is a fish tank with a glass top; the stash sits on the glass
    const AQ = { x0: 5.6, x1: 6.4, z0: -2.6, z1: 2.6, y0: 0.16, y1: 1.0 };
    const metal = W('#1c1f26'), brass = W('#b8913a');
    plain.box(5.52, 0, -2.68, 6.48, AQ.y0, 2.68, metal);                                                   // plinth
    glow.box(5.515, 0.05, -2.6, 5.52, 0.09, 2.6, W('#3fd0ff')); glow.box(6.48, 0.05, -2.6, 6.485, 0.09, 2.6, W('#3fd0ff')); // under-glow strips
    [[AQ.x0, AQ.z0], [AQ.x1, AQ.z0], [AQ.x0, AQ.z1], [AQ.x1, AQ.z1], [AQ.x0, 0], [AQ.x1, 0]].forEach((p) => plain.box(p[0] - 0.025, AQ.y0, p[1] - 0.025, p[0] + 0.025, AQ.y1, p[1] + 0.025, metal)); // posts
    [AQ.x0, AQ.x1].forEach((x) => { plain.box(x - 0.03, AQ.y1 - 0.03, AQ.z0, x + 0.03, AQ.y1 + 0.005, AQ.z1, metal); plain.box(x - 0.03, AQ.y0, AQ.z0, x + 0.03, AQ.y0 + 0.04, AQ.z1, metal); });
    [AQ.z0, AQ.z1].forEach((z) => plain.box(AQ.x0, AQ.y1 - 0.03, z - 0.03, AQ.x1, AQ.y1 + 0.005, z + 0.03, metal));
    plain.box(5.54, 1.085, -2.7, 6.46, 1.1, -2.66, brass).box(5.54, 1.085, 2.66, 6.46, 1.1, 2.7, brass).box(5.54, 1.085, -2.7, 5.58, 1.1, 2.7, brass).box(6.42, 1.085, -2.7, 6.46, 1.1, 2.7, brass); // brass rail round the glass top
    // inside: gravel, rocks, coral, a castle, a treasure chest, a sunken bong and a diver's helmet
    mat('sand', C(256, 256, T.sand), { repeat: true }).box(AQ.x0, AQ.y0, AQ.z0, AQ.x1, AQ.y0 + 0.07, AQ.z1, W('#ffffff'), { tile: 0.5, skip: { bottom: 1 } });
    const fy = AQ.y0 + 0.07;
    [[5.8, -2.2, 0.09, '#6b6f78'], [6.15, -1.9, 0.12, '#5a5e66'], [6.2, 0.6, 0.1, '#73777f'], [5.85, 2.2, 0.08, '#61656d'], [6.05, 1.95, 0.11, '#6b6f78']].forEach((r) => plain.sphere(r[0], fy, r[1], r[2] * 1.3, r[2], r[2] * 1.1, 10, W(r[3])));
    [[5.75, -0.6, '#ff6f61'], [6.25, -0.9, '#ff9de2'], [5.9, 1.1, '#ffd34d'], [6.22, 2.35, '#b06bff']].forEach((c) => { for (let k = 0; k < 4; k++) plain.cyl(c[0] + Math.cos(k * 1.7) * 0.04, fy, c[1] + Math.sin(k * 1.7) * 0.04, 0.018, 0.12 + k * 0.04, 6, W(c[2]), { r1: 0.008 }); plain.sphere(c[0], fy + 0.15, c[1], 0.035, 0.035, 0.035, 6, W(c[2])); });
    // castle
    plain.box(5.92, fy, 1.35, 6.18, fy + 0.2, 1.65, W('#a9a49a')); [[5.92, 1.35], [6.18, 1.35], [5.92, 1.65], [6.18, 1.65]].forEach((p) => plain.cyl(p[0], fy, p[1], 0.045, 0.3, 10, W('#b8b2a6'), { capCol: W('#8a2b2b') }));
    plain.box(5.915, fy, 1.46, 5.92, fy + 0.1, 1.54, W('#1a1410'));
    // treasure chest (lid ajar, glowing gold)
    wood.box(5.88, fy, -1.38, 6.08, fy + 0.1, -1.22, W('#7a4a24')); wood.box(5.88, fy + 0.1, -1.38, 6.08, fy + 0.14, -1.22, W('#5a3418'));
    glow.box(5.9, fy + 0.1, -1.36, 6.06, fy + 0.115, -1.24, W('#ffd34d'));
    // the sunken bong (house joke) and a brass diving helmet
    plain.cyl(6.1, fy, -0.15, 0.06, 0.05, 12, W('#2fbf6a')).cyl(6.1, fy + 0.05, -0.15, 0.022, 0.24, 10, W('#59e08f')).cyl(6.1, fy + 0.29, -0.15, 0.035, 0.02, 10, W('#59e08f'), { r1: 0.04 });
    plain.cyl(6.05, fy + 0.08, -0.1, 0.008, 0.09, 6, W('#9aa3ad'));
    plain.sphere(5.95, fy + 0.08, 0.35, 0.1, 0.1, 0.1, 12, brass); glow.sphere(5.86, fy + 0.09, 0.35, 0.012, 0.05, 0.05, 8, W('#9fe3ff'));
    plain.cyl(6.28, fy, 2.0, 0.02, 0.02, 8, W('#33373f')); // air stone
    // the glass: four tinted walls and the bar top, drawn last with blending
    const aquaCanvas = C(128, 128), aquaTex = GX.texture(aquaCanvas, { mips: false });
    const gl4 = mat('aquaGlass', aquaTex, { emis: true, glass: 0.3 }), gc = [1, 1, 1, 1];
    gl4.quad([AQ.x0, AQ.y0, AQ.z0], [AQ.x0, AQ.y0, AQ.z1], [AQ.x0, AQ.y1, AQ.z1], [AQ.x0, AQ.y1, AQ.z0], gc);
    gl4.quad([AQ.x1, AQ.y0, AQ.z1], [AQ.x1, AQ.y0, AQ.z0], [AQ.x1, AQ.y1, AQ.z0], [AQ.x1, AQ.y1, AQ.z1], gc);
    gl4.quad([AQ.x1, AQ.y0, AQ.z0], [AQ.x0, AQ.y0, AQ.z0], [AQ.x0, AQ.y1, AQ.z0], [AQ.x1, AQ.y1, AQ.z0], gc);
    gl4.quad([AQ.x0, AQ.y0, AQ.z1], [AQ.x1, AQ.y0, AQ.z1], [AQ.x1, AQ.y1, AQ.z1], [AQ.x0, AQ.y1, AQ.z1], gc);
    mat('aquaTop', null, { glass: 0.22 }).box(5.55, 1.0, -2.7, 6.45, 1.085, 2.7, W('#bfeaff'));
    solid(5.52, -2.7, 6.48, 2.7);
    interact.push({ kind: 'tank', act: 'feed', label: 'in the aquarium bar', verb: 'Feed the fish', x: AQ.x0 - 0.02, y: 0.55, z: -1.3, r: 0.5 });
    interact.push({ kind: 'tank', act: 'tap', label: 'of the aquarium bar', verb: 'Tap the glass', x: AQ.x0 - 0.02, y: 0.55, z: 1.3, r: 0.5 });
    interact.push({ kind: 'tank', act: 'feed', label: 'in the aquarium bar', verb: 'Feed the fish', x: AQ.x1 + 0.02, y: 0.55, z: 0, r: 0.6 });
    [-1.6, 0, 1.6].forEach((z) => { plain.cyl(5.1, 0, z, 0.03, 0.72, 8, W('#9aa3ad')); fab.cyl(5.1, 0.72, z, 0.2, 0.07, 16, W('#8a1538')); });
    wood.box(7.55, 0, -2.6, 8, 2.4, 2.6, W('#2b1a10'), { tile: 0.8 }); solid(7.55, -2.6, 8, 2.6);
    const glass = mat('bottles', null);
    for (let s = 0; s < 3; s++) { wood.box(7.45, 1.1 + s * 0.45, -2.5, 7.6, 1.13 + s * 0.45, 2.5, W('#ffffff'), { tile: 0.8 }); for (let k = 0; k < 9; k++) { const z = -2.2 + k * 0.55 + (s % 2) * 0.2, col = ['#2f8f4e', '#8a4b12', '#d9eef9', '#7a1f2b', '#c9a227'][(k + s) % 5]; glass.cyl(7.52, 1.13 + s * 0.45, z, 0.05, 0.22, 10, W(col, 1), { r1: 0.045 }); glass.cyl(7.52, 1.35 + s * 0.45, z, 0.018, 0.08, 6, W(col)); } }
    mat('barNeon', C(512, 128, neon('THE BAR', '#4db6ff', 512, 128)), { emis: true }).quad([7.98, 2.55, -1.2], [7.98, 2.55, 1.2], [7.98, 3.15, 1.2], [7.98, 3.15, -1.2], [1, 1, 1, 1]);
    // ---- apothecary shelf (left) with the psychedelics
    wood.box(-8, 0, -1.5, -7.5, 2.3, -1.42, W('#2b1a10')).box(-8, 0, 1.42, -7.5, 2.3, 1.5, W('#2b1a10'));
    [0.55, 1.05, 1.55, 2.05].forEach((y) => wood.box(-8, y, -1.5, -7.45, y + 0.04, 1.5, W('#ffffff'), { tile: 0.8 }));
    for (let k = 0; k < 10; k++) glass.cyl(-7.88, 2.09, -1.3 + k * 0.29, 0.07, 0.18, 10, W(['#2f8f4e', '#d9eef9', '#7a4a24'][k % 3], 1));
    solid(-8, -1.5, -7.45, 1.5);
    mat('caveNeon', C(512, 128, neon('THE CAVE', '#ff2bd6', 512, 128)), { emis: true }).quad([-7.98, 2.5, 1.3], [-7.98, 2.5, -1.3], [-7.98, 3.1, -1.3], [-7.98, 3.1, 1.3], [1, 1, 1, 1]);
    // ---- kitchenette (back left): counter, fridge, microwave, popcorn machine
    wood.box(-7.9, 0, -6, -4.6, 0.92, -5.35, W('#30333b'), { tile: 0.8 }).box(-7.95, 0.92, -6, -4.55, 0.97, -5.3, W('#d9d4c8'), { tile: 0.8 });
    solid(-7.95, -6, -4.55, -5.3);
    plain.box(-4.45, 0, -6, -3.75, 1.55, -5.35, W('#e8e8e8')).box(-4.4, 0.85, -5.36, -4.36, 1.35, -5.33, W('#9aa3ad'));
    solid(-4.45, -6, -3.75, -5.35);
    plain.box(-7.7, 0.97, -5.95, -7.15, 1.3, -5.55, W('#1c1d22')); glow.box(-7.62, 1.02, -5.549, -7.3, 1.25, -5.548, W('#2a3b2a'));
    plain.box(-5.2, 0.97, -5.95, -4.75, 1.62, -5.5, W('#c0392b')); glow.box(-5.15, 1.1, -5.499, -4.8, 1.5, -5.498, W('#ffe6a0'));
    mat('snackNeon', C(512, 128, neon('SNACKS', '#ffd34d', 512, 128)), { emis: true }).quad([-7.2, 2.2, -5.98], [-5.0, 2.2, -5.98], [-5.0, 2.75, -5.98], [-7.2, 2.75, -5.98], [1, 1, 1, 1]);
    // ---- glass-door drinks fridge (back right)
    plain.box(6.2, 0, -6, 7.6, 2.05, -5.4, W('#15171c')); solid(6.2, -6, 7.6, -5.3);
    mat('fridgeGlass', tex.fridge, { emis: true }).quad([6.28, 0.12, -5.395], [7.52, 0.12, -5.395], [7.52, 1.95, -5.395], [6.28, 1.95, -5.395], [1, 1, 1, 1]);
    // ---- pool table (front left)
    mat('felt', tex.felt, { repeat: true }).box(-5.55, 0.74, 2.6, -3.25, 0.82, 3.9, W('#ffffff'), { tile: 0.6, skip: { bottom: 1 } });
    wood.box(-5.7, 0.7, 2.45, -3.1, 0.9, 2.6, W('#5a3418')).box(-5.7, 0.7, 3.9, -3.1, 0.9, 4.05, W('#5a3418')).box(-5.7, 0.7, 2.6, -5.55, 0.9, 3.9, W('#5a3418')).box(-3.25, 0.7, 2.6, -3.1, 0.9, 3.9, W('#5a3418'));
    [[-5.6, 2.5], [-3.25, 2.5], [-5.6, 3.85], [-3.25, 3.85]].forEach((p) => wood.box(p[0], 0, p[1], p[0] + 0.14, 0.7, p[1] + 0.14, W('#3b2414')));
    [['#ffd34d', -4.9, 3.1], ['#c0392b', -4.6, 3.4], ['#2f6f9e', -4.2, 3.0], ['#ffffff', -3.8, 3.25], ['#111111', -4.5, 2.95]].forEach((b) => glow.sphere(b[1], 0.855, b[2], 0.035, 0.035, 0.035, 8, W(b[0])));
    solid(-5.7, 2.45, -3.1, 4.05);
    interact.push({ kind: 'pool', label: 'Pool table', verb: 'Take a shot', x: -4.4, y: 0.85, z: 3.25, r: 0.9 });
    // ---- car under a cover (back right)
    fab.box(1.9, 0, -5.6, 5.1, 0.85, -3.6, W('#3d4a5c'), { tile: 0.6 }).box(2.6, 0.85, -5.35, 4.3, 1.32, -3.85, W('#3d4a5c'), { tile: 0.6 });
    solid(1.9, -5.6, 5.1, -3.6);
    interact.push({ kind: 'car', label: 'Car (covered)', verb: 'Peek under the cover', x: 3.5, y: 1.0, z: -4.6, r: 1.4 });
    plain.cyl(1.35, 0, -5.4, 0.3, 0.9, 16, W('#2f6f4e')); solid(1.05, -5.7, 1.65, -5.1);
    for (let k = 0; k < 4; k++) plain.cyl(5.55, k * 0.22, -4.6, 0.36, 0.2, 18, W('#15161a'), { capCol: W('#0a0a0c') }); solid(5.15, -5.0, 5.95, -4.2);
    interact.push({ kind: 'door', label: 'Garage door', verb: 'Open it', x: 0, y: 1.4, z: -5.9, r: 1.6 });
    // ---- workbench + pegboard (left back)
    wood.box(-7.95, 0.85, -4.9, -7.25, 0.92, -2.4, W('#ffffff'), { tile: 0.8 }); plain.box(-7.9, 0, -4.85, -7.3, 0.85, -2.45, W('#4a4d55'));
    mat('peg', tex.peg).quad([-7.97, 1.05, -2.45], [-7.97, 1.05, -4.85], [-7.97, 2.25, -4.85], [-7.97, 2.25, -2.45], [1, 1, 1, 1]);
    solid(-8, -4.9, -7.25, -2.4);
    // ---- arcade cabinets + jukebox (front wall)
    const arcCanvas = C(256, 192), arcTex = GX.texture(arcCanvas, { mips: false });
    [3.0, 4.0].forEach((x, i) => {
      plain.box(x - 0.4, 0, 5.4, x + 0.4, 1.85, 6, W(i ? '#2a1450' : '#5a1020'));
      plain.box(x - 0.42, 0.9, 5.3, x + 0.42, 0.98, 5.55, W('#1a1b20'));
      mat('arcade', arcTex, { emis: true }).quad([x + 0.32, 1.05, 5.39], [x - 0.32, 1.05, 5.39], [x - 0.32, 1.55, 5.39], [x + 0.32, 1.55, 5.39], [1, 1, 1, 1]);
      glow.box(x - 0.38, 1.65, 5.385, x + 0.38, 1.8, 5.39, W(i ? '#ff2bd6' : '#39ff6a'));
      interact.push({ kind: 'arcade', label: 'HIGH OFFICE arcade', verb: 'Play (back to the fight)', x: x, y: 1.3, z: 5.4, r: 0.5 });
    });
    solid(2.55, 5.3, 4.45, 6);
    plain.box(-6.95, 0, 5.45, -6.05, 1.7, 6, W('#5a2a10'));
    mat('juke', tex.juke, { emis: true }).quad([-6.1, 0.25, 5.44], [-6.9, 0.25, 5.44], [-6.9, 1.6, 5.44], [-6.1, 1.6, 5.44], [1, 1, 1, 1]);
    solid(-7, 5.4, -6, 6);
    interact.push({ kind: 'juke', label: 'Jukebox', verb: 'Change station', x: -6.5, y: 1.0, z: 5.45, r: 0.6 });
    // ---- posters
    mat('p1', C(512, 512, poster('logo'))).quad([1.6, 1.3, 5.97], [0.2, 1.3, 5.97], [0.2, 2.7, 5.97], [1.6, 2.7, 5.97], [1, 1, 1, 1]);
    mat('p2', C(512, 640, poster('band'))).quad([7.97, 1.0, 3.0], [7.97, 1.0, 4.6], [7.97, 3.0, 4.6], [7.97, 3.0, 3.0], [1, 1, 1, 1]);
    mat('p3', C(512, 512, poster('naps'))).quad([-7.97, 1.0, 4.4], [-7.97, 1.0, 2.9], [-7.97, 2.5, 2.9], [-7.97, 2.5, 4.4], [1, 1, 1, 1]);
    mat('chill', C(512, 128, neon('CHILL ZONE', '#39ff6a', 512, 128)), { emis: true }).quad([-1.6, 2.3, 5.97 - 0.0], [-3.6, 2.3, 5.97], [-3.6, 2.8, 5.97], [-1.6, 2.8, 5.97], [1, 1, 1, 1]);

    // ---- items: drugs on the coffee table / bar / shelf / kitchen, snacks on the counter, drinks in the fridge
    const S = window.Stash || {}, ITEMS = S.ITEMS || {};
    const place = (kind, id, x, y, z, h) => {
      const t = GX.texture(iconCanvas(kind, id), { mips: true });
      const b = { kind: kind, id: id, x: x, y: y, z: z, h: h || 0.3, tex: t };
      billboards.push(b);
      const nm = kind === 'drug' ? ((ITEMS[id] && ITEMS[id].name) || id) : (window.GarageTrips && window.GarageTrips.CONSUME[id] ? window.GarageTrips.CONSUME[id].name : id);
      interact.push({ kind: kind, id: id, label: nm, x: x, y: y + b.h * 0.5, z: z, r: 0.2, bb: b });
    };
    ['joint', 'bong', 'bubbler', 'pipe'].forEach((id, i) => place('drug', id, -0.6 + i * 0.4, 0.44, 0.8, id === 'bong' ? 0.36 : 0.28));
    ['vape', 'cart', 'fatty', 'dabs', 'cigar'].forEach((id, i) => place('drug', id, -0.68 + i * 0.34, 0.44, 1.2, id === 'fatty' || id === 'dabs' ? 0.34 : 0.27));
    // on the aquarium's glass top: the pills, powders and syrups...
    ['coke', 'ketamine', 'molly', 'xanax', 'adderall', 'bathsalts', 'poppers', 'whippets', '2cb', 'dxm', 'kratom', 'spice'].forEach((id, i) => place('drug', id, 6.2, 1.1, -2.42 + i * 0.44, 0.27));
    // ...and the drinks: alcohol is the only thing in here that can black you out
    ['shot', 'whiskey', 'wine', 'rumcola', 'absinthe', 'shot'].forEach((id, i) => place('drink', id, 5.78, 1.1, -2.2 + i * 0.88, 0.26));
    ['acid', 'shrooms', 'peyote'].forEach((id, i) => place('drug', id, -7.7, 1.09, -0.9 + i * 0.9, 0.38));
    ['dmt', 'salvia', 'ayahuasca'].forEach((id, i) => place('drug', id, -7.7, 1.59, -0.9 + i * 0.9, 0.38));
    ['toad', 'kava', 'nutmeg'].forEach((id, i) => place('drug', id, -7.7, 0.59, -0.9 + i * 0.9, 0.36));
    place('drug', 'brownie', -6.9, 0.97, -5.6, 0.26); place('drug', 'lean', -6.45, 0.97, -5.6, 0.3);
    ['chips', 'pizza', 'donut', 'gummies', 'nachos'].forEach((id, i) => place('snack', id, -6.0 + (i % 3) * 0.42 - (i > 2 ? 0.2 : 0), 0.97, i > 2 ? -5.45 : -5.75, 0.26));
    place('snack', 'popcorn', -4.97, 1.62, -5.6, 0.26);
    ['water', 'soda', 'energy', 'beer', 'coffee', 'oj'].forEach((id, i) => place('drink', id, 6.6 + (i % 2) * 0.6, 0.2 + ((i / 2) | 0) * 0.6, -5.3, 0.3));

    // ---- lights (x, y, z, radius) + (r, g, b, intensity); the main loop animates some of them
    const L = (x, y, z, r, col, k, tag) => lights.push({ x: x, y: y, z: z, r: r, c: hex(col), k: k, base: k, tag: tag });
    L(-3, 3.0, -1, 12, '#dfe9ff', 1.25, 'tube'); L(3, 3.0, 1, 12, '#dfe9ff', 1.2, 'tube');
    L(-5, 3.0, 3.6, 10, '#dfe9ff', 0.95, 'tube'); L(4, 3.0, -3.5, 10, '#dfe9ff', 0.95, 'tube');
    L(-2.75, 1.5, 3.0, 5.5, '#ffb46b', 1.2, 'lamp'); L(0, 1.35, -1.9, 4.5, '#6aa8ff', 0.8, 'tv');
    L(-7.5, 2.8, 0, 4.5, '#ff2bd6', 0.9, 'neon'); L(7.3, 2.8, 0, 4.5, '#4db6ff', 0.8, 'neon');
    L(6.9, 1.0, -4.9, 2.8, '#bfe6ff', 0.9, 'fridge'); L(2.75, 0.9, 3.0, 2.6, '#ff6a3d', 0.8, 'lava');
    L(3.5, 1.4, 4.6, 4, '#b04dff', 1.0, 'arcade'); L(-6.1, 2.4, -5.2, 4.5, '#ffd9a0', 0.8, 'kitchen');
    L(6.0, 0.75, -1.3, 2.6, '#3fb8ff', 1.3, 'aqua'); L(6.0, 0.75, 1.3, 2.6, '#3fd8ff', 1.3, 'aqua'); // the tank glows from inside
    L(4.9, 0.5, 0, 2.2, '#2a9fff', 0.6, 'aqua');

    const draws = Object.keys(mats).map((k) => { const m = mats[k]; const g = GX.upload(m.mb); return g ? { vao: g.vao, count: g.count, tex: m.tex, emis: m.emis, glass: m.glass || 0, name: k } : null; }).filter(Boolean);
    const quad = new GX.MB(); quad.quad([-0.5, 0, 0], [0.5, 0, 0], [0.5, 1, 0], [-0.5, 1, 0], [1, 1, 1, 1]);
    return { draws: draws, lights: lights, colliders: colliders, interact: interact, billboards: billboards, bbQuad: GX.upload(quad),
      tv: { canvas: tvCanvas, tex: tvTex }, arc: { canvas: arcCanvas, tex: arcTex }, aqua: { canvas: aquaCanvas, tex: aquaTex, box: AQ }, bounds: { x0: -RW + 0.3, x1: RW - 0.3, z0: -RD + 0.3, z1: RD - 0.35 } };
  }

  // ---------------------------------------------------------------- animated screens
  const TV_CH = ['THE DEEP', 'NEWS 24/7', 'HIGH OFFICE', 'STATIC'];
  function drawTV(q, ch, t, psy) {
    if (psy > 0.75 && ch !== 3) { // tripping hard: the TV starts talking to you specifically
      const w = 320, h = 180, hue = (t * 30) % 360;
      q.fillStyle = 'hsl(' + hue + ',70%,18%)'; q.fillRect(0, 0, w, h);
      for (let i = 0; i < 8; i++) { q.strokeStyle = 'hsla(' + ((hue + i * 45) % 360) + ',100%,60%,0.5)'; q.lineWidth = 3; q.beginPath(); q.arc(w / 2, h / 2, 10 + ((t * 30 + i * 22) % 180), 0, TAU); q.stroke(); }
      const lines = ['HEY. YES, YOU.', 'THE CARPET IS BREATHING. THAT IS FINE.', 'YOU HAVE BEEN ON THIS CHANNEL FOR 3 HOURS', 'THE FISH KNOW.', 'DRINK SOME WATER', 'EVERYTHING IS CONNECTED (ESPECIALLY THE SNACKS)'];
      q.fillStyle = '#fff'; q.font = 'bold 20px sans-serif'; q.textAlign = 'center'; q.textBaseline = 'middle';
      q.fillText(lines[((t / 3.5) | 0) % lines.length], w / 2, h / 2); q.textAlign = 'left'; q.textBaseline = 'alphabetic';
      return;
    }
    const w = 320, h = 180;
    if (ch === 0) { // ocean doc
      const g = q.createLinearGradient(0, 0, 0, h); g.addColorStop(0, '#0d5a8a'); g.addColorStop(1, '#021a30'); q.fillStyle = g; q.fillRect(0, 0, w, h);
      for (let i = 0; i < 6; i++) { q.fillStyle = 'rgba(180,230,255,0.08)'; q.beginPath(); q.moveTo(i * 60 + Math.sin(t + i) * 20, 0); q.lineTo(i * 60 + 40 + Math.sin(t + i) * 20, 0); q.lineTo(i * 60 - 20, h); q.lineTo(i * 60 - 50, h); q.fill(); }
      for (let i = 0; i < 7; i++) { const x = ((t * (20 + i * 6) + i * 70) % (w + 80)) - 40, y = 40 + i * 18 + Math.sin(t * 2 + i) * 6; q.fillStyle = ['#ffb347', '#ff7ab8', '#ffe14d', '#9fe3ff'][i % 4]; q.beginPath(); q.ellipse(x, y, 12, 6, 0, 0, Math.PI * 2); q.fill(); q.beginPath(); q.moveTo(x - 10, y); q.lineTo(x - 20, y - 6); q.lineTo(x - 20, y + 6); q.fill(); }
      q.fillStyle = 'rgba(255,255,255,0.7)'; q.font = 'bold 11px sans-serif'; q.fillText('THE DEEP • EP. 4: "JELLY"', 10, h - 10);
    } else if (ch === 1) {
      q.fillStyle = '#16213a'; q.fillRect(0, 0, w, h); q.fillStyle = '#c0392b'; q.fillRect(0, h - 40, w, 22);
      q.fillStyle = '#fff'; q.font = 'bold 12px sans-serif'; q.fillText('BREAKING', 8, h - 25);
      const news = 'LOCAL MAN STILL ON COUCH  •  SNACK SUPPLIES "HOLDING"  •  EXPERTS: GARAGE IS "PRETTY CHILL"  •  WEATHER: INDOORS  •  ';
      q.fillStyle = '#ffe14d'; q.fillRect(0, h - 18, w, 18); q.fillStyle = '#111'; q.font = 'bold 11px sans-serif'; q.fillText(news + news, -((t * 50) % 640), h - 5);
      q.fillStyle = '#2b3d66'; q.fillRect(30, 20, 120, 90); q.fillStyle = '#ffd36b'; q.beginPath(); q.arc(90, 55, 20, 0, Math.PI * 2); q.fill(); q.fillStyle = '#1a2340'; q.fillRect(62, 78, 56, 32);
      q.fillStyle = '#fff'; q.font = 'bold 16px sans-serif'; q.fillText('NEWS 24/7', 170, 50); q.font = '11px sans-serif'; q.fillText('Nothing happened.', 170, 70); q.fillText('More at 11.', 170, 86);
    } else if (ch === 2) {
      q.fillStyle = '#07080c'; q.fillRect(0, 0, w, h); q.textAlign = 'center'; q.font = 'bold 44px sans-serif';
      q.shadowBlur = 16; q.shadowColor = '#39ff6a'; q.fillStyle = '#b8ffcc'; q.fillText('HIGH', w / 2, 76); q.shadowColor = '#ff2bd6'; q.fillStyle = '#ffc2f2'; q.fillText('OFFICE', w / 2, 122); q.shadowBlur = 0;
      if (Math.sin(t * 4) > 0) { q.fillStyle = '#ffd34d'; q.font = 'bold 12px sans-serif'; q.fillText('PRESS START', w / 2, 160); }
      q.textAlign = 'left';
    } else {
      const id = q.getImageData(0, 0, w, h); for (let i = 0; i < id.data.length; i += 4) { const v = Math.random() * 255; id.data[i] = id.data[i + 1] = id.data[i + 2] = v; id.data[i + 3] = 255; } q.putImageData(id, 0, 0);
    }
  }
  function drawArcade(q, t) {
    q.fillStyle = '#05060a'; q.fillRect(0, 0, 256, 192);
    for (let i = 0; i < 30; i++) { q.fillStyle = 'rgba(255,255,255,' + (0.2 + 0.5 * ((i * 7) % 3) / 3) + ')'; q.fillRect((i * 53 + t * 30 * (1 + i % 3)) % 256, (i * 37) % 192, 2, 2); }
    q.textAlign = 'center'; q.font = 'bold 30px sans-serif'; q.fillStyle = '#39ff6a'; q.fillText('HIGH', 128, 70); q.fillStyle = '#ff2bd6'; q.fillText('OFFICE', 128, 104);
    if (Math.sin(t * 5) > 0) { q.fillStyle = '#ffd34d'; q.font = 'bold 14px sans-serif'; q.fillText('INSERT COIN', 128, 150); }
    q.textAlign = 'left';
  }

  window.GarageWorld = { build: build, drawTV: drawTV, drawGlass: drawGlass, drawArcade: drawArcade, TV_CH: TV_CH, drawSnack: drawSnack, SNACK_DRAW: SNACK_DRAW };
})();
