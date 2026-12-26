// HIGH OFFICE — js/combat.js (Agent COMBAT)
// Fighters, normals, chains, juggles, blocking, the 9 generic special types, the "Contact High" super,
// projectiles, the AI controller and all combat FX. Exposes only window.Combat.
(function () {
  'use strict';

  // ================================================================ constants & helpers
  let G = null; // refreshed on every API entry (core.js loads after us)
  const TAU = Math.PI * 2;
  const GRAV = 2600, GRAV_LAUNCH = 2250, JUMP_V = -1050, JUMP_VX = 330, WALK = 300;
  const BUF = 0.18;           // input buffer window (seconds)
  const JUGGLE_MAX = 11;      // max airborne hits per combo (air chains need room; damage scaling keeps it fair)
  const EDGE = 60, MAX_APART = 1000, PUSH_W = 36;
  const BUF_ACTIONS = ['punch', 'kick', 'special', 'super', 'stash', 'up', 'block', 'throw', 'taunt', 'dashF', 'dashB'];
  const EX_COST = 34, BREAK_COST = 50;
  const TAUNTS = ['PUFF PUFF PASS!', 'STAY LIFTED!', 'COME GET SOME!', 'TOO EASY!', 'PASS THE LIGHTER!'];
  const POW = ['POW!', 'BAM!', 'WHAM!', 'THWACK!', 'BONK!', 'KAPOW!', 'SMACK!'];

  const rnd = Math.random;
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const fin = (v, d) => (typeof v === 'number' && isFinite(v) ? v : d);
  const gg = () => G || window.G || null;
  const FLOOR = () => { const g = gg(); return (g && g.FLOOR_Y) || 600; };
  const AW = () => { const g = gg(); return (g && g.ARENA_W) || 2000; };
  const FD = () => { const g = gg(); return (g && g.FONT_DISPLAY) || 'Impact, sans-serif'; };

  function sfx(n) {
    try {
      const g = gg();
      if (g && typeof g.sfx === 'function') g.sfx(n);
      else if (window.SFX && typeof window.SFX.play === 'function') window.SFX.play(n);
    } catch (e) { /* audio is optional */ }
  }
  function shake(px) { try { const g = gg(); if (g && typeof g.shake === 'function') g.shake(px); } catch (e) {} }
  function hitstop(s) { try { const g = gg(); if (g && typeof g.addHitstop === 'function') g.addHitstop(s); } catch (e) {} }
  const NOMODS = { dmg: 1, taken: 1, speed: 1, size: 1, foe: 1, atk: 1, meter: 1, dodge: 0, kb: 1, steal: 0, parry: 1, self: 1, noBlock: false };
  function mods(f) {
    const St = window.Stash;
    if (St && typeof St.mods === 'function') {
      try {
        const m = St.mods(f);
        if (m) return { dmg: clamp(fin(m.dmg, 1), 0.2, 3), taken: clamp(fin(m.taken, 1), 0.1, 3), speed: clamp(fin(m.speed, 1), 0.3, 2),
          size: clamp(fin(m.size, 1), 0.6, 1.6), foe: clamp(fin(m.foeTime, 1), 0.4, 1), atk: clamp(fin(m.atkSpeed, 1), 0.5, 2),
          meter: clamp(fin(m.meterGain, 1), 0.5, 3), dodge: clamp(fin(m.dodge, 0), 0, 0.8),
          kb: clamp(fin(m.kb, 1), 0.5, 2.5), steal: clamp(fin(m.steal, 0), 0, 0.5), parry: clamp(fin(m.parry, 1), 0.5, 3),
          self: clamp(fin(m.selfTime, 1), 0.5, 1), noBlock: !!m.noBlock };
      } catch (e) {}
    }
    return NOMODS;
  }
  function hasBuff(f, id) {
    if (!f || !Array.isArray(f.buffs)) return false;
    for (let i = 0; i < f.buffs.length; i++) if (f.buffs[i] && f.buffs[i].id === id) return true;
    return false;
  }
  function overlap(a, b) { return !!a && !!b && a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y; }
  // d = [forwardOffset, yTop (relative to feet, negative = up), width, height]; scaled by fighter size (Fattiest Fatty)
  function rectFrom(f, d) {
    const k = f.sz || 1;
    const x = f.facing >= 0 ? f.x + d[0] * k : f.x - (d[0] + d[2]) * k;
    return { x: x, y: f.y + d[1] * k, w: d[2] * k, h: d[3] * k };
  }
  function addMeter(f, n) { if (n > 0) n *= mods(f).meter; f.meter = clamp(fin(f.meter, 0) + n, 0, 100); }
  function comboScale(n) { return n < 2 ? 1 : Math.max(0.4, 1 - 0.1 * (n - 1)); }
  function nearWall(v, dir) { return dir > 0 ? v.x > AW() - EDGE - 40 : v.x < EDGE + 40; }

  // ================================================================ frame data
  // s = startup, a = active, r = recovery (seconds; 1f = 0.0167). box = hitbox, ext = hurtbox limb extension.
  const ATK = {
    punch: { pose: 'punch', s: 0.067, a: 0.05, r: 0.13, dmg: 40, box: [20, -195, 100, 55], ext: 45, lvl: 'mid',
      hs: 0.26, bs: 0.14, kb: 170, str: 0.3, step: 0,
      cancel: { punch: 1, kick: 1, heavy: 1, sweep: 1, fpunch: 1, bpunch: 1, axe: 1, roundhouse: 1, special: 1, super: 1 } },
    kick: { pose: 'kick', s: 0.117, a: 0.067, r: 0.2, dmg: 55, box: [25, -145, 130, 55], ext: 60, lvl: 'mid',
      hs: 0.32, bs: 0.2, kb: 240, str: 0.5, step: 120, cancel: { heavy: 1, sweep: 1, roundhouse: 1, axe: 1, special: 1, super: 1 } },
    // forward + punch: lunging jab that closes distance
    fpunch: { pose: 'punch', s: 0.1, a: 0.06, r: 0.17, dmg: 50, box: [25, -195, 110, 55], ext: 50, lvl: 'mid',
      hs: 0.3, bs: 0.16, kb: 150, str: 0.45, step: 300, cancel: { punch: 1, kick: 1, heavy: 1, sweep: 1, fpunch2: 1, special: 1, super: 1 } },
    // back + punch: high backhand that swats jumpers
    bpunch: { pose: 'heavy', s: 0.1, a: 0.08, r: 0.24, dmg: 60, box: [0, -300, 100, 170], ext: 30, lvl: 'mid',
      hs: 0.36, bs: 0.18, kb: 190, str: 0.6, step: 0, cancel: { kick: 1, roundhouse: 1, special: 1, super: 1 } },
    // forward + kick: slow overhead axe kick (must be blocked standing), pops them up
    axe: { pose: 'kick', s: 0.24, a: 0.07, r: 0.22, dmg: 68, box: [20, -205, 125, 120], ext: 55, lvl: 'overhead',
      hs: 0.42, bs: 0.2, kb: 160, knock: -360, str: 0.75, step: 90, cancel: { special: 1 } },
    // back + kick (or kick, kick): spinning roundhouse with huge knockback
    roundhouse: { pose: 'kick', s: 0.15, a: 0.08, r: 0.3, dmg: 72, box: [20, -205, 155, 75], ext: 75, lvl: 'mid',
      hs: 0.48, bs: 0.24, kb: 560, str: 0.8, step: 40, cancel: { tornado: 1, special: 1, super: 1 } },
    // air punch: fast jump-in that can chain into the air kick
    airp: { pose: 'punch', s: 0.05, a: 0.18, r: 0.05, dmg: 45, box: [10, -210, 105, 75], ext: 25, lvl: 'overhead',
      hs: 0.3, bs: 0.16, kb: 160, str: 0.45, step: 0, aerial: 1, cancel: { air: 1, airp2: 1, spike: 1 } },
    // ---- AIR CHAIN: J > J > K > (K spin | down+J spike). Any connected air normal can jump-cancel with up.
    airp2: { pose: 'heavy', s: 0.05, a: 0.12, r: 0.07, dmg: 42, box: [5, -235, 110, 95], ext: 25, lvl: 'overhead',
      hs: 0.32, bs: 0.16, kb: 110, str: 0.5, step: 0, aerial: 1, cancel: { air: 1, spike: 1 } },
    airspin: { pose: 'kick', s: 0.07, a: 0.12, r: 0.12, dmg: 66, box: [0, -200, 160, 110], ext: 60, lvl: 'overhead',
      hs: 0.45, bs: 0.22, kb: 560, knock: -260, str: 0.9, step: 0, aerial: 1, cancel: {} },
    // down + punch in the air: SPIKE. Slams an airborne foe into the floor so they ground-bounce (once per combo)
    spike: { pose: 'kick', s: 0.08, a: 0.12, r: 0.14, dmg: 70, box: [-10, -190, 140, 170], ext: 40, lvl: 'overhead',
      hs: 0.45, bs: 0.22, kb: 120, knock: -300, str: 0.95, step: 0, aerial: 1, spike: 1, cancel: {} },
    // ---- RUSH STRING (ground): fwd+J > fwd+J > fwd+K. Each hit steps in; the finisher blasts them into a wall bounce
    fpunch2: { pose: 'heavy', s: 0.08, a: 0.07, r: 0.19, dmg: 48, box: [20, -215, 115, 80], ext: 50, lvl: 'mid',
      hs: 0.34, bs: 0.18, kb: 130, str: 0.55, step: 280, cancel: { rushfin: 1, special: 1, super: 1 } },
    rushfin: { pose: 'kick', s: 0.11, a: 0.08, r: 0.3, dmg: 74, box: [20, -210, 165, 90], ext: 70, lvl: 'mid',
      hs: 0.5, bs: 0.26, kb: 640, knock: -430, str: 0.95, step: 220, cancel: { special: 1, super: 1 } },
    // down + kick in the air: steep dive kick
    dive: { pose: 'air', s: 0.06, a: 0.8, r: 0.04, dmg: 70, box: [-5, -115, 115, 110], ext: 30, lvl: 'overhead',
      hs: 0.4, bs: 0.2, kb: 240, knock: -300, str: 0.7, step: 0, aerial: 1, cancel: {} },
    heavy: { pose: 'heavy', s: 0.133, a: 0.083, r: 0.37, dmg: 90, box: [10, -265, 92, 175], ext: 35, lvl: 'mid',
      hs: 0.5, bs: 0.26, kb: 120, launch: -1000, str: 0.9, step: 60, cancel: { special: 1, super: 1 } },
    sweep: { pose: 'crouchPunch', s: 0.15, a: 0.067, r: 0.33, dmg: 55, box: [10, -52, 150, 52], ext: 70, lvl: 'low',
      hs: 0.5, bs: 0.24, kb: 120, knock: -330, str: 0.7, step: 0, cancel: { special: 1 } },
    air: { pose: 'air', s: 0.067, a: 0.3, r: 0.05, dmg: 60, box: [-10, -130, 110, 100], ext: 30, lvl: 'overhead',
      hs: 0.36, bs: 0.2, kb: 200, str: 0.6, step: 0, aerial: 1, cancel: { airspin: 1, spike: 1 } },
    // forward dash + kick: low baseball slide that knocks down (crouch-block it)
    slide: { pose: 'air', s: 0.07, a: 0.24, r: 0.26, dmg: 62, box: [0, -70, 150, 70], ext: 70, lvl: 'low',
      hs: 0.45, bs: 0.22, kb: 160, knock: -340, str: 0.75, step: 760, cancel: { special: 1 } },
    // hold punch after a jab, release: charged HAYMAKER. Fully charged it breaks guard; wall-bounces on hit
    haymaker: { pose: 'punch', s: 0.09, a: 0.09, r: 0.36, dmg: 92, box: [15, -215, 140, 80], ext: 60, lvl: 'mid',
      hs: 0.5, bs: 0.3, kb: 700, knock: -380, str: 1, step: 320, cancel: { special: 1, super: 1 } }
  };
  const DASH_CANCEL = 15;     // meter cost of a dash cancel
  // ---- extra attacks
  Object.assign(ATK, {
    // J J J then J: GATLING FLURRY, 4 fast hits (multi: seconds between hits)
    flurry: { pose: 'punch', s: 0.06, a: 0.34, r: 0.2, dmg: 17, box: [20, -210, 120, 80], ext: 50, lvl: 'mid',
      hs: 0.26, bs: 0.12, kb: 35, str: 0.35, step: 30, multi: 0.085, hits: 4, cancel: { special: 1, super: 1 } },
    // K K K: TORNADO, a rising spin kick that launches (super jump after it)
    tornado: { pose: 'kick', s: 0.1, a: 0.12, r: 0.3, dmg: 60, box: [-20, -260, 170, 190], ext: 60, lvl: 'mid',
      hs: 0.45, bs: 0.24, kb: 140, launch: -950, str: 0.9, step: 120, cancel: { special: 1, super: 1 } },
    // dash + J: SHOULDER CHECK, a running blowback that wall-bounces
    shoulder: { pose: 'punch', s: 0.06, a: 0.12, r: 0.3, dmg: 58, box: [5, -220, 110, 150], ext: 40, lvl: 'mid',
      hs: 0.45, bs: 0.24, kb: 820, knock: -260, str: 0.85, step: 620, cancel: { special: 1, super: 1 } },
    // sweep, then down + K again: LOW RISE, pops the swept foe back up
    lowrise: { pose: 'kick', s: 0.07, a: 0.12, r: 0.3, dmg: 46, box: [0, -150, 140, 150], ext: 50, lvl: 'low',
      hs: 0.4, bs: 0.22, kb: 90, launch: -900, str: 0.8, step: 60, cancel: { special: 1, super: 1 } },
    // back + K in the air: MOONSAULT, a backflip kick that sends them skyward
    moonsault: { pose: 'kick', s: 0.06, a: 0.14, r: 0.1, dmg: 52, box: [-40, -270, 150, 150], ext: 40, lvl: 'overhead',
      hs: 0.4, bs: 0.2, kb: 80, knock: -720, str: 0.8, step: 0, aerial: 1, cancel: {} },
    // down + K next to a knocked-down foe: FLOOR POUND, hits them on the ground (once per combo)
    stomp: { pose: 'kick', s: 0.09, a: 0.1, r: 0.26, dmg: 38, box: [0, -80, 135, 80], ext: 40, lvl: 'low',
      hs: 0.4, bs: 0.2, kb: 60, knock: -500, str: 0.7, step: 40, otg: 1, cancel: { special: 1, super: 1 } }
  });
  ATK.sweep.cancel = Object.assign({}, ATK.sweep.cancel, { lowrise: 1 });
  ['airp', 'airp2', 'air'].forEach((k) => { ATK[k].cancel = Object.assign({}, ATK[k].cancel, { moonsault: 1 }); });
  const PARRY_WIN = 0.14;     // tap block this close to a hit = PARRY
  const CHARGE_MIN = 0.3, CHARGE_MAX = 0.95;
  Object.keys(ATK).forEach((k) => { ATK[k].total = ATK[k].s + ATK[k].a + ATK[k].r; });

  const FREE = { idle: 1, walk: 1, crouch: 1, block: 1, crouchBlock: 1 };
  const ATK_ST = {};
  Object.keys(ATK).forEach((k) => { ATK_ST[k] = 1; });
  const VICTIM = { hit: 1, launched: 1, down: 1, ko: 1, dizzy: 1, stunned: 1, greenout: 1 };
  const NOHIT = { down: 1, wakeup: 1, ko: 1, greenout: 1, victory: 1, sit: 1 };
  const FACE = { idle: 1, walk: 1, crouch: 1, block: 1, crouchBlock: 1, land: 1, wakeup: 1, dizzy: 1, stunned: 1,
    stash: 1, blockstun: 1, intro: 1, taunt: 1 };
  const CROUCHY = { crouch: 1, crouchBlock: 1, sweep: 1, land: 1, wakeup: 1, roll: 1, slide: 1 };
  const DMG_SP = { dash: 1, uppercut: 1, slam: 1, teleport: 1, beam: 1, grab: 1 };
  const POSES = { idle: 1, walk: 1, jump: 1, crouch: 1, punch: 1, kick: 1, heavy: 1, crouchPunch: 1, block: 1,
    crouchBlock: 1, hit: 1, air: 1, ko: 1, dizzy: 1, special: 1, super: 1, stash: 1, victory: 1, intro: 1, sit: 1, greenout: 1 };
  const PREF = { zoner: [380, 620], balanced: [130, 250], rushdown: [70, 135], grappler: [75, 140] };

  // projectile shapes: hit box size [w, h]
  const SHAPES = { orb: [52, 52], doc: [46, 58], coin: [44, 44], bus: [130, 64], rocket: [104, 36], card: [44, 60],
    wave: [44, 112], crate: [62, 62], spirit: [120, 70] };
  const SP_TYPES = { projectile: 1, dash: 1, uppercut: 1, slam: 1, teleport: 1, beam: 1, shield: 1, grab: 1, summon: 1 };
  const DEFAULT_SPECIALS = [
    { type: 'projectile', name: 'Policy Paper', label: 'POLICY', shape: 'doc', color: '#39ff6a', dmg: 70, speed: 620 },
    { type: 'dash', name: 'Rush Hour', label: 'RUSH', color: '#ffb347', dmg: 90 }
  ];
  function normSpecial(s, i) {
    const d = DEFAULT_SPECIALS[i] || DEFAULT_SPECIALS[0];
    if (!s || typeof s !== 'object') return Object.assign({}, d);
    const o = Object.assign({}, s);
    if (!SP_TYPES[o.type]) o.type = 'projectile';
    o.name = String(o.name || o.label || d.name);
    o.label = String(o.label || o.name || d.label).toUpperCase();
    o.color = o.color || d.color;
    o.dmg = clamp(fin(o.dmg, o.type === 'shield' ? 0 : 90), 0, 400);
    if (o.type === 'projectile') { o.shape = SHAPES[o.shape] ? o.shape : 'orb'; o.speed = clamp(fin(o.speed, 620), 250, 1400); }
    if (o.type === 'summon') o.shape = SHAPES[o.shape] ? o.shape : 'crate';
    return o;
  }

  // ================================================================ shared combat state
  const S = { projs: [], fx: [], pid: 0, time: 0, freezeT: 0, superOwner: null, dim: 0, dimTarget: 0, slowT: 0, dfErr: 0 };
  let ACT = 0, JMP = 0;

  // ================================================================ Fighter
  function Fighter(def, side, level, isAI) {
    def = def || { id: 'unknown', name: 'Unknown', short: '???', stats: {}, specials: [] };
    this.def = def;
    this.side = side === 'e' ? 'e' : 'p';
    this.level = clamp(level | 0, 0, 19);
    this.isAI = !!isAI;
    const st = def.stats || {};
    this.stats = { hp: clamp(fin(st.hp, 1), 0.5, 2), power: clamp(fin(st.power, 1), 0.5, 2), speed: clamp(fin(st.speed, 1), 0.5, 2) };
    const sps = Array.isArray(def.specials) ? def.specials : [];
    this.specials = [normSpecial(sps[0], 0), normSpecial(sps[1], 1)];
    const su = def.super || {};
    const lines = Array.isArray(su.lines) ? su.lines.slice(0, 3).map(String) : [];
    while (lines.length < 3) lines.push(['HIT', 'HARDER', 'HIGHEST'][lines.length]);
    this.superDef = { name: String(su.name || 'Contact High'), color: su.color || '#39ff6a', lines: lines };
    const k = this.level / 19;
    this.dmgScale = this.isAI ? (0.8 + 0.5 * k) * difficulty().dmg : 1; // AI damage x0.80 -> x1.30, then difficulty
    this.boss = this.isAI && this.level >= 19;
    this.maxHp = Math.round(1000 * this.stats.hp * (this.isAI ? (0.85 + 0.6 * k) * difficulty().hp : 1)); // AI hp x0.85 -> x1.45, then difficulty
    this.meter = 0; this.high = 0; this.buffs = []; this.stashItem = null;
    this.ctrl = null;
    this.reset();
    if (this.isAI) this.ctrl = new AIController(this);
  }

  Fighter.prototype.reset = function () {
    const g = gg();
    this.x = this.side === 'p' ? 700 : 1300; this.y = FLOOR(); this.prevX = this.x;
    this.vx = 0; this.vy = 0; this.kbx = 0;
    this.facing = this.side === 'p' ? 1 : -1; this.onGround = true;
    this.hp = this.maxHp; this.meter = clamp(fin(this.meter, 0), 0, 100);
    this.state = 'idle'; this.stateT = 0; this.blocking = false;
    this.combo = 0; this.stunT = 0; this.dealt = 0; this.taken = 0;
    this.atk = null; this.sp = null; this.sup = null; this.chain = 0; this.hitstun = 0.3; this.lowBlock = false;
    this.juggle = 0; this.invulnT = 0; this.flashT = 0; this.shieldT = 0; this.alpha = 1; this.landT = 0.05;
    this.cdProj = 0; this.cdSum = 0; this.cdShield = 0; this.airUsed = false; this.walkDir = 1;
    this.heldBy = null; this.buf = {}; this.lastConnect = false; this.armorUsed = -1;
    this.actId = 0; this.jumpId = 0; this.lastHistT = g ? g.t : 0; this.inputOn = false;
    this.spPose = 'special'; this.spPoseT = 0; this.supPose = 'super'; this.supPoseT = 0;
    this.shieldColor = '#7fd4ff'; this.shieldLabel = '';
    this.sz = 1; this.thr = null; this.thrPose = 'punch'; this.thrPoseT = 0; this.rollDir = 1;
    this.lastTap = null; this.spiritT = 0.6;
    this.blockTapT = -9; this.parryLock = -9; this.dj = false; this.chargeT = 0; this.wb = false; this.trail = [];
    if (this.ctrl instanceof AIController) this.ctrl.reset();
  };

  Fighter.prototype.setState = function (name) {
    name = String(name || 'idle');
    const prev = this.state;
    this.state = name; this.stateT = 0;
    this.atk = null; this.sp = null; this.sup = null; this.thr = null;
    if (this.onGround) this.vx = 0;
    this.alpha = 1;
    this.blocking = name === 'block' || name === 'crouchBlock' || name === 'blockstun';
    if (name === 'ko' || name === 'greenout' || name === 'victory') this.shieldT = 0;
    if (prev === 'super' && name !== 'super' && S.superOwner === this) endSuperFx();
  };

  Fighter.prototype.pose = function () {
    const g = gg();
    const time = g ? g.t : 0;
    const st = this.state, T = this.stateT;
    let n = 'idle', t = 0;
    switch (st) {
      case 'idle':
        n = 'idle'; t = T % 1;
        if (g && g.fightPhase === 'intro' && g.phaseT < 1.7) { n = 'intro'; t = clamp(g.phaseT / 1.7, 0, 1); }
        break;
      case 'walk': n = 'walk'; t = (T * 1.7) % 1; if (this.walkDir < 0) t = 1 - t; break;
      case 'jump': n = 'jump'; t = clamp((this.vy - JUMP_V) / (-2 * JUMP_V), 0, 1); break;
      case 'land': case 'wakeup': n = 'crouch'; t = 1; break;
      case 'crouch': n = 'crouch'; t = clamp(T / 0.08, 0, 1); break;
      case 'block': n = 'block'; t = clamp(T / 0.06, 0, 1); break;
      case 'crouchBlock': n = 'crouchBlock'; t = clamp(T / 0.06, 0, 1); break;
      case 'blockstun': n = this.lowBlock ? 'crouchBlock' : 'block'; t = 1; break;
      case 'punch': case 'kick': case 'heavy': case 'sweep': case 'air':
      case 'fpunch': case 'bpunch': case 'axe': case 'roundhouse': case 'airp': case 'dive': case 'slide': case 'haymaker':
      case 'airp2': case 'airspin': case 'spike': case 'fpunch2': case 'rushfin':
      case 'flurry': case 'tornado': case 'shoulder': case 'lowrise': case 'moonsault': case 'stomp':
        n = this.atk ? this.atk.d.pose : (st === 'sweep' ? 'crouchPunch' : (ATK[st] ? ATK[st].pose : st));
        t = this.atk ? T / this.atk.total : 0;
        if (st === 'roundhouse') t = clamp(0.2 + t * 0.9, 0, 1);
        if (st === 'slide') t = 0.55;
        if (st === 'airspin' || st === 'tornado' || st === 'moonsault') t = clamp(0.25 + t * 0.9, 0, 1);
        if (st === 'flurry') t = 0.35 + 0.3 * Math.abs(Math.sin(T * 38));
        if (st === 'shoulder') t = 0.5;
        break;
      case 'charge': n = 'special'; t = 0.18 + 0.1 * clamp(this.chargeT / CHARGE_MAX, 0, 1); break;
      case 'dash': n = 'walk'; t = (T * 4) % 1; break;
      case 'airdash': n = 'jump'; t = 0.5; break;
      case 'backdash': n = 'walk'; t = 1 - ((T * 4) % 1); break;
      case 'throw': n = this.thrPose || 'punch'; t = this.thrPoseT; break;
      case 'taunt': n = 'intro'; t = clamp(T / 1.0, 0, 1); break;
      case 'roll': n = 'crouch'; t = 1; break;
      case 'hit': n = 'hit'; t = clamp(T / Math.max(0.1, Math.min(this.hitstun, 0.5)), 0, 1); break;
      case 'launched': n = 'hit'; t = clamp(T / 0.4, 0, 1); break;
      case 'down': n = 'ko'; t = clamp(T / 0.15, 0, 1); break;
      case 'ko': n = this.onGround ? 'ko' : 'hit'; t = this.onGround ? clamp(T / 0.3, 0, 1) : 0.7; break;
      case 'dizzy': case 'stunned': n = 'dizzy'; t = T % 1; break;
      case 'special': n = this.spPose || 'special'; t = this.spPoseT; break;
      case 'super': n = this.supPose || 'super'; t = this.supPoseT; break;
      case 'stash': n = 'stash'; t = clamp(T / (this.useT || 0.6), 0, 1); break;
      case 'greenout': n = 'greenout'; t = clamp(T, 0, 1); break;
      case 'victory': n = 'victory'; t = clamp(T / 1.2, 0, 1); break;
      case 'intro': n = 'intro'; t = clamp(T / 1.7, 0, 1); break;
      case 'sit': n = 'sit'; t = T % 1; break;
      default: n = POSES[st] ? st : 'idle'; t = T % 1;
    }
    if (!POSES[n]) n = 'idle';
    return { name: n, t: clamp(fin(t, 0), 0, 1), time: time };
  };

  Fighter.prototype.hurtbox = function () {
    const st = this.state;
    if (st === 'down' || ((st === 'ko' || st === 'greenout') && this.onGround)) return { x: this.x - 100, y: this.y - 50, w: 200, h: 50 };
    const k = this.sz || 1;
    let w = 76, h = 225;
    if (CROUCHY[st] || (st === 'blockstun' && this.lowBlock)) { w = 84; h = 150; }
    else if (!this.onGround) h = 180;
    w *= k; h *= k;
    let x = this.x - w / 2;
    if (this.atk && ATK_ST[st] && this.stateT >= this.atk.d.s) {
      const ext = (this.atk.d.ext || 0) * k;
      if (this.facing < 0) x -= ext;
      w += ext;
    }
    return { x: x, y: this.y - h, w: w, h: h };
  };

  // ---------------------------------------------------------------- input
  Fighter.prototype.cdown = function (a) { if (!this.ctrl) return false; try { return !!this.ctrl.down(a); } catch (e) { return false; } };
  Fighter.prototype.peek = function (a) {
    const b = this.buf[a], g = gg();
    if (!b || !g) return null;
    if (g.t - b.t > BUF) { delete this.buf[a]; return null; }
    return b;
  };
  Fighter.prototype.consume = function (a) { const b = this.peek(a); if (b) delete this.buf[a]; return b; };

  // Reads new presses into the buffer. For the player (core Input) we scan Input.history so presses made
  // during hitstop frames (when Combat.update is not called) are not lost.
  Fighter.prototype.readInput = function (on, dt) {
    const g = gg();
    if (this.ctrl instanceof AIController) this.ctrl.think(dt, on);
    const c = this.ctrl;
    this.inputOn = !!(on && c && this.hp > 0);
    if (!this.inputOn) { this.buf = {}; this.lastHistT = g ? g.t : 0; return; }
    const now = g ? g.t : 0;
    const FK = this.facing > 0 ? 'right' : 'left', BK = this.facing > 0 ? 'left' : 'right';
    // every buffered press remembers the directions held when it was made (down/forward/back) and block (EX)
    const snap = { t: now, dn: this.cdown('down'), fw: this.cdown(FK), bk: this.cdown(BK), blk: this.cdown('block') };
    const mk = () => ({ t: snap.t, dn: snap.dn, fw: snap.fw, bk: snap.bk, blk: snap.blk });
    if (Array.isArray(c.history)) {
      const h = c.history;
      let maxT = this.lastHistT;
      const fresh = [];
      for (let i = h.length - 1; i >= 0; i--) {
        const ev = h[i];
        if (!ev || !(ev.t > this.lastHistT)) break;
        fresh.push(ev);
        if (ev.t > maxT) maxT = ev.t;
      }
      for (let i = fresh.length - 1; i >= 0; i--) { // oldest first
        const ev = fresh[i];
        if (BUF_ACTIONS.indexOf(ev.a) >= 0) this.buf[ev.a] = mk();
        if (ev.a === 'block') { // parry timing; mashing block locks parries out briefly
          if (ev.t - this.blockTapT < 0.4) this.parryLock = ev.t + 0.4;
          this.blockTapT = ev.t;
        }
        if (ev.a === 'left' || ev.a === 'right') { // double-tap -> dash / backdash
          const lt = this.lastTap;
          if (lt && lt.a === ev.a && ev.t - lt.t < 0.26) { this.buf[ev.a === FK ? 'dashF' : 'dashB'] = mk(); this.lastTap = null; }
          else this.lastTap = { a: ev.a, t: ev.t };
        }
      }
      this.lastHistT = maxT;
    } else {
      for (let i = 0; i < BUF_ACTIONS.length; i++) {
        const a = BUF_ACTIONS[i];
        let pr = false;
        try { pr = !!c.pressed(a); } catch (e) { pr = false; }
        if (pr) this.buf[a] = mk();
      }
    }
  };

  // which normal a button press becomes, from the directions held when it was pressed
  Fighter.prototype.normalFor = function (btn, b) {
    if (!this.onGround) return btn === 'punch' ? 'airp' : (b && b.dn ? 'dive' : 'air');
    if (b && b.dn) {
      if (btn === 'punch') return 'heavy';
      const o = this.opp; // a downed foe in reach gets a FLOOR POUND instead of a sweep
      return o && o.state === 'down' && !o.otgUsed && Math.abs(o.x - this.x) < 200 ? 'stomp' : 'sweep';
    }
    if (b && b.fw) return btn === 'punch' ? 'fpunch' : 'axe';
    if (b && b.bk) return btn === 'punch' ? 'bpunch' : 'roundhouse';
    return btn;
  };
  Fighter.prototype.awayKey = function () { const o = this.opp; return (o ? o.x >= this.x : this.facing > 0) ? 'left' : 'right'; };
  Fighter.prototype.towardKey = function () { return this.awayKey() === 'left' ? 'right' : 'left'; };

  // ---------------------------------------------------------------- state machine
  Fighter.prototype.canAct = function () { return !!FREE[this.state] && this.onGround && this.stunT <= 0 && this.hp > 0; };

  Fighter.prototype.step = function (dt) {
    const m = mods(this);
    this.stateT += ATK_ST[this.state] ? dt * m.atk : dt; // Adderall: faster attacks
    this.sz += (m.size - this.sz) * Math.min(1, dt * 5); // Fattiest Fatty: grow
    this.invulnT = Math.max(0, this.invulnT - dt);
    this.flashT = Math.max(0, this.flashT - dt);
    this.shieldT = Math.max(0, this.shieldT - dt);
    this.cdProj = Math.max(0, this.cdProj - dt);
    this.cdSum = Math.max(0, this.cdSum - dt);
    this.cdShield = Math.max(0, this.cdShield - dt);
    this.stunT = Math.max(0, fin(this.stunT, 0) - dt);
    // peyote: a spirit coyote charges the opponent every couple of seconds
    if (hasBuff(this, 'peyote') && this.inputOn && this.hp > 0) {
      this.spiritT -= dt;
      if (this.spiritT <= 0) { this.spiritT = 2.3; spawnSpirit(this); }
    } else this.spiritT = 0.6;
    if (this.ghostT > 0) {
      this.ghostT -= dt; this.ghostE = fin(this.ghostE, 0) - dt;
      if (this.ghostE <= 0) { this.ghostE = 0.035; ghost(this); }
    }
    this.sjT = Math.max(0, fin(this.sjT, 0) - dt);
    // acid: keep a short afterimage trail
    if (hasBuff(this, 'acid')) {
      this.trail.push({ x: this.x, y: this.y, pose: this.pose(), facing: this.facing, sz: this.sz });
      if (this.trail.length > 12) this.trail.shift();
    } else if (this.trail.length) this.trail.length = 0;
    if (this.heldBy) {
      const h = this.heldBy;
      if (this.state !== 'hit' || !(h.state === 'special' || h.state === 'super' || h.state === 'throw') || this.stateT > 4) {
        this.heldBy = null;
        if (this.state === 'hit') this.hitstun = Math.min(this.hitstun, this.stateT + 0.2);
      } else { this.vx = 0; this.vy = 0; this.kbx = 0; return; } // holder positions us
    }
    switch (this.state) {
      case 'idle': case 'walk': case 'crouch': case 'block': case 'crouchBlock': this.doFree(dt); break;
      case 'jump': this.doAirFree(dt); break;
      case 'land': if (this.stateT >= this.landT) this.toIdle(dt); break;
      case 'punch': case 'kick': case 'heavy': case 'sweep': case 'air':
      case 'fpunch': case 'bpunch': case 'axe': case 'roundhouse': case 'airp': case 'dive': case 'slide': case 'haymaker':
      case 'airp2': case 'airspin': case 'spike': case 'fpunch2': case 'rushfin':
      case 'flurry': case 'tornado': case 'shoulder': case 'lowrise': case 'moonsault': case 'stomp':
        this.doAttack(dt); break;
      case 'airdash': this.doAirDash(dt); break;
      case 'charge': this.doCharge(dt); break;
      case 'special': this.doSpecial(dt); break;
      case 'super': this.doSuper(dt); break;
      case 'dash': case 'backdash': this.doDash(dt); break;
      case 'throw': this.doThrow(dt); break;
      case 'taunt':
        this.vx = 0;
        if (this.stateT >= 1.0) { addMeter(this, 12); popText(this.x, this.y - 260, '+METER', '#ff2bd6'); this.toIdle(dt); }
        break;
      case 'roll':
        this.vx = this.rollDir * 640;
        if (this.stateT >= 0.32) { this.vx = 0; this.toIdle(dt); }
        break;
      case 'stash': this.vx = 0; if (this.stateT >= (this.useT || 0.6)) { this.trick = null; this.toIdle(dt); } break;
      case 'hit': if (this.tryBreaker()) break; if (this.stateT >= this.hitstun) this.toIdle(dt); break;
      case 'blockstun': if (this.stateT >= this.hitstun) this.toIdle(dt); break;
      case 'launched': this.tryBreaker(); break; // landing handles it
      case 'down':
        if (this.inputOn && this.stateT >= 0.25 && this.hp > 0) { // wake-up options: roll away / quick rise
          const mv = (this.cdown('right') ? 1 : 0) - (this.cdown('left') ? 1 : 0);
          if (mv) { this.setState('roll'); this.rollDir = mv; this.invulnT = 0.42; sfx('whiff'); dust(this.x, FLOOR(), 4); break; }
          if (this.consume('up')) { this.setState('wakeup'); this.invulnT = 0.35; break; }
        }
        if (this.stateT >= 0.75) { this.setState('wakeup'); this.invulnT = 0.35; }
        break;
      case 'wakeup': if (this.stateT >= 0.22) this.toIdle(dt); break;
      case 'dizzy': case 'stunned':
        this.vx = 0;
        if (this.stunT <= 0) { if (this.hp > 0) this.toIdle(dt); else this.setState('ko'); }
        break;
      case 'ko': case 'greenout': case 'victory': case 'intro': case 'sit':
        if (this.onGround) this.vx = 0; // held by core / persistent
        break;
      default: if (this.stateT > 0.8) this.toIdle(dt);
    }
    this.physics(dt);
  };

  Fighter.prototype.physics = function (dt) {
    const F = FLOOR();
    if (!this.onGround) this.vy += ((this.state === 'launched' || this.state === 'ko') ? GRAV_LAUNCH : GRAV) * dt;
    this.x += (this.vx + this.kbx) * dt;
    this.y += this.vy * dt;
    // WALL BOUNCE: a hard launch into the wall pops them back out for a follow-up juggle (once per launch)
    if (this.state === 'launched' && !this.wb && Math.abs(this.vx) >= 200 && this.hp > 0 &&
        ((this.vx < 0 && this.x <= EDGE + 4) || (this.vx > 0 && this.x >= AW() - EDGE - 4))) {
      this.wb = true;
      this.x = clamp(this.x, EDGE + 5, AW() - EDGE - 5);
      this.vx = -this.vx * 0.42; this.vy = Math.min(this.vy, -560);
      popText(this.x, this.y - 240, 'WALL BOUNCE!', '#ffb347'); impact(this.x, this.y - 120, 70); star(this.x, this.y - 120, '#ffb347', 1);
      dust(this.x, this.y - 120, 6); shake(9); hitstop(0.07); sfx('heavy');
    }
    if (this.y >= F) {
      this.y = F;
      if (!this.onGround) { this.onGround = true; this.vy = 0; this.onLand(); }
      else this.vy = 0;
    } else this.onGround = false;
    if (this.kbx) {
      this.kbx *= Math.exp(-(this.onGround ? 9 : 2.5) * dt);
      if (Math.abs(this.kbx) < 6) this.kbx = 0;
    }
  };

  Fighter.prototype.onLand = function () {
    const st = this.state, F = FLOOR();
    this.adash = false; this.jumpTag = null;
    if (st === 'jump' || st === 'airdash' || (ATK[st] && ATK[st].aerial)) {
      this.setState('land'); this.landT = st === 'dive' ? 0.2 : st === 'jump' ? 0.05 : 0.1;
      sfx('land'); dust(this.x, F, 3);
    } else if (st === 'launched' && this.gbPending) {
      // GROUND BOUNCE (from an air spike): pop back up for one more juggle
      this.gbPending = false; this.gb = true;
      this.onGround = false; this.y = F - 1; this.vy = -950; this.vx *= 0.2;
      popText(this.x, this.y - 230, 'GROUND BOUNCE!', '#ff9d2e');
      ring(this.x, F + 2, '#ff9d2e', 220); dust(this.x, F, 12); shake(12); hitstop(0.08); sfx('heavy');
      impact(this.x, F - 60, 80);
    } else if (st === 'launched') {
      const vx = this.vx; this.gb = false;
      this.setState('down'); this.juggle = 0; this.kbx = vx * 0.4; this.wb = false;
      sfx('land'); shake(5); dust(this.x, F, 7);
    } else if (st === 'ko') {
      this.vx = 0; this.kbx = 0; sfx('land'); shake(7); dust(this.x, F, 9);
    } else if (st === 'special' && this.sp && SP_LAND[this.sp.type]) {
      SP_LAND[this.sp.type](this, this.sp);
    } else this.vx = 0;
  };

  Fighter.prototype.toIdle = function (dt) {
    this.sp = null; this.atk = null; this.sup = null;
    if (!this.onGround) { this.setState('jump'); this.airUsed = true; return; }
    this.setState('idle');
    this.doFree(dt || 0);
  };

  Fighter.prototype.doFree = function () {
    if (!this.onGround) { this.setState('jump'); this.airUsed = true; return; }
    if (this.hp <= 0) { this.setState('ko'); return; }
    if (this.stunT > 0) { this.setState('dizzy'); return; }
    if (!this.inputOn) { if (this.state !== 'idle') this.setState('idle'); this.vx = 0; return; }
    if (this.tryActions()) return;
    const dn = this.cdown('down');
    if (this.cdown('block')) {
      const w = dn ? 'crouchBlock' : 'block';
      if (this.state !== w) this.setState(w);
      this.vx = 0; return;
    }
    if (this.cdown('up') || this.consume('up')) { this.doJump(); return; }
    if (dn) { if (this.state !== 'crouch') this.setState('crouch'); this.vx = 0; return; }
    const mv = (this.cdown('right') ? 1 : 0) - (this.cdown('left') ? 1 : 0);
    if (mv) {
      if (this.state !== 'walk') this.setState('walk');
      const fwd = mv === this.facing;
      this.walkDir = fwd ? 1 : -1;
      this.vx = mv * WALK * this.stats.speed * mods(this).speed * (fwd ? 1 : 0.72);
    } else {
      if (this.state !== 'idle') this.setState('idle');
      this.vx = 0;
    }
  };

  Fighter.prototype.tryActions = function () {
    let b;
    if (this.consume('super') && this.meter >= 100 && startSuper(gg(), this)) return true;
    if ((b = this.consume('special')) && this.startSpecial(b.dn ? 1 : 0, b.blk)) return true;
    if ((b = this.consume('stash')) && (this.tryStash() || this.tryVapeTrick(b))) return true;
    if ((b = this.consume('throw'))) { this.startThrow(b.bk || this.cdown(this.awayKey())); return true; }
    if (this.peek('punch') && this.peek('kick')) { // J + K together = throw
      const bk = this.peek('punch').bk || this.peek('kick').bk;
      this.consume('punch'); this.consume('kick'); this.startThrow(bk); return true;
    }
    if (this.consume('dashF')) { this.startDash(false); return true; }
    if (this.consume('dashB')) { this.startDash(true); return true; }
    if ((b = this.consume('punch'))) { this.startAttack(this.normalFor('punch', b)); return true; }
    if ((b = this.consume('kick'))) { this.startAttack(this.normalFor('kick', b)); return true; }
    if (this.consume('taunt')) { this.startTaunt(); return true; }
    return false;
  };

  Fighter.prototype.doAirFree = function (dt) {
    if (this.onGround) { this.toIdle(0); return; }
    if (!this.inputOn) return;
    // air control: steer a little while airborne
    const mv = (this.cdown('right') ? 1 : 0) - (this.cdown('left') ? 1 : 0);
    if (mv && dt) {
      const cap = JUMP_VX * this.stats.speed * Math.min(1.3, mods(this).speed) * 1.05;
      this.vx = clamp(this.vx + mv * 1100 * dt, -cap, cap);
    }
    // AIR DASH: double-tap forward/back in the air (once per jump)
    if (!this.adash && this.stateT > 0.05) {
      const fd = this.consume('dashF'), bd = fd ? null : this.consume('dashB');
      if (fd || bd) {
        this.adash = true; this.adBack = !!bd; this.setState('airdash'); this.actId = ++ACT;
        this.ghostT = 0.24; ring(this.x, this.y - 110, '#bfe6ff', 70); sfx('whiff');
        return;
      }
    }
    // double jump: press jump again at the peak-ish (once per jump, before any air attack)
    if (!this.dj && !this.airUsed && this.stateT > 0.1 && this.consume('up')) {
      this.dj = true; this.vy = JUMP_V * 0.82;
      if (mv) this.vx = mv * JUMP_VX * this.stats.speed;
      this.jumpId = ++JMP; this.stateT = 0;
      ring(this.x, this.y + 4, '#bfe6ff', 90); sfx('jump');
      return;
    }
    if (this.airUsed) return;
    let b;
    if ((b = this.consume('punch'))) { this.startAttack('airp'); return; }
    if ((b = this.consume('kick'))) this.startAttack(b.dn || this.cdown('down') ? 'dive' : (b.bk || this.cdown(this.awayKey())) ? 'moonsault' : 'air');
  };

  // ---------------------------------------------------------------- movement techniques
  Fighter.prototype.startDash = function (back) {
    this.setState(back ? 'backdash' : 'dash');
    this.actId = ++ACT;
    if (back) this.invulnT = Math.max(this.invulnT, 0.12);
    dust(this.x, FLOOR(), 4); sfx('whiff');
  };
  Fighter.prototype.doDash = function (dt) {
    const back = this.state === 'backdash', T = this.stateT, dur = back ? 0.26 : 0.22;
    const sp = WALK * this.stats.speed * mods(this).speed;
    this.vx = T < dur ? (back ? -1 : 1) * this.facing * (back ? 2.7 : 3.2) * sp * (1 - (T / dur) * 0.5) : 0;
    const pb = !back && T >= 0.04 && this.inputOn ? this.peek('punch') : null;
    if (pb && !pb.dn) { this.consume('punch'); this.startAttack('shoulder'); this.ghostT = 0.2; return; } // dash + J = SHOULDER CHECK
    if (!back && T >= 0.04 && this.inputOn && this.consume('kick')) { // dash + K = baseball slide
      this.startAttack('slide'); dust(this.x, FLOOR(), 6); return;
    }
    if (!back && T >= 0.07 && this.inputOn && this.tryActions()) return; // dash straight into an attack
    if (T >= dur + 0.05) this.toIdle(dt);
  };
  Fighter.prototype.startTaunt = function () {
    this.setState('taunt'); this.actId = ++ACT;
    burst(this.x, this.y - 290, TAUNTS[(rnd() * TAUNTS.length) | 0], this.side === 'p' ? '#1f6feb' : '#ff2bd6', 0.8, 1.0);
  };

  // ---------------------------------------------------------------- throws (J+K / O), techable
  function canThrow(f, o) {
    const g = gg();
    return !!g && g.fightPhase === 'fight' && o.hp > 0 && o.onGround && o.invulnT <= 0 && !o.heldBy &&
      !NOHIT[o.state] && o.state !== 'launched' && o.state !== 'roll' && Math.abs(o.x - f.x) < 125 * (f.sz || 1) &&
      (o.x - f.x) * f.facing > -10;
  }
  Fighter.prototype.startThrow = function (back) {
    this.setState('throw');
    this.thr = { grabbed: false, back: !!back, thrown: false, gT: 0 };
    this.actId = ++ACT; this.lastConnect = false;
    this.thrPose = 'punch'; this.thrPoseT = 0;
  };
  Fighter.prototype.doThrow = function (dt) {
    const s = this.thr, o = this.opp, T = this.stateT;
    if (!s) { this.toIdle(dt); return; }
    this.vx = 0;
    if (!s.grabbed) {
      this.thrPose = 'punch'; this.thrPoseT = clamp(T / 0.25, 0, 0.6);
      if (T >= 0.08 && T < 0.16 && o && canThrow(this, o)) {
        s.grabbed = true; s.gT = T; this.lastConnect = true;
        o.setState('hit'); o.hitstun = 9; o.heldBy = this; o.vx = 0; o.vy = 0; o.kbx = 0;
        if (o.ctrl instanceof AIController) o.ctrl.onThrown();
        popText(o.x, o.y - 250, 'GRABBED!', '#ffd34d'); sfx('hit');
      }
      if (!s.grabbed && T >= 0.5) this.toIdle(dt);
      return;
    }
    const gt = T - s.gT;
    if (o && o.heldBy === this) {
      o.x = clamp(this.x + this.facing * 70 * (this.sz || 1), EDGE, AW() - EDGE); o.y = FLOOR(); o.onGround = true; o.facing = -this.facing;
      // tech: the victim presses throw (or J+K) in time
      if (gt < 0.35 && (o.peek('throw') || (o.peek('punch') && o.peek('kick')))) {
        o.consume('throw'); o.consume('punch'); o.consume('kick');
        o.heldBy = null;
        const dir = o.x >= this.x ? 1 : -1;
        o.setState('hit'); o.hitstun = 0.22; o.kbx = dir * 420;
        this.setState('hit'); this.hitstun = 0.22; this.kbx = -dir * 420;
        spark((this.x + o.x) / 2, this.y - 160, 'block', '#bfe6ff', true);
        popText((this.x + o.x) / 2, this.y - 270, 'THROW ESCAPED', '#bfe6ff');
        sfx('block'); hitstop(0.06);
        return;
      }
    }
    if (gt < 0.35) { this.thrPose = 'heavy'; this.thrPoseT = clamp(gt / 0.35, 0, 0.6); }
    else { this.thrPose = 'kick'; this.thrPoseT = clamp(0.5 + (gt - 0.35) / 0.3, 0, 1); }
    if (!s.thrown && gt >= 0.35) {
      s.thrown = true;
      if (o && o.heldBy === this) {
        o.heldBy = null;
        let dir = this.facing;
        if (s.back) { // toss them over your shoulder: switch sides
          o.x = clamp(this.x - this.facing * 80, EDGE, AW() - EDGE); dir = -this.facing;
          burst(this.x, this.y - 280, 'SWITCH!', '#ffd34d', 0.7, 0.7);
        }
        applyHit(this, o, { dmg: 100, lvl: 'unblockable', hs: 0.5, bs: 0.2, kb: 380, knock: -620, str: 0.95,
          unarmorable: true, color: '#ffd34d' }, { x: o.x, y: o.y - 130, dir: dir });
      }
    }
    if (s.thrown && gt >= 0.65) this.toIdle(dt);
  };

  // ---------------------------------------------------------------- combo breaker ("SNAP OUT OF IT"): forward + block while being comboed
  Fighter.prototype.tryBreaker = function () {
    if (!this.inputOn || this.heldBy || this.hp <= 0 || fin(this.meter, 0) < BREAK_COST) return false;
    const o = this.opp;
    if (!o || o.combo < 2 || S.superOwner === o) return false;
    const b = this.peek('block');
    if (!b) return false;
    const FK = this.facing > 0 ? 'right' : 'left';
    if (!(b.fw || this.cdown(FK) || this.cdown(this.towardKey()))) return false;
    this.consume('block');
    this.meter -= BREAK_COST;
    const dir = o.x >= this.x ? 1 : -1;
    o.setState('hit'); o.hitstun = 0.55; o.kbx = dir * 700; o.flashT = 0.14; o.combo = 0;
    if (o.ctrl instanceof AIController) o.ctrl.onHit();
    this.juggle = 0;
    if (this.onGround) this.setState('idle');
    else { this.setState('jump'); this.airUsed = true; this.vy = Math.min(this.vy, -300); this.vx = -dir * 150; }
    this.invulnT = 0.4;
    burst((this.x + o.x) / 2, this.y - 270, 'BREAKER!', '#4fc3ff', 1.2, 1.0);
    ring(this.x, FLOOR() + 2, '#4fc3ff', 300);
    shake(10); hitstop(0.12); sfx('super');
    return true;
  };

  Fighter.prototype.doJump = function () {
    const mv = (this.cdown('right') ? 1 : 0) - (this.cdown('left') ? 1 : 0);
    this.setState('jump');
    this.onGround = false; this.y = FLOOR() - 1;
    this.vy = JUMP_V;
    this.vx = mv * JUMP_VX * this.stats.speed * Math.min(1.3, mods(this).speed);
    this.airUsed = false; this.dj = false; this.adash = false; this.jumpTag = null; this.jumpId = ++JMP;
    delete this.buf.up;
    sfx('jump'); dust(this.x, FLOOR(), 3);
  };

  // SUPER JUMP: cancel a connected launcher (or string ender) with up to chase them into the air
  Fighter.prototype.superJump = function () {
    this.setState('jump'); this.onGround = false; this.y = FLOOR() - 1;
    // aim the jump at the victim's peak so re-launches (which fly lower) still connect
    let vy = JUMP_V * 1.17;
    const o = this.opp;
    if (o && o.state === 'launched') {
      const peak = o.vy < 0 ? o.y - (o.vy * o.vy) / (2 * GRAV_LAUNCH) : o.y;
      const h = clamp(FLOOR() - peak + 25, 120, 420);
      vy = clamp(-Math.sqrt(2 * GRAV * h), JUMP_V * 1.25, JUMP_V * 0.8);
    }
    this.vy = vy; this.vx = this.facing * 150;
    this.airUsed = false; this.dj = false; this.adash = false; this.chain = 0;
    this.jumpTag = 'sjump'; this.jumpId = ++JMP; this.actId = ++ACT;
    this.ghostT = 0.4; this.sjT = 0.45;
    ring(this.x, FLOOR() + 2, '#ffffff', 160); dust(this.x, FLOOR(), 8);
    popText(this.x, this.y - 280, 'SUPER JUMP', '#7fe9ff'); sfx('jump'); shake(4);
  };
  Fighter.prototype.doAirDash = function (dt) {
    const T = this.stateT;
    if (this.onGround) { this.toIdle(dt); return; }
    if (T < 0.2) { this.vy = 0; this.vx = (this.adBack ? -1 : 1) * this.facing * 880 * (1 - T * 2.2); }
    if (T >= 0.06 && this.inputOn) {
      let b;
      if ((b = this.consume('punch'))) { this.startAttack(b.dn || this.cdown('down') ? 'spike' : 'airp'); return; }
      if ((b = this.consume('kick'))) { this.startAttack(b.dn || this.cdown('down') ? 'dive' : 'air'); return; }
    }
    if (T >= 0.24) { this.setState('jump'); this.vx *= 0.45; this.airUsed = false; }
  };

  // ---------------------------------------------------------------- normals
  Fighter.prototype.startAttack = function (name, chain) {
    const d = ATK[name];
    if (!d) return;
    this.setState(name);
    this.atk = { name: name, d: d, total: d.total, hit: false, connected: false, ender: false, whoosh: false };
    this.chain = name === 'punch' ? (chain || 1) : 0;
    this.actId = ++ACT; this.lastConnect = false;
    if (d.aerial) this.airUsed = true;
    if (name === 'dive') { this.vy = 1250; this.vx = this.facing * 620; sfx('whiff'); }
  };

  Fighter.prototype.doAttack = function (dt) {
    const a = this.atk;
    if (!a) { this.toIdle(dt); return; }
    const d = a.d, T = this.stateT;
    if (!d.aerial && this.onGround) this.vx = (d.step && T < d.s + d.a) ? this.facing * d.step : 0;
    if (!a.whoosh && T >= d.s) { a.whoosh = true; sfx('whiff'); if (a.name === 'moonsault') { this.vy = Math.min(this.vy, -380); } }
    if (d.multi && a.hit && a.connected && T < d.s + d.a && fin(a.mh, 1) < d.hits) { // multi-hit: re-arm the hitbox
      a.mhT = fin(a.mhT, 0) + dt;
      if (a.mhT >= d.multi) { a.mhT = 0; a.mh = fin(a.mh, 1) + 1; a.hit = false; }
    }
    // J + K pressed together (within the first frames of the jab / kick) turns into a throw
    if ((this.state === 'punch' || this.state === 'kick') && T < 0.09 && !a.connected && this.chain <= 1 && this.onGround && this.inputOn) {
      const other = this.state === 'punch' ? 'kick' : 'punch';
      if (this.peek(other)) { this.consume(other); this.startThrow(this.cdown(this.awayKey())); return; }
    }
    if (a.connected && T >= d.s && this.inputOn && this.tryCancel()) return;
    // still holding the punch button when a lone jab ends -> wind up a HAYMAKER
    if (this.state === 'punch' && this.chain <= 1 && this.onGround && this.inputOn && T >= a.total - 0.02 && this.cdown('punch')) {
      this.setState('charge'); this.chargeT = 0; this.actId = ++ACT;
      return;
    }
    if (T >= a.total) {
      if (d.aerial && !this.onGround) { this.setState('jump'); this.airUsed = true; return; }
      this.chain = 0;
      this.toIdle(dt);
    }
  };

  // cancel windows: only after the attack connected (hit or block), from first active frame to the end
  Fighter.prototype.tryCancel = function () {
    const a = this.atk, cl = a.d.cancel || {};
    let b;
    if (cl.super && this.meter >= 100 && this.peek('super')) { this.consume('super'); if (startSuper(gg(), this)) return true; }
    if (cl.special && (b = this.peek('special'))) {
      const i = b.dn ? 1 : 0;
      if (this.canSpecial(i)) { this.consume('special'); if (this.startSpecial(i, b.blk)) return true; }
    }
    // ---- in the air: chain J > J > K > K/spike, or jump-cancel (up) once per jump to restart the chain
    if (a.d.aerial && !this.onGround) {
      if (!this.dj && this.peek('up')) {
        this.consume('up'); this.dj = true; this.airUsed = false;
        this.setState('jump'); this.vy = JUMP_V * 0.8; this.vx = this.facing * 160;
        this.jumpTag = 'airjump'; this.jumpId = ++JMP; this.actId = ++ACT; this.ghostT = 0.2;
        ring(this.x, this.y + 4, '#bfe6ff', 90); afterimage(this, 3); sfx('jump');
        return true;
      }
      if ((b = this.peek('punch'))) {
        const m = (b.dn || this.cdown('down')) ? 'spike' : (a.name === 'airp' ? 'airp2' : 'airp');
        if (cl[m]) { this.consume('punch'); this.startAttack(m); return true; }
      }
      if ((b = this.peek('kick'))) {
        const m = (b.bk || this.cdown(this.awayKey())) ? 'moonsault' : a.name === 'air' ? 'airspin' : 'air';
        if (cl[m]) { this.consume('kick'); this.startAttack(m); return true; }
      }
      return false;
    }
    // ---- launcher / string ender + up: SUPER JUMP after them for an air combo
    if ((a.name === 'heavy' || a.ender || a.name === 'tornado' || a.name === 'lowrise') && this.onGround && this.peek('up') && this.stateT >= a.d.s + a.d.a * 0.5) {
      this.consume('up'); this.superJump(); return true;
    }
    // ---- dash cancel: double-tap forward on hit (15 meter) to close in and keep going
    if (this.onGround && this.peek('dashF') && fin(this.meter, 0) >= DASH_CANCEL) {
      this.consume('dashF'); this.meter -= DASH_CANCEL;
      popText(this.x, this.y - 270, 'DASH CANCEL', '#7fe9ff'); afterimage(this, 4);
      this.startDash(false); return true;
    }
    if ((b = this.peek('punch'))) {
      let m = this.normalFor('punch', b);
      if (m === 'fpunch' && a.name === 'fpunch') m = 'fpunch2'; // rush string 2nd hit
      if (m === 'punch' && a.name === 'punch') {
        if (cl.punch && this.chain < 3) { this.consume('punch'); this.startAttack('punch', this.chain + 1); return true; }
        if (this.chain >= 3) { this.consume('punch'); this.startAttack('flurry'); return true; } // 4th jab: FLURRY
      } else if (cl[m]) { this.consume('punch'); this.startAttack(m); return true; }
    }
    if ((b = this.peek('kick'))) {
      let m = this.normalFor('kick', b);
      if (m === 'axe' && a.name === 'fpunch2') m = 'rushfin'; // rush string finisher
      if (m === 'kick' && a.name === 'kick') m = 'roundhouse'; // kick, kick -> spinning roundhouse
      if ((m === 'kick' || m === 'roundhouse') && a.name === 'roundhouse') m = 'tornado'; // third kick -> TORNADO
      if (m === 'sweep' && a.name === 'sweep') m = 'lowrise'; // sweep, sweep -> LOW RISE
      if (cl[m]) {
        const ender = m === 'kick' && a.name === 'punch' && this.chain >= 2; // punch, punch, kick string ender
        this.consume('kick');
        this.startAttack(m);
        if (this.atk) this.atk.ender = ender;
        return true;
      }
    }
    return false;
  };

  // HAYMAKER wind-up: release punch to throw it. Damage scales with charge; a full charge breaks guard.
  Fighter.prototype.doCharge = function (dt) {
    this.vx = 0;
    if (!this.inputOn) { this.toIdle(dt); return; }
    const was = this.chargeT;
    this.chargeT = Math.min(CHARGE_MAX, this.chargeT + dt);
    if (was < CHARGE_MAX && this.chargeT >= CHARGE_MAX) {
      popText(this.x + this.facing * 40, this.y - 270, 'MAX!', '#ff5a5a'); sfx('special'); shake(3);
    }
    if (this.cdown('punch') && this.stateT < 2.2) return; // keep winding (auto-release after 2.2s)
    if (this.chargeT < CHARGE_MIN) { this.toIdle(dt); return; }
    const c = clamp((this.chargeT - CHARGE_MIN) / (CHARGE_MAX - CHARGE_MIN), 0, 1);
    this.startAttack('haymaker');
    if (this.atk) this.atk.charge = c;
    burst(this.x + this.facing * 30, this.y - 285, c >= 1 ? 'HAYMAKER!!' : 'HAYMAKER', c >= 1 ? '#ff5a5a' : '#ffb347', 0.8 + 0.3 * c, 0.7);
  };

  Fighter.prototype.atkParams = function () {
    const a = this.atk, d = a.d;
    const P = { dmg: d.dmg, lvl: d.lvl, hs: d.hs, bs: d.bs, kb: d.kb, launch: d.launch || 0, knock: d.knock || 0, str: d.str };
    if (a.ender) { P.dmg = 62; P.launch = -720; P.kb = 230; P.str = 0.8; }
    if (a.name === 'haymaker') {
      const c = fin(a.charge, 0);
      P.dmg = Math.round(d.dmg * (1 + 0.45 * c)); P.kb = d.kb * (0.75 + 0.35 * c);
      P.guardBreak = c >= 1; P.color = c >= 1 ? '#ff5a5a' : '#ffb347';
    }
    if (a.name === 'slide') P.color = '#ffd34d';
    if (d.spike) { P.spike = 1; P.color = '#ff9d2e'; }
    if (d.otg) P.otg = 1;
    if (a.name === 'tornado' || a.name === 'moonsault') P.color = '#7fe9ff';
    if (a.name === 'shoulder') P.color = '#ffb347';
    if (a.name === 'rushfin' || a.name === 'airspin') P.color = '#7fe9ff';
    return P;
  };

  Fighter.prototype.getHit = function () {
    if (ATK_ST[this.state] && this.atk && !this.atk.hit) {
      const d = this.atk.d, T = this.stateT;
      if (T >= d.s && T < d.s + d.a) return { box: rectFrom(this, d.box), params: this.atkParams(), tag: 'atk', ref: this.atk };
    } else if (this.state === 'special' && this.sp && this.sp.boxDef && !this.sp.hit && this.sp.params) {
      return { box: rectFrom(this, this.sp.boxDef), params: this.sp.params, tag: 'sp', ref: this.sp };
    }
    return null;
  };

  Fighter.prototype.autoFace = function () {
    const o = this.opp;
    if (!o || !this.onGround || !FACE[this.state]) return;
    const d = o.x - this.x;
    if (Math.abs(d) > 3) this.facing = d > 0 ? 1 : -1;
  };

  // ---------------------------------------------------------------- defence queries
  Fighter.prototype.isCrouchBlock = function () {
    if (this.inputOn && this.ctrl) return this.cdown('down');
    return this.state === 'crouchBlock' || this.lowBlock;
  };
  Fighter.prototype.canBlock = function (lvl) {
    if (lvl === 'unblockable' || !this.onGround || this.stunT > 0 || this.hp <= 0) return false;
    if (mods(this).noBlock) return false; // bath salts
    let blk = false;
    if (this.state === 'block' || this.state === 'crouchBlock' || this.state === 'blockstun') blk = true;
    // hold L/Shift to block, or simply hold away from the opponent
    else if (FREE[this.state] && this.inputOn && (this.cdown('block') || this.cdown(this.awayKey()))) blk = true;
    if (!blk) return false;
    const crouch = this.isCrouchBlock();
    if (lvl === 'low' && !crouch) return false;
    if (lvl === 'overhead' && crouch) return false;
    return true;
  };
  // parry window: the player tapped block within PARRY_WIN of the hit; skilled AI sometimes parries a blocked hit
  Fighter.prototype.canParry = function (lvl) {
    if (!this.onGround || this.stunT > 0 || this.hp <= 0 || this.heldBy) return false;
    if (!(FREE[this.state] || this.state === 'blockstun')) return false;
    const g = gg();
    if (this.ctrl instanceof AIController) {
      return this.ctrl.k > 0.3 && this.canBlock(lvl) && rnd() < 0.16 * this.ctrl.k;
    }
    return !!g && g.t - this.blockTapT <= PARRY_WIN * mods(this).parry && !(g.t < fin(this.parryLock, -9));
  };
  Fighter.prototype.hasArmor = function () {
    if (this.armorUsed === this.actId) return false;
    if (this.boss && this.state === 'heavy' && this.atk) return this.stateT < this.atk.d.s + this.atk.d.a;
    if (this.state === 'special' && this.sp) return !!this.sp.armor && !this.sp.hit && this.sp.T < 0.45;
    return false;
  };
  Fighter.prototype.isThreat = function () {
    if (this.state === 'throw' && this.thr) return !this.thr.grabbed && this.stateT < 0.16;
    if (ATK_ST[this.state] && this.atk) return this.stateT < this.atk.d.s + this.atk.d.a;
    if (this.state === 'special' && this.sp) return !!DMG_SP[this.sp.type] && !this.sp.hit && this.sp.T < (this.sp.type === 'beam' ? 0.85 : 0.5);
    if (this.state === 'super' && this.sup) return this.sup.phase === 'dash' || this.sup.phase === 'freeze';
    return false;
  };
  Fighter.prototype.threatLevel = function () {
    if (this.state === 'throw') return 'unblockable';
    if (ATK_ST[this.state] && this.atk) return this.atk.d.lvl;
    if (this.state === 'special' && this.sp) return this.sp.type === 'grab' ? 'unblockable' : (this.sp.type === 'slam' ? 'overhead' : 'mid');
    return 'mid';
  };
  Fighter.prototype.inWhiffRecovery = function () {
    if (this.state === 'throw' && this.thr) return !this.thr.grabbed && this.stateT > 0.16;
    if (ATK_ST[this.state] && this.atk) return this.stateT >= this.atk.d.s + this.atk.d.a && !this.atk.connected;
    if (this.state === 'special' && this.sp) return !!DMG_SP[this.sp.type] && !this.sp.hit && this.sp.T > 0.4;
    if (this.state === 'super' && this.sup) return this.sup.phase === 'whiff';
    return false;
  };

  Fighter.prototype.tryStash = function () {
    const St = window.Stash;
    if (!St || typeof St.tryUse !== 'function' || !this.onGround) return false;
    const prev = this.stashItem;
    try {
      const n = typeof St.nearest === 'function' ? St.nearest(this) : null;
      if (n && n.id) this.stashItem = n.id;
    } catch (e) {}
    let ok = false;
    try { ok = !!St.tryUse(this, gg()); } catch (e) { ok = false; }
    if (!ok) { this.stashItem = prev; return false; }
    this.setState('stash'); this.vx = 0;
    this.trick = null;
    this.useT = typeof St.useTime === 'function' ? St.useTime(this.stashItem) : 0.6;
    return true;
  };

  // ---------------------------------------------------------------- vape tricks (nic vape juice)
  // E with no pickup in reach: neutral = O-RINGS, toward = GHOST (snaps back), down = TORNADO (launcher),
  // away = FRENCH INHALE (pulls the cloud back in for meter). Different tricks back-to-back chain into a combo.
  const TRICKS = {
    rings:   { name: 'O-RINGS', time: 0.45 },
    ghost:   { name: 'GHOST', time: 0.5 },
    tornado: { name: 'TORNADO', time: 0.55 },
    french:  { name: 'FRENCH INHALE', time: 0.6 }
  };
  const TRICK_WINDOW = 2.2;
  Fighter.prototype.tryVapeTrick = function (b) {
    if (!this.onGround || !(this.vapeJuice > 0)) return false;
    const id = b && b.dn ? 'tornado' : b && b.fw ? 'ghost' : b && b.bk ? 'french' : 'rings';
    const now = S.time;
    const chained = this.lastTrick && this.lastTrick !== id && now - (this.lastTrickT || -9) < TRICK_WINDOW;
    this.trickChain = chained ? (this.trickChain || 1) + 1 : 1;
    this.lastTrick = id; this.lastTrickT = now;
    this.vapeJuice--;
    this.stashItem = 'vape'; this.trick = id; this.useT = TRICKS[id].time;
    this.setState('stash'); this.vx = 0;
    const mult = 1 + 0.25 * (this.trickChain - 1), col = '#ff2bd6';
    const F = FLOOR(), mx = this.x + this.facing * 40, my = this.y - 190;
    const push = (o) => S.projs.push(Object.assign({ id: ++S.pid, kind: 'vape', owner: this, shape: 'orb', label: '', color: col,
      x: mx, y: my, vy: 0, ax: 0, t: 0, life: 2.4, dir: this.facing }, o));
    if (id === 'rings') {
      for (let i = 0; i < 3; i++) push({ trick: 'ring', x: mx - this.facing * i * 50, vx: this.facing * (430 + i * 40), w: 54, h: 54, dmg: Math.round(22 * mult), delay: i * 0.12, life: 2.6 });
    } else if (id === 'ghost') {
      push({ trick: 'ghost', vx: this.facing * 980, ax: -this.facing * 2300, w: 64, h: 56, dmg: Math.round(46 * mult), life: 1.1, back: true });
    } else if (id === 'tornado') {
      push({ trick: 'tornado', x: this.x + this.facing * 70, y: F - 90, vx: this.facing * 300, w: 70, h: 180, dmg: Math.round(54 * mult), life: 1.6,
        hit: { knock: -640, lvl: 'low', hs: 0.5, kb: 120 } });
    } else {
      addMeter(this, Math.round(18 * mult));
      popText(this.x, this.y - 300, '+METER', col);
    }
    const label = TRICKS[id].name + (this.trickChain > 1 ? '  x' + this.trickChain : '');
    popText(this.x, this.y - 270, label, col);
    if (this.trickChain >= 3) { // CLOUD CHASER: three different tricks in a row refunds juice and fills meter
      this.vapeJuice++; addMeter(this, 20);
      const g = gg(); if (g && typeof g.announce === 'function') g.announce('CLOUD CHASER!', 'VAPE COMBO x' + this.trickChain, 1.1);
    }
    sfx('special');
    return true;
  };

  Fighter.prototype.sanitize = function () {
    const F = FLOOR();
    if (!isFinite(this.x)) this.x = this.side === 'p' ? 700 : 1300;
    if (!isFinite(this.y)) { this.y = F; this.vy = 0; this.onGround = true; }
    if (!isFinite(this.vx)) this.vx = 0;
    if (!isFinite(this.vy)) this.vy = 0;
    if (!isFinite(this.kbx)) this.kbx = 0;
    if (!isFinite(this.hp)) this.hp = this.maxHp;
    if (!isFinite(this.meter)) this.meter = 0;
    if (!isFinite(this.stateT)) this.stateT = 0;
    if (this.y > F) this.y = F;
  };

  // ================================================================ specials (generic, data-driven)
  Fighter.prototype.specialIndex = function (type) {
    for (let i = 0; i < this.specials.length; i++) if (this.specials[i] && this.specials[i].type === type) return i;
    return -1;
  };
  Fighter.prototype.hasOwn = function (kind) {
    for (let i = 0; i < S.projs.length; i++) { const p = S.projs[i]; if (!p.dead && p.owner === this && p.kind === kind) return true; }
    return false;
  };
  Fighter.prototype.canSpecial = function (i) {
    const d = this.specials[i];
    if (!d) return false;
    switch (d.type) {
      case 'projectile': return this.cdProj <= 0 && !this.hasOwn('proj');
      case 'summon': return this.cdSum <= 0 && !this.hasOwn('summon');
      case 'shield': return this.cdShield <= 0 && this.shieldT <= 0;
      default: return true;
    }
  };
  // ex = hold block while pressing special: costs 34 meter for a stronger, armoured version
  Fighter.prototype.startSpecial = function (i, ex) {
    const base = this.specials[i];
    if (!base || !this.onGround || !this.canSpecial(i)) return false;
    ex = !!ex && fin(this.meter, 0) >= EX_COST;
    const d = ex ? Object.assign({}, base, { dmg: Math.round(fin(base.dmg, 90) * 1.4), speed: fin(base.speed, 620) * 1.25 }) : base;
    if (ex) this.meter -= EX_COST;
    this.setState('special');
    this.sp = { d: d, type: d.type, T: 0, hit: false, fired: false, boxDef: null, params: null, ex: ex,
      armor: ex || (this.boss && (d.type === 'dash' || d.type === 'slam' || d.type === 'uppercut')) };
    this.actId = ++ACT; this.lastConnect = false;
    this.spPose = 'special'; this.spPoseT = 0;
    if (d.type === 'shield') { this.shieldT = ex ? 2.2 : 1.2; this.cdShield = 3.2; this.shieldColor = d.color; this.shieldLabel = d.label; }
    if (d.type === 'uppercut') this.invulnT = Math.max(this.invulnT, ex ? 0.3 : 0.16);
    const title = d.name && d.name.length <= 18 ? d.name.toUpperCase() : d.label;
    burst(this.x + this.facing * 20, this.y - 275, (ex ? 'EX ' : '') + title, ex ? '#ffd34d' : d.color, ex ? 1.05 : 0.9, 1.0);
    sfx(ex ? 'super' : 'special');
    return true;
  };
  Fighter.prototype.doSpecial = function (dt) {
    const s = this.sp;
    if (!s) { this.toIdle(dt); return; }
    s.T = this.stateT;
    if (s.T > 3) { this.endSpecial(); return; } // safety valve
    (SP[s.type] || SP.projectile)(this, s, dt);
  };
  Fighter.prototype.endSpecial = function () { this.sp = null; this.alpha = 1; this.toIdle(0); };

  const SP = {
    projectile(f, s) {
      f.vx = 0; f.spPose = 'special'; f.spPoseT = clamp(s.T / 0.45, 0, 1);
      if (!s.fired && s.T >= 0.2) { s.fired = true; spawnProj(f, s.d); f.cdProj = 1.2; }
      if (s.T >= 0.48) f.endSpecial();
    },
    dash(f, s) {
      const T = s.T;
      if (T < 0.12) { f.vx = 0; f.spPose = 'special'; f.spPoseT = (T / 0.12) * 0.3; return; }
      if (s.stopT == null && T < 0.4) {
        f.vx = f.facing * 1450; f.spPose = 'punch'; f.spPoseT = 0.5; s.dashing = true;
        s.boxDef = [0, -205, 115, 150];
        s.params = { dmg: s.d.dmg, lvl: 'mid', hs: 0.45, bs: 0.22, kb: 380, str: 0.8, color: s.d.color };
        return;
      }
      s.dashing = false; s.boxDef = null; f.vx = 0;
      if (s.stopT == null) s.stopT = 0.4;
      f.spPose = 'punch'; f.spPoseT = clamp(0.6 + (T - s.stopT), 0, 1);
      if (T >= s.stopT + (s.blocked ? 0.42 : s.hit ? 0.22 : 0.3)) f.endSpecial();
    },
    uppercut(f, s) {
      const T = s.T;
      f.spPose = 'heavy';
      if (!s.jumped) {
        f.vx = 0; f.spPoseT = 0.2;
        if (T >= 0.05) { s.jumped = true; f.onGround = false; f.y = FLOOR() - 1; f.vy = -1150; f.vx = f.facing * 140; sfx('whiff'); }
        return;
      }
      if (s.landed) { s.boxDef = null; f.spPoseT = 1; if (s.T - s.landT >= 0.22) f.endSpecial(); return; }
      f.spPoseT = clamp(0.45 + T, 0, 1);
      s.boxDef = (!s.hit && f.vy < 100) ? [0, -270, 95, 240] : null;
      s.params = { dmg: s.d.dmg, lvl: 'mid', hs: 0.5, bs: 0.24, kb: 140, launch: -1100, str: 0.9, color: s.d.color };
    },
    slam(f, s) {
      const T = s.T;
      if (!s.jumped) {
        f.vx = 0; f.spPose = 'crouch'; f.spPoseT = 1;
        if (T >= 0.1) { s.jumped = true; f.onGround = false; f.y = FLOOR() - 1; f.vy = -900; f.vx = f.facing * 300; sfx('jump'); }
        return;
      }
      if (s.landed) { s.boxDef = null; f.spPose = 'crouch'; f.spPoseT = 1; if (T - s.landT >= 0.3) f.endSpecial(); return; }
      if (!s.diving) {
        f.spPose = 'jump'; f.spPoseT = 0.5;
        if (f.vy >= -50 || T > 0.5) { s.diving = true; f.vy = 1900; f.vx = f.facing * 120; }
        return;
      }
      f.spPose = 'air'; f.spPoseT = 0.6;
      s.boxDef = s.hit ? null : [-30, -120, 130, 120];
      s.params = { dmg: Math.round(s.d.dmg * 0.7), lvl: 'overhead', hs: 0.4, bs: 0.2, kb: 200, knock: -380, str: 0.8, color: s.d.color };
    },
    teleport(f, s) {
      const T = s.T, o = f.opp;
      f.vx = 0;
      if (T < 0.2) { f.alpha = 1 - T / 0.2; f.invulnT = Math.max(f.invulnT, 0.05); f.spPose = 'special'; f.spPoseT = (T / 0.2) * 0.5; return; }
      if (!s.moved) {
        s.moved = true;
        puff(f.x, f.y - 110, s.d.color);
        if (o) {
          const side = o.x >= f.x ? 1 : -1;
          let nx = clamp(o.x + side * 95, EDGE, AW() - EDGE);
          if (Math.abs(nx - o.x) < 60) nx = clamp(o.x - side * 95, EDGE, AW() - EDGE); // wall: appear in front
          f.x = nx; f.facing = o.x >= f.x ? 1 : -1;
        }
        f.y = FLOOR(); f.vy = 0; f.onGround = true;
        puff(f.x, f.y - 110, s.d.color); sfx('whiff');
      }
      if (T < 0.28) { f.alpha = (T - 0.2) / 0.08; f.invulnT = Math.max(f.invulnT, 0.02); f.spPose = 'kick'; f.spPoseT = 0.2; return; }
      f.alpha = 1; f.spPose = 'kick'; f.spPoseT = clamp(0.3 + (T - 0.28) * 1.75, 0, 1);
      s.boxDef = (!s.hit && T < 0.38) ? [10, -190, 115, 120] : null;
      s.params = { dmg: s.d.dmg, lvl: 'mid', hs: 0.45, bs: 0.2, kb: 300, str: 0.75, color: s.d.color };
      if (T >= 0.68) f.endSpecial();
    },
    beam(f, s) {
      const T = s.T;
      f.vx = 0; f.spPose = 'special';
      if (T < 0.25) { f.spPoseT = (T / 0.25) * 0.5; return; }
      if (T < 0.85) {
        f.spPoseT = 0.6; s.beamOn = true;
        const tick = Math.floor((T - 0.25) / 0.12);
        if (tick !== s.tick) { s.tick = tick; s.hit = false; }
        s.boxDef = s.hit ? null : [55, -190, 450, 50];
        s.params = { dmg: Math.max(6, Math.round(s.d.dmg / 5)), lvl: 'mid', hs: 0.22, bs: 0.14, kb: 70, str: 0.35, color: s.d.color };
        return;
      }
      s.beamOn = false; s.boxDef = null; f.spPoseT = 0.9;
      if (T >= 1.15) f.endSpecial();
    },
    shield(f, s) {
      f.vx = 0; f.spPose = 'special'; f.spPoseT = clamp(s.T / 0.3, 0, 1);
      if (s.T >= 0.3) f.endSpecial();
    },
    grab(f, s) {
      const T = s.T, o = f.opp;
      if (!s.grabbed) {
        f.vx = 0; f.spPose = 'punch'; f.spPoseT = clamp(T / 0.3, 0, 1);
        if (T >= 0.1 && T < 0.22 && o && canGrab(f, o)) {
          s.grabbed = true; s.gT = T; s.hit = true; f.lastConnect = true;
          o.setState('hit'); o.hitstun = 9; o.heldBy = f; o.vx = 0; o.vy = 0; o.kbx = 0;
          if (o.ctrl instanceof AIController) o.ctrl.onHit();
          spark(o.x - f.facing * 20, o.y - 150, 'hit', s.d.color, false); sfx('hit');
        }
        if (!s.grabbed && T >= 0.62) f.endSpecial();
        return;
      }
      const gt = T - s.gT;
      if (o && o.heldBy === f) { o.x = clamp(f.x + f.facing * 70, EDGE, AW() - EDGE); o.y = FLOOR(); o.onGround = true; o.facing = -f.facing; }
      if (gt < 0.4) { f.spPose = 'heavy'; f.spPoseT = clamp(gt / 0.4, 0, 0.6); }
      else { f.spPose = 'kick'; f.spPoseT = clamp(0.5 + (gt - 0.4) / 0.3, 0, 1); }
      if (!s.thrown && gt >= 0.4) {
        s.thrown = true;
        if (o && o.heldBy === f) {
          o.heldBy = null;
          const r = applyHit(f, o, { dmg: s.d.dmg, lvl: 'unblockable', hs: 0.5, bs: 0.2, kb: 430, knock: -640, str: 0.95,
            unarmorable: true, color: s.d.color }, { x: o.x, y: o.y - 130, dir: f.facing });
          if (r === 'miss' && o.state === 'hit') o.hitstun = Math.min(o.hitstun, o.stateT + 0.15);
        }
      }
      if (s.thrown && gt >= 0.72) f.endSpecial();
    },
    summon(f, s) {
      f.vx = 0; f.spPose = 'special'; f.spPoseT = clamp(s.T / 0.5, 0, 1);
      if (!s.fired && s.T >= 0.3) { s.fired = true; spawnSummon(f, s.d); f.cdSum = 1.5; }
      if (s.T >= 0.6) f.endSpecial();
    }
  };

  const SP_LAND = {
    uppercut(f, s) { s.landed = true; s.landT = s.T; f.vx = 0; s.boxDef = null; sfx('land'); },
    slam(f, s) {
      s.landed = true; s.landT = s.T; f.vx = 0; s.boxDef = null;
      const F = FLOOR(), o = f.opp;
      ring(f.x, F + 2, s.d.color, 250); dust(f.x, F, 10); shake(10); sfx('heavy');
      if (!s.hit && o && o.onGround && Math.abs(o.x - f.x) < 250) {
        const r = applyHit(f, o, { dmg: s.d.dmg, lvl: 'mid', hs: 0.45, bs: 0.22, kb: 260, knock: -420, str: 0.85, color: s.d.color },
          { x: o.x, y: F - 40, dir: o.x >= f.x ? 1 : -1 });
        if (r !== 'miss') { s.hit = true; f.lastConnect = true; }
      }
    }
  };

  function canGrab(f, o) {
    const g = gg();
    return !!g && g.fightPhase === 'fight' && o.hp > 0 && o.onGround && o.invulnT <= 0 && !o.heldBy &&
      !NOHIT[o.state] && o.state !== 'launched' && Math.abs(o.x - f.x) < 135 && (o.x - f.x) * f.facing > -10;
  }

  // ================================================================ super: "Contact High"
  function startSuper(g, f) {
    G = g || G || window.G;
    if (!f || !G || fin(f.meter, 0) < 100 || f.hp <= 0) return false;
    if (S.superOwner && S.superOwner !== f && S.superOwner.state === 'super') return false;
    f.meter = Math.max(0, f.meter - 100);
    f.setState('super');
    f.sup = { phase: 'freeze', T: 0, idx: 0, total: 0, victim: null };
    f.actId = ++ACT; f.lastConnect = false; f.invulnT = Math.max(f.invulnT, 1.0);
    f.supPose = 'super'; f.supPoseT = 0;
    S.superOwner = f; S.freezeT = 0.55; S.dimTarget = 1;
    if (G.cam) G.cam.zoomTarget = 1.25;
    burst(f.x, f.y - 310, f.superDef.name.toUpperCase(), f.superDef.color, 1.15, 1.5);
    S.cutin = { f: f, T: 0, name: f.superDef.name.toUpperCase(), color: f.superDef.color || '#ffd34d' };
    sfx('super'); shake(6);
    return true;
  }
  function endSuperFx() {
    S.dimTarget = 0; S.freezeT = 0; S.superOwner = null;
    const g = gg();
    if (g && g.cam) g.cam.zoomTarget = 1;
  }

  Fighter.prototype.doSuper = function (dt) {
    const s = this.sup;
    if (!s) { this.toIdle(dt); return; }
    s.T += dt;
    this.invulnT = Math.max(this.invulnT, 0.1);
    const o = this.opp, g = gg();
    if (s.phase === 'freeze') { s.phase = 'dash'; s.T = 0; }
    if (s.phase === 'dash') {
      this.supPose = 'punch'; this.supPoseT = 0.45;
      this.vx = this.facing * 1500;
      if (o && g && g.fightPhase === 'fight' && canBeHit(o) && overlap(rectFrom(this, [0, -215, 115, 200]), o.hurtbox())) {
        this.vx = 0;
        const total = 0.3 * o.maxHp;
        if (o.canBlock('mid')) {
          applyHit(this, o, { fixed: total, lvl: 'mid', bs: 0.3, kb: 300, str: 0.6, noMeter: true, color: this.superDef.color },
            { x: o.x - this.facing * 30, y: o.y - 150, dir: this.facing });
          popText(o.x, o.y - 260, 'BLOCKED', '#bfe6ff');
          s.phase = 'whiff'; s.T = 0; endSuperFx();
        } else {
          s.phase = 'hits'; s.T = 0; s.victim = o; s.total = total; s.idx = 0;
          o.setState('hit'); o.hitstun = 9; o.heldBy = this; o.vx = 0; o.vy = 0; o.kbx = 0;
          if (o.ctrl instanceof AIController) o.ctrl.onHit();
          this.lastConnect = true;
        }
      } else if (s.T >= 0.42) {
        s.phase = 'whiff'; s.T = 0; this.vx = 0; endSuperFx();
        popText(this.x, this.y - 260, 'WHIFF', '#cccccc'); sfx('whiff');
      }
      return;
    }
    this.vx = 0;
    if (s.phase === 'hits') {
      const v = s.victim;
      if (!v || v.heldBy !== this) { s.phase = 'end'; s.T = 0; endSuperFx(); return; }
      v.x = clamp(this.x + this.facing * 95, EDGE, AW() - EDGE); v.y = FLOOR(); v.onGround = true; v.facing = -this.facing;
      const times = [0.18, 0.6, 1.02];
      if (s.idx < 3 && s.T >= times[s.idx]) this.superHit(s, v);
      const k = Math.max(0, s.idx - 1);
      this.supPose = ['punch', 'kick', 'heavy'][k];
      this.supPoseT = clamp((s.T - (times[k] - 0.1)) / 0.35, 0, 1);
      if (s.phase === 'hits' && s.idx >= 3 && s.T >= times[2] + 0.4) { s.phase = 'end'; s.T = 0; endSuperFx(); }
      return;
    }
    if (s.phase === 'whiff') { this.supPose = 'punch'; this.supPoseT = clamp(0.5 + s.T, 0, 1); if (s.T >= 0.55) this.toIdle(dt); return; }
    this.supPose = 'heavy'; this.supPoseT = 1;
    if (s.T >= 0.35) this.toIdle(dt);
  };

  Fighter.prototype.superHit = function (s, v) {
    const i = s.idx++;
    const last = i === 2;
    if (last) v.heldBy = null;
    const P = { fixed: s.total / 3, lvl: 'unblockable', str: 1, noMeter: true, unarmorable: true, color: this.superDef.color };
    if (last) { P.launch = -880; P.kb = 900; } else { P.hold = true; P.kb = 0; }
    const r = applyHit(this, v, P, { x: v.x - this.facing * 20, y: v.y - 150, dir: this.facing });
    if (r === 'miss') {
      v.heldBy = null;
      if (v.state === 'hit') v.hitstun = Math.min(v.hitstun, v.stateT + 0.2);
      s.phase = 'end'; s.T = 0; endSuperFx();
      return;
    }
    burst((this.x + v.x) / 2, v.y - 250 - i * 18, this.superDef.lines[i], this.superDef.color, 1.1 + i * 0.15, 0.9);
    shake(10 + i * 5); hitstop(0.1);
    S.slowT = last ? 0.4 : 0.14;
    sfx(last ? 'super' : 'heavy');
  };

  // ================================================================ hit resolution
  function canBeHit(v, P) {
    const otg = !!(P && P.otg && v && v.state === 'down' && !v.otgUsed);
    return !!v && v.hp > 0 && v.invulnT <= 0 && (!NOHIT[v.state] || otg) && !(v.state === 'launched' && v.juggle >= JUGGLE_MAX);
  }

  // returns 'miss' | 'block' | 'armor' | 'hit'
  function applyHit(att, vic, P, at) {
    const g = gg();
    if (!g || g.fightPhase !== 'fight' || !att || !vic) return 'miss';
    if (!canBeHit(vic, P)) return 'miss';
    if (P.otg && vic.state === 'down') { vic.otgUsed = true; popText(vic.x, vic.y - 120, 'OTG!', '#ff9d2e'); }
    at = at || {};
    const dir = at.dir || (vic.x >= att.x ? 1 : -1);
    const sx = at.x != null ? at.x : vic.x - dir * 25, sy = at.y != null ? at.y : vic.y - 140;
    const ma = mods(att), mv = mods(vic);
    let raw = P.fixed != null ? P.fixed : fin(P.dmg, 50) * att.stats.power;
    raw *= att.dmgScale * ma.dmg * mv.taken;
    const str = clamp(fin(P.str, 0.5), 0, 1);

    // ---- shrooms: the hit phases right through you
    if (mv.dodge > 0 && !P.unarmorable && !P.noMeter && P.fixed == null && rnd() < mv.dodge) {
      popText(vic.x, vic.y - 255, 'PHASED!', '#c58bff');
      pushFx({ type: 'ghost', x: vic.x, y: vic.y, f: vic, pose: vic.pose(), facing: vic.facing, t: 0, life: 0.4 });
      vic.kbx = dir * 120;
      sfx('whiff');
      return 'dodge';
    }

    // ---- PARRY: tap block just before the hit lands (supers and throws can't be parried)
    if (P.fixed == null && P.lvl !== 'unblockable' && vic.canParry(P.lvl || 'mid')) {
      vic.setState(vic.isCrouchBlock() ? 'crouch' : 'idle');
      vic.kbx = 0; vic.invulnT = Math.max(vic.invulnT, 0.12); vic.blockTapT = -9;
      addMeter(vic, 10);
      if (Math.abs(att.x - vic.x) < 300 && att !== vic && att.hp > 0 && !att.heldBy) { // staggers a melee attacker
        att.setState('hit'); att.hitstun = 0.45; att.kbx = dir * 160; att.flashT = 0.1; att.combo = 0;
        if (att.ctrl instanceof AIController) att.ctrl.onHit();
      }
      spark(sx, sy, 'block', '#7fe9ff', true); ring(vic.x, FLOOR() + 2, '#7fe9ff', 180);
      popText(vic.x, vic.y - 262, 'PARRY!', '#7fe9ff');
      sfx('parry'); hitstop(0.14); shake(4);
      return 'parry';
    }

    // ---- blocked
    if (P.guardBreak && vic.canBlock(P.lvl || 'mid')) { // full HAYMAKER smashes through a guard
      const gb = Math.max(1, Math.round(raw * 0.25));
      if (vic.hp > 1) { const c = Math.min(gb, vic.hp - 1); vic.hp -= c; vic.taken += c; att.dealt += c; }
      vic.setState('dizzy'); vic.stunT = 0.85; vic.kbx = dir * 380;
      if (vic.ctrl instanceof AIController) vic.ctrl.onHit();
      spark(sx, sy, 'hit', '#ff5a5a', true);
      burst(vic.x, vic.y - 280, 'GUARD BREAK!', '#ff5a5a', 1, 0.9);
      sfx('heavy'); hitstop(0.16); shake(12);
      return 'block';
    }
    if (vic.canBlock(P.lvl || 'mid')) {
      const chip = Math.max(1, Math.round(raw * 0.1));
      if (vic.hp > 1) { const c = Math.min(chip, vic.hp - 1); vic.hp -= c; vic.taken += c; att.dealt += c; } // chip never kills
      vic.lowBlock = vic.isCrouchBlock();
      vic.setState('blockstun'); vic.hitstun = fin(P.bs, 0.16);
      const kb = fin(P.kb, 180) * 0.9 + 80;
      vic.kbx = dir * kb;
      if (nearWall(vic, dir)) att.kbx = -dir * kb * 0.7;
      addMeter(vic, 2);
      spark(sx, sy, 'block', '#bfe6ff', false);
      sfx('block'); hitstop(0.035 + str * 0.03);
      return 'block';
    }

    const scale = P.fixed != null ? Math.max(0.75, comboScale(att.combo)) : comboScale(att.combo);
    // COUNTER HIT: tagging someone during the start-up of their own attack
    const counter = P.fixed == null && att.combo === 0 && (vic.state === 'charge' ||
      (ATK_ST[vic.state] && vic.atk && vic.stateT < vic.atk.d.s) || (vic.state === 'special' && vic.sp && vic.sp.T < 0.18));
    let dmg = Math.max(1, Math.round(raw * scale * (counter ? 1.2 : 1)));

    // ---- armour (boss heavies) / shield special: absorb without flinching (never on a lethal hit)
    const shielded = vic.shieldT > 0, armored = !shielded && vic.hasArmor();
    if ((shielded || armored) && !P.unarmorable) {
      const ad = shielded ? Math.max(1, Math.round(dmg * 0.5)) : dmg;
      if (vic.hp - ad > 0) {
        vic.hp -= ad; vic.taken += ad; att.dealt += ad;
        addMeter(att, 3); addMeter(vic, 3);
        if (armored) vic.armorUsed = vic.actId;
        vic.flashT = 0.12;
        const col = shielded ? vic.shieldColor : '#ffd34d';
        spark(sx, sy, 'block', col, true);
        popText(vic.x, vic.y - 250, shielded ? 'SHIELDED' : 'ARMOR', col);
        sfx('block'); hitstop(0.05); shake(3);
        return 'armor';
      }
    }

    // ---- clean hit
    vic.hp = Math.max(0, vic.hp - dmg); vic.taken += dmg; att.dealt += dmg;
    if (mods(att).steal > 0 && att.hp > 0) att.hp = Math.min(att.maxHp, att.hp + dmg * mods(att).steal);
    att.combo++;
    if (att.combo >= 5 && att.combo % 5 === 0) { // combo milestone callout
      const W5 = ['NICE!', 'BRUTAL!', 'UNREAL!', 'LEGENDARY!', 'ASCENDED!'];
      S.milestone = { n: att.combo, T: 0, word: W5[Math.min(W5.length - 1, att.combo / 5 - 1)], side: att.side };
      if (att.combo >= 10) impact(vic.x, vic.y - 140, 60);
      S.edgeT = 0.35; S.edgeCol = att.combo >= 15 ? '#ff2bd6' : '#ffd34d';
    }
    if ((P.str || 0) >= 0.85 && G && G.cam) { G.cam.zoom = Math.max(G.cam.zoom || 1, (G.cam.zoomTarget || 1) + 0.06 * (P.str || 1)); S.edgeT = Math.max(S.edgeT || 0, 0.22); S.edgeCol = S.edgeCol || '#ffffff'; }
    if (!P.noMeter) { addMeter(att, 6); addMeter(vic, 4); }
    vic.flashT = 0.14;
    if (vic.ctrl instanceof AIController) vic.ctrl.onHit();
    const wasAir = !vic.onGround;
    if (P.spike && !wasAir) P = Object.assign({}, P, { knock: 0 });
    const am = mods(att);
    if (am.kb > 1.01 && !P.hold) { // whippets: everything hits harder, heavy hits send them flying
      P = Object.assign({}, P, { kb: fin(P.kb, 180) * am.kb });
      if (str >= 0.6 && !P.launch && !P.knock && !wasAir) P.knock = -320;
      else if (P.knock) P.knock *= 1.12;
    }
    if (vic.hp <= 0) {
      vic.heldBy = null;
      vic.setState('ko');
      vic.onGround = false; vic.y = Math.min(vic.y, FLOOR() - 1);
      vic.vy = -720; vic.vx = dir * 320; vic.kbx = 0; vic.stunT = 0;
      spark(sx, sy, 'hit', P.color || '#fff3a0', true);
      popText(sx + dir * 20, sy - 50, POW[(rnd() * POW.length) | 0], P.color || '#ffd34d');
      star(sx, sy, P.color || '#ffd34d', 1.3); impact(sx, sy, 110);
      sfx('heavy'); hitstop(0.16); shake(16);
      return 'hit';
    }
    if (P.hold) {
      vic.setState('hit'); vic.hitstun = 9; vic.vx = 0; vic.kbx = 0;
    } else if (P.launch || P.knock || wasAir) {
      const j = vic.state === 'launched' ? vic.juggle : (wasAir ? 1 : 0);
      vic.setState('launched'); vic.juggle = j + 1;
      let vy = P.launch || P.knock || -470;
      if (j > 0) vy *= Math.max(0.45, 1 - 0.14 * j);
      vic.vy = vy; vic.vx = dir * Math.max(90, fin(P.kb, 150) * 0.55);
      vic.onGround = false; vic.y = Math.min(vic.y, FLOOR() - 1); vic.kbx = 0;
      const ad = ATK[att.state];
      if (P.spike && wasAir) {
        // SPIKE: slam them into the floor; the first one per combo ground-bounces
        vic.vy = 1500; vic.vx = dir * 15; vic.gbPending = !vic.gb;
        att.vy = -140; att.vx = dir * 40;
        speedBurst(sx, sy, '#ff9d2e');
      } else if (wasAir && !att.onGround && ad && ad.aerial && !P.launch && !P.knock) {
        // AIR COMBO FLOAT: both fighters hang in the air together so the chain can continue
        const fk = Math.max(0.5, 1 - 0.07 * j);
        att.vy = -400 * fk; vic.vy = -470 * fk; att.vx = dir * 90; vic.vx = dir * 115;
      }
    } else {
      vic.setState('hit'); vic.hitstun = fin(P.hs, 0.3);
      const kb = fin(P.kb, 180) / (vic.sz || 1);
      vic.kbx = dir * kb;
      if (nearWall(vic, dir)) att.kbx = -dir * kb * 0.6;
    }
    if (counter) {
      if (vic.state === 'hit') vic.hitstun += 0.12;
      popText(vic.x, vic.y - 285, 'COUNTER!', '#ff5a5a');
      hitstop(0.08);
    }
    const big = str >= 0.75;
    spark(sx, sy, 'hit', P.color || (big ? '#ffd34d' : '#ffffff'), big);
    if (big) star(sx, sy, P.color || '#ffd34d', str);
    if (str >= 0.95 || P.guardBreak || (counter && big)) impact(sx, sy, 75);
    if (big) popText(sx + dir * 20, sy - 50, POW[(rnd() * POW.length) | 0], P.color || '#ffd34d');
    sfx(big ? 'heavy' : 'hit');
    hitstop(0.04 + 0.08 * str);
    shake(2 + 9 * str);
    return 'hit';
  }

  function resolveMelee(a, v, h, hb) {
    const ix = (Math.max(h.box.x, hb.x) + Math.min(h.box.x + h.box.w, hb.x + hb.w)) / 2;
    const iy = (Math.max(h.box.y, hb.y) + Math.min(h.box.y + h.box.h, hb.y + hb.h)) / 2;
    const dir = v.x > a.x ? 1 : v.x < a.x ? -1 : a.facing;
    const r = applyHit(a, v, h.params, { x: ix, y: iy, dir: dir });
    if (r === 'miss') return;
    if (r === 'dodge' || r === 'parry') { // the swing is spent, but it didn't connect
      if (h.tag === 'atk' && a.atk === h.ref) a.atk.hit = true;
      else if (h.tag === 'sp' && a.sp === h.ref) a.sp.hit = true;
      return;
    }
    a.lastConnect = true;
    if (h.tag === 'atk' && a.atk === h.ref) { a.atk.hit = true; a.atk.connected = true; }
    else if (h.tag === 'sp' && a.sp === h.ref) {
      a.sp.hit = true;
      if (a.sp.type === 'dash' && a.sp.stopT == null) { a.sp.stopT = a.sp.T; a.sp.blocked = r === 'block'; }
    }
  }

  // ================================================================ projectiles & summons
  function spawnProj(f, d) {
    const shape = SHAPES[d.shape] ? d.shape : 'orb';
    const wh = SHAPES[shape], F = FLOOR();
    S.projs.push({ id: ++S.pid, kind: 'proj', owner: f, shape: shape, label: String(d.label || d.name || 'POLICY').toUpperCase(),
      color: d.color || '#39ff6a', x: f.x + f.facing * 85, y: shape === 'wave' ? F - wh[1] / 2 - 4 : f.y - 150,
      vx: f.facing * clamp(fin(d.speed, 620), 250, 1400), vy: 0, w: wh[0], h: wh[1], dmg: fin(d.dmg, 70), t: 0, life: 3.2,
      dir: f.facing });
  }
  function spawnSummon(f, d) {
    const o = f.opp;
    if (!o) return;
    const shape = SHAPES[d.shape] ? d.shape : 'crate';
    const wh = SHAPES[shape], F = FLOOR();
    const tx = clamp(o.x + fin(o.vx, 0) * 0.25, EDGE, AW() - EDGE);
    S.projs.push({ id: ++S.pid, kind: 'summon', owner: f, shape: shape, label: String(d.label || d.name || 'DROP').toUpperCase(),
      color: d.color || '#ffb347', x: tx, y: F - 820, vx: 0, vy: 0, w: Math.min(wh[0], 96), h: wh[1], dmg: fin(d.dmg, 90),
      t: 0, life: 3, dir: f.facing });
  }
  // peyote: a spirit coyote charges across the floor at the opponent
  function spawnSpirit(f) {
    const o = f.opp;
    if (!o) return;
    const dir = o.x >= f.x ? 1 : -1, wh = SHAPES.spirit;
    S.projs.push({ id: ++S.pid, kind: 'spirit', owner: f, shape: 'spirit', label: 'SPIRIT', color: '#ffb347',
      x: f.x - dir * 50, y: FLOOR() - 48, vx: dir * 820, vy: 0, w: wh[0], h: wh[1], dmg: 38, t: 0, life: 2.6, dir: dir });
    sfx('special');
  }
  function projRect(p) { return { x: p.x - p.w / 2, y: p.y - p.h / 2, w: p.w, h: p.h }; }

  function updateProjectiles(dt) {
    const F = FLOOR(), A = AW();
    const list = S.projs;
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      if (p.dead) continue;
      p.t += dt;
      if (p.kind === 'summon') {
        p.vy += 2400 * dt; p.y += p.vy * dt;
        if (p.y + p.h / 2 >= F) { p.dead = true; ring(p.x, F + 2, p.color, 140); dust(p.x, F, 6); shake(5); sfx('land'); }
      } else if (p.kind === 'vape') {
        if (p.delay && p.t < p.delay) continue;
        if (p.ax) { const was = p.vx; p.vx += p.ax * dt; if (p.back && was * p.vx <= 0) { p.returning = true; p.hitDone = false; } }
        p.x += p.vx * dt;
        if (p.trick === 'ring') { p.w += 30 * dt; p.h += 30 * dt; }
        if (p.returning && p.owner && Math.abs(p.x - p.owner.x) < 50) p.dead = true; // the ghost snaps back into your mouth
        if (p.x < -150 || p.x > A + 150 || p.t > p.life) p.dead = true;
      } else {
        p.x += p.vx * dt;
        if (p.x < -150 || p.x > A + 150 || p.t > p.life) p.dead = true;
      }
    }
    // projectile vs projectile clash
    for (let i = 0; i < list.length; i++) {
      const a = list[i];
      if (a.dead || a.kind !== 'proj') continue;
      for (let j = i + 1; j < list.length; j++) {
        const b = list[j];
        if (b.dead || b.kind !== 'proj' || b.owner === a.owner) continue;
        if (overlap(projRect(a), projRect(b))) {
          a.dead = b.dead = true;
          spark((a.x + b.x) / 2, (a.y + b.y) / 2, 'hit', '#ffffff', true);
          popText((a.x + b.x) / 2, (a.y + b.y) / 2 - 50, 'CLASH!', '#ffffff');
          sfx('block');
        }
      }
    }
    // beams erase opposing projectiles
    const g = gg();
    if (g) [g.player, g.enemy].forEach((f) => {
      if (!f || f.state !== 'special' || !f.sp || !f.sp.beamOn) return;
      const br = rectFrom(f, [55, -190, 450, 50]);
      for (let i = 0; i < list.length; i++) {
        const p = list[i];
        if (!p.dead && p.owner !== f && overlap(br, projRect(p))) { p.dead = true; spark(p.x, p.y, 'block', f.sp.d.color, false); }
      }
    });
    // projectile vs fighter
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      if (p.dead || !p.owner || p.ghost || p.hitDone || (p.delay && p.t < p.delay)) continue;
      const v = p.owner.opp;
      if (!v || !canBeHit(v) || !overlap(projRect(p), v.hurtbox())) continue;
      if (v.shieldT > 0 && p.kind === 'proj') { // reflect
        p.owner = v; p.vx = -p.vx * 1.1; p.dir = -p.dir; p.t = 0; p.reflected = true;
        spark(p.x, p.y, 'block', v.shieldColor, true);
        popText(v.x, v.y - 260, 'REFLECT!', v.shieldColor);
        sfx('block');
        continue;
      }
      const P = Object.assign({ dmg: p.dmg, lvl: p.kind === 'summon' ? 'overhead' : 'mid', hs: p.kind === 'vape' ? 0.3 : 0.42, bs: 0.2, kb: p.kind === 'vape' ? 180 : 260,
        knock: p.kind === 'summon' ? -420 : 0, str: 0.65, color: p.color }, p.hit || {});
      const dir = p.kind === 'summon' ? (v.x >= p.x ? 1 : -1) : (p.vx >= 0 ? 1 : -1);
      const r = applyHit(p.owner, v, P, { x: p.x, y: p.y, dir: dir });
      if (r === 'dodge') p.ghost = true; // passes straight through
      else if (r === 'parry') p.dead = true;
      else if (r !== 'miss') {
        p.owner.lastConnect = true;
        if (p.back && !p.returning) p.hitDone = true; // the ghost can tag once going out and once coming back
        else p.dead = true;
      }
    }
    S.projs = list.filter((p) => !p.dead);
  }

  // ================================================================ pushboxes / arena
  function resolvePush(a, b) {
    const A = AW(), minD = PUSH_W * 2;
    const solid = (f) => !f.heldBy && f.state !== 'ko' && f.state !== 'down';
    const close = () => solid(a) && solid(b) && Math.abs(a.y - b.y) < 170;
    if (close()) {
      const d = b.x - a.x;
      if (Math.abs(d) < minD) {
        const s = d > 0 ? 1 : d < 0 ? -1 : (a.facing || 1);
        const push = (minD - Math.abs(d)) / 2;
        a.x -= s * push; b.x += s * push;
      }
    }
    a.x = clamp(a.x, EDGE, A - EDGE); b.x = clamp(b.x, EDGE, A - EDGE);
    if (close() && Math.abs(b.x - a.x) < minD - 0.5) { // one is pinned on a wall: shove the other one out
      const aWall = a.x <= EDGE + 0.5 || a.x >= A - EDGE - 0.5;
      const s = b.x > a.x ? 1 : b.x < a.x ? -1 : (a.x <= EDGE + 1 ? 1 : -1);
      if (aWall) b.x = a.x + s * minD; else a.x = b.x - s * minD;
      a.x = clamp(a.x, EDGE, A - EDGE); b.x = clamp(b.x, EDGE, A - EDGE);
    }
    const d = b.x - a.x;
    if (Math.abs(d) > MAX_APART) {
      const s = d > 0 ? 1 : -1, ex = Math.abs(d) - MAX_APART;
      const aOut = (a.prevX - a.x) * s, bOut = (b.x - b.prevX) * s;
      if (aOut > bOut) a.x += s * ex; else b.x -= s * ex;
    }
  }

  // ================================================================ FX bookkeeping
  function pushFx(o) { S.fx.push(o); if (S.fx.length > 160) S.fx.splice(0, S.fx.length - 160); }
  function spark(x, y, kind, color, big) {
    const rays = [], n = big ? 10 : 7;
    for (let i = 0; i < n; i++) rays.push(rnd() * TAU);
    pushFx({ type: 'spark', x: x, y: y, kind: kind, color: color || '#ffffff', big: !!big, rays: rays, t: 0, life: big ? 0.34 : 0.22 });
  }
  function burst(x, y, text, color, scale, life) {
    pushFx({ type: 'burst', x: x, y: y, text: String(text || ''), color: color || '#ff2bd6', scale: scale || 1,
      rot: (rnd() - 0.5) * 0.22, t: 0, life: life || 1.0 });
  }
  function popText(x, y, text, color) { pushFx({ type: 'pop', x: x, y: y, text: text, color: color || '#ffd34d', rot: (rnd() - 0.5) * 0.4, t: 0, life: 0.6 }); }
  // anime FX: 4-point star flash, radial burst lines, colour afterimages, and an inverted IMPACT FRAME
  function star(x, y, color, k) { pushFx({ type: 'star', x: x, y: y, color: color || '#ffd34d', k: k || 1, rot: (rnd() - 0.5) * 0.5, t: 0, life: 0.3 }); }
  function speedBurst(x, y, color) { pushFx({ type: 'lines', x: x, y: y, color: color || '#ffffff', seed: rnd() * 10, t: 0, life: 0.3 }); }
  function ghost(f) {
    if (!f || typeof window.drawFighter !== 'function') return;
    pushFx({ type: 'ghost', x: f.x, y: f.y, pose: f.pose(), facing: f.facing, sz: f.sz || 1, def: f.def,
      hue: f.side === 'p' || f === (window.G && window.G.player) ? 185 : 330, t: 0, life: 0.26 });
  }
  function afterimage(f, n) { ghost(f); f.ghostT = Math.max(fin(f.ghostT, 0), (n || 3) * 0.05); }
  function impact(x, y, ms) {
    if (window.Combat && window.Combat.impactFrames === false) return;
    const now = performance.now();
    S.impUntil = Math.max(S.impUntil || 0, now + (ms || 80)); S.impX = x; S.impY = y; S.impSeed = rnd() * 10;
  }
  function ring(x, y, color, R) { pushFx({ type: 'ring', x: x, y: y, color: color || '#ffffff', R: R || 240, t: 0, life: 0.42 }); }
  function dust(x, y, n) {
    for (let i = 0; i < n; i++) {
      pushFx({ type: 'dust', x: x + (rnd() - 0.5) * 40, y: y - 4, vx: (rnd() - 0.5) * 220, vy: -40 - rnd() * 90,
        r: 8 + rnd() * 10, t: 0, life: 0.35 + rnd() * 0.25 });
    }
  }
  function puff(x, y, color) {
    const St = window.Stash;
    if (St && typeof St.puff === 'function') { try { St.puff(x, y, 8, color); return; } catch (e) {} }
    for (let i = 0; i < 8; i++) {
      pushFx({ type: 'dust', x: x + (rnd() - 0.5) * 60, y: y + (rnd() - 0.5) * 120, vx: (rnd() - 0.5) * 120, vy: -30 - rnd() * 60,
        r: 12 + rnd() * 12, t: 0, life: 0.45 + rnd() * 0.3 });
    }
  }
  function updateFx(dt) {
    for (let i = 0; i < S.fx.length; i++) {
      const p = S.fx[i];
      p.t += dt;
      if (p.type === 'dust') { p.x += p.vx * dt; p.y += p.vy * dt; p.vx *= 0.92; }
      else if (p.type === 'burst') p.y -= 18 * dt;
      else if (p.type === 'pop') p.y -= 40 * dt;
    }
    S.fx = S.fx.filter((p) => p.t < p.life);
  }

  // ================================================================ AI controller (same interface as Input)
  function mkPlan(steps) { return { steps: steps, i: 0, t: 0, pending: false, pendAct: 0, pendT: 0 }; }

  // difficulty (G.settings.difficulty): level offset for the AI brain, then HP and damage multipliers
  const DIFFICULTY = {
    easy:      { lv: -7, kMax: 0.75, hp: 0.8,  dmg: 0.7 },
    normal:    { lv: 0,  kMax: 1,    hp: 1,    dmg: 1 },
    hard:      { lv: 5,  kMax: 1,    hp: 1.12, dmg: 1.15 },
    nightmare: { lv: 19, kMax: 1.12, hp: 1.3,  dmg: 1.3 }
  };
  function difficulty() { const s = window.G && window.G.settings; return DIFFICULTY[(s && s.difficulty) || 'normal'] || DIFFICULTY.normal; }
  function AIController(f) { this.f = f; this.held = {}; this.press = {}; this.setLevel(f.level); this.reset(); }
  AIController.prototype.setLevel = function (lv) {
    const D = difficulty();
    const k = clamp((lv + D.lv) / 19, 0, D.kMax);
    this.k = k;
    this.reaction = Math.max(0.05, 0.55 - 0.47 * k);       // 0.55s -> 0.08s
    this.blockChance = Math.min(0.95, 0.10 + 0.75 * k);    // 10% -> 85%
    this.aggro = 0.22 + 0.6 * k;           // chance to commit to offence per decision
    this.comboLen = 1 + Math.round(3 * k); // 1 -> 4 step strings
    this.specialRate = 0.12 + 0.55 * k;
    this.antiAir = 0.05 + 0.8 * k;
    this.stashRate = 0.10 + 0.45 * k;
    this.hitConfirm = k >= 0.45;
  };
  AIController.prototype.reset = function () {
    this.held = {}; this.press = {}; this.mem = []; this.plan = null; this.mode = 'neutral'; this.modeT = 0;
    this.thinkT = 0.3; this.blockT = 0; this.blockLow = false; this.lastThreat = -1; this.lastAA = -1; this.lastPunish = -1;
    this.pseen = {}; this.walk = 0; this.wait = 0.4; this.targetX = 0; this.projIncoming = false;
  };
  AIController.prototype.down = function (a) { return !!this.held[a]; };
  AIController.prototype.pressed = function (a) { return !!this.press[a]; };
  AIController.prototype.onHit = function () {
    this.plan = null;
    if (this.mode === 'antiair' || this.mode === 'stash') this.mode = 'neutral';
  };
  AIController.prototype.endPlan = function () { this.plan = null; this.wait = 0.08 + (1 - this.aggro) * 0.7 * rnd(); };

  AIController.prototype.pressStep = function (step, H) {
    const f = this.f;
    switch (step) {
      case 'punch': this.press.punch = 1; return true;
      case 'kick': case 'air': this.press.kick = 1; return true;
      case 'heavy': H.down = 1; this.press.punch = 1; return true;
      case 'sweep': H.down = 1; this.press.kick = 1; return true;
      case 'super': if (f.meter >= 100) { this.press.super = 1; return true; } return false;
      case 'stash': this.press.stash = 1; return true;
      case 'up': this.press.up = 1; return true;
      case 'dpunch': H.down = 1; this.press.punch = 1; return true;
      case 'fpunch': H[f.facing > 0 ? 'right' : 'left'] = 1; this.press.punch = 1; return true;
      case 'fkick': H[f.facing > 0 ? 'right' : 'left'] = 1; this.press.kick = 1; return true;
      case 'sp0': case 'sp1': {
        const i = step === 'sp1' ? 1 : 0;
        if (!f.canSpecial(i)) return false;
        if (i === 1) H.down = 1; else H.down = 0;
        this.press.special = 1; return true;
      }
    }
    return false;
  };

  AIController.prototype.followUp = function () {
    const f = this.f, pref = ['dash', 'uppercut', 'teleport', 'beam', 'projectile', 'slam'];
    for (let j = 0; j < pref.length; j++) {
      const i = f.specialIndex(pref[j]);
      if (i >= 0 && f.canSpecial(i)) return 'sp' + i;
    }
    return null;
  };
  AIController.prototype.pickCombo = function () {
    const f = this.f, k = this.k, L = this.comboLen, r = rnd();
    let steps;
    // stronger opponents go for the new routes: launcher > super jump > air chain, spike, rush string
    if (L >= 3 && rnd() < 0.12 + 0.4 * k) {
      const q = rnd();
      if (rnd() < 0.35) return rnd() < 0.5 ? ['punch', 'punch', 'punch', 'punch'] : ['kick', 'kick', 'kick', 'up', 'punch', 'kick'];
      return q < 0.4 ? ['heavy', 'up', 'punch', 'punch', 'kick', 'kick']
        : q < 0.7 ? ['heavy', 'up', 'punch', 'punch', 'dpunch']
        : ['fpunch', 'fpunch', 'fkick'];
    }
    if (r < 0.5) steps = ['punch', 'punch', 'kick'].slice(0, Math.max(1, Math.min(3, L)));
    else if (r < 0.68) steps = L >= 2 ? ['punch', 'heavy'] : ['punch'];
    else if (r < 0.84) steps = ['kick'];
    else if (r < 0.93) steps = ['sweep'];
    else steps = ['heavy'];
    if (L >= 3 && steps[steps.length - 1] !== 'sweep' && rnd() < 0.35 + 0.45 * k) { const fu = this.followUp(); if (fu) steps.push(fu); }
    if (f.meter >= 100 && steps[steps.length - 1] !== 'sweep' && rnd() < 0.2 + 0.6 * k) steps.push('super');
    return steps;
  };

  // returns true while the plan owns this frame
  AIController.prototype.runPlan = function (H, dt) {
    const f = this.f, P = this.plan;
    P.t += dt;
    if (P.t > 2) { this.endPlan(); return false; }
    if (VICTIM[f.state] || f.state === 'blockstun' || f.state === 'wakeup') { this.plan = null; return false; }
    if (P.pending) {
      if (f.actId !== P.pendAct || f.state === 'stash') P.pending = false;
      else { P.pendT += dt; if (P.pendT > 0.3) { this.endPlan(); return false; } return true; }
    }
    if (P.i >= P.steps.length) { if (f.canAct()) { this.endPlan(); return false; } return true; }
    const step = P.steps[P.i];
    let go = false;
    if (P.i === 0) go = f.canAct();
    else if (f.state === 'jump' && f.inputOn) go = f.stateT > 0.13 && !f.airUsed && (!f.opp || Math.abs(f.opp.y - f.y) < 150); // air combo: wait to rise to them
    else if (f.atk && ATK_ST[f.state] && f.atk.connected && f.stateT >= f.atk.d.s) go = true; // cancel window
    else if (f.canAct()) {
      if (!this.hitConfirm || f.lastConnect) go = true;
      else { this.endPlan(); return false; } // high levels hit-confirm: stop a string that whiffed/was blocked
    }
    if (!go) return true;
    P.i++;
    if (this.pressStep(step, H)) { P.pending = true; P.pendAct = f.actId; P.pendT = 0; }
    return true;
  };

  AIController.prototype.think = function (dt, on) {
    const f = this.f, o = f.opp;
    const H = {};
    this.held = H; this.press = {};
    if (!on || !o || f.hp <= 0) { this.plan = null; this.blockT = 0; this.mode = 'neutral'; return; }
    const now = S.time, F = FLOOR(), k = this.k;
    // delayed perception: we act on what the opponent was doing `reaction` seconds ago
    this.mem.push({ t: now, x: o.x, y: o.y, onGround: o.onGround, actId: o.actId, jumpId: o.jumpId,
      threat: o.isThreat(), lvl: o.threatLevel(), recov: o.inWhiffRecovery() });
    while (this.mem.length > 1 && this.mem[1].t <= now - this.reaction) this.mem.shift();
    if (this.mem.length > 150) this.mem.splice(0, this.mem.length - 150);
    const s = this.mem[0];
    const dx = o.x - f.x, dist = Math.abs(dx), dir = dx >= 0 ? 1 : -1;
    const FWD = dir > 0 ? 'right' : 'left', BACK = dir > 0 ? 'left' : 'right';
    this.blockT -= dt; this.modeT -= dt; this.thinkT -= dt; this.wait -= dt;
    if (this.mode !== 'neutral' && this.modeT <= 0) this.mode = 'neutral';
    const free = f.canAct();

    // 1. melee threats -> block (right height with skill) or evade throws
    if (s.threat && s.actId !== this.lastThreat && dist < 340) {
      this.lastThreat = s.actId;
      if (s.lvl === 'unblockable') {
        if (rnd() < k * 0.7) { this.mode = 'evade'; this.modeT = 0.4; this.plan = null; }
      } else if (rnd() < this.blockChance) {
        this.blockT = 0.28 + rnd() * 0.25;
        const right = rnd() < 0.35 + 0.65 * k;
        this.blockLow = s.lvl === 'low' ? right : (s.lvl === 'overhead' ? (!right && rnd() < 0.3) : false);
        if (this.plan && this.plan.i === 0) this.plan = null;
      }
    }
    // 2. projectiles / summons
    this.projIncoming = false;
    for (let i = 0; i < S.projs.length; i++) {
      const p = S.projs[i];
      if (p.dead || p.owner === f) continue;
      const pd = Math.abs(p.x - f.x);
      const toward = p.kind === 'summon' ? pd < 150 : ((p.vx > 0 && p.x < f.x) || (p.vx < 0 && p.x > f.x));
      if (!toward || pd > 500) continue;
      this.projIncoming = true;
      const seen = this.pseen[p.id];
      if (seen === undefined) { this.pseen[p.id] = now; continue; }
      if (seen < 0 || now - seen < this.reaction) continue;
      this.pseen[p.id] = -1;
      if (rnd() >= this.blockChance) continue;
      const si = f.specialIndex('shield');
      if (p.kind === 'proj' && si >= 0 && free && f.canSpecial(si) && rnd() < 0.3 + 0.5 * k) this.plan = mkPlan(['sp' + si]);
      else if (p.kind === 'proj' && free && k > 0.4 && pd > 200 && rnd() < 0.35) { H.up = 1; H[FWD] = 1; return; }
      else if (p.kind === 'summon') { this.mode = 'evade'; this.modeT = 0.55; }
      else { this.blockT = Math.max(this.blockT, Math.min(0.9, pd / Math.max(200, Math.abs(p.vx)) + 0.2)); this.blockLow = false; }
    }
    if (Object.keys(this.pseen).length > 40) this.pseen = {};
    // 3. punish whiffed moves
    if (free && s.recov && dist < 210 && s.actId !== this.lastPunish && !this.plan) {
      this.lastPunish = s.actId;
      if (rnd() < 0.1 + 0.8 * k) { this.plan = mkPlan(f.meter >= 100 && rnd() < k ? ['super'] : this.pickCombo()); this.blockT = 0; }
    }
    // 4. anti-air
    if (!s.onGround && s.jumpId !== this.lastAA && dist < 320) {
      this.lastAA = s.jumpId;
      if (rnd() < this.antiAir) { this.mode = 'antiair'; this.modeT = 0.8; }
    }
    // 5. hold block
    if (this.blockT > 0 && (free || f.state === 'blockstun')) {
      if (!o.isThreat() && !this.projIncoming && rnd() < k * 0.25) this.blockT = 0; // good players drop guard to punish
      else { H.block = 1; if (this.blockLow) H.down = 1; return; }
    }
    // 6. anti-air execution
    if (this.mode === 'antiair') {
      if (o.onGround) this.mode = 'neutral';
      else {
        if (free && dist < 150 && o.y < F - 30) {
          const up = f.specialIndex('uppercut');
          this.plan = null;
          this.pressStep((up >= 0 && k > 0.45 && rnd() < 0.6) ? 'sp' + up : 'heavy', H);
          this.mode = 'neutral';
        } else if (free && dist < 70) H[BACK] = 1;
        return;
      }
    }
    // 7. evade (back off from throws / falling objects)
    if (this.mode === 'evade') { if (free) H[BACK] = 1; return; }
    // 8. execute a combo / special plan
    if (this.plan && this.runPlan(H, dt)) return;
    // 9. jump-in follow-up
    if (f.state === 'jump') {
      if (!f.airUsed && f.vy > -150 && dist < 175) this.press.kick = 1;
      return;
    }
    if (!free) return;
    // 10. decisions
    if (this.thinkT <= 0) {
      this.thinkT = 0.09 + this.reaction * 0.5 + rnd() * 0.12;
      this.decide(dist, dir, H, FWD, BACK);
      if (H.up) return;
      if (this.plan) { this.runPlan(H, 0); return; }
    }
    // 11. movement
    let w = 0;
    if (this.mode === 'stash') {
      const ddx = this.targetX - f.x;
      if (Math.abs(ddx) < 30) { this.press.stash = 1; this.mode = 'neutral'; this.wait = 0.4; }
      else w = ddx > 0 ? 1 : -1;
      if (dist < 140 && o.isThreat()) this.mode = 'neutral';
    } else if (this.mode === 'cool') w = -dir;
    else w = this.walk * dir;
    if (w > 0) H.right = 1; else if (w < 0) H.left = 1;
  };

  AIController.prototype.decide = function (dist, dir, H, FWD, BACK) {
    const f = this.f, o = f.opp, k = this.k;
    const style = PREF[f.def.style] ? f.def.style : 'balanced';
    const pref = PREF[style];
    const St = window.Stash;
    // high management: back off when nearly greened out; otherwise sometimes go for stash pickups
    if (fin(f.high, 0) > 80) { if (this.mode !== 'cool') { this.mode = 'cool'; this.modeT = 1 + rnd(); } }
    else if (St && typeof St.nearest === 'function' && fin(f.high, 0) < 60) {
      let n = null;
      try { n = St.nearest(f); } catch (e) { n = null; }
      if (this.mode === 'stash') { if (n && isFinite(n.x)) this.targetX = n.x; else this.mode = 'neutral'; }
      else if (this.mode === 'neutral' && n && isFinite(n.x) && Math.abs(n.x - f.x) < 650 &&
        rnd() < this.stashRate * 0.5 && (dist > 230 || rnd() < 0.2)) { this.mode = 'stash'; this.modeT = 2.4; this.targetX = n.x; }
    }
    if (this.mode === 'stash' || this.mode === 'cool') { this.walk = 0; return; }
    // spacing intent (relative: +1 toward opponent)
    if (dist > pref[1]) this.walk = 1;
    else if (dist < pref[0]) this.walk = -1;
    else this.walk = rnd() < 0.35 ? 1 : (rnd() < 0.3 ? -1 : 0);
    if (rnd() < (1 - k) * 0.35) this.walk = 0; // low levels dawdle
    if (this.wait > 0 || NOHIT[o.state] || o.hp <= 0) return;
    const sr = this.specialRate * (style === 'zoner' ? 1.6 : 1);
    const go = (steps) => { this.plan = mkPlan(steps); };
    let i;
    if (f.meter >= 100 && dist < 260 && o.onGround && rnd() < 0.25 * (1 - k) + 0.05) return go(['super']);
    if ((i = f.specialIndex('projectile')) >= 0 && dist > 300 && f.canSpecial(i) && rnd() < sr * 0.75) return go(['sp' + i]);
    if ((i = f.specialIndex('summon')) >= 0 && dist > 220 && f.canSpecial(i) && rnd() < sr * 0.5) return go(['sp' + i]);
    if ((i = f.specialIndex('beam')) >= 0 && dist > 150 && dist < 450 && rnd() < sr * 0.3) return go(['sp' + i]);
    if ((i = f.specialIndex('teleport')) >= 0 && dist > 260 && rnd() < sr * 0.18) return go(['sp' + i]);
    if ((i = f.specialIndex('dash')) >= 0 && dist > 170 && dist < 420 && rnd() < sr * 0.3) return go(['sp' + i]);
    if ((i = f.specialIndex('slam')) >= 0 && dist > 140 && dist < 320 && rnd() < sr * 0.25) return go(['sp' + i]);
    if ((i = f.specialIndex('grab')) >= 0 && dist < 125 && rnd() < (style === 'grappler' ? 0.4 : 0.15) + 0.3 * k) return go(['sp' + i]);
    if ((i = f.specialIndex('shield')) >= 0 && f.canSpecial(i) && dist < 300 && rnd() < sr * 0.08) return go(['sp' + i]);
    if (o.state === 'down' && !o.otgUsed && dist < 190 && rnd() < 0.2 + 0.5 * k) return go(['sweep', 'up', 'punch', 'kick']); // floor pound
    if (dist < 150 && rnd() < this.aggro) return go(this.pickCombo());
    if (dist < 195 && rnd() < this.aggro * 0.5) return go([rnd() < 0.55 ? 'kick' : 'sweep']);
    if (style !== 'zoner' && dist > 220 && dist < 400 && rnd() < this.aggro * 0.2) { H.up = 1; H[FWD] = 1; return; }
    if (style === 'zoner' && dist < 170 && rnd() < 0.25) { H.up = 1; H[BACK] = 1; }
  };

  // ================================================================ main update / reset
  function update(dt, g) {
    G = g || window.G;
    if (!G) return;
    const p = G.player, e = G.enemy;
    if (!p || !e) return;
    dt = fin(dt, 0); if (dt < 0) dt = 0; if (dt > 0.05) dt = 0.05;
    const rdt = clamp(fin(G.dt, dt), 0, 0.05); // real (unscaled) time
    p.opp = e; e.opp = p;
    S.time += dt;
    S.dim += (S.dimTarget - S.dim) * Math.min(1, rdt * 10);
    // brief slow-mo flashes from super hits (never fight core's KO slow-mo)
    if (S.slowT > 0) {
      S.slowT -= rdt;
      if (G.fightPhase === 'fight') G.slowmo = S.slowT > 0 ? 0.4 : 1;
      if (S.slowT < 0) S.slowT = 0;
    }
    if (S.superOwner && S.superOwner.state !== 'super') endSuperFx();
    // super freeze: only the caster animates
    if (S.freezeT > 0) {
      S.freezeT -= rdt;
      const o = S.superOwner;
      if (o) { o.supPose = 'super'; o.supPoseT = clamp(0.55 - S.freezeT, 0, 0.55) / 0.55; }
      updateFx(rdt * 0.5);
      return;
    }
    const fs = [p, e];
    const on = !!G.controlsEnabled;
    // acid bends time: whoever is NOT tripping moves through it slower
    const mp = mods(p), me = mods(e);
    const fdt = [dt * me.foe * mp.self, dt * mp.foe * me.self]; // lean slows its user too
    for (let i = 0; i < 2; i++) { fs[i].prevX = fs[i].x; fs[i].readInput(on, fdt[i]); }
    for (let i = 0; i < 2; i++) fs[i].step(fdt[i]);
    resolvePush(p, e);
    for (let i = 0; i < 2; i++) fs[i].autoFace();
    // melee hit detection: gather first so simultaneous hits trade
    const hits = [];
    for (let i = 0; i < 2; i++) {
      const f = fs[i], h = f.getHit();
      if (h && f.opp) { const hb = f.opp.hurtbox(); if (overlap(h.box, hb)) hits.push([f, f.opp, h, hb]); }
    }
    for (let i = 0; i < hits.length; i++) resolveMelee(hits[i][0], hits[i][1], hits[i][2], hits[i][3]);
    updateProjectiles(dt);
    updateFx(dt);
    for (let i = 0; i < 2; i++) {
      const f = fs[i];
      if (!VICTIM[f.state]) { f.opp.combo = 0; f.otgUsed = false; } // victim recovered -> attacker's combo ends
      f.sanitize();
    }
  }

  function resetRound(g) {
    G = g || window.G;
    S.cutin = null; S.milestone = null; S.edgeT = 0;
    S.projs = []; S.fx = []; S.freezeT = 0; S.superOwner = null; S.dim = 0; S.dimTarget = 0; S.slowT = 0;
    if (!G) return;
    const p = G.player, e = G.enemy;
    if (p) p.reset();
    if (e) e.reset();
    if (p && e) { p.opp = e; e.opp = p; }
    if (G.cam) G.cam.zoomTarget = 1;
  }

  // ================================================================ drawing helpers
  function label(ctx, text, x, y, size, fill, stroke, maxW) {
    if (!text) return;
    let s = size;
    ctx.font = s + 'px ' + FD();
    const w = ctx.measureText(text).width;
    if (maxW && w > maxW) { s = Math.max(8, Math.floor(s * maxW / w)); ctx.font = s + 'px ' + FD(); }
    ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    if (stroke) { ctx.lineJoin = 'round'; ctx.lineWidth = Math.max(2, s * 0.28); ctx.strokeStyle = stroke; ctx.strokeText(text, x, y); }
    ctx.fillStyle = fill; ctx.fillText(text, x, y);
  }
  function rr(ctx, x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r); ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r); ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }
  function starPath(ctx, cx, cy, rx, ry, n, inner, rot) {
    ctx.beginPath();
    for (let i = 0; i < n * 2; i++) {
      const a = rot + (i / (n * 2)) * TAU;
      const m = i % 2 === 0 ? 1 : inner;
      const px = cx + Math.cos(a) * rx * m, py = cy + Math.sin(a) * ry * m;
      if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
    }
    ctx.closePath();
  }

  function drawShadow(ctx, f) {
    const F = FLOOR();
    const h = Math.max(0, F - f.y);
    const s = clamp(1 - h / 520, 0.35, 1);
    const lying = (f.state === 'ko' || f.state === 'down' || f.state === 'greenout') && f.onGround;
    const k = f.sz || 1;
    ctx.fillStyle = 'rgba(0,0,0,' + (0.42 * s * clamp(f.alpha, 0.2, 1)).toFixed(3) + ')';
    ctx.beginPath();
    ctx.ellipse(f.x, F + 3, (lying ? 110 : 62 * s) * k, 13 * s * k, 0, 0, TAU);
    ctx.fill();
  }

  function fallbackFighter(ctx, f, pose, opts) {
    const c = (f.def.flag && f.def.flag[0]) || (f.side === 'p' ? '#1f6feb' : '#c0392b');
    const c2 = (f.def.flag && f.def.flag[1]) || '#dddddd';
    ctx.save();
    ctx.globalAlpha = clamp(opts.alpha, 0, 1);
    ctx.translate(f.x, f.y);
    ctx.scale(f.facing, 1);
    const n = pose.name;
    if (n === 'ko' || n === 'greenout' || n === 'sit') {
      ctx.fillStyle = c; ctx.fillRect(-90, -38, 150, 34);
      ctx.fillStyle = '#e8c4a0'; ctx.beginPath(); ctx.arc(80, -24, 22, 0, TAU); ctx.fill();
    } else {
      const crouch = n === 'crouch' || n === 'crouchBlock' || n === 'crouchPunch';
      const h = crouch ? 150 : 225;
      ctx.fillStyle = '#222'; ctx.fillRect(-26, -95 * (h / 225), 20, 95 * (h / 225)); ctx.fillRect(6, -95 * (h / 225), 20, 95 * (h / 225));
      ctx.fillStyle = c; ctx.fillRect(-34, -h + 52, 68, h - 52 - 90 * (h / 225) + 10);
      ctx.fillStyle = c2; ctx.fillRect(-6, -h + 54, 12, 40);
      ctx.fillStyle = '#e8c4a0'; ctx.beginPath(); ctx.arc(0, -h + 28, 26, 0, TAU); ctx.fill();
      ctx.strokeStyle = c; ctx.lineWidth = 14; ctx.lineCap = 'round';
      const atk = n === 'punch' || n === 'heavy' || n === 'special' || n === 'super';
      ctx.beginPath(); ctx.moveTo(10, -h + 70);
      if (atk) ctx.lineTo(n === 'heavy' ? 60 : 90, n === 'heavy' ? -h + 10 : -h + 72); else ctx.lineTo(22, -h + 130);
      ctx.stroke();
      if (n === 'kick' || n === 'air') { ctx.strokeStyle = '#222'; ctx.beginPath(); ctx.moveTo(10, -80); ctx.lineTo(100, -120); ctx.stroke(); }
    }
    if (opts.flash > 0) { ctx.globalAlpha = opts.flash * 0.7; ctx.fillStyle = '#fff'; ctx.fillRect(-45, -230, 90, 230); }
    ctx.restore();
    ctx.save();
    label(ctx, String(f.def.short || f.def.name || '?'), f.x, f.y - 250, 14, '#fff', '#111', 160);
    ctx.restore();
  }

  // ---- anime FX drawing
  // slash arcs [start angle, end angle, radius, centre height] in facing space (0 = straight ahead, + = down)
  const SLASH = { kick: [-0.9, 0.5, 125, 130], roundhouse: [-1.9, 0.8, 150, 140], axe: [-2.0, 0.3, 140, 150],
    sweep: [0.2, 1.3, 150, 40], air: [-0.2, 1.3, 120, 90], airspin: [-3.0, 3.0, 145, 120], spike: [-1.3, 1.9, 150, 120],
    rushfin: [-1.4, 0.7, 170, 140], slide: [0.6, 1.2, 140, 40], dive: [0.4, 1.3, 120, 70],
    tornado: [1.2, -5.0, 150, 150], lowrise: [1.3, -1.3, 140, 80], moonsault: [1.4, -2.6, 140, 150], stomp: [-1.4, 1.2, 110, 70] };
  const THRUST = { shoulder: 1, flurry: 1, punch: 1, fpunch: 1, fpunch2: 1, bpunch: 1, airp: 1, airp2: 1, haymaker: 1, heavy: 1 };
  function fxColor(f) { return (f.superDef && f.superDef.color) || '#7fe9ff'; }
  function drawSlash(ctx, f) {
    const a = f.atk;
    if (!a || !ATK_ST[f.state] || a.name !== f.state) return;
    const d = a.d, T = f.stateT;
    if (T < d.s || T > d.s + d.a + 0.09) return;
    const p = clamp((T - d.s) / (d.a + 0.09), 0, 1), k = f.sz || 1, col = fxColor(f);
    ctx.save();
    if (SLASH[f.state]) {
      const S0 = SLASH[f.state], cx = f.x + f.facing * 18 * k, cy = f.y - S0[3] * k, R = S0[2] * k;
      const head = S0[0] + (S0[1] - S0[0]) * Math.min(1, p * 1.7), tail = S0[0] + (S0[1] - S0[0]) * Math.max(0, p * 1.7 - 0.75);
      const fade = 1 - Math.max(0, p - 0.55) / 0.45, N = 14;
      ctx.lineCap = 'round';
      for (let i = 0; i < N; i++) {
        const u0 = tail + (head - tail) * (i / N), u1 = tail + (head - tail) * ((i + 1) / N), w = (i + 1) / N;
        const pt = (u) => [cx + f.facing * Math.cos(u) * R, cy + Math.sin(u) * R];
        const A = pt(u0), B = pt(u1);
        ctx.globalAlpha = fade * w * 0.55; ctx.strokeStyle = col; ctx.lineWidth = 22 * w * k;
        ctx.beginPath(); ctx.moveTo(A[0], A[1]); ctx.lineTo(B[0], B[1]); ctx.stroke();
        ctx.globalAlpha = fade * w * 0.95; ctx.strokeStyle = '#ffffff'; ctx.lineWidth = 7 * w * k;
        ctx.beginPath(); ctx.moveTo(A[0], A[1]); ctx.lineTo(B[0], B[1]); ctx.stroke();
      }
    } else if (THRUST[f.state]) {
      const h = f.getHit && f.getHit();
      const bx = h ? h.box.x + (f.facing > 0 ? h.box.w : 0) : f.x + f.facing * 110 * k;
      const by = h ? h.box.y + h.box.h / 2 : f.y - 170 * k;
      const up = f.state === 'heavy';
      const fade = 1 - p;
      ctx.lineCap = 'round';
      for (let i = 0; i < 4; i++) {
        const fl = f.state === 'flurry', off = (fl ? (Math.random() - 0.5) * 70 : (i - 1.5) * 13) * k, len = (60 + (i % 2) * 40) * k * (up ? 0.9 : 1);
        ctx.globalAlpha = fade * (i % 2 ? 0.5 : 0.85); ctx.strokeStyle = i % 2 ? col : '#ffffff'; ctx.lineWidth = (i % 2 ? 5 : 3) * k;
        ctx.beginPath();
        if (up) { ctx.moveTo(bx - f.facing * 20 + off, by + 30); ctx.lineTo(bx - f.facing * 20 + off, by + 30 + len); }
        else { ctx.moveTo(bx - f.facing * 18, by + off); ctx.lineTo(bx - f.facing * (18 + len), by + off); }
        ctx.stroke();
      }
    }
    ctx.restore();
  }
  // full meter: a flickering power aura (anime "powered up" look)
  function drawPowerAura(ctx, f) {
    if (fin(f.meter, 0) < 100 || f.state === 'super' || f.hp <= 0 || NOHIT[f.state]) return;
    const k = f.sz || 1, t = S.time, col = fxColor(f), cx = f.x, base = f.y;
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';
    const gr = ctx.createRadialGradient(cx, base - 110 * k, 10, cx, base - 110 * k, 150 * k);
    gr.addColorStop(0, col); gr.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.globalAlpha = 0.16 + 0.05 * Math.sin(t * 13); ctx.fillStyle = gr;
    ctx.beginPath(); ctx.ellipse(cx, base - 110 * k, 105 * k, 150 * k, 0, 0, TAU); ctx.fill();
    for (let i = 0; i < 9; i++) {
      const ph = (t * 2.2 + i * 0.37) % 1, x = cx + Math.sin(i * 2.4 + t * 3) * 62 * k, h = (70 + (i % 3) * 30) * k;
      const y = base - 10 - ph * 210 * k;
      ctx.globalAlpha = 0.35 * (1 - ph); ctx.fillStyle = i % 3 ? col : '#ffffff';
      ctx.beginPath(); ctx.moveTo(x - 9 * k, y); ctx.quadraticCurveTo(x, y - h, x + 9 * k, y); ctx.closePath(); ctx.fill();
    }
    ctx.restore();
  }
  function drawGhost(ctx, x) {
    const a = 1 - x.t / x.life;
    ctx.save();
    try {
      ctx.filter = 'sepia(1) hue-rotate(' + (x.hue - 50) + 'deg) saturate(4) brightness(1.25)';
      window.drawFighter(ctx, x.def, x.pose, x.x, x.y, x.sz, x.facing, { alpha: 0.42 * a, flash: 0.35 });
    } catch (e) {}
    ctx.restore();
  }
  function drawStar(ctx, x) {
    const p = x.t / x.life, e = 1 - Math.pow(1 - p, 3), R = (60 + 150 * e) * x.k, a = 1 - p;
    ctx.save(); ctx.translate(x.x, x.y); ctx.rotate(x.rot);
    ctx.globalAlpha = a;
    for (let i = 0; i < 8; i++) {
      const ang = i * Math.PI / 4, L = i % 2 ? R * 0.55 : R * 1.25, w = (i % 2 ? 6 : 11) * (1 - p * 0.7) * x.k;
      ctx.fillStyle = i % 2 ? x.color : '#ffffff';
      ctx.beginPath();
      ctx.moveTo(Math.cos(ang) * L, Math.sin(ang) * L);
      ctx.lineTo(Math.cos(ang + Math.PI / 2) * w, Math.sin(ang + Math.PI / 2) * w);
      ctx.lineTo(Math.cos(ang - Math.PI / 2) * w, Math.sin(ang - Math.PI / 2) * w);
      ctx.closePath(); ctx.fill();
    }
    ctx.globalAlpha = a * 0.8; ctx.strokeStyle = x.color; ctx.lineWidth = 4 * (1 - p);
    ctx.beginPath(); ctx.arc(0, 0, R * 0.8, 0, TAU); ctx.stroke();
    ctx.restore();
  }
  function drawLines(ctx, x) {
    const p = x.t / x.life, a = 1 - p;
    ctx.save(); ctx.translate(x.x, x.y); ctx.lineCap = 'round';
    for (let i = 0; i < 18; i++) {
      const ang = i / 18 * TAU + x.seed, r0 = 40 + 160 * p + ((i * 37) % 30), r1 = r0 + 60 + ((i * 53) % 70);
      ctx.globalAlpha = a * (i % 3 ? 0.55 : 0.9); ctx.strokeStyle = i % 3 ? x.color : '#ffffff'; ctx.lineWidth = i % 3 ? 3 : 5;
      ctx.beginPath(); ctx.moveTo(Math.cos(ang) * r0, Math.sin(ang) * r0); ctx.lineTo(Math.cos(ang) * r1, Math.sin(ang) * r1); ctx.stroke();
    }
    ctx.restore();
  }
  // IMPACT FRAME: invert the world for a few frames with focus lines rushing at the hit
  function drawImpact(ctx, g) {
    if (!(S.impUntil > performance.now())) return;
    const cx = g.cam ? g.cam.x : 0, W = g.W || 1280, H = g.H || 720;
    ctx.save();
    ctx.globalCompositeOperation = 'difference'; ctx.fillStyle = '#ffffff';
    ctx.fillRect(cx - 50, -200, W + 100, H + 400);
    ctx.globalCompositeOperation = 'source-over'; ctx.fillStyle = '#000000';
    const R = Math.hypot(W, H);
    for (let i = 0; i < 30; i++) {
      const ang = i / 30 * TAU + S.impSeed, w = 0.018 + ((i * 29) % 7) * 0.004, r0 = 150 + ((i * 41) % 90);
      ctx.beginPath();
      ctx.moveTo(S.impX + Math.cos(ang) * r0, S.impY + Math.sin(ang) * r0);
      ctx.lineTo(S.impX + Math.cos(ang - w) * R, S.impY + Math.sin(ang - w) * R);
      ctx.lineTo(S.impX + Math.cos(ang + w) * R, S.impY + Math.sin(ang + w) * R);
      ctx.closePath(); ctx.fill();
    }
    ctx.restore();
  }

  function drawAura(ctx, f) {
    if (f.state !== 'super' || !f.sup || !(S.freezeT > 0 || f.sup.phase === 'dash') || S.superOwner !== f) return;
    const c = f.superDef.color, cx = f.x, cy = f.y - 120;
    const R = 170 + Math.sin(S.time * 30) * 10;
    ctx.save();
    const gr = ctx.createRadialGradient(cx, cy, 10, cx, cy, R);
    gr.addColorStop(0, c); gr.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.globalAlpha = 0.6; ctx.fillStyle = gr;
    ctx.beginPath(); ctx.arc(cx, cy, R, 0, TAU); ctx.fill();
    ctx.globalAlpha = 0.8; ctx.strokeStyle = c; ctx.lineWidth = 3;
    const rot = (window.G ? window.G.t : 0) * 3;
    for (let i = 0; i < 14; i++) {
      const a = rot + (i / 14) * TAU;
      ctx.beginPath();
      ctx.moveTo(cx + Math.cos(a) * R * 0.55, cy + Math.sin(a) * R * 0.55);
      ctx.lineTo(cx + Math.cos(a) * R * 1.05, cy + Math.sin(a) * R * 1.05);
      ctx.stroke();
    }
    ctx.restore();
  }

  function drawSpeedLines(ctx, f) {
    if (fin(f.sjT, 0) > 0 || (f.state === 'launched' && f.vy < -800)) { // vertical streaks under a super jump / big launch
      ctx.save(); ctx.strokeStyle = f.state === 'launched' ? '#ffffff' : fxColor(f); ctx.lineCap = 'round';
      for (let i = 0; i < 7; i++) {
        const x = f.x + (i - 3) * 22 + ((i * 13) % 9), len = 60 + ((i * 41) % 70);
        ctx.globalAlpha = 0.3 + 0.12 * (i % 3); ctx.lineWidth = 2 + (i % 2) * 2;
        ctx.beginPath(); ctx.moveTo(x, f.y + 10 + (i % 3) * 14); ctx.lineTo(x, f.y + 10 + len); ctx.stroke();
      }
      ctx.restore();
    }
    const moving = f.state === 'dash' || f.state === 'airdash' || f.state === 'shoulder' || f.state === 'rushfin' || f.state === 'slide' || f.state === 'fpunch2';
    const dashing = moving || (f.state === 'special' && f.sp && f.sp.dashing) || (f.state === 'super' && f.sup && f.sup.phase === 'dash' && S.freezeT <= 0);
    if (!dashing) return;
    const c = moving ? (f.state === 'airdash' ? '#bfe6ff' : fxColor(f)) : f.state === 'super' ? f.superDef.color : f.sp.d.color;
    ctx.save();
    ctx.strokeStyle = c; ctx.lineCap = 'round';
    for (let i = 0; i < 6; i++) {
      const y = f.y - 30 - i * 34 - ((i * 37) % 11);
      const len = 70 + ((i * 53) % 60);
      ctx.globalAlpha = 0.25 + 0.1 * (i % 3);
      ctx.lineWidth = 3 + (i % 2) * 2;
      ctx.beginPath(); ctx.moveTo(f.x - f.facing * 40, y); ctx.lineTo(f.x - f.facing * (40 + len), y); ctx.stroke();
    }
    ctx.restore();
  }

  function drawShield(ctx, f) {
    if (f.shieldT <= 0) return;
    const c = f.shieldColor || '#7fd4ff';
    const a = Math.min(1, f.shieldT / 0.25);
    const wob = Math.sin(S.time * 18) * 4;
    ctx.save();
    ctx.globalAlpha = 0.16 * a; ctx.fillStyle = c;
    ctx.beginPath(); ctx.ellipse(f.x, f.y - 115, 88 + wob, 136 - wob, 0, 0, TAU); ctx.fill();
    ctx.globalAlpha = 0.85 * a; ctx.strokeStyle = c; ctx.lineWidth = 4; ctx.stroke();
    ctx.globalAlpha = 0.5 * a; ctx.strokeStyle = '#ffffff'; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.ellipse(f.x, f.y - 115, 70 + wob, 118 - wob, 0, -2.4, -1.4); ctx.stroke();
    ctx.globalAlpha = a;
    label(ctx, f.shieldLabel, f.x, f.y - 262, 13, '#ffffff', '#111', 160);
    ctx.restore();
  }

  function drawArmor(ctx, f) {
    if (!f.hasArmor()) return;
    ctx.save();
    ctx.globalAlpha = 0.45 + 0.35 * Math.sin(S.time * 40);
    ctx.strokeStyle = '#ffd34d'; ctx.lineWidth = 5;
    ctx.beginPath(); ctx.ellipse(f.x, f.y - 112, 62, 125, 0, 0, TAU); ctx.stroke();
    ctx.restore();
  }

  function drawBeam(ctx, f) {
    const s = f.sp;
    if (f.state !== 'special' || !s || s.type !== 'beam') return;
    const T = s.T, c = s.d.color, dir = f.facing;
    const hx = f.x + dir * 55, hy = f.y - 165;
    ctx.save();
    if (T < 0.25) {
      const r = 6 + 22 * (T / 0.25);
      ctx.globalAlpha = 0.85; ctx.fillStyle = c; ctx.beginPath(); ctx.arc(hx, hy, r, 0, TAU); ctx.fill();
      ctx.fillStyle = '#ffffff'; ctx.beginPath(); ctx.arc(hx, hy, r * 0.45, 0, TAU); ctx.fill();
    } else if (T < 0.95) {
      const grow = clamp((T - 0.25) / 0.07, 0, 1), fade = T > 0.85 ? clamp(1 - (T - 0.85) / 0.1, 0, 1) : 1;
      const L = 450 * grow, x0 = dir > 0 ? hx : hx - L;
      const fl = 1 + Math.sin(S.time * 60) * 0.12;
      ctx.globalAlpha = 0.35 * fade; ctx.fillStyle = c; ctx.fillRect(x0, hy - 30 * fl, L, 60 * fl);
      ctx.globalAlpha = 0.9 * fade; ctx.fillRect(x0, hy - 16 * fl, L, 32 * fl);
      ctx.fillStyle = '#ffffff'; ctx.fillRect(x0, hy - 5, L, 10);
      ctx.fillStyle = c; ctx.beginPath(); ctx.arc(hx + dir * L, hy, 22 * fl, 0, TAU); ctx.fill();
      ctx.globalAlpha = fade;
      label(ctx, s.d.label, hx + dir * L * 0.5, hy, 18, '#ffffff', '#111', Math.max(40, L - 40));
    }
    ctx.restore();
  }

  // ---------------------------------------------------------------- projectile art (centred at 0,0)
  const SHAPE_DRAW = {
    orb(ctx, p) {
      const c = p.color, t = p.t, r = 22 + Math.sin(t * 22) * 2;
      const gr = ctx.createRadialGradient(0, 0, 2, 0, 0, r * 1.7);
      gr.addColorStop(0, '#ffffff'); gr.addColorStop(0.3, c); gr.addColorStop(1, 'rgba(0,0,0,0)');
      ctx.fillStyle = gr; ctx.beginPath(); ctx.arc(0, 0, r * 1.7, 0, TAU); ctx.fill();
      ctx.strokeStyle = 'rgba(255,255,255,0.75)'; ctx.lineWidth = 2;
      ctx.beginPath(); ctx.arc(0, 0, r, t * 8, t * 8 + 4); ctx.stroke();
      label(ctx, p.label, 0, 1, 13, '#ffffff', '#111', 90);
    },
    doc(ctx, p) {
      const c = p.color;
      ctx.save();
      ctx.rotate(Math.sin(p.t * 9) * 0.22);
      ctx.fillStyle = '#f6f4ec';
      ctx.beginPath(); ctx.moveTo(-22, -29); ctx.lineTo(12, -29); ctx.lineTo(22, -19); ctx.lineTo(22, 29); ctx.lineTo(-22, 29); ctx.closePath();
      ctx.fill(); ctx.strokeStyle = '#222'; ctx.lineWidth = 2; ctx.stroke();
      ctx.fillStyle = '#d8d4c4'; ctx.beginPath(); ctx.moveTo(12, -29); ctx.lineTo(12, -19); ctx.lineTo(22, -19); ctx.closePath(); ctx.fill();
      ctx.fillStyle = c; ctx.fillRect(-18, -25, 28, 8);
      ctx.strokeStyle = '#9a9a9a'; ctx.lineWidth = 2;
      for (let y = -8; y <= 16; y += 8) { ctx.beginPath(); ctx.moveTo(-16, y); ctx.lineTo(16, y); ctx.stroke(); }
      ctx.fillStyle = c; ctx.beginPath(); ctx.arc(11, 21, 5, 0, TAU); ctx.fill();
      label(ctx, p.label, 0, 3, 12, c, '#ffffff', 84);
      ctx.restore();
    },
    coin(ctx, p) {
      const sq = Math.max(0.12, Math.abs(Math.cos(p.t * 13)));
      ctx.save(); ctx.scale(sq, 1);
      ctx.fillStyle = '#f2c230'; ctx.beginPath(); ctx.arc(0, 0, 22, 0, TAU); ctx.fill();
      ctx.lineWidth = 4; ctx.strokeStyle = p.color; ctx.stroke();
      ctx.fillStyle = '#c9971a'; ctx.beginPath(); ctx.arc(0, 0, 13, 0, TAU); ctx.fill();
      ctx.restore();
      label(ctx, p.label, 0, -36, 13, '#ffe680', '#111', 110);
    },
    bus(ctx, p) {
      const c = p.color;
      ctx.save(); ctx.scale(p.dir || 1, 1);
      rr(ctx, -64, -28, 128, 50, 8); ctx.fillStyle = c; ctx.fill(); ctx.strokeStyle = '#111'; ctx.lineWidth = 2; ctx.stroke();
      ctx.fillStyle = 'rgba(0,0,0,0.25)'; ctx.fillRect(-62, -27, 124, 6);
      ctx.fillStyle = '#bfe6ff';
      for (let i = 0; i < 5; i++) ctx.fillRect(-56 + i * 21, -18, 15, 13);
      ctx.fillRect(51, -18, 10, 22);
      ctx.fillStyle = '#111'; ctx.beginPath(); ctx.arc(-38, 23, 10, 0, TAU); ctx.arc(38, 23, 10, 0, TAU); ctx.fill();
      ctx.fillStyle = '#888'; ctx.beginPath(); ctx.arc(-38, 23, 4, 0, TAU); ctx.arc(38, 23, 4, 0, TAU); ctx.fill();
      ctx.fillStyle = '#fff6a0'; ctx.fillRect(60, 8, 4, 7);
      ctx.restore();
      label(ctx, p.label, 0, 7, 14, '#ffffff', '#111', 116);
    },
    rocket(ctx, p) {
      const c = p.color, fl = 16 + Math.random() * 14;
      ctx.save(); ctx.scale(p.dir || 1, 1);
      ctx.fillStyle = '#ffb347'; ctx.beginPath(); ctx.moveTo(-40, -10); ctx.lineTo(-40 - fl, 0); ctx.lineTo(-40, 10); ctx.closePath(); ctx.fill();
      ctx.fillStyle = '#fff6a0'; ctx.beginPath(); ctx.moveTo(-40, -5); ctx.lineTo(-40 - fl * 0.55, 0); ctx.lineTo(-40, 5); ctx.closePath(); ctx.fill();
      ctx.fillStyle = c;
      ctx.beginPath(); ctx.moveTo(-36, -13); ctx.lineTo(-52, -24); ctx.lineTo(-24, -13); ctx.closePath(); ctx.fill();
      ctx.beginPath(); ctx.moveTo(-36, 13); ctx.lineTo(-52, 24); ctx.lineTo(-24, 13); ctx.closePath(); ctx.fill();
      rr(ctx, -40, -14, 74, 28, 10); ctx.fillStyle = '#e8e8ee'; ctx.fill(); ctx.strokeStyle = '#222'; ctx.lineWidth = 2; ctx.stroke();
      ctx.fillStyle = c; ctx.fillRect(-32, -13, 10, 26);
      ctx.beginPath(); ctx.moveTo(32, -13); ctx.quadraticCurveTo(60, 0, 32, 13); ctx.closePath(); ctx.fill();
      ctx.restore();
      label(ctx, p.label, 2, 1, 12, '#111', '#ffffff', 56);
    },
    card(ctx, p) {
      const c = p.color;
      ctx.save();
      ctx.rotate(Math.sin(p.t * 7) * 0.45);
      rr(ctx, -21, -29, 42, 58, 6); ctx.fillStyle = '#ffffff'; ctx.fill(); ctx.strokeStyle = c; ctx.lineWidth = 3; ctx.stroke();
      ctx.fillStyle = c;
      ctx.beginPath(); ctx.moveTo(0, -15); ctx.lineTo(11, 0); ctx.lineTo(0, 15); ctx.lineTo(-11, 0); ctx.closePath(); ctx.fill();
      ctx.beginPath(); ctx.arc(-13, -21, 3, 0, TAU); ctx.arc(13, 21, 3, 0, TAU); ctx.fill();
      label(ctx, p.label, 0, 1, 12, '#ffffff', '#111', 90);
      ctx.restore();
    },
    wave(ctx, p) {
      const c = p.color, t = p.t;
      ctx.save(); ctx.scale(p.dir || 1, 1);
      ctx.globalAlpha = 0.35; ctx.fillStyle = c;
      ctx.beginPath(); ctx.ellipse(0, 0, 22, 56, 0, -Math.PI / 2, Math.PI / 2); ctx.ellipse(-10, 0, 12, 48, 0, Math.PI / 2, -Math.PI / 2, true); ctx.closePath(); ctx.fill();
      for (let i = 0; i < 3; i++) {
        ctx.globalAlpha = 0.8 - i * 0.22; ctx.strokeStyle = i === 0 ? '#ffffff' : c; ctx.lineWidth = 10 - i * 2;
        ctx.beginPath(); ctx.ellipse(-i * 12, 0, 18 + Math.sin(t * 20 + i) * 3, 54, 0, -Math.PI / 2, Math.PI / 2); ctx.stroke();
      }
      ctx.restore();
      label(ctx, p.label, 0, -68, 13, '#ffffff', '#111', 120);
    },
    // peyote spirit coyote: a glowing ghost running low along the floor
    spirit(ctx, p) {
      const t = p.t, run = Math.sin(t * 26);
      ctx.save();
      ctx.scale(p.dir || 1, 1);
      const gr = ctx.createRadialGradient(0, 0, 4, 0, 0, 90);
      gr.addColorStop(0, 'rgba(255,214,150,0.55)'); gr.addColorStop(1, 'rgba(255,140,60,0)');
      ctx.fillStyle = gr; ctx.beginPath(); ctx.ellipse(0, 0, 90, 50, 0, 0, TAU); ctx.fill();
      for (let i = 1; i <= 3; i++) { // spirit wake
        ctx.globalAlpha = 0.25 / i; ctx.fillStyle = '#7fffd4';
        ctx.beginPath(); ctx.ellipse(-40 - i * 22, -4 + Math.sin(t * 9 + i) * 5, 26 - i * 5, 12 - i * 2, 0, 0, TAU); ctx.fill();
      }
      ctx.globalAlpha = 0.9;
      const body = ctx.createLinearGradient(-50, 0, 50, 0);
      body.addColorStop(0, 'rgba(127,255,212,0.85)'); body.addColorStop(1, 'rgba(255,179,71,0.95)');
      ctx.fillStyle = body; ctx.strokeStyle = 'rgba(255,255,255,0.85)'; ctx.lineWidth = 2;
      ctx.beginPath(); // tail
      ctx.moveTo(-40, -6); ctx.quadraticCurveTo(-72, -26 + run * 4, -78, -2); ctx.quadraticCurveTo(-60, -4, -40, 4); ctx.closePath();
      ctx.fill(); ctx.stroke();
      ctx.beginPath(); ctx.ellipse(-2, -2, 44, 17, -0.05, 0, TAU); ctx.fill(); ctx.stroke(); // body
      ctx.beginPath(); // head + snout + ears
      ctx.moveTo(30, -10); ctx.lineTo(42, -34); ctx.lineTo(48, -18); ctx.lineTo(56, -32); ctx.lineTo(60, -14);
      ctx.lineTo(82, -6); ctx.lineTo(60, 4); ctx.quadraticCurveTo(40, 8, 30, 4); ctx.closePath();
      ctx.fill(); ctx.stroke();
      ctx.lineWidth = 6; ctx.lineCap = 'round'; ctx.strokeStyle = 'rgba(255,200,120,0.95)';
      const legs = [[-28, 1], [-14, -1], [14, 1], [28, -1]];
      for (let i = 0; i < 4; i++) {
        const sw = run * legs[i][1] * 14;
        ctx.beginPath(); ctx.moveTo(legs[i][0], 10); ctx.lineTo(legs[i][0] + sw, 30); ctx.stroke();
      }
      ctx.fillStyle = '#ffffff'; ctx.beginPath(); ctx.arc(56, -10, 3, 0, TAU); ctx.fill(); // eye
      ctx.restore();
    },
    crate(ctx, p) {
      ctx.save();
      ctx.rotate(p.t * (p.kind === 'summon' ? 1.5 : 3) * (p.dir || 1));
      ctx.fillStyle = '#9a6a35'; ctx.fillRect(-30, -30, 60, 60);
      ctx.strokeStyle = '#6e4a22'; ctx.lineWidth = 5;
      ctx.beginPath(); ctx.moveTo(-27, -27); ctx.lineTo(27, 27); ctx.moveTo(27, -27); ctx.lineTo(-27, 27); ctx.stroke();
      ctx.strokeStyle = '#5a3a18'; ctx.lineWidth = 4; ctx.strokeRect(-30, -30, 60, 60);
      label(ctx, p.label, 0, 1, 12, p.color, '#111', 64);
      ctx.restore();
    }
  };

  // vape-trick clouds: rings, a ghost ball and a floor tornado
  function drawVapeProj(ctx, p) {
    if (p.delay && p.t < p.delay) return;
    const fade = clamp((p.life - p.t) / 0.4, 0, 1), T = S.time;
    ctx.save(); ctx.translate(p.x, p.y); ctx.globalAlpha = fade;
    if (p.trick === 'ring') {
      const r = p.w / 2;
      ctx.lineWidth = 9; ctx.strokeStyle = 'rgba(245,235,255,0.85)';
      ctx.beginPath(); ctx.ellipse(0, 0, r * 0.45, r, 0, 0, TAU); ctx.stroke();
      ctx.lineWidth = 3; ctx.strokeStyle = 'rgba(255,43,214,0.6)'; ctx.stroke();
    } else if (p.trick === 'ghost') {
      for (let i = 0; i < 7; i++) {
        const a = i * 0.9 + T * 3, rr2 = 10 + (i % 3) * 6;
        ctx.fillStyle = i % 2 ? 'rgba(240,228,250,0.75)' : 'rgba(255,255,255,0.8)';
        ctx.beginPath(); ctx.arc(Math.cos(a) * 12, Math.sin(a) * 10, rr2 + 8, 0, TAU); ctx.fill();
      }
      ctx.fillStyle = 'rgba(255,43,214,0.35)'; ctx.beginPath(); ctx.arc(0, 0, 18, 0, TAU); ctx.fill();
    } else if (p.trick === 'tornado') {
      for (let i = 0; i < 9; i++) {
        const y = 80 - i * 20, w = 14 + i * 5, sw = Math.sin(T * 14 + i * 0.8) * (6 + i);
        ctx.fillStyle = 'rgba(240,228,250,' + (0.45 + 0.04 * i).toFixed(2) + ')';
        ctx.beginPath(); ctx.ellipse(sw, y, w, 9, 0, 0, TAU); ctx.fill();
      }
      ctx.strokeStyle = 'rgba(255,43,214,0.5)'; ctx.lineWidth = 3;
      ctx.beginPath(); for (let i = 0; i <= 20; i++) { const y = 90 - i * 9, x = Math.sin(T * 18 + i * 0.7) * (8 + i * 2); if (i) ctx.lineTo(x, y); else ctx.moveTo(x, y); } ctx.stroke();
    }
    ctx.restore();
  }

  function drawProj(ctx, p) {
    if (p.kind === 'vape') { drawVapeProj(ctx, p); return; }
    ctx.save();
    ctx.translate(p.x, p.y);
    const dir = p.kind === 'proj' ? (p.vx >= 0 ? 1 : -1) : 1;
    if (p.kind === 'proj') {
      ctx.globalAlpha = 0.22; ctx.fillStyle = p.color;
      for (let i = 1; i <= 3; i++) { ctx.beginPath(); ctx.ellipse(-dir * i * 18, 0, p.w * 0.35 / i + 4, p.h * 0.3 / i + 3, 0, 0, TAU); ctx.fill(); }
      ctx.globalAlpha = 1;
    }
    (SHAPE_DRAW[p.shape] || SHAPE_DRAW.orb)(ctx, p);
    ctx.restore();
  }

  function drawSummonMark(ctx, p) {
    const F = FLOOR();
    const prog = clamp((p.y - (F - 820)) / 820, 0, 1);
    ctx.save();
    ctx.globalAlpha = 0.3 + 0.25 * Math.sin(S.time * 30);
    ctx.fillStyle = p.color;
    ctx.beginPath(); ctx.ellipse(p.x, F + 2, 30 + 30 * prog, 8 + 4 * prog, 0, 0, TAU); ctx.fill();
    ctx.globalAlpha = 0.9;
    label(ctx, '!', p.x, F - 22, 22, p.color, '#111');
    ctx.restore();
  }

  // ---------------------------------------------------------------- FX art
  function drawSpark(ctx, s) {
    const p = s.t / s.life;
    ctx.save();
    ctx.translate(s.x, s.y);
    ctx.globalAlpha = clamp(1 - p, 0, 1);
    if (s.kind === 'block') {
      ctx.strokeStyle = s.color; ctx.lineWidth = 5 * (1 - p) + 1;
      ctx.beginPath(); ctx.arc(0, 0, (s.big ? 26 : 16) + 44 * p, 0, TAU); ctx.stroke();
      ctx.fillStyle = '#ffffff'; ctx.beginPath(); ctx.arc(0, 0, 8 * (1 - p), 0, TAU); ctx.fill();
    } else {
      const R = (s.big ? 78 : 46) * (0.35 + 0.9 * Math.min(1, p * 2.2));
      ctx.strokeStyle = s.color; ctx.lineWidth = s.big ? 5 : 3; ctx.lineCap = 'round';
      for (let i = 0; i < s.rays.length; i++) {
        const a = s.rays[i], r0 = R * 0.45, r1 = R * (1.1 + 0.3 * Math.sin(a * 5));
        ctx.beginPath(); ctx.moveTo(Math.cos(a) * r0, Math.sin(a) * r0); ctx.lineTo(Math.cos(a) * r1, Math.sin(a) * r1); ctx.stroke();
      }
      starPath(ctx, 0, 0, R * 0.62, R * 0.62, s.big ? 10 : 8, 0.45, s.rays[0] || 0);
      ctx.fillStyle = s.color; ctx.fill();
      starPath(ctx, 0, 0, R * 0.32, R * 0.32, 8, 0.5, 0.3);
      ctx.fillStyle = '#ffffff'; ctx.fill();
    }
    ctx.restore();
  }

  function drawBurst(ctx, b, g) {
    const p = b.t / b.life;
    const s = p < 0.1 ? (p / 0.1) * 1.25 : p < 0.2 ? 1.25 - ((p - 0.1) / 0.1) * 0.25 : 1;
    const a = p > 0.75 ? 1 - (p - 0.75) / 0.25 : 1;
    const size = Math.round(28 * b.scale);
    ctx.save();
    ctx.font = size + 'px ' + FD();
    const tw = ctx.measureText(b.text).width;
    const rx = tw / 2 + size * 0.9, ry = size * 1.15;
    let x = b.x;
    if (g && g.cam) x = clamp(x, g.cam.x + rx + 10, g.cam.x + (g.W || 1280) - rx - 10);
    ctx.globalAlpha = clamp(a, 0, 1);
    ctx.translate(x, b.y);
    ctx.rotate(b.rot);
    ctx.scale(Math.max(0.01, s), Math.max(0.01, s));
    starPath(ctx, 5, 6, rx, ry, 18, 0.78, 0); ctx.fillStyle = 'rgba(0,0,0,0.55)'; ctx.fill();
    starPath(ctx, 0, 0, rx, ry, 18, 0.78, 0); ctx.fillStyle = b.color; ctx.fill();
    ctx.lineWidth = 4; ctx.strokeStyle = '#111'; ctx.stroke();
    starPath(ctx, 0, 0, rx * 0.86, ry * 0.8, 18, 0.85, 0.17); ctx.fillStyle = 'rgba(255,255,255,0.22)'; ctx.fill();
    label(ctx, b.text, 0, 1, size, '#ffffff', '#111');
    ctx.restore();
  }

  function drawPop(ctx, s) {
    const p = s.t / s.life;
    const sc = p < 0.15 ? 0.5 + (p / 0.15) * 0.7 : 1.2 - (p - 0.15) * 0.3;
    ctx.save();
    ctx.globalAlpha = clamp(p > 0.7 ? 1 - (p - 0.7) / 0.3 : 1, 0, 1);
    ctx.translate(s.x, s.y); ctx.rotate(s.rot); ctx.scale(sc, sc);
    label(ctx, s.text, 0, 0, 24, s.color, '#111');
    ctx.restore();
  }

  function drawRing(ctx, r) {
    const p = r.t / r.life, R = 20 + r.R * p;
    ctx.save();
    ctx.globalAlpha = clamp(1 - p, 0, 1);
    ctx.strokeStyle = r.color; ctx.lineWidth = 8 * (1 - p) + 2;
    ctx.beginPath(); ctx.ellipse(r.x, r.y, R, R * 0.16, 0, 0, TAU); ctx.stroke();
    ctx.restore();
  }

  function drawDust(ctx, d) {
    const p = d.t / d.life;
    ctx.fillStyle = 'rgba(205,210,214,' + (0.5 * (1 - p)).toFixed(3) + ')';
    ctx.beginPath(); ctx.arc(d.x, d.y, d.r * (1 + p), 0, TAU); ctx.fill();
  }

  // drug buff FX drawn under the fighter
  function drawBuffFx(ctx, f) {
    const t = S.time, k = f.sz || 1;
    // acid: rainbow afterimages
    if (f.trail && f.trail.length > 3 && typeof window.drawFighter === 'function') {
      for (let i = 0; i < f.trail.length - 2; i += 3) {
        const tr = f.trail[i];
        ctx.save();
        try {
          ctx.filter = 'hue-rotate(' + (((t * 240) + i * 40) % 360 | 0) + 'deg) saturate(2.2)';
          window.drawFighter(ctx, f.def, tr.pose, tr.x, tr.y, tr.sz || 1, tr.facing, { alpha: 0.12 + i * 0.012, flash: 0.5 });
        } catch (e) {}
        ctx.restore();
      }
    }
    // shrooms: drifting purple spores and a breathing glow
    if (hasBuff(f, 'shrooms')) {
      ctx.save();
      const R = 95 * k + Math.sin(t * 3) * 10;
      const gr = ctx.createRadialGradient(f.x, f.y - 115 * k, 10, f.x, f.y - 115 * k, R * 1.4);
      gr.addColorStop(0, 'rgba(197,139,255,0.22)'); gr.addColorStop(1, 'rgba(197,139,255,0)');
      ctx.fillStyle = gr; ctx.beginPath(); ctx.arc(f.x, f.y - 115 * k, R * 1.4, 0, TAU); ctx.fill();
      for (let i = 0; i < 7; i++) {
        const a = t * (0.6 + i * 0.13) + i * 2.1;
        ctx.globalAlpha = 0.55 + 0.35 * Math.sin(t * 4 + i);
        ctx.fillStyle = i % 2 ? '#c58bff' : '#7fffd4';
        ctx.beginPath(); ctx.arc(f.x + Math.cos(a) * 70 * k, f.y - 120 * k + Math.sin(a * 1.3) * 100 * k, 4 + (i % 3), 0, TAU); ctx.fill();
      }
      ctx.restore();
    }
    // Snoop's Fattiest Fatty: green power ring at the feet
    if (hasBuff(f, 'fatty')) {
      ctx.save();
      ctx.globalAlpha = 0.5 + 0.3 * Math.sin(t * 8);
      ctx.strokeStyle = '#39ff6a'; ctx.lineWidth = 4;
      ctx.beginPath(); ctx.ellipse(f.x, FLOOR() + 3, 80 * k, 15 * k, 0, 0, TAU); ctx.stroke();
      ctx.restore();
    }
    // adderall: a tight orange focus ring
    if (hasBuff(f, 'adderall')) {
      ctx.save();
      ctx.globalAlpha = 0.35; ctx.strokeStyle = '#ff8c1a'; ctx.lineWidth = 2; ctx.setLineDash([10, 8]);
      ctx.lineDashOffset = -t * 40;
      ctx.beginPath(); ctx.ellipse(f.x, FLOOR() + 3, 58 * k, 10 * k, 0, 0, TAU); ctx.stroke();
      ctx.restore();
    }
  }

  // HAYMAKER wind-up glow at the fist
  function drawCharge(ctx, f) {
    if (f.state !== 'charge') return;
    const c = clamp(f.chargeT / CHARGE_MAX, 0, 1), k = f.sz || 1;
    const hx = f.x + f.facing * 30 * k, hy = f.y - 170 * k;
    const R = (18 + 40 * c) * (1 + Math.sin(S.time * 40) * 0.06);
    ctx.save();
    const gr = ctx.createRadialGradient(hx, hy, 2, hx, hy, R);
    gr.addColorStop(0, '#ffffff'); gr.addColorStop(0.35, c >= 1 ? '#ff5a5a' : '#ffb347'); gr.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.globalAlpha = 0.85; ctx.fillStyle = gr; ctx.beginPath(); ctx.arc(hx, hy, R, 0, TAU); ctx.fill();
    ctx.restore();
  }

  function drawFighterFull(ctx, f) {
    drawPowerAura(ctx, f);
    drawAura(ctx, f);
    drawSpeedLines(ctx, f);
    drawBuffFx(ctx, f);
    const pose = f.pose();
    const opts = {
      flash: clamp(f.flashT / 0.14, 0, 1),
      alpha: clamp(fin(f.alpha, 1), 0, 1) * (hasBuff(f, 'shrooms') ? 0.82 + 0.12 * Math.sin(S.time * 5) : 1),
      green: f.state === 'greenout' ? 1 : clamp((fin(f.high, 0) - 50) / 50, 0, 1) * 0.22,
      item: f.stashItem || undefined,
      trick: f.state === 'stash' && f.trick ? f.trick : undefined,
      shadow: false
    };
    // finisher transforms: f.fx = {sx, sy, rot, dx, dy, filter, alpha, clipY} (squash, melt, inflate, sink...)
    const X = f.fx;
    if (X) opts.alpha *= clamp(fin(X.alpha, 1), 0, 1);
    if (opts.alpha > 0.02) {
      if (typeof window.drawFighter === 'function') {
        ctx.save();
        if (X) {
          if (X.clipY != null) { ctx.beginPath(); ctx.rect(f.x - 600, -2000, 1200, 2000 + X.clipY); ctx.clip(); }
          ctx.translate(f.x + fin(X.dx, 0), f.y + fin(X.dy, 0));
          if (X.rot) ctx.rotate(X.rot);
          ctx.scale(fin(X.sx, 1), fin(X.sy, 1));
          ctx.translate(-f.x, -f.y);
          if (X.filter) ctx.filter = X.filter;
        }
        try { window.drawFighter(ctx, f.def, pose, f.x, f.y, f.sz || 1, f.facing, opts); }
        catch (err) {
          if (!S.dfErr) { S.dfErr = 1; console.error('[drawFighter]', err); }
          ctx.restore(); ctx.save();
          fallbackFighter(ctx, f, pose, opts);
        }
        ctx.restore();
      } else fallbackFighter(ctx, f, pose, opts);
    }
    drawSlash(ctx, f);
    drawCharge(ctx, f);
    drawArmor(ctx, f);
    drawShield(ctx, f);
  }

  function drawDebug(ctx, g) {
    [g.player, g.enemy].forEach((f) => {
      if (!f) return;
      const hb = f.hurtbox();
      ctx.strokeStyle = 'rgba(57,255,106,0.9)'; ctx.lineWidth = 2; ctx.strokeRect(hb.x, hb.y, hb.w, hb.h);
      const h = f.getHit();
      if (h) { ctx.fillStyle = 'rgba(255,40,60,0.35)'; ctx.fillRect(h.box.x, h.box.y, h.box.w, h.box.h); }
      ctx.fillStyle = '#fff'; ctx.font = '12px monospace'; ctx.textAlign = 'center';
      ctx.fillText(f.state + ' ' + f.stateT.toFixed(2) + (f.isAI && f.ctrl ? ' [' + f.ctrl.mode + ']' : ''), f.x, f.y + 20);
    });
    S.projs.forEach((p) => { const r = projRect(p); ctx.strokeStyle = 'rgba(255,40,60,0.9)'; ctx.strokeRect(r.x, r.y, r.w, r.h); });
  }

  function drawWorld(ctx, g) {
    G = g || window.G;
    if (!G) return;
    const p = G.player, e = G.enemy;
    if (!p || !e) return;
    ctx.save();
    // super dimming (behind fighters, over the stage)
    if (S.dim > 0.01) {
      const cx = G.cam ? G.cam.x : 0;
      ctx.fillStyle = 'rgba(4,5,10,' + (0.62 * S.dim).toFixed(3) + ')';
      ctx.fillRect(cx - 1000, -1000, (G.W || 1280) + 2000, (G.H || 720) + 2000);
    }
    for (let i = 0; i < S.projs.length; i++) if (S.projs[i].kind === 'summon') drawSummonMark(ctx, S.projs[i]);
    for (let i = 0; i < S.fx.length; i++) { const x = S.fx[i]; if (x.type === 'ring') drawRing(ctx, x); else if (x.type === 'dust') drawDust(ctx, x); }
    drawAirFocus(ctx, p, e); drawAirFocus(ctx, e, p);
    drawShadow(ctx, e); drawShadow(ctx, p);
    if (typeof window.drawFighter === 'function') for (let i = 0; i < S.fx.length; i++) if (S.fx[i].type === 'ghost') drawGhost(ctx, S.fx[i]);
    const order = S.superOwner === e ? [p, e] : [e, p];
    drawFighterFull(ctx, order[0]);
    drawFighterFull(ctx, order[1]);
    drawBeam(ctx, e); drawBeam(ctx, p);
    for (let i = 0; i < S.projs.length; i++) drawProj(ctx, S.projs[i]);
    for (let i = 0; i < S.fx.length; i++) { const x = S.fx[i]; if (x.type === 'spark') drawSpark(ctx, x); else if (x.type === 'star') drawStar(ctx, x); else if (x.type === 'lines') drawLines(ctx, x); }
    for (let i = 0; i < S.fx.length; i++) { const x = S.fx[i]; if (x.type === 'pop') drawPop(ctx, x); }
    for (let i = 0; i < S.fx.length; i++) { const x = S.fx[i]; if (x.type === 'burst') drawBurst(ctx, x, G); }
    drawImpact(ctx, G);
    if (window.Combat && window.Combat.debug) drawDebug(ctx, G);
    ctx.restore();
  }

  // ================================================================ anime overlays
  // air combo backdrop: once a juggle reaches 3+ hits with the victim airborne, the stage dims and focus lines close in
  function drawAirFocus(ctx, att, vic) {
    const on = att.combo >= 3 && !vic.onGround && VICTIM[vic.state] && vic.hp > 0;
    att.afK = clamp(fin(att.afK, 0) + (on ? 0.12 : -0.06), 0, 1);
    const k = att.afK; if (k <= 0.01) return;
    const cx = vic.x, cy = vic.y - 120, t = S.time || 0;
    ctx.save();
    ctx.fillStyle = 'rgba(6,4,14,' + (0.45 * k).toFixed(3) + ')';
    const cam = G && G.cam ? G.cam.x : 0;
    ctx.fillRect(cam - 400, -400, 2100, 1600);
    ctx.fillStyle = 'rgba(255,255,255,' + (0.22 * k).toFixed(3) + ')';
    for (let i = 0; i < 48; i++) {
      const a = i / 48 * TAU + Math.sin(i * 7.3) * 0.05 + t * 0.2, r0 = 180 + ((i * 53 + t * 900) % 160), w = 0.012 + (i % 3) * 0.006;
      ctx.beginPath();
      ctx.moveTo(cx + Math.cos(a) * r0, cy + Math.sin(a) * r0);
      ctx.lineTo(cx + Math.cos(a - w) * 1500, cy + Math.sin(a - w) * 1500);
      ctx.lineTo(cx + Math.cos(a + w) * 1500, cy + Math.sin(a + w) * 1500);
      ctx.fill();
    }
    ctx.restore();
  }
  // screen-space layer (core draws it over the stage front, under the HUD): super cut-in, combo callouts, edge flash
  function drawScreen(ctx, g) {
    G = g || window.G; if (!G) return;
    const W = G.W || 1280, H = G.H || 720, dt = Math.min(0.05, G.dt || 1 / 60);
    if (S.edgeT > 0) {
      S.edgeT -= dt;
      const a = clamp(S.edgeT / 0.35, 0, 1), col = S.edgeCol || '#fff';
      ctx.save(); ctx.globalAlpha = 0.55 * a; ctx.lineWidth = 26 * a + 4; ctx.strokeStyle = col; ctx.strokeRect(0, 0, W, H); ctx.restore();
      if (S.edgeT <= 0) S.edgeCol = null;
    }
    const C = S.cutin;
    if (C) {
      C.T += dt;
      const T = C.T, D = 0.8;
      if (T > D) S.cutin = null;
      else {
        const inA = Math.min(1, T / 0.12), outA = Math.min(1, (D - T) / 0.14), sl = (1 - inA) * W;
        ctx.save();
        ctx.globalAlpha = outA;
        ctx.translate(C.f.side === 'p' ? -sl : sl, 0);
        ctx.beginPath(); ctx.moveTo(0, 210); ctx.lineTo(W, 150); ctx.lineTo(W, 390); ctx.lineTo(0, 450); ctx.closePath();
        ctx.fillStyle = '#0a0b12'; ctx.fill();
        ctx.save(); ctx.clip();
        const g2 = ctx.createLinearGradient(0, 150, 0, 450); g2.addColorStop(0, C.color); g2.addColorStop(1, '#000');
        ctx.globalAlpha = 0.55 * outA; ctx.fillStyle = g2; ctx.fillRect(0, 150, W, 300);
        ctx.globalAlpha = 0.5 * outA; ctx.fillStyle = '#fff';
        for (let i = 0; i < 26; i++) { const y = 160 + ((i * 37) % 280), x = ((i * 211 + T * 3200 * (C.f.side === 'p' ? 1 : -1)) % (W + 400) + W + 400) % (W + 400) - 200; ctx.fillRect(x, y, 160 + (i % 4) * 60, 3); }
        ctx.globalAlpha = outA;
        if (typeof window.drawFighter === 'function') {
          try { // a big close-up of the fighter's upper body
            const px = C.f.side === 'p' ? 330 : W - 330;
            window.drawFighter(ctx, C.f.def, 'super', px, 760, 2.3, C.f.side === 'p' ? 1 : -1, { flash: 0, alpha: 1, green: 0, shadow: false });
          } catch (err) { /* */ }
        }
        ctx.restore();
        ctx.strokeStyle = C.color; ctx.lineWidth = 6;
        ctx.beginPath(); ctx.moveTo(0, 210); ctx.lineTo(W, 150); ctx.stroke(); ctx.beginPath(); ctx.moveTo(0, 450); ctx.lineTo(W, 390); ctx.stroke();
        const tx = C.f.side === 'p' ? W - 380 : 380, s = 1 + Math.max(0, 0.25 - T) * 2;
        ctx.translate(tx, 310); ctx.rotate(-0.05); ctx.scale(s, s);
        ctx.font = '58px ' + (G.FONT_DISPLAY || 'Impact');
        const nw = ctx.measureText(C.name).width; if (nw > 680) ctx.font = Math.floor(58 * 680 / nw) + 'px ' + (G.FONT_DISPLAY || 'Impact'); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.lineWidth = 10; ctx.strokeStyle = '#000'; ctx.strokeText(C.name, 0, 0);
        ctx.fillStyle = C.color; ctx.fillText(C.name, 0, 0);
        ctx.font = '600 15px ' + (G.FONT_BODY || 'Arial'); ctx.fillStyle = '#fff'; ctx.fillText((C.f.def && C.f.def.name ? String(C.f.def.name).toUpperCase() : '') + ' — SUPER', 0, 46);
        ctx.restore();
      }
    }
    const Ms = S.milestone;
    if (Ms) {
      Ms.T += dt;
      if (Ms.T > 1.1) S.milestone = null;
      else {
        const pop = Ms.T < 0.12 ? 1.8 - Ms.T / 0.12 * 0.8 : 1, a = Math.min(1, (1.1 - Ms.T) / 0.3);
        const x = Ms.side === 'p' ? 250 : W - 250;
        ctx.save(); ctx.globalAlpha = a; ctx.translate(x, 250); ctx.rotate(Ms.side === 'p' ? -0.12 : 0.12); ctx.scale(pop, pop);
        ctx.font = '56px ' + (G.FONT_DISPLAY || 'Impact'); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.lineWidth = 12; ctx.strokeStyle = '#000'; ctx.strokeText(Ms.word, 0, 0);
        const gr = ctx.createLinearGradient(0, -30, 0, 30); gr.addColorStop(0, '#fff6a8'); gr.addColorStop(1, Ms.n >= 15 ? '#ff2bd6' : '#ff8a2a');
        ctx.fillStyle = gr; ctx.fillText(Ms.word, 0, 0);
        ctx.font = '22px ' + (G.FONT_DISPLAY || 'Impact'); ctx.lineWidth = 6; ctx.strokeText(Ms.n + ' HITS', 0, 44); ctx.fillStyle = '#fff'; ctx.fillText(Ms.n + ' HITS', 0, 44);
        ctx.restore();
      }
    }
  }

  // ================================================================ export
  window.Combat = {
    drawScreen: drawScreen,
    createFighter: function (def, side, level, isAI) { G = window.G || G; return new Fighter(def, side, level, isAI); },
    resetRound: resetRound,
    update: update,
    drawWorld: drawWorld,
    startSuper: startSuper,
    Fighter: Fighter,
    AIController: AIController,
    ATK: ATK,
    debug: false,
    impactFrames: true,
    DIFFICULTY: DIFFICULTY,
    fx: { impact: (x, y, ms) => impact(x, y, ms), star: (x, y, c, k) => star(x, y, c, k), lines: (x, y, c) => speedBurst(x, y, c),
      ring: (x, y, c, R) => ring(x, y, c, R), spark: (x, y, c) => spark(x, y, 'hit', c, true), dust: (x, y, n) => dust(x, y, n), ghost: (f) => ghost(f) },
    pop: function (x, y, text, color) { popText(x, y, text, color); },
    burst: function (x, y, text, color, scale, life) { burst(x, y, text, color, scale, life); },
    projectiles: function () { return S.projs; }
  };
})();
