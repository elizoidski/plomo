//! The game itself: enemies, towers, shots, money, heat and waves.
use crate::data::*;
use crate::map::{Map, HX, HZ, N_MAPS};
use crate::math::*;
use crate::mesh::Mesh;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Build,
    Wave,
    Won,
    Lost,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Dt {
    Bullet,
    Pierce,
    Blast,
    Fire,
}
/// Sound and interface events read by the page.
#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Ev {
    Rifle = 1, Fifty, Launch, Boom, Sniper, Flame, Thump, Missile, Cash, Grab, Lost, Wave, Boss, Build, Upgrade, Sell, Deny,
    Power, Hippo, Win, Lose, Down, Plane, Haze, Popup, Clear, Say, Drop, Heli, Gold, Hit,
    Hazard, Zap, Splat, Bark, Slash, Laser, Freeze, Beam, Bees, Magnet, Chomp, Peso, Bass, Water, Bonk, Burro, Combo,
    Bell = 50, Honk, Whistle, Croak, Roar, Clock, Reap, Void, Splash,
}

pub struct Enemy {
    pub id: u32,
    pub kind: usize,
    pub path: usize,
    pub s: f32,
    pub off: f32,
    pub p: V3,
    pub yaw: f32,
    pub hp: f32,
    pub max: f32,
    pub slow: f32,
    pub trip: f32,
    pub burn: f32,
    pub burn_t: f32,
    pub stun: f32,
    pub carry: i32,
    pub back: bool,
    pub hover: f32,
    pub cd: f32,
    pub flash: f32,
    pub phase: f32,
    pub seen: f32,
    pub dropped: bool,
    pub aim: f32,
    pub paid: f32,
    pub tick: f32,
    /// Where an aircraft came from.
    pub from: V3,
    pub poison: f32,
    pub poison_t: f32,
    /// Armor eaten away for this long.
    pub melt: f32,
    /// Shove along the road, in units per second.
    pub push: f32,
    pub ice: f32,
    /// Held in the air: time left, total, damage on landing, who did it. Taken means gone for good.
    pub lift: f32,
    pub lift_max: f32,
    pub lift_dmg: f32,
    pub lift_src: u32,
    pub taken: bool,
}
/// Dogs, jaguars and small drones that leave their post to hunt.
#[derive(Clone)]
pub struct Pet {
    pub p: V3,
    pub v: V3,
    pub yaw: f32,
    pub cd: f32,
    pub phase: f32,
    pub busy: bool,
}
/// Something that shows up for a moment: a croc, a visiting saucer, an old ghost.
pub struct Guest {
    pub mesh: Mesh,
    pub p: V3,
    pub yaw: f32,
    pub t: f32,
    pub max: f32,
}
/// Something that leaves its build and travels: a tire, a truck, a train, a tornado or a slipper.
pub struct Roam {
    pub kind: usize,
    pub path: usize,
    pub s: f32,
    pub p: V3,
    pub yaw: f32,
    pub sp: f32,
    /// Seconds left, and how long it lasts in all.
    pub t: f32,
    pub max: f32,
    pub r: f32,
    pub dmg: f32,
    pub src: u32,
    pub tick: f32,
    pub hit: Vec<u32>,
    pub from: V3,
    pub dir: V3,
    pub big: bool,
}
/// The satellite's beam.
pub struct Beam {
    pub p: V3,
    pub t: f32,
    pub max: f32,
    pub src: u32,
    pub tick: f32,
    pub r: f32,
    pub dps: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Bird {
    pub p: V3,
    pub v: V3,
    pub yaw: f32,
    pub cd: f32,
    pub rk: f32,
}
pub struct Tower {
    pub id: u32,
    pub kind: usize,
    pub p: V3,
    pub lvl: usize,
    pub branch: usize,
    pub hp: f32,
    pub max: f32,
    pub down: f32,
    pub cd: f32,
    pub cd2: f32,
    pub yaw: f32,
    pub recoil: f32,
    pub kills: u32,
    pub spent: i32,
    pub mode: u8,
    pub man: usize,
    pub target: u32,
    pub born: f32,
    pub birds: [Bird; 2],
    pub buff: bool,
    pub pets: Vec<Pet>,
    /// Boosts from trucks, bands and radars nearby.
    pub b_rate: f32,
    pub b_dmg: f32,
    pub b_range: f32,
    pub sees: bool,
    pub spin: f32,
}
impl Tower {
    pub fn plain(kind: usize, p: V3, yaw: f32) -> Tower {
        let hp = if kind == NAILS { 55. } else { TOWERS[kind].hp };
        let bird = Bird { p: v3(p.x, 0.5, p.z), yaw, ..Default::default() };
        Tower { id: 0, kind, p, lvl: 0, branch: 0, hp, max: hp, down: 0., cd: if kind == HIPPO { 3. } else { 0.3 }, cd2: 1., yaw, recoil: 0., kills: 0, spent: 0, mode: 0, man: 0, target: 0, born: -9., birds: [bird; 2], buff: false, pets: vec![], b_rate: 1., b_dmg: 1., b_range: 1., sees: false, spin: 0. }
    }
    /// How many animals or drones live here.
    pub fn pack(&self) -> usize {
        match (self.kind, self.branch) { (DOGS, 2) => 5, (DOGS, _) => 3, (JAGUAR, 2) => 2, (JAGUAR, _) => 1, (DRONES, 1) => 7, (DRONES, _) => 4, (GANSOS, 2) => 7, (GANSOS, _) => 4, (CHUPA, 2) => 2, (CHUPA, _) => 1, (AGUILAS, 1) => 5, (AGUILAS, _) => 3, _ => 0 }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Sk {
    Rocket,
    Missile,
    Mortar,
    Grenade,
    Bomb,
    Bomblet,
    TankShell,
    Pod,
    Bottle,
    Coconut,
    Scoop,
    Bee,
    Gas,
    Boulder,
    Katy,
    Round,
    Nuke,
    Lava,
    Melon,
    Cohete,
    Skull,
    Slam,
}
impl Sk {
    pub fn lobbed(self) -> bool { !matches!(self, Sk::Rocket | Sk::Missile | Sk::Pod | Sk::TankShell | Sk::Scoop | Sk::Bee | Sk::Round | Sk::Nuke | Sk::Cohete | Sk::Skull) }
}
pub struct Shot {
    pub kind: Sk,
    pub p: V3,
    pub v: V3,
    pub goal: V3,
    pub target: u32,
    pub dmg: f32,
    pub splash: f32,
    pub t: f32,
    pub src: u32,
    pub mega: bool,
    pub fire: f32,
}
pub struct Hippo {
    pub path: usize,
    pub s: f32,
    pub p: V3,
    pub yaw: f32,
    pub dmg: f32,
    pub sp: f32,
    pub phase: f32,
    pub left: f32,
    pub hit: Vec<u32>,
    pub glow: bool,
    pub small: bool,
    pub src: u32,
    /// A runaway mine cart instead of a hippo.
    pub cart: bool,
}
pub struct Drop {
    pub p: V3,
    pub n: i32,
    pub t: f32,
    pub fly: f32,
}
pub struct Pool {
    pub p: V3,
    pub r: f32,
    pub dps: f32,
    pub t: f32,
    pub src: u32,
    /// A gas cloud rather than fire.
    pub gas: bool,
}
pub struct Fx {
    pub p: V3,
    pub v: V3,
    pub c: [f32; 4],
    pub size: f32,
    pub grow: f32,
    pub life: f32,
    pub max: f32,
    pub grav: f32,
    pub drag: f32,
    /// 0 glow, 1 smoke, 2 spark, 4 cash, 5 fog
    pub kind: u8,
    pub rot: f32,
}
pub struct Debris {
    pub mesh: Mesh,
    pub p: V3,
    pub v: V3,
    pub r: V3,
    pub w: V3,
    pub t: f32,
    pub tint: [f32; 3],
    pub s: f32,
    pub char_: bool,
    pub smoke: f32,
    /// Which unit this was, for people who fall over.
    pub kind: usize,
}
pub struct Light {
    pub p: V3,
    pub c: [f32; 3],
    pub r: f32,
    pub t: f32,
    pub max: f32,
}
pub struct Mark {
    pub p: V3,
    pub r: f32,
    pub t: f32,
    pub rot: f32,
}
pub struct Patron {
    pub p: V3,
    pub goal: V3,
    pub yaw: f32,
    pub hp: f32,
    pub max: f32,
    pub down: f32,
    pub cd: f32,
    pub phase: f32,
    pub moving: bool,
    pub aim: f32,
}
pub struct Plane {
    pub p: V3,
    pub yaw: f32,
    pub t: f32,
    pub bombs: i32,
    pub next: f32,
    pub cargo: i32,
    pub pay: i32,
    pub drop: V3,
}
pub struct Rain {
    pub p: V3,
    pub t: f32,
}
pub struct Msg {
    pub kind: u8,
    pub text: String,
}

/// What each cheat bit does.
pub mod cheat {
    pub const CASH: u32 = 1;
    pub const SAFE: u32 = 2;
    pub const ONE_SHOT: u32 = 4;
    pub const RAPID: u32 = 8;
    pub const FAR: u32 = 16;
    pub const NO_WAIT: u32 = 32;
    pub const COLD: u32 = 64;
    pub const ANYWHERE: u32 = 128;
    pub const HONEY: u32 = 256;
    pub const BURROS: u32 = 512;
    pub const GIANTS: u32 = 1024;
    pub const ANTS: u32 = 2048;
    pub const TRIPLE: u32 = 4096;
}
pub struct Game {
    pub map: Map,
    pub diff: usize,
    pub rng: Rng,
    pub time: f32,
    pub phase: Phase,
    pub wave: u32,
    pub cash: f32,
    pub stash: i32,
    pub cap: i32,
    pub lost: i32,
    pub heat: f32,
    pub price: i32,
    pub hist: Vec<i32>,
    pub bribe: i32,
    pub countdown: f32,
    pub spawns: Vec<(f32, usize, usize)>,
    pub wave_t: f32,
    pub enemies: Vec<Enemy>,
    pub towers: Vec<Tower>,
    pub shots: Vec<Shot>,
    pub hippos: Vec<Hippo>,
    pub drops: Vec<Drop>,
    pub pools: Vec<Pool>,
    pub fx: Vec<Fx>,
    pub debris: Vec<Debris>,
    pub lights: Vec<Light>,
    pub marks: Vec<Mark>,
    pub planes: Vec<Plane>,
    pub rains: Vec<Rain>,
    pub patron: Patron,
    pub cds: [f32; 4],
    pub rage: f32,
    pub shake: f32,
    /// All damage done, for the tests and the summary.
    pub dealt: f32,
    pub kills: u32,
    pub earned: f32,
    pub shipped: i32,
    pub next_id: u32,
    pub events: Vec<[f32; 4]>,
    pub msgs: Vec<Msg>,
    pub endless: bool,
    pub cleared: Vec<(f32, f32, f32)>,
    pub props_dirty: bool,
    pub said: u32,
    pub quiet: bool,
    pub hitstop: f32,
    pub boss_banner: f32,
    pub fired: [f32; 64],
    /// Kills in a row, how long until the row ends, and the best of this run.
    pub streak: u32,
    pub streak_t: f32,
    pub top_streak: u32,
    /// Golden burros popped, and whether one is coming this wave.
    pub burros: u32,
    pub burro: bool,
    pub guests: Vec<Guest>,
    pub beams: Vec<Beam>,
    pub roams: Vec<Roam>,
    /// Seconds that time stands still for everybody but you.
    pub halt: f32,
    /// Cheats from the Black Mirror, one bit each. See `cheat`.
    pub cheats: u32,
    /// Gold stars from card packs: each makes a build a little stronger and cheaper.
    pub stars: [u8; N_TOWERS],
    pub hazard_t: f32,
    pub storm: f32,
    pub warned: bool,
}

pub static DIFFS: [(&str, f32, f32, i32); 3] = [
    // name, enemy health, starting cash, bricks
    ("Street", 0.8, 700., 45),
    ("Kingpin", 1.0, 600., 40),
    ("Most Wanted", 1.3, 520., 30),
];

#[derive(Clone, Copy, Debug)]
pub struct Stat {
    pub dmg: f32,
    pub range: f32,
    pub every: f32,
    pub splash: f32,
}

impl Game {
    pub fn new(map: usize, diff: usize, seed: u64) -> Game {
        let map = Map::new(map.min(N_MAPS - 1));
        let d = &DIFFS[diff.min(2)];
        let st = map.stash;
        let pp = v3(st.x - 2.0, 0., st.z - 3.2);
        Game {
            diff: diff.min(2), rng: Rng::new(seed), time: 0., phase: Phase::Build, wave: 0, cash: d.2, stash: d.3, cap: 60,
            lost: 0, heat: 0., price: 42, hist: vec![38, 45, 40, 42], bribe: 150, countdown: -1., spawns: vec![], wave_t: 0., enemies: vec![],
            towers: vec![], shots: vec![], hippos: vec![], drops: vec![], pools: vec![], fx: vec![], debris: vec![], lights: vec![],
            marks: vec![], planes: vec![], rains: vec![],
            patron: Patron { p: pp, goal: pp, yaw: PI, hp: 500., max: 500., down: 0., cd: 0., phase: 0., moving: false, aim: 0. },
            cds: [0.; 4], rage: 0., shake: 0., dealt: 0., kills: 0, earned: 0., shipped: 0, next_id: 1, events: vec![], msgs: vec![],
            endless: false, cleared: vec![], props_dirty: true, said: 0, quiet: false, hitstop: 0., boss_banner: 0., fired: [-9.; 64], streak: 0, streak_t: 0., top_streak: 0, burros: 0, burro: false, guests: vec![], beams: vec![], roams: vec![], halt: 0., cheats: 0, stars: [0; N_TOWERS], hazard_t: 16., storm: 0., warned: false, map,
        }
    }
    // ---------- helpers ----------
    pub fn ev(&mut self, e: Ev, p: V3, v: f32) {
        if self.quiet {
            return;
        }
        let k = e as usize;
        // Loud repeated sounds are thinned out here so the page never floods.
        if k <= 8 || k > 32 {
            if self.time - self.fired[k] < 0.03 {
                return;
            }
            self.fired[k] = self.time;
        }
        if self.events.len() < 160 {
            self.events.push([k as f32, p.x, p.z, v]);
        }
    }
    pub fn say(&mut self, kind: u8, text: &str) {
        if !self.quiet && self.msgs.len() < 30 {
            self.msgs.push(Msg { kind, text: text.into() });
        }
    }
    /// One-off spoken comment from Tío Skeeter.
    pub fn bark(&mut self, n: u32) {
        if self.said & (1 << n) == 0 {
            self.said |= 1 << n;
            self.ev(Ev::Say, v3(0., 0., 0.), 100. + n as f32);
        }
    }
    pub fn stat(&self, t: &Tower) -> Stat {
        let d = &TOWERS[t.kind];
        let mut s = Stat { dmg: d.dmg * LVL_DMG[t.lvl], range: d.range * LVL_RANGE[t.lvl], every: d.every, splash: d.splash * (1. + t.lvl as f32 * 0.1) };
        match (t.kind, t.branch) {
            (SICARIO, 1) => s.dmg *= 1.0,
            (FIFTY, 1) => { s.every *= 0.5; s.dmg *= 0.85 }
            (FIFTY, 2) => s.dmg *= 1.1,
            (RPG, 1) => s.dmg *= 0.72,
            (RPG, 2) => { s.splash *= 1.55; s.dmg *= 1.25 }
            (SNIPER, 1) => s.dmg *= 1.7,
            (SNIPER, 2) => { s.every *= 0.6; s.dmg *= 0.85 }
            (FLAME, 2) => { s.range *= 1.45; s.dmg *= 1.25 }
            (MORTAR, 1) => s.dmg *= 0.75,
            (MORTAR, 2) => { s.dmg *= 2.6; s.splash *= 1.6; s.every *= 1.45 }
            (SAM, 1) => s.dmg *= 0.42,
            (HAZE, 1) => s.dmg *= 2.2,
            (HAZE, 2) => s.range *= 1.3,
            (HELI, 1) => s.dmg *= 0.8,
            (HIPPO, 1) => { s.dmg *= 1.5; s.every *= 0.85 }
            (HIPPO, 2) => s.dmg *= 0.62,
            _ => {}
        }
        if d.tier > 0 {
            if t.branch > 0 { let m = d.mul[t.branch - 1]; s.dmg *= m[0]; s.range *= m[1]; s.every *= m[2]; }
            if matches!(t.kind, CROCPIT | MAGNET | HARPOON | SILO | OJO | LLANTAS | TRUCK | TREN | TORNADO | CAMPANA | TIEMPO) { s.every *= [1.0, 0.88, 0.78, 0.7][t.lvl]; }
        }
        s.dmg *= t.b_dmg * (1. + 0.05 * self.stars[t.kind] as f32);
        s.range *= t.b_range * if self.on(cheat::FAR) { 2. } else { 1. };
        if t.kind == HIPPO {
            s.every *= [1.0, 0.88, 0.78, 0.7][t.lvl];
        }
        s
    }
    /// Price with the discount from gold stars.
    pub fn cost(&self, kind: usize) -> i32 {
        let c = TOWERS[kind].cost;
        if self.stars[kind] == 0 { c } else { ((c as f32 * (1. - 0.05 * self.stars[kind] as f32)) / 5.).round() as i32 * 5 }
    }
    pub fn up_cost(&self, t: &Tower) -> i32 {
        if t.lvl >= 3 || is_trap(t.kind) { return 0; }
        ((self.cost(t.kind) as f32 * LVL_COST[t.lvl + 1]) / 5.).round() as i32 * 5
    }
    pub fn sell_value(&self, t: &Tower) -> i32 {
        (t.spent as f32 * 0.7) as i32
    }
    /// Bricks a lab makes each wave, and the heat it adds.
    pub fn yields(t: &Tower) -> (i32, f32) {
        match t.kind {
            GROW => match (t.lvl, t.branch) {
                (3, 1) => (7, 0.10),
                (3, _) => (5, 0.0),
                (l, _) => (2 + l as i32, 0.06),
            },
            LAB => match (t.lvl, t.branch) {
                (3, 2) => (12, 0.22),
                (3, _) => (8, 0.18),
                (l, _) => (4 + 2 * l as i32, 0.16),
            },
            _ => (0, 0.),
        }
    }
    /// Clean money a laundromat makes each wave, and how much it cools the heat.
    pub fn laundry(t: &Tower) -> (f32, f32) {
        if t.kind != LAUNDRY { return (0., 0.); }
        ([90., 145., 215., 330.][t.lvl] * if t.branch == 1 { 1.7 } else { 1. }, 0.05 + 0.03 * t.lvl as f32 + if t.branch == 2 { 0.35 } else { 0. })
    }
    /// What a support build gives its neighbours: fire rate, damage, range.
    pub fn boost(t: &Tower) -> (f32, f32, f32) {
        let k = [1., 1.35, 1.75, 2.2][t.lvl] * if t.branch > 0 { TOWERS[t.kind].mul[t.branch - 1][0] } else { 1. };
        match t.kind {
            TACO => (0.16 * k, 0., 0.),
            MARIACHI => (0., 0.17 * k, 0.),
            RADAR => (0., if t.branch == 1 { 0.18 } else { 0. }, 0.11 * k),
            _ => (0., 0., 0.),
        }
    }
    pub fn income(&self) -> i32 {
        self.towers.iter().map(|t| Self::yields(t).0).sum()
    }
    /// None if the spot is fine, otherwise the reason it is not.
    pub fn blocked(&self, kind: usize, x: f32, z: f32) -> Option<&'static str> {
        let r = TOWERS[kind].radius;
        if x.abs() > HX || z.abs() > HZ { return Some("Outside your territory"); }
        if self.on(cheat::ANYWHERE) { return None; }
        let road = self.map.road(x, z);
        let trap = is_trap(kind);
        if trap {
            if road > 1.3 { return Some("This goes on the road"); }
            if v3(x, 0., z).flat(self.map.stash) < 4. { return Some("Too close to the stash"); }
        } else if road < 1.75 + r * 0.8 { return Some("Too close to the road"); }
        for t in &self.towers {
            let need = if trap && is_trap(t.kind) { 1.4 } else if trap || is_trap(t.kind) { 0. } else { (r + TOWERS[t.kind].radius) * 0.92 };
            if t.p.flat(v3(x, 0., z)) < need { return Some("Too close to another build"); }
        }
        if !trap {
            let e = &self.map.env;
            if e.water[3] > -5. && (0..9).any(|i| { let a = i as f32 * 0.785; let k = if i == 8 { 0. } else { r * 0.7 }; self.map.height(x + a.cos() * k, z + a.sin() * k) < e.water[3] + 0.12 }) {
                return Some(if e.liquid == 1. { "That is lava, jefe" } else { "Too wet to build here" });
            }
            for p in &self.map.props {
                if p.block > 0. && (p.x - x).hypot(p.z - z) < p.block + r * 0.75 { return Some("Something is in the way"); }
            }
        }
        None
    }
    pub fn build(&mut self, kind: usize, x: f32, z: f32) -> Result<usize, &'static str> {
        if let Some(e) = self.blocked(kind, x, z) { return Err(e); }
        let c = self.cost(kind);
        if self.cash < c as f32 { return Err("Not enough cash"); }
        self.cash -= c as f32;
        self.put_tower(kind, x, z, 0, 0, c);
        let p = v3(x, 0., z);
        self.ev(Ev::Build, p, 1.);
        self.puff(p, 10, 1.6, [0.75, 0.65, 0.5, 0.5]);
        if kind == HIPPO { self.bark(7); }
        Ok(self.towers.len() - 1)
    }
    pub fn debug_put(&mut self, kind: usize, x: f32, z: f32, lvl: usize, branch: usize) { self.put_tower(kind, x, z, lvl, branch, 0); }
    fn put_tower(&mut self, kind: usize, x: f32, z: f32, lvl: usize, branch: usize, spent: i32) {
        let d = &TOWERS[kind];
        let p = v3(x, 0., z);
        let (s, _) = self.map.paths[0].nearest(p);
        let near = self.map.paths.iter().map(|q| q.nearest(p)).fold((s, 0., 0usize, 0usize), |a, b| if b.0 <= a.0 { (b.0, b.1, a.3, a.3 + 1) } else { (a.0, a.1, a.2, a.3 + 1) });
        let q = self.map.paths[near.2].at(near.1).0;
        let yaw = if matches!(kind, HAZE | HELI | GROW | LAB | LAUNDRY | MARIACHI | RADAR | PLATILLO | SILO | TIEMPO) { 0. } else if kind == NAILS { self.map.paths[near.2].at(near.1).1 } else { (q.x - x).atan2(q.z - z) };
        let id = self.id();
        let mut t = Tower { id, lvl, branch, spent, born: self.time, ..Tower::plain(kind, p, yaw) };
        if kind != NAILS { t.hp *= 1. + lvl as f32 * 0.4; t.max = t.hp; }
        self.towers.push(t);
        if !is_trap(kind) {
            let r = d.radius + 0.5;
            self.cleared.push((x, z, r));
            self.map.props.retain(|p| p.block > 0. || (p.x - x).hypot(p.z - z) > r);
            self.props_dirty = true;
        }
    }
    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    pub fn upgrade(&mut self, i: usize, branch: usize) -> bool {
        let c = self.up_cost(&self.towers[i]);
        if c == 0 || self.cash < c as f32 { return false; }
        if self.towers[i].lvl == 2 && !(1..=2).contains(&branch) { return false; }
        self.cash -= c as f32;
        let t = &mut self.towers[i];
        t.lvl += 1;
        t.spent += c;
        if t.lvl == 3 { t.branch = branch; }
        t.max = TOWERS[t.kind].hp * (1. + t.lvl as f32 * 0.4);
        t.hp = t.max;
        t.down = 0.;
        t.born = self.time;
        let (p, l) = (t.p, t.lvl);
        self.ev(Ev::Upgrade, p, l as f32);
        for k in 0..26 {
            let a = k as f32 * 0.24;
            self.fx.push(Fx { p: p + v3(a.cos() * 1.3, 0.2, a.sin() * 1.3), v: v3(0., 3. + (k % 5) as f32 * 0.6, 0.), c: [1., 0.75, 0.2, 1.], size: 0.13, grow: 0., life: 0.8, max: 0.8, grav: 0., drag: 1., kind: 2, rot: 0. });
        }
        true
    }
    pub fn sell(&mut self, i: usize) {
        let t = self.towers.remove(i);
        let v = self.sell_value(&t);
        self.cash += v as f32;
        self.ev(Ev::Sell, t.p, v as f32);
        self.pop(t.p, v as f32);
        self.puff(t.p, 12, 1.6, [0.7, 0.62, 0.5, 0.5]);
    }
    pub fn pop(&mut self, p: V3, v: f32) {
        self.ev(Ev::Popup, p, v);
    }
    // ---------- effects ----------
    pub fn puff(&mut self, p: V3, n: usize, s: f32, c: [f32; 4]) {
        for _ in 0..n {
            let a = self.rng.r(0., TAU);
            let d = self.rng.r(0., s);
            let life = self.rng.r(0.5, 1.2);
            let v = v3(a.cos() * 1.4, self.rng.r(0.4, 1.4), a.sin() * 1.4);
            self.fx.push(Fx { p: p + v3(a.cos() * d, 0.2, a.sin() * d), v, c, size: s * 0.4, grow: s * 0.5, life, max: life, grav: 0., drag: 2., kind: 1, rot: a });
        }
    }
    pub fn boom(&mut self, p: V3, r: f32, scorch: bool) {
        self.ev(Ev::Boom, p, r);
        self.shake = (self.shake + r * 0.05).min(0.9);
        self.lights.push(Light { p: p + v3(0., 1., 0.), c: [9., 4.6, 1.4], r: r * 4.5, t: 0.4, max: 0.4 });
        let n = (r * 6.) as usize + 5;
        self.fx.push(Fx { p: p + v3(0., 0.4, 0.), v: v3(0., 0., 0.), c: [1., 0.85, 0.55, 1.], size: r * 1.5, grow: r * 3., life: 0.13, max: 0.13, grav: 0., drag: 0., kind: 0, rot: 0. });
        for _ in 0..n {
            let a = self.rng.r(0., TAU);
            let e = self.rng.r(0.1, 1.3);
            let sp = self.rng.r(1., 3.6) * r.sqrt();
            let d = v3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos());
            let l = self.rng.r(0.25, 0.55);
            self.fx.push(Fx { p: p + d * (r * 0.2) + v3(0., 0.3, 0.), v: d * sp, c: [1., 0.42, 0.1, 1.], size: r * 0.42, grow: r * 0.5, life: l, max: l, grav: 0., drag: 3., kind: 0, rot: a });
            let l = self.rng.r(0.9, 2.0);
            self.fx.push(Fx { p: p + d * (r * 0.3) + v3(0., 0.4, 0.), v: d * (sp * 0.6) + v3(0., 0.9, 0.), c: [0.13, 0.115, 0.11, 0.72], size: r * 0.45, grow: r * 0.6, life: l, max: l, grav: -0.5, drag: 2., kind: 1, rot: a });
            let l = self.rng.r(0.4, 0.9);
            self.fx.push(Fx { p: p + v3(0., 0.4, 0.), v: d * (sp * 3.4), c: [1., 0.7, 0.3, 1.], size: 0.07, grow: 0., life: l, max: l, grav: 11., drag: 0.8, kind: 2, rot: 0. });
        }
        // Ground shockwave of dust.
        for k in 0..(r * 5.) as usize {
            let a = k as f32 / (r * 5.) * TAU;
            self.fx.push(Fx { p: v3(p.x, 0.2, p.z), v: v3(a.cos(), 0.12, a.sin()) * (r * 3.4), c: [0.6, 0.5, 0.38, 0.4], size: r * 0.28, grow: r * 0.6, life: 0.7, max: 0.7, grav: 0., drag: 3.4, kind: 1, rot: a });
        }
        if scorch && p.y < 1.5 {
            let rot = self.rng.r(0., TAU);
            self.marks.push(Mark { p: v3(p.x, 0., p.z), r: r * 0.95, t: 24., rot });
            if self.marks.len() > 70 { self.marks.remove(0); }
        }
    }
    pub(crate) fn tracer(&mut self, a: V3, b: V3, c: [f32; 3], w: f32) {
        let d = b - a;
        let l = d.len();
        let sp = 95.0;
        let life = (l / sp).max(0.03);
        self.fx.push(Fx { p: a, v: d * (sp / l.max(0.01)), c: [c[0], c[1], c[2], 1.], size: w, grow: 0., life, max: 9., grav: 0., drag: 0., kind: 2, rot: 0. });
    }
    pub(crate) fn muzzle(&mut self, p: V3, s: f32) {
        self.fx.push(Fx { p, v: v3(0., 0., 0.), c: [1., 0.72, 0.3, 1.], size: s, grow: s, life: 0.05, max: 0.05, grav: 0., drag: 0., kind: 0, rot: 0. });
        if self.lights.len() < 24 {
            self.lights.push(Light { p, c: [3.2, 2., 0.8], r: 2.5 + s * 2., t: 0.07, max: 0.07 });
        }
    }
    // ---------- damage ----------
    pub fn aim_p(e: &Enemy) -> V3 {
        e.p + v3(0., ENEMIES[e.kind].h * 0.5, 0.)
    }
    pub fn hurt(&mut self, i: usize, dmg: f32, k: Dt, src: u32) {
        let e = &mut self.enemies[i];
        if e.hp <= 0. { return; }
        let d = &ENEMIES[e.kind];
        if e.taken { return; }
        let melt = e.melt > 0.;
        let dmg = if melt { dmg * 1.2 } else { dmg } * if self.cheats & cheat::ONE_SHOT != 0 { 1e4 } else { 1. };
        let armor = if self.cheats & cheat::ONE_SHOT != 0 { 0. } else { d.armor } * if melt { 0.3 } else { 1. } * match k { Dt::Bullet => 1., Dt::Pierce => 0., Dt::Blast => 0.25, Dt::Fire => 0.6 };
        let done = (dmg * (1. - armor)).min(e.hp.max(0.));
        e.hp -= dmg * (1. - armor);
        self.dealt += done;
        e.flash = e.flash.max(if k == Dt::Fire { 0.15 } else { 0.6 });
        e.seen = 2.5;
        if e.hp > 0. { return; }
        let (kind, p, carry, yaw, path, s) = (e.kind, e.p, e.carry, e.yaw, e.path, e.s);
        let mut b = d.bounty * if d.boss { 1. } else { 0.72 };
        self.kills += 1;
        // Quick kills in a row build a streak, and every tenth one pays.
        self.streak = if self.streak_t > 0. { self.streak + 1 } else { 1 };
        self.streak_t = 1.5;
        self.top_streak = self.top_streak.max(self.streak);
        if self.streak % 10 == 0 {
            let x = (self.streak as f32 * 1.5).min(120.).round();
            self.cash += x;
            self.earned += x;
            self.ev(Ev::Combo, p, self.streak as f32);
        }
        if kind == BURRO { self.burst(p); }
        if let Some(t) = self.towers.iter_mut().find(|t| t.id == src) {
            t.kills += 1;
            if t.kind == SICARIO && t.branch == 2 { b *= 1.75; }
            if t.kind == GOLDDRAGON { b *= if t.branch == 2 { 2. } else { 1.5 }; }
        }
        b = b.round();
        self.cash += b;
        self.earned += b;
        self.pop(p + v3(0., d.h, 0.), b);
        self.ev(Ev::Cash, p, b);
        if carry > 0 {
            self.drops.push(Drop { p: v3(p.x, 0., p.z), n: carry, t: 5., fly: 0. });
        }
        self.wreck(kind, p, yaw);
        if let Some((c, n)) = cargo(kind) {
            for j in 0..n { self.spawn(c, path, (s - 1.5 + j as f32 * 0.7).max(self.map.door())); }
        }
    }
    /// The piñata donkey pops: candy, bills and pesos everywhere.
    fn burst(&mut self, p: V3) {
        self.burros += 1;
        let pay = 40 + self.wave.min(30);
        self.ev(Ev::Burro, p, 0.);
        self.ev(Ev::Peso, p, pay as f32);
        self.say(0, "The golden burro! Money everywhere!");
        for i in 0..70 {
            let c = [[2.2, 0.25, 0.9], [2.2, 1.3, 0.1], [0.2, 1.3, 1.8], [0.6, 1.7, 0.2], [2.4, 1.9, 0.4]][i % 5];
            let (a, u) = (self.rng.r(0., 6.28), self.rng.r(1., 5.));
            let v = v3(a.cos() * u, self.rng.r(4., 10.), a.sin() * u);
            let (life, sz) = (self.rng.r(0.9, 2.1), self.rng.r(0.09, 0.2));
            let bill = i % 3 == 0;
            self.fx.push(Fx { p: p + v3(0., 1., 0.), v, c: if bill { [0.55, 0.95, 0.45, 1.] } else { [c[0], c[1], c[2], 1.] }, size: if bill { 0.28 } else { sz }, grow: 0., life, max: life, grav: if bill { 5. } else { 11. }, drag: if bill { 1.6 } else { 0.6 }, kind: if bill { 4 } else { 0 }, rot: a });
        }
        self.shake = self.shake.max(0.35);
    }
    fn wreck(&mut self, kind: usize, p: V3, yaw: f32) {
        let d = &ENEMIES[kind];
        if kind == BURRO { return; }
        if d.foot {
            // People fall down; the view plays the animation.
            let v = v3(self.rng.r(-0.6, 0.6), 1.5, self.rng.r(-0.6, 0.6));
            self.debris.push(Debris { mesh: crate::view::looks(kind).0, p, v, r: v3(0., yaw, 0.), w: v3(0., 0., 0.), t: 2.4, tint: [1.; 3], s: 1., char_: false, smoke: 0., kind });
            self.puff(p, 5, 0.7, [0.85, 0.8, 0.72, 0.5]);
            return;
        }
        let r = d.radius * 1.4 + 0.4;
        self.boom(p + v3(0., 0.4, 0.), r, !d.air);
        let body = crate::view::looks(kind).0;
        let tint = crate::view::uniform(kind);
        let up = if d.air { 1. } else { 3.0 };
        let v = v3(self.rng.r(-1., 1.), up, self.rng.r(-1., 1.));
        let w = v3(self.rng.r(-1.4, 1.4), self.rng.r(-1.5, 1.5), self.rng.r(-1.6, 1.6)) * if d.air { 2. } else { 0.7 };
        self.debris.push(Debris { mesh: body, p, v, r: v3(0., yaw, 0.), w, t: if d.boss { 9. } else { 4.5 }, tint, s: 1., char_: true, smoke: 0., kind: usize::MAX });
        for _ in 0..(d.radius * 6.) as usize {
            let v = v3(self.rng.r(-5., 5.), self.rng.r(4., 9.), self.rng.r(-5., 5.));
            let w = v3(self.rng.r(-9., 9.), self.rng.r(-9., 9.), self.rng.r(-9., 9.));
            let s = self.rng.r(0.6, 1.8);
            self.debris.push(Debris { mesh: Mesh::Chunk, p: p + v3(0., 0.6, 0.), v, r: v, w, t: 2.4, tint, s, char_: true, smoke: 0., kind: usize::MAX });
        }
        if d.boss {
            self.shake = 1.2;
            self.hitstop = 0.9;
            for k in 0..7 {
                let q = p + v3(self.rng.r(-3., 3.), self.rng.r(0., 2.), self.rng.r(-3., 3.));
                self.boom(q, 1.5 + (k % 3) as f32, k < 3);
            }
            for _ in 0..90 {
                self.bill(p + v3(0., 2., 0.), 7.);
            }
        }
    }
    pub(crate) fn bill(&mut self, p: V3, sp: f32) {
        let a = self.rng.r(0., TAU);
        let v = v3(a.cos() * self.rng.r(0., sp), self.rng.r(sp * 0.5, sp * 1.3), a.sin() * self.rng.r(0., sp));
        let l = self.rng.r(2., 3.6);
        self.fx.push(Fx { p, v, c: [0.35, 0.75, 0.32, 1.], size: 0.2, grow: 0., life: l, max: l, grav: 4., drag: 1.7, kind: 4, rot: a });
    }
    pub(crate) fn blast(&mut self, p: V3, r: f32, dmg: f32, src: u32, air: bool, ground: bool, k: Dt) {
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let a = ENEMIES[e.kind].air;
            if e.hp <= 0. || (a && !air) || (!a && !ground) { continue; }
            let d = if a { (Self::aim_p(e) - p).len() } else { e.p.flat(p) } - ENEMIES[e.kind].radius * 0.6;
            if d < r {
                self.hurt(i, dmg * (1. - 0.5 * (d / r).clamp(0., 1.)), k, src);
            }
        }
    }
    pub(crate) fn hurt_tower(&mut self, id: u32, dmg: f32) {
        if id == 1 {
            let p = &mut self.patron;
            if p.down <= 0. {
                p.hp -= dmg;
                if p.hp <= 0. {
                    p.down = 14.;
                    let q = p.p;
                    self.puff(q, 14, 1., [0.9, 0.86, 0.8, 0.6]);
                    self.ev(Ev::Down, q, 2.);
                    self.say(2, "You are down, jefe! The medic with no license is on it.");
                }
            }
            return;
        }
        if let Some(t) = self.towers.iter_mut().find(|t| t.id == id && t.down <= 0. && !is_trap(t.kind)) {
            t.hp -= dmg;
            if t.hp <= 0. {
                t.down = 11.;
                let (p, k) = (t.p, t.kind);
                self.boom(p + v3(0., 0.5, 0.), 1.6, true);
                self.ev(Ev::Down, p, 1.);
                self.say(2, &format!("{} knocked out! Repairs take 11 seconds.", TOWERS[k].name));
            }
        }
    }
    // ---------- waves ----------
    pub fn hp_scale(&self) -> f32 {
        let w = self.wave.max(1) as f32;
        let extra = if self.wave > FINAL_WAVE { 1.115f32.powi((self.wave - FINAL_WAVE) as i32) } else { 1. };
        DIFFS[self.diff].1 * (1. + (w.min(20.) - 1.) * 0.105) * (1. + self.heat * 0.07) * extra * EASE[self.map.id]
    }
    pub fn start_wave(&mut self) {
        if self.phase != Phase::Build { return; }
        if self.countdown > 0. {
            let b = (self.countdown * 3.).floor();
            if b >= 5. {
                self.cash += b;
                self.earned += b;
                self.say(0, &format!("Early start bonus: ${b}"));
            }
        }
        self.wave += 1;
        self.phase = Phase::Wave;
        let copies = if self.on(cheat::TRIPLE) { 3 } else { 1 };
        self.wave_t = 0.;
        let np = self.map.paths.len();
        let mut n = 0usize;
        // Short waves must not keep pushing the surprise back.
        self.hazard_t = self.hazard_t.clamp(7., 18.);
        for gr in compose(self.map.id, self.wave, self.heat) {
            for i in 0..gr.n * copies {
                let p = if np == 1 { 0 } else if ENEMIES[gr.kind].boss { self.wave as usize / 5 % np } else { n % np };
                n += 1;
                self.spawns.push((gr.at + i as f32 * gr.gap / copies as f32, gr.kind, p));
            }
        }
        // Now and then the golden burro trots along. It steals nothing and is worth chasing.
        self.burro = self.wave >= 3 && self.rng.f() < 0.22;
        if self.burro { let (t, p) = (self.rng.r(5., 11.), self.rng.i(np)); self.spawns.push((t, BURRO, p)); }
        self.spawns.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.ev(Ev::Wave, v3(0., 0., 0.), self.wave as f32);
        if self.wave as usize <= CHATTER.len() {
            self.say(1, if self.wave == FINAL_WAVE { FINALE[self.map.id] } else { CHATTER[self.wave as usize - 1].1 });
        }
    }
    pub fn spawn(&mut self, kind: usize, path: usize, s: f32) {
        let d = &ENEMIES[kind];
        if kind == BURRO { self.say(0, "Something golden is on the road. Pop that burro!"); }
        let hp = d.hp * self.hp_scale();
        let id = self.id();
        let off = if d.foot { self.rng.r(-1.25, 1.25) } else if d.air { self.rng.r(-4., 4.) } else { self.rng.r(-0.3, 0.3) };
        let (mut p, yaw) = self.map.paths[path].at(s);
        if d.air {
            // Where the stash sits by the entrance, aircraft come in over the whole field instead, so there is time to shoot.
            let st = self.map.stash;
            if self.map.id > 2 && p.flat(st) < 62. {
                let to = if st.flat(v3(0., 0., 0.)) > 9. { st * -1. } else { p - st }.norm();
                p = st + to * 62. + v3(to.z, 0., -to.x) * off * 1.6;
            }
            p.y = 9.;
        }
        let ph = self.rng.r(0., 6.);
        self.enemies.push(Enemy { id, kind, path, s, off, p, yaw, hp, max: hp, slow: 0., trip: 0., burn: 0., burn_t: 0., stun: 0., carry: 0, back: false, hover: 0., cd: 1., flash: 0., phase: ph, seen: 0., dropped: false, aim: yaw, paid: 0., tick: 0., from: p, poison: 0., poison_t: 0., melt: 0., push: 0., ice: 0., lift: 0., lift_max: 1., lift_dmg: 0., lift_src: 0, taken: false });
        if d.boss {
            self.ev(Ev::Boss, p, kind as f32);
            self.boss_banner = 4.;
            self.bark(3);
        }
        match like(kind) {
            HAWK | DRONE => self.bark(1),
            TANK => self.bark(2),
            AGENT => self.bark(8),
            _ => {}
        }
    }
    fn end_wave(&mut self) {
        let made = self.income();
        let room = (self.cap - self.stash).max(0);
        let add = made.min(room);
        self.stash += add;
        let bonus = 70. + self.wave as f32 * 12.;
        self.cash += bonus;
        self.earned += bonus;
        let lab_heat: f32 = self.towers.iter().map(|t| Self::yields(t).1).sum();
        let (clean, cool) = self.towers.iter().map(Self::laundry).fold((0., 0.), |a, b| (a.0 + b.0, a.1 + b.1));
        self.cash += clean;
        self.earned += clean;
        self.heat = (self.heat + lab_heat - 0.25 - cool).clamp(0., 5.);
        // The market wanders, and drifts back toward its middle.
        let mid = 44. + self.wave as f32 * 0.9;
        let step = self.rng.r(-16., 16.) + (mid - self.price as f32) * 0.35;
        self.price = ((self.price as f32 + step).round() as i32).clamp(20, 95);
        self.hist.push(self.price);
        if self.hist.len() > 14 { self.hist.remove(0); }
        for t in &mut self.towers {
            if t.kind != NAILS { t.hp = t.max; }
            t.down = 0.;
        }
        self.patron.hp = self.patron.max;
        self.ev(Ev::Clear, v3(0., 0., 0.), bonus);
        self.ev(Ev::Peso, v3(0., 0., 0.), crate::cards::pay(self.wave, self.diff) as f32);
        let mut m = format!("Wave {} cleared. ${} bonus", self.wave, bonus as i32);
        if clean > 0. { m += &format!(", ${} from the laundry", clean as i32); }
        if add > 0 { m += &format!(", {add} new bricks"); }
        if made > room { m += ". The stash is full, ship something!"; }
        self.say(0, &m);
        if self.wave == 3 { self.bark(10); }
        if self.heat >= 3.5 { self.bark(9); }
        if self.wave == FINAL_WAVE && !self.endless {
            self.phase = Phase::Won;
            self.bark(6);
            self.ev(Ev::Win, v3(0., 0., 0.), 0.);
        } else {
            self.phase = Phase::Build;
            self.countdown = 32.;
        }
    }
    pub fn on(&self, c: u32) -> bool { self.cheats & c != 0 }
    /// One-off cheats, for use in the middle of a run: 0 clears the field, 1 skips five waves, 2 calls a boss, 3 brings 50 bricks.
    pub fn cheat_do(&mut self, what: u32) {
        if matches!(self.phase, Phase::Won | Phase::Lost) { return; }
        match what {
            0 => {
                for i in 0..self.enemies.len() { if self.enemies[i].hp > 0. { self.enemies[i].taken = false; self.hurt(i, 1e9, Dt::Pierce, 0); } }
                self.shake = 1.;
            }
            1 => if self.phase == Phase::Build { self.wave = if self.endless { self.wave + 5 } else { (self.wave + 5).min(FINAL_WAVE - 1) }; },
            2 => {
                let boss: Vec<usize> = (0..N_ENEMIES).filter(|&k| ENEMIES[k].boss).collect();
                // Only bosses whose models this map has loaded.
                let here: Vec<usize> = [5, 10, 15, 20].iter().flat_map(|&w| compose(self.map.id, w, 0.)).map(|g| g.kind).filter(|k| boss.contains(k)).collect();
                if !here.is_empty() { let (k, p, d) = (here[self.rng.i(here.len())], self.rng.i(self.map.paths.len()), self.map.door()); self.spawn(k, p, d); if self.phase == Phase::Build { self.countdown = 0.; self.phase = Phase::Wave; self.wave_t = 0.; self.wave = self.wave.max(1); } }
            }
            _ => self.stash += 50,
        }
    }
    pub fn go_endless(&mut self) {
        if self.phase == Phase::Won {
            self.endless = true;
            self.phase = Phase::Build;
            self.countdown = 32.;
        }
    }
    // ---------- business ----------
    pub fn ship_price(&self) -> f32 {
        let labs = self.towers.iter().filter(|t| t.kind == LAB && t.branch == 1).count() as f32;
        self.price as f32 * (1. + labs * 0.15)
    }
    pub fn ship(&mut self, n: i32) -> bool {
        let n = n.min(self.stash - 1);
        if n <= 0 || matches!(self.phase, Phase::Won | Phase::Lost) { return false; }
        self.stash -= n;
        let pay = (self.ship_price() * n as f32) as i32;
        // Selling a lot at once softens the market.
        self.price = (self.price - n / 3).max(20);
        self.heat = (self.heat + n as f32 * 0.05).min(5.);
        let st = self.map.stash;
        self.planes.push(Plane { p: v3(st.x, 1.5, st.z), yaw: -1.2, t: 0., bombs: 0, next: 0., cargo: n, pay, drop: st });
        self.ev(Ev::Plane, st, 0.);
        true
    }
    pub fn power(&mut self, k: usize, p: V3) -> bool {
        if self.cds[k] > 0. || matches!(self.phase, Phase::Won | Phase::Lost) { return false; }
        match k {
            0 => {
                let mut b = (1e9, 0., 0);
                for (i, q) in self.map.paths.iter().enumerate() {
                    let n = q.nearest(p);
                    if n.0 < b.0 { b = (n.0, n.1, i); }
                }
                let yaw = self.map.paths[b.2].at(b.1).1;
                let dir = v3(yaw.sin(), 0., yaw.cos());
                self.planes.push(Plane { p: p + dir * -48. + v3(0., 9., 0.), yaw, t: 0., bombs: 12, next: 0., cargo: 0, pay: 0, drop: p });
                self.ev(Ev::Plane, p, 1.);
            }
            1 => {
                if self.cash < 80. { return false; }
                self.cash -= 80.;
                self.rains.push(Rain { p, t: 1.6 });
                self.ev(Ev::Power, p, 1.);
            }
            2 => {
                if self.stash < 4 { return false; }
                self.stash -= 3;
                self.rage = 9.;
                self.ev(Ev::Power, p, 2.);
                let ps: Vec<V3> = self.towers.iter().map(|t| t.p).collect();
                for q in ps { self.puff(q, 6, 1.3, [1., 1., 1., 0.65]); }
            }
            _ => {
                if self.cash < self.bribe as f32 || self.heat < 0.05 { return false; }
                self.cash -= self.bribe as f32;
                self.bribe = (self.bribe as f32 * 1.35 / 5.).round() as i32 * 5;
                self.heat = (self.heat - 1.5).max(0.);
                self.ev(Ev::Power, p, 3.);
                self.say(0, "The inspector suddenly remembers a dentist appointment.");
            }
        }
        self.cds[k] = if self.on(cheat::NO_WAIT) { 0.15 } else { POWERS[k].cd };
        true
    }
    // ---------- main step ----------
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.shake = (self.shake - dt * 1.7).max(0.);
        self.boss_banner = (self.boss_banner - dt).max(0.);
        for c in &mut self.cds { *c = (*c - dt).max(0.); }
        if self.cheats != 0 {
            if self.on(cheat::CASH) { self.cash = self.cash.max(999_999.); }
            if self.on(cheat::COLD) { self.heat = 0.; }
            if self.on(cheat::NO_WAIT) { for c in &mut self.cds { *c = c.min(0.15); } }
            if self.on(cheat::BURROS) && self.phase == Phase::Wave && (self.time / 3.).floor() != ((self.time - dt) / 3.).floor() && self.enemies.iter().filter(|e| e.kind == BURRO).count() < 8 {
                let (p, d) = (self.rng.i(self.map.paths.len()), self.map.door());
                self.spawn(BURRO, p, d);
            }
        }
        self.rage = (self.rage - dt).max(0.);
        match self.phase {
            Phase::Build => {
                if self.countdown > 0. {
                    self.countdown -= dt;
                    if self.countdown <= 0. {
                        self.countdown = 0.;
                        self.start_wave();
                    }
                }
            }
            Phase::Wave => {
                self.wave_t += dt;
                while self.spawns.last().is_some_and(|s| s.0 <= self.wave_t) {
                    let (_, k, p) = self.spawns.pop().unwrap();
                    let d = self.map.door();
                    self.spawn(k, p, d);
                }
            }
            _ => {}
        }
        self.step_enemies(dt);
        self.step_towers(dt);
        self.step_patron(dt);
        self.step_shots(dt);
        self.step_misc(dt);
        self.step_hazard(dt);
        self.streak_t -= dt;
        if self.streak_t <= 0. { self.streak = 0; }
        self.step_beams(dt);
        self.step_roams(dt);
        self.step_fx(dt);
        self.enemies.retain(|e| e.hp > 0.);
        if self.phase == Phase::Wave {
            let loose: i32 = self.enemies.iter().map(|e| e.carry).sum::<i32>() + self.drops.iter().map(|d| d.n).sum::<i32>();
            if self.stash <= 0 && loose == 0 {
                self.phase = Phase::Lost;
                self.bark(5);
                self.ev(Ev::Lose, v3(0., 0., 0.), 0.);
            } else if self.spawns.is_empty() && self.enemies.is_empty() {
                self.end_wave();
            }
            if self.stash <= 8 && self.stash + loose > 0 { self.bark(4); }
        }
    }
    fn step_enemies(&mut self, dt: f32) {
        // Medics first, so their healing is based on one consistent snapshot.
        let medics: Vec<V3> = self.enemies.iter().filter(|e| (e.kind == MEDIC || e.kind == HAZMAT && self.map.id == 12) && e.hp > 0.).map(|e| e.p).collect();
        let heal = 16. * self.hp_scale();
        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            let d = &ENEMIES[e.kind];
            e.flash = (e.flash - dt * 6.).max(0.);
            e.seen = (e.seen - dt).max(0.);
            e.phase += dt;
            if d.foot && e.kind != MEDIC && medics.iter().any(|m| m.flat(e.p) < 3.5) {
                e.hp = (e.hp + heal * dt).min(e.max);
            }
            if e.burn_t > 0. {
                e.burn_t -= dt;
                let b = e.burn * dt;
                if self.rng.f() < dt * 14. {
                    let p = e.p + v3(self.rng.r(-0.3, 0.3), self.rng.r(0.2, d.h), self.rng.r(-0.3, 0.3));
                    self.fx.push(Fx { p, v: v3(0., 1.6, 0.), c: [1., 0.45, 0.1, 0.9], size: 0.3, grow: -0.2, life: 0.35, max: 0.35, grav: 0., drag: 0., kind: 0, rot: 0. });
                }
                self.hurt(i, b, Dt::Fire, 0);
            }
            let e = &mut self.enemies[i];
            if e.hp <= 0. { continue; }
            e.melt = (e.melt - dt).max(0.);
            e.ice = (e.ice - dt).max(0.);
            if e.poison_t > 0. {
                e.poison_t -= dt;
                let (b, who) = (e.poison * dt, e.lift_src);
                if self.rng.f() < dt * 6. {
                    let p = e.p + v3(self.rng.r(-0.3, 0.3), self.rng.r(0.4, d.h), self.rng.r(-0.3, 0.3));
                    self.fx.push(Fx { p, v: v3(0., 0.7, 0.), c: [0.45, 1., 0.2, 0.5], size: 0.12, grow: 0.3, life: 0.6, max: 0.6, grav: 0., drag: 0., kind: 5, rot: 1. });
                }
                self.hurt(i, b, Dt::Pierce, who);
            }
            let e = &mut self.enemies[i];
            if e.hp <= 0. { continue; }
            if e.lift > 0. {
                e.lift -= dt;
                let u = 1. - e.lift / e.lift_max;
                e.p.y = if e.taken { u * u * 8.5 } else { (u * PI).sin() * 4.2 };
                e.yaw += dt * if e.taken { 5. } else { 1.2 };
                if e.lift <= 0. {
                    let (q, dm, src, taken) = (e.p, e.lift_dmg, e.lift_src, e.taken);
                    e.taken = false;
                    e.lift_dmg = 0.;
                    if taken { e.p.y = 0.; e.stun = 9.; let all = e.hp * 9.; self.hurt(i, all, Dt::Pierce, src); self.fx.push(Fx { p: q, v: v3(0., 0., 0.), c: [0.5, 1., 0.7, 1.], size: 1.6, grow: 2., life: 0.2, max: 0.2, grav: 0., drag: 0., kind: 0, rot: 0. }); }
                    else { e.p.y = 0.; self.boom(v3(q.x, 0.1, q.z), 1.4, true); self.hurt(i, dm, Dt::Blast, src); }
                }
                continue;
            }
            if self.halt > 0. && !d.boss { continue; }
            if e.stun > 0. { e.stun -= dt; }
            let mut sp = d.speed * if e.back { 1.2 } else { 1. } * (1. - e.slow * if d.boss { 0.4 } else { 1. });
            e.slow = (e.slow - dt * 0.9).max(0.);
            if e.stun > 0. { sp = 0.; }
            if self.storm > 0. { sp *= 0.55; }
            if self.cheats & cheat::HONEY != 0 { sp *= 0.45; }
            if d.air { self.step_air(i, sp, dt); } else {
                let path = &self.map.paths[e.path];
                let mut dir = if e.back { -1. } else { 1. };
                if e.trip > 0. {
                    e.trip -= dt;
                    dir = -dir * 0.7;
                }
                let shove = if e.back { e.push } else { -e.push };
                e.push *= 1. - (dt * 6.).min(0.9);
                let floor = self.map.door();
                e.s = (e.s + sp * dir * dt).max(0.);
                if shove.abs() > 0.05 { e.s = (e.s + shove * dt).clamp(floor.min(e.s), path.len - 0.4); }
                let (p, yaw) = path.at(e.s);
                let want = if dir < 0. { yaw + PI } else { yaw };
                e.yaw = turn(e.yaw, want, dt * 7.);
                e.p = p + v3(yaw.cos(), 0., -yaw.sin()) * e.off;
                if !e.back && e.s >= path.len - 0.3 {
                    let n = if self.cheats & cheat::SAFE != 0 { 0 } else { d.steal.min(self.stash) };
                    e.carry += n;
                    e.back = true;
                    e.trip = 0.;
                    self.stash -= n;
                    if n > 0 {
                        let q = e.p;
                        self.ev(Ev::Grab, q, n as f32);
                    }
                } else if e.back && e.s <= self.map.door() - 1. {
                    let (n, q) = (e.carry, e.p);
                    e.hp = 0.;
                    self.escaped(n, q);
                    continue;
                }
            }
            // Snatch a brick lying in the road.
            let e = &mut self.enemies[i];
            if e.carry == 0 && !d.air {
                if let Some(k) = self.drops.iter().position(|b| b.fly <= 0. && b.p.flat(e.p) < 0.8) {
                    e.carry = self.drops[k].n;
                    e.back = true;
                    self.drops.remove(k);
                    let q = e.p;
                    self.ev(Ev::Grab, q, 1.);
                }
            }
            if d.gun.0 > 0. { self.enemy_gun(i, dt); }
            if let Some((c, n, every)) = calls(self.enemies[i].kind) {
                let e = &mut self.enemies[i];
                e.tick += dt;
                if e.tick > every {
                    e.tick = 0.;
                    let (p, pa, s, back) = (e.p, e.path, e.s, e.back);
                    let door = self.map.door();
                    if d.air && !back {
                        for _ in 0..n {
                            self.spawn(c, pa, s);
                            let n = self.enemies.last_mut().unwrap();
                            n.p = p;
                            n.from = p;
                        }
                    } else if !d.air {
                        for k in 0..n { self.spawn(c, pa, (s - 2. - k as f32 * 0.6).max(door)); }
                        self.puff(p, 12, 2., [0.8, 0.7, 0.6, 0.5]);
                    }
                }
            }
        }
    }
    fn escaped(&mut self, n: i32, p: V3) {
        if n > 0 {
            self.lost += n;
            self.ev(Ev::Lost, p, n as f32);
            self.say(2, &format!("{n} brick{} gone for good", if n == 1 { "" } else { "s" }));
        }
    }
    fn step_air(&mut self, i: usize, sp: f32, dt: f32) {
        let st = self.map.stash;
        let e = &mut self.enemies[i];
        let d = &ENEMIES[e.kind];
        let alt = match e.kind { DRONE | SAUCER => 2.8 + (e.phase * 2.).sin() * 0.3, EYE | MOTHERSHIP => 7., _ => 5.2 };
        let small = like(e.kind) == DRONE;
        if e.hover > 0. {
            e.hover -= dt;
            if e.kind == HAWK && !e.dropped && e.hover < 0.8 {
                e.dropped = true;
                let (p, pa) = (e.p, e.path);
                // The rope lands on the first half of the road, however the road winds, so a drop never skips the defences.
                let q = &self.map.paths[pa];
                let mut b = (1e9f32, 0.);
                let mut s = self.map.door();
                while s < q.len * 0.55 {
                    let l = q.at(s).0.flat(p);
                    if l < b.0 { b = (l, s); }
                    s += 1.;
                }
                for k in 0..4 { let c = local(self.map.id, SWAT);
                    self.spawn(c, pa, (b.1 + k as f32 * 0.6 - 1.).max(self.map.door())); }
                let p = self.map.paths[pa].at(b.1).0;
                self.puff(p, 14, 2., [0.7, 0.62, 0.5, 0.5]);
                return;
            }
            let e = &mut self.enemies[i];
            if e.hover <= 0. && e.p.flat(st) < 2.5 && !e.back {
                let n = if self.cheats & cheat::SAFE != 0 { 0 } else { d.steal.min(self.stash) };
                e.carry += n;
                self.stash -= n;
                e.back = true;
                let q = e.p;
                if n > 0 { self.ev(Ev::Grab, q, n as f32); }
            }
            return;
        }
        let goal = if e.back { e.from + v3(0., 4., 0.) } else { st };
        let to = goal - e.p;
        let fl = v3(to.x, 0., to.z);
        let l = fl.len();
        let dir = fl * (1. / l.max(0.01));
        let side = v3(dir.z, 0., -dir.x) * ((e.phase * 0.55 + e.off).sin() * 0.5 * smooth(3., 14., l));
        let v = (dir + side).norm() * sp;
        e.p = e.p + v * dt;
        e.p.y += (alt + if e.back && l < 20. { 3. } else { 0. } - e.p.y) * dt * 0.9;
        e.yaw = turn(e.yaw, v.x.atan2(v.z), dt * 2.5);
        // Path distance stands in for progress so "first" targeting works for aircraft too.
        let pl = self.map.paths[e.path].len;
        e.s = pl * (1. - (l / e.from.flat(st).max(1.)).min(1.));
        if e.back { e.s = pl - e.s; }
        if !e.back && l < 0.7 { e.hover = if small { 0.6 } else { 1.8 }; }
        if e.kind == HAWK && !e.dropped && !e.back && l < 26. { e.hover = 1.8; }
        if e.back && (l < 2. || e.p.x.abs() > 58. || e.p.z < -46.) {
            let (n, q) = (e.carry, e.p);
            e.hp = 0.;
            self.escaped(n, q);
        }
    }
    fn enemy_gun(&mut self, i: usize, dt: f32) {
        let (kind, p, boss) = { let e = &self.enemies[i]; (e.kind, e.p, ENEMIES[e.kind].boss) };
        let (rg, dmg, every) = ENEMIES[kind].gun;
        if self.enemies[i].lift > 0. { return; }
        self.enemies[i].cd -= dt;
        // Closest standing tower or the patrón himself.
        let mut best = (rg, 0u32, v3(0., 0., 0.));
        for t in &self.towers {
            if t.down > 0. || is_trap(t.kind) { continue; }
            let l = t.p.flat(p);
            if l < best.0 { best = (l, t.id, t.p); }
        }
        if self.patron.down <= 0. {
            let l = self.patron.p.flat(p);
            if l < best.0 { best = (l, 1, self.patron.p); }
        }
        if best.1 == 0 {
            let e = &mut self.enemies[i];
            e.aim = turn(e.aim, e.yaw, dt * 3.);
            return;
        }
        let want = (best.2.x - p.x).atan2(best.2.z - p.z);
        let e = &mut self.enemies[i];
        e.aim = turn(e.aim, want, dt * 4.);
        if e.cd > 0. || e.stun > 0. || self.halt > 0. { return; }
        e.cd = every;
        let scale = 1. + self.wave as f32 * 0.03;
        let h = ENEMIES[kind].h * 0.75;
        let f = v3(want.sin(), 0., want.cos());
        let a = p + v3(0., h, 0.) + f * (ENEMIES[kind].radius * 1.2);
        let b = best.2 + v3(0., 0.7, 0.);
        if kind == TANK || kind == CLOWN || boss && dmg >= 85. {
            let l = (b - a).len();
            let n = match kind { GENERAL | LANDTRAIN | IRONCLAD => 2, _ => 1 };
            for k in 0..n {
                let o = v3(f.z, 0., -f.x) * (k as f32 - (n - 1) as f32 * 0.5);
                self.shots.push(Shot { kind: Sk::TankShell, p: a + o, v: (b - a) * (26. / l), goal: b, target: best.1, dmg: dmg * scale / n as f32, splash: 0., t: l / 26., src: 0, mega: false, fire: 0. });
            }
            self.muzzle(a + f * 1.6, 0.9);
            self.ev(Ev::Thump, a, 1.2);
        } else {
            self.tracer(a, b, [1., 0.35, 0.25], 0.05);
            self.muzzle(a, 0.25);
            self.ev(if boss { Ev::Fifty } else { Ev::Rifle }, a, 0.5);
            self.hurt_tower(best.1, dmg * scale);
        }
    }
    /// Picks a target index for a point in range.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pick(&self, p: V3, r: f32, min: f32, air: bool, ground: bool, mode: u8, sees: bool, veh: bool) -> Option<usize> {
        let mut best = (-1e9f32, None);
        for (i, e) in self.enemies.iter().enumerate() {
            let d = &ENEMIES[e.kind];
            if e.hp <= 0. || e.taken || (d.air && !air) || (!d.air && !ground) || (veh && !d.air && d.foot) { continue; }
            let l = e.p.flat(p) - d.radius * 0.5;
            if l > r || l < min { continue; }
            if (e.kind == AGENT || e.kind == SUIT && e.id % 3 == 0) && !sees && e.seen <= 0. && l > r * 0.45 { continue; }
            let len = self.map.paths[e.path].len;
            let prog = if e.back { if e.carry > 0 { 1. + (1. - e.s / len) } else { 0. } } else { e.s / len };
            let sc = match mode { 1 => e.hp, 2 => -l, _ => prog };
            if sc > best.0 { best = (sc, Some(i)); }
        }
        best.1
    }
    fn step_towers(&mut self, dt: f32) {
        let pat = if self.patron.down <= 0. { Some(self.patron.p) } else { None };
        let mut kaboom = vec![];
        // Trucks, bands and radars lend a hand to everything around them.
        let help: Vec<(V3, f32, (f32, f32, f32), usize)> = self.towers.iter().filter(|t| t.down <= 0. && matches!(t.kind, TACO | MARIACHI | RADAR)).map(|t| (t.p, self.stat(t).range / t.b_range, Self::boost(t), t.kind)).collect();
        for t in &mut self.towers {
            let (mut a, mut b, mut c, mut sees) = (0f32, 0f32, 0f32, false);
            for h in &help {
                if h.0.flat(t.p) > h.1 || is_support(t.kind) { continue; }
                // Two of a kind do not add up; the best one counts.
                a = a.max(h.2 .0); b = b.max(h.2 .1); c = c.max(h.2 .2);
                sees |= h.3 == RADAR;
            }
            (t.b_rate, t.b_dmg, t.b_range, t.sees) = (1. + a, 1. + b, (1. + c) * if self.storm > 0. && !sees { 0.85 } else { 1. }, sees);
        }
        for i in 0..self.towers.len() {
            let (kind, p, st) = { let t = &self.towers[i]; (t.kind, t.p, self.stat(t)) };
            if kind == MINE {
                if self.enemies.iter().any(|e| !ENEMIES[e.kind].air && e.p.flat(p) < 0.6 + ENEMIES[e.kind].radius * 0.7) { kaboom.push(i); }
                continue;
            }
            if kind == NAILS { if self.nails(i, st, dt) { kaboom.push(i); } continue; }
            let (rage, fast) = (self.rage > 0., self.on(cheat::RAPID));
            let t = &mut self.towers[i];
            t.buff = pat.is_some_and(|q| q.flat(p) < 6.0);
            t.recoil = (t.recoil - dt * 7.).max(0.);
            if t.down > 0. {
                t.down -= dt;
                if t.down <= 0. { t.hp = t.max; }
                if self.rng.f() < dt * 8. { self.puff(p + v3(0., 0.6, 0.), 1, 0.9, [0.1, 0.1, 0.1, 0.6]); }
                continue;
            }
            t.hp = (t.hp + t.max * 0.012 * dt).min(t.max);
            let rate = if fast { 4. } else { 1. } * if rage { 2. } else { 1. } * if t.buff { 1.25 } else { 1. } * t.b_rate;
            let seer = t.sees;
            t.cd -= dt * rate;
            t.cd2 -= dt * rate;
            let (cd, id, br, lvl, mode) = (t.cd, t.id, t.branch, t.lvl, t.mode);
            match kind {
                TACO | MARIACHI | RADAR | LAUNDRY => {
                    if kind == MARIACHI && self.phase == Phase::Wave && cd <= 0. {
                        self.towers[i].cd = 0.55;
                        let v = v3(self.rng.r(-0.5, 0.5), 1.3, self.rng.r(-0.5, 0.5));
                        self.fx.push(Fx { p: p + v3(0., 1.6, 0.), v, c: [1., 0.8, 0.25, 0.8], size: 0.12, grow: 0.05, life: 1.1, max: 1.1, grav: 0., drag: 0.3, kind: 0, rot: 0. });
                    }
                }
                DOGS | JAGUAR | DRONES | GANSOS | CHUPA | AGUILAS => self.pets(i, st, dt * rate, dt),
                SILO => {
                    if cd <= 0. && self.phase == Phase::Wave {
                        if let Some(g) = self.crowd(5.) {
                            self.towers[i].cd = st.every;
                            self.towers[i].recoil = 1.;
                            for n in 0..if br == 1 { 5 } else { 1 } {
                                let o = if n == 0 { v3(0., 0., 0.) } else { let a = n as f32 * 1.57; v3(a.cos() * 4., 0., a.sin() * 4.) };
                                self.shots.push(Shot { kind: Sk::Nuke, p: p + v3(0., 0.6, 0.), v: v3(0., 4., 0.), goal: g + o, target: 0, dmg: st.dmg, splash: st.splash, t: 2.7 + n as f32 * 0.12, src: id, mega: n > 0, fire: 0. });
                            }
                            self.puff(p, 26, 2.2, [0.9, 0.88, 0.85, 0.7]);
                            self.ev(Ev::Launch, p, 2.);
                        }
                    }
                }
                OJO => {
                    if cd <= 0. && self.phase == Phase::Wave {
                        if let Some(g) = self.crowd(3.) {
                            let len = if br == 1 { 8. } else { 5. };
                            self.towers[i].cd = st.every;
                            self.beams.push(Beam { p: g, t: len, max: len, src: id, tick: 0., r: st.splash, dps: st.dmg * 10. });
                            self.ev(Ev::Beam, g, 1.);
                        }
                    }
                }
                MELAZA | COBRAS | CAMPANA | BOLA | LLANTAS | TRUCK | TREN | TORNADO | TIEMPO | PARCA | CERBERO | PUERTA | SOLNEGRO => self.power_build(i, kind, br, st, dt * rate),
                PINATA | BOOMBOX | CROCPIT => { if cd <= 0. { self.pulse(i, kind, br, st); } }
                GROW | LAB => {
                    if self.rng.f() < dt * 1.3 {
                        let c = if kind == LAB { [0.9, 0.95, 1., 0.4] } else { [0.6, 0.85, 0.5, 0.25] };
                        self.fx.push(Fx { p: p + v3(0.2, 2.5, -0.6), v: v3(0.3, 0.7, 0.), c, size: 0.2, grow: 0.5, life: 2., max: 2., grav: 0., drag: 0.3, kind: 1, rot: 0. });
                    }
                }
                HAZE => self.haze(i, st, dt),
                HELI | PLATILLO => self.birds(i, st, dt * rate, dt),
                HIPPO => {
                    if cd <= 0. && self.phase == Phase::Wave && self.enemies.iter().any(|e| !ENEMIES[e.kind].air) {
                        let mut b = (1e9, 0., 0);
                        for (k, q) in self.map.paths.iter().enumerate() {
                            let n = q.nearest(p);
                            if n.0 < b.0 { b = (n.0, n.1, k); }
                        }
                        for k in 0..if br == 2 { 3 } else { 1 } {
                            self.hippos.push(Hippo { path: b.2, s: b.1 + 2. - k as f32 * 1.7, p, yaw: 0., dmg: st.dmg, sp: if br == 1 { 9. } else { 6. }, phase: k as f32, left: 34. + lvl as f32 * 5., hit: vec![], glow: br == 1, small: br == 2, src: id, cart: false });
                        }
                        self.towers[i].cd = st.every;
                        self.ev(Ev::Hippo, p, 1.);
                    }
                }
                _ => {
                    let sees = kind == SNIPER || seer;
                    let d = &TOWERS[kind];
                    let ground = d.ground || (kind == SAM && br == 2);
                    let Some(k) = self.pick(p, st.range, d.min, d.air, ground, mode, sees, kind == SAM || kind == MAGNET) else {
                        self.towers[i].target = 0;
                        self.towers[i].spin = (self.towers[i].spin - dt * 0.8).max(0.);
                        continue;
                    };
                    let (ep, ev, eh, tid) = {
                        let e = &self.enemies[k];
                        let v = if e.stun > 0. { 0. } else { ENEMIES[e.kind].speed * (1. - e.slow) };
                        (e.p, v3(e.yaw.sin(), 0., e.yaw.cos()) * v, Self::aim_p(e), e.id)
                    };
                    let want = (ep.x - p.x).atan2(ep.z - p.z);
                    let t = &mut self.towers[i];
                    t.target = tid;
                    t.yaw = turn(t.yaw, want, dt * match kind { MORTAR | TREBUCHET | KATYUSHA => 2.5, TANQUE | RAILGUN | MAGNET | VOLCAN => 4., TITAN | CUERNO => 6., _ => 9. });
                    t.spin = (t.spin + dt * 1.2).min(1.);
                    let off = (want - t.yaw).sin().abs();
                    if cd > 0. || off > 0.35 { continue; }
                    t.cd = if kind == MINIGUN { st.every * lerp(4., 1., if br == 2 { 1. } else { t.spin }) } else { st.every };
                    t.recoil = 1.;
                    if kind != SOLAR { t.man = (t.man + 1) % 3; }
                    let (man, yaw) = (t.man, t.yaw);
                    let f = v3(yaw.sin(), 0., yaw.cos());
                    let s = v3(yaw.cos(), 0., -yaw.sin());
                    self.fire(i, kind, br, id, k, st, p, f, s, man, ep, ev, eh, tid);
                }
            }
        }
        for i in kaboom.into_iter().rev() {
            let t = self.towers.remove(i);
            if t.kind == NAILS { self.puff(t.p, 6, 0.8, [0.5, 0.45, 0.4, 0.5]); continue; }
            self.boom(t.p + v3(0., 0.2, 0.), 3., true);
            let d = self.stat(&t);
            self.blast(t.p, d.splash, d.dmg * (1. + self.wave as f32 * 0.05), 0, false, true, Dt::Blast);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn fire(&mut self, i: usize, kind: usize, br: usize, id: u32, k: usize, st: Stat, p: V3, f: V3, s: V3, man: usize, ep: V3, ev: V3, eh: V3, tid: u32) {
        let j = |r: &mut Rng, a: f32| v3(r.r(-a, a), r.r(-a, a), r.r(-a, a));
        match kind {
            SICARIO => {
                let o = [(-0.55, 0.25), (0.55, 0.25), (0., -0.45)][man];
                let a = p + s * o.0 + f * (o.1 + 0.85) + v3(0., 0.8, 0.);
                let b = eh + j(&mut self.rng, 0.2);
                self.tracer(a, b, [1., 0.85, 0.45], 0.045);
                self.muzzle(a, 0.2);
                self.ev(Ev::Rifle, p, 1.);
                self.hurt(k, st.dmg, Dt::Bullet, id);
                if br == 1 && self.towers[i].cd2 <= 0. && ep.y < 1. {
                    self.towers[i].cd2 = 2.2;
                    self.lob(Sk::Grenade, a, ep + ev * 0.7, 0.7, st.dmg * 3.2, 1.9, id, false, 0.);
                }
            }
            FIFTY => {
                let o = if br == 1 { (man % 2) as f32 * 0.5 - 0.25 } else { 0. };
                let a = p + f * 1.7 + s * o + v3(0., 0.95, 0.);
                let b = eh + j(&mut self.rng, 0.25);
                self.tracer(a, b, if br == 2 { [1., 0.4, 0.12] } else { [1., 0.8, 0.35] }, 0.075);
                self.muzzle(a, 0.34);
                self.ev(Ev::Fifty, p, 1.);
                // Brass.
                let v = s * 1.6 + v3(0., 2.2, 0.) + j(&mut self.rng, 0.5);
                self.fx.push(Fx { p: p + v3(0., 0.9, 0.), v, c: [1., 0.7, 0.25, 0.8], size: 0.035, grow: 0., life: 0.6, max: 0.6, grav: 9., drag: 0., kind: 2, rot: 0. });
                self.hurt(k, st.dmg, if br == 2 { Dt::Fire } else { Dt::Bullet }, id);
                if br == 2 { self.ignite(k, st.dmg * 1.4, 2.); }
            }
            RPG => {
                let a = p + f * 0.6 + v3(0., 1., 0.) + s * 0.2;
                for n in 0..if br == 1 { 3 } else { 1 } {
                    let v = (eh - a).norm() * 7. + s * ((n as f32 - 1.) * if br == 1 { 3. } else { 0. }) + v3(0., 0.8, 0.);
                    self.shots.push(Shot { kind: Sk::Rocket, p: a, v, goal: eh, target: tid, dmg: st.dmg, splash: st.splash, t: 3., src: id, mega: br == 2, fire: if br == 2 { st.dmg * 0.14 } else { 0. } });
                }
                self.muzzle(a, 0.5);
                self.puff(p + f * -0.9 + v3(0., 0.8, 0.), 4, 0.6, [0.8, 0.78, 0.72, 0.5]);
                self.ev(Ev::Launch, p, 1.);
            }
            SNIPER => {
                let a = p + v3(0., 4., 0.) + f * 1.2;
                self.tracer(a, eh, [0.7, 0.95, 1.], 0.09);
                self.fx.push(Fx { p: (a + eh) * 0.5, v: (eh - a) * 0.0001, c: [0.6, 0.85, 1., 0.35], size: 0.05, grow: 0., life: 0.2, max: 0.2, grav: 0., drag: 0., kind: 2, rot: (eh - a).len() });
                self.muzzle(a, 0.4);
                self.ev(Ev::Sniper, p, 1.);
                let e = &self.enemies[k];
                let mut d = st.dmg;
                if br == 2 {
                    if ENEMIES[e.kind].boss { d *= 2.; } else if e.hp < e.max * 0.25 + d { d = e.max * 4.; }
                }
                self.hurt(k, d, if br == 1 { Dt::Pierce } else { Dt::Bullet }, id);
            }
            FLAME => {
                let a = p + f * 1.3 + v3(0., 0.75, 0.);
                for _ in 0..2 {
                    let v = f * self.rng.r(8., 11.) * (st.range / 6.) + j(&mut self.rng, 1.1);
                    let l = self.rng.r(0.4, 0.62);
                    let c = if br == 2 { [0.25, 0.5, 1., 0.9] } else { [1., 0.42, 0.09, 0.9] };
                    self.fx.push(Fx { p: a, v, c, size: 0.25, grow: 2.3, life: l, max: l, grav: -1.5, drag: 0.9, kind: 0, rot: 0. });
                }
                if man == 0 { self.lights.push(Light { p: a + f * 2.5, c: if br == 2 { [1., 2., 5.] } else { [5., 2.2, 0.6] }, r: 7., t: 0.16, max: 0.16 }); }
                self.ev(Ev::Flame, p, 1.);
                for n in 0..self.enemies.len() {
                    let e = &self.enemies[n];
                    if e.hp <= 0. || ENEMIES[e.kind].air { continue; }
                    let d = e.p - p;
                    let l = d.flat(v3(0., 0., 0.));
                    if l < st.range + 0.4 && (d.x * f.x + d.z * f.z) / l.max(0.01) > 0.86 {
                        self.hurt(n, st.dmg, if br == 2 { Dt::Pierce } else { Dt::Fire }, id);
                        self.ignite(n, st.dmg * 2.2, 2.5);
                    }
                }
                if br == 1 && self.towers[i].cd2 <= 0. {
                    self.towers[i].cd2 = 0.9;
                    self.pools.push(Pool { p: v3(ep.x, 0., ep.z), r: 1.5, dps: st.dmg * 3.2, t: 3.5, src: id, gas: false });
                }
            }
            MORTAR => {
                let l = ep.flat(p);
                let t = 0.9 + l * 0.06;
                let a = p + v3(0., 1.5, 0.) + f * 0.4;
                self.lob(Sk::Mortar, a, v3(ep.x, 0., ep.z) + ev * (t * 0.9), t, st.dmg, st.splash, id, br == 1, 0.);
                self.muzzle(a, 0.6);
                self.puff(a, 4, 0.6, [0.6, 0.58, 0.55, 0.5]);
                self.ev(Ev::Thump, p, 1.);
            }
            SAM => {
                for n in 0..if br == 1 { 4 } else { 1 } {
                    let o = if n % 2 == 0 { -0.45 } else { 0.45 };
                    let a = p + v3(0., 1.4, 0.) + s * o;
                    let v = f * 4. + v3(0., 7., 0.) + s * ((n as f32 - 1.5) * if br == 1 { 2.4 } else { 0. });
                    self.shots.push(Shot { kind: Sk::Missile, p: a, v, goal: eh, target: tid, dmg: st.dmg, splash: st.splash, t: 4., src: id, mega: false, fire: 0. });
                }
                self.puff(p + v3(0., 0.8, 0.), 5, 0.8, [0.85, 0.85, 0.85, 0.5]);
                self.ev(Ev::Missile, p, 1.);
            }
            RESORTERA..=SOLNEGRO => self.fire_card2(i, kind, br, id, k, st, p, f, s, man, ep, ev, eh, tid),
            _ => self.fire_card(i, kind, br, id, k, st, p, f, s, man, ep, ev, eh, tid),
        }
    }
    pub(crate) fn ignite(&mut self, i: usize, dps: f32, t: f32) {
        let e = &mut self.enemies[i];
        e.burn = e.burn.max(dps);
        if e.burn_t <= 0. { e.burn = dps; }
        e.burn_t = t;
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lob(&mut self, kind: Sk, a: V3, b: V3, t: f32, dmg: f32, splash: f32, src: u32, mega: bool, fire: f32) {
        let d = b - a;
        let v = v3(d.x / t, d.y / t + 9. * t, d.z / t);
        self.shots.push(Shot { kind, p: a, v, goal: b, target: 0, dmg, splash, t, src, mega, fire });
    }
    fn haze(&mut self, i: usize, st: Stat, dt: f32) {
        let (p, br, lvl, id, cd) = { let t = &self.towers[i]; (t.p, t.branch, t.lvl, t.id, t.cd) };
        let live = self.enemies.iter().any(|e| !ENEMIES[e.kind].air && e.p.flat(p) < st.range + 2.);
        if live || self.rng.f() < 0.12 {
            if self.rng.f() < dt * 26. {
                let a = self.rng.r(0., TAU);
                let d = self.rng.r(0.3, 1.).sqrt() * st.range;
                let c = [[1., 0.35, 0.75, 0.2], [0.4, 0.95, 0.6, 0.2], [0.65, 0.45, 1., 0.2]][self.rng.i(3)];
                let v = v3(a.cos() * d * 0.42, 0.25, a.sin() * d * 0.42);
                self.fx.push(Fx { p: p + v3(0., 1., 0.), v, c, size: 0.7, grow: 0.9, life: 2.6, max: 2.6, grav: 0., drag: 0.25, kind: 5, rot: a });
            }
        }
        let slow = [0.38, 0.45, 0.52, if br == 2 { 0.74 } else { 0.55 }][lvl];
        let tick = cd <= 0.;
        if tick {
            self.towers[i].cd = st.every;
            if live { self.ev(Ev::Haze, p, 1.); }
        }
        for n in 0..self.enemies.len() {
            let e = &mut self.enemies[n];
            let d = &ENEMIES[e.kind];
            if d.air || e.hp <= 0. || e.p.flat(p) > st.range { continue; }
            e.slow = e.slow.max(slow);
            if tick {
                let ch = 0.035 + lvl as f32 * 0.015;
                if d.foot && e.trip <= 0. && self.rng.f() < ch { e.trip = 1.8; }
                let (q, foot) = (e.p, d.foot);
                self.hurt(n, st.dmg, Dt::Pierce, id);
                if br == 1 && foot {
                    // Swing at whoever is closest.
                    if let Some(m) = (0..self.enemies.len()).find(|&m| m != n && self.enemies[m].hp > 0. && !ENEMIES[self.enemies[m].kind].air && self.enemies[m].p.flat(q) < 1.8) {
                        self.hurt(m, st.dmg * 1.1, Dt::Pierce, id);
                    }
                }
            }
        }
    }
    fn birds(&mut self, i: usize, st: Stat, rdt: f32, dt: f32) {
        let (pad, br, id, mode, ufo) = { let t = &self.towers[i]; (t.p, t.branch, t.id, t.mode, t.kind == PLATILLO) };
        for n in 0..if br == 1 { 2 } else { 1 } {
            let mut b = self.towers[i].birds[n];
            let tgt = self.pick(pad, st.range, 0., true, true, if n == 1 { 2 } else { mode }, false, false);
            let active = tgt.is_some();
            let (goal, face) = if let Some(k) = tgt {
                let e = &self.enemies[k];
                let a = self.time * 0.5 + n as f32 * PI + id as f32;
                (e.p + v3(a.cos() * 4.8, 4.6 - e.p.y * 0.5, a.sin() * 4.8), (e.p.x - b.p.x).atan2(e.p.z - b.p.z))
            } else if self.phase == Phase::Wave {
                let a = self.time * 0.6 + n as f32 * PI;
                (pad + v3(a.cos() * 3.5, 4.2, a.sin() * 3.5), a * -1.)
            } else {
                (pad + v3(if n == 1 { 1.3 } else { 0. }, if n == 1 { 2.8 } else { 0.38 }, 0.), self.towers[i].yaw)
            };
            let d = goal - b.p;
            let l = d.len();
            let want = d * (1. / l.max(0.01)) * (l * 1.6).min(9.);
            b.v = b.v + (want - b.v) * (dt * 2.4).min(1.);
            b.p = b.p + b.v * dt;
            b.yaw = turn(b.yaw, face, dt * 3.);
            b.cd -= rdt;
            b.rk -= rdt;
            if active {
                let k = tgt.unwrap();
                let (eh, ep, tid) = { let e = &self.enemies[k]; (Self::aim_p(e), e.p, e.id) };
                if ep.flat(b.p) < 9. {
                    let f = v3(b.yaw.sin(), 0., b.yaw.cos());
                    let a = b.p + f * 1.7 + v3(0., 0.1, 0.);
                    if ufo {
                        if b.cd <= 0. {
                            b.cd = st.every;
                            self.still(b.p + v3(0., -0.2, 0.), eh, [0.35, 1., 0.6, 0.9], 0.07, 0.1);
                            self.ev(Ev::Laser, b.p, 0.6);
                            self.hurt(k, st.dmg, Dt::Pierce, id);
                        }
                        if b.rk <= 0. {
                            // Somebody on foot goes for a ride.
                            if let Some(m) = (0..self.enemies.len()).filter(|&m| { let e = &self.enemies[m]; ENEMIES[e.kind].foot && e.hp > 0. && e.lift <= 0. && e.p.flat(b.p) < 6. }).max_by(|&a, &c| self.enemies[a].hp.total_cmp(&self.enemies[c].hp)) {
                                b.rk = if br == 2 { 1.6 } else { 3.4 };
                                self.grab(m, 1.3, 0., id, true);
                                self.ev(Ev::Beam, b.p, 0.5);
                            }
                        }
                    } else if b.cd <= 0. {
                        b.cd = st.every;
                        self.tracer(a, eh, [1., 0.75, 0.3], 0.06);
                        self.muzzle(a, 0.28);
                        self.ev(Ev::Fifty, b.p, 0.6);
                        self.hurt(k, st.dmg, Dt::Bullet, id);
                    }
                    if !ufo && br == 2 && b.rk <= 0. {
                        b.rk = 1.6;
                        for q in 0..2 {
                            let s = v3(b.yaw.cos(), 0., -b.yaw.sin()) * (q as f32 * 1.7 - 0.85);
                            self.shots.push(Shot { kind: Sk::Pod, p: b.p + s, v: f * 9., goal: eh, target: tid, dmg: st.dmg * 3.6, splash: 1.8, t: 3., src: id, mega: false, fire: 0. });
                        }
                        self.ev(Ev::Launch, b.p, 0.7);
                    }
                }
            }
            self.towers[i].birds[n] = b;
        }
    }
    fn step_patron(&mut self, dt: f32) {
        let p = &mut self.patron;
        p.max = 500. + self.wave as f32 * 35.;
        if p.down > 0. {
            p.down -= dt;
            if p.down <= 0. {
                p.hp = p.max;
                p.p = v3(self.map.stash.x - 2., 0., self.map.stash.z - 3.);
                p.goal = p.p;
            }
            return;
        }
        p.hp = (p.hp + p.max * 0.02 * dt).min(p.max);
        let d = p.goal - p.p;
        let l = d.flat(v3(0., 0., 0.));
        p.moving = l > 0.1;
        if p.moving {
            p.p = p.p + d * ((6.2 * dt).min(l) / l);
            p.yaw = turn(p.yaw, d.x.atan2(d.z), dt * 10.);
            p.phase += dt;
        }
        p.cd -= dt * if self.rage > 0. { 2. } else { 1. };
        let (q, cd) = (p.p, p.cd);
        if let Some(k) = self.pick(q, 8.5, 0., true, true, 0, true, false) {
            let eh = Self::aim_p(&self.enemies[k]);
            let want = (eh.x - q.x).atan2(eh.z - q.z);
            let p = &mut self.patron;
            p.aim = 0.5;
            if !p.moving { p.yaw = turn(p.yaw, want, dt * 10.); }
            if cd <= 0. {
                p.cd = 0.16;
                let a = q + v3(want.sin() * 0.9, 0.8, want.cos() * 0.9);
                self.tracer(a, eh, [1., 0.9, 0.3], 0.06);
                self.muzzle(a, 0.3);
                self.ev(Ev::Gold, q, 1.);
                self.hurt(k, 11. + self.wave as f32 * 2.4, Dt::Bullet, 1);
            }
        }
    }
    fn step_shots(&mut self, dt: f32) {
        let mut hits = vec![];
        for (i, s) in self.shots.iter_mut().enumerate() {
            s.t -= dt;
            let mut done = s.t <= 0.;
            match s.kind {
                Sk::Nuke => {
                    // Up, out of sight, and down again on the other side.
                    if s.t > 1.5 { s.v.y += 26. * dt; s.p = s.p + s.v * dt; }
                    else { let u = (s.t / 1.1).clamp(0., 1.); s.p = v3(s.goal.x + u * 5., u * 34., s.goal.z - u * 4.); s.v = v3(-5., -34., 4.); }
                    self.fx.push(Fx { p: s.p - s.v.norm() * 1.2, v: v3(0., 0., 0.), c: [0.85, 0.82, 0.8, 0.6], size: 0.5, grow: 1.4, life: 1.1, max: 1.1, grav: 0., drag: 0., kind: 1, rot: s.t * 9. });
                    self.fx.push(Fx { p: s.p - s.v.norm() * 1.1, v: v3(0., 0., 0.), c: [1., 0.6, 0.2, 1.], size: 0.8, grow: -0.5, life: 0.1, max: 0.1, grav: 0., drag: 0., kind: 0, rot: 0. });
                }
                Sk::Scoop | Sk::Bee | Sk::Round => {
                    if s.kind != Sk::Round { if let Some(e) = self.enemies.iter().find(|e| e.id == s.target && e.hp > 0.) { s.goal = Self::aim_p(e); } }
                    let d = s.goal - s.p;
                    let l = d.len();
                    let sp = match s.kind { Sk::Bee => 11., Sk::Round => 34., _ => 15. };
                    s.v = if s.kind == Sk::Bee { (s.v.norm() + d.norm() * (dt * 9.) + v3((s.t * 31.).sin(), (s.t * 23.).cos(), (s.t * 27.).cos()) * 0.12).norm() * sp } else { d.norm() * sp };
                    s.p = s.p + s.v * dt;
                    done |= l < sp * dt + 0.4;
                }
                Sk::Rocket | Sk::Missile | Sk::Pod | Sk::Cohete | Sk::Skull => {
                    if let Some(e) = self.enemies.iter().find(|e| e.id == s.target && e.hp > 0.) { s.goal = Self::aim_p(e); }
                    let d = s.goal - s.p;
                    let l = d.len();
                    let top = if s.kind == Sk::Missile { 19. } else { 17. };
                    let sp = (s.v.len() + dt * 34.).min(top);
                    let steer = if s.kind == Sk::Missile { 5.5 } else { 7. };
                    s.v = (s.v.norm() + d.norm() * (dt * steer * (1. + 3. / l.max(0.5)))).norm() * sp;
                    s.p = s.p + s.v * dt;
                    done |= l < sp * dt + 0.45 || s.p.y < 0.;
                    let c = if s.kind == Sk::Missile { [0.9, 0.9, 0.92, 0.45] } else { [0.7, 0.66, 0.62, 0.5] };
                    self.fx.push(Fx { p: s.p, v: v3(0., 0.3, 0.), c, size: 0.13, grow: 0.5, life: 0.7, max: 0.7, grav: 0., drag: 0., kind: 1, rot: s.t * 9. });
                    self.fx.push(Fx { p: s.p - s.v * 0.02, v: v3(0., 0., 0.), c: [1., 0.6, 0.2, 1.], size: 0.26, grow: -0.5, life: 0.09, max: 0.09, grav: 0., drag: 0., kind: 0, rot: 0. });
                }
                Sk::TankShell => s.p = s.p + s.v * dt,
                _ => {
                    s.v.y -= 18. * dt;
                    s.p = s.p + s.v * dt;
                    if matches!(s.kind, Sk::Katy | Sk::Lava | Sk::Bottle) || s.kind == Sk::Boulder && s.fire > 0. {
                        let hot = s.kind != Sk::Katy;
                        self.fx.push(Fx { p: s.p, v: v3(0., 0.3, 0.), c: if hot { [1., 0.45, 0.1, 0.9] } else { [0.7, 0.66, 0.62, 0.5] }, size: 0.16, grow: 0.3, life: 0.4, max: 0.4, grav: 0., drag: 0., kind: if hot { 0 } else { 1 }, rot: s.t * 9. });
                    }
                    done |= s.p.y < 0. && s.v.y < 0.;
                }
            }
            if done { hits.push(i); }
        }
        for i in hits.into_iter().rev() {
            let s = self.shots.swap_remove(i);
            if s.kind == Sk::TankShell {
                self.boom(s.goal, 1.3, false);
                self.hurt_tower(s.target, s.dmg);
                continue;
            }
            if self.land(&s) || self.land2(&s) { continue; }
            let p = if s.kind.lobbed() { v3(s.p.x, 0.1, s.p.z) } else { s.p };
            self.boom(p, s.splash * if s.mega && s.kind == Sk::Rocket { 1.15 } else { 0.85 }, true);
            let air = matches!(s.kind, Sk::Rocket | Sk::Missile | Sk::Pod | Sk::Nuke);
            self.blast(p, s.splash, s.dmg, s.src, air, true, Dt::Blast);
            if s.kind == Sk::Boulder { self.shove(p, s.splash, 2.4, 0.5); }
            if s.fire > 0. { self.pools.push(Pool { p: v3(p.x, 0., p.z), r: s.splash * 0.8, dps: s.fire * 2., t: if s.kind == Sk::Gas { 4. } else { 3. }, src: s.src, gas: s.kind == Sk::Gas }); }
            if s.kind == Sk::Mortar && s.mega {
                for k in 0..5 {
                    let a = k as f32 * 1.2566 + s.p.x;
                    self.lob(Sk::Bomblet, p + v3(0., 0.3, 0.), p + v3(a.cos() * 2.4, 0., a.sin() * 2.4), 0.55, s.dmg * 0.55, 1.7, s.src, false, 0.);
                }
            }
        }
    }
    fn step_misc(&mut self, dt: f32) {
        // Hippos.
        let mut hs = std::mem::take(&mut self.hippos);
        for h in &mut hs {
            h.s -= h.sp * dt;
            h.left -= h.sp * dt;
            h.phase += dt * h.sp;
            let (q, yaw) = self.map.paths[h.path].at(h.s);
            let to = q - h.p;
            let l = to.len();
            h.p = if l > 1. { h.p + to * ((h.sp * 1.6 * dt).min(l) / l) } else { q };
            h.yaw = if l > 1. { to.x.atan2(to.z) } else { turn(h.yaw, yaw + PI, dt * 9.) };
            if self.rng.f() < dt * 14. { self.puff(h.p, 1, 0.7, [0.7, 0.6, 0.45, 0.45]); }
            for i in 0..self.enemies.len() {
                let e = &self.enemies[i];
                if ENEMIES[e.kind].air || e.hp <= 0. || h.hit.contains(&e.id) || e.p.flat(h.p) > 1.3 + ENEMIES[e.kind].radius { continue; }
                let boss = ENEMIES[e.kind].boss;
                h.hit.push(e.id);
                self.shake = (self.shake + 0.12).min(0.8);
                let e = &mut self.enemies[i];
                if !boss { e.push = e.push.max(18.); e.stun = e.stun.max(0.7); }
                let q = e.p;
                self.puff(q, 5, 0.8, [0.8, 0.7, 0.55, 0.5]);
                self.ev(Ev::Hit, q, 1.);
                self.hurt(i, h.dmg, Dt::Blast, h.src);
            }
        }
        let door = self.map.door();
        hs.retain(|h| h.left > 0. && h.s > door + 1.);
        self.hippos.append(&mut hs);
        // Fallen bricks go home after a few seconds.
        let st = self.map.stash;
        for d in &mut self.drops {
            if d.fly > 0. {
                d.fly += dt * 1.5;
            } else {
                d.t -= dt;
                if d.t <= 0. { d.fly = 0.01; }
            }
        }
        let back: i32 = self.drops.iter().filter(|d| d.fly >= 1.).map(|d| d.n).sum();
        if back > 0 {
            self.stash += back;
            self.drops.retain(|d| d.fly < 1.);
            self.ev(Ev::Drop, st, back as f32);
        }
        // Burning ground.
        for k in 0..self.pools.len() {
            let (p, r, dps, src) = { let q = &mut self.pools[k]; q.t -= dt; (q.p, q.r, q.dps, q.src) };
            if self.pools[k].gas {
                if self.rng.f() < dt * 12. {
                    let a = self.rng.r(0., TAU);
                    let d = self.rng.f().sqrt() * r;
                    self.fx.push(Fx { p: p + v3(a.cos() * d, 0.4, a.sin() * d), v: v3(0., 0.4, 0.), c: [0.95, 0.35, 0.1, 0.3], size: 0.7, grow: 0.7, life: 1.4, max: 1.4, grav: 0., drag: 0., kind: 5, rot: a });
                }
                for e in &mut self.enemies {
                    if !ENEMIES[e.kind].air && e.p.flat(p) < r { e.poison = e.poison.max(dps); e.poison_t = 2.2; e.slow = e.slow.max(0.4); e.lift_src = src; }
                }
                continue;
            }
            if self.rng.f() < dt * 22. {
                let a = self.rng.r(0., TAU);
                let d = self.rng.f().sqrt() * r;
                self.fx.push(Fx { p: p + v3(a.cos() * d, 0.1, a.sin() * d), v: v3(0., 1.8, 0.), c: [1., 0.4, 0.08, 0.9], size: 0.42, grow: -0.3, life: 0.5, max: 0.5, grav: 0., drag: 0., kind: 0, rot: 0. });
            }
            for i in 0..self.enemies.len() {
                if !ENEMIES[self.enemies[i].kind].air && self.enemies[i].p.flat(p) < r { self.hurt(i, dps * dt, Dt::Fire, src); }
            }
        }
        self.pools.retain(|p| p.t > 0.);
        // Money rain.
        for k in 0..self.rains.len() {
            self.rains[k].t -= dt;
            let p = self.rains[k].p;
            for _ in 0..3 {
                let q = p + v3(self.rng.r(-4., 4.), self.rng.r(5., 8.), self.rng.r(-4., 4.));
                let r = self.rng.r(0., TAU);
                self.fx.push(Fx { p: q, v: v3(0., -1., 0.), c: [0.35, 0.78, 0.32, 1.], size: 0.22, grow: 0., life: 3.2, max: 3.2, grav: 2., drag: 0.9, kind: 4, rot: r });
            }
            for e in &mut self.enemies {
                let d = &ENEMIES[e.kind];
                if d.foot && e.paid < self.time && e.p.flat(p) < 5.5 {
                    e.stun = 4.5;
                    e.paid = self.time + 9.;
                }
            }
        }
        self.rains.retain(|r| r.t > 0.);
        // Planes: bombers and smugglers.
        let mut ps = std::mem::take(&mut self.planes);
        for q in &mut ps {
            q.t += dt;
            let f = v3(q.yaw.sin(), 0., q.yaw.cos());
            if q.cargo > 0 {
                q.p = q.p + f * ((3. + q.t * 7.) * dt) + v3(0., smooth(0.3, 2., q.t) * 3.6 * dt, 0.);
                if q.t > 4. {
                    self.cash += q.pay as f32;
                    self.earned += q.pay as f32;
                    self.shipped += q.cargo;
                    let (n, pay) = (q.cargo, q.pay);
                    q.cargo = 0;
                    self.ev(Ev::Cash, st, 99.);
                    self.pop(st + v3(0., 3., 0.), pay as f32);
                    self.say(0, &format!("Shipment landed: {n} bricks for ${pay}"));
                    for _ in 0..24 { self.bill(st + v3(0., 2.5, 0.), 4.); }
                }
            } else {
                q.p = q.p + f * (24. * dt);
                let along = (q.p.x - q.drop.x) * f.x + (q.p.z - q.drop.z) * f.z;
                q.next -= dt;
                if q.bombs > 0 && along > -16. && q.next <= 0. {
                    q.bombs -= 1;
                    q.next = 0.075;
                    let o = v3(f.z, 0., -f.x) * self.rng.r(-1.2, 1.2);
                    self.shots.push(Shot { kind: Sk::Bomb, p: q.p + o, v: f * 8. + v3(0., -2., 0.), goal: q.p, target: 0, dmg: 190. + self.wave as f32 * 32., splash: 3.3, t: 4., src: 0, mega: false, fire: 0. });
                }
            }
        }
        ps.retain(|q| q.t < 6.5);
        self.planes.append(&mut ps);
    }
    fn step_fx(&mut self, dt: f32) {
        for f in &mut self.fx {
            f.life -= dt;
            f.v.y -= f.grav * dt;
            f.v = f.v * (1. - (f.drag * dt).min(0.9));
            f.p = f.p + f.v * dt;
            f.size = (f.size + f.grow * dt).max(0.01);
            if f.kind == 4 {
                f.rot += dt * 5.;
                if f.p.y < 0.06 { f.p.y = 0.06; f.v = v3(0., 0., 0.); }
            }
        }
        self.fx.retain(|f| f.life > 0.);
        let n = self.fx.len();
        if n > 3000 { self.fx.drain(0..n - 3000); }
        for l in &mut self.lights { l.t -= dt; }
        self.lights.retain(|l| l.t > 0.);
        for m in &mut self.marks { m.t -= dt; }
        self.marks.retain(|m| m.t > 0.);
        let mut smoke = vec![];
        for d in &mut self.debris {
            d.t -= dt;
            d.v.y -= 13. * dt;
            d.p = d.p + d.v * dt;
            d.r = d.r + d.w * dt;
            if d.p.y < 0.05 {
                d.p.y = 0.05;
                d.v = v3(d.v.x * 0.4, -d.v.y * 0.25, d.v.z * 0.4);
                d.w = d.w * 0.35;
            }
            if d.char_ {
                d.smoke -= dt;
                if d.smoke <= 0. { d.smoke = 0.12; smoke.push(d.p); }
            }
        }
        self.debris.retain(|d| d.t > 0.);
        for p in smoke {
            let a = self.rng.r(0., TAU);
            self.fx.push(Fx { p: p + v3(0., 0.5, 0.), v: v3(0.3, 1.5, 0.), c: [0.09, 0.085, 0.08, 0.5], size: 0.35, grow: 0.8, life: 1.3, max: 1.3, grav: 0., drag: 0.3, kind: 1, rot: a });
        }
    }
    // ---------- saving ----------
    /// One line of text describing the run between waves.
    pub fn save(&self) -> String {
        let mut s = format!("2;{};{};{};{};{};{:.2};{};{};{};{};{};{};{}", self.map.id, self.diff, self.wave, self.cash as i32, self.stash, self.heat, self.price, self.bribe, self.lost, self.kills, self.earned as i32, self.shipped, self.endless as i32);
        for t in &self.towers {
            s += &format!(";{},{:.2},{:.2},{},{},{},{},{}", t.kind, t.p.x, t.p.z, t.lvl, t.branch, t.mode, t.spent, t.kills);
        }
        s
    }
    pub fn load(s: &str, seed: u64) -> Option<Game> {
        let mut it = s.split(';');
        let v = it.next()?;
        if v != "1" && v != "2" { return None; }
        let mut n = || -> Option<f32> { it.next()?.parse().ok() };
        let (map, diff) = (n()? as usize, n()? as usize);
        if map >= N_MAPS || diff > 2 { return None; }
        let mut g = Game::new(map, diff, seed);
        g.wave = n()?.clamp(0., 9999.) as u32;
        g.cash = n()?;
        g.stash = n()? as i32;
        g.heat = n()?.clamp(0., 5.);
        g.price = n()? as i32;
        g.bribe = n()? as i32;
        g.lost = n()? as i32;
        g.kills = n()? as u32;
        g.earned = n()?;
        g.shipped = n()? as i32;
        g.endless = n()? > 0.;
        for t in it {
            let v: Vec<f32> = t.split(',').filter_map(|x| x.parse().ok()).collect();
            if v.len() != 8 || v[0] < 0. || v[0] as usize >= N_TOWERS { continue; }
            g.put_tower(v[0] as usize, v[1], v[2], (v[3] as usize).min(3), (v[4] as usize).min(2), v[6] as i32);
            let t = g.towers.last_mut().unwrap();
            t.mode = (v[5] as u8).min(2);
            t.kills = v[7] as u32;
            t.born = -9.;
        }
        g.warned = true;
        g.said = u32::MAX & !(1 << 5 | 1 << 6);
        Some(g)
    }
}
