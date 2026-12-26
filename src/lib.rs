//! PLOMO, a cartel tower defense game.
//! Everything that decides, moves, builds or aims lives here in Rust. The page only
//! uploads the buffers this module fills, plays sounds for its events and shows its text.
pub mod arsenal;
pub mod arsenal2;
pub mod bot;
pub mod cards;
pub mod data;
pub mod map;
pub mod math;
pub mod mesh;
pub mod names;
pub mod sim;
pub mod tut;
pub mod view;
pub mod view2;

use data::*;
use math::*;
use sim::*;
use view::*;

pub struct App {
    pub g: Game,
    pub cam: Cam,
    pub view: View,
    pub tut: tut::Tut,
    land: Vec<f32>,
    ground: Vec<u8>,
    ghost: Option<(usize, V3)>,
    sel: u32,
    aim: Option<(usize, V3)>,
    patron_pick: bool,
    bot: Option<bot::Bot>,
    text: String,
    evs: Vec<f32>,
    input: String,
    warn: &'static str,
    calm: bool,
    cheats: u32,
}
static mut APP: Option<App> = None;
fn app() -> &'static mut App {
    // Single-threaded WebAssembly: exports never overlap.
    unsafe { (*std::ptr::addr_of_mut!(APP)).as_mut().expect("init first") }
}
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[no_mangle]
pub extern "C" fn init() {
    let g = Game::new(0, 1, 1);
    unsafe {
        *std::ptr::addr_of_mut!(APP) = Some(App {
            g, cam: Cam::new(), view: View::new(), tut: tut::Tut::new(false), land: vec![], ground: vec![], ghost: None, sel: 0, aim: None,
            patron_pick: false, bot: None, text: String::new(), evs: vec![], input: String::new(), warn: "", calm: false, cheats: 0,
        });
    }
}
fn install(a: &mut App, g: Game) {
    a.g = g;
    a.g.cheats = if a.bot.is_some() { 0 } else { a.cheats };
    a.land = a.g.map.terrain();
    a.ground = a.g.map.paint();
    a.ghost = None;
    a.aim = None;
    a.sel = 0;
    a.patron_pick = false;
    a.cam = Cam { w: a.cam.w, h: a.cam.h, ..Cam::new() };
}
/// mode: 0 normal, 1 tutorial, 2 title-screen demo
#[no_mangle]
pub extern "C" fn new_game(map: u32, diff: u32, mode: u32, seed: u32) {
    let a = app();
    let mut g = Game::new(map as usize, diff as usize, seed as u64 + 1);
    a.bot = None;
    if mode == 2 {
        // Fast-forward a self-playing run so the title screen opens mid-battle.
        let mut b = bot::Bot::new(seed as u64 + 5, 0.8);
        b.all_cards();
        g.quiet = true;
        g.cash = 2600.;
        for i in 0..5200 {
            b.act(&mut g, 1. / 20.);
            g.step(1. / 20.);
            if g.wave >= 6 && g.phase == Phase::Wave && g.wave_t > 9. || i > 5000 { break; }
        }
        a.bot = Some(b);
    }
    install(a, g);
    a.tut = tut::Tut::new(mode == 1);
    if mode == 1 { a.g.cheats = 0; a.tut.start(&mut a.g); }
}
#[no_mangle]
pub extern "C" fn frame(dt: f32, speed: f32, w: f32, h: f32) {
    let a = app();
    a.cam.w = w.max(1.);
    a.cam.h = h.max(1.);
    let dt = dt.clamp(0., 0.1);
    if a.g.hitstop > 0. { a.g.hitstop -= dt; }
    let mut left = dt * speed * if a.g.hitstop > 0. { 0.25 } else { 1. };
    while left > 1e-5 {
        let s = left.min(1. / 40.);
        if let Some(b) = a.bot.as_mut() {
            b.act(&mut a.g, s);
            if a.g.phase == Phase::Won { a.g.go_endless(); }
            a.g.stash = a.g.stash.max(20);
        }
        a.g.step(s);
        left -= s;
    }
    a.tut.tick(&mut a.g);
    let menu = a.bot.is_some();
    if menu {
        a.cam.tyaw = (a.g.time * 0.05).sin() * 0.5;
        a.cam.td = 34.;
        a.cam.x = (a.g.time * 0.07).sin() * 9.;
        a.cam.z = (a.g.time * 0.05).cos() * 4.;
    }
    let k = if a.calm { 0. } else { a.g.shake * a.g.shake * 0.5 };
    let t = a.g.time * 40.;
    a.cam.update(dt, v3((t * 1.1).sin() * k, (t * 1.7).cos() * k, (t * 1.3).sin() * k));
    if a.g.props_dirty {
        a.g.props_dirty = false;
        a.evs.extend_from_slice(&[0., 0., 0., 0.]);
    }
    if a.sel != 0 && !a.g.towers.iter().any(|t| t.id == a.sel) { a.sel = 0; }
    let gh = a.ghost.map(|(kind, p)| Ghost { kind, p, ok: a.g.blocked(kind, p.x, p.z).is_none() && a.g.cash >= a.g.cost(kind) as f32 });
    a.warn = match a.ghost { Some((k, p)) => a.g.blocked(k, p.x, p.z).unwrap_or(""), None => "" };
    a.view.frame(&a.g, &a.cam, gh, a.sel, a.aim, menu);
}
// ---------- buffers ----------
#[no_mangle]
pub extern "C" fn land_ptr() -> *const f32 { app().land.as_ptr() }
#[no_mangle]
pub extern "C" fn land_len() -> u32 { app().land.len() as u32 }
#[no_mangle]
pub extern "C" fn ground_ptr() -> *const u8 { app().ground.as_ptr() }
#[no_mangle]
pub extern "C" fn buf_ptr(i: u32) -> *const f32 {
    let v = &app().view;
    match i { 0 => v.inst.as_ptr(), 1 => v.batches.as_ptr() as *const f32, 2 => v.parts.as_ptr(), _ => v.uni.as_ptr() }
}
#[no_mangle]
pub extern "C" fn buf_len(i: u32) -> u32 {
    let v = &app().view;
    (match i { 0 => v.inst.len(), 1 => v.batches.len(), 2 => v.parts.len(), _ => v.uni.len() }) as u32
}
/// Events since the last call: groups of (kind, screen x, screen y, value).
#[no_mangle]
pub extern "C" fn events() -> u32 {
    let a = app();
    let ev = std::mem::take(&mut a.g.events);
    for e in ev {
        let (x, y) = a.cam.screen(v3(e[1], 1.6, e[2]));
        a.evs.extend_from_slice(&[e[0], x, y, e[3]]);
    }
    a.evs.len() as u32
}
#[no_mangle]
pub extern "C" fn events_ptr() -> *const f32 { app().evs.as_ptr() }
#[no_mangle]
pub extern "C" fn events_done() { app().evs.clear(); }
#[no_mangle]
pub extern "C" fn text_ptr() -> *const u8 { app().text.as_ptr() }

