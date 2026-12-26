//! How the thirty builds of round three look, and the things that travel out of them.
use crate::arsenal2::{blimp, swing, HEADS};
use crate::data::*;
use crate::math::*;
use crate::mesh::Mesh::{self, *};
use crate::names::*;
use crate::sim::*;
use crate::mesh::col;
use crate::view::{pose, View, NO, W};
use std::f32::consts::{PI, TAU};

impl View {
    /// Three joints of tentacle, bent by `u` (0 waving, 1 flat against the ground in front).
    fn tentacle(&mut self, m: &M, time: f32, id: f32, u: f32, a: f32) {
        let w = (time * 1.7 + id).sin();
        let m1 = m.rx(-0.25 + 0.12 * w + u * 0.75).rz(0.1 * (time * 1.3 + id * 2.).cos());
        self.put(TentA, &m1.s1(1.25), W, a);
        let m2 = m1.mv(0., 1.02, 0.06).rx(-0.2 + 0.22 * (time * 1.7 + id - 0.8).sin() + u * 0.75);
        self.put(TentB, &m2.s1(1.25), W, a);
        let m3 = m2.mv(0., 0.9, 0.14).rx(-0.35 + 0.38 * (time * 1.7 + id - 1.6).sin() + u * 0.55);
        self.put(TentC, &m3.s1(1.25), W, a);
    }
    pub(crate) fn tower2(&mut self, t: &Tower, time: f32, a: f32, wave: bool, base: &M, turned: &M, st: T3, ready: f32) {
        let (shirt, kick, id) = (st.0, t.recoil.powi(2), t.id as f32 * 0.37);
        let busy = t.target != 0;
        let lit = a <= 1.;
        match t.kind {
            RESORTERA => {
                self.put(TResortera, turned, W, a);
                // Pulled back while it reloads, then it snaps forward.
                let z = if kick > 0.02 { lerp(-0.1, 0.55, kick) } else { lerp(-0.1, -0.95, smooth(0.25, 0.95, ready)) };
                let q = turned.mv(0., 1.78 - z.abs() * 0.12, z);
                if ready > 0.25 || kick > 0.02 { self.put(HResortera, &q, W, a); }
                let w = |x: f32, y: f32, z: f32| turned.p(v3(x, y, z));
                if lit { for s in [-1., 1.] { let (b, c) = (w(s * 0.555, 1.92, 0.), w(s * 0.12, 1.78 - z.abs() * 0.12, z)); self.part((b + c) * 0.5, 0.045, [0.35, 0.16, 0.08, 1.], (c - b) * 0.5, 2.); } }
            }
            CHANCLA => {
                self.put(TChancla, turned, W, a);
                let u = if t.cd > 0.35 && wave { smooth(0.7, 0.95, ready) } else { 1. };
                if u > 0.02 { self.put(HChancla, &turned.mv(0., 0.95 + (time * 1.9 + id).sin() * 0.05, 0.).ry(time * 0.9).rx(-0.5).s1(0.95 * u), W, a); }
            }
            GANSOS => self.put(TGansos, turned, W, a),
            LLANTAS => { self.put(TLlantas, turned, W, a); let u = smooth(0.4, 0.8, ready); if u > 0.02 { self.put(Tire, &turned.mv(0.45, 1.18, -0.2).s1(0.72 * u), W, a); } }
            CASTILLO => {
                self.put(TCastillo, turned, W, a);
                self.put(HCastillo, &turned.mv(0., 2.95, 0.12).rz(time * if busy { 4.5 } else { 1.1 }), W, a);
                if lit && busy { for k in 0..4 { let q = time * 4.5 + k as f32 * PI / 2.; let p = turned.p(v3(q.cos() * 0.6, 2.95 + q.sin() * 0.6, 0.15)); self.part(p, 0.22, [1., 0.75, 0.3, 0.7], v3(0., 0., 0.), 0.); } }
            }
            RANA => {
                self.put(TRana, base, W, a);
                let hop = kick * 0.10;
                self.put(HRana, &base.mv(0., 0.50 + hop, 0.).ry(t.yaw).sc(1., 1. + 0.03 * (time * 2.6 + id).sin() - kick * 0.12, 1.).s1(0.95), W, a);
            }
            MELAZA => { self.put(TMelaza, turned, W, a); if lit { self.part(v3(t.p.x, 0.045, t.p.z), TOWERS[MELAZA].range * [1., 1.08, 1.16, 1.24][t.lvl], [0.12, 0.05, 0.015, 0.30], v3(0., 0., 0.), 11.); } }
            COBRAS => {
                self.put(TCobras, turned, W, a);
                for (i, (x, z, h, s)) in [(0., -0.12, 0.5, 1.15), (-0.52, 0.22, 0.32, 0.9), (0.52, 0.22, 0.32, 0.9)].iter().enumerate() {
                    let hit = if t.man == i { kick } else { 0. };
                    let q = time * 1.6 + i as f32 * 2.1 + id;
                    self.put(Cobra, &turned.mv(*x, *h - 0.05, *z).rz(q.sin() * 0.12).ry((q * 0.7).sin() * 0.3).rx(hit * 1.1 + 0.05).s1(*s * 0.95), W, a);
                }
            }
            PISTOLERO => {
                self.put(TSaloon, turned, W, a);
                let p = if busy && t.recoil > 0. { pose(A_FIRE, 1. - t.recoil) } else { pose(A_AIM, time * 0.35 + id) };
                self.person(&turned.mv(0., 0.14, 0.05).s1(1.12), CrewA, Some(HatCowboy), Some(if t.lvl == 3 { GunGold } else { GunShotgun }), shirt, col(0x2a1a14), a, p);
            }
            CAMPANA => {
                self.put(TCampana, turned, W, a);
                let sw = (1. - ready) * if t.cd > 0. && wave { 1. } else { 0. };
                self.put(HCampana, &turned.mv(0., 1.94, 0.).rx((time * 6.5).sin() * 0.7 * sw * sw + (time * 0.9 + id).sin() * 0.03), W, a);
            }
            SOLAR => {
                self.put(TSolar, base, W, a);
                self.put(HSolar, &base.mv(0., 1.08, 0.).ry(t.yaw).rx(if busy { 0.08 } else { -0.35 + (time * 0.5 + id).sin() * 0.06 }), W, a);
                if lit && busy { let f = v3(t.yaw.sin(), 0., t.yaw.cos()); self.part(t.p + f * 0.85 + v3(0., 1.7, 0.), 0.25 + t.spin * 0.5, [1., 0.85, 0.4, 0.5 + t.spin * 0.4], v3(0., 0., 0.), 0.); }
            }
            LUCHADOR => {
                self.put(TRing, &base.ry(t.yaw), W, a);
                // Gone while he is in the air.
                let away = busy && t.cd > 0. && ready < (0.7 / TOWERS[LUCHADOR].every);
                if !away {
                    let hype = !busy;
                    self.person(&turned.mv(0., 0.40, 0.).s1(1.28), CrewB, Some(HatMask), NO, [col(0xd8a070), col(0xe0a878), col(0xe8b080), col(0xf0b030)][t.lvl], [col(0xd02a3a), col(0x2a50c8), col(0x18a078), col(0xf0b030)][t.lvl], a, if hype { pose(A_CHEER, time * 0.8 + id) } else { pose(A_GUNS, time * 0.8) });
                }
            }
            CHUPA => self.put(TChupa, turned, W, a),
            AGUILAS => self.put(TAguilas, turned, W, a),
            NITRO => { self.put(TNitro, base, W, a); self.put(HNitro, &base.mv(0.05, 0.98, 0.05).ry(t.yaw), W, a); }
            BOLA => {
                self.put(TBola, base, W, a);
                let y = if wave { t.spin } else { t.yaw };
                let r = if t.branch == 2 { 1.12 } else { 1. };
                let h = base.mv(0., 0.73, 0.).ry(y);
                self.put(HBola, &h.sc(1., 1., r), W, a);
                // Swung outward by its own speed.
                let out = if wave { 0.75 } else { (time * 1.2).sin() * 0.05 };
                self.put(BolaBall, &h.mv(0.12, 1.87, 1.77 * r).rx(-out).s1(if t.branch == 1 { 1.35 } else { 1. }), W, a);
            }
            TRUCK => { self.put(TGarage, turned, W, a); let u = if wave { smooth(0.35, 0.75, ready) } else { 1. }; if u > 0.02 { self.put(MonsterTruck, &turned.mv(0., 0.06, -0.1).s1(0.72 * u), W, a); } }
            VOLCAN => { self.put(TVolcan, &base.sc(1. + kick * 0.03, 1. - kick * 0.05, 1. + kick * 0.03), W, a); if lit { self.part(t.p + v3(0., 1.7, 0.), 0.7 + kick * 0.8 + (time * 3. + id).sin() * 0.06, [1., 0.4, 0.1, 0.55], v3(0., 0., 0.), 0.); } }
            DIRIGIBLE => {
                self.put(TDirigible, base, W, a);
                let g = blimp(t.p, time, t.id as f32);
                let g = if a > 1. || !lit { t.p + v3(0., 4., 0.) } else { g };
                self.put(Blimp, &M::at(g.x, g.y, g.z).ry(t.yaw).rz((time * 0.7 + id).sin() * 0.04).s1(1.1), W, a);
                if lit { let (b, c) = (t.p + v3(0., 2.2, 0.), g + v3(0., -1.1, 0.)); self.part((b + c) * 0.5, 0.025, [0.5, 0.4, 0.28, 1.], (c - b) * 0.5, 2.); }
            }
            TORNADO => { self.put(TTornado, turned, W, a); if lit { let u = smooth(0.3, 1., ready); self.put(Twister, &base.mv(0., 0.6, 0.).ry(-time * 7.).sc(0.42 * u, 0.42 * u, 0.42 * u), W, a); } }
            AZUCAR => {
                self.put(TCalavera, turned, W, a);
                let b = base.mv(0., 1.36 + (time * 1.4 + id).sin() * 0.05, 0.).ry(t.yaw).rx(-kick * 0.15).s1(1.02);
                self.put(HCalavera, &b, W, a);
                self.put(HMandibula, &b.mv(0., -0.30, 0.10).rx(0.08 + kick * 0.6 + if busy { 0. } else { (time * 7.).sin().max(0.) * 0.05 }), W, a);
            }
            TREN => { self.put(TTren, turned, W, a); let u = if wave { smooth(0.45, 0.85, ready) } else { 1. }; if u > 0.02 { self.put(Tren, &turned.mv(0., 0.12, 0.05).s1(0.80 * u), W, a); } }
            PULPO => {
                self.put(TPulpo, &base.ry(t.yaw), W, a);
                for i in 0..6 {
                    let q = i as f32 / 6. * TAU + 0.52;
                    let hit = if busy && t.man == i % 3 && q.cos() > -0.6 { kick } else { 0. };
                    self.tentacle(&base.mv(q.sin() * 1.12, -0.05, q.cos() * 1.12).ry(if busy && hit > 0. { t.yaw } else { q }), time, id + i as f32 * 1.7, hit, a);
                }
            }
            CUERNO => {
                self.put(TCuerno, base, W, a);
                let j = if t.recoil > 0. { (time * 80.).sin() * 0.012 } else { 0. };
                self.put(HCuerno, &base.mv(0., 1.72 + j + if busy { 0. } else { (time * 1.2 + id).sin() * 0.05 }, 0.).ry(t.yaw).rx(if busy { 0.05 } else { -0.12 }).mv(0., 0., -kick * 0.12 - 0.15).s1(1.15), W, a);
            }
            TIEMPO => {
                self.put(TTiempo, turned, W, a);
                let turn_ = if wave && t.cd > 0. && ready < 0.18 { (ready / 0.18) * TAU * 2. } else { (time * 0.15) % TAU };
                self.put(HTiempo, &turned.mv(0., 2.12, 0.).rz(turn_).s1(0.92), W, a);
                if lit { let f = v3(t.yaw.sin(), 0., t.yaw.cos()); self.part(t.p + f * 0.35 + v3(0., 2.12, 0.), 0.7 + ready * 0.5, [0.3, 1., 0.9, 0.15 + ready * 0.3], v3(0., 0., 0.), 0.); }
            }
            PARCA => {
                self.put(TParca, base, W, a);
                let bob = (time * 1.1 + id).sin() * 0.09;
                let u = if busy { smooth(0., 0.38, swing(t.cd, st.1)) } else { 1. };
                let b = base.mv(0., 0.62 + bob, 0.).ry(t.yaw + if u < 1. { u * TAU } else { 0. });
                self.put(HParca, &b.sc(1. + 0.02 * (time * 2.).sin(), 1., 1.), W, a);
                self.put(Guadana, &b.mv(-0.72, 1.90, 0.88).rz(0.30 - if u < 1. { 1.3 * (u * PI).sin() } else { 0. }).ry(if u < 1. { -0.5 } else { 0. }), W, a);
                if lit { self.part(t.p + v3(0., 0.6, 0.), 2.4, [0.15, 0.9, 0.6, 0.28 + 0.06 * (time * 3.).sin()], v3(0., 0., 0.), 0.); for k in 0..5 { let q = time * 0.8 + k as f32 * 1.257; self.part(t.p + v3(q.cos() * 1.5, 0.6 + (q * 1.7).sin() * 0.4 + k as f32 * 0.35, q.sin() * 1.5), 0.13, [0.35, 1., 0.75, 0.9], v3(0., 0., 0.), 0.); } }
            }
            CERBERO => {
                let b = base.ry(t.yaw).s1(1.18);
                self.put(TCerbero, &b, W, a);
                for (i, (x, y, z)) in HEADS.iter().enumerate() {
                    let q = time * 1.9 + i as f32 * 2.1 + id;
                    let shake = if busy { (time * 26. + i as f32).sin() * 0.03 } else { 0. };
                    self.put(HCerbero, &b.mv(*x, *y - 0.12, *z).ry((i as f32 - 1.) * if busy { 0.28 } else { 0.55 } + q.sin() * if busy { 0.08 } else { 0.25 } + shake).rx(if busy { 0.05 } else { (q * 0.8).cos() * 0.12 }), W, a);
                    if lit { let p = b.p(v3(*x, *y + 0.3, z + 0.85)); self.part(p, 0.34 + (q * 5.).sin() * 0.05, [1., 0.4, 0.08, 0.5], v3(0., 0., 0.), 0.); }
                }
            }
            PUERTA => {
                self.put(TPuerta, turned, W, a);
                let u = 1. + kick * 0.12;
                self.put(HPuerta, &turned.mv(0., 2.05, 0.).rz(time * -2.2).s1(u), W, a);
                if lit { self.part(t.p + v3(0., 2.05, 0.), 2.2 + kick, [0.6, 0.2, 1., 0.35], v3(0., 0., 0.), 0.); for k in 0..6 { let q = (time * 0.5 + k as f32 / 6.).fract(); let w = k as f32 * 2.4 + time * 2.; let r = 2.6 * (1. - q); let p = turned.p(v3(w.cos() * r, 2.05 + w.sin() * r, 0.7 * (1. - q))); self.part(p, 0.12 * q + 0.03, [0.85, 0.5, 1., 1. - q * 0.3], v3(0., 0., 0.), 0.); } }
            }
            TITAN => {
                self.put(TTitan, turned, W, a);
                let sway = (time * 1.3 + id).sin();
                let b = base.mv(0., 2.08 + sway * 0.03, 0.).ry(t.yaw).rz(sway * 0.015);
                self.put(HTitan, &b, W, a);
                for s in [-1f32, 1.] { self.put(ArmTitan, &b.mv(s * 1.13, 0.90, 0.02 - if busy { ((time * 45. + s).sin() * 0.03).abs() } else { 0. }).rx(if busy { 0.10 } else { 0.45 + sway * 0.05 }).rz(if busy { time * 22. * s } else { 0. } * 0.), W, a); }
                if lit { let p = b.p(v3(0., 0.88, 0.62)); self.part(p, 0.4 + 0.05 * (time * 5.).sin(), [1., 0.6, 0.15, 0.6], v3(0., 0., 0.), 0.); }
            }
            SOLNEGRO => {
                self.put(TSolNegro, base, W, a);
                let b = base.mv(0., 2.35 + (time * 0.9 + id).sin() * 0.06, 0.);
                self.put(HSolNegro, &b.rx(0.35).ry(time * 1.5).s1(1. + kick * 0.5), W, a);
                self.put(AnilloNegro, &b.rz(0.6).ry(time * 0.7).s1(0.66), W, a);
                self.put(AnilloNegro, &b.rx(1.1).rz(-0.4).ry(-time * 0.9).s1(0.80), W, a);
                if lit { self.part(b.p(v3(0., 0., 0.)), 1.5 + kick * 1.6, [1., 0.42, 0.10, 0.20 + kick * 0.15], v3(0., 0., 0.), 0.); }
            }
            _ => {}
        }
    }
    /// Geese, the chupacabra and eagles.
    pub(crate) fn pet2(&mut self, kind: usize, q: &Pet, k: usize, time: f32, a: f32) {
        let m = M::at(q.p.x, q.p.y, q.p.z).ry(q.yaw);
        let sp = q.v.len();
        match kind {
            GANSOS => {
                let ph = q.phase * 6. + k as f32;
                let run = (sp * 0.4).min(1.);
                self.put(Goose, &m.mv(0., 0.02 + ph.sin().abs() * 0.05 * run, 0.).rz(ph.sin() * 0.12 * run).rx(run * 0.12 + if q.cd > 0.25 { 0.35 } else { 0. }).s1(1.05), W, a);
                for s in [-1f32, 1.] { self.put(GooseLeg, &m.mv(s * 0.075, 0.28, 0.02).rx((ph + if s > 0. { PI } else { 0. }).sin() * 0.7 * run).s1(1.05), W, a); }
            }
            CHUPA => self.beast(&m.s1(1.2), Chupa, ChupaLeg, [(-0.11, 0.24), (0.11, 0.24), (-0.11, -0.38), (0.11, -0.38)], 0.54, q.phase * 3., (sp * 0.25).min(1.), 1., a),
            _ => {
                let f = v3(q.yaw.sin(), 0., q.yaw.cos());
                let b = m.rx((-q.v.y * 0.10).clamp(-0.7, 0.9) + q.v.dot(f) * 0.02).s1(1.15);
                self.put(Eagle, &b, W, a);
                let dive = q.v.y < -2.;
                let w = if dive { 0.75 } else { (time * (5. + sp * 0.5) + k as f32 * 1.7).sin() * 0.55 };
                for s in [-1f32, 1.] { self.put(EagleWing, &b.mv(s * 0.09, 0.05, 0.02).rz(s * w).ry(if dive { -s * 0.7 } else { 0. }).sc(s, 1., 1.), W, a); }
            }
        }
    }
    pub(crate) fn roam(&mut self, r: &Roam, time: f32) {
        let m = M::at(r.p.x, r.p.y, r.p.z).ry(r.yaw);
        let end = (r.t * 3.).min(1.);
        match r.kind {
            CHANCLA => self.put(HChancla, &m.rx(0.35).ry(time * 21.).s1(if r.big { 1.5 } else { 1.15 }), W, 0.),
            LLANTAS => { let s = if r.big { 1.6 } else { 1.1 } * end; self.put(Tire, &m.mv(0., 0.52 * s + (r.s * 1.9).sin().abs() * 0.16, 0.).rz((r.s * 1.3).sin() * 0.08).rx(-r.s / (0.52 * s.max(0.2))).s1(s), W, 0.); }
            TRUCK => self.put(MonsterTruck, &m.mv(0., (r.s * 2.1).sin().abs() * 0.16, 0.).rx((r.s * 1.7).sin() * 0.06).rz((r.s * 1.1).sin() * 0.05).s1(1.12 * end), W, 0.),
            TORNADO => { let s = r.r / 1.7 * end * ((r.max - r.t) * 2.).min(1.); self.put(Twister, &m.mv((time * 3.).sin() * 0.15, 0., (time * 2.3).cos() * 0.15).rz((time * 2.1).sin() * 0.08).ry(-time * 9.).sc(s, s.max(0.05) * 1.05, s), W, 0.); }
            _ => {
                let s = if r.big { 1.45 } else { 1.2 } * end;
                self.put(Tren, &m.mv(0., 0.03 * (time * 40.).sin(), 0.).s1(s), W, 0.);
                self.part(r.p + v3(0., 1.2, 0.), 2.6, [0.2, 1., 0.8, 0.22], v3(0., 0., 0.), 0.);
            }
        }
    }
    /// The wrestler in the middle of his jump.
    pub(crate) fn flying(&mut self, m: &M, t: f32, big: bool) { self.person(&m.mv(0., 0.3, 0.).rx(1.35 + t * 2.).mv(0., -0.8, 0.).s1(1.3), CrewB, Some(HatMask), NO, col(0xe0a878), if big { col(0xf0b030) } else { col(0xd02a3a) }, 0., pose(A_CHEER, t)); }
    /// Camera distance and height for the icon.
    pub(crate) fn icon2(kind: usize) -> (f32, f32) {
        match kind {
            RESORTERA => (7.6, 1.05), CHANCLA => (6.6, 0.75), CASTILLO => (10., 1.75), CAMPANA => (9.4, 1.55), RANA | MELAZA | COBRAS => (6.6, 0.65), PISTOLERO => (8., 1.), SOLAR | LUCHADOR => (8.2, 1.),
            AGUILAS => (9.6, 1.5), BOLA => (10.4, 1.1), TRUCK => (8., 1.), VOLCAN => (8.4, 0.85), DIRIGIBLE => (18., 3.1), TORNADO => (8.8, 1.2), AZUCAR => (8.4, 1.05), TREN => (10., 1.5), PULPO => (10., 1.1), CUERNO => (10.6, 1.15), TIEMPO => (10.4, 1.4),
            PARCA => (18., 2.45), CERBERO => (12.6, 1.4), PUERTA => (15.8, 2.35), TITAN => (14.4, 2.0), SOLNEGRO => (13.6, 1.75), _ => (7.4, 0.8),
        }
    }
}
/// Clothes for this level, and seconds between two shots.
pub type T3 = ([f32; 3], f32);
#[allow(dead_code)]
const _M: Option<Mesh> = None;
