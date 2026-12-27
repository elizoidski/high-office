// HIGH OFFICE — automated fight tests: they press real buttons in a real fight with no window or sound card.
use crate::fighter::*;
use crate::game::{Game, TEST_MODE};
use crate::input::{A, NA};

const DT: f32 = 1.0 / 60.0;

/// A round that is already running, `gap` pixels apart, against an opponent who does nothing.
fn ring(gap: f32) -> Game {
    TEST_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut g = Game::new();
    crate::gfx::seed_rng(77);
    g.ladder_index = 3;
    g.start_fight();
    for _ in 0..140 { tick(&mut g, &[]); }
    assert_eq!(g.fight_phase, "fight");
    g.fs[1].ctrl = Ctrl::None;
    g.fs[0].x = 800.0; g.fs[1].x = 800.0 + gap;
    g.fs[1].max_hp = 1e6; g.fs[1].hp = 1e6;
    g.stash.pickups.clear();
    g
}
fn tick(g: &mut Game, held: &[A]) {
    let mut now = [false; NA];
    for a in held { now[*a as usize] = true; }
    g.t += DT; g.dt = DT; g.state_t += DT;
    g.input.begin_frame(g.t, now);
    g.sim_step(DT);
}
/// Mash a pattern: each entry is held for `on` frames, then released for `off` frames. Returns the states seen and the best combo.
fn mash(g: &mut Game, pat: &[&[A]], on: usize, off: usize, hold: &[A], tail: usize) -> (Vec<&'static str>, i32) {
    let mut seen: Vec<&'static str> = vec![]; let mut act = 0; let mut best = 0;
    let mut one = |g: &mut Game, h: &[A]| {
        let mut all = h.to_vec(); all.extend_from_slice(hold);
        tick(g, &all);
        let f = &g.fs[0];
        if f.act_id != act { act = f.act_id; seen.push(f.jump_tag.filter(|_| f.state == "jump").unwrap_or(f.state)); }
        best = best.max(f.combo);
    };
    for p in pat { for _ in 0..on { one(g, p); } for _ in 0..off { one(g, &[]); } }
    for _ in 0..tail { one(g, &[]); }
    (seen, best)
}
const J: &[A] = &[A::Punch]; const K: &[A] = &[A::Kick]; const U: &[A] = &[A::Special]; const I: &[A] = &[A::Super];

