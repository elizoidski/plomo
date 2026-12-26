//! Tries to break the game: very long runs, and random input through the same functions the page calls.
//! Run without --release so that overflow and range checks are on.
use plomo::{bot::Bot, map::N_MAPS, math::Rng, sim::*};

/// Endless mode far past the last boss, on every map. Prints how big the lists get.
#[test]
#[ignore]
fn endless_goes_on() {
    let last: u32 = std::env::var("WAVES").ok().and_then(|x| x.parse().ok()).unwrap_or(60);
    std::thread::scope(|s| for map in 0..N_MAPS {
        s.spawn(move || {
            let mut g = Game::new(map, 2, 11 + map as u64);
            let mut b = Bot::new(5 + map as u64, 1.);
            b.all_cards();
            let (mut en, mut fx, mut sh, mut de, mut ev, mut po, mut t) = (0, 0, 0, 0, 0, 0, 0.);
            while g.wave < last && t < 20000. {
                g.cash = g.cash.max(4000.);
                g.stash = g.stash.max(30);
                b.act(&mut g, 0.1);
                g.step(0.1);
                if g.phase == Phase::Won { g.go_endless(); }
                en = en.max(g.enemies.len()); fx = fx.max(g.fx.len()); sh = sh.max(g.shots.len()); de = de.max(g.debris.len()); ev = ev.max(g.events.len()); po = po.max(g.pools.len());
                g.events.clear(); g.msgs.clear();
                t += 0.1;
            }
            println!("map {map}: wave {} after {t:.0} s. most enemies {en}, particles {fx}, shots {sh}, wrecks {de}, events {ev}, pools {po}", g.wave);
            assert!(g.wave >= last, "map {map} got stuck on wave {}", g.wave);
        });
    });
}

/// What the page would write into the input buffer.
fn say(t: &str) { let p = plomo::input(t.len() as u32); unsafe { std::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len()) } }
/// Presses everything at random, with odd window sizes and odd numbers, through the page's own functions.
#[test]
#[ignore]
fn mashing_buttons() {
    use plomo::{data::*, *};
    init();
    let mut r = Rng::new(std::env::var("SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1));
    let n: u32 = std::env::var("STEPS").ok().and_then(|x| x.parse().ok()).unwrap_or(60000);
    new_game(0, 1, 0, 1);
    for i in 0..n {
        let (x, y) = (r.r(-300., 2300.), r.r(-300., 1500.));
        let k = r.i(N_TOWERS + 6) as i32 - 3;
        match r.i(64) {
            0 if r.i(12) == 0 => new_game(r.i(N_MAPS) as u32, r.i(3) as u32, r.i(3) as u32, i),
            1..=9 => { set_build(k, x, y); place(r.i(2) as u32); }
            10..=13 => { click(x, y); }
            14..=17 => { upgrade(r.i(4) as u32); }
            18 => sell(),
            19 => mode(),
            20 => { ship(r.i(80) as i32 - 10); }
            21..=23 => start_wave(),
            24 | 25 => { power(r.i(4) as u32, x, y); }
            26 => patron_mode(),
            27 => patron_to(x, y),
            28 => cancel(),
            29 => hover(x, y),
            30 => cam_drag(x, y, y, x),
            31 => cam_zoom([0., 0.5, 2., 1e9, -1.][r.i(5)]),
            32 => cam_keys(r.r(-9., 9.), r.r(-9., 9.), r.r(-9., 9.), 0.1),
            33 => cam_look(x, y, r.r(0., 200.)),
            34 => endless(),
            35 => tut_next(),
            36 if r.i(9) == 0 => tut_skip(),
            37 => { let l = save(); assert!(l > 0); }
            38 => debug_do(r.i(3) as u32),
            39 if r.i(400) == 0 => debug_run(r.i(24) as u32, 4., i),
            40 => { let t = (0..90).map(|k| format!("{k}:{}", r.i(7) as i32 - 1)).collect::<Vec<_>>().join(",") + &format!(";{};{}", r.i(9), r.i(200)); say(&t); open_pack(i); odds(); set_stars(); }
            41 => { say(["", ";;;", "x:y,,3", "1:99999999999999999999,99999:1;-4;x", "é:1;"][r.i(5)]); open_pack(i); odds(); set_stars(); }
            42 => { thumb(r.i(N_TOWERS) as u32); }
            43 => skeeter(i as f32, r.f(), r.r(0.01, 3.)),
            44 => stash_view(),
            45 if r.i(6) == 0 => set_cheats(if r.i(3) == 0 { 0 } else { r.i(1 << 13) as u32 }),
            46 => cheat_do(r.i(5) as u32),
            47 => debug_place(r.i(N_TOWERS) as u32, r.r(-30., 30.), r.r(-18., 18.), r.i(4) as u32, r.i(3) as u32),
            _ => {}
        }
        let (w, h) = [(1920., 1080.), (390., 844.), (1., 1.), (0., 0.), (5000., 200.)][if r.i(20) == 0 { r.i(5) } else { 0 }];
        frame([0.016, 0.1, 0., 0.05][r.i(4)], [0., 1., 3.][r.i(3)], w, h);
        assert!(hud() > 0);
        events();
        events_done();
    }
}