// ---------- text for the page ----------
/// Everything fixed: names, prices, descriptions and Tío Skeeter's lines.
#[no_mangle]
pub extern "C" fn catalog() -> u32 {
    let mut s = String::from("{\"towers\":[");
    for (i, t) in TOWERS.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("{{\"tier\":{},\"sup\":{},\"trap\":{},\"name\":\"{}\",\"desc\":\"{}\",\"cost\":{},\"air\":{},\"ground\":{},\"branch\":[[\"{}\",\"{}\"],[\"{}\",\"{}\"]]}}", cards::tier(i), is_support(i), is_trap(i), esc(t.name), esc(t.desc), t.cost, t.air, t.ground, t.branch[0].0, esc(t.branch[0].1), t.branch[1].0, esc(t.branch[1].1));
    }
    s += "],\"powers\":[";
    for (i, p) in POWERS.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("{{\"name\":\"{}\",\"desc\":\"{}\",\"cd\":{}}}", p.name, esc(p.desc), p.cd);
    }
    s += "],\"maps\":[";
    for (i, m) in map::INFO.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("{{\"name\":\"{}\",\"desc\":\"{}\",\"ground\":[{}],\"boss\":\"{}\",\"hint\":\"{}\"}}", esc(m.name), esc(m.desc), m.ground.iter().map(|g| format!("\"{g}\"")).collect::<Vec<_>>().join(","), esc(ENEMIES[local(i, GENERAL)].name), esc(m.hint));
    }
    s += &format!("],\"price\":{},\"pity\":{},\"pity2\":{},\"refund\":{},\"diffs\":[", cards::PRICE, cards::PITY, cards::PITY_SECRET, cards::REFUND);
    for (i, d) in DIFFS.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("\"{}\"", d.0);
    }
    s += "],\"enemies\":[";
    for (i, e) in ENEMIES.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("\"{}\"", e.name);
    }
    s += "],\"tut\":[";
    for (i, l) in tut::LINES.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("[\"{}\",\"{}\",\"{}\"]", l.0, esc(l.1), l.2);
    }
    s += "],\"barks\":[";
    for (i, l) in tut::BARKS.iter().enumerate() {
        if i > 0 { s.push(','); }
        s += &format!("[\"{}\",\"{}\"]", l.0, esc(l.1));
    }
    s += "]}";
    s.pop();
    s += &format!(",\"models\":[{}]}}", mesh::NAMES.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(","));
    app().text = s;
    app().text.len() as u32
}
/// Live numbers for the interface, as JSON.
#[no_mangle]
pub extern "C" fn hud() -> u32 {
    let a = app();
    let g = &mut a.g;
    let phase = match g.phase { Phase::Build => 0, Phase::Wave => 1, Phase::Won => 2, Phase::Lost => 3 };
    let mut s = format!(
        "{{\"cash\":{},\"stash\":{},\"cap\":{},\"lost\":{},\"heat\":{:.2},\"price\":{},\"ship\":{:.1},\"income\":{},\"wave\":{},\"phase\":{},\"count\":{:.1},\"left\":{},\"bribe\":{},\"rage\":{:.1},\"kills\":{},\"earned\":{},\"shipped\":{},\"endless\":{},\"ghost\":{},\"warn\":\"{}\",\"aim\":{},\"pick\":{},\"tut\":{},\"down\":{:.1},\"map\":{},\"diff\":{},\"streak\":{},\"st\":{:.2},\"top\":{},\"burros\":{},\"cds\":[{:.1},{:.1},{:.1},{:.1}]",
        g.cash as i32, g.stash, g.cap, g.lost, g.heat, g.price, g.ship_price(), g.income(), g.wave, phase, g.countdown, g.spawns.len() + g.enemies.len(), g.bribe, g.rage, g.kills, g.earned as i32, g.shipped, g.endless,
        a.ghost.map_or(-1, |x| x.0 as i32), a.warn, a.aim.map_or(-1, |x| x.0 as i32), a.patron_pick, if a.tut.on { a.tut.step as i32 } else { -1 }, g.patron.down.max(0.), g.map.id, g.diff, g.streak, (g.streak_t / 1.5).max(0.), g.top_streak, g.burros, g.cds[0], g.cds[1], g.cds[2], g.cds[3]
    );
    s += ",\"hist\":[";
    s += &g.hist.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    s += "],\"msgs\":[";
    let ms = std::mem::take(&mut g.msgs);
    s += &ms.iter().map(|m| format!("[{},\"{}\"]", m.kind, esc(&m.text))).collect::<Vec<_>>().join(",");
    s += "]";
    if let Some(b) = g.enemies.iter().filter(|e| ENEMIES[e.kind].boss).max_by(|x, y| x.max.total_cmp(&y.max)) {
        s += &format!(",\"boss\":[\"{}\",{:.3}]", ENEMIES[b.kind].name, b.hp / b.max);
    }
    if g.phase == Phase::Build {
        let w = g.wave + 1;
        let mut tot = [0u32; N_ENEMIES];
        for x in compose(g.map.id, w, g.heat) { tot[x.kind] += x.n; }
        s += ",\"next\":[";
        s += &tot.iter().enumerate().filter(|x| *x.1 > 0).map(|(k, n)| format!("[{k},{n}]")).collect::<Vec<_>>().join(",");
        s += &format!("],\"title\":\"{}\"", if w as usize <= CHATTER.len() { CHATTER[w as usize - 1].0 } else { "Endless" });
    }
    if let Some(t) = g.towers.iter().find(|t| t.id == a.sel) {
        let st = g.stat(t);
        let (y, h) = Game::yields(t);
        let mut up = String::new();
        if t.lvl < 2 && !is_trap(t.kind) {
            let n = Tower { lvl: t.lvl + 1, ..Tower::plain(t.kind, t.p, 0.) };
            let q = g.stat(&n);
            up = format!(",\"n\":[{:.0},{:.1},{:.2},{}]", q.dmg, q.range, q.every, Game::yields(&n).0);
        }
        s += &format!(
            ",\"sel\":{{\"id\":{},\"kind\":{},\"lvl\":{},\"branch\":{},\"cost\":{},\"sell\":{},\"kills\":{},\"mode\":{},\"dmg\":{:.0},\"range\":{:.1},\"every\":{:.2},\"yield\":{},\"heat\":{:.2},\"hp\":{:.2},\"down\":{:.0},\"buff\":{}{}}}",
            t.id, t.kind, t.lvl, t.branch, g.up_cost(t), g.sell_value(t), t.kills, t.mode, st.dmg, st.range, st.every, y, h, t.hp / t.max, t.down.max(0.), t.buff, up
        );
    }
    s.push('}');
    a.text = s;
    a.text.len() as u32
}
#[no_mangle]
pub extern "C" fn save() -> u32 {
    let a = app();
    a.text = a.g.save();
    a.text.len() as u32
}
/// Reserves room for `n` bytes the page wants to pass in.
#[no_mangle]
pub extern "C" fn input(n: u32) -> *mut u8 {
    let a = app();
    a.input = " ".repeat(n as usize);
    a.input.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn load(seed: u32) -> u32 {
    let a = app();
    match Game::load(&a.input.clone(), seed as u64 + 1) {
        Some(g) => {
            a.bot = None;
            a.tut = tut::Tut::new(false);
            install(a, g);
            a.g.countdown = 45.;
            1
        }
        None => 0,
    }
}
// ---------- camera ----------
/// No camera shake, for people who ask their device for less motion.
#[no_mangle]
pub extern "C" fn calm(on: u32) { app().calm = on != 0; }
#[no_mangle]
pub extern "C" fn cam_drag(x0: f32, y0: f32, x1: f32, y1: f32) {
    let a = app();
    let (p, q) = (a.cam.ground(x0, y0), a.cam.ground(x1, y1));
    let d = p - q;
    let l = d.len();
    let d = if l > 12. { d * (12. / l) } else { d };
    a.cam.x += d.x;
    a.cam.z += d.z;
    a.tut.moved += (x1 - x0).abs() + (y1 - y0).abs();
}
#[no_mangle]
pub extern "C" fn cam_keys(x: f32, z: f32, r: f32, dt: f32) {
    let a = app();
    let k = a.cam.d * 0.9 * dt;
    let (s, c) = a.cam.yaw.sin_cos();
    a.cam.x += (x * c + z * s) * k;
    a.cam.z += (-x * s + z * c) * k;
    a.cam.tyaw += r * dt * 1.8;
    a.tut.moved += (x.abs() + z.abs()) * dt * 400.;
}
#[no_mangle]
pub extern "C" fn cam_zoom(f: f32) {
    let a = app();
    a.cam.td = (a.cam.td * f).clamp(11., 62.);
    a.tut.moved += 40.;
}
#[no_mangle]
pub extern "C" fn cam_look(x: f32, z: f32, d: f32) {
    let c = &mut app().cam;
    c.x = x;
    c.z = z;
    c.td = d;
}
/// Shifts the picture so panels do not cover the middle of the action.
#[no_mangle]
pub extern "C" fn cam_shift(s: f32) { app().cam.shift = s; }
#[no_mangle]
pub extern "C" fn stash_view() {
    let a = app();
    let s = a.g.map.stash;
    a.cam.x = s.x;
    a.cam.z = s.z;
    a.cam.td = 20.;
}
// ---------- player actions ----------
#[no_mangle]
pub extern "C" fn hover(x: f32, y: f32) {
    let a = app();
    let p = a.cam.ground(x, y);
    if let Some(g) = &mut a.ghost { g.1 = p; }
    if let Some(g) = &mut a.aim { g.1 = p; }
}
#[no_mangle]
pub extern "C" fn set_build(k: i32, x: f32, y: f32) {
    let a = app();
    a.aim = None;
    a.patron_pick = false;
    a.sel = 0;
    let p = a.cam.ground(x, y);
    a.ghost = if k >= 0 && (k as usize) < N_TOWERS { Some((k as usize, p)) } else { None };
}
/// Places the ghost. 1 = built, 0 = refused.
#[no_mangle]
pub extern "C" fn place(keep: u32) -> u32 {
    let a = app();
    let Some((k, p)) = a.ghost else { return 0 };
    match a.g.build(k, p.x, p.z) {
        Ok(_) => {
            if keep == 0 || a.g.cash < a.g.cost(k) as f32 { a.ghost = None; }
            1
        }
        Err(e) => {
            a.g.say(3, e);
            a.g.ev(Ev::Deny, p, 0.);
            0
        }
    }
}
/// Click on the world with nothing in hand. Returns 1 if something was selected.
#[no_mangle]
pub extern "C" fn click(x: f32, y: f32) -> u32 {
    let a = app();
    let p = a.cam.ground(x, y);
    if let Some((k, _)) = a.aim {
        if !a.g.power(k, p) { a.g.ev(Ev::Deny, p, 0.); }
        a.aim = None;
        return 1;
    }
    if a.patron_pick {
        a.patron_pick = false;
        send(a, p);
        return 1;
    }
    let mut b = (1e9, 0);
    for t in &a.g.towers {
        // Compare on screen so tall builds are easy to hit.
        let h = match t.kind { SNIPER => 2.6, PARCA | PUERTA | TITAN | CERBERO | SOLNEGRO | CASTILLO | CAMPANA | TIEMPO => 1.8, TREBUCHET | QUETZAL | GOLDDRAGON | TESLA | ICECREAM => 1.2, _ => 0.6 };
        let (sx, sy) = a.cam.screen(t.p + v3(0., h, 0.));
        let (ex, _) = a.cam.screen(t.p + v3(0., h, 0.) + a.cam.right * (TOWERS[t.kind].radius * 1.15));
        let r = (ex - sx).abs().max(16.);
        let d = ((sx - x).powi(2) + ((sy - y) * if t.kind == SNIPER { 0.6 } else { 1. }).powi(2)).sqrt() / r;
        if d < 1. && d < b.0 { b = (d, t.id); }
    }
    a.sel = b.1;
    (b.1 != 0) as u32
}
fn send(a: &mut App, p: V3) {
    a.g.patron.goal = v3(p.x.clamp(-map::HX, map::HX), 0., p.z.clamp(-map::HZ, map::HZ));
}
#[no_mangle]
pub extern "C" fn patron_to(x: f32, y: f32) {
    let a = app();
    let p = a.cam.ground(x, y);
    send(a, p);
}
#[no_mangle]
pub extern "C" fn patron_mode() {
    let a = app();
    a.ghost = None;
    a.aim = None;
    a.patron_pick = !a.patron_pick;
    // The build's panel would cover the ground he should walk to.
    a.sel = 0;
}
#[no_mangle]
pub extern "C" fn cancel() {
    let a = app();
    a.ghost = None;
    a.aim = None;
    a.patron_pick = false;
    a.sel = 0;
}
#[no_mangle]
pub extern "C" fn power(k: u32, x: f32, y: f32) -> u32 {
    let a = app();
    let k = k as usize;
    let p = a.cam.ground(x, y);
    if a.g.cds[k] > 0. {
        a.g.ev(Ev::Deny, p, 0.);
        return 0;
    }
    a.ghost = None;
    a.patron_pick = false;
    if k < 2 {
        a.sel = 0;
        a.aim = if a.aim.is_some_and(|q| q.0 == k) { None } else { Some((k, p)) };
        return 2;
    }
    if a.g.power(k, a.g.map.stash) { return 1; }
    let why = if k == 2 { "Needs at least 4 bricks in the stash" } else if a.g.heat < 0.05 { "No heat to bribe away" } else { "Not enough cash for the bribe" };
    a.g.say(3, why);
    a.g.ev(Ev::Deny, p, 0.);
    0
}
#[no_mangle]
pub extern "C" fn upgrade(branch: u32) -> u32 {
    let a = app();
    let Some(i) = a.g.towers.iter().position(|t| t.id == a.sel) else { return 0 };
    let ok = a.g.upgrade(i, branch as usize);
    if !ok { a.g.ev(Ev::Deny, v3(0., 0., 0.), 0.); }
    ok as u32
}
#[no_mangle]
pub extern "C" fn sell() {
    let a = app();
    if let Some(i) = a.g.towers.iter().position(|t| t.id == a.sel) { a.g.sell(i); }
    a.sel = 0;
}
#[no_mangle]
pub extern "C" fn mode() {
    let a = app();
    if let Some(t) = a.g.towers.iter_mut().find(|t| t.id == a.sel) { t.mode = (t.mode + 1) % 3; }
}
#[no_mangle]
pub extern "C" fn ship(n: i32) -> u32 {
    let a = app();
    let ok = a.g.ship(n);
    if !ok { a.g.ev(Ev::Deny, v3(0., 0., 0.), 0.); }
    ok as u32
}
#[no_mangle]
pub extern "C" fn start_wave() {
    let a = app();
    // During the first lessons the wave button waits for its turn.
    if a.tut.on && a.tut.step < 5 { a.g.say(3, "Listen to Tío Skeeter first"); return; }
    a.g.start_wave();
}
#[no_mangle]
pub extern "C" fn endless() { app().g.go_endless(); }
#[no_mangle]
pub extern "C" fn tut_next() { let a = app(); a.tut.next(&mut a.g); }
#[no_mangle]
pub extern "C" fn tut_skip() { let a = app(); a.tut.on = false; if a.g.phase == Phase::Build { a.g.countdown = 45.; } }
// ---------- cards ----------
/// Real chances of the next card and of the last card in a pack. What you own is in the input buffer.
#[no_mangle]
pub extern "C" fn odds() -> u32 {
    let a = app();
    let (own, dry) = cards::read(&a.input);
    let f = |x: [f32; cards::KINDS]| x.iter().map(|v| format!("{v:.1}")).collect::<Vec<_>>().join(",");
    let last = if dry.secret + 1 >= cards::PITY_SECRET { 7 } else if dry.epic + 1 >= cards::PITY { 4 } else { cards::LAST };
    a.text = format!("{{\"card\":[{}],\"last\":[{}]}}", f(cards::odds(&own, 1)), f(cards::odds(&own, last)));
    a.text.len() as u32
}
/// Opens a pack: each card is [what, build], where what is 0 new, 1 a gold star, 2 pesos back.
#[no_mangle]
pub extern "C" fn open_pack(seed: u32) -> u32 {
    let a = app();
    let (mut own, mut dry) = cards::read(&a.input);
    let v = cards::open(&mut own, &mut dry, &mut Rng::new(seed as u64 + 1));
    let l: Vec<String> = v.iter().map(|c| match c { cards::Card::New(k) => format!("[0,{k}]"), cards::Card::Star(k) => format!("[1,{k}]"), cards::Card::Pesos(t) => format!("[2,{t}]") }).collect();
    a.text = format!("{{\"cards\":[{}],\"dry\":[{},{}]}}", l.join(","), dry.epic, dry.secret);
    a.text.len() as u32
}
/// Turns cheats on and off, for the run that is on and for the ones after it. Lessons and the title screen stay clean.
#[no_mangle]
pub extern "C" fn set_cheats(bits: u32) {
    let a = app();
    a.cheats = bits;
    if a.bot.is_none() && !a.tut.on { a.g.cheats = bits; }
}
#[no_mangle]
pub extern "C" fn cheat_do(what: u32) { app().g.cheat_do(what); }
/// Gold stars for the game that is running, from the same text.
#[no_mangle]
pub extern "C" fn set_stars() {
    let a = app();
    let (own, _) = cards::read(&a.input);
    for k in 0..N_TOWERS { a.g.stars[k] = own[k].saturating_sub(1); }
}
/// Draws the opening from the poses in the input buffer (16 floats each, as text).
#[no_mangle]
pub extern "C" fn cards_view(n: u32, asp: f32, time: f32) {
    let a = app();
    let v: Vec<f32> = a.input.split(',').map(|x| x.trim().parse().unwrap_or(0.)).collect();
    a.view.cards(&v, (n as usize).min(v.len() / 16), asp, time);
}
#[no_mangle]
pub extern "C" fn thumb(k: u32) { app().view.thumb(k as usize); }
#[no_mangle]
pub extern "C" fn skeeter(t: f32, talk: f32, asp: f32) { app().view.skeeter(t, talk, asp); }
/// Test hook: jump ahead with the built-in player so later waves can be looked at.
#[no_mangle]
pub extern "C" fn debug_run(wave: u32, wave_t: f32, seed: u32) {
    let a = app();
    let mut b = bot::Bot::new(seed as u64, 1.);
    b.all_cards();
    a.g.quiet = true;
    for _ in 0..120000 {
        a.g.cash = a.g.cash.max(900.);
        a.g.stash = a.g.stash.max(30);
        b.act(&mut a.g, 1. / 20.);
        a.g.step(1. / 20.);
        if a.g.wave >= wave && a.g.phase == Phase::Wave && a.g.wave_t > wave_t { break; }
    }
    a.g.quiet = false;
}
/// Test hook: every kind of unit this map can send, spread along its first road.
#[no_mangle]
pub extern "C" fn debug_parade(from: f32, gap: f32) -> u32 {
    let g = &mut app().g;
    let mut l: Vec<usize> = (1..=45).flat_map(|w| compose(g.map.id, w, 5.)).map(|x| x.kind).collect();
    l.sort();
    l.dedup();
    // A negative start shows only the units that are special to this map.
    if from < 0. { l.retain(|k| *k >= ALPINE); }
    let from = from.abs();
    for (i, k) in l.iter().enumerate() { g.spawn(*k, 0, from + i as f32 * gap); }
    let p = g.map.paths[0].at(from + l.len() as f32 * gap * 0.5).0;
    (app().cam.x, app().cam.z) = (p.x, p.z);
    l.len() as u32
}
/// Test hook: 0 sets off the map's surprise soon, 1 sends a golden burro, 2 pops every burro.
#[no_mangle]
pub extern "C" fn debug_do(what: u32) {
    let a = app();
    let g = &mut a.g;
    match what {
        9 => panic!("asked to"),
        0 => g.hazard_t = 0.,
        1 => {
            let at = g.map.paths[0].len * 0.45;
            g.spawn(BURRO, 0, at);
            let p = g.map.paths[0].at(at + 1.).0;
            (a.cam.x, a.cam.z) = (p.x, p.z);
        }
        _ => for i in 0..g.enemies.len() { if g.enemies[i].kind == BURRO { g.hurt(i, 1e6, Dt::Pierce, 0); } }
    }
}
/// Test hook: a finished build at a spot, no questions asked.
#[no_mangle]
pub extern "C" fn debug_place(k: u32, x: f32, z: f32, lvl: u32, branch: u32) { app().g.debug_put((k as usize).min(N_TOWERS - 1), x, z, lvl.min(3) as usize, branch.min(2) as usize); }
