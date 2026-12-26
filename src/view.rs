//! Turns the game state into instance lists, particles and camera uniforms for the page to draw.
use crate::data::*;
use crate::map::*;
use crate::math::*;
use crate::mesh::*;
use crate::sim::*;
use std::f32::consts::{PI, TAU};

pub(crate) const NO: Option<Mesh> = None;
/// Body, hat and weapon of every unit. Vehicles have only a body.
pub fn looks(kind: usize) -> (Mesh, Option<Mesh>, Option<Mesh>) {
    use Mesh::*;
    match kind {
        COP => (Cop, Some(HatCop), Some(GunShotgun)), SWAT => (Swat, Some(HatSwat), Some(GunM4)), AGENT => (Agent, Some(HatStraw), NO), MEDIC => (Mesh::Medic, Some(HatMedic), NO),
        RIVAL => (Rival, Some(HatBand), Some(GunAK)), ALPINE => (Alpine, NO, Some(GunM4)), RANGER => (Ranger, Some(HatBoonie), Some(GunShotgun)), HAZMAT => (Hazmat, NO, Some(GunSpray)),
        RAIDER => (Raider, Some(HatFedora), Some(GunMachete)), COAST => (Coast, Some(HatNavy), Some(GunM4)), RIOT => (Riot, Some(HatRiot), NO), MINER => (Miner, Some(HatHard), Some(GunCutter)),
        CALAVERA => (Calavera, Some(HatBlack), Some(GunAK)), DESERT => (Desert, Some(HatDesert), Some(GunM4)), SUIT => (Suit, Some(HatShades), NO), ALIEN => (Alien, NO, Some(GunRay)),
        K9 => (Dog, NO, NO), WOLF => (Wolf, NO, NO), BONES => (Bones, NO, NO), BURRO => (Burro, NO, NO), CROC => (Croc, NO, NO),
        CRUISER => (Cruiser, NO, NO), BEARCAT => (Bearcat, NO, NO), DRONE => (Drone, NO, NO), HAWK | GUNSHIP => (HeliBody, NO, NO), TANK => (TankHull, NO, NO), TECHNICAL => (Technical, NO, NO),
        WAGON => (WarWagon, NO, NO), EYE => (EyeShip, NO, NO), CLOWN => (Monster, NO, NO), GENERAL => (General, NO, NO),
        SNOWMOBILE => (Snowmobile, NO, NO), SNOWCAT => (Snowcat, NO, NO), AIRBOAT => (Airboat, NO, NO), IRONCLAD => (Ironclad, NO, NO), ROVER => (Rover, NO, NO), DRILLRIG => (DrillRig, NO, NO),
        JEEP => (Jeep, NO, NO), STONEJAG => (StoneJaguar, NO, NO), BUGGY => (Buggy, NO, NO), LANDER => (Lander, NO, NO), HOVERCRAFT => (Hovercraft, NO, NO), MOTO => (Motorcycle, NO, NO),
        RIOTBUS => (RiotBus, NO, NO), LOADER => (Loader, NO, NO), HAULTRUCK => (HaulTruck, NO, NO), LOWRIDER => (Lowrider, NO, NO), HEARSE => (Hearse, NO, NO), CATRINA => (CatrinaFloat, NO, NO),
        LANDTRAIN => (LandTrain, NO, NO), SUV => (BlackSuv, NO, NO), SAUCER => (Saucer, NO, NO), _ => (Mothership, NO, NO),
    }
}
/// Every model a unit can put on screen, for splitting the packs.
pub fn meshes_of(kind: usize) -> Vec<Mesh> {
    use Mesh::*;
    let l = looks(kind);
    let mut v = vec![l.0];
    v.extend(l.1);
    v.extend(l.2);
    match kind {
        K9 => v.push(DogLeg), WOLF => v.push(WolfLeg), BONES => v.push(BonesLeg), BURRO => v.push(BurroLeg), TANK => v.push(TankTurret), TECHNICAL => v.extend([TruckGun, Rival, HatBand]), CLOWN => v.push(BigWheel),
        GENERAL => v.push(GeneralTurret), DRONE => v.push(DroneRotor), HAWK | GUNSHIP => v.extend([HeliArms, Rotor, TailRotor]), EYE => v.push(Rotor), SWAT | RIOT => v.push(PropShield), _ => {}
    }
    v
}
pub fn uniform(kind: usize) -> [f32; 3] {
    match kind { TECHNICAL => col(0xa03a86), TANK => col(0x6d6a45), HAWK => col(0x2d3b33), GUNSHIP => col(0x3a3f47), _ => [1.; 3] }
}
pub const US: usize = 360;
pub struct Cam {
    pub x: f32,
    pub z: f32,
    pub d: f32,
    pub td: f32,
    pub yaw: f32,
    pub tyaw: f32,
    pub pitch: f32,
    pub w: f32,
    pub h: f32,
    pub eye: V3,
    pub vp: M4,
    pub right: V3,
    pub up: V3,
    pub fwd: V3,
    pub shift: f32,
}
const FOV: f32 = 0.62;
impl Cam {
    pub fn new() -> Cam {
        Cam { x: 0., z: 2., d: 60., td: 46., yaw: 0., tyaw: 0., pitch: 0.95, w: 1600., h: 900., eye: v3(0., 0., 0.), vp: [0.; 16], right: v3(1., 0., 0.), up: v3(0., 1., 0.), fwd: v3(0., 0., -1.), shift: 0. }
    }
    pub fn update(&mut self, dt: f32, shake: V3) {
        let k = 1. - (-dt * 9.).exp();
        self.d += (self.td - self.d) * k;
        self.yaw += (self.tyaw - self.yaw) * k;
        self.x = self.x.clamp(-HX, HX);
        self.z = self.z.clamp(-HZ, HZ);
        // Lower angle when close, more overhead when far out.
        self.pitch = lerp(0.62, 1.0, smooth(12., 52., self.d));
        let asp = self.w / self.h;
        let fov = if asp < 1. { FOV * 1.35 } else { FOV };
        let t = v3(self.x, 0.6, self.z) + shake;
        self.eye = t + v3(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos()) * self.d;
        let (v, r, u) = look(self.eye, t);
        self.right = r;
        self.up = u;
        self.fwd = (t - self.eye).norm();
        let mut p = persp(fov, asp, 1., 260.);
        p[9] += self.shift;
        self.vp = m4mul(&p, &v);
    }
    /// Screen pixel to the ground plane.
    pub fn ground(&self, sx: f32, sy: f32) -> V3 {
        let asp = self.w / self.h;
        let fov = if asp < 1. { FOV * 1.35 } else { FOV };
        let t = (fov / 2.).tan();
        let nx = (sx / self.w * 2. - 1.) * t * asp;
        let ny = (1. - sy / self.h * 2. + self.shift) * t;
        let d = self.fwd + self.right * nx + self.up * ny;
        let k = if d.y < -0.02 { -self.eye.y / d.y } else { 200. };
        self.eye + d * k
    }
    pub fn screen(&self, p: V3) -> (f32, f32) {
        let m = &self.vp;
        let x = m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12];
        let y = m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13];
        let w = (m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15]).max(0.01);
        ((x / w * 0.5 + 0.5) * self.w, (0.5 - y / w * 0.5) * self.h)
    }
}
/// How high above a build its bar floats.
fn tall(k: usize) -> f32 {
    match k { SNIPER | DIRIGIBLE => 5.8, PARCA | PUERTA | TITAN => 5.2, CERBERO | SOLNEGRO | CASTILLO => 4., CAMPANA | TIEMPO | AGUILAS | TREN => 3.6, RESORTERA | CUERNO | TORNADO | SOLAR | PULPO | PISTOLERO | AZUCAR | LUCHADOR | BOLA => 2.9, QUETZAL | TREBUCHET | TESLA | GOLDDRAGON | ICECREAM => 3.4, TACO | BOOMBOX | SILO | DISCO | PINATA | MAGNET | CACTUS | MARIACHI => 2.9, _ => 2.3 }
}
pub struct Ghost {
    pub kind: usize,
    pub p: V3,
    pub ok: bool,
}
/// Floats in one instance: matrix 12, tint 3, flash code, frame, next frame, blend, seed.
pub const IN: usize = 20;
pub struct View {
    by: Vec<Vec<f32>>,
    pub inst: Vec<f32>,
    pub batches: Vec<u32>,
    pub parts: Vec<f32>,
    pub uni: [f32; US],
    eye: V3,
    vp: M4,
    /// 0 draws everything in full detail (portraits and icons).
    lod: f32,
    /// Swells or shrinks what is drawn next, about a point on the ground.
    swell: (V3, f32),
    /// Which models have been drawn, for the pack test.
    pub seen: Vec<bool>,
}
type T = [f32; 3];
pub(crate) const W: T = [1., 1., 1.];
const DOGLEGS: [(f32, f32); 4] = [(-0.09, 0.25), (0.09, 0.25), (-0.09, -0.27), (0.09, -0.27)];
/// A pose: frame, next frame, blend.
type Pose = [f32; 3];
const STILL: Pose = [0.; 3];
/// Frame of an animation at a point in its cycle (0..1 and beyond).
pub fn pose(a: Anim, t: f32) -> Pose {
    let n = a.1;
    if a.2 {
        let f = t.rem_euclid(1.) * n;
        let i = f.floor().min(n - 1.);
        [a.0 + i, a.0 + (i + 1.) % n, f - i]
    } else {
        let f = t.clamp(0., 1.) * (n - 1.);
        let i = f.floor().min(n - 2.);
        [a.0 + i, a.0 + i + 1., f - i]
    }
}
/// A unit, drawn a little lower or higher than the rules have it.
struct Seen<'a> {
    p: V3,
    e: &'a Enemy,
}
impl std::ops::Deref for Seen<'_> {
    type Target = Enemy;
    fn deref(&self) -> &Enemy { self.e }
}
impl View {
    pub fn new() -> View {
        View { by: vec![vec![]; COUNT * 2], inst: vec![], batches: vec![], parts: vec![], uni: [0.; US], eye: v3(0., 0., 0.), vp: [0.; 16], lod: 0., swell: (V3 { x: 0., y: 0., z: 0. }, 1.), seen: vec![false; COUNT] }
    }
    pub(crate) fn put(&mut self, k: Mesh, m: &M, c: T, a: f32) { self.putp(k, m, c, a, STILL); }
    fn putp(&mut self, k: Mesh, m: &M, c: T, a: f32, p: Pose) {
        let i = k as usize;
        self.seen[i] = true;
        let grown;
        let m = if self.swell.1 == 1. { m } else {
            let (c, s) = self.swell;
            let mut q = m.0;
            for x in &mut q { *x *= s; }
            q[3] += c.x * (1. - s); q[7] += c.y * (1. - s); q[11] += c.z * (1. - s);
            grown = M(q);
            &grown
        };
        let mut far = 0;
        if self.lod > 0. {
            let q = v3(m.0[3], m.0[7], m.0[11]);
            let r = RAD[i] * v3(m.0[0], m.0[4], m.0[8]).len();
            let d = (q - self.eye).len();
            // Off the picture, with room left for shadows that reach into it.
            let v = &self.vp;
            let (x, y, w) = (v[0] * q.x + v[4] * q.y + v[8] * q.z + v[12], v[1] * q.x + v[5] * q.y + v[9] * q.z + v[13], v[3] * q.x + v[7] * q.y + v[11] * q.z + v[15]);
            let s = (r * 1.5 + 4.) * 3.;
            if w < -r || x.abs() > w + s || y.abs() > w + s * 1.6 { return; }
            if d > (15. + 13. * r) * self.lod { far = 1; }
        }
        let v = &mut self.by[i * 2 + far];
        v.extend_from_slice(&m.0);
        v.extend_from_slice(&[c[0], c[1], c[2], a, p[0], p[1], p[2], 0.]);
    }
    fn flush(&mut self) {
        self.inst.clear();
        self.batches.clear();
        for (i, v) in self.by.iter_mut().enumerate() {
            if !v.is_empty() {
                self.batches.extend_from_slice(&[i as u32, (self.inst.len() / IN) as u32, (v.len() / IN) as u32]);
                self.inst.append(v);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn part(&mut self, p: V3, size: f32, c: [f32; 4], e: V3, kind: f32) {
        self.parts.extend_from_slice(&[p.x, p.y, p.z, size, c[0], c[1], c[2], c[3], e.x, e.y, e.z, kind]);
    }
    /// A person with everything he wears and holds, all moved by the same bones.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn person(&mut self, m: &M, body: Mesh, hat: Option<Mesh>, gun: Option<Mesh>, shirt: T, hatc: T, a: f32, p: Pose) {
        self.putp(body, m, shirt, a, p);
        if let Some(h) = hat { self.putp(h, m, hatc, a, p); }
        if let Some(g) = gun { self.putp(g, m, W, a, p); }
    }
    pub fn statics(&mut self, map: &Map) {
        let e = self.eye;
        for p in &map.props {
            let small = matches!(p.mesh, Mesh::Grass | Mesh::GrassDry | Mesh::Twigs | Mesh::Flower | Mesh::Shells | Mesh::Fern);
            if small && (p.x - e.x).hypot(p.z - e.z) > 74. { continue; }
            self.put(p.mesh, &p.m, p.tint, 0.);
        }
    }
    /// Draws one tower at its place. `a` is the instance flash / ghost code.
    fn tower(&mut self, t: &Tower, time: f32, a: f32, wave: bool) {
        use Mesh::*;
        let pop = 1. + 0.35 * (1. - ((time - t.born) * 5.).clamp(0., 1.)).powi(2) * ((time - t.born) * 24.).cos();
        let base = M::at(t.p.x, t.p.y, t.p.z).s1(pop.clamp(0.6, 1.4));
        let turned = base.ry(t.yaw);
        let kick = t.recoil.powi(2);
        // Level shows as gold: the crew's clothes, then stars.
        let shirt = [col(0x6f8a5a), col(0x3f86a8), col(0xc23a55), col(0xf0b030)][t.lvl];
        let straw = col(0xe8d6a8);
        let id = t.id as f32 * 0.37;
        let every = (TOWERS[t.kind].every * if t.branch > 0 && TOWERS[t.kind].tier > 0 { TOWERS[t.kind].mul[t.branch - 1][2] } else { 1. }).max(0.01);
        // 0 right after a shot, 1 when ready again.
        let ready = (1. - t.cd / every).clamp(0., 1.);
        let busy = t.target != 0;
        let aim = |man: usize| if busy && t.man == man && t.recoil > 0. { pose(A_FIRE, 1. - t.recoil) } else { pose(A_AIM, time * 0.35 + id + man as f32 * 0.3) };
        let idle = |k: f32| pose(A_IDLE, time * 0.22 + id + k * 0.31);
        match t.kind {
            SICARIO => {
                self.put(Sandbags, &turned, W, a);
                for (i, o) in [(-0.55, 0.25), (0.55, 0.25), (0., -0.45)].iter().enumerate() {
                    let (b, h, c) = [(CrewA, HatStraw, straw), (CrewB, HatBand, col(0xc4202f)), (CrewC, HatShades, W)][i];
                    self.person(&turned.mv(o.0, 0.06, o.1), b, Some(h), Some(if t.lvl == 3 { GunGold } else { GunAK }), shirt, c, a, aim(i));
                }
            }
            FIFTY => {
                self.put(Sandbags, &turned, W, a);
                let g = turned.mv(0., 0.05, 0.25 - kick * 0.1);
                if t.branch == 1 { for s in [-0.3, 0.3] { self.put(Fifty, &g.mv(s, 0., 0.), W, a); } } else { self.put(Fifty, &g, W, a); }
                self.person(&turned.mv(0., 0.06, -0.62), CrewB, Some(HatCowboy), NO, shirt, col(0x9a7a4a), a, pose(A_GUNS, time * 0.6 + id));
            }
            RPG => {
                self.put(Sandbags, &turned, W, a);
                self.person(&turned.mv(-0.1, 0.06, 0.1 - kick * 0.12), CrewC, Some(HatBand), Some(GunRPG), shirt, col(0x2f9a7a), a, aim(t.man));
                self.person(&turned.mv(0.55, 0.06, -0.5).ry(-0.7), CrewA, Some(HatStraw), NO, shirt, straw, a, pose(A_LOAD, if busy { ready } else { 0. }));
                for i in 0..3 { self.put(Rocket, &turned.mv(-0.75 + i as f32 * 0.2, 0.42, -0.5).rx(-1.5), W, a); }
            }
            SNIPER => {
                self.put(SniperNest, &base.ry((t.yaw / 1.5708).round() * 1.5708), W, a);
                self.person(&base.mv(0., 3.1, 0.).ry(t.yaw).mv(0., 0., 0.15), CrewA, Some(HatCowboy), Some(GunSniper), shirt, col(0x3f4a34), a, aim(t.man));
            }
            FLAME => { self.put(Sandbags, &turned, W, a); self.put(FlameRig, &turned.mv(0., 0.05, 0.15), W, a); }
            MORTAR => {
                self.put(Sandbags, &turned, W, a);
                self.put(MortarTube, &turned.mv(0., 0.05 - kick * 0.12, 0.).s1(if t.branch == 2 { 1.35 } else { 1. }), W, a);
                self.person(&turned.mv(-0.72, 0.06, -0.25).ry(1.2), CrewB, Some(HatCrew), NO, shirt, W, a, pose(A_LOAD, if busy { ready } else { 0. }));
            }
            SAM => { self.put(SamBase, &base, W, a); self.put(SamHead, &base.mv(0., 1.05, 0.).ry(t.yaw).rx(-0.55 - kick * 0.12), W, a); }
            HAZE => { self.put(Vent, &base, W, a); self.put(VentFan, &base.mv(0., 1.08, 0.).ry(time * 7.), W, a); }
            HELI => self.put(Helipad, &base, W, a),
            HIPPO => {
                self.put(HippoPen, &turned.ry(PI), W, a);
                if t.cd > 1. || !wave { self.hippo(&base.mv(-0.1, 0.05, 0.).ry(t.yaw + (time * 0.4).sin() * 0.7).s1(0.72), 0., t.branch == 1, a); }
            }
            GROW => self.put(GrowHouse, &turned, W, a),
            LAB => self.put(PowderLab, &turned, W, a),
            MACHETE => {
                self.put(TMachete, &turned, W, a);
                for (i, o) in [(-0.62, 0.35), (0.62, 0.35), (0., 0.8)].iter().enumerate() {
                    let (b, h, c) = [(CrewC, HatStraw, straw), (CrewA, HatBand, col(0xe8b020)), (CrewB, HatCowboy, col(0x6a4a2a))][i];
                    let p = if busy { pose(A_SLASH, time * if t.branch == 2 { 3.2 } else { 1.9 } + i as f32 * 0.33) } else { idle(i as f32) };
                    self.person(&turned.mv(o.0, 0.07, o.1).ry(if busy { 0. } else { (i as f32 - 1.) * -0.9 }), b, Some(h), if busy { Some(GunMachete) } else { NO }, shirt, c, a, p);
                }
            }
            ESCOPETA => {
                self.put(Sandbags, &turned, W, a);
                for (i, x) in [-0.42, 0.42].iter().enumerate() {
                    self.person(&turned.mv(*x, 0.06, 0.15), [CrewB, CrewC][i], Some([HatCowboy, HatBand][i]), Some(GunShotgun), shirt, [col(0x5a3a22), col(0x2f9a7a)][i], a, aim(if t.man % 2 == i { t.man } else { 9 }));
                }
            }
            ABUELA => self.put(TAbuela, &turned.rx((time * 1.6 + id).sin() * 0.02 - kick * 0.12), W, a),
            PINATA => {
                self.put(TPinata, &turned, W, a);
                // Popped: the next one is tied up a little later.
                let u = smooth(0.45, 0.6, ready);
                if u > 0.02 { self.put(HPinata, &turned.mv(0., 1.9, 0.).rz((time * 1.7 + id).sin() * 0.12).mv(0., -0.45, 0.).ry((time * 0.6).sin() * 0.5).s1(u), W, a); }
            }
            CACTUS => { self.put(TCactus, &base, W, a); self.put(HCactus, &base.mv(0., 0.62, 0.).ry(t.yaw).rx(-kick * 0.12), W, a); }
            COCO => { self.put(TCannon, &turned, W, a); self.put(HCannon, &turned.mv(0., 0.62, -kick * 0.25).rx(-0.32), W, a); }
            NAILS => self.put(TNails, &turned, W, a),
            BOOMBOX => { let k = kick * 0.09; self.put(TBoombox, &turned.sc(1. + k, 1. - k * 0.7, 1. + k), W, a) }
            WATER => { self.put(TWater, &base, W, a); self.put(HWater, &base.mv(0., 0.86, 0.).ry(t.yaw), W, a); }
            TACO => self.put(TTaco, &turned.ry(-PI / 2.), W, a),
            DOGS => self.put(TKennel, &turned, W, a),
            BALLESTA => { self.put(TBallesta, &base, W, a); self.put(HBallesta, &base.mv(0., 0.88, -kick * 0.12).ry(t.yaw), W, a); }
            TESLA => { self.put(TTesla, &base, W, a); if a <= 1. { self.part(t.p + v3(0., 2.38, 0.), 0.35 + kick * 0.9, [0.4, 0.7, 1., 0.45 + kick * 0.5], v3(0., 0., 0.), 0.); } }
            ICECREAM => { self.put(TIceCream, &turned, W, a); self.put(HIceCream, &base.mv(0., 1.52, 0.).ry(t.yaw).rx(-kick * 0.2).s1(0.85), W, a); }
            BEES => {
                self.put(THives, &turned, W, a);
                if a <= 1. { for k in 0..7 { let q = k as f32 * 0.9 + time * (1.6 + k as f32 * 0.13); self.put(BeeShot, &base.mv(q.sin() * 0.95, 0.95 + (q * 1.7).sin() * 0.35, (q * 1.3).cos() * 0.95).ry(q * 1.4).s1(0.75), W, a); } }
            }
            MARIACHI => {
                self.put(TStage, &turned, W, a);
                for (i, (x, z)) in [(-0.62, 0.15), (0.62, 0.15), (0., 0.45)].iter().enumerate() {
                    let sway = (time * 4. + i as f32 * 1.1).sin() * 0.10;
                    self.person(&turned.mv(*x, 0.22 + sway.abs() * 0.3, *z).rz(sway), [CrewA, CrewB, CrewA][i], Some(HatStraw), Some([GunGuitar, GunTrumpet, GunGuitar][i]), [shirt, col(0x2a2a30), shirt][i], [col(0x2a2024), straw, col(0x2a2024)][i], a, pose(A_GUNS, time * 1.6 + i as f32 * 0.4));
                }
            }
            FLAK => { self.put(TFlak, &base, W, a); self.put(HFlak, &base.mv(0., 0.82, 0.).ry(t.yaw).rx(-0.42).mv(0., 0., -kick * 0.08), W, a); }
            ACID => { self.put(TAcid, &base, W, a); self.put(HAcid, &base.mv(0.1, 0.75, 0.1).ry(t.yaw), W, a); }
            MAGNET => { self.put(TMagnet, &base, W, a); self.put(HMagnet, &base.mv(0., 0.95, -0.1).ry(t.yaw), W, a); }
            CROCPIT => {
                self.put(TCrocPit, &base, W, a);
                let u = if ready < 0.12 { ready / 0.12 } else { 1. };
                let lunge = (u * PI).sin();
                for k in 0..if t.branch == 2 { 2 } else { 1 } {
                    let s = if k == 0 { 1. } else { -1. };
                    self.put(Croc, &base.mv(0.35 * s, 0.02 + lunge * 0.3, 0.).ry(t.yaw + if k == 0 { 0. } else { 2.6 } + (time * 0.5).sin() * 0.25 * (1. - lunge)).mv(0., 0., lunge * 1.1 * s.max(0.)).rx(-lunge * 0.35).s1(if t.branch == 1 { 0.72 } else { 0.55 }), W, a);
                }
            }
            HARPOON => { self.put(THarpoon, &base, W, a); self.put(HHarpoon, &base.mv(0., 0.88, 0.).ry(t.yaw).mv(0., 0., -kick * 0.2), W, a); }
            LAUNDRY => self.put(TLaundry, &turned, W, a),
            CHILE => { self.put(TChile, &base, W, a); self.put(HChile, &base.mv(0., 0.72, 0.).ry(t.yaw).rx(-0.55).mv(0., 0., -kick * 0.15), W, a); }
            DISCO => {
                self.put(TDisco, &base, W, a);
                self.put(HDisco, &base.mv(0., 1.95, 0.).ry(time * 1.8), W, a);
                if a <= 1. && busy { self.part(t.p + v3(0., 1.95, 0.), 1.2, [1., 0.4, 0.9, 0.35], v3(0., 0., 0.), 0.); }
            }
            MINIGUN => {
                self.put(TMinigun, &turned, W, a);
                let j = if t.recoil > 0. { (time * 90.).sin() * 0.012 } else { 0. };
                self.put(HMinigun, &base.mv(0., 0.86 + j, 0.).ry(t.yaw).mv(0., 0., 0.2), W, a);
                self.person(&turned.mv(0., 0.06, -0.72), CrewC, Some(HatBand), NO, shirt, col(0xc4202f), a, pose(A_GUNS, time * 0.7 + id));
            }
            TREBUCHET => {
                self.put(TTrebuchet, &turned, W, a);
                let r = if ready < 0.07 { lerp(-0.72, 1.15, ready / 0.07) } else { lerp(1.15, -0.72, smooth(0.12, 0.85, ready)) };
                self.put(HTrebuchet, &turned.mv(0., 1.74, 0.).rx(r), W, a);
            }
            JAGUAR => self.put(TJaguar, &turned, W, a),
            DRONES => self.put(TDrones, &base, W, a),
            KATYUSHA => { self.put(TKatyusha, &turned, W, a); self.put(HKatyusha, &turned.mv(0., 0.74, -0.55).rx(-0.62), W, a); }
            TANQUE => { self.put(TTanque, &base, W, a); self.put(HTanque, &base.mv(0., 0.55, 0.).ry(t.yaw).mv(0., 0., -kick * 0.28), W, a); }
            RADAR => { self.put(TRadar, &base, W, a); self.put(HRadar, &base.mv(0., 1.45, 0.).ry(time * 1.3), W, a); }
            RAILGUN => {
                self.put(TRailgun, &base, W, a);
                self.put(HRailgun, &base.mv(0., 1.02, 0.).ry(t.yaw).mv(0., 0., -kick * 0.35), W, a);
                if a <= 1. { let f = v3(t.yaw.sin(), 0., t.yaw.cos()); self.part(t.p + f * 2.0 + v3(0., 1.05, 0.), 0.3 + ready * 0.4, [0.3, 0.6, 1., ready * 0.7], v3(0., 0., 0.), 0.); }
            }
            SILO => {
                self.put(TSilo, &base, W, a);
                let u = if a > 1. { 1. } else { smooth(0.1, 0.8, ready) };
                if u > 0. { self.put(HSilo, &base.mv(0., lerp(-2.6, 0.12, u), 0.).ry(0.5), W, a); }
            }
            GOLDDRAGON => { self.put(TDragon, &turned, W, a); self.put(HDragon, &turned.mv(0., 2.12 + (time * 1.5).sin() * 0.04, 0.15).ry((time * 0.7).sin() * if busy { 0.05 } else { 0.4 }), W, a); }
            QUETZAL => { self.put(TQuetzal, &turned, W, a); self.put(HQuetzal, &turned.mv(0.1, 2.62 + (time * 1.3).sin() * 0.05, -0.05).ry((time * 0.6).sin() * if busy { 0.05 } else { 0.45 }), W, a); }
            OJO => { self.put(TOjo, &base, W, a); self.put(HOjo, &base.mv(0., 1.05, 0.).ry(time * 0.35), W, a); }
            PLATILLO => self.put(TPlatillo, &base, W, a),
            RESORTERA..=SOLNEGRO => self.tower2(t, time, a, wave, &base, &turned, (shirt, every), ready),
            _ => self.put(Mine, &base, W, a),
        }
        for (k, q) in t.pets.iter().enumerate() {
            let m = M::at(q.p.x, q.p.y, q.p.z).ry(q.yaw);
            match t.kind {
                DRONES => { let f = v3(q.yaw.sin(), 0., q.yaw.cos()); self.put(Drone, &m.rx(q.v.dot(f) * 0.05).s1(0.95), W, a); }
                GANSOS | CHUPA | AGUILAS => self.pet2(t.kind, q, k, time, a),
                JAGUAR => self.beast(&m, Jaguar, JaguarLeg, [(-0.13, 0.55), (0.13, 0.55), (-0.13, -0.42), (0.13, -0.42)], 0.48, q.phase * 2.6, (q.v.len() * 0.25).min(1.), 1., a),
                _ => self.beast(&m, Dog, DogLeg, DOGLEGS, 0.34, q.phase * 4.2 + k as f32, (q.v.len() * 0.3).min(1.), 1., a),
            }
        }
        if t.lvl > 0 && !is_trap(t.kind) && a < 2. {
            let r = TOWERS[t.kind].radius;
            for i in 0..t.lvl {
                let m = base.mv(-r * 0.75 + i as f32 * 0.34, 0.02, r * 1.02);
                self.put(Star, &m.s1(if t.lvl == 3 { 1.2 } else { 0.95 }), W, 0.);
            }
        }
    }
    /// Anything on four legs: a body and one leg model used four times.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn beast(&mut self, m: &M, body: Mesh, leg: Mesh, at: [(f32, f32); 4], hip: f32, ph: f32, walk: f32, tint: f32, a: f32) {
        let c = [tint; 3];
        self.put(body, &m.mv(0., ph.sin().abs() * 0.07 * walk, 0.).rx(ph.sin() * 0.06 * walk), c, a);
        for (i, (x, z)) in at.iter().enumerate() {
            let s = (ph + [0., 0.5, 2.6, 3.1][i]).sin();
            self.put(leg, &m.mv(*x, hip + ph.sin().abs() * 0.05 * walk, *z).rx(s * 0.75 * walk), c, a);
        }
    }
    fn hippo(&mut self, m: &M, phase: f32, glow: bool, a: f32) {
        let c = if glow { [1.5, 1.35, 1.6] } else { col(0x9a7f8c) };
        let b = m.mv(0., (phase * 2.).sin().abs() * 0.1, 0.).rx((phase * 2.).sin() * 0.07);
        self.put(Mesh::Hippo, &b, c, a);
        for (i, (x, z)) in [(-0.33, 0.45), (0.33, 0.45), (-0.33, -0.65), (0.33, -0.65)].iter().enumerate() {
            let s = (phase * 2. + if i == 0 || i == 3 { 0. } else { PI }).sin();
            self.put(Mesh::HippoLeg, &m.mv(*x, 0.42, *z).rx(s * 0.7 * if phase == 0. { 0. } else { 1. }), c, a);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn heli(&mut self, m: &M, time: f32, c: T, arms: bool, a: f32, spin: f32) {
        self.put(Mesh::HeliBody, m, c, a);
        if arms { self.put(Mesh::HeliArms, m, W, a); }
        self.put(Mesh::Rotor, &m.mv(0., 1.58, 0.).ry(time * spin), W, a);
        self.put(Mesh::TailRotor, &m.mv(0.1, 1.45, -3.2).rx(time * spin * 1.4), W, a);
    }
    fn enemy(&mut self, e: &Enemy, g: &Game) {
        let d = &ENEMIES[e.kind];
        let time = g.time;
        let mut a = e.flash;
        if e.ice > 0. { a = 5.; }
        let jig = if e.stun > 0. && !d.foot { (time * 14. + e.phase).sin() * 0.05 } else { 0. };
        let shrink = if e.taken { (e.lift / e.lift_max * 1.6).min(1.) } else { 1. };
        // Coming ashore: people wade, boats float.
        let mut wade = 0.;
        if !d.air && g.map.env.liquid == 3. {
            let h = g.map.height(e.p.x, e.p.z);
            let boat = matches!(e.kind, HOVERCRAFT | LANDER);
            if h < -0.1 { wade = h.max(if boat { g.map.env.water[3] - 0.1 } else if d.foot { -1.15 } else { -0.95 }); }
        }
        let e = &{ let mut p = e.p; p.y += wade; Seen { p, e } };
        let m = M::at(e.p.x, e.p.y, e.p.z).ry(e.yaw + jig).s1(shrink);
        let u = uniform(e.kind);
        // An unspotted agent is a shimmer.
        if e.kind == AGENT && e.seen <= 0. { a = 4.; }
        let l = looks(e.kind);
        let still = e.stun > 0. || e.lift > 0.;
        let quake = |f: f32, k: f32| (time * f + e.phase).sin() * k;
        match e.kind {
            K9 | WOLF | BONES => {
                let leg = match e.kind { K9 => Mesh::DogLeg, WOLF => Mesh::WolfLeg, _ => Mesh::BonesLeg };
                self.beast(&m, l.0, leg, DOGLEGS, 0.34, e.s * 4.2 + e.phase * 0.2, if still { 0. } else { 1. }, 1., a);
            }
            BURRO => {
                let ph = e.s * 2.6;
                self.beast(&m.mv(0., ph.sin().abs() * 0.12 - 0.18, 0.).s1(1.5), l.0, Mesh::BurroLeg, [(-0.13, 0.27), (0.13, 0.27), (-0.13, -0.36), (0.13, -0.36)], 0.62, ph, if still { 0. } else { 1. }, 1., a);
                // Coins glitter around it so it can be found in a crowd.
                for i in 0..3 {
                    let t = time * 2.4 + i as f32 * 2.1;
                    self.part(e.p + v3(t.sin() * 0.9, 1.1 + (t * 1.7).sin() * 0.7, t.cos() * 0.9), 0.10 + 0.05 * (t * 5.).sin(), [2.6, 1.9, 0.5, 0.9], v3(0., 0., 0.), 0.);
                }
            }
            CROC => self.put(Mesh::Croc, &m.ry((e.s * 3.4).sin() * 0.16).s1(0.55), W, a),
            _ if d.foot => {
                let armed = l.2.is_some();
                let fast = d.speed > 2.75;
                let (an, gun) = if still { (pose(A_STUN, time * 0.9 + e.phase), NO) }
                    else if e.carry > 0 { (pose(A_CARRY, e.s / 1.7), Some(Mesh::PropBrick)) }
                    else if e.trip > 0. { (pose(A_CHEER, time * 1.6 + e.phase), NO) }
                    else if e.kind == SWAT || e.kind == RIOT { (pose(A_SHIELD, e.s / 1.05), Some(Mesh::PropShield)) }
                    else if l.2 == Some(Mesh::GunMachete) { (pose(A_SLASH, e.s / 1.8), l.2) }
                    else if d.gun.0 > 0. && e.flash == 0. && e.cd < d.gun.2 * 0.5 && e.aim != e.yaw && (e.aim - e.yaw).sin().abs() > 0.05 { (pose(A_WALK, e.s / 1.0), l.2) }
                    else if armed { (if fast { pose(A_RUN, e.s / 1.9) } else { pose(A_WALK, e.s / 1.0) }, l.2) }
                    else { (if fast { pose(A_SPRINT, e.s / 1.9) } else { pose(A_STROLL, e.s / 1.0) }, NO) };
                let k = match e.kind { SWAT | RIOT => 1.27, ALIEN => 1.05, _ => 1.18 } * (0.97 + (e.id % 7) as f32 * 0.01);
                self.person(&m.s1(k), l.0, l.1, gun, W, W, a, an);
            }
            TECHNICAL => {
                self.put(Mesh::Technical, &m, u, a);
                let t = M::at(e.p.x, e.p.y + 0.84, e.p.z).ry(e.yaw).mv(0., 0., -0.9).ry(e.aim - e.yaw);
                self.put(Mesh::TruckGun, &t, W, a);
                self.person(&t.mv(0., -0.02, -0.55), Mesh::Rival, Some(Mesh::HatBand), NO, W, W, a, pose(A_GUNS, time * 0.6));
            }
            TANK => {
                self.put(Mesh::TankHull, &m, u, a);
                self.put(Mesh::TankTurret, &M::at(e.p.x, e.p.y + 0.97, e.p.z).ry(e.aim).mv(0., 0., -((e.cd - 2.8).max(0.)) * 0.5), u, a);
            }
            CLOWN => {
                self.put(Mesh::Monster, &m.mv(0., 0.25 + quake(6., 0.07), 0.).rz(quake(4., 0.03)), W, a);
                for (x, z) in [(-1.35, 1.6), (1.35, 1.6), (-1.35, -1.6), (1.35, -1.6)] { self.put(Mesh::BigWheel, &m.mv(x, 1., z).rx(e.s), W, a); }
            }
            GENERAL => {
                self.put(Mesh::General, &m, W, a);
                self.put(Mesh::GeneralTurret, &M::at(e.p.x, e.p.y + 2.2, e.p.z).ry(e.aim).mv(0., 0., -((e.cd - 1.7).max(0.)) * 0.8), W, a);
            }
            DRONE => { self.put(Mesh::Drone, &m.rx(0.22), W, a); self.put(Mesh::DroneRotor, &m.rx(0.22), W, a); }
            SAUCER => self.put(Mesh::Saucer, &m.rz(quake(2.3, 0.14)).rx(quake(1.9, 0.12)).ry(time * 3.), W, a),
            MOTHERSHIP => {
                self.put(Mesh::Mothership, &m.rz(quake(0.7, 0.05)).ry(time * 0.4), W, a);
                self.part(e.p + v3(0., -4.2, 0.), 1.5, [0.3, 1., 0.55, 0.22], v3(0., 3.2, 0.), 2.);
            }
            EYE => {
                let m = m.rx(0.05).rz((time * 0.8).sin() * 0.06).s1(1.25);
                self.put(Mesh::EyeShip, &m, W, a);
                self.put(Mesh::Rotor, &m.mv(0., 2.55, 2.1).ry(time * 21.), W, a);
                self.put(Mesh::Rotor, &m.mv(0., 3.15, -2.2).ry(-time * 21. + 0.6), W, a);
            }
            HAWK | GUNSHIP => {
                let m = m.rx(if e.hover > 0. { 0. } else { 0.16 }).rz((time * 1.3 + e.phase).sin() * 0.06);
                self.heli(&m, time, u, e.kind == GUNSHIP, a, 23.);
            }
            // A walking statue: heavy steps instead of an engine.
            STONEJAG => { let s = (e.s * 1.4).sin(); self.put(l.0, &m.mv(0., s.abs() * 0.22, 0.).rx(s * 0.05).rz((e.s * 0.7).sin() * 0.04), W, a); }
            LOWRIDER => { let b = ((time * 3.2 + e.phase).sin() * 2.).clamp(-1., 1.); self.put(l.0, &m.mv(0., 0.10 + b * 0.09, 0.).rx(-b * 0.07), W, a); }
            MOTO | SNOWMOBILE | AIRBOAT | HOVERCRAFT => self.put(l.0, &m.mv(0., quake(5., 0.04).abs(), 0.).rz(quake(3.1, 0.07)), W, a),
            _ => {
                let k = if d.boss { 0.025 } else { 0.015 };
                self.put(l.0, &m.mv(0., quake(17., k).abs(), 0.).rx(quake(7., k * 0.5)), W, a);
            }
        }
        if e.lift > 0. {
            let h = e.p.y + if e.taken { 3. } else { 0.5 };
            let c = if e.taken { [0.35, 1., 0.6, 0.4] } else { [0.6, 0.5, 1., 0.35] };
            self.part(v3(e.p.x, h * 0.5, e.p.z), 0.7 + d.radius * 0.5, c, v3(0., h * 0.5 + 1., 0.), 2.);
        }
        if e.melt > 0. && e.lift <= 0. { self.part(v3(e.p.x, 0.06, e.p.z), d.radius + 0.25, [0.4, 1., 0.1, 0.4], v3(0., 0., 0.), 11.); }
        if e.carry > 0 {
            for k in 0..e.carry.min(4) {
                // People hold theirs in their arms.
                let four = like(e.kind) == K9;
                if d.foot && !four && k == 0 && !still { continue; }
                let y = if four { 0.72 } else if d.air { -0.4 - k as f32 * 0.17 } else if d.foot { 0.95 + k as f32 * 0.17 } else { d.h * 0.8 + k as f32 * 0.17 };
                self.put(Mesh::Brick, &m.mv(0., y, if d.foot { -0.05 } else { 0. }).ry(1.57).s1(1.1), W, 0.);
            }
            if d.air { self.part(e.p + v3(0., -0.1, 0.), 0.02, [0.1, 0.1, 0.1, 1.], v3(0., 0.8, 0.), 2.); }
        }
        // Health bar, once hurt.
        if (e.hp < e.max || d.boss) && !e.taken {
            let w = if d.boss { 2.6 } else { 0.42 + d.radius * 0.5 };
            let f = (e.hp / e.max).clamp(0., 1.);
            let c = if d.boss { [1., 0.18, 0.35, 1.] } else if e.back { [1., 0.72, 0.1, 1.] } else { [0.95, 0.25, 0.2, 1.] };
            self.part(e.p + v3(0., d.h + if d.boss { 1.2 } else { 0.35 }, 0.), w, c, v3(f, if d.boss { 0.09 } else { 0.14 }, 0.), 3.);
        }
        if e.back && e.carry > 0 {
            self.part(v3(e.p.x, 0.06, e.p.z), 0.7 + d.radius, [1., 0.75, 0.1, 0.8], v3(time * 2., 0., 0.), 10.);
        }
        if e.trip > 0. {
            for k in 0..3 {
                let b = time * 5. + k as f32 * 2.1;
                self.part(e.p + v3(b.cos() * 0.35, d.h + 0.1, b.sin() * 0.35), 0.12, [[1., 0.3, 0.8, 1.], [0.3, 1., 0.6, 1.], [1., 0.9, 0.3, 1.]][k], v3(0., 0., 0.), 0.);
            }
        }
        // Police lights throw colour on the road.
        if matches!(e.kind, CRUISER | MOTO | RIOTBUS) && (time * 5. + e.phase).sin() > 0.2 {
            let r = (time * 10.).sin() > 0.;
            self.part(e.p + v3(0., 1.25, 0.), 1.3, if r { [1., 0.1, 0.1, 0.5] } else { [0.15, 0.3, 1., 0.5] }, v3(0., 0., 0.), 0.);
        }
        if e.kind == EYE {
            // Search beam.
            self.part(v3(e.p.x + e.yaw.sin() * 4., 0.07, e.p.z + e.yaw.cos() * 4.), 2.4, [1., 0.25, 0.2, 0.35], v3(0., 0., 0.), 11.);
        }
    }
    pub fn frame(&mut self, g: &Game, cam: &Cam, ghost: Option<Ghost>, sel: u32, aim: Option<(usize, V3)>, menu: bool) {
        self.parts.clear();
        self.eye = cam.eye;
        self.vp = cam.vp;
        self.lod = 1.;
        self.statics(&g.map);
        let time = g.time;
        let st = g.map.stash;
        // --- flat ground marks first ---
        for m in &g.marks { self.part(v3(m.p.x, 0.035, m.p.z), m.r, [0.03, 0.025, 0.02, (m.t / 6.).min(1.) * 0.75], v3(m.rot, 0., 0.), 12.); }
        if g.phase == Phase::Build && !menu {
            for p in &g.map.paths {
                let mut s = g.map.door() + (time * 2.2) % 3.;
                while s < p.len - 2. {
                    let (q, y) = p.at(s);
                    self.part(v3(q.x, 0.05, q.z), 0.55, [1., 0.95, 0.8, 0.28], v3(y, 0., 0.), 13.);
                    s += 3.;
                }
            }
        }
        for r in &g.rains { self.part(v3(r.p.x, 0.06, r.p.z), 5.5, [0.4, 1., 0.45, 0.5], v3(time, 0., 0.), 10.); }
        if let Some(t) = g.towers.iter().find(|t| t.id == sel) {
            let s = g.stat(t);
            if s.range > 0. { self.part(v3(t.p.x, 0.06, t.p.z), s.range, [1., 0.72, 0.2, 0.9], v3(time * 0.3, 0., 0.), 14.); }
            if TOWERS[t.kind].min > 0. { self.part(v3(t.p.x, 0.07, t.p.z), TOWERS[t.kind].min, [1., 0.3, 0.3, 0.7], v3(0., 0., 0.), 10.); }
            self.part(v3(t.p.x, 0.065, t.p.z), TOWERS[t.kind].radius + 0.35, [1., 0.9, 0.5, 1.], v3(-time, 0., 0.), 10.);
        }
        if !menu {
            self.part(v3(g.patron.p.x, 0.055, g.patron.p.z), 6., [1., 0.8, 0.3, if g.patron.down > 0. { 0. } else { 0.22 }], v3(time * 0.2, 0., 0.), 10.);
            if g.patron.moving { self.part(v3(g.patron.goal.x, 0.06, g.patron.goal.z), 0.6, [1., 0.8, 0.3, 0.9], v3(-time * 3., 0., 0.), 10.); }
        }
        if let Some((k, p)) = aim {
            let r = [5.5, 5.5, 3., 3.][k];
            self.part(v3(p.x, 0.07, p.z), r, if k == 0 { [1., 0.3, 0.15, 1.] } else { [0.4, 1., 0.45, 1.] }, v3(time * 1.4, 0., 0.), 14.);
        }
        // --- towers ---
        for t in &g.towers {
            let mut a = 0.;
            if t.down > 0. { a = -1.; }
            self.tower(t, time, a, g.phase == Phase::Wave);
            if t.down <= 0. {
                let hurt = 1. - t.hp / t.max;
                if hurt > 0.02 && !(t.kind == NAILS && hurt < 0.25) { self.part(t.p + v3(0., tall(t.kind), 0.), 0.8, [0.35, 0.85, 0.4, 1.], v3(1. - hurt, 0.13, 0.), 3.); }
                if g.rage > 0. { self.part(v3(t.p.x, 0.08, t.p.z), TOWERS[t.kind].radius + 0.25 + (time * 18.).sin() * 0.08, [1., 1., 1., 0.9], v3(time * 6., 0., 0.), 10.); }
                if t.kind == HAZE { self.part(v3(t.p.x, 0.045, t.p.z), g.stat(t).range, [0.9, 0.35, 0.8, 0.08], v3(0., 0., 0.), 11.); }
            } else {
                self.part(t.p + v3(0., tall(t.kind), 0.), 0.8, [0.9, 0.7, 0.2, 1.], v3(1. - t.down / 11., 0.13, 0.), 3.);
            }
            if t.kind == PLATILLO {
                for n in 0..if t.branch == 1 { 2 } else { 1 } {
                    let b = &t.birds[n];
                    let q = b.v.len();
                    self.put(Mesh::Saucer, &M::at(b.p.x, b.p.y + (time * 2. + n as f32).sin() * 0.12, b.p.z).rx(q * 0.03).rz((time * 1.7).sin() * 0.08).ry(time * 2.5).s1(1.3), W, a);
                    if b.p.y > 1.2 { self.part(b.p + v3(0., -1.5, 0.), 0.5, [0.35, 1., 0.6, 0.2], v3(0., 1.4, 0.), 2.); }
                }
            }
            if t.kind == HELI {
                for n in 0..if t.branch == 1 { 2 } else { 1 } {
                    let b = &t.birds[n];
                    let sp = b.v.len();
                    let f = v3(b.yaw.sin(), 0., b.yaw.cos());
                    let s = v3(b.yaw.cos(), 0., -b.yaw.sin());
                    let m = M::at(b.p.x, b.p.y, b.p.z).ry(b.yaw).rx(b.v.dot(f) * 0.045).rz(-b.v.dot(s) * 0.05).s1(0.9);
                    self.heli(&m, time, [col(0x9a1f38), col(0xb0243f), col(0xc92a4a), col(0xe0a020)][t.lvl], true, a, if b.p.y > 0.7 || sp > 0.3 { 24. } else { 3. });
                }
            }
        }
        if let Some(h) = ghost {
            let d = &TOWERS[h.kind];
            let c = if h.ok { [0.5, 1., 0.5, 0.9] } else { [1., 0.25, 0.2, 0.9] };
            let yaw = 0.;
            let t = Tower { cd: 0., ..Tower::plain(h.kind, h.p, yaw) };
            self.tower(&t, time, if h.ok { 2. } else { 3. }, false);
            if h.kind == HELI { self.heli(&M::at(h.p.x, 0.5, h.p.z).s1(0.9), 0., W, true, if h.ok { 2. } else { 3. }, 0.); }
            if h.kind == PLATILLO { self.put(Mesh::Saucer, &M::at(h.p.x, 0.6, h.p.z).s1(1.3), W, if h.ok { 2. } else { 3. }); }
            if d.range > 0. { self.part(v3(h.p.x, 0.06, h.p.z), d.range, c, v3(time * 0.3, 0., 0.), 14.); }
            if d.min > 0. { self.part(v3(h.p.x, 0.07, h.p.z), d.min, [1., 0.3, 0.3, 0.7], v3(0., 0., 0.), 10.); }
            self.part(v3(h.p.x, 0.075, h.p.z), d.radius, c, v3(0., 0., 0.), 11.);
        }
        // --- the stash ---
        let face = M::at(st.x, 0., st.z).ry(0.4);
        for k in 0..4 {
            let m = face.mv(if k % 2 == 0 { -1. } else { 1. } * 0.98, 0., if k < 2 { -0.9 } else { 0.9 });
            self.put(Mesh::Pallet, &m, W, 0.);
        }
        for i in 0..g.stash.clamp(0, 80) {
            // Fill four pallets evenly, eight bricks to a layer.
            let (p, r) = (i % 4, i / 4);
            let (l, c) = (r / 8, r % 8);
            let m = face.mv(if p % 2 == 0 { -0.98 } else { 0.98 }, 0.15 + l as f32 * 0.17, if p < 2 { -0.9 } else { 0.9 });
            let m = m.mv(-0.61 + (c % 4) as f32 * 0.405, 0., if c < 4 { -0.24 } else { 0.24 }).ry(((i * 7) % 5) as f32 * 0.04 - 0.08).sc(1.08, 1.06, 1.9);
            self.put(Mesh::Brick, &m, [1., 0.97, 0.9], 0.);
        }
        for d in &g.drops {
            let u = d.fly.min(1.);
            let to = v3(st.x, 1., st.z);
            let p = d.p + (to - d.p) * u + v3(0., (u * PI).sin() * 6. + 0.05, 0.);
            for k in 0..d.n.min(5) {
                self.put(Mesh::Brick, &M::at(p.x, p.y + k as f32 * 0.17, p.z).ry(time * 2. + k as f32).s1(1.25), W, 0.);
            }
            if d.fly <= 0. {
                self.part(v3(d.p.x, 0.06, d.p.z), 0.8 + (time * 6.).sin() * 0.1, [1., 1., 0.9, 0.9], v3(time * 2., 0., 0.), 10.);
                self.part(d.p + v3(0., 1.4, 0.), 0.4, [1., 0.95, 0.7, 1.], v3(d.t / 5., 0.16, 0.), 3.);
            }
        }
        // --- everybody else ---
        let k = if g.on(cheat::GIANTS) { 2. } else if g.on(cheat::ANTS) { 0.45 } else { 1. };
        for e in &g.enemies { self.swell = (e.p, k); self.enemy(e, g); }
        self.swell.1 = 1.;
        for h in &g.hippos {
            if h.cart { self.put(Mesh::MineCart, &M::at(h.p.x, h.p.y + (time * 31.).sin().abs() * 0.05, h.p.z).ry(h.yaw).rz((time * 23.).sin() * 0.03).s1(1.35), W, 0.); continue; }
            let s = if h.small { 0.85 } else { 1.35 };
            self.hippo(&M::at(h.p.x, h.p.y, h.p.z).ry(h.yaw).s1(s), h.phase, h.glow, 0.);
            if h.glow { self.part(h.p + v3(0., 0.9, 0.), 2., [0.9, 0.5, 1., 0.35], v3(0., 0., 0.), 0.); }
        }
        let p = &g.patron;
        if p.down <= 0. {
            let m = M::at(p.p.x, 0., p.p.z).ry(p.yaw).s1(1.22);
            let an = if p.moving { pose(A_WALK, p.phase * 6.2 / 1.25) } else if p.aim > 0. { if p.cd > 0.06 { pose(A_FIRE, 1. - p.cd / 0.16) } else { pose(A_AIM, time * 0.4) } } else { pose(A_IDLE, time * 0.25) };
            let gun = if p.moving || p.aim > 0. { Some(Mesh::GunGold) } else { NO };
            self.person(&m, Mesh::Patron, Some(Mesh::HatCowboy), gun, W, col(0xfffaf0), 0., an);
            if p.hp < p.max * 0.99 { self.part(p.p + v3(0., 2., 0.), 0.7, [1., 0.8, 0.25, 1.], v3(p.hp / p.max, 0.14, 0.), 3.); }
        }
        for s in &g.shots {
            let yaw = s.v.x.atan2(s.v.z);
            let pit = -(s.v.y.atan2(s.v.x.hypot(s.v.z)));
            let m = M::at(s.p.x, s.p.y, s.p.z).ry(yaw).rx(pit);
            match s.kind {
                Sk::Rocket | Sk::Missile | Sk::Pod => self.put(Mesh::Rocket, &m.s1(if s.kind == Sk::Pod { 0.8 } else { 1.25 }), W, 0.),
                Sk::Bomb => self.put(Mesh::Bomb, &m.s1(1.4), W, 0.),
                Sk::Bottle => self.put(Mesh::Bottle, &m.rx(s.t * 14.).s1(1.5), W, 0.),
                Sk::Coconut => self.put(Mesh::Coconut, &m.rx(s.t * 9.).s1(1.4), W, 0.),
                Sk::Scoop => self.put(Mesh::Orb, &m.s1(1.3), [1., 0.62, 0.8], 0.),
                Sk::Bee => self.put(Mesh::BeeShot, &m.s1(1.25), W, 0.),
                Sk::Gas => self.put(Mesh::Pepper, &m.rx(s.t * 11.).s1(1.8), W, 0.),
                Sk::Boulder => self.put(Mesh::BoulderShot, &m.rx(s.t * 5.).s1(2.2), W, 0.),
                Sk::Katy => self.put(Mesh::Rocket, &m.s1(1.1), W, 0.),
                Sk::Round => self.put(Mesh::Shell, &m.s1(3.4), W, 0.),
                Sk::Nuke => self.put(Mesh::HSilo, &M::at(s.p.x, s.p.y, s.p.z).ry(yaw).rx(pit + PI / 2.).s1(if s.mega { 0.6 } else { 1. }), W, 0.),
                Sk::Lava => self.put(Mesh::LavaRock, &m.rx(s.t * 6.).s1(0.7), [2.2, 0.8, 0.4], 0.),
                Sk::Mortar => self.put(Mesh::Bomb, &m.s1(if s.splash > 4.5 { 2. } else { 1. }), W, 0.),
                Sk::Melon => self.put(Mesh::Melon, &m.rx(s.t * 8.).s1(if s.mega { 1.8 } else { 1.25 }), W, 0.),
                Sk::Cohete => { self.put(Mesh::Cohete, &m.s1(1.2), W, 0.); }
                Sk::Skull => self.put(Mesh::SkullShot, &m.rx(-pit * 0.6).rz((s.t * 9.).sin() * 0.3).s1(if s.mega { 0.8 } else { 1.1 }), W, 0.),
                Sk::Slam => self.flying(&M::at(s.p.x, s.p.y, s.p.z).ry(yaw), s.t, s.mega),
                _ => self.put(Mesh::Shell, &m, W, 0.),
            }
        }
        for q in &g.planes {
            let up = if q.pay > 0 { -0.16 } else { 0. };
            let m = M::at(q.p.x, q.p.y, q.p.z).ry(q.yaw).rx(up).rz((time * 2.).sin() * 0.05);
            self.put(Mesh::Plane, &m, W, 0.);
            for s in [-1.5, 1.5] { self.put(Mesh::Prop, &m.mv(s, 0.85, 1.55).rz(time * 40.), W, 0.); }
        }
        for d in &g.debris {
            if d.kind < N_ENEMIES && ENEMIES[d.kind].foot {
                // Falls over, lies there a moment, sinks away.
                let u = (2.4 - d.t) / 0.75;
                let m = M::at(d.p.x, d.p.y - smooth(0.6, 0., d.t) * 0.5, d.p.z).ry(d.r.y);
                let l = looks(d.kind);
                if like(d.kind) == K9 { self.put(l.0, &m.mv(0., 0.1, 0.).rz(u.min(1.) * 1.5).s1(if d.kind == CROC { 0.55 } else { 1. }), W, 0.); }
                else { self.person(&m, l.0, l.1, NO, W, W, 0., pose(A_DIE, u)); }
                continue;
            }
            let m = M::at(d.p.x, d.p.y, d.p.z).ry(d.r.y).rx(d.r.x).rz(d.r.z).s1(d.s * (d.t * 2.).min(1.));
            self.put(d.mesh, &m, d.tint, if d.char_ { -1. } else { 0. });
        }
        for q in &g.guests {
            let u = 1. - q.t / q.max;
            let rise = (u * PI).sin();
            match q.mesh {
                Mesh::Croc => self.put(q.mesh, &M::at(q.p.x, -0.9 + rise * 1.1, q.p.z).ry(q.yaw).rx(-0.7 * rise).s1(0.9), W, 0.),
                Mesh::Saucer => {
                    let p = q.p + v3(-30. * smooth(0.3, 0., u) + 34. * smooth(0.75, 1., u), 0., -8. * smooth(0.3, 0., u));
                    self.put(q.mesh, &M::at(p.x, p.y, p.z).rz((time * 3.).sin() * 0.1).ry(time * 4.).s1(1.9), W, 0.);
                    if u > 0.3 && u < 0.75 { self.part(v3(p.x, 4.2, p.z), 1.4, [0.35, 1., 0.6, 0.45], v3(0., 4.2, 0.), 2.); }
                }
                Mesh::Snowball => {
                    let z = q.p.z + u * 66.;
                    let g0 = g.map.height(q.p.x, z.clamp(-60., 44.)).max(0.);
                    let s = (0.7 + u * 0.8) * (q.t * 3.).min(1.);
                    self.put(q.mesh, &M::at(q.p.x + (u * 9. + q.yaw).sin() * 0.8, g0 + 1.15 * s + (u * 14. + q.yaw).sin().abs() * 0.7, z).rx(u * 34.).ry(q.yaw).s1(s), W, 0.);
                    self.part(v3(q.p.x, 0.6, z - 1.6), 1.7, [0.93, 0.96, 1., 0.4], v3(u * 5., 0., 0.), 1.);
                }
                Mesh::Wave => {
                    // Rolls in over the sand, slows down, and slides back out.
                    let z = q.p.z - 14. * (u * PI).sin();
                    let h = smooth(0., 0.18, u) * smooth(1., 0.72, u);
                    self.put(q.mesh, &M::at(q.p.x, -0.12, z).sc(1.12, h.max(0.02) * 1.1, 1.), W, 0.);
                }
                _ => {
                    // An old ghost floats up and out of the ground.
                    let m = M::at(q.p.x, q.p.y - 0.6 + u * 2.4, q.p.z).ry(q.yaw + (time * 2.).sin() * 0.3).s1(1.1);
                    self.person(&m, q.mesh, Some(Mesh::HatBlack), NO, W, W, 4., pose(A_CHEER, time));
                }
            }
        }
        for r in &g.roams { self.roam(r, time); }
        for b in &g.beams {
            let k = (b.t * 4.).min(1.) * ((b.max - b.t) * 4.).min(1.);
            self.part(b.p + v3(0., 14., 0.), 0.9 * k * b.r, [1., 0.3, 0.12, 0.5], v3(0., 15., 0.), 2.);
            self.part(b.p + v3(0., 14., 0.), 0.3 * k * b.r, [1., 0.9, 0.75, 1.], v3(0., 15., 0.), 2.);
            self.part(b.p + v3(0., 0.4, 0.), 2.2 * k * b.r, [1., 0.4, 0.15, 0.8], v3(0., 0., 0.), 0.);
        }
        // --- particles: smoke and fog under, glow on top ---
        for pass in 0..2 {
            for f in &g.fx {
                if (f.kind == 1 || f.kind == 5) != (pass == 0) { continue; }
                let u = f.life / f.max;
                let mut c = f.c;
                let mut e = v3(f.rot, 0., 0.);
                match f.kind {
                    1 => c[3] *= u.min(1.) * smooth(1., 0.85, u).max(0.25),
                    5 => c[3] *= (u * PI).sin(),
                    2 => {
                        // Streaks. A stored length in `rot` marks a still beam.
                        e = if f.rot > 0. { f.v.norm() * (f.rot * 0.5) } else { f.v * 0.02 };
                        if f.max > 8. { c[3] = 1.; } else { c[3] *= u; }
                    }
                    4 => c[3] = (f.life * 2.).min(1.),
                    _ => c[3] *= u,
                }
                self.part(f.p, f.size, c, e, f.kind as f32);
            }
        }
        self.flush();
        self.uniforms(g, cam);
    }
    fn uniforms(&mut self, g: &Game, cam: &Cam) {
        let e = &g.map.env;
        let u = &mut self.uni;
        u[..16].copy_from_slice(&cam.vp);
        // Sun shadow box follows what the camera is looking at.
        let ext = (cam.d * 0.72).clamp(16., 46.);
        let snap = ext / 512.;
        let c = v3((cam.x / snap).round() * snap, 0., (cam.z / snap).round() * snap);
        let (lv, _, _) = look(c + e.sun * 80., c);
        let lp = m4mul(&ortho(ext, ext, 1., 170.), &lv);
        u[16..32].copy_from_slice(&lp);
        u[32..36].copy_from_slice(&[cam.eye.x, cam.eye.y, cam.eye.z, g.time]);
        u[36..40].copy_from_slice(&[e.sun.x, e.sun.y, e.sun.z, ext]);
        u[40..44].copy_from_slice(&[e.sun_c[0], e.sun_c[1], e.sun_c[2], e.night]);
        u[44..48].copy_from_slice(&[e.sky[0], e.sky[1], e.sky[2], g.map.id as f32]);
        u[48..52].copy_from_slice(&[e.gnd[0], e.gnd[1], e.gnd[2], 0.]);
        u[52..56].copy_from_slice(&e.fog);
        u[56..60].copy_from_slice(&e.water);
        u[168..172].copy_from_slice(&[e.snow, e.wet, e.liquid, e.exposure]);
        u[172..176].copy_from_slice(&[e.weather as u8 as f32, (g.storm / 2.).min(1.), cam.d, g.guests.iter().filter(|q| q.mesh == Mesh::Wave).map(|q| (q.t / q.max * PI).sin()).fold(0., f32::max)]);
        u[176..180].copy_from_slice(&[cam.x, 0., cam.z, 0.]);
        let danger = if g.phase == Phase::Wave { smooth(12., 2., g.stash as f32) } else { 0. };
        u[60..64].copy_from_slice(&[(g.rage / 1.5).min(1.), danger, g.shake, 0.]);
        u[64..68].copy_from_slice(&[cam.right.x, cam.right.y, cam.right.z, 0.]);
        u[68..72].copy_from_slice(&[cam.up.x, cam.up.y, cam.up.z, 0.]);
        // Twelve strongest lights: explosions first, then street lamps near the camera.
        let mut ls: Vec<([f32; 8], f32)> = g.lights.iter().map(|l| {
            let k = (l.t / l.max).clamp(0., 1.);
            ([l.p.x, l.p.y, l.p.z, l.r, l.c[0] * k, l.c[1] * k, l.c[2] * k, 0.], l.r * l.c[0] * k)
        }).collect();
        if e.night > 0. || g.map.id == 5 {
            for p in &g.map.props {
                let (h, c, r) = match p.mesh {
                    Mesh::Lamp => (v3(0., 2.7, 0.6), [3.4, 2.1, 0.95], 9.),
                    Mesh::NeonSign => (v3(0., 2.6, 0.8), if p.x < 0. { [4., 0.6, 2.6] } else { [0.6, 2.8, 4.] }, 11.),
                    Mesh::Crypt | Mesh::Church => (v3(0., 1.2, 2.4), [3.2, 1.6, 0.5], 7.),
                    Mesh::CrashedSaucer => (v3(0., 1.6, 1.), [0.6, 4., 1.8], 11.),
                    Mesh::Basalt | Mesh::Geyser if g.map.id == 5 => (v3(0., 0.4, 0.), [4., 1.2, 0.25], 8.),
                    _ => continue,
                };
                let q = p.m.p(h);
                let d = v3(cam.x, 0., cam.z).flat(q);
                ls.push(([q.x, q.y, q.z, r, c[0], c[1], c[2], 0.], 12. - d * 0.3));
            }
            let s = g.map.stash;
            ls.push(([s.x, 2.6, s.z, 9., 3.2, 1.9, 1.0, 0.], 16.));
        }
        ls.sort_by(|a, b| b.1.total_cmp(&a.1));
        for i in 0..12 {
            let v = ls.get(i).map(|l| l.0).unwrap_or([0., -99., 0., 0.01, 0., 0., 0., 0.]);
            u[72 + i * 8..80 + i * 8].copy_from_slice(&v);
        }
    }
    fn studio(&mut self, eye: V3, at: V3, fov: f32, asp: f32, time: f32) {
        let (v, r, up) = look(eye, at);
        let vp = m4mul(&persp(fov, asp, 0.1, 60.), &v);
        let u = &mut self.uni;
        u[..16].copy_from_slice(&vp);
        u[32..36].copy_from_slice(&[eye.x, eye.y, eye.z, time]);
        let s = v3(-0.5, 0.7, 0.65).norm();
        u[36..40].copy_from_slice(&[s.x, s.y, s.z, 10.]);
        u[40..44].copy_from_slice(&[2.7, 2.2, 1.7, 0.]);
        u[44..48].copy_from_slice(&[0.55, 0.5, 0.6, 0.]);
        u[48..52].copy_from_slice(&[0.42, 0.26, 0.24, 0.]);
        u[52..56].copy_from_slice(&[0., 0., 0., 0.]);
        u[168..172].copy_from_slice(&[0., 0., 0., 0.62]);
        u[172..176].copy_from_slice(&[0., 0., 0., 0.]);
        u[64..68].copy_from_slice(&[r.x, r.y, r.z, 0.]);
        u[68..72].copy_from_slice(&[up.x, up.y, up.z, 0.]);
        for i in 0..12 { u[72 + i * 8..80 + i * 8].copy_from_slice(&[0., -99., 0., 0.01, 0., 0., 0., 0.]); }
    }
    /// A tower alone, for its shop icon.
    pub fn thumb(&mut self, kind: usize) {
        self.parts.clear();
        self.lod = 0.;
        let mut t = Tower { cd: 0., ..Tower::plain(kind, v3(0., 0., 0.), 0.55) };
        if kind == CUERNO { t.yaw = 2.35; }
        match kind {
            DOGS => t.pets = [(-0.7, 0.9, 0.3), (0.55, 1.05, 0.9)].iter().map(|p| Pet { p: v3(p.0, 0., p.1), v: v3(0., 0., 0.), yaw: p.2, cd: 0., phase: 0., busy: false }).collect(),
            JAGUAR => t.pets = vec![Pet { p: v3(0.1, 0.05, 0.75), v: v3(0., 0., 0.), yaw: 1., cd: 0., phase: 0., busy: false }],
            DRONES => t.pets = (0..3).map(|i| Pet { p: v3(i as f32 * 0.8 - 0.8, 1.5 + (i % 2) as f32 * 0.5, 0.3), v: v3(0., 0., 0.), yaw: 0.6, cd: 0., phase: 0., busy: false }).collect(),
            GANSOS => t.pets = [(-0.45, 1.0, 0.2), (0.75, 0.95, 0.9)].iter().map(|p| Pet { p: v3(p.0, 0.03, p.1), v: v3(0., 0., 0.), yaw: p.2, cd: 0., phase: 0., busy: false }).collect(),
            CHUPA => t.pets = vec![Pet { p: v3(0.05, 0.05, 0.55), v: v3(0., 0., 0.), yaw: 0.9, cd: 0., phase: 0., busy: false }],
            AGUILAS => t.pets = vec![Pet { p: v3(0.15, 2.55, 0.35), v: v3(0., 0., 0.), yaw: 0.8, cd: 0., phase: 0., busy: false }],
            _ => {}
        }
        self.tower(&t, 0.35, 0., false);
        if kind == HELI { self.heli(&M::at(0., 0.45, 0.2).ry(0.8).s1(0.85), 0.2, col(0xb0243f), true, 0., 1.); }
        if kind == PLATILLO { self.put(Mesh::Saucer, &M::at(0., 1.2, 0.).rz(0.1).ry(0.4).s1(1.45), W, 0.); }
        if kind == MINE { self.by.iter_mut().for_each(|v| v.clear()); self.put(Mesh::Mine, &M::at(0., 0.3, 0.).s1(2.6), W, 0.); }
        self.parts.clear();
        self.flush();
        let (d, y) = match kind {
            SNIPER => (12.5, 2.5), HELI => (11., 0.9), HIPPO | GROW | LAB => (8.4, 0.75), TREBUCHET => (9.6, 1.2), TACO | ICECREAM | LAUNDRY | MARIACHI => (8.6, 1.15), SILO | QUETZAL => (9.2, 1.4),
            GOLDDRAGON | TESLA | BOOMBOX | PINATA => (8.4, 1.25), PLATILLO | TANQUE | JAGUAR | CROCPIT | KATYUSHA | MAGNET => (8.6, 0.8), OJO | RADAR => (8.2, 1.1), RESORTERA..=SOLNEGRO => View::icon2(kind), _ => (7., 0.7),
        };
        let d = d * 0.8;
        self.studio(v3(d * 0.42, y + d * 0.42, d * 0.8), v3(0., y, 0.), 0.5, 1., 0.);
    }
    /// Card pack models at positions the page passes in, for the opening.
    pub fn cards(&mut self, ms: &[f32], n: usize, aspect: f32, time: f32) {
        self.parts.clear();
        self.lod = 0.;
        use Mesh::*;
        let k = [PackBody, Card3d, Card3d, Card3d, Tira0, Tira1, Tira2, Tira3, Tira4, Tira5, Tira6, Tira7, Tira8, Tira9, Tira10, Tira11, Tira12, Tira13, Tira14, Tira15, Tira16, Tira17, Tira18, Tira19];
        for i in 0..n.min(k.len()) {
            let q = &ms[i * 16..i * 16 + 16];
            if q[15] < -8. { continue; }
            let mut m = [0f32; 12];
            m.copy_from_slice(&q[..12]);
            self.put(k[i], &M(m), [q[12], q[13], q[14]], q[15]);
        }
        self.flush();
        // Narrow windows step back so the whole fan fits.
        let d = 6.2 * if aspect < 0.8 { (0.76 / aspect).max(1.) } else { (1.5 / aspect).max(1.) };
        self.studio(v3(0., 0.3, d), v3(0., 0.12, 0.), 0.47, aspect, time);
        let u = &mut self.uni;
        u[40..44].copy_from_slice(&[3.2, 2.7, 2.5, 0.]);
        u[44..48].copy_from_slice(&[0.95, 0.85, 1.0, 0.]);
        u[171] = 0.8;
        for (i, l) in [[-3f32, 2.5, 3.5, 9., 5., 2.4, 1.6, 0.], [3.2, 1., 3., 8., 4.5, 0.8, 2.2, 0.], [0., 3.4, 1., 7., 5., 3.4, 0.8, 0.]].iter().enumerate() { u[72 + i * 8..80 + i * 8].copy_from_slice(l); }
    }
    /// Tío Skeeter's talking portrait.
    pub fn skeeter(&mut self, time: f32, talk: f32, asp: f32) {
        self.parts.clear();
        self.lod = 0.;
        let nod = (time * 2.3).sin() * 0.03 + talk * (time * 9.).sin() * 0.035;
        let turn_ = (time * 0.7).sin() * 0.13 + (time * 1.9).sin() * 0.04 * (1. + talk);
        self.put(Mesh::SkBody, &M::at(0., (time * 1.7).sin() * 0.015, 0.), W, 0.);
        let h = M::at(0., 0., 0.).ry(turn_).rx(nod).rz((time * 1.1).sin() * 0.05);
        self.put(Mesh::SkHead, &h, W, 0.);
        self.put(Mesh::SkJaw, &h.mv(0., -0.27, 0.02).rx(0.05 + talk * 0.3), W, 0.);
        let blink = if (time * 0.31).fract() < 0.035 || ((time + 1.3) * 0.17).fract() < 0.02 { 1. } else { 0. };
        let look_ = ((time * 0.45).sin() * 1.6).clamp(-1., 1.) * 0.035;
        for s in [-1f32, 1.] {
            self.put(Mesh::SkPupil, &h.mv(s * 0.235 + look_, 0.09, 0.59).ry(s * 0.1), W, 0.);
            self.put(Mesh::SkLid, &h.mv(s * 0.235, lerp(0.2, 0.11, blink), 0.5).sc(1., 1. + blink * 0.9, 1.05), W, 0.);
            let up = talk * 0.05 + if s > 0. { ((time * 0.9).sin().max(0.)) * 0.05 } else { 0. };
            self.put(Mesh::SkBrow, &h.mv(s * 0.25, 0.27 + up, 0.555).rz(s * -0.16).sc(s, 1., 1.), W, 0.);
        }
        self.flush();
        self.studio(v3(0.25, 0.12, 5.2), v3(0., -0.02, 0.), 0.54, asp, time);
    }
}
#[allow(dead_code)]
const _T: f32 = TAU;
