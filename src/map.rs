//! Maps: roads, terrain, baked ground texture and scenery.
use crate::math::*;
use crate::mesh::{col, Mesh};

pub struct Path {
    pub p: Vec<V3>,
    pub len: f32,
}
pub const STEP: f32 = 0.25;
impl Path {
    fn new(ctrl: &[(f32, f32)]) -> Path {
        // Catmull-Rom through the control points, then resample to even steps.
        let n = ctrl.len();
        let g = |i: i32| {
            let c = ctrl[i.clamp(0, n as i32 - 1) as usize];
            v3(c.0, 0., c.1)
        };
        let mut raw = vec![];
        for i in 0..n as i32 - 1 {
            let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
            for k in 0..40 {
                let t = k as f32 / 40.0;
                let (t2, t3) = (t * t, t * t * t);
                raw.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2 + (b * 3.0 - a - c * 3.0 + d) * t3) * 0.5);
            }
        }
        raw.push(g(n as i32 - 1));
        let mut p = vec![raw[0]];
        let mut left = STEP;
        for w in raw.windows(2) {
            let l = (w[1] - w[0]).len();
            let mut d = left;
            while d <= l {
                p.push(w[0] + (w[1] - w[0]) * (d / l.max(1e-6)));
                d += STEP;
            }
            left = d - l;
        }
        Path { len: (p.len() - 1) as f32 * STEP, p }
    }
    /// Position and heading at distance s.
    pub fn at(&self, s: f32) -> (V3, f32) {
        let f = (s / STEP).clamp(0., (self.p.len() - 1) as f32 - 0.001);
        let i = f as usize;
        let (a, b) = (self.p[i], self.p[i + 1]);
        // Smooth the heading over a couple of units.
        let (u, v) = (self.p[i.saturating_sub(3)], self.p[(i + 4).min(self.p.len() - 1)]);
        (a + (b - a) * (f - i as f32), (v.x - u.x).atan2(v.z - u.z))
    }
    pub fn nearest(&self, q: V3) -> (f32, f32) {
        let mut best = (1e9, 0.);
        for (i, p) in self.p.iter().enumerate().step_by(2) {
            let d = p.flat(q);
            if d < best.0 {
                best = (d, i as f32 * STEP);
            }
        }
        best
    }
}

