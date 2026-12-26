// HIGH OFFICE — THE GARAGE: js/garage/audio.js
// Everything is synthesized (no audio files): room ambience, a jukebox with three generative stations,
// sound effects, a heartbeat, and an FX chain the trips drive (muffle = ketamine/benzos, wah = nitrous,
// reverb = psychedelics/MDMA, tempo = time dilation). Exposes window.GarageAudio.
(function () {
  'use strict';
  let ac = null, master, fxIn, lp, trem, lfo, lfoGain, conv, wet, dry, musicBus, sfxBus, ambBus, noiseBuf;
  let station = 0, nextT = 0, step = 0, tempoMul = 1, detune = 0, musicBoost = 0, hb = { on: 0, bpm: 72, next: 0 }, muted = false;
  const STATIONS = ['LO-FI 4AM', 'WAREHOUSE HOUSE', 'DEEP AMBIENT', 'OFF'];
  const mtof = (m) => 440 * Math.pow(2, (m - 69) / 12);

  function start() {
    if (ac) { if (ac.state === 'suspended') ac.resume(); return; }
    const AC = window.AudioContext || window.webkitAudioContext; if (!AC) return;
    ac = new AC();
    master = ac.createGain(); master.gain.value = muted ? 0 : 0.8;
    const comp = ac.createDynamicsCompressor(); comp.threshold.value = -16; comp.ratio.value = 4;
    master.connect(comp); comp.connect(ac.destination);
    fxIn = ac.createGain();
    lp = ac.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 20000; lp.Q.value = 0.7;
    trem = ac.createGain(); trem.gain.value = 1;
    lfo = ac.createOscillator(); lfo.frequency.value = 3.2; lfoGain = ac.createGain(); lfoGain.gain.value = 0; lfo.connect(lfoGain); lfoGain.connect(trem.gain); lfo.start();
    dry = ac.createGain(); dry.gain.value = 1; wet = ac.createGain(); wet.gain.value = 0.12;
    conv = ac.createConvolver(); conv.buffer = impulse(2.8, 2.5);
    fxIn.connect(lp); lp.connect(trem); trem.connect(dry); trem.connect(conv); conv.connect(wet); dry.connect(master); wet.connect(master);
    musicBus = ac.createGain(); musicBus.gain.value = 0.32; musicBus.connect(fxIn);
    sfxBus = ac.createGain(); sfxBus.gain.value = 0.7; sfxBus.connect(fxIn);
    ambBus = ac.createGain(); ambBus.gain.value = 1; ambBus.connect(fxIn);
    noiseBuf = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate);
    const d = noiseBuf.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    ambience();
    nextT = ac.currentTime + 0.1;
    setInterval(schedule, 25);
  }
  function impulse(sec, decay) {
    const n = ac.sampleRate * sec, b = ac.createBuffer(2, n, ac.sampleRate);
    for (let c = 0; c < 2; c++) { const d = b.getChannelData(c); for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / n, decay); }
    return b;
  }
  function noise(t, dur, type, f0, f1, gain, bus, q) {
    const s = ac.createBufferSource(); s.buffer = noiseBuf; s.loop = true;
    const f = ac.createBiquadFilter(); f.type = type || 'bandpass'; f.Q.value = q || 1; f.frequency.setValueAtTime(f0, t); if (f1) f.frequency.exponentialRampToValueAtTime(f1, t + dur);
    const g = ac.createGain(); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(gain, t + Math.min(0.02, dur / 4)); g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    s.connect(f); f.connect(g); g.connect(bus || sfxBus); s.start(t, Math.random()); s.stop(t + dur + 0.05);
    return g;
  }
  function swell(t, dur, f0, f1, gain, bus) { // breath-like: slow in, slow out
    const s = ac.createBufferSource(); s.buffer = noiseBuf; s.loop = true;
    const f = ac.createBiquadFilter(); f.type = 'bandpass'; f.Q.value = 0.8; f.frequency.setValueAtTime(f0, t); f.frequency.linearRampToValueAtTime(f1, t + dur);
    const g = ac.createGain(); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(gain, t + dur * 0.4); g.gain.linearRampToValueAtTime(0, t + dur);
    s.connect(f); f.connect(g); g.connect(bus || sfxBus); s.start(t, Math.random()); s.stop(t + dur + 0.05);
  }
  function tone(t, f, dur, type, gain, bus, f1, att) {
    const o = ac.createOscillator(); o.type = type || 'sine'; o.frequency.setValueAtTime(f, t); if (f1) o.frequency.exponentialRampToValueAtTime(f1, t + dur); o.detune.value = detune;
    const g = ac.createGain(); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(gain, t + (att || 0.005)); g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g); g.connect(bus || sfxBus); o.start(t); o.stop(t + dur + 0.05);
    return o;
  }
  function ambience() {
    const s = ac.createBufferSource(); s.buffer = noiseBuf; s.loop = true;
    const f = ac.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 260; const g = ac.createGain(); g.gain.value = 0.05;
    s.connect(f); f.connect(g); g.connect(ambBus); s.start();
    const hum = ac.createOscillator(); hum.frequency.value = 58; const hg = ac.createGain(); hg.gain.value = 0.012; hum.connect(hg); hg.connect(ambBus); hum.start();
    const buzz = ac.createOscillator(); buzz.type = 'sawtooth'; buzz.frequency.value = 120; const bf = ac.createBiquadFilter(); bf.type = 'bandpass'; bf.frequency.value = 2400; bf.Q.value = 6;
    const bg = ac.createGain(); bg.gain.value = 0.006; buzz.connect(bf); bf.connect(bg); bg.connect(ambBus); buzz.start();
  }

  // ---------------------------------------------------------------- music (original, generative)
  const LOFI = [[50, 53, 57, 60, 64], [43, 47, 53, 57, 64], [48, 52, 55, 59, 62], [45, 48, 52, 55, 59]];
  const HOUSE = [[57, 60, 64], [53, 57, 60], [48, 52, 55], [55, 59, 62]];
  function ep(t, m, dur, v) { tone(t, mtof(m), dur, 'sine', 0.07 * v, musicBus, 0, 0.01); tone(t, mtof(m) * 2, dur * 0.5, 'sine', 0.018 * v, musicBus); }
  function kick(t, g) { tone(t, 120, 0.35, 'sine', g, musicBus, 40); }
  function snare(t, g) { noise(t, 0.18, 'bandpass', 1800, 1200, g, musicBus, 0.8); tone(t, 190, 0.08, 'triangle', g * 0.4, musicBus); }
  function hat(t, g) { noise(t, 0.05, 'highpass', 8000, 0, g, musicBus); }
  function schedule() {
    if (!ac) return;
    while (nextT < ac.currentTime + 0.15) { playStep(nextT, step); const bpm = (station === 1 ? 122 : station === 2 ? 60 : 78) * tempoMul; nextT += 60 / bpm / 4 * (station === 0 && step % 2 ? 1.12 : station === 0 ? 0.88 : 1); step++; }
    // heartbeat
    if (hb.on > 0.05) {
      if (hb.next < ac.currentTime) hb.next = ac.currentTime + 0.05;
      while (hb.next < ac.currentTime + 0.15) { tone(hb.next, 62, 0.16, 'sine', 0.22 * hb.on, sfxBus, 40); tone(hb.next + 0.17, 55, 0.14, 'sine', 0.15 * hb.on, sfxBus, 38); hb.next += 60 / Math.max(40, hb.bpm); }
    }
  }
  function playStep(t, s) {
    if (station === 3) return;
    const bar = Math.floor(s / 16), b = s % 16, v = 1 + musicBoost * 0.6;
    if (station === 0) {
      const ch = LOFI[bar % 4];
      if (b === 0) ch.forEach((m, i) => ep(t + i * 0.012, m, 2.6, v));
      if (b === 10) ch.slice(2).forEach((m) => ep(t, m + 12, 0.8, v * 0.6));
      if (b === 0) tone(t, mtof(ch[0] - 12), 1.2, 'triangle', 0.12 * v, musicBus);
      if (b === 8) tone(t, mtof(ch[0] - 12 + (bar % 2 ? 7 : 5)), 0.6, 'triangle', 0.1 * v, musicBus);
      if (b === 0 || b === 7 || b === 10) kick(t, 0.32);
      if (b === 4 || b === 12) snare(t, 0.12);
      if (b % 2 === 0) hat(t, 0.035);
      if (Math.random() < 0.08) noise(t, 0.02, 'highpass', 5000, 0, 0.02, musicBus); // vinyl crackle
      if (b === 14 && Math.random() < 0.5) ep(t, ch[(Math.random() * ch.length) | 0] + 24, 0.5, v * 0.5);
    } else if (station === 1) {
      const ch = HOUSE[bar % 4];
      if (b % 4 === 0) kick(t, 0.42);
      if (b % 4 === 2) hat(t, 0.08);
      if (b === 4 || b === 12) noise(t, 0.12, 'bandpass', 2400, 1800, 0.08, musicBus);
      if ([2, 5, 10, 13].indexOf(b) >= 0) ch.forEach((m) => tone(t, mtof(m), 0.18, 'sawtooth', 0.025 * v, musicBus));
      if (b % 2 === 1) tone(t, mtof(ch[0] - 24 + (b % 8 === 7 ? 12 : 0)), 0.14, 'square', 0.05 * v, musicBus);
    } else if (station === 2) {
      if (b === 0 && bar % 2 === 0) { const root = [48, 45, 41, 43][(bar / 2) % 4]; [0, 7, 11, 14, 19].forEach((iv, i) => { const o = tone(t + i * 0.2, mtof(root + iv), 7, 'sine', 0.05 * v, musicBus, 0, 2.5); o.detune.value = (i % 2 ? 6 : -6) + detune; }); }
      if (Math.random() < 0.05) tone(t, mtof(72 + [0, 2, 4, 7, 9][(Math.random() * 5) | 0]), 2.5, 'sine', 0.03, musicBus, 0, 0.05);
    }
  }

  // ---------------------------------------------------------------- sound effects
  const SFX = {
    lighter(t) { noise(t, 0.04, 'highpass', 3000, 0, 0.3); noise(t + 0.06, 0.5, 'bandpass', 900, 600, 0.05, sfxBus, 0.5); },
    inhale(t, d) { swell(t, d || 1.4, 500, 1400, 0.25); },
    exhale(t, d) { swell(t, d || 1.8, 1200, 350, 0.22); },
    cough(t) { for (let i = 0; i < 3; i++) { noise(t + i * 0.28, 0.22, 'bandpass', 700, 300, 0.35, sfxBus, 1.5); tone(t + i * 0.28, 160, 0.15, 'sawtooth', 0.03); } },
    smoke(t) { SFX.lighter(t); SFX.inhale(t + 0.3, 1.5); SFX.exhale(t + 2.2); if (Math.random() < 0.35) SFX.cough(t + 3.8); },
    bong(t) { SFX.lighter(t); SFX.inhale(t + 0.3, 1.8); for (let i = 0; i < 26; i++) tone(t + 0.4 + i * 0.06 + Math.random() * 0.03, 220 + Math.random() * 380, 0.05, 'sine', 0.06, sfxBus, 120); SFX.exhale(t + 2.5, 2.2); if (Math.random() < 0.55) SFX.cough(t + 4.4); },
    vape(t) { tone(t, 1600, 0.03, 'square', 0.04); swell(t + 0.1, 1.5, 2500, 2800, 0.12); SFX.exhale(t + 1.8, 1.6); },
    sniff(t) { noise(t, 0.4, 'highpass', 2500, 6000, 0.35); noise(t + 0.5, 0.18, 'highpass', 3000, 5000, 0.15); },
    pill(t) { for (let i = 0; i < 5; i++) noise(t + i * 0.05, 0.02, 'highpass', 5000, 0, 0.15); SFX.gulp(t + 0.6); },
    gulp(t) { tone(t, 190, 0.16, 'sine', 0.3, sfxBus, 85); },
    drink(t) { for (let i = 0; i < 3; i++) SFX.gulp(t + i * 0.42); },
    can(t) { noise(t, 0.06, 'highpass', 2000, 0, 0.5); noise(t + 0.05, 0.9, 'highpass', 6000, 3000, 0.08); SFX.drink(t + 1.0); },
    eat(t) { for (let i = 0; i < 4; i++) noise(t + i * 0.3, 0.12, 'bandpass', 900, 500, 0.2, sfxBus, 2); },
    crunch(t) { for (let i = 0; i < 6; i++) noise(t + i * 0.22 + Math.random() * 0.05, 0.08, 'bandpass', 2600, 1500, 0.3, sfxBus, 1.2); },
    balloon(t) { noise(t, 1.0, 'bandpass', 3000, 2000, 0.12, sfxBus, 2); tone(t + 0.2, 300, 0.6, 'triangle', 0.03, sfxBus, 500); SFX.inhale(t + 1.2, 1.0); },
    giggle(t) { for (let i = 0; i < 6; i++) tone(t + i * 0.11 + Math.random() * 0.02, 520 + (i % 2) * 140 + i * 25, 0.08, 'triangle', 0.05, sfxBus, 430 + i * 25); },
    tap(t) { tone(t, 2400, 0.03, 'sine', 0.2); tone(t + 0.18, 2300, 0.03, 'sine', 0.16); noise(t, 0.05, 'bandpass', 1800, 0, 0.05); },
    flakes(t) { for (let i = 0; i < 8; i++) noise(t + i * 0.05, 0.03, 'highpass', 4000, 0, 0.06); },
    click(t) { tone(t, 900, 0.04, 'square', 0.06); },
    tv(t) { tone(t, 1200, 0.03, 'square', 0.05); noise(t + 0.03, 0.25, 'highpass', 3000, 0, 0.08); },
    station(t) { noise(t, 0.5, 'bandpass', 600, 3000, 0.1, sfxBus, 3); },
    pool(t) { tone(t, 1900, 0.05, 'sine', 0.25); tone(t + 0.5, 1700, 0.05, 'sine', 0.15); tone(t + 1.1, 400, 0.12, 'sine', 0.2, sfxBus, 200); },
    door(t) { noise(t, 1.2, 'lowpass', 400, 200, 0.2); },
    blackout(t) { tone(t, 80, 2.5, 'sine', 0.35, sfxBus, 30); noise(t, 2.5, 'lowpass', 600, 80, 0.15); },
    wake(t) { tone(t, 330, 1.2, 'sine', 0.06, sfxBus, 0, 0.4); tone(t + 0.2, 494, 1.2, 'sine', 0.05, sfxBus, 0, 0.4); }
  };

  window.GarageAudio = {
    start: start, STATIONS: STATIONS,
    play(name) { if (!ac || !SFX[name]) return; try { SFX[name](ac.currentTime + 0.01); } catch (e) { /* */ } },
    station() { return STATIONS[station]; },
    nextStation() { station = (station + 1) % STATIONS.length; step = 0; if (ac) SFX.station(ac.currentTime); return STATIONS[station]; },
    setMute(m) { muted = m; if (master) master.gain.value = m ? 0 : 0.8; },
    muted() { return muted; },
    // driven every frame by the trip channels
    fx(ch) {
      if (!ac) return;
      const g = (k) => ch[k] || 0, now = ac.currentTime;
      const muffle = Math.min(0.95, g('muffle'));
      lp.frequency.setTargetAtTime(20000 * Math.pow(1 - muffle, 2.2) + 250, now, 0.3);
      const w = Math.min(0.85, g('wah') * 0.8);
      lfoGain.gain.setTargetAtTime(w * 0.5, now, 0.1); trem.gain.setTargetAtTime(1 - w * 0.5, now, 0.1);
      wet.gain.setTargetAtTime(0.12 + Math.min(0.75, g('reverb') * 0.6), now, 0.5);
      tempoMul = Math.max(0.55, 1 - g('slow') * 0.45);
      detune = -Math.min(400, g('slow') * 260);
      musicBoost = Math.min(1, g('music'));
      musicBus.gain.setTargetAtTime(0.32 * (1 + musicBoost * 0.5), now, 0.5);
      hb.on = Math.min(1, g('pulse') + Math.max(0, (ch._hr || 72) - 110) / 60);
      hb.bpm = ch._hr || 72;
    }
  };
})();
