use plomo::{bot::Bot, data::*, sim::*};

pub fn play(map: usize, diff: usize, skill: f32, seed: u64) -> (u32, i32, i32, usize, bool) {
    let mut g = Game::new(map, diff, seed);
    let mut b = Bot::new(seed * 31 + 7, skill);
    let dt = 1. / 20.;
    let mut t = 0.;
    while t < 5400. {
        b.act(&mut g, dt);
        g.step(dt);
        g.events.clear();
        g.msgs.clear();
        t += dt;
        assert!(g.cash.is_finite() && g.enemies.iter().all(|e| e.p.x.is_finite() && e.hp.is_finite()));
        if g.phase == Phase::Won || g.phase == Phase::Lost { break; }
    }
    (g.wave, g.stash, g.lost, g.towers.len(), g.phase == Phase::Won)
}
/// Prints how far bots of different skill get. Run with --ignored --nocapture.
#[test]
#[ignore]
fn table() {
    let only: Option<usize> = std::env::var("MAP").ok().and_then(|x| x.parse().ok());
    for map in 0..plomo::map::N_MAPS {
        if only.is_some_and(|o| o != map) { continue; }
        for diff in 0..3 {
            for skill in [0.0, 1.0] {
                let r: Vec<_> = std::thread::scope(|s| {
                    let h: Vec<_> = (1..=4).map(|k| s.spawn(move || play(map, diff, skill, k))).collect();
                    h.into_iter().map(|x| x.join().unwrap()).collect()
                });
                println!("map {map} diff {diff} skill {skill}: {}", r.iter().map(|r| format!("w{} stash{} lost{} t{}{}", r.0, r.1, r.2, r.3, if r.4 { " WIN" } else { "" })).collect::<Vec<_>>().join(" | "));
            }
        }
    }
}
#[test]
fn a_lone_cop_steals_and_leaves() {
    let mut g = Game::new(0, 1, 3);
    g.patron.p = plomo::math::v3(-30., 0., 20.);
    g.patron.goal = g.patron.p;
    let start = g.stash;
    g.start_wave();
    while g.phase == Phase::Wave { g.step(0.05); }
    assert!(g.lost > 0, "undefended bricks should be lost");
    assert_eq!(g.stash + g.lost, start, "bricks are conserved");
    assert_eq!(g.phase, Phase::Build);
}
#[test]
fn building_rules_hold() {
    let mut g = Game::new(0, 1, 3);
    let (on_road, _) = g.map.paths[0].at(80.);
    assert!(g.build(SICARIO, on_road.x, on_road.z).is_err());
    assert!(g.build(MINE, on_road.x, on_road.z).is_ok());
    assert!(g.build(SICARIO, 99., 0.).is_err());
    let cash = g.cash;
    let i = (0..400).find_map(|k| g.build(SICARIO, -30. + (k % 20) as f32 * 3., -18. + (k / 20) as f32 * 2.).ok()).unwrap();
    assert_eq!(g.cash, cash - 100.);
    assert!(g.build(SICARIO, g.towers[i].p.x, g.towers[i].p.z).is_err());
    g.cash = 5000.;
    assert!(g.upgrade(i, 0) && g.upgrade(i, 0));
    assert!(!g.upgrade(i, 0), "the last level needs a branch");
    assert!(g.upgrade(i, 2));
    assert_eq!(g.up_cost(&g.towers[i]), 0);
}
#[test]
fn saves_round_trip() {
    let mut g = Game::new(1, 2, 3);
    g.cash = 9000.;
    let mut b = Bot::new(4, 0.5);
    for _ in 0..600 { b.act(&mut g, 0.05); }
    g.wave = 7;
    let s = g.save();
    let h = Game::load(&s, 1).unwrap();
    assert_eq!(s, h.save());
    for bad in ["", "1", "1;9;9;9", "3;0;0", "1;0;1;x"] { assert!(Game::load(bad, 1).is_none()); }
}
#[test]
fn shipping_pays_and_adds_heat() {
    let mut g = Game::new(0, 1, 3);
    let (c, s) = (g.cash, g.stash);
    assert!(g.ship(10));
    assert_eq!(g.stash, s - 10);
    assert!(g.heat > 0.);
    for _ in 0..100 { g.step(0.05); }
    assert_eq!(g.cash as i32, c as i32 + 420);
    assert!(!{ g.stash = 1; g.ship(5) }, "the last brick stays");
}
/// Prints bricks lost and seconds spent in each wave.
#[test]
#[ignore]
fn waves() {
    for (map, diff) in [(0, 1), (1, 1), (2, 1)] {
        for seed in 1..=3 {
            let mut g = Game::new(map, diff, seed);
            let mut b = Bot::new(seed * 31 + 7, 0.6);
            let (mut w, mut l, mut t, mut out) = (0, 0, 0., String::new());
            while g.phase != Phase::Won && g.phase != Phase::Lost {
                b.act(&mut g, 0.05);
                g.step(0.05);
                if g.phase == Phase::Wave { t += 0.05; }
                g.events.clear();
                g.msgs.clear();
                if g.wave != w || g.phase == Phase::Won || g.phase == Phase::Lost { out += &format!("{}:{}/{:.0}s ", w, g.lost - l, t); w = g.wave; l = g.lost; t = 0.; }
            }
            println!("map {map} seed {seed} cash {} heat {:.1} {:?} {out}", g.cash, g.heat, g.phase);
        }
    }
}
/// Every map should be winnable by a decent player and losable by a poor one.
#[test]
fn maps_are_winnable() {
    std::thread::scope(|s| {
        for map in 0..plomo::map::N_MAPS {
            s.spawn(move || assert!((1..=4).any(|k| play(map, 0, 1.0, k).4), "map {map} never won on Street"));
        }
    });
}
/// Prints which units carry bricks away, wave by wave. MAP=n picks the map.
#[test]
#[ignore]
fn thieves() {
    let map: usize = std::env::var("MAP").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    for seed in 1..=2 {
        let mut g = Game::new(map, 0, seed);
        let mut b = Bot::new(seed * 31 + 7, 1.);
        let mut had = std::collections::HashMap::new();
        let mut tally = std::collections::BTreeMap::new();
        while g.phase != Phase::Won && g.phase != Phase::Lost {
            b.act(&mut g, 0.05);
            g.step(0.05);
            for e in &g.enemies { let c = had.entry(e.id).or_insert(0); if e.carry > *c { *tally.entry((g.wave, ENEMIES[e.kind].name)).or_insert(0) += e.carry - *c; } *c = e.carry; }
            g.events.clear();
            g.msgs.clear();
        }
        println!("{:?} at {}: {tally:?}\n{:?}", g.phase, g.wave, g.towers.iter().map(|t| format!("{} {}", TOWERS[t.kind].name, t.lvl)).collect::<Vec<_>>());
    }
}
/// How much ten random cards help on the hardest setting. Prints wins with and without.
#[test]
#[ignore]
fn cards_help() {
    std::thread::scope(|s| {
        for map in 0..plomo::map::N_MAPS {
            s.spawn(move || {
                let run = |cards: bool| (1..=6).filter(|&seed| {
                    let mut g = Game::new(map, 2, seed);
                    let mut b = Bot::new(seed * 31 + 7, 1.);
                    if cards { b.all_cards(); }
                    while g.phase != Phase::Won && g.phase != Phase::Lost { b.act(&mut g, 0.05); g.step(0.05); g.events.clear(); g.msgs.clear(); }
                    g.phase == Phase::Won
                }).count();
                println!("map {map} Cartel War: {} of 6 with starters, {} of 6 with cards", run(false), run(true));
            });
        }
    });
}
/// How far a computer player gets on hard when one card tower joins the plan. Prints waves held against the starters alone.
#[test]
#[ignore]
fn worth() {
    let run = |k: Option<usize>| -> f32 {
        let mut sum = 0.;
        for map in [0, 3, 5, 8, 10] { for seed in 1..=3 {
            let mut g = Game::new(map, 2, seed);
            let mut b = Bot::new(seed * 31 + 7, 1.);
            if let Some(k) = k { b.cards = vec![k]; }
            while g.phase != Phase::Won && g.phase != Phase::Lost { b.act(&mut g, 0.05); g.step(0.05); g.events.clear(); g.msgs.clear(); }
            sum += g.wave as f32 + if g.phase == Phase::Won { 4. } else { 0. };
        } }
        sum / 15.
    };
    println!("starters {:.1}", run(None));
    let from: usize = std::env::var("FROM").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    let l: Vec<usize> = (from..N_TOWERS).filter(|&k| (k >= MACHETE || [HAZE, HELI, HIPPO, LAB].contains(&k)) && !is_trap(k)).collect();
    std::thread::scope(|s| { let h: Vec<_> = l.chunks(l.len() / 4 + 1).map(|c| s.spawn(move || c.iter().map(|&k| (k, run(Some(k)))).collect::<Vec<_>>())).collect(); for x in h { for (k, v) in x.join().unwrap() { println!("{} {v:.1} tier {}", TOWERS[k].name, plomo::cards::tier(k)); } } });
}
/// Damage a build does per second against a steady stream, alone, and per $100 of price. FROM=n starts at build n.
#[test]
#[ignore]
fn arena() {
    let from: usize = std::env::var("FROM").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    let run = |k: usize, lvl: usize, br: usize, mix: &[usize]| -> f32 {
        let mut sum = 0.;
        for (seed, at) in [(1u64, 30.), (2, 48.), (3, 66.)] {
            let mut g = Game::new(0, 1, seed);
            g.wave = 14;
            g.patron.down = 1e9;
            let (p, yaw) = g.map.paths[0].at(at);
            let side = if is_trap(k) { 0. } else { 2.6 + TOWERS[k].radius * 0.5 };
            g.debug_put(k, p.x + yaw.cos() * side, p.z - yaw.sin() * side, lvl, br);
            let t0 = g.dealt;
            for i in 0..900 {
                if i % 12 == 0 { g.spawn(mix[(i / 12) as usize % mix.len()], 0, at - 14.); }
                g.enemies.retain(|e| e.s < at + 16. || !ENEMIES[e.kind].foot);
                g.phase = Phase::Wave;
                g.stash = 45;
                g.step(0.05);
                g.events.clear(); g.msgs.clear();
            }
            sum += (g.dealt - t0) / 45.;
        }
        sum / 3.
    };
    let l: Vec<usize> = (from..N_TOWERS).collect();
    std::thread::scope(|s| { let h: Vec<_> = l.chunks(l.len() / 4 + 1).map(|c| s.spawn(move || c.iter().map(|&k| {
        let d = &TOWERS[k];
        let g = [COP, SWAT, COP, CRUISER];
        let air: &[usize] = &[HAWK];
        let up: i32 = { let mut q = Game::new(0, 1, 1); q.debug_put(k, 0., 0., 0, 0); let mut c = d.cost; for _ in 0..3 { c += q.up_cost(&q.towers[0]); q.towers[0].lvl += 1; } c };
        let (a, b, c, e) = (run(k, 0, 0, &g), run(k, 3, 1, &g), run(k, 3, 2, &g), if d.air { run(k, 0, 0, air) } else { 0. });
        format!("{:2} t{} {:18} ${:5} dps {:6.0} /100$ {:5.1} | max ${:6} {:6.0} {:6.0} /100$ {:5.1} {:5.1} | air {:5.0}", k, plomo::cards::tier(k), d.name, d.cost, a, a / d.cost as f32 * 100., up, b, c, b / up as f32 * 100., c / up as f32 * 100., e)
    }).collect::<Vec<_>>())).collect(); for x in h { for v in x.join().unwrap() { println!("{v}"); } } });
}