pub struct Prop {
    pub mesh: Mesh,
    pub m: M,
    pub tint: [f32; 3],
    pub x: f32,
    pub z: f32,
    /// Radius that blocks building. Zero means it is cleared away instead.
    pub block: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Weather { Clear, Snow, Mist, Ash, Leaves, Sea, Rain, Dust, Petals, Haze, Stars }
/// What a map does on its own while a wave is running.
#[derive(Clone, Copy, PartialEq)]
pub enum Hazard { None, Avalanche, Crocs, Eruption, Darts, Tide, Lightning, Cart, Ghosts, Storm, Abduct }
pub struct Env {
    pub sun: V3,
    pub sun_c: [f32; 3],
    pub sky: [f32; 3],
    pub gnd: [f32; 3],
    pub fog: [f32; 4],
    /// Colour and level. Below -5 there is none.
    pub water: [f32; 4],
    pub night: f32,
    pub snow: f32,
    pub wet: f32,
    /// 0 water, 1 lava, 2 swamp, 3 sea with surf.
    pub liquid: f32,
    pub exposure: f32,
    pub weather: Weather,
}
pub struct Map {
    pub id: usize,
    pub paths: Vec<Path>,
    pub stash: V3,
    pub home: V3,
    pub home_yaw: f32,
    pub props: Vec<Prop>,
    pub env: Env,
    pub dist: Vec<f32>,
}
pub struct Info {
    pub name: &'static str,
    pub desc: &'static str,
    /// Ground pictures: base, second, road, yard.
    pub ground: [&'static str; 4],
    pub hazard: Hazard,
    pub hint: &'static str,
}
pub const N_MAPS: usize = 13;
macro_rules! i { ($n:expr, $d:expr, $g:expr, $h:expr, $t:expr) => { Info { name: $n, desc: $d, ground: $g, hazard: $h, hint: $t } } }
pub static INFO: [Info; N_MAPS] = [
    i!("Valle Verde", "One long jungle road. The best place to learn the business.", ["grass", "jungle", "road", "pavers"], Hazard::None, ""),
    i!("Frontera", "Desert border. Two roads in, nowhere to hide.", ["sand", "cracked", "redroad", "pavers"], Hazard::None, ""),
    i!("Puerto Negro", "The docks at midnight. Two roads, short tempers.", ["concrete", "gravel", "asphalt", "cobble"], Hazard::None, ""),
    i!("Sierra Blanca", "Switchbacks down a frozen mountain. Avalanches do not take sides.", ["snow", "ice", "mud", "cobble"], Hazard::Avalanche, "Avalanche! Everyone on that stretch is buried for a moment."),
    i!("Pantano", "A swamp with two trails and a lot of eyes in the water.", ["moss", "mud", "road", "pavers"], Hazard::Crocs, "The wild crocodiles are hungry. They are not on anyone's payroll."),
    i!("Volcán", "The road spirals around the crater. The crater has opinions.", ["ash", "lavarock", "gravel", "cobble"], Hazard::Eruption, "The volcano is awake. Lava bombs on the road!"),
    i!("Ruinas", "Square temple roads, sharp corners, very old traps.", ["jungle", "moss", "ruin", "ruin"], Hazard::Darts, "The temple traps still work after a thousand years."),
    i!("Playa Dorada", "They land from the sea on both sides of the beach.", ["beach", "grass", "sand", "pavers"], Hazard::Tide, "Big wave! It drags them back toward the sea."),
    i!("Ciudad Neón", "Rain, neon and two roads that meet downtown.", ["concrete", "cobble", "asphalt", "pavers"], Hazard::Lightning, "Lightning over the city. It likes metal."),
    i!("Mina Honda", "Long tight switchbacks at the bottom of the pit. Mind the carts.", ["gravel", "ore", "road", "concrete"], Hazard::Cart, "A runaway mine cart is coming down the road!"),
    i!("Cementerio", "Day of the Dead. The road crosses itself, and so should you.", ["petals", "dark", "cobble", "pavers"], Hazard::Ghosts, "The abuelos have woken up, and they are on your side."),
    i!("Gran Salar", "A white desert with three ways in. Nothing to hide behind.", ["salt", "cracked", "asphalt", "concrete"], Hazard::Storm, "Dust storm! Nobody can see far, and nobody can walk fast."),
    i!("Área 51", "You did not move here for the neighbors. The neighbors came anyway.", ["dry", "cracked", "asphalt", "concrete"], Hazard::Abduct, "Something in the sky just took one of them."),
];
/// Half-size of the area you can build in.
pub const HX: f32 = 34.0;
pub const HZ: f32 = 21.0;
/// Area covered by the ground.
pub const GX: f32 = 80.0;
pub const GZ0: f32 = -62.0;
pub const GZ1: f32 = 46.0;
pub const TW: usize = 1024;
pub const TH: usize = 692;
const DW: usize = 321;
const DH: usize = 217;
type P2 = (f32, f32);

fn layout(id: usize) -> (Vec<Vec<P2>>, P2, P2, f32) {
    match id {
        0 => (vec![vec![(-80., -16.), (-50., -15.), (-34., -13.), (-22., -13.), (-15., -6.), (-21., 2.), (-22., 10.), (-13., 15.), (-2., 13.), (2., 4.), (0., -7.), (7., -14.), (18., -12.), (21., -3.), (21., 6.)]], (21.5, 9.), (29.5, 5.5), -1.25),
        1 => {
            let tail = [(8., -1.), (17., -6.), (25., -3.), (24., 6.), (15., 10.)];
            let mut a = vec![(-80., 16.), (-50., 13.), (-34., 11.), (-24., 14.), (-16., 8.), (-19., -1.), (-10., -4.), (-3., 4.)];
            let mut b = vec![(-14., -62.), (-13., -40.), (-14., -22.), (-10., -14.), (0., -15.), (6., -9.)];
            a.extend(tail);
            b.extend(tail);
            (vec![a, b], (12., 10.5), (5.5, 15.), 2.2)
        }
        2 => (vec![
            vec![(-80., -10.), (-50., -9.), (-34., -8.), (-25., -4.), (-24., 6.), (-14., 11.), (-7., 4.), (-11., -6.), (-4., -14.), (5., -9.), (4., 1.), (3., 9.)],
            vec![(38., -62.), (36., -40.), (33., -20.), (24., -15.), (16., -9.), (24., 0.), (22., 10.), (13., 11.), (3.8, 11.5)],
        ], (1.5, 13.), (-5., 17.5), 2.6),
        // Switchbacks down the mountain.
        3 => (vec![vec![(-8., -62.), (-11., -40.), (-20., -25.), (-27., -15.), (-12., -14.), (6., -14.5), (22., -14.), (27., -8.), (16., -4.), (-2., -4.5), (-20., -4.), (-27., 2.), (-18., 7.), (-2., 6.), (10., 7.)]], (13.8, 7.8), (24., 11.5), -1.9),
        // Two muddy trails that join at the island.
        4 => {
            let tail = [(4., 11.), (13., 9.), (19., 3.)];
            let mut a = vec![(-80., 6.), (-50., 8.), (-34., 10.), (-25., 7.), (-22., -4.), (-12., -10.), (-3., -4.), (-5., 6.)];
            let mut b = vec![(16., -62.), (17., -40.), (20., -23.), (14., -14.), (4., -14.), (5., -5.), (2., 4.)];
            a.extend(tail);
            b.extend(tail);
            (vec![a, b], (21.5, 0.2), (29.5, -5.), -0.9)
        }
        // Around and around the crater.
        5 => (vec![vec![(80., 10.), (50., 13.), (32., 14.), (12., 17.), (-13., 16.), (-27., 8.), (-27., -7.), (-15., -16.), (3., -16.5), (17., -12.), (21., -1.), (13., 7.), (-1., 9.), (-13., 4.), (-13., -5.), (-3., -8.5)]], (0.6, -8.4), (4., 0.), 3.0),
        // Square temple avenues.
        6 => (vec![vec![(0., -62.), (0., -40.), (0., -26.), (0., -19.), (-3., -16.), (-14., -16.), (-25., -16.), (-28., -13.), (-28., -4.), (-28., 6.), (-25., 9.), (-17., 9.), (-14., 6.), (-14., -2.), (-11., -5.), (-4., -5.), (-1., -2.), (-1., 8.), (2., 14.), (12., 15.), (22., 15.), (26., 11.), (26., 3.)]], (26.2, -0.6), (18.5, -8.), 0.5),
        // Two landings from the sea.
        7 => (vec![
            vec![(-33., 84.), (-31., 50.), (-28., 32.), (-25., 18.), (-27., 6.), (-18., -2.), (-9., 6.), (1., 13.), (7., 5.), (3., -4.), (-5., -10.)],
            vec![(34., 84.), (33., 50.), (31., 32.), (28., 18.), (19., 11.), (18., 0.), (27., -8.), (18., -16.), (6., -16.), (-4., -13.5)],
        ], (-7.8, -12.6), (-18., -14.5), 0.9),
        // Downtown blocks.
        8 => {
            let tail = [(4., -7.), (5., -14.), (8., -16.), (18., -16.), (21., -13.), (21., -4.)];
            let mut a = vec![(-80., -6.), (-50., -6.), (-34., -6.), (-24., -6.), (-20., -3.), (-20., 9.), (-17., 13.), (-6., 13.), (1., 12.), (4., 7.)];
            let mut b = vec![(-9., -62.), (-9., -40.), (-9., -24.), (-9., -10.), (-7., -1.), (0., 2.)];
            a.extend(tail);
            b.extend(tail);
            (vec![a, b], (21.3, -0.8), (28., 6.5), -0.5)
        }
        // Up and down the pit.
        9 => (vec![vec![(80., -13.), (50., -14.), (35., -14.5), (27., -12.), (25., 0.), (23., 12.), (17., 14.), (13., 9.), (12.5, -3.), (9., -14.), (3., -13.), (1.5, 0.), (0., 12.), (-6., 14.5), (-10., 9.), (-11., -3.), (-14., -13.5), (-21., -13.)]], (-24.5, -12.), (-26., -1.), 0.9),
        // A figure of eight between the graves.
        10 => (vec![vec![(-80., -5.), (-50., -6.), (-34., -8.), (-20., -14.), (-7., -11.), (4., -1.), (15., 9.), (25., 6.), (26., -7.), (16., -13.), (6., -3.), (-5., 9.), (-17., 14.), (-25., 7.)]], (-27.2, 4.), (-19., -1.5), 1.9),
        // Three ways across the salt.
        11 => (vec![
            vec![(-80., -12.), (-50., -12.), (-34., -10.), (-22., -13.), (-13., -5.), (-21., 5.), (-13., 13.), (-4., 10.5)],
            vec![(7., -62.), (6., -40.), (3., -24.), (9., -15.), (1., -9.), (-6., -3.), (2., 3.), (0.5, 9.)],
            vec![(80., -4.), (50., -4.), (34., -3.), (25., -11.), (16., -4.), (23., 7.), (15., 15.), (5., 11.5)],
        ], (0.5, 12.8), (-28., 14.), 1.9),
        _ => {
            let tail = [(-14., -10.5), (-20., -13.)];
            let mut a = vec![(80., -10.), (50., -10.), (34., -11.), (22., -15.), (11., -10.), (13., 0.), (24., 5.), (20., 14.), (7., 14.), (1., 5.), (-1., -6.)];
            let mut b = vec![(-80., 15.), (-50., 16.), (-34., 14.), (-20., 16.), (-10., 9.), (-19., 1.)];
            a.extend(tail);
            b.extend(tail);
            (vec![a, b], (-23.4, -14.), (-29., -3.5), 1.6)
        }
    }
}
fn env(id: usize) -> Env {
    let d = Env { sun: v3(-0.55, 0.62, 0.42).norm(), sun_c: [3.1, 2.35, 1.45], sky: [0.34, 0.46, 0.55], gnd: [0.23, 0.19, 0.1], fog: [0.80, 0.62, 0.40, 0.011], water: [0.05, 0.22, 0.2, -9.], night: 0., snow: 0., wet: 0., liquid: 0., exposure: 0.62, weather: Weather::Clear };
    let s = |x: f32, y: f32, z: f32| v3(x, y, z).norm();
    match id {
        0 => Env { water: [0.05, 0.22, 0.2, -0.75], weather: Weather::Leaves, ..d },
        1 => Env { sun: s(0.5, 0.6, 0.5), sun_c: [3.4, 2.5, 1.55], sky: [0.46, 0.44, 0.52], gnd: [0.36, 0.22, 0.13], fog: [0.93, 0.60, 0.42, 0.0095], exposure: 0.42, ..d },
        2 => Env { sun: s(-0.45, 0.62, 0.4), sun_c: [0.62, 0.78, 1.25], sky: [0.17, 0.20, 0.36], gnd: [0.15, 0.10, 0.12], fog: [0.10, 0.075, 0.16, 0.0115], water: [0.015, 0.035, 0.07, -0.7], night: 1., wet: 0.55, exposure: 1.45, ..d },
        3 => Env { sun: s(0.6, 0.5, 0.35), sun_c: [2.7, 2.35, 1.95], sky: [0.42, 0.56, 0.78], gnd: [0.38, 0.42, 0.5], fog: [0.72, 0.80, 0.92, 0.0125], snow: 1., exposure: 0.5, weather: Weather::Snow, ..d },
        4 => Env { sun: s(-0.35, 0.7, 0.5), sun_c: [2.0, 2.1, 1.25], sky: [0.30, 0.42, 0.34], gnd: [0.16, 0.18, 0.09], fog: [0.46, 0.56, 0.40, 0.0175], water: [0.045, 0.075, 0.025, -0.45], liquid: 2., wet: 0.4, exposure: 0.75, weather: Weather::Mist, ..d },
        5 => Env { sun: s(-0.5, 0.55, 0.45), sun_c: [2.5, 1.35, 0.8], sky: [0.34, 0.24, 0.27], gnd: [0.42, 0.14, 0.05], fog: [0.42, 0.18, 0.12, 0.0135], water: [3.4, 0.75, 0.08, -0.95], liquid: 1., exposure: 0.85, weather: Weather::Ash, ..d },
        6 => Env { sun: s(0.45, 0.62, 0.5), sun_c: [3.0, 2.5, 1.5], sky: [0.32, 0.46, 0.42], gnd: [0.18, 0.2, 0.1], fog: [0.62, 0.70, 0.46, 0.013], water: [0.04, 0.16, 0.10, -0.8], exposure: 0.66, weather: Weather::Leaves, ..d },
        7 => Env { sun: s(-0.4, 0.75, 0.35), sun_c: [3.5, 3.0, 2.2], sky: [0.40, 0.60, 0.78], gnd: [0.42, 0.36, 0.25], fog: [0.66, 0.84, 0.94, 0.0085], water: [0.02, 0.34, 0.42, -0.55], liquid: 3., exposure: 0.33, weather: Weather::Sea, ..d },
        8 => Env { sun: s(-0.35, 0.72, 0.45), sun_c: [0.5, 0.62, 1.05], sky: [0.22, 0.16, 0.38], gnd: [0.20, 0.08, 0.18], fog: [0.17, 0.08, 0.24, 0.0125], night: 1., wet: 1., exposure: 1.5, weather: Weather::Rain, ..d },
        9 => Env { sun: s(0.55, 0.6, 0.3), sun_c: [2.9, 2.2, 1.45], sky: [0.38, 0.38, 0.42], gnd: [0.30, 0.22, 0.15], fog: [0.72, 0.56, 0.42, 0.012], exposure: 0.62, weather: Weather::Dust, ..d },
        10 => Env { sun: s(0.4, 0.62, 0.5), sun_c: [0.62, 0.62, 1.05], sky: [0.20, 0.17, 0.36], gnd: [0.30, 0.14, 0.06], fog: [0.16, 0.08, 0.17, 0.0125], night: 1., exposure: 1.4, weather: Weather::Petals, ..d },
        11 => Env { sun: s(-0.6, 0.45, 0.4), sun_c: [3.0, 2.05, 1.4], sky: [0.46, 0.50, 0.70], gnd: [0.46, 0.40, 0.40], fog: [0.95, 0.72, 0.62, 0.0105], water: [0.35, 0.5, 0.6, -9.], exposure: 0.34, weather: Weather::Haze, ..d },
        _ => Env { sun: s(-0.5, 0.6, 0.35), sun_c: [0.55, 0.78, 1.0], sky: [0.14, 0.24, 0.30], gnd: [0.12, 0.13, 0.09], fog: [0.05, 0.12, 0.13, 0.0115], night: 1., exposure: 1.25, weather: Weather::Stars, ..d },
    }
}

impl Map {
    pub fn new(id: usize) -> Map {
        let (ctrl, st, ho, home_yaw) = layout(id);
        let paths: Vec<Path> = ctrl.iter().map(|c| Path::new(c)).collect();
        let mut m = Map { id, paths, stash: v3(st.0, 0., st.1), home: v3(ho.0, 0., ho.1), home_yaw, props: vec![], env: env(id), dist: vec![] };
        m.dist = vec![0.; DW * DH];
        for j in 0..DH {
            for i in 0..DW {
                let q = v3(-GX + i as f32 * 0.5, 0., GZ0 + j as f32 * 0.5);
                let mut d = 1e9f32;
                for p in &m.paths {
                    for a in p.p.iter().step_by(2) {
                        d = d.min((a.x - q.x).powi(2) + (a.z - q.z).powi(2));
                    }
                }
                m.dist[j * DW + i] = d.sqrt();
            }
        }
        m.scatter();
        m
    }
    /// Where units appear: off the edge of the picture.
    pub fn door(&self) -> f32 {
        match self.id { 0 => 34., 7 => 42., 9 | 5 => 34., _ => 30. }
    }
    /// Distance to the nearest road centre line.
    pub fn road(&self, x: f32, z: f32) -> f32 {
        let fx = ((x + GX) * 2.0).clamp(0., DW as f32 - 1.01);
        let fz = ((z - GZ0) * 2.0).clamp(0., DH as f32 - 1.01);
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let d = |i: usize, j: usize| self.dist[j * DW + i];
        lerp(lerp(d(i, j), d(i + 1, j), u), lerp(d(i, j + 1), d(i + 1, j + 1), u), v)
    }
    /// Ponds and lava pools: distance from the middle divided by the radius.
    fn pools(&self, x: f32, z: f32) -> f32 {
        let l: &[(f32, f32, f32)] = match self.id {
            4 => &[(-14., 1., 5.0), (-28., -14., 7.), (12., -4., 5.2), (-6., 17., 5.5), (28., 12., 7.), (-44., -4., 12.), (44., -22., 14.), (-30., 22., 7.), (2., -24., 9.), (44., 14., 12.), (-20., -28., 10.)],
            5 => &[(-20., -1.5, 3.6), (-7., 1.4, 2.6), (27., 7., 4.0), (9., -7., 3.0), (-31., 18., 6.), (31., -14., 6.5), (-42., -4., 9.), (46., 0., 7.), (-6., -26., 8.), (18., -28., 7.)],
            6 => &[(7., 5., 4.6), (-21., -3.5, 3.4)],
            _ => &[],
        };
        let w = (noise(x * 0.35 + 3., z * 0.35) - 0.5) * 0.35;
        l.iter().map(|p| (x - p.0).hypot(z - p.1) / p.2 + w).fold(9., f32::min)
    }
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let out = ((x.abs() - HX - 3.).max(0.).powi(2) + (z.abs() - HZ - 3.).max(0.).powi(2)).sqrt();
        let road = smooth(2.5, 9., self.road(x, z));
        let hills = |amp: f32, f: f32| smooth(0., 26., out) * (amp * 0.15 + fbm(x * f + 9., z * f) * amp) * road;
        let pit = |deep: f32| { let p = self.pools(x, z); -deep * smooth(1.0, 0.55, p) * smooth(1.9, 3.4, self.road(x, z)) };
        match self.id {
            0 => {
                let h = hills(13., 0.05);
                let river = smooth(24., 29., z + (x * 0.09).sin() * 1.5) * 2.6;
                if z > 20. { h * (1. - smooth(20., 26., z)) - river } else { h }
            }
            1 => {
                let n = fbm(x * 0.045 + 3., z * 0.045 + 8.);
                let terr = ((n * 6.0).floor() + smooth(0.6, 1.0, (n * 6.0).fract())) * 1.7;
                smooth(1., 22., out) * terr * road + smooth(0., 10., out) * (fbm(x * 0.2, z * 0.2) - 0.5) * road
            }
            2 => {
                let quay = if z > 23.5 || x > 41. { -3.0 } else { 0.0 };
                quay + if z < -26. { smooth(-26., -50., z) * fbm(x * 0.05, z * 0.05) * 9. * road } else { 0. }
            }
            3 => {
                // Mountain behind, valley in front.
                let up = smooth(-23., -58., z) * (8. + 12. * fbm(x * 0.06, z * 0.06)) + smooth(37., 70., x.abs()) * 9. * fbm(x * 0.05 + 4., z * 0.05 + 1.);
                up * road - smooth(25., 42., z) * 7. * road + (fbm(x * 0.16, z * 0.16) - 0.5) * 0.35 * smooth(2.5, 5., self.road(x, z))
            }
            4 => pit(1.3) + hills(4., 0.06) - smooth(2., 14., out) * 0.7 * smooth(3., 6., self.road(x, z)),
            5 => {
                let cone = smooth(30., 8., (x + 40.).hypot(z + 40.)) * 11.;
                pit(1.7) + hills(11., 0.07) + cone * road
            }
            6 => {
                let n = fbm(x * 0.05 + 2., z * 0.05 + 5.);
                pit(1.5) + smooth(0., 22., out) * ((n * 7.).floor() * 1.3 + smooth(0.55, 1., (n * 7.).fract()) * 1.3) * road
            }
            7 => {
                let sea = smooth(17., 30., z + (x * 0.11).sin() * 1.2) * 3.;
                hills(8., 0.05) * smooth(10., -16., z) - sea
            }
            8 => 0.,
            9 => {
                // An open pit: benches climb away on every side.
                let b = out * 0.42 + (fbm(x * 0.08, z * 0.08) - 0.5) * 2.;
                let t = (b / 2.6).max(0.);
                (t.floor() + smooth(0.55, 0.95, t.fract())) * 2.6 * smooth(2.6, 7., self.road(x, z)) * smooth(0., 2., out)
            }
            10 => hills(6., 0.05),
            11 => smooth(30., 60., out) * fbm(x * 0.05, z * 0.05) * 14. * road,
            _ => { let n = fbm(x * 0.045 + 13., z * 0.045); smooth(4., 26., out) * ((n * 6.).floor() + smooth(0.6, 1., (n * 6.).fract())) * 1.8 * road }
        }
    }
    /// Grid of heights and normals: x y z nx ny nz.
    pub fn terrain(&self) -> Vec<f32> {
        let (nx, nz) = Self::grid();
        let s = 2. * GX / nx as f32;
        let sz = (GZ1 - GZ0) / nz as f32;
        let mut v = Vec::with_capacity((nx + 1) * (nz + 1) * 6);
        for j in 0..=nz {
            for i in 0..=nx {
                let (x, z) = (-GX + i as f32 * s, GZ0 + j as f32 * sz);
                let e = 0.35;
                let n = v3(self.height(x - e, z) - self.height(x + e, z), 2. * e, self.height(x, z - e) - self.height(x, z + e)).norm();
                v.extend_from_slice(&[x, self.height(x, z), z, n.x, n.y, n.z]);
            }
        }
        v
    }
    pub fn grid() -> (usize, usize) { (200, 135) }
    /// Which ground goes where: second ground, road, yard, and shade.
    pub fn paint(&self) -> Vec<u8> {
        let mut px = vec![255u8; TW * TH * 4];
        let city = matches!(self.id, 2 | 8);
        for j in 0..TH {
            for i in 0..TW {
                let x = -GX + (i as f32 + 0.5) / TW as f32 * 2. * GX;
                let z = GZ0 + (j as f32 + 0.5) / TH as f32 * (GZ1 - GZ0);
                let n = fbm(x * 0.13, z * 0.13);
                let f = noise(x * 1.7, z * 1.7);
                let mut b = smooth(0.42, 0.66, n + (f - 0.5) * 0.16);
                let h = self.height(x, z);
                b = match self.id {
                    0 => b.max(smooth(0.4, 3., h)).max(smooth(-0.1, -0.6, h)),
                    2 => smooth(0.62, 0.72, fbm(x * 0.3 + 5., z * 0.3)).max(smooth(-26., -30., z)),
                    3 => b * 0.8 * smooth(6., 1., h.max(0.)),
                    4 => b.max(smooth(-0.05, -0.4, h)).max(smooth(4., 2.2, self.road(x, z))),
                    5 => b.max(smooth(1.7, 1.1, self.pools(x, z))),
                    7 => smooth(9., 2., z + (n - 0.5) * 9.),
                    8 => { let (gx, gz) = ((x / 9.).floor() as i32, (z / 9.).floor() as i32); if (gx * 7 + gz * 13) & 3 == 0 { 1. } else { 0. } }
                    9 => b * smooth(3., 5., self.road(x, z)),
                    10 => smooth(0.4, 0.55, n).max(smooth(6., 14., self.road(x, z)) * 0.7),
                    _ => b,
                };
                let d = self.road(x, z) + (f - 0.5) * if city { 0. } else { 0.5 };
                let r = 1.95;
                let road = 1. - if city { smooth(r, r + 0.1, d) } else { smooth(r - 0.35, r + 0.55, d) };
                let q = v3(x, 0., z);
                let yard = (q.flat(self.stash) - 4.6).min(q.flat(self.home) - 7.0) + (n - 0.5) * 2.;
                let y = if h < -0.2 { 0. } else { 1. - smooth(-0.5, 0.4, yard) };
                // Shade: ruts where the wheels go, a soft edge, large slow stains.
                let rut = (1.0 - ((d - 0.75).abs() / 0.26)).clamp(0., 1.);
                let edge = (1. - ((d - r - 0.15).abs() / 0.5)).clamp(0., 1.);
                let k = 0.84 + 0.26 * fbm(x * 0.09 + 20., z * 0.09) - rut * if city { 0.05 } else { 0.18 } - edge * if city { 0.02 } else { 0.10 } - smooth(0.62, 0.75, fbm(x * 0.4, z * 0.4 + 9.)) * 0.10;
                let o = (j * TW + i) * 4;
                let c = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
                px[o] = c(b);
                px[o + 1] = c(road);
                px[o + 2] = c(y * (1. - road));
                px[o + 3] = c(k * 0.9);
            }
        }
        px
    }
    fn put(&mut self, mesh: Mesh, x: f32, z: f32, yaw: f32, s: f32, tint: [f32; 3], block: f32) {
        let y = self.height(x, z);
        self.props.push(crate::map::Prop { mesh, m: M::at(x, y, z).ry(yaw).s1(s), tint, x, z, block });
    }
    /// Landmarks: placed only where they keep clear of the road, the yard and each other.
    fn mark(&mut self, mesh: Mesh, x: f32, z: f32, yaw: f32, s: f32, tint: [f32; 3], r: f32) -> bool {
        let q = v3(x, 0., z);
        if self.road(x, z) < r + 2.1 || q.flat(self.stash) < r + 3.4 || q.flat(self.home) < r + 5.4 { return false; }
        if self.props.iter().any(|p| p.block > 0. && (p.x - x).hypot(p.z - z) < p.block + r * 0.9) { return false; }
        self.put(mesh, x, z, yaw, s, tint, r.max(0.3));
        true
    }
    fn scatter(&mut self) {
        use Mesh::*;
        let mut r = Rng::new(self.id as u64 + 77);
        let w = [1.; 3];
        let (hx, hz, hy, st) = (self.home.x, self.home.z, self.home_yaw, self.stash);
        self.put(Mansion, hx, hz, hy, 1.0, w, 5.2);
        self.put(Tarp, st.x, st.z, self.paths[0].at(1e6).1, 1.15, col([0xd42a55, 0xd42a55, 0xd42a55, 0x2a6ad4, 0x3a8a5a, 0xd4702a, 0xd4a52a, 0x2ab8c8, 0xc02ad4, 0xd4a52a, 0xe8702a, 0x2a8ad4, 0x3ad48a][self.id]), 2.4);
        for (i, c) in [0xffb52e, 0xd42a55, 0x2f9a7a, 0xffb52e].iter().enumerate() {
            let a = i as f32 * 1.57 + 0.6;
            let (x, z) = (st.x + a.cos() * 3.6, st.z + a.sin() * 3.6);
            if self.road(x, z) > 2.2 { self.put(Flag, x, z, r.r(0., 6.), 1., col(*c), 0.4); }
        }
        for _ in 0..7 {
            let (t, d) = (r.r(0., 6.283), r.r(3., 5.));
            let (x, z) = (st.x + t.cos() * d, st.z + t.sin() * d);
            if self.road(x, z) > 2.6 && v3(x, 0., z).flat(self.home) > 5.2 && d > 2.6 { let a = r.r(0., 6.); self.put(Crate, x, z, a, 1., w, 0.6); }
        }
        let (fx, fz) = (hx + hy.sin() * 6.4, hz + hy.cos() * 6.4);
        if self.road(fx, fz) > 3.2 && v3(fx, 0., fz).flat(st) > 3.5 { self.put(Fountain, fx, fz, 0., 0.9, w, 1.2); }
        for i in 0..12 {
            let a = hy + 3.14159 + (i as f32 - 5.5) * 0.27;
            let (x, z) = (hx + a.sin() * 8.6, hz + a.cos() * 8.6);
            if self.road(x, z) > 3.0 && self.height(x, z) > -0.3 { self.put(if i % 4 == 3 { Pillar } else { Wall }, x, z, a, 0.8, w, 1.2); }
        }
        // ---- landmarks: mesh, x, z, turn, size, space it needs ----
        let cars = [0xb8342e, 0x2c5a8a, 0xd8d4c8, 0x3a3d42, 0xd9a032, 0x3f7a5a];
        let marks: &[(Mesh, f32, f32, f32, f32, f32)] = match self.id {
            0 => &[(StiltHut, -41., 3., 1.2, 0.9, 2.4), (Dock, -6., 26.5, 0., 1., 1.5), (Canoe, -11., 27.5, 1.3, 1., 1.), (Dock, 24., 26.8, 0., 1., 1.5)],
            1 => &[(OldTrain, 30., -17., 1.2, 1., 3.5), (WindPump, -29., -13., 0.4, 1., 1.6), (GuardTower, -5., -20.5, 0., 1., 1.8), (FenceSection, -28., 20.5, 0., 1., 1.4), (FenceSection, -25., 20.5, 0., 1., 1.4), (FenceSection, -22., 20.5, 0., 1., 1.4), (FenceSection, -19., 20.5, 0., 1., 1.4), (GuardTower, -32., 19.5, 0., 1., 1.8)],
            2 => &[(Crane, -28., 21.5, 0., 1., 2.6), (Crane, -16., 21.5, 0., 1., 2.6), (Crane, 16., 21.5, 0., 1., 2.6), (Crane, 30., 21.5, 0., 1., 2.6), (BarrelToxic, 10., -2., 0., 1., 0.4), (BarrelToxic, 10.8, -2.5, 0., 1., 0.4), (Barrel, 10.4, -1.2, 0., 1., 0.4)],
            3 => &[(Cabin, 33.5, -18., -0.8, 1., 2.8), (Cabin, -34.5, 17., 0.7, 1., 2.8), (Cabin, 6., 19.5, 3.3, 0.9, 2.5), (LiftPylon, 14., -9.2, 1.57, 0.8, 0.9), (LiftPylon, -8., -9.4, 1.57, 0.8, 0.9), (LiftPylon, 1., 0.6, 1.57, 0.8, 0.9), (Snowman, 0., 12.5, 0.3, 1., 0.7), (Snowman, 27.5, 3., 2.4, 1.2, 0.8), (IceSpikes, -33., -7., 0.5, 1.5, 1.4), (IceSpikes, 8., 1., 2., 1., 1.)],
            4 => &[(StiltHut, -15., 2., 0.6, 1., 2.4), (StiltHut, 28., 13., -0.7, 1., 2.4), (StiltHut, -29., -14., 0.9, 1.1, 2.6), (Dock, 11., -4., 1.2, 1., 1.6), (Canoe, -11.5, 3.5, 0.8, 1., 0.9), (Canoe, 27., 8.2, 2.1, 1., 0.9), (Croc, -5., 18., 0.7, 1., 1.0), (Croc, -31., 21., 2.6, 1.2, 1.2), (Croc, 14., -1.5, -1.0, 0.9, 1.0)],
            5 => &[(Volcano, -42., -42., 0., 1.3, 6.), (Volcano, 40., -47., 2., 1., 6.), (SeismoHut, 29., -5., -1.2, 1., 1.6), (Geyser, -20., 9.5, 0., 1., 1.3), (Geyser, 4.5, -11.6, 0., 0.8, 1.0), (Geyser, -33., -13., 1., 1.2, 1.5), (BurntTree, -20.5, -9., 1., 1., 0.8), (Basalt, 28., 14., 0., 1.2, 1.4)],
            6 => &[(Pyramid, -20.5, -3.4, 0., 0.55, 3.4), (Pyramid, 13., -32., 0.2, 1.3, 7.), (StoneHead, 6., -15., 0.6, 1.1, 1.3), (StoneHead, -7., 2., -0.6, 1., 1.1), (Stela, 3.8, -8., 0.3, 1., 0.7), (Stela, -8., 13., 2.8, 1., 0.7), (Arch, 0., -25., 0., 1.35, -2.), (Column, 9., 10., 0., 1.1, 0.8), (Column, 14., 4., 1., 1., 0.8), (Column, -20., 15., 2., 1.1, 0.9), (Column, 32., 12., 2., 1.1, 0.9)],
            7 => &[(Lighthouse, 34.5, -19.5, 0., 1.1, 2.6), (SurfShack, 10., 17.8, 3.3, 0.9, 2.5), (SurfShack, -33., -4., 1.4, 0.9, 2.5), (Sandcastle, 16., 16.6, 0., 1.2, 0.7), (Sandcastle, -13., 16.2, 1., 1., 0.6), (Canoe, -5., 19., 0.8, 1.2, 0.9)],
            8 => &[(TowerA, -28.5, -16., 0., 1., 4.), (TowerB, 11., -26., 0., 1.05, 4.), (TowerB, 34., -16., 0., 0.95, 4.), (NeonSign, -14.5, 3., 0.4, 1.1, 0.6), (NeonSign, 9., 1.5, -0.4, 1.1, 0.6), (NeonSign, 14., 12., 0., 1.2, 0.6), (Stall, -14., 8., 1.57, 1., 1.2), (Stall, 10., -10.5, 0., 1., 1.2), (Stall, 8., 16., 3.1, 1., 1.2), (Dumpster, -25., 1.5, 1.57, 1., 1.), (Dumpster, 14., -11.5, 0., 1., 1.)],
            9 => &[(Headframe, -30., -21., 0.6, 1., 3.4), (Conveyor, 7., 1., 0.1, 0.9, 1.6), (Conveyor, 31., 6., 0.2, 1., 1.8), (OrePile, 7., 7., 0., 0.9, 1.3), (OrePile, 30., 12., 1., 1.2, 1.6), (OrePile, 19., 2., 0., 1., 1.3), (MineCart, -4.5, -2., 0.1, 1., 0.9), (MineCart, 18., -8., 0.1, 1., 0.9), (OrePile, -17., 13., 0., 1.4, 2.), (MineCart, -16.5, 6., 0.7, 1., 1.0)],
            10 => &[(Church, 9., -25., 0., 1.1, 4.5), (Church, -34., -21., 0.7, 0.8, 3.6), (Crypt, -12., 1.5, 0.4, 1., 1.7), (Crypt, 19., 1., -1.6, 1., 1.7), (Crypt, 5., 15.5, 3.1, 1., 1.7), (Crypt, -29., -17., 1., 1., 1.7), (DeadTree, -4., -4.6, 0., 1.1, 0.7), (DeadTree, 33., 14., 2., 1.2, 0.7), (FlowerArch, -35.5, -7.8, 1.5, 1.35, -2.), (DeadTree, 10., -7.5, 1., 1., 0.7)],
            11 => &[(OldTrain, 31., 15., 0.9, 1., 3.4), (OldTrain, -31., -4., 2.4, 1., 3.4), (WindPump, 32., -17., 0., 1., 1.6), (WindPump, -8., -17., 1., 1., 1.6), (Skull, -28., 6., 1., 1.6, 0.8), (Flamingo, 12., 3., 0., 1., 0.4), (Flamingo, 13., 4.2, 1., 1., 0.4), (Flamingo, 11.4, 4.6, 2., 0.9, 0.4), (Flamingo, -27., -18., 2., 1., 0.4)],
            _ => &[(CrashedSaucer, 6., 5.5, 0.6, 1.15, 2.9), (Hangar, -4., -26., 0., 1.15, 5.), (Hangar, 22., -27., 0., 1.1, 5.), (RadarDish, 31., 3., -0.8, 1.1, 1.8), (RadarDish, -8., 19., 2.8, 1., 1.8), (GuardTower, 32., 19., 0., 1., 1.8), (GuardTower, -31., 19.8, 0., 1., 1.8), (GuardTower, -5., -18., 0., 1., 1.8), (BarrelToxic, 12.5, 8., 0., 1., 0.4), (BarrelToxic, 13.2, 7.4, 0., 1., 0.4), (OldTrain, 40., 12., 0.4, 1., 3.4)],
        };
        for &(m, x, z, a, s, rr) in marks {
            // A negative size stands over the road on purpose.
            if rr < 0. { self.put(m, x, z, a, s, w, 0.); self.props.last_mut().unwrap().block = 0.01; continue; }
            self.mark(m, x, z, a, s, w, rr);
        }
        if self.id == 2 { for (x, z, a) in [(-22., 30., 1.5708), (22., 31., 1.5708)] { self.props.push(crate::map::Prop { mesh: Ship, m: M::at(x, -0.7, z).ry(a), tint: w, x, z, block: 0. }); } }
        if self.id == 12 {
            for i in 0..22 { let x = -33. + i as f32 * 3.05; if self.road(x, -20.6) > 2.6 { self.put(FenceSection, x, -20.6, 0., 1., w, 1.2); } if self.road(x, 21.4) > 2.6 { self.put(FenceSection, x, 21.4, 3.14, 1., w, 1.2); } }
        }
        if self.id == 10 {
            // Rows of graves with room to build between them.
            for (i, j) in (0..16).flat_map(|i| (0..9).map(move |j| (i, j))) {
                let (x, z) = (-31. + i as f32 * 4.1 + r.r(-0.3, 0.3), -19. + j as f32 * 4.7 + r.r(-0.3, 0.3));
                if r.f() < 0.42 { let (m, a, s) = (if r.f() < 0.5 { GraveA } else { GraveB }, r.r(-0.1, 0.1), r.r(0.85, 1.05)); if self.road(x, z) > 2.9 && x.hypot(z) > 0. { self.mark(m, x, z, a, s, w, 0.35); } }
            }
            for i in 0..23 { let x = -34. + i as f32 * 3.05; if self.road(x, 22.4) > 3. { self.put(IronFence, x, 22.4, 0., 1., w, 0.); } if self.road(x, -21.8) > 3. { self.put(IronFence, x, -21.8, 0., 1., w, 0.); } }
        }
        if self.id == 7 {
            for i in 0..18 { let (x, z) = (r.r(-32., 32.), r.r(11., 17.)); let c = col([0xe8484e, 0x2aa8c8, 0xf2c23a, 0xf6f0e4, 0x8a4ad0][i % 5]); let (a, s) = (r.r(0., 6.), r.r(0.95, 1.1)); if self.road(x, z) > 2.8 && v3(x, 0., z).flat(st) > 4. { self.put(Umbrella, x, z, a, s, c, 0.); } }
        }
        if self.id == 8 {
            // City blocks all round, and parked cars.
            for (i, j) in (0..13).flat_map(|i| (0..9).map(move |j| (i, j))) {
                let (x, z) = (-66. + i as f32 * 11., -52. + j as f32 * 11.);
                // None in front, where they would hide the road.
                if x.abs() < 37. && z.abs() < 25. || z > 12. && x.abs() < 60. { continue; }
                let (m, a, s) = ([TowerA, TowerB, TowerC][r.i(3)], r.i(4) as f32 * 1.5708, r.r(0.9, 1.3));
                if self.road(x, z) > 6. { self.put(m, x, z, a, s, w, 0.); }
            }
            for i in 0..26 { let p = i % 2; let s = r.r(34., self.paths[p].len - 8.); let (q, yaw) = self.paths[p].at(s); let k = if r.f() < 0.5 { 3.0 } else { -3.0 }; let (x, z) = (q.x + yaw.cos() * k, q.z - yaw.sin() * k); if self.road(x, z) > 2.8 { let c = col(cars[r.i(6)]); self.mark(CivCar, x, z, yaw, 0.95, c, 0.6); } }
        }
        // ---- crops by the hacienda ----
        if let Some((cx, cz)) = [Some((8., 19.)), Some((30., 15.5)), None, None, None, None, Some((8., -11.)), None, None, None, None, None, None][self.id] {
            for (i, j) in (0..13).flat_map(|i| (0..5).map(move |j| (i, j))) {
                let (x, z) = (cx + (i as f32 - 6.) * 0.62, cz + (j as f32 - 2.) * 0.8);
                if self.road(x, z) > 2.6 && v3(x, 0., z).flat(self.home) > 5.5 { let (a, s) = (r.r(0., 6.), r.r(0.85, 1.15)); self.put(Crop, x, z, a, s, w, 0.); }
            }
        }
        // ---- everything that grows or lies around: mesh, share inside, share outside, size ----
        let sand = [1., 0.62, 0.42];
        let (n, table): (usize, &[(Mesh, f32, f32, f32)]) = match self.id {
            0 => (2500, &[(Grass, 0.60, 0.10, 1.25), (Fern, 0.05, 0.08, 1.0), (Bush, 0.05, 0.16, 1.0), (Flower, 0.09, 0.02, 1.0), (Rock, 0.02, 0.02, 0.8), (Palm, 0.008, 0.09, 1.15), (PalmB, 0.006, 0.07, 1.15), (Tree, 0., 0.16, 1.0), (Kapok, 0., 0.05, 1.0), (Jacaranda, 0.002, 0.03, 0.9), (Agave, 0.02, 0.01, 1.)]),
            1 => (1500, &[(GrassDry, 0.20, 0.10, 1.1), (Rock, 0.07, 0.06, 0.9), (Boulder, 0.004, 0.06, 1.0), (Cactus, 0.014, 0.07, 1.1), (CactusPear, 0.02, 0.05, 1.0), (CactusBarrel, 0.03, 0.03, 1.0), (Agave, 0.04, 0.05, 1.1), (Mesquite, 0.004, 0.04, 0.9), (Skull, 0.004, 0.008, 1.0), (Mesa, 0., 0.02, 1.7), (Butte, 0., 0.016, 1.5), (Twigs, 0.05, 0.04, 1.0)]),
            2 => (460, &[(Crate, 0.06, 0.05, 1.0), (Barrel, 0.05, 0.03, 1.0), (Pallet, 0.05, 0.03, 1.0)]),
            3 => (1900, &[(PineSmall, 0.02, 0.10, 1.0), (PineSnow, 0.014, 0.30, 1.25), (RockSnow, 0.018, 0.06, 0.9), (BushSnow, 0.05, 0.06, 0.9), (Twigs, 0.12, 0.05, 1.0), (GrassDry, 0.10, 0.03, 0.9), (IceSpikes, 0.004, 0.012, 1.0), (Log, 0.006, 0.01, 1.0), (Peak, 0., 0.020, 1.5)]),
            4 => (2300, &[(Reeds, 0.12, 0.14, 1.2), (Grass, 0.26, 0.10, 1.2), (Fern, 0.12, 0.10, 1.0), (Bush, 0.04, 0.10, 1.0), (Cypress, 0.010, 0.17, 1.1), (DeadTree, 0.005, 0.03, 1.1), (Log, 0.010, 0.02, 1.0), (Kapok, 0., 0.03, 0.9)]),
            5 => (1300, &[(LavaRock, 0.10, 0.14, 1.0), (Rock, 0.05, 0.04, 0.9), (Basalt, 0.006, 0.05, 1.1), (BurntTree, 0.012, 0.08, 1.1), (Twigs, 0.08, 0.05, 1.0), (GrassDry, 0.05, 0.02, 0.8), (Boulder, 0.004, 0.05, 1.1)]),
            6 => (2300, &[(Grass, 0.36, 0.08, 1.2), (Fern, 0.18, 0.12, 1.1), (Bush, 0.04, 0.12, 1.0), (Flower, 0.05, 0.02, 1.0), (Kapok, 0.001, 0.11, 1.0), (Tree, 0., 0.14, 1.0), (Palm, 0.006, 0.06, 1.1), (Rock, 0.03, 0.02, 0.9), (Column, 0.003, 0.012, 1.0), (Stela, 0.0015, 0.008, 0.9), (Jacaranda, 0., 0.02, 1.0)]),
            7 => (1300, &[(Palm, 0.018, 0.12, 1.15), (PalmB, 0.016, 0.12, 1.15), (GrassDry, 0.09, 0.08, 1.0), (Shells, 0.07, 0.03, 1.0), (Rock, 0.02, 0.05, 0.9), (Bush, 0.03, 0.14, 0.9), (Agave, 0.03, 0.05, 1.0), (Flower, 0.03, 0.03, 1.0)]),
            8 => (240, &[(Barrel, 0.06, 0., 1.0), (Crate, 0.06, 0., 1.0), (Pallet, 0.05, 0., 1.0), (Dumpster, 0.03, 0., 1.0), (Bush, 0.08, 0., 0.7)]),
            9 => (1000, &[(Rock, 0.12, 0.12, 0.9), (Boulder, 0.006, 0.10, 1.0), (Crystals, 0.014, 0.03, 0.8), (OrePile, 0.003, 0.03, 1.0), (GrassDry, 0.05, 0.03, 0.9), (Barrel, 0.02, 0.01, 1.0), (Twigs, 0.04, 0.03, 1.0)]),
            10 => (1700, &[(Marigold, 0.26, 0.16, 1.15), (GrassDry, 0.12, 0.10, 1.0), (Flower, 0.06, 0.04, 1.0), (GraveA, 0., 0.05, 1.0), (GraveB, 0., 0.05, 1.0), (DeadTree, 0.003, 0.05, 1.2), (Twigs, 0.03, 0.03, 1.0), (Cypress, 0., 0.05, 0.8)]),
            11 => (750, &[(SaltRock, 0.07, 0.08, 0.9), (SaltPile, 0.010, 0.04, 1.0), (CactusBarrel, 0.012, 0.01, 1.0), (Cactus, 0.003, 0.02, 1.1), (Boulder, 0., 0.02, 0.9), (Butte, 0., 0.03, 1.5), (Twigs, 0.03, 0.02, 1.0)]),
            _ => (1500, &[(GrassDry, 0.18, 0.12, 1.0), (Twigs, 0.06, 0.05, 1.0), (Agave, 0.04, 0.05, 1.0), (Rock, 0.05, 0.05, 0.9), (CactusPear, 0.02, 0.05, 1.0), (Cactus, 0.008, 0.05, 1.1), (Boulder, 0.002, 0.05, 1.0), (Mesa, 0., 0.02, 1.7), (Butte, 0., 0.016, 1.5), (Skull, 0.003, 0.005, 1.0)]),
        };
        for _ in 0..n {
            let (x, z) = (r.r(-72., 72.), r.r(-56., 42.));
            let inside = x.abs() < HX + 1. && z.abs() < HZ + 1.;
            let (mut q, a, s, d2) = (r.f(), r.r(0., 6.283), r.r(0.8, 1.25), r.f());
            let h = self.height(x, z);
            for &(m, i, o, sz) in table {
                let p = if inside { i } else { o };
                if q >= p { q -= p; continue; }
                let big = matches!(m, Mesa | Butte | Peak | Kapok);
                let size = s * sz;
                let rad = crate::mesh::RAD[m as usize] * size;
                let land = if matches!(m, Reeds) { h > -0.9 && h < 0.4 } else if matches!(m, Cypress) { h > -1.6 } else { h > -0.3 };
                if !land || self.road(x, z) < 2.35 + (rad * 0.55).min(7.) || v3(x, 0., z).flat(st) < 2.8 + rad * 0.5 || v3(x, 0., z).flat(self.home) < 5.2 + rad * 0.6 { break; }
                if self.props.iter().any(|p| p.block > 0. && (p.x - x).hypot(p.z - z) < p.block + rad * 0.45) { break; }
                if big && (h < 0.4 && m != Kapok || self.road(x, z) < 11.) { break; }
                // Thin the forest a little so there are clearings.
                if !inside && rad > 2.5 && noise(x * 0.12 + 40., z * 0.12) < 0.22 { break; }
                let tint = match m {
                    Rock | Boulder => match self.id { 1 | 12 => sand, 9 => [0.85, 0.7, 0.58], 5 => [0.35, 0.33, 0.36], 11 => [0.95, 0.85, 0.8], 6 | 4 => [0.62, 0.66, 0.52], _ => [0.8, 0.78, 0.74] },
                    Crystals => [[0.5, 0.25, 1.], [0.2, 0.8, 1.], [1., 0.75, 0.2]][(d2 * 3.) as usize % 3],
                    _ => w,
                };
                self.put(m, x, z, a, size, tint, 0.);
                break;
            }
        }
        if self.id == 4 {
            for _ in 0..150 { let (x, z) = (r.r(-60., 60.), r.r(-40., 30.)); let (h, a, s) = (self.height(x, z), r.r(0., 6.), r.r(0.8, 1.3)); if h < -0.6 { self.props.push(crate::map::Prop { mesh: LilyPads, m: M::at(x, self.env.water[3] + 0.02, z).ry(a).s1(s), tint: w, x, z, block: 0. }); } }
        }
        if self.id == 2 {
            let cs = [0xb8442e, 0x2c7a74, 0xd9a032, 0x5f6b72, 0x99375c, 0x3a5a9a];
            for _ in 0..420 {
                let (x, z, q, turned) = (r.r(-72., 72.), r.r(-54., 38.), r.f(), r.f() < 0.2);
                let (inside, d, h) = (x.abs() < HX && z.abs() < HZ, self.road(x, z), self.height(x, z));
                if h < -0.3 || inside || v3(x, 0., z).flat(self.home) < 8. { continue; }
                if z < -24. && d > 6. {
                    if q < 0.2 && !self.props.iter().any(|p| p.mesh == Warehouse && (p.x - x).hypot(p.z - z) < 9.) { let c = col([0x7c5a4a, 0x5a6470, 0x8a7a5a][r.i(3)]); let a = r.i(4) as f32 * 1.5708; self.put(Warehouse, x, z, a, 1., c, 0.); }
                } else if d > 4.2 && q < 0.5 && x < 38. && !self.props.iter().any(|p| p.block > 0. && (p.x - x).hypot(p.z - z) < p.block + 1.5) {
                    // Containers stand on a grid, so they never cut into each other.
                    let (gx, gz) = ((x / 2.2).round() * 2.2, (z / 4.7).round() * 4.7);
                    if turned || self.road(gx, gz) < 4. || gz > 21. || self.props.iter().any(|p| p.mesh == Container && (p.x - gx).abs() < 0.5 && (p.z - gz).abs() < 0.5) { continue; }
                    let c = col(cs[r.i(6)]);
                    self.put(Container, gx, gz, 0., 1., c, 0.);
                    if r.f() < 0.5 { let c2 = col(cs[r.i(6)]); let y = self.height(gx, gz) + 1.78; self.props.push(crate::map::Prop { mesh: Container, m: M::at(gx, y, gz), tint: c2, x: gx, z: gz, block: 0. }); }
                }
            }
        }
        if self.env.night > 0. {
            for p in 0..self.paths.len() {
                let mut s = 40.0;
                while s < self.paths[p].len - 3. {
                    let (q, yaw) = self.paths[p].at(s);
                    let side = if ((s / 9.) as i32) % 2 == 0 { 1.0 } else { -1.0 };
                    let (x, z) = (q.x + yaw.cos() * 2.6 * side, q.z - yaw.sin() * 2.6 * side);
                    if self.road(x, z) > 2.3 && !self.props.iter().any(|p| p.block > 0. && (p.x - x).hypot(p.z - z) < p.block + 0.5) { self.put(Lamp, x, z, yaw - 1.5708 * side, 1., w, 0.3); }
                    s += 9.;
                }
            }
        }
    }
}