#[test]
fn mashing_punch_plays_the_whole_auto_string() {
    let mut g = ring(110.0);
    let (seen, best) = mash(&mut g, &[J; 14], 3, 4, &[], 30);
    assert!(seen.starts_with(&["punch", "punch", "punch", "flurry", "cannon"]), "{seen:?}");
    assert!(best >= 8, "combo {best} {seen:?}");
}
#[test]
fn holding_forward_and_mashing_never_dead_ends() {
    let mut g = ring(130.0);
    let (seen, best) = mash(&mut g, &[J; 6], 3, 5, &[A::Right], 20);
    assert!(seen.starts_with(&["fpunch", "fpunch2", "backfist"]), "{seen:?}");
    assert!(best >= 3, "{best}");
}
#[test]
fn kick_routes_branch() {
    let (seen, best) = mash(&mut ring(120.0), &[K; 5], 3, 6, &[], 10);
    assert!(seen.starts_with(&["kick", "roundhouse", "tornado"]), "{seen:?}");
    assert!(best >= 3, "{best}");
    let (seen, best) = mash(&mut ring(120.0), &[K, J, K], 3, 8, &[], 20);
    assert!(seen.starts_with(&["kick", "elbow", "knee"]), "{seen:?}");
    assert!(best >= 3, "{best}");
}
#[test]
fn launcher_into_air_combo_by_holding_up() {
    let mut g = ring(105.0);
    let mut pat: Vec<&[A]> = vec![&[A::Down, A::Punch]];
    pat.extend([&[A::Up][..], &[A::Up], &[A::Up]]);
    pat.extend([J, J, K, K]);
    let (seen, best) = mash(&mut g, &pat, 4, 6, &[], 40);
    assert_eq!(seen[0], "heavy"); assert_eq!(seen[1], "sjump", "{seen:?}");
    assert!(best >= 4, "combo {best} {seen:?}");
}
#[test]
fn strings_flow_when_they_miss() {
    let mut g = ring(700.0);
    let (seen, best) = mash(&mut g, &[J, J, K], 3, 9, &[], 30);
    assert_eq!(best, 0);
    assert_eq!(seen, ["punch", "punch", "kick"], "{seen:?}");
}
#[test]
fn presses_during_freeze_frames_are_kept() {
    let mut g = ring(100.0);
    tick(&mut g, J);
    for _ in 0..30 { if g.hitstop > 0.0 { break; } tick(&mut g, &[]); }
    assert!(g.hitstop > 0.0);
    g.hitstop = 0.25; // a long freeze: press down+punch at its start and let go straight away
    tick(&mut g, &[A::Down, A::Punch]);
    for _ in 0..40 { tick(&mut g, &[]); if g.fs[0].state == "heavy" { return; } }
    panic!("the launcher pressed during the freeze never came out: {}", g.fs[0].state);
}
#[test]
fn special_cancels_into_super() {
    let mut g = ring(100.0);
    g.fs[0].meter = 100.0;
    let (seen, _) = mash(&mut g, &[J, U, I, I, I, I], 3, 7, &[], 60);
    assert!(seen.contains(&"special") && seen.contains(&"super"), "{seen:?}");
}
#[test]
fn dash_becomes_a_run_and_run_attacks() {
    let mut g = ring(900.0);
    for h in [&[A::Right][..], &[], &[A::Right]] { for _ in 0..3 { tick(&mut g, h); } }
    for _ in 0..20 { tick(&mut g, &[A::Right]); }
    assert!(g.fs[0].run, "{}", g.fs[0].state);
    assert!(g.fs[0].vx > WALK * 1.3);
    tick(&mut g, &[A::Right, A::Punch]); tick(&mut g, &[]);
    assert_eq!(g.fs[0].state, "shoulder");
}
#[test]
fn recovery_can_be_blocked_out_of() {
    let mut g = ring(700.0);
    let d = atk("heavy").unwrap();
    tick(&mut g, &[A::Down, A::Punch]);
    let mut n = 0;
    while g.fs[0].state != "block" && n < 90 { tick(&mut g, &[A::Block]); n += 1; }
    assert!((n as f32) * DT < d.total() - 0.05, "{n} frames");
    assert!((n as f32) * DT > d.s + d.a, "{n} frames");
}
/// Random mashing against someone who never blocks must still let them out in the end.
#[test]
fn no_endless_combos() {
    let mut worst = 0;
    for seed in 0..12u64 {
        let mut g = ring(110.0);
        let mut s = seed * 7919 + 13;
        let mut r = move |n: u64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % n };
        for _ in 0..1500 {
            let mut h = vec![];
            for a in [A::Punch, A::Kick, A::Special, A::Super] { if r(5) == 0 { h.push(a); } }
            for a in [A::Right, A::Up, A::Down] { if r(3) == 0 { h.push(a); } }
            for _ in 0..3 { tick(&mut g, &h); worst = worst.max(g.fs[0].combo); }
            if (g.fs[1].x - g.fs[0].x).abs() > 500.0 { g.fs[0].x = 900.0; g.fs[1].x = 1000.0; }
        }
        assert!(g.fs[0].x.is_finite() && g.fs[1].y.is_finite());
    }
    println!("longest random combo: {worst}");
    assert!(worst < 45, "a {worst}-hit combo should not be possible by mashing");
}
/// The computer plays both sides against every opponent: nobody gets stuck and every round ends.
#[test]
fn computer_fights_finish() {
    let mut line = String::new();
    for lv in 0..20 {
        TEST_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
        let mut g = Game::new();
        crate::gfx::seed_rng(900 + lv as u64);
        g.ladder_index = lv;
        g.start_fight();
        g.fs[0].ctrl = Ctrl::Ai; g.fs[0].ai = Some(Box::new(Ai::new(12, "normal")));
        let (mut t, mut best, mut stuck, mut last) = (0.0f32, [0, 0], 0.0f32, "");
        while g.wins == [0, 0] && t < 130.0 {
            tick(&mut g, &[]); t += DT;
            for i in 0..2 { best[i] = best[i].max(g.fs[i].combo); assert!(g.fs[i].x.is_finite() && g.fs[i].y.is_finite() && g.fs[i].vx.is_finite()); }
            if g.fs[0].state == last && !matches!(last, "idle" | "walk" | "block" | "crouchBlock" | "greenout" | "dizzy") { stuck += DT; } else { stuck = 0.0; last = g.fs[0].state; }
            assert!(stuck < 6.0, "stuck in {last}");
        }
        assert!(t < 125.0, "level {lv}: no winner after {t}s");
        line += &format!("{lv}:{}w {:.0}s x{}/{}  ", if g.wins[0] > 0 { "p" } else { "e" }, t, best[0], best[1]);
    }
    println!("{line}");
}
/// The routes the move list teaches must really connect. Prints the hit counts so tuning changes are easy to see.
#[test]
fn long_routes_connect() {
    let (dj, dk): (&[A], &[A]) = (&[A::Down, A::Punch], &[A::Down, A::Kick]);
    let up: &[A] = &[A::Up];
    let routes: [(&str, Vec<&[A]>, i32); 6] = [
        ("jab > launcher > air chain", vec![J, J, dj, up, J, J, K, K], 6),
        ("closer > sky", vec![J, J, K, up, J, J, K, K], 6),
        ("K K K > sky", vec![K, K, K, up, J, J, K, K], 6),
        ("K J K > sky", vec![K, J, K, up, J, J, K, K], 6),
        ("sweep > low rise > sky", vec![dk, dk, up, J, J, K, K], 5),
        ("rush > dash cancel > launcher > sky", vec![&[A::Right, A::Punch], &[A::Right, A::Punch], &[A::Right], &[A::Right], dj, up, J, J, K, K], 5),
    ];
    let mut bad = vec![];
    for (name, pat, want) in routes {
        let mut best = (0, 0); let mut how = vec![];
        for off in 4..13 { // a range of human rhythms
            let mut g = ring(110.0); g.fs[0].meter = 60.0;
            let (seen, n) = mash(&mut g, &pat, 3, off, &[], 60);
            if n > best.0 { best = (n, off); how = seen; }
        }
        println!("{name}: {} hits (pressing every {} frames) {how:?}", best.0, best.1 + 3);
        if best.0 < want { bad.push((name, best.0, want)); }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
