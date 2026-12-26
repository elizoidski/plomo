//! Checks every map and every card tower for the things most likely to go wrong.
use plomo::{bot::Bot, data::*, map::*, math::*, sim::*};

#[test]
fn every_map_is_sound() {
    let mut bad: Vec<String> = vec![];
    for id in 0..N_MAPS {
        let g = Game::new(id, 1, 1);
        let m = &g.map;
        let name = INFO[id].name;
        if !(m.door() > 0. && m.door() < 60.) { bad.push(format!("{name}: spawn point {}", m.door())); }
        for p in &m.paths {
            if !(p.len > 75.) { bad.push(format!("{name}: road only {:.0} long", p.len)); }
            // The road ends at the stash, never jumps, and stays on the picture once inside the gate.
            if !(p.at(p.len).0.flat(m.stash) < 7.) { bad.push(format!("{name}: road stops {:.1} from the stash", p.at(p.len).0.flat(m.stash))); }
            let mut last = p.at(0.).0;
            let mut s = 0.;
            while s < p.len {
                let q = p.at(s).0;
                if !(q.flat(last) < 1.6) { bad.push(format!("{name}: road jumps at {s:.0}")); }
                if s > m.door() + 14. { if !(q.x.abs() < HX + 9. && q.z.abs() < HZ + 9.) { bad.push(format!("{name}: road leaves the field at {s:.0}: {:.0},{:.0}", q.x, q.z)); } }
                // Nothing solid stands on it.
                for b in &m.props { if b.block > 0.3 { let d = v3(b.x, 0., b.z).flat(q); if !(d > b.block * 0.8 + 0.5) { bad.push(format!("{name}: {:?} stands on the road at {:.0},{:.0} ({d:.1})", b.mesh, q.x, q.z)); } } }
                last = q;
                s += 1.;
            }
        }
        // Room to build, including close to the road.
        let (mut free, mut near, mut n) = (0, 0, 0);
        let mut z = -HZ;
        while z < HZ { let mut x = -HX; while x < HX { n += 1; if g.blocked(SICARIO, x, z).is_none() { free += 1; if m.road(x, z) < 6. { near += 1; } } x += 1.; } z += 1.; }
        println!("{name}: {:.0}% free, {near} spots by the road, road {:?}, props {}", free as f32 * 100. / n as f32, m.paths.iter().map(|p| p.len as i32).collect::<Vec<_>>(), m.props.len());
        if !(free * 100 / n >= 18) { bad.push(format!("{name}: only {free} of {n} spots are free")); }
        if !(near >= 200) { bad.push(format!("{name}: only {near} spots by the road")); }
        for p in &m.props { if !(p.m.0.iter().all(|x| x.is_finite())) { bad.push(format!("{name}: broken prop")); } }
        for w in 1..=60 { let c = compose(id, w, 5.); if !(!c.is_empty()) { bad.push(format!("{name}: wave {w} is empty")); } assert!(c.iter().all(|x| x.kind < N_ENEMIES)); }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// Each fighting tower, alone by the road with plenty of company, must do its job.
#[test]
fn every_tower_does_something() {
    let mut out = String::new();
    for k in 0..N_TOWERS {
        for branch in 0..=if is_trap(k) { 0 } else { 2 } {
            let mut g = Game::new(0, 1, 9);
            g.cash = 1e6;
            g.quiet = true;
            g.patron.p = v3(-40., 0., -24.);
            g.patron.goal = g.patron.p;
            let q = g.map.paths[0].at(95.).0;
            let mut best = (1e9, 0., 0.);
            for a in 0..64 { for r in 0..30 { let (x, z) = (q.x + (a as f32 * 0.098).cos() * r as f32 * 0.4, q.z + (a as f32 * 0.098).sin() * r as f32 * 0.4); if g.blocked(k, x, z).is_none() && (r as f32) < best.0 { best = (r as f32, x, z); } } }
            assert!(best.0 < 1e8, "{} has nowhere to stand", TOWERS[k].name);
            let i = g.build(k, best.1, best.2).unwrap();
            if branch > 0 { assert!(g.upgrade(i, 0) && g.upgrade(i, 0) && g.upgrade(i, branch), "{} upgrade", TOWERS[k].name); }
            let id = g.towers[i].id;
            g.wave = 8;
            g.phase = Phase::Wave;
            let mut t = 0.;
            let (mut slow, mut moved) = (0., 0.);
            while t < 45. {
                if (t * 20.) as u32 % 30 == 0 && g.enemies.len() < 14 { let n = (t * 20.) as u32 / 30; g.spawn([RIVAL, CRUISER, COP, DRONE, BEARCAT][n as usize % 5], 0, 80.); }
                let before: Vec<(u32, f32)> = g.enemies.iter().map(|e| (e.id, e.s)).collect();
                g.step(0.05);
                for e in &g.enemies { if e.slow > 0.05 || e.stun > 0. { slow += 0.05; } if before.iter().any(|b| b.0 == e.id && b.1 > e.s + 0.01) { moved += 0.05; } assert!(e.p.x.is_finite() && e.hp.is_finite(), "{}", TOWERS[k].name); }
                g.events.clear();
                g.phase = Phase::Wave;
                t += 0.05;
            }
            let kills = g.towers.iter().find(|t| t.id == id).map_or(-1, |t| t.kills as i32);
            let dmg = g.dealt;
            out += &format!("{:22} b{branch} cost {:5} kills {kills:3} damage {dmg:7.0} control {slow:5.1} pushed {moved:4.1}\n", TOWERS[k].name, g.towers.iter().find(|t| t.id == id).map_or(TOWERS[k].cost, |t| t.spent as _));
            if !is_support(k) { assert!(dmg > 60. || slow > 3. || moved > 0.5, "{} (branch {branch}) did nothing", TOWERS[k].name); }
        }
    }
    println!("{out}");
}
#[test]
fn packs_keep_their_word() {
    use plomo::cards::{self, Card, Dry, MAX_STARS, PITY, PITY_SECRET};
    // Every kind has builds, and the chances add up.
    for t in 0..=7 { assert!((0..N_TOWERS).any(|k| cards::tier(k) == t), "kind {t} is empty"); }
    assert_eq!((0..N_TOWERS).filter(|&k| cards::tier(k) == 7).collect::<Vec<_>>(), (SECRET..N_TOWERS).collect::<Vec<_>>());
    assert!((cards::ODDS.iter().sum::<f32>() - 100.).abs() < 0.001);
    let (mut all, mut one, mut stars, mut new, mut early) = (0, 0, 0, 0, 0);
    for seed in 0..200 {
        let mut r = Rng::new(seed * 31 + 1);
        let (mut own, mut dry) = ([0u8; N_TOWERS], Dry::default());
        cards::starters(&mut own);
        let (mut epic, mut secret, mut packs) = (0, 0, 0);
        while own.iter().any(|&v| v == 0) {
            let before = own;
            // What the page keeps must survive being written down and read again.
            let text = own.iter().enumerate().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(",") + &format!(";{};{}", dry.epic, dry.secret);
            assert_eq!(cards::read(&text), (own, dry));
            let v = cards::open(&mut own, &mut dry, &mut r);
            packs += 1;
            assert_eq!(v.len(), cards::PER_PACK);
            for c in &v { match *c {
                Card::New(k) => { assert!(before[k] == 0 && own[k] >= 1); new += 1; }
                Card::Star(k) => { assert!(own[k] > before[k] && own[k] <= MAX_STARS + 1); stars += 1; }
                Card::Pesos(t) => assert!((0..N_TOWERS).all(|j| cards::tier(j) != t || own[j] > MAX_STARS)),
            } }
            if packs <= 10 { early += v.iter().filter(|c| matches!(c, Card::Star(_))).count(); }
            if epic + 1 == PITY && (4..=6).all(|t| (0..N_TOWERS).any(|k| before[k] == 0 && cards::tier(k) == t)) && secret + 1 < PITY_SECRET && v[2].kind() < 7 { assert!(v.iter().any(|c| matches!(c, Card::New(_)) && c.kind() >= 4), "the sure card is a new one"); }
            assert!(v.iter().any(|c| c.kind() >= 3), "always something rare");
            epic = if v.iter().any(|c| c.kind() >= 4) { 0 } else { epic + 1 };
            secret = if v.iter().any(|c| matches!(c, Card::New(k) if cards::tier(*k) == 7)) || (SECRET..N_TOWERS).all(|k| own[k] > 0) { 0 } else { secret + 1 };
            assert!(epic < PITY && secret < PITY_SECRET);
            if one == 0 || packs == 1 { one += 0; }
            assert!(packs <= 5 * PITY_SECRET + 5);
        }
        all += packs;
    }
    println!("packs until everything is found: {}. Duplicates: {} of {} cards, {:.1} in the first ten packs", all / 200, stars, stars + new, early as f32 / 200.);
    assert!(early > 200, "duplicates happen from the start");
    // The chances on the counter are the chances in the packs.
    let mut n = [0f64; cards::KINDS];
    let mut own = [0u8; N_TOWERS];
    cards::starters(&mut own);
    let tries = 400_000;
    for s in 0..tries / 2 { let mut o = own; let mut d = Dry::default(); let mut r = Rng::new(s * 77 + 3); one = 0; for c in cards::open(&mut o, &mut d, &mut r).iter() { n[c.kind() as usize - 1] += 1.; one += 1; } assert_eq!(one, 3); }
    let (a, b) = (cards::odds(&own, 1), cards::odds(&own, cards::LAST));
    for i in 0..cards::KINDS { let want = (a[i] * 2. + b[i]) as f64 / 3.; let got = n[i] / (tries as f64 / 2. * 3.) * 100.; assert!((want - got).abs() < 0.25, "kind {}: said {want:.2}, got {got:.2}", i + 1); }
    assert!((cards::odds(&own, 1)[6] - 0.5).abs() < 0.001 && (cards::odds(&own, 4)[6] - 0.5).abs() < 0.001);
}
/// Every surprise on every map goes off without breaking anything.
#[test]
fn hazards_and_late_waves_hold_up() {
    std::thread::scope(|s| {
        for map in 0..N_MAPS {
            s.spawn(move || {
                let mut g = Game::new(map, 1, 4 + map as u64);
                let mut b = Bot::new(3 + map as u64, 1.);
                b.all_cards();
                let (mut fired, mut peak) = (0, 0);
                let mut t = 0.;
                while t < 4000. && g.wave < 30 {
                    g.cash = g.cash.max(1500.);
                    g.stash = g.stash.max(30);
                    b.act(&mut g, 0.05);
                    g.step(0.05);
                    if g.phase == Phase::Won { g.go_endless(); }
                    fired += g.events.iter().filter(|e| e[0] == Ev::Hazard as u8 as f32).count();
                    peak = peak.max(g.fx.len());
                    g.events.clear();
                    g.msgs.clear();
                    assert!(g.enemies.iter().all(|e| e.p.x.is_finite() && e.p.z.is_finite() && e.hp.is_finite()), "map {map}");
                    assert!(g.shots.len() < 900 && g.fx.len() < 9000 && g.pools.len() < 300, "map {map}: {} shots {} fx", g.shots.len(), g.fx.len());
                    t += 0.05;
                }
                assert!(g.wave >= 30, "map {map} stuck on wave {}", g.wave);
                assert!(INFO[map].hazard == Hazard::None || fired > 3, "map {map}: its surprise went off {fired} times");
                println!("map {map}: reached wave {} after {:.0} s, surprise {fired} times, most particles {peak}", g.wave, t);
            });
        }
    });
}
#[test]
#[ignore]
fn beach_profile() {
    let g = Game::new(7, 1, 1);
    for z in 0..32 { println!("z {z}: {:?}", [-30., -10., 0., 10., 30.].map(|x| (g.map.height(x, z as f32) * 100.).round() / 100.)); }
}
/// Each cheat does what the menu says.
#[test]
fn cheats_work() {
    use plomo::sim::cheat::*;
    let game = |c: u32| { let mut g = Game::new(0, 1, 3); g.cheats = c; g };
    let run = |g: &mut Game, s: f32| { for _ in 0..(s * 30.) as i32 { g.step(1. / 30.); } };
    let mut g = game(CASH | COLD | NO_WAIT); g.heat = 4.; run(&mut g, 0.2); assert!(g.cash >= 999_999. && g.heat == 0.);
    assert!(g.power(0, v3(0., 0., 0.))); run(&mut g, 0.3); assert!(g.power(0, v3(0., 0., 0.)));
    // With nothing built, the police walk in and leave with nothing.
    let lost = |c: u32| { let mut g = game(c); g.wave = 9; g.start_wave(); run(&mut g, 280.); (g.stash, g.lost) };
    assert!(lost(0).1 > 0); assert_eq!(lost(SAFE), (game(0).stash, 0));
    let count = |c: u32| { let mut g = game(c); g.start_wave(); g.spawns.iter().filter(|s| s.1 != BURRO).count() }; assert_eq!(count(TRIPLE), count(0) * 3);
    let mut g = game(ONE_SHOT); g.spawn(TANK, 0, 5.); g.hurt(0, 1., Dt::Bullet, 0); assert!(g.enemies[0].hp <= 0.);
    let mut g = game(ANYWHERE); let p = g.map.paths[0].at(48.).0; assert!(g.blocked(SICARIO, p.x, p.z).is_none()); g.cheats = 0; assert!(g.blocked(SICARIO, p.x, p.z).is_some());
    let far = |c: u32| { let mut g = game(c); g.debug_put(SICARIO, 0., 0., 0, 0); g.stat(&g.towers[0]).range }; assert!((far(FAR) / far(0) - 2.).abs() < 0.01);
    let walk = |c: u32| { let mut g = game(c); g.spawn(COP, 0, 5.); run(&mut g, 4.); g.enemies[0].s - 5. }; assert!((walk(HONEY) / walk(0) - 0.45).abs() < 0.05);
    let mut g = game(BURROS); g.start_wave(); run(&mut g, 10.); assert!(g.enemies.iter().filter(|e| e.kind == BURRO).count() >= 3);
    for m in 0..N_MAPS { let mut g = Game::new(m, 1, 3); g.cheat_do(1); assert_eq!(g.wave, 5); g.cheat_do(2); assert!(g.enemies.iter().any(|e| ENEMIES[e.kind].boss), "map {m} has a boss to call"); for _ in 0..3 { g.cheat_do(0); run(&mut g, 0.5); } assert!(g.enemies.is_empty(), "map {m}"); let s = g.stash; g.cheat_do(3); assert_eq!(g.stash, s + 50); }
}
