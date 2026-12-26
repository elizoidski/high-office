# HIGH OFFICE — engine contract (read fully before writing code)

A 2D canvas fighting game, inspired by the *genre* of modern 3D-looking 2D fighters (ladder/tower mode,
rounds, super meter, a post-match finisher), but 100% original: never use Mortal Kombat names,
phrases ("Finish Him", "Fatality", "Flawless Victory", "Toasty", "Get over here"), logos, characters or look.

**Premise.** The player is Zohran Mamdani, Mayor of New York City. The 20 most powerful political figures
alive right now are all hanging out in one gigantic man cave the size of a multi-level parking garage.
Mamdani climbs "The Ladder" by fighting them one by one, easiest (#1) to final boss (#20).
Cannabis stash items (bong, bubbler, pipe, joint, cart, vape) drop into the arena as power-ups.

**Tone rules (everyone).** Comedic political satire / caricature. Cartoon slapstick fighting, no blood, no gore,
nobody dies: KOs are people falling over; the finisher ("GREENOUT") hotboxes the loser until they pass out
snoring on a couch. Caricature people by outfit, hair, glasses, signature colours, props — never by exaggerating
ethnic or racial features, never mock religion, no slurs, no sexual content. Quotes/taunts are clearly jokes about
public persona and policy (tariffs, bureaucracy, summits, rent, etc.), never invented crimes or accusations.
Cannabis is presented as adult, cartoonish power-ups.

## Files and owners

Plain browser scripts (NO ES modules, NO build step, NO external assets, NO images — everything is drawn with
Canvas 2D). Each file is wrapped in an IIFE and only exposes the globals listed for it. Load order in index.html:

```
js/roster.js   (Agent ROSTER)  -> window.ROSTER, window.drawFighter
js/stage.js    (Agent STAGE)   -> window.Stage
js/stash.js    (Agent STASH)   -> window.Stash
js/combat.js   (Agent COMBAT)  -> window.Combat
js/ui.js       (Agent UI)      -> window.UI, window.SFX, window.Music
js/cheats.js   (hidden menu)   -> window.Cheats  (wraps UI/Combat/Stash functions; secret code, see file header)
js/core.js     (lead, ALREADY WRITTEN — read it) -> window.G, window.Input, window.Game
```

Because core.js loads LAST, modules must not touch G/Input/Game at load time — only inside functions called later.
Every module must tolerate the others being absent (guard with `typeof X !== 'undefined'` / `window.X &&`) so one
bug never blanks the game. Core wraps every module call in try/catch.

Canvas: logical size **1280 x 720** (`G.W`, `G.H`). Floor line **`G.FLOOR_Y = 600`** (feet y when standing).
Arena is **`G.ARENA_W = 2000`** world px wide; camera x (`G.cam.x`) ranges 0..720. World layer is drawn with
`ctx.translate(-G.cam.x, 0)` already applied by core.

Fonts (loaded by index.html, Google Fonts): `G.FONT_DISPLAY` = `"Bungee", Impact, sans-serif` (titles, big
announcements, labels), `G.FONT_BODY` = `"Rubik", Arial, sans-serif` (everything else).

Palette (shared mood: a dim concrete parking garage turned luxury man cave at night, sodium-orange garage lamps,
neon signs): concrete `#2a2d33`/`#3b3f47`/`#555a63`, stripe yellow `#f5c400`, neon green `#39ff6a`,
neon magenta `#ff2bd6`, sodium orange `#ffb347`, smoke `rgba(220,230,220,a)`, NYC/Mamdani accent blue `#1f6feb`,
deep night `#0d0f14`.

## The roster (Agent ROSTER owns the data; ids are fixed — others may reference them)

Player: `mamdani` — Zohran Mamdani, Mayor of New York City.

Ladder, index 0 (easiest) .. 19 (final boss):
| idx | id | name | title |
|---|---|---|---|
| 0 | carney | Mark Carney | Prime Minister of Canada |
| 1 | burnham | Andy Burnham | Prime Minister of the United Kingdom |
| 2 | meloni | Giorgia Meloni | Prime Minister of Italy |
| 3 | lee | Lee Jae-myung | President of South Korea |
| 4 | merz | Friedrich Merz | Chancellor of Germany |
| 5 | lula | Luiz Inácio Lula da Silva | President of Brazil |
| 6 | sheinbaum | Claudia Sheinbaum | President of Mexico |
| 7 | takaichi | Sanae Takaichi | Prime Minister of Japan |
| 8 | macron | Emmanuel Macron | President of France |
| 9 | vonderleyen | Ursula von der Leyen | President of the European Commission |
| 10 | zelensky | Volodymyr Zelensky | President of Ukraine |
| 11 | erdogan | Recep Tayyip Erdoğan | President of Turkey |
| 12 | mbs | Mohammed bin Salman | Crown Prince & Prime Minister of Saudi Arabia |
| 13 | kim | Kim Jong Un | Supreme Leader of North Korea |
| 14 | modi | Narendra Modi | Prime Minister of India |
| 15 | rubio | Marco Rubio | U.S. Secretary of State |
| 16 | vance | JD Vance | Vice President of the United States |
| 17 | putin | Vladimir Putin | President of Russia |
| 18 | xi | Xi Jinping | President of China |
| 19 | trump | Donald Trump | President of the United States (FINAL BOSS) |

### Fighter definition (`def`) shape
```js
{
  id: 'macron', name: 'Emmanuel Macron', short: 'MACRON', title: 'President of France',
  country: 'France', flag: ['#0055A4','#FFFFFF','#EF4135'],   // 2-4 colours, drawn as stripes
  bio: 'one funny line',                                   // shown on ladder/versus
  style: 'balanced' | 'rushdown' | 'zoner' | 'grappler',   // AI personality
  stats: { hp: 1.0, power: 1.0, speed: 1.0 },             // multipliers ~0.85..1.25 (boss up to 1.35)
  look: { ... },                                           // free-form, only drawFighter reads it
  specials: [                                              // exactly 2. U = specials[0], Down+U = specials[1]
    { type:'projectile', name:'Summit Invite', label:'SUMMIT', shape:'doc', color:'#0055A4', dmg:70, speed:620 },
    { type:'dash', name:'En Marche!', label:'EN MARCHE', color:'#EF4135', dmg:90 }
  ],
  super: { name: 'Contact High: Article 49.3', color: '#0055A4', lines: ['VETO','DECREE','49.3'] }, // 3 hit labels
  favorite: 'bong'|'bubbler'|'pipe'|'joint'|'cart'|'vape',
  quotes: { intro: '...', win: '...', lose: '...' }        // short (< 70 chars), PG-13 satire
}
```
`ROSTER = { player: def, ladder: [20 defs in table order] , byId: {id: def} }`

Special `type` values (Agent COMBAT implements all, generically, using label/color/shape/dmg):
- `projectile` — {shape, label, color, dmg, speed}. shape ∈ `orb | doc | coin | bus | rocket | card | wave | crate`
- `dash` — {label, color, dmg} rushing strike that travels ~400px
- `uppercut` — {label, color, dmg} rising anti-air
- `slam` — {label, color, dmg} hop + ground pound with floor shockwave (hits grounded foes nearby)
- `teleport` — {label, color, dmg} blink behind opponent then strike
- `beam` — {label, color, dmg} short sustained horizontal beam (~450px, multi-hit)
- `shield` — {label, color} 1.2s armour that reflects projectiles
- `grab` — {label, color, dmg} short-range unblockable command throw
- `summon` — {label, color, dmg, shape} an object drops from the ceiling onto the opponent's position

### `drawFighter(ctx, def, pose, x, y, scale, facing, opts)` (Agent ROSTER)
Procedural caricature (head, hair, face, body, suit, limbs) drawn with canvas paths. `(x, y)` = bottom-centre
between the feet. At `scale = 1` a standing fighter is ~230 px tall, ~80 px wide. `facing` = 1 (looks right) or -1.
`pose = { name, t, time }` where `t` 0..1 is progress through the current action and `time` is global seconds
(for idle bob/breathing). Pose names that MUST be supported:
`idle, walk, jump, crouch, punch, kick, heavy, crouchPunch, block, crouchBlock, hit, air, ko, dizzy, special,
super, stash, victory, intro, sit, greenout`
- `heavy` = uppercut punch; `air` = jump attack (kick); `hit` = reeling back; `ko` = lying flat on the floor
- `special` = casting/throwing pose; `super` = big power pose; `stash` = taking a hit from an item held at the
  mouth (`opts.item` = item id; call `Stash.drawItem(ctx, id, hx, hy, s)` if Stash exists, else draw a simple shape)
- `sit` = lounging on a couch seat (couch itself is drawn by Stage; feet at y), `greenout` = slumped asleep,
  greenish, drowsy eyes (draw "z" letters floating up using pose.time)
- `intro` = signature taunt, `victory` = celebration
`opts = { flash: 0..1 (white hit flash), alpha: 0..1, green: 0..1 (green tint), item: id, shadow: bool }`.
Also export `drawPortrait(ctx, def, x, y, size, facing)` — head-and-shoulders bust centred in a size×size box
(used by UI; must not draw outside that box — clip it).

## Fighter object (Agent COMBAT owns the class) — fields everyone can read
```js
f.def, f.side ('p'|'e'), f.x, f.y (feet; y === G.FLOOR_Y on ground), f.vx, f.vy, f.facing (1|-1),
f.hp, f.maxHp, f.meter (0..100; super costs 100), f.high (0..100), f.buffs (array, owned by Stash),
f.state (string, see pose names + 'stunned'), f.stateT (seconds in state), f.onGround, f.blocking,
f.combo (hits in current combo dealt BY this fighter), f.stunT (seconds; while > 0 fighter is dizzy & can't act),
f.isAI, f.level (0..19 ladder difficulty; player = 0), f.ctrl (input source),
f.setState(name), f.pose() -> {name,t,time}, f.hurtbox() -> {x,y,w,h}, f.dealt, f.taken (damage totals this round)
```
Damage: `f.maxHp = 1000 * def.stats.hp * (AI hp scaling)`. Base hits: punch 40, kick 55, heavy 90, air 60.
Specials as given (70..130). Super ~ 30% of maxHp. Chip damage on block 10%.

## Input (core) — `f.ctrl` for the player is `Input`; Combat builds an AI controller with the same interface
`ctrl.down(action)`, `ctrl.pressed(action)` (true only on the frame it was pressed).
Actions: `left right up down punch kick block special super stash confirm back pause`.
Keyboard: A/D or ←/→ move, W/↑/Space jump, S/↓ crouch, J punch, K kick, L block (hold), U special
(S+U second special), I super ("Contact High", needs full meter), E use stash item you're standing on,
Enter confirm, Esc back/pause. Gamepad also mapped. `Input.setVirtual(action, bool)` for touch buttons.
`Input.seq(['down','down','stash'], 1.2)` = true if those presses happened in order within 1.2s.

## Shared game state `G` (core) — fields modules may READ (and the few they may WRITE)
```
G.W, G.H, G.FLOOR_Y, G.ARENA_W, G.FONT_DISPLAY, G.FONT_BODY
G.t            global seconds          G.dt   last frame dt
G.state        'title' | 'howto' | 'roster' | 'ladder' | 'versus' | 'fight' | 'victory' | 'defeat' | 'champion'
G.stateT       seconds in current state
G.ladderIndex  current opponent index 0..19       G.best  highest index ever reached (saved)
G.opponent     ROSTER.ladder[G.ladderIndex]
G.player, G.enemy   Fighter objects (only valid while state === 'fight')
G.round, G.wins = {p, e}, G.timer (99 -> 0)
G.fightPhase   'intro' | 'fight' | 'roundEnd' | 'finishPrompt' | 'finisher' | 'over'
G.phaseT       seconds in fightPhase
G.controlsEnabled  bool — Combat must ignore ctrl input when false (fighters just idle / physics)
G.paused       bool (core stops simulation; UI draws pause menu)
G.cam = {x, shake, zoom}          WRITE via G.shake(px) and G.cam.zoomTarget (1..1.3) only
G.hitstop      WRITE via G.addHitstop(seconds)
G.slowmo       time scale (core sets on KO)
G.lastResult   {won:bool, spotless:bool, greenout:bool} after a fight
G.announce(text, sub, dur)   -> forwards to UI.announce
```

## Module APIs (exact names — core calls these)

### Stage (Agent STAGE)
```
Stage.init()                         once at boot (pre-render static layers to offscreen canvases)
Stage.drawBack(ctx, G)               screen space, before world translate: far parallax (ceiling, ramps, far walls,
                                     background roster members lounging on couches, neon) using G.cam.x
Stage.drawMid(ctx, G)                world space (translate applied): floor, parking stripes, props at fighter depth
Stage.drawFront(ctx, G)              screen space, after fighters: subtle foreground (pillar edge silhouettes, haze)
Stage.drawMenuBackdrop(ctx, G)       full-screen animated man-cave view for menus (behind UI)
```

### Stash (Agent STASH)
```
Stash.ITEMS                          {bong:{name, desc, color}, bubbler, pipe, joint, cart, vape}
Stash.reset(G)                       new round: clear pickups/smoke, reset both fighters' buffs, high = 0
Stash.update(dt, G)                  spawn pickups (drop from ceiling), tick buffs/regen/high decay, particles
Stash.tryUse(f, G) -> bool           f pressed 'stash': if a pickup is within 70px of f.x and f on ground, consume
                                     it, apply effect, return true (Combat then puts f into 'stash' state 0.6s)
Stash.nearest(f) -> {x, id} | null   for AI
Stash.mods(f) -> {dmg, taken, speed} multipliers Combat applies (1,1,1 when no buffs)
Stash.drawWorldBack(ctx, G)          world space: pickups lying on floor / falling
Stash.drawWorldFront(ctx, G)         world space: smoke clouds over fighters
Stash.drawScreen(ctx, G)             screen space: haze/vignette/green wobble scaled by G.player.high
Stash.drawItem(ctx, id, x, y, size)  draw item icon centred at x,y (used by HUD, menus, drawFighter 'stash' pose)
Stash.puff(x, y, n, color)           emit smoke particles (world coords) — anyone may call
Stash.hotbox(G, x, y)                huge finisher smoke cloud engulfing (x,y)
```
Item effects (Stash applies; Combat just reads `mods` and `stunT`): joint = regen 20% hp over 6s;
bong = +40 meter and take 40% less damage 5s but speed ×0.8; bubbler = heal 12% now + cure stun;
pipe = +35% damage 6s; cart = +60 meter; vape = speed ×1.35 for 6s and a cloud puff.
Each use adds `high` (+20..35). `high` decays ~6/s after 3s. At 100 → **GREENED OUT**: f.stunT = 2.0, high = 40,
call `G.announce('GREENED OUT', name, 1.2)`.

### Combat (Agent COMBAT)
```
Combat.createFighter(def, side, level, isAI) -> Fighter   side 'p' spawns at x=700 facing 1, 'e' at x=1300 facing -1
Combat.resetRound(G)                restore hp, positions, states; keep meter
Combat.update(dt, G)                update both fighters (G.player, G.enemy), AI, projectiles, hit detection,
                                    pushboxes, arena clamp (x in 60..ARENA_W-60, max 1000px apart), facing,
                                    meter gain, call SFX.play(...), G.shake, G.addHitstop
Combat.drawWorld(ctx, G)            world space: shadows, enemy then player via drawFighter, projectiles,
                                    hit sparks, special/super labels as comic-book text bursts
Combat.startSuper(G, f)             (internal, triggered by I) cinematic: G.cam.zoomTarget=1.25, slowmo,
                                    screen dim, three labelled hits (def.super.lines), big damage
```
AI difficulty scales with `level` 0..19: reaction 0.55s→0.08s, block chance 0.10→0.85, aggression,
combo length, special/super usage, stash use; damage ×0.80→×1.30 and hp ×0.85→×1.45. Level 19 (Trump) is a boss
with an extra edge (e.g. armour on heavies). The player must be able to beat #1 easily and #20 only with skill.

### UI (Agent UI) — also owns audio
```
UI.init(G)                           once
UI.update(dt, G)                     all menu-state input + transitions (calls Game.*), touch-control overlay
UI.drawScreen(ctx, G)                draws non-fight states (title, howto, roster, ladder, versus, victory,
                                     defeat, champion) — call Stage.drawMenuBackdrop first when useful
UI.drawHUD(ctx, G)                   fight overlay: health bars + portraits + names, round pips, timer,
                                     meter bars ("CONTACT HIGH"), HIGH gauge (0..100, flashes near 100), active
                                     buffs with Stash.drawItem icons, announcements, finisher prompt, pause menu
UI.announce(text, sub, dur)          queue a big centred announcement
SFX.play(name)                       WebAudio synthesized: hit, heavy, block, whiff, jump, land, ko, round, fight,
                                     special, super, select, confirm, back, bubble, lighter, inhale, cough, cheer,
                                     greenout, drop
Music.start(track)  Music.stop()     synthesized loops: 'menu' | 'fight' | 'boss' | 'victory'
```
Audio must start only after a user gesture (resume AudioContext on first keydown/pointerdown).

### Game (core) — functions UI calls
```
Game.toTitle()  Game.toHowTo()  Game.toRoster()
Game.toLadder()              show the ladder (G.ladderIndex)
Game.newRun()                ladderIndex = 0, then toLadder
Game.continueRun()           ladderIndex = G.best, then toLadder
Game.toVersus()              versus screen for G.opponent (UI advances after ~3.2s or confirm -> Game.startFight())
Game.startFight()
Game.afterVictory()          advance ladderIndex (or champion if it was 19), then toLadder
Game.retry()                 toVersus same opponent
Game.togglePause()  Game.quitFight()
```
Fight flow (core): best of 3 rounds, 99s timer. Phase `intro` (ROUND N, then "SPARK IT!"), `fight`,
`roundEnd` (K.O. / TIME), then on the deciding round won by the player: `finishPrompt` — enemy dizzy, UI shows
"SMOKE 'EM OUT!" with the input "↓ ↓ E" for 4s; if done -> `finisher` (GREENOUT: hotbox, enemy 'greenout' pose,
"GREENOUT!"), then `G.state='victory'`. Spotless (no damage taken in the match) -> "SPOTLESS SESH".
