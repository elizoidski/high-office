// HIGH OFFICE — THE GARAGE: js/garage/trips.js
// The effects model. Every substance has a timeline (delay → come-up → peak → comedown → after-effects) built
// from commonly reported real-world ranges, compressed so ONE REAL HOUR ≈ ONE GAME MINUTE (with a floor so the
// seconds-long ones are still visible). Each one feeds "channels" (visual, audio, movement, body) that stack.
// The post-processing shader at the bottom turns the visual channels into the picture. Exposes window.GarageTrips.
(function () {
  'use strict';
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const ss = (u) => { u = clamp(u, 0, 1); return u * u * (3 - 2 * u); };
  const BLACKOUT_DRINKS = 4.5; // drinks at their peak at once (about 5 in quick succession) before the night goes missing

  // d delay, r come-up, h peak, f comedown, a after-effects (all game seconds); ch at full strength; cu = come-up only;
  // af = after-effects channels. real = real-world onset / duration; desc = what people commonly report; risk = the honest bit.
  const WEED = { warm: 0.45, sat: 0.3, bloom: 0.18, tunnel: 0.12, slow: 0.22, trace: 0.18, munch: 1, lag: 0.12, blur: 0.06, drift: 0.08, warp: 0.08, reverb: 0.25, hr: 18, body: 0.15, weed: 1 };
  const weed = (k) => { const o = {}; for (const key in WEED) o[key] = key === 'hr' ? WEED[key] * Math.min(1.3, k) : key === 'weed' || key === 'munch' ? k : WEED[key] * k; return o; };
  const CANNABIS_DESC = 'Relaxed, time feels slower, music and colours feel richer, short-term memory gets spotty, the munchies show up. Too much can tip into anxiety or paranoia.';
  const DRUGS = {
    joint:   { verb: 'Smoke', d: 3, r: 20, h: 40, f: 90, ch: weed(1), real: 'Onset: minutes · Lasts: 1–3 h', desc: CANNABIS_DESC, sfx: 'smoke' },
    bong:    { verb: 'Rip', d: 2, r: 12, h: 45, f: 100, ch: weed(1.3), real: 'Onset: minutes · Lasts: 1–3 h', desc: 'Same as smoking a joint, but one big concentrated hit, so it lands harder and faster. ' + CANNABIS_DESC.split('.').slice(-2).join('.'), sfx: 'bong' },
    bubbler: { verb: 'Hit', d: 2, r: 14, h: 40, f: 90, ch: weed(1.15), real: 'Onset: minutes · Lasts: 1–3 h', desc: 'Water-filtered hand pipe: smoother hit, same high. ' + CANNABIS_DESC, sfx: 'bong' },
    pipe:    { verb: 'Smoke', d: 2, r: 16, h: 40, f: 90, ch: weed(1.1), real: 'Onset: minutes · Lasts: 1–3 h', desc: CANNABIS_DESC, sfx: 'smoke' },
    vape:    { verb: 'Vape', d: 0, r: 2, h: 6, f: 12, ch: { sharp: 0.1, hr: 14, jit: 0.03, bloom: 0.08, cool: 0.06, stim: 0.2 }, cu: { roll: 0.05, blur: 0.06 },
               real: 'Onset: seconds · Lasts: 10–20 min', desc: 'Nicotine vape: a quick head rush and light buzz with a faster heartbeat, gone in minutes. The big sweet cloud is the fun part.', risk: 'Nicotine is one of the most addictive substances there is. The short buzz is exactly why people keep hitting it.', sfx: 'vape' },
    cart:    { verb: 'Pull', d: 2, r: 10, h: 40, f: 100, ch: weed(1.45), real: 'Onset: seconds–minutes · Lasts: 1–3 h', desc: 'THC concentrate: much stronger per hit than flower. Easy to overdo, and that is where the anxiety comes from.', sfx: 'vape' },
    fatty:   { verb: 'Spark', d: 3, r: 25, h: 70, f: 150, ch: weed(2.1), real: 'Onset: minutes · Lasts: 2–4 h', desc: 'An absurdly large joint. Everything about a joint, doubled, including the couch-lock and the paranoia risk.', sfx: 'smoke' },
    brownie: { verb: 'Eat', d: 45, r: 60, h: 150, f: 180, ch: Object.assign(weed(1.7), { body: 0.55, nod: 0.12, drift: 0.12, trace: 0.22 }), real: 'Onset: 30–90 min · Lasts: 4–8 h',
               desc: 'Edible: nothing for a long while, then a heavier, longer, more body-centred high than smoking.', risk: 'The classic mistake is eating more because "it didn\'t work". Wait.', sfx: 'eat' },
    acid:    { verb: 'Drop', d: 30, r: 60, h: 210, f: 240, a: 120, ch: { warp: 0.7, drift: 0.65, trace: 0.55, geoL: 0.6, sat: 0.6, hue: 0.35, bloom: 0.25, chroma: 0.25, slow: 0.15, reverb: 0.4, giggle: 0.2, hr: 12, temp: 0.15 }, cu: { roll: 0.08, jit: 0.06 }, af: { sat: 0.15, bloom: 0.1 },
               real: 'Onset: 20–60 min · Lasts: 8–12 h', desc: 'A wired, yawny come-up, then surfaces breathe and drift, tracers trail moving things, colours intensify, fine geometric patterns lay over everything, and time stretches way out.', risk: 'Set and setting matter; a bad trip is hours long. It also lasts a very long time, and you won\'t sleep until it\'s done.', sfx: 'pill' },
    shrooms: { verb: 'Eat', d: 25, r: 35, h: 90, f: 120, ch: { warp: 0.75, drift: 0.7, trace: 0.4, geoO: 0.65, sat: 0.4, hue: 0.15, warm: 0.15, bloom: 0.15, slow: 0.2, reverb: 0.35, giggle: 0.7, hr: 8, body: 0.15 }, cu: { nausea: 0.45, roll: 0.1 },
               real: 'Onset: 20–40 min · Lasts: 4–6 h', desc: 'Like acid but shorter and earthier: breathing walls, organic flowing patterns, uncontrollable giggling, then more emotional and introspective.', risk: 'Nausea on the come-up is common. Some mushrooms that look similar are poisonous.', sfx: 'eat' },
    peyote:  { verb: 'Chew', d: 60, r: 60, h: 240, f: 300, ch: { warp: 0.45, drift: 0.4, trace: 0.3, geoL: 0.45, sat: 0.95, bloom: 0.35, hue: 0.2, warm: 0.2, reverb: 0.3, hr: 14 }, cu: { nausea: 0.95, roll: 0.2 },
               real: 'Onset: 1–2 h · Lasts: 10–12 h', desc: 'Mescaline: slow, rough start with strong nausea, then extremely vivid colour and geometry for a very long day.', risk: 'Vomiting early on is the norm, not the exception.', sfx: 'eat' },
    dmt:     { verb: 'Smoke', d: 0.5, r: 4, h: 8, f: 10, ch: { kal: 1.15, warp: 1, geoL: 0.5, sat: 1, hue: 0.9, bloom: 0.5, tunnel: 0.4, zoom: 0.15, muffle: 0.3, reverb: 0.7, hr: 30 },
               real: 'Onset: seconds · Lasts: 10–20 min', desc: 'Smoked DMT hits within seconds: an overwhelming rush into kaleidoscopic geometry ("breaking through"), then it is over almost as fast.', risk: 'Very intense and disorienting; people are usually lying down when it hits.', sfx: 'smoke' },
    ayahuasca: { verb: 'Drink', d: 35, r: 25, h: 90, f: 150, ch: { geoO: 0.7, kal: 0.45, warp: 0.7, drift: 0.6, trace: 0.4, sat: 0.6, hue: 0.3, tunnel: 0.2, reverb: 0.5, hr: 10, body: 0.2, maoi: 1 }, cu: { nausea: 1.1, roll: 0.25 },
               real: 'Onset: 30–60 min · Lasts: 4–6 h', desc: 'A brew that makes DMT work orally via an MAOI: long, slower visionary waves instead of a 15-minute blast. Purging (vomiting) is part of it.', risk: 'The MAOI interacts dangerously with stimulants, MDMA and many medications.', sfx: 'drink' },
    coke:    { verb: 'Bump', d: 1, r: 4, h: 15, f: 25, a: 60, ch: { sharp: 0.55, jit: 0.25, tunnel: 0.25, speed: 0.35, pulse: 0.35, hr: 45, temp: 0.6, sat: 0.1, cool: 0.15, stim: 1 }, af: { grey: 0.2, sat: -0.25, speed: -0.1, crave: 1 },
               real: 'Onset: 1–5 min · Lasts: 15–30 min', desc: 'Fast confidence, energy and talkativeness with a racing heart, gone in half an hour, followed by a flat comedown that pulls you toward another line.', risk: 'Heart strain; the short high is exactly why people redose.', sfx: 'sniff' },
    ketamine: { verb: 'Bump', d: 4, r: 8, h: 25, f: 30, a: 30, ch: { dbl: 0.7, zoom: 0.35, lag: 0.7, blur: 0.3, trace: 0.25, muffle: 0.75, reverb: 0.5, speed: -0.4, body: 0.35, roll: 0.1, fov: 0.6, dissoc: 1 }, af: { lag: 0.1 },
               real: 'Onset: 5–15 min · Lasts: 45–90 min', desc: 'Dissociation: your body feels far away, movement lags behind intent, sound is muffled and distant. Enough of it and you drop into the "K-hole".', risk: 'You can\'t really move or look after yourself in a K-hole. Never alone, never near water.', sfx: 'sniff' },
    molly:   { verb: 'Take', d: 35, r: 25, h: 120, f: 90, a: 180, ch: { warm: 0.55, sat: 0.45, bloom: 0.55, jit: 0.12, trace: 0.12, reverb: 0.45, hr: 35, temp: 1.0, speed: 0.1, music: 1, sero: 1 }, cu: { nausea: 0.2, jit: 0.1 }, af: { sat: -0.25, grey: 0.1 },
               real: 'Onset: 30–60 min · Lasts: 3–6 h', desc: 'Warmth, empathy, everything feels good, music is incredible, jaw clenching. Days of low mood can follow.', risk: 'Overheating and dehydration are the real dangers (so is drinking far too much water). Take breaks, sip.', sfx: 'pill' },
    whippets: { verb: 'Huff', d: 0, r: 1, h: 6, f: 10, ch: { wah: 1, dbl: 0.3, zoom: 0.2, grey: 0.25, muffle: 0.4, blur: 0.15, lag: 0.3 },
               real: 'Onset: seconds · Lasts: 1–2 min', desc: 'Nitrous oxide: a short dissociative rush with the rhythmic "wah-wah" warping of sound and sight.', risk: 'Heavy use depletes vitamin B12 and can damage nerves. Sit down first.', sfx: 'balloon' },
    xanax:   { verb: 'Take', d: 20, r: 40, h: 120, f: 240, ch: { blur: 0.3, nod: 0.5, lag: 0.35, speed: -0.3, sat: -0.15, muffle: 0.25, body: 0.35, hr: -8, slow: 0.15, mem: 1, sed: 1 },
               real: 'Onset: 15–30 min · Lasts: 4–6 h', desc: 'Calm, heavy and sleepy: everything slows down and stops mattering much.', risk: 'With alcohol or opioids it can stop your breathing. That combo is a leading cause of overdose deaths.', sfx: 'pill' },
    adderall: { verb: 'Take', d: 30, r: 60, h: 150, f: 120, a: 60, ch: { sharp: 0.4, tunnel: 0.3, speed: 0.12, hr: 22, temp: 0.3, cool: 0.1, focus: 1, stim: 0.6 }, af: { grey: 0.1, speed: -0.08 },
               real: 'Onset: 30–60 min · Lasts: 4–6 h', desc: 'Focus, energy, no appetite, a slightly raised heart rate. Afterwards: tired and irritable.', risk: 'Stacking it with other stimulants is hard on the heart.', sfx: 'pill' },
    lean:    { verb: 'Sip', d: 25, r: 40, h: 120, f: 180, ch: { slow: 0.5, nod: 0.6, blur: 0.25, purple: 0.75, trace: 0.2, speed: -0.4, lag: 0.3, roll: 0.12, muffle: 0.35, body: 0.4, hr: -10, warm: 0.1, sed: 1, opioid: 1 },
               real: 'Onset: ~30 min · Lasts: 4–6 h', desc: 'Codeine and promethazine syrup: heavy, slow, dreamy euphoria and nodding off mid-thought.', risk: 'Opioids plus benzos or alcohol can stop your breathing.', sfx: 'drink' },
    salvia:  { verb: 'Smoke', d: 0.5, r: 1.5, h: 6, f: 10, ch: { fold: 1.1, dbl: 0.3, roll: 0.3, sat: -0.15, zoom: 0.1, muffle: 0.3, lag: 0.4, speed: -0.5 },
               real: 'Onset: seconds · Lasts: 5–15 min', desc: 'Strange and short: reality seems to fold like pages, you feel pulled sideways or merged with objects. Many people don\'t enjoy it.', risk: 'You lose track of your body; a sitter keeps you from stumbling into things.', sfx: 'smoke' },
    poppers: { verb: 'Sniff', d: 0, r: 1, h: 4, f: 8, a: 10, ch: { grey: 0.6, pulse: 1, red: 0.35, warm: 0.2, blur: 0.15, hr: 40, zoom: 0.06 }, af: { headache: 1 },
               real: 'Onset: seconds · Lasts: 1–5 min', desc: 'A head rush and warm flush with a pounding heart, then often a headache.', risk: 'Never with erectile-dysfunction pills: blood pressure can crash.', sfx: 'sniff' },
    bathsalts: { verb: 'Snort', d: 10, r: 20, h: 120, f: 120, a: 120, ch: { jit: 0.6, shadow: 0.8, speed: 0.45, pulse: 0.6, hr: 60, temp: 1.4, sharp: 0.3, red: 0.25, tunnel: 0.35, sat: -0.1, stim: 1.2 }, af: { shadow: 0.35, grey: 0.25, speed: -0.15 },
               real: 'Onset: 15–45 min · Lasts: 3–4 h', desc: 'Synthetic cathinones: intense agitated stimulation, paranoia, seeing threats at the edge of vision, overheating. The comedown is long and rough.', risk: 'Overheating, heart strain and psychosis are all on the table.', sfx: 'sniff' },
    dabs:    { verb: 'Dab', d: 1, r: 5, h: 45, f: 100, ch: Object.assign(weed(1.9), { tunnel: 0.25 }), cu: { blur: 0.15, roll: 0.1 },
               real: 'Onset: seconds · Lasts: 1–3 h', desc: 'Butane hash oil "wax" flash-vaporised on a hot nail: 60–90% THC in one hit, so it lands hard and fast. Coughing your lungs out is part of the ritual.', risk: 'Very easy to overdo: too much THC means panic, a racing heart and sometimes throwing up.', sfx: 'bong' },
    cigar:   { verb: 'Puff', d: 0, r: 5, h: 25, f: 45, ch: { sharp: 0.08, hr: 12, stim: 0.2, warm: 0.1 }, cu: { roll: 0.14, blur: 0.08 },
               real: 'Onset: minutes · Lasts: ~1 h', desc: 'A fat cigar: you\'re not meant to inhale it. A slow nicotine buzz, a head rush if you do inhale, and a mouth that tastes like a campfire for hours.', risk: 'Cigar smoke still causes mouth, throat and lung cancer, inhaled or not.', sfx: 'smoke' },
    '2cb':   { verb: 'Take', d: 40, r: 40, h: 150, f: 120, a: 30, ch: { sat: 0.85, chroma: 0.55, hue: 0.25, warp: 0.4, drift: 0.35, trace: 0.3, geoL: 0.25, bloom: 0.35, warm: 0.25, giggle: 0.5, body: 0.1, hr: 14, music: 0.4, sero: 0.5 }, cu: { nausea: 0.3, jit: 0.05 },
               real: 'Onset: 20–90 min · Lasts: 4–8 h', desc: 'Somewhere between acid and molly: very colourful visuals with rainbow fringes on everything, a warm body high and giggles, with a clearer head than acid.', risk: 'Steep dose curve: a little more is a LOT more. Mixing it with other psychedelics or MDMA stacks unpredictably.', sfx: 'pill' },
    toad:    { verb: 'Vape', d: 0.3, r: 1.5, h: 8, f: 10, ch: { white: 1.15, muffle: 0.6, reverb: 0.9, zoom: 0.2, lag: 0.5, speed: -0.6, hr: 30, body: 0.4 },
               real: 'Onset: seconds · Lasts: 15–30 min', desc: '5-MeO-DMT (from toad venom, or synthetic): not colourful like regular DMT. Everything, you included, dissolves into blank white light and the sense of "you" switches off, then you come back.', risk: 'Overwhelming and you fully lose your body, so it needs a sitter. Dangerous with MAOIs. Milking wild toads also harms them; most is synthetic now.', sfx: 'smoke' },
    dxm:     { verb: 'Chug', d: 35, r: 45, h: 160, f: 160, a: 60, ch: { stutter: 0.75, dbl: 0.35, lag: 0.5, muffle: 0.35, reverb: 0.55, music: 0.6, speed: -0.25, body: 0.3, trace: 0.2, dissoc: 0.75, hr: 18, temp: 0.4, sero: 1 }, cu: { nausea: 0.45, roll: 0.15 }, af: { grey: 0.15, lag: 0.1 },
               real: 'Onset: 30–60 min · Lasts: 4–8 h', desc: 'Cough syrup (dextromethorphan) at many times the cough dose: dissociation in "plateaus", choppy strobing vision, a clumsy "robo-walk", and music feels enormous.', risk: 'Many syrups also contain paracetamol or other drugs that are toxic at these doses. With MDMA, MAOIs or antidepressants it can cause serotonin syndrome.', sfx: 'drink' },
    kratom:  { verb: 'Sip', d: 12, r: 15, h: 110, f: 110, ch: { stim: 0.25, sharp: 0.12, warm: 0.2, body: 0.15, hr: 8, opioid: 0.35, sed: 0.3 }, cu: { nausea: 0.25 },
               real: 'Onset: 10–20 min · Lasts: 2–5 h', desc: 'Leaf powder brewed as a bitter tea: low doses feel like strong coffee with a warm glow, higher doses go heavy and opioid-like. Itchy nose, and nausea if you overdo it.', risk: 'Habit-forming with real withdrawal, and it stacks dangerously with other sedatives.', sfx: 'drink' },
    kava:    { verb: 'Drink', d: 15, r: 15, h: 70, f: 80, ch: { body: 0.25, warm: 0.15, slow: 0.12, muffle: 0.1, sed: 0.4, numb: 1, sat: 0.05 },
               real: 'Onset: 15–30 min · Lasts: 2–3 h', desc: 'A Pacific root drink served in a coconut shell: calm, chatty and a little heavy, and your lips and tongue go numb. Famously tastes like muddy water.', risk: 'Heavy use is linked to liver problems, especially together with alcohol.', sfx: 'drink' },
    nutmeg:  { verb: 'Eat', d: 180, r: 60, h: 300, f: 400, a: 300, ch: { dbl: 0.25, blur: 0.3, lag: 0.35, nod: 0.3, body: 0.55, hr: 25, temp: 0.4, sat: -0.2, grey: 0.2, nausea: 0.4, warp: 0.15, speed: -0.3, muffle: 0.2 }, af: { grey: 0.3, body: 0.3, nod: 0.2 },
               real: 'Onset: 3–8 h (really) · Lasts: 1–2 days', desc: 'Myristicin from a LOT of nutmeg: hours of nothing, then a day or more of feeling heavy, foggy, dry-mouthed and sick with only faint visuals. Almost nobody does it twice.', risk: 'Racing heart, nausea and a hangover that lasts days. Genuinely not worth it.', sfx: 'eat' },
    spice:   { verb: 'Smoke', d: 1, r: 6, h: 60, f: 100, a: 40, ch: { warp: 0.4, dbl: 0.4, lag: 0.6, body: 0.7, freeze: 1, hr: 50, temp: 0.5, shadow: 0.6, grey: 0.3, sat: -0.3, muffle: 0.4, nod: 0.3, speed: -0.4 }, af: { grey: 0.3, shadow: 0.2 },
               real: 'Onset: minutes · Lasts: 2–6 h', desc: 'Synthetic cannabinoids sprayed on plant matter. Nothing like weed: far stronger and unpredictable. People freeze in place staring at nothing ("zombie"), panic, and see things at the edge of vision.', risk: 'Seizures, heart problems, kidney damage and psychosis. Potency changes batch to batch, which is what makes it so dangerous.', sfx: 'smoke' },
    // hidden ones fed by drinks
    fairy:    { hidden: true, d: 6, r: 6, h: 40, f: 20, ch: { fairy: 1, cool: 0.1, sat: 0.1 }, real: '', desc: '' },
    caffeine: { hidden: true, d: 10, r: 15, h: 90, f: 150, ch: { sharp: 0.12, hr: 10, jit: 0.04, stim: 0.25 }, real: 'Onset: 15–45 min · Lasts: 3–5 h', desc: 'Caffeine: alert and a little wired.' },
    alcohol:  { hidden: true, d: 5, r: 15, h: 40, f: 80, ch: { warm: 0.15, blur: 0.12, roll: 0.07, speed: -0.05, lag: 0.08, muffle: 0.05, sed: 0.6, alcohol: 1 }, real: 'Onset: 10–30 min · Lasts: 1–2 h a drink', desc: 'Alcohol: loose, warm, a bit wobbly.' }
  };

  const CONSUME = {
    chips:   { name: 'Chips', verb: 'Eat', munch: -0.35, sfx: 'crunch' },
    pizza:   { name: 'Cold pizza', verb: 'Eat', munch: -0.6, sfx: 'eat' },
    donut:   { name: 'Donut', verb: 'Eat', munch: -0.3, sfx: 'eat' },
    gummies: { name: 'Gummy bears', verb: 'Eat', munch: -0.25, sfx: 'eat' },
    nachos:  { name: 'Nachos', verb: 'Eat', munch: -0.45, sfx: 'crunch' },
    popcorn: { name: 'Popcorn', verb: 'Grab', munch: -0.3, sfx: 'crunch' },
    water:   { name: 'Water', verb: 'Drink', hyd: 0.45, cool: 0.35, sfx: 'drink' },
    soda:    { name: 'FIZZ soda', verb: 'Crack', hyd: 0.15, munch: -0.05, sfx: 'can' },
    energy:  { name: 'VOLT energy drink', verb: 'Crack', hyd: 0.1, dose: 'caffeine', sfx: 'can' },
    beer:    { name: 'Lager', verb: 'Crack', hyd: -0.05, dose: 'alcohol', sfx: 'can' },
    shot:    { name: 'Tequila shot', verb: 'Shoot', hyd: -0.05, dose: 'alcohol', sfx: 'drink' },
    whiskey: { name: 'Whiskey (double)', verb: 'Sip', hyd: -0.08, dose: 'alcohol', n: 2, sfx: 'drink' },
    wine:    { name: 'Red wine', verb: 'Sip', hyd: -0.05, dose: 'alcohol', sfx: 'drink' },
    rumcola: { name: 'Rum & cola', verb: 'Drink', hyd: 0, dose: 'alcohol', also: 'caffeine', sfx: 'drink' },
    absinthe: { name: 'Absinthe', verb: 'Louche & sip', hyd: -0.1, dose: 'alcohol', n: 2, also: 'fairy', sfx: 'drink' },
    coffee:  { name: 'Iced coffee', verb: 'Drink', hyd: 0.05, dose: 'caffeine', sfx: 'drink' },
    oj:      { name: 'SUNNY orange juice', verb: 'Drink', hyd: 0.25, munch: -0.1, sfx: 'drink' }
  };

  // inner monologue: what people commonly report thinking at each stage, played for laughs. up = come-up, peak, down = comedown
  const W_UP = ['Is it... is it working? I think it\'s working.', 'Why is my mouth so dry already.', 'Okay, the couch looks REALLY comfortable now.'];
  const W_PEAK = ['What if the garage is just a house for cars... and we\'re the cars.', 'I\'ve been holding this thought for an hour. It\'s gone. It was so good.', 'Every snack in this garage is calling my name.', 'Wait, what was I walking over here for?', 'This song is SO good. Has it always been this good?', 'Am I talking out loud right now?'];
  const W_DOWN = ['I could go for a nap. And a burrito.', 'Okay, I\'m mostly back. Mostly.'];
  const THOUGHTS = {
    joint: { up: W_UP, peak: W_PEAK, down: W_DOWN }, pipe: { up: W_UP, peak: W_PEAK, down: W_DOWN }, bubbler: { up: W_UP, peak: W_PEAK, down: W_DOWN },
    bong: { up: W_UP, peak: W_PEAK, down: W_DOWN }, cart: { up: W_UP, peak: W_PEAK, down: W_DOWN },
    fatty: { up: ['That was too much joint. Snoop would be proud.'], peak: W_PEAK.concat(['I am one with the couch. The couch is one with me.']), down: W_DOWN },
    dabs: { up: ['*cough* *COUGH* I\'m fine. I\'m FINE.'], peak: ['Okay. Okay okay okay. That was a lot.', 'My heartbeat is very loud. Is everyone hearing my heartbeat?', 'The ceiling is really far away.'], down: W_DOWN },
    brownie: { up: ['It didn\'t work. Should I eat another one? (No.)', 'Still nothing. These are definitely duds.'], peak: ['Oh. Oh no. Both brownies worked.', 'My body is made of warm sand.', 'I have lived on this couch for a thousand years.'], down: ['Long day. In the best way.'] },
    acid: { up: ['Lots of yawning. Weird buzzy energy in my legs.', 'Did that poster just move?'], peak: ['The carpet is breathing. It\'s fine. It\'s breathing WITH me.', 'Time is a flat circle and so is the pool table.', 'I can see the patterns that were always under everything.', 'Hands. I have HANDS.', 'I\'ve been looking at this wall for three hours and it\'s been amazing.'], down: ['Is it over? (It is not over. There are four more hours.)', 'I understand everything. I\'ll explain it to everyone tomorrow. (I won\'t.)'] },
    shrooms: { up: ['My stomach feels weird. That\'s normal. That\'s normal right?'], peak: ['HAHAHA. The word "garage". GAR-AGE. Hahahaha.', 'The walls are slowly melting, like candle wax, but nice.', 'I should call my mom and tell her I love her.', 'The trees outside are connected to me somehow.'], down: ['That was a lot of feelings in a short time.'] },
    peyote: { up: ['I am going to throw up. Part of the process, they said.'], peak: ['The colours. THE COLOURS.', 'The desert is in the garage now. Or I\'m in the desert.'], down: ['It\'s been ten hours. It is still going.'] },
    dmt: { up: ['Oh here it co—'], peak: ['I\'m in a room made of patterns that are looking at me.', 'They\'re so happy I\'m here.', 'This is more real than real.'], down: ['...I was gone for a year. It\'s been six minutes.'] },
    toad: { up: ['Okay, deep breath.'], peak: ['...', 'there is no garage', 'there is no me', 'there is only white'], down: ['I\'m... back? Who am I again? Oh right.', 'I need to sit with that for a while.'] },
    ayahuasca: { up: ['The vomiting is "the purge". It\'s "cleansing". Right.'], peak: ['The vine is showing me my childhood.', 'There\'s a jaguar in here. It\'s friendly.'], down: ['I feel lighter.'] },
    salvia: { up: ['Huh, that tasted li—'], peak: ['I am the wall now.', 'Reality is a book and someone is turning the pages.', 'Something is pulling me sideways into the couch.'], down: ['I never want to do that again.'] },
    '2cb': { up: ['Tummy\'s a bit off. Colours are a bit... on.'], peak: ['Everything has a rainbow outline!', 'I am SO fond of this pool table.', 'Hehehe. Hahaha. Everything is funny AND beautiful.'], down: ['That was the nicest trip ever. 10/10 garage.'] },
    dxm: { up: ['Why does my body feel like a robot that needs oiling.'], peak: ['I am walking like a robot. Beep. Boop.', 'The music is the size of a building.', 'Everything is moving like a flipbook.'], down: ['Why is everything itchy.'] },
    ketamine: { up: ['My feet are very far away.'], peak: ['I am a camera floating behind myself.', 'I am in a K-hole. It is a nice hole.'], down: ['I need to sit down. I am sitting down. Oh.'] },
    molly: { up: ['Kinda nauseous... kinda TINGLY.'], peak: ['I love everyone in this garage. Even the fish.', 'My jaw is clenching so hard.', 'This music is touching my SOUL.', 'Has anyone ever told you how great you are?'], down: ['Why do I feel sad. Oh right. Serotonin.'] },
    coke: { up: ['Okay! OKAY. Let\'s DO this.'], peak: ['I have like nine great business ideas right now.', 'I\'m going to reorganise the whole garage. Right now. Tonight.', 'I should say something. I\'ll say everything.'], down: ['I need more. (I don\'t need more.)', 'Why did I say all that.'] },
    bathsalts: { up: ['My heart. My heart is going.'], peak: ['Someone is watching from the corner.', 'They\'re behind the car. I KNOW they\'re behind the car.', 'I can\'t stop moving.'], down: ['I haven\'t blinked in an hour.'] },
    xanax: { peak: ['Nothing matters, in a nice way.', 'Was I worried about something? Couldn\'t tell you.'], down: ['What did I do for the last few hours?'] },
    lean: { peak: ['Sloooow mooootion.', 'I could nod off right here, standing up.'] },
    adderall: { peak: ['I just organised every snack by colour AND expiry date.', 'Focus level: spreadsheet.'], down: ['I\'m tired, but my brain won\'t stop.'] },
    whippets: { peak: ['wah wah wah wah wah wah'] },
    poppers: { peak: ['HEAD. RUSH.'], down: ['Ow. Headache.'] },
    kratom: { up: ['Tastes like a lawn. Bitter lawn.'], peak: ['Feeling productive and cosy at the same time.', 'My nose is SO itchy.'], down: ['Slightly queasy. Worth it? Debatable.'] },
    kava: { up: ['Tastes like a puddle. A friendly puddle.'], peak: ['My lips are numb. My tongue is numb. My vibe is great.', 'I want to chat with everyone, slowly.'] },
    nutmeg: { up: ['Nothing yet.', 'Still nothing. It\'s been three hours.', 'I\'ve been staring at the clock for ages. Nutmeg is a scam.'], peak: ['Oh no. Oh no, it worked.', 'My mouth is a desert. My head is cotton.', 'I feel like I have the world\'s worst flu.'], down: ['I will never look at a pumpkin pie the same way.', 'Day two. Still foggy.'] },
    spice: { up: ['This isn\'t like weed. This isn\'t like weed at all.'], peak: ['...', 'I can\'t move. Can I move?', 'Something is wrong with the walls.'], down: ['I want to go home. Wait, I AM home.'] },
    cigar: { peak: ['I feel like I should own a yacht.', 'Inhaled. That was a mistake. *cough*'] },
    vape: { peak: ['One more hit. Okay one more.'] },
    alcohol: { peak: ['I love you guys. I really, REALLY love you guys.', 'I\'m not even that drunk.'] }
  };

  // ---------------------------------------------------------------- the model
  function phaseOf(D, t) {
    const e1 = D.d, e2 = e1 + D.r, e3 = e2 + D.h, e4 = e3 + D.f, e5 = e4 + (D.a || 0);
    if (t < e1) return { name: 'waiting', lv: 0, af: 0, cu: 0, u: t / e5 };
    let lv = 0, name = 'come-up', cu = 0;
    if (t < e2) { lv = ss((t - e1) / D.r); cu = 1; }
    else if (t < e3) { lv = 1; name = 'peak'; }
    else if (t < e4) { lv = 1 - ss((t - e3) / D.f); name = 'comedown'; }
    else if (t < e5) { name = 'after'; }
    else name = 'done';
    let af = 0;
    if (D.a) { const s = e3 + D.f * 0.5; if (t > s && t < e5) af = Math.sin(Math.PI * clamp((t - s) / (e5 - s), 0, 1)); }
    return { name: name, lv: lv, af: af, cu: cu, u: clamp(t / e5, 0, 1) };
  }
  const total = (D) => D.d + D.r + D.h + D.f + (D.a || 0);

  function Trips() { this.doses = []; this.t = 0; this.body = { hr: 72, temp: 36.8, hyd: 0.8, munch: 0.1, cool: 0 }; this.ch = {}; this.events = []; this.warn = {}; }
  Trips.prototype.use = function (id) {
    const D = DRUGS[id]; if (!D) return null;
    this.doses.push({ id: id, t: 0 });
    return D;
  };
  Trips.prototype.consume = function (id) {
    const C = CONSUME[id]; if (!C) return null;
    const b = this.body;
    if (C.munch) b.munch = clamp(b.munch + C.munch, 0, 1);
    if (C.hyd) b.hyd = clamp(b.hyd + C.hyd, 0, 1.2);
    if (C.cool) b.cool = Math.min(1.5, b.cool + C.cool);
    if (C.dose) for (let i = 0; i < (C.n || 1); i++) this.use(C.dose);
    if (C.also) this.use(C.also);
    return C;
  };
  Trips.prototype.sober = function () { this.doses = []; this.body = { hr: 72, temp: 36.8, hyd: 0.8, munch: 0.1, cool: 0 }; this.warn = {}; };
  Trips.prototype.skip = function (sec) { this.doses.forEach((d) => { d.t += sec; }); };
  Trips.prototype.level = function (id) { let s = 0; this.doses.forEach((d) => { if (d.id === id) s += phaseOf(DRUGS[id], d.t).lv; }); return s; };
  // active list for the HUD (grouped per drug)
  Trips.prototype.active = function () {
    const by = {};
    this.doses.forEach((d) => {
      const D = DRUGS[d.id]; if (D.hidden && d.id !== 'caffeine' && d.id !== 'alcohol') return;
      const p = phaseOf(D, d.t);
      const g = by[d.id] || (by[d.id] = { id: d.id, n: 0, lv: 0, phase: p.name, u: p.u, t: d.t, total: total(D) });
      g.n++; g.lv += p.lv; if (p.u < g.u) { g.u = p.u; g.phase = p.name; g.t = d.t; }
    });
    return Object.keys(by).map((k) => by[k]);
  };
  Trips.prototype.update = function (dt) {
    this.t += dt;
    const ch = {};
    const add = (o, k) => { for (const key in o) ch[key] = (ch[key] || 0) + o[key] * k; };
    this.doses.forEach((d) => {
      d.t += dt;
      const D = DRUGS[d.id], p = phaseOf(D, d.t);
      if (p.lv > 0) add(D.ch, p.lv);
      if (p.cu && D.cu) add(D.cu, p.lv);
      if (p.af > 0 && D.af) add(D.af, p.af);
    });
    this.doses = this.doses.filter((d) => d.t < total(DRUGS[d.id]));
    // non-linear extras that make the stacking feel right
    if ((ch.weed || 0) > 1.8) ch.shadow = (ch.shadow || 0) + 0.25 * (ch.weed - 1.8);          // too much weed → paranoia
    if ((ch.dissoc || 0) > 1.35) { const k = ch.dissoc - 1.35; ch.zoom = (ch.zoom || 0) + 0.8 * k; ch.tunnel = (ch.tunnel || 0) + k; ch.muffle = (ch.muffle || 0) + 0.3 * k; ch.khole = k; } // K-hole
    if ((ch.kal || 0) > 0.9) ch.breakthrough = ch.kal - 0.9;                                    // DMT breakthrough
    if ((ch.alcohol || 0) > 1.4) { const k = ch.alcohol - 1.4; ch.roll = (ch.roll || 0) + 0.12 * k; ch.dbl = (ch.dbl || 0) + 0.22 * k; ch.blur = (ch.blur || 0) + 0.1 * k; ch.lag = (ch.lag || 0) + 0.12 * k; ch.nod = (ch.nod || 0) + 0.08 * k; } // properly drunk: spins, double vision
    // body
    const b = this.body;
    const hrT = clamp(72 + (ch.hr || 0), 48, 200);
    b.hr += (hrT - b.hr) * Math.min(1, dt * 0.6);
    b.cool = Math.max(0, b.cool - dt * 0.02);
    const heat = (ch.temp || 0) * (1.25 - 0.5 * clamp(b.hyd, 0, 1));
    const tempT = 36.8 + heat * 1.9 - b.cool * 0.9 - (this.seated ? 0.15 * (ch.temp || 0) : 0);
    b.temp += (tempT - b.temp) * Math.min(1, dt * 0.08);
    b.hyd = clamp(b.hyd - dt * (0.0008 + 0.004 * (ch.temp || 0) + 0.002 * (ch.alcohol || 0)), 0, 1.2);
    b.munch = clamp(b.munch + dt * 0.012 * (ch.munch || 0) - dt * 0.004 * (ch.stim || 0) - dt * 0.006 * (ch.focus || 0), 0, 1);
    // danger: depressant stacking, MAOI + stimulants/MDMA, overheating, heart
    this.events.length = 0;
    // Only alcohol blacks you out. Everything else gets an honest warning instead.
    const dep = (ch.sed || 0), drunk = (ch.alcohol || 0);
    const depKinds = ((ch.mem || 0) > 0.3 ? 1 : 0) + ((ch.opioid || 0) > 0.3 ? 1 : 0) + (drunk > 0.3 ? 1 : 0);
    this.risk = 0;
    if (depKinds >= 2 && dep > 1.1) { this.risk = clamp((dep - 1.1) / 0.6, 0, 1); this.warnOnce('dep', 'Your breathing feels slow and shallow. Benzos + opioids/alcohol is a genuinely dangerous mix.'); }
    if ((ch.maoi || 0) > 0.2 && ((ch.music || 0) > 0.2 || (ch.stim || 0) > 0.3 || (ch.sero || 0) > 0.2 || (ch.white || 0) > 0.2)) this.warnOnce('maoi', 'MAOI (ayahuasca) + MDMA, DXM, 5-MeO or stimulants can cause serotonin syndrome or a blood-pressure spike.');
    if ((ch.sero || 0) > 1.3) this.warnOnce('sero', 'Stacking DXM, MDMA and 2C-B piles up serotonin: overheating, shaking and confusion are the warning signs.');
    if ((ch.nausea || 0) > 0.55) this.warnOnce('sick', 'Your stomach turns. Nausea on the come-up is normal for this one, and it passes.');
    if (b.temp > 39.2) this.warnOnce('hot', 'You\'re overheating. Sit down, sip some water, cool off.');
    if (b.hr > 160) this.warnOnce('hr', 'Your heart is hammering. Stacking stimulants does that.');
    this.drunk = drunk;
    if (drunk > 1.6) this.warnOnce('tipsy', 'You\'re getting properly drunk. Water between drinks helps.');
    if (drunk > 3.2) this.warnOnce('wasted', 'The room is spinning. One more and the night stops being recorded.');
    if (drunk > BLACKOUT_DRINKS) this.events.push({ type: 'blackout', why: 'Too many drinks too fast. Alcohol shuts off the part of your brain that writes memories, so the night just isn\'t there.' });
    if (b.hyd < 0.2) this.warnOnce('dry', 'Mouth like sandpaper. Have some water (sips, not litres).');
    if (b.munch > 0.7) this.warnOnce('munch', 'You could REALLY go for some snacks.');
    this.ch = ch;
    return ch;
  };
  // the strongest thing in your system right now, and what you'd be thinking about
  Trips.prototype.thought = function () {
    let best = null, bl = 0;
    this.doses.forEach((d) => {
      const D = DRUGS[d.id], p = phaseOf(D, d.t), T = THOUGHTS[d.id]; if (!T) return;
      const stage = p.name === 'come-up' || (p.name === 'waiting' && d.t > D.d * 0.4) ? 'up' : p.name === 'peak' ? 'peak' : p.name === 'comedown' || p.name === 'after' ? 'down' : null;
      const lv = stage === 'up' ? 0.5 + p.lv * 0.4 : stage === 'peak' ? 1 : stage === 'down' ? 0.4 : 0;
      if (stage && T[stage] && lv > bl) { bl = lv; best = { id: d.id, list: T[stage] }; }
    });
    if (!best) return null;
    return { id: best.id, text: best.list[(Math.random() * best.list.length) | 0] };
  };
  Trips.prototype.warnOnce = function (k, msg) { if (!this.warn[k] || this.t - this.warn[k] > 40) { this.warn[k] = this.t; this.events.push({ type: 'warn', msg: msg }); } };

  // ---------------------------------------------------------------- post-processing shader
  const POST_FS = `#version 300 es
precision highp float;
in vec2 vUv; out vec4 o;
uniform sampler2D uScene; uniform sampler2D uPrev; uniform vec2 uRes; uniform float uT;
uniform float uWarp, uTrace, uGeoL, uGeoO, uKal, uSat, uHue, uBloom, uBlur, uSharp, uDouble, uZoom, uTunnel, uNod, uJit, uFold, uWah;
uniform float uPulse, uHR, uGrey, uShadow, uDark, uSafe, uBreak, uChroma, uWhite;
uniform vec3 uTint;
float h21(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float n2(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.0-2.0*f);
  return mix(mix(h21(i), h21(i+vec2(1,0)), f.x), mix(h21(i+vec2(0,1)), h21(i+vec2(1,1)), f.x), f.y); }
float fbm(vec2 p){ float a = 0.5, s = 0.0; for (int i = 0; i < 4; i++) { s += a * n2(p); p *= 2.03; a *= 0.5; } return s; }
vec3 hue(vec3 c, float a){ const vec3 k = vec3(0.57735); float ca = cos(a); return c*ca + cross(k, c)*sin(a) + k*dot(k, c)*(1.0-ca); }
void main(){
  vec2 uv = vUv; float asp = uRes.x / uRes.y; vec2 px = 1.0 / uRes;
  // salvia: the world folds into sliding vertical pages and gets dragged sideways
  if (uFold > 0.0) {
    float N = 7.0, s = floor(uv.x * N), lx = fract(uv.x * N);
    uv.y += uFold * 0.09 * sin(uT * 0.6 + s * 0.9) * (lx - 0.5) * 2.0;
    uv.x += uFold * 0.14 * sin(uT * 0.35) * uv.x * (1.0 - uv.x) * 4.0;
    uv.x = mix(uv.x, (s + pow(lx, 1.0 + uFold * 1.5)) / N, clamp(uFold, 0.0, 1.0) * 0.6);
  }
  // DMT: kaleidoscopic symmetry
  if (uKal > 0.0) {
    vec2 c = (uv - 0.5) * vec2(asp, 1.0); float r = length(c), a = atan(c.y, c.x) + uT * 0.15 * uKal;
    float seg = 6.2831853 / 8.0; a = mod(a, seg); a = abs(a - seg * 0.5);
    vec2 k = vec2(cos(a), sin(a)) * r * (1.0 + 0.15 * sin(r * 10.0 - uT * 2.0) * uKal);
    uv = mix(uv, k / vec2(asp, 1.0) + 0.5, clamp(uKal, 0.0, 1.0));
  }
  // dissociation: the world pulls away from you
  uv = (uv - 0.5) * (1.0 + uZoom * 0.9) + 0.5;
  // breathing, drifting surfaces
  if (uWarp > 0.0) {
    float br = 0.65 + 0.35 * sin(uT * 0.9); vec2 q = uv * vec2(asp, 1.0) * 3.0;
    uv += uWarp * 0.012 * br * vec2(fbm(q + uT * 0.25) - 0.5, fbm(q + 7.3 - uT * 0.2) - 0.5) * 2.0;
  }
  // nitrous "wah": a rhythmic pulse at ~3 Hz
  if (uWah > 0.0) uv = (uv - 0.5) * (1.0 + uWah * 0.014 * sin(uT * 6.2831853 * 3.2)) + 0.5;
  if (uJit > 0.0) uv += uJit * 0.0028 * (vec2(h21(vec2(floor(uT * 30.0), 1.0)), h21(vec2(floor(uT * 30.0), 2.0))) - 0.5);
  vec2 ed = min(uv, 1.0 - uv); float inside = smoothstep(-0.02, 0.06, min(ed.x, ed.y));
  uv = clamp(uv, 0.001, 0.999);
  vec3 c = texture(uScene, uv).rgb;
  // rainbow fringes (2C-B, acid): red and blue split apart towards the edges
  if (uChroma > 0.0) { vec2 dir = (uv - 0.5) * uChroma * (0.022 + 0.006 * sin(uT * 1.7)); c.r = texture(uScene, clamp(uv + dir, 0.001, 0.999)).r; c.b = texture(uScene, clamp(uv - dir, 0.001, 0.999)).b; }
  if (uDouble > 0.0) { vec2 off = vec2(0.018 + 0.01 * sin(uT * 0.7), 0.004 * sin(uT * 0.5)) * uDouble; c = mix(c, texture(uScene, uv + off).rgb, 0.45 * min(uDouble, 1.0)); }
  if (uBlur > 0.0 || uSharp > 0.0) {
    vec3 b = vec3(0.0); float R = 1.5 + uBlur * 6.0;
    for (int i = 0; i < 8; i++) { float a = float(i) * 0.785398; b += texture(uScene, uv + vec2(cos(a), sin(a)) * px * R).rgb; }
    b /= 8.0; c = mix(c, b, clamp(uBlur, 0.0, 1.0) * 0.85); c += (c - b) * uSharp * 1.4;
  }
  if (uBloom > 0.0) {
    vec3 g = vec3(0.0);
    for (int i = 0; i < 12; i++) { float a = float(i) * 0.5236; float r = (i % 2 == 0) ? 10.0 : 24.0; g += max(texture(uScene, uv + vec2(cos(a), sin(a)) * px * r).rgb - 0.45, 0.0); }
    c += g / 12.0 * uBloom * 2.2;
  }
  float l = dot(c, vec3(0.299, 0.587, 0.114));
  c = mix(vec3(l), c, 1.0 + uSat); c = hue(c, uHue); c *= uTint;
  // form constants: lattices (LSD, mescaline), organic flow (mushrooms, ayahuasca), mandala (DMT)
  vec2 sp = (vUv - 0.5) * vec2(asp, 1.0);
  if (uGeoL > 0.0) {
    float rot = uT * 0.05; vec2 p = mat2(cos(rot), -sin(rot), sin(rot), cos(rot)) * sp * (22.0 + 4.0 * sin(uT * 0.2));
    vec2 r = vec2(1.0, 1.732), h = r * 0.5; vec2 a = mod(p, r) - h, b = mod(p - h, r) - h; vec2 gv = dot(a, a) < dot(b, b) ? a : b;
    float e = 0.5 - max(abs(gv.x), dot(abs(gv), normalize(vec2(1.0, 1.732))));
    vec3 gc = 0.5 + 0.5 * cos(6.2831853 * (vec3(0.0, 0.33, 0.67) + l * 1.5 + uT * 0.1 * uSafe));
    c += gc * smoothstep(0.06, 0.0, e) * uGeoL * 0.35 * (0.4 + l);
  }
  if (uGeoO > 0.0) {
    vec2 q = sp * 3.0; float f = fbm(q + fbm(q * 1.7 + uT * 0.12) * 2.0);
    float band = 0.5 + 0.5 * sin(f * 28.0 + uT * 0.8);
    vec3 gc = 0.5 + 0.5 * cos(6.2831853 * (vec3(0.1, 0.4, 0.7) + f + uT * 0.05));
    c = mix(c, c * (0.55 + 0.9 * gc) + gc * 0.06, clamp(uGeoO, 0.0, 1.0) * (0.35 + 0.65 * band) * 0.75);
  }
  if (uKal > 0.15) {
    float r = length(sp), a = atan(sp.y, sp.x);
    float petals = 0.5 + 0.5 * cos(a * 12.0 + sin(r * 14.0 - uT * 3.0 * uSafe) * 2.0), rings = 0.5 + 0.5 * sin(r * 40.0 - uT * 5.0 * uSafe);
    vec3 gc = 0.5 + 0.5 * cos(6.2831853 * (vec3(0.0, 0.33, 0.67) + r * 2.0 - uT * 0.3 * uSafe));
    c = mix(c, gc * (0.6 + 0.8 * petals * rings), clamp(uKal - 0.15, 0.0, 1.0) * 0.55 + uBreak * 0.3);
  }
  c *= mix(1.0, inside, 0.92);
  // tracers: the previous frame lingers on moving things
  c = mix(c, texture(uPrev, vUv).rgb, clamp(uTrace, 0.0, 0.92) * 0.85);
  // heartbeat (poppers, stimulants)
  float v = length(sp);
  if (uPulse > 0.0) {
    float ph = fract(uT * uHR / 60.0); float beat = exp(-ph * 14.0) + 0.6 * exp(-max(ph - 0.18, 0.0) * 16.0) * step(0.18, ph);
    beat *= uSafe; c *= 1.0 - uPulse * beat * 0.25 * smoothstep(0.2, 0.9, v); c.r += uPulse * beat * 0.08 * smoothstep(0.3, 0.9, v);
  }
  if (uGrey > 0.0) { float g = dot(c, vec3(0.333)); c = mix(c, vec3(g) * 0.6, uGrey * (0.6 + 0.4 * sin(uT * 2.0))); }
  // paranoia: shapes at the edge of vision that aren't there when you look
  if (uShadow > 0.0) {
    float edge = smoothstep(0.32, 0.62, abs(vUv.x - 0.5));
    float side = vUv.x < 0.5 ? 0.07 : 0.93, on = step(0.55, n2(vec2(uT * 0.9, side * 9.0)));
    float fig = smoothstep(0.5, 0.15, length((vUv - vec2(side, 0.42 + 0.06 * sin(uT * 0.7))) * vec2(5.5, 1.5)));
    c *= 1.0 - uShadow * (edge * 0.45 + fig * on * 0.85);
  }
  c *= mix(1.0, smoothstep(0.95, 0.2 - uTunnel * 0.15, v * 1.1), 0.35 + clamp(uTunnel, 0.0, 1.0) * 0.6);
  if (uNod > 0.0) { float lid = clamp(uNod, 0.0, 1.0) * (0.55 + 0.45 * sin(uT * 0.7)) * 0.52; c *= 1.0 - smoothstep(0.5 - lid - 0.05, 0.5 - lid, abs(vUv.y - 0.5)); }
  // 5-MeO-DMT "white-out": the scene dissolves into soft, slowly pulsing white light
  if (uWhite > 0.0) {
    float wv = clamp(uWhite, 0.0, 1.0), pul = 0.9 + 0.1 * sin(uT * 1.1);
    vec3 wc = vec3(1.0, 0.985, 0.95) * pul + 0.03 * vec3(sin(v * 9.0 - uT), sin(v * 9.0 - uT + 2.0), sin(v * 9.0 - uT + 4.0)) * uSafe;
    c = mix(c, wc, wv * (0.55 + 0.45 * smoothstep(0.85, 0.05, v * (1.6 - wv))));
  }
  c *= 1.0 - clamp(uDark, 0.0, 1.0);
  c += (h21(vUv * uRes + fract(uT)) - 0.5) * 0.025;
  o = vec4(c, 1.0);
}`;

  // channel values → shader uniforms. vis = visual intensity 0..1, safe = reduced flashing
  function uniforms(ch, t, vis, safe) {
    const g = (k) => (ch[k] || 0);
    const V = (k, m) => clamp(g(k) * vis, 0, m == null ? 1.5 : m);
    const tint = [1, 1, 1];
    const tw = (k, r, gg, b) => { const a = V(k, 1.2); tint[0] += r * a; tint[1] += gg * a; tint[2] += b * a; };
    tw('warm', 0.12, 0.03, -0.12); tw('purple', 0.1, -0.14, 0.18); tw('red', 0.18, -0.1, -0.1); tw('cool', -0.06, 0.0, 0.09);
    tw('nausea', -0.05, 0.07, -0.08); tw('fairy', -0.08, 0.14, -0.1);
    const hueSpeed = safe ? 0.08 : 0.25;
    return {
      uWarp: V('warp'), uTrace: V('trace', 0.92), uGeoL: V('geoL'), uGeoO: V('geoO'), uKal: V('kal'), uSat: clamp(g('sat') * vis, -0.8, 1.4),
      uHue: V('hue') * 2.2 * Math.sin(t * hueSpeed), uBloom: V('bloom'), uBlur: V('blur', 1), uSharp: V('sharp', 1), uDouble: V('dbl'),
      uZoom: V('zoom', 1.2), uTunnel: V('tunnel'), uNod: clamp(g('nod'), 0, 1), uJit: V('jit') * (safe ? 0.4 : 1), uFold: V('fold'), uWah: V('wah'),
      uPulse: V('pulse'), uGrey: V('grey', 0.9), uShadow: V('shadow', 1), uBreak: V('breakthrough', 1), uSafe: safe ? 0.35 : 1,
      uChroma: V('chroma', 1.2), uWhite: clamp(g('white'), 0, 1.2) * (0.5 + 0.5 * vis),
      uTint: tint
    };
  }

  window.GarageTrips = { DRUGS: DRUGS, CONSUME: CONSUME, THOUGHTS: THOUGHTS, Trips: Trips, phaseOf: phaseOf, total: total, POST_FS: POST_FS, uniforms: uniforms };
})();
