//! Round three: what the thirty newer builds do, and the things that leave them and travel down the road.
use crate::data::*;
use crate::math::*;
use crate::sim::*;
use std::f32::consts::{PI, TAU};

const GREEN: [f32; 4] = [0.25, 1., 0.7, 1.];
const VIOLET: [f32; 4] = [0.75, 0.3, 1., 1.];
/// Most travelling things at once, so a very long game stays light.
const MAX_ROAMS: usize = 48;

/// Where La Parca's scythe is during a swing: 0 at rest, 1 all the way round.
pub fn swing(cd: f32, every: f32) -> f32 { (1. - (cd / every.max(0.01))).clamp(0., 1.) }
/// The blimp hangs here, above and beside its mast.
pub fn blimp(p: V3, time: f32, id: f32) -> V3 { p + v3((time * 0.23 + id).sin() * 1.1, 4.7 + (time * 0.8 + id).sin() * 0.14, (time * 0.19 + id * 2.).cos() * 0.9) }
pub const HEADS: [(f32, f32, f32); 3] = [(-0.62, 1.62, 0.62), (0., 1.95, 0.72), (0.62, 1.62, 0.62)];

impl Game {
    fn glow(&mut self, p: V3, v: V3, c: [f32; 4], size: f32, life: f32) { self.fx.push(Fx { p, v, c, size, grow: size * 0.6, life, max: life, grav: 0., drag: 1., kind: 0, rot: 0. }); }
    /// A flat ring of light that runs outward over the ground.
    fn halo(&mut self, p: V3, r: f32, c: [f32; 4], n: usize, life: f32) {
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            self.fx.push(Fx { p: p + v3(a.cos() * 0.6, 0.45, a.sin() * 0.6), v: v3(a.cos(), 0., a.sin()) * (r / life), c, size: 0.16, grow: 0.3, life, max: life, grav: 0., drag: 0., kind: 2, rot: 0. });
        }
    }
    fn close(&self, p: V3, r: f32, air: bool) -> Vec<usize> {
        (0..self.enemies.len()).filter(|&n| { let e = &self.enemies[n]; let k = &ENEMIES[e.kind]; e.hp > 0. && !e.taken && (air || !k.air) && e.p.flat(p) < r + k.radius * 0.5 }).collect()
    }
    /// The nearest road, and how far along it this spot is.
    fn road_at(&self, p: V3) -> (usize, f32) {
        let mut b = (1e9, 0., 0);
        for (k, q) in self.map.paths.iter().enumerate() { let n = q.nearest(p); if n.0 < b.0 { b = (n.0, n.1, k); } }
        (b.2, b.1)
    }
    /// Builds that work by themselves instead of aiming at one target.
    pub(crate) fn power_build(&mut self, i: usize, kind: usize, br: usize, st: Stat, dt: f32) {
        let (p, id, lvl, cd) = { let t = &self.towers[i]; (t.p, t.id, t.lvl, t.cd) };
        let wave = self.phase == Phase::Wave;
        match kind {
            MELAZA => {
                let near = self.close(p, st.range, false);
                let slow = [0.5, 0.56, 0.62, if br == 2 { 0.84 } else { 0.68 }][lvl];
                for &n in &near { let e = &mut self.enemies[n]; e.slow = e.slow.max(slow); }
                if cd > 0. { return; }
                self.towers[i].cd = st.every;
                if near.is_empty() { return; }
                self.towers[i].recoil = 1.;
                self.ev(Ev::Splat, p, 0.25);
                for n in near {
                    self.hurt(n, st.dmg, if br == 1 { Dt::Fire } else { Dt::Pierce }, id);
                    let q = self.enemies[n].p;
                    self.fx.push(Fx { p: q + v3(0., 0.12, 0.), v: v3(0., 0.5, 0.), c: [0.16, 0.07, 0.02, 0.8], size: 0.24, grow: 0.3, life: 0.6, max: 0.6, grav: 1., drag: 0., kind: 1, rot: q.x });
                    if br == 1 { self.ignite(n, st.dmg * 0.8, 2.); }
                }
            }
            COBRAS => {
                if cd > 0. { return; }
                let mut l = self.close(p, st.range, false);
                if l.is_empty() { self.towers[i].target = 0; return; }
                l.sort_by(|&a, &b| self.enemies[a].poison_t.total_cmp(&self.enemies[b].poison_t));
                let q = self.enemies[l[0]].p;
                let t = &mut self.towers[i];
                (t.cd, t.recoil, t.target, t.man) = (st.every, 1., self.enemies[l[0]].id, (t.man + 1) % 3);
                t.yaw = (q.x - p.x).atan2(q.z - p.z);
                for &n in l.iter().take(3) {
                    let e = &mut self.enemies[n];
                    e.poison = e.poison.max(st.dmg * if br == 1 { 1.5 } else { 0.9 });
                    e.poison_t = 3.5;
                    e.lift_src = id;
                    let q = e.p;
                    self.glow(q + v3(0., 0.6, 0.), v3(0., 0.6, 0.), [0.4, 1., 0.2, 0.8], 0.18, 0.4);
                    self.hurt(n, st.dmg, Dt::Pierce, id);
                }
                self.ev(Ev::Slash, q, 0.7);
            }
            CAMPANA => {
                if cd > 0. { return; }
                let l = self.close(p, st.range, true);
                if l.is_empty() { return; }
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                self.towers[i].spin = 1.;
                self.ev(Ev::Bell, p, 1.);
                self.halo(p, st.range, [1., 0.8, 0.35, 0.8], 40, 0.55);
                self.halo(p + v3(0., 1.4, 0.), st.range * 0.8, [1., 0.9, 0.6, 0.5], 30, 0.7);
                let hold = 1.15 + lvl as f32 * 0.22 + if br == 1 { 1.1 } else { 0. };
                for n in l {
                    let k = &ENEMIES[self.enemies[n].kind];
                    let e = &mut self.enemies[n];
                    if k.air || k.boss { e.slow = e.slow.max(0.9); } else { e.stun = e.stun.max(hold); }
                    self.hurt(n, st.dmg, Dt::Pierce, id);
                }
            }
            BOLA => {
                // The ball goes round all the time; whoever it passes over gets hit once a lap.
                let a0 = self.towers[i].spin;
                let step = dt / st.every * TAU;
                self.towers[i].spin = (a0 + step) % TAU;
                let l = self.close(p, st.range, false);
                let r = st.range * 0.72;
                for n in l {
                    let e = &self.enemies[n];
                    let d = e.p - p;
                    if d.flat(v3(0., 0., 0.)) < r - 2.4 { continue; }
                    let a = (d.x.atan2(d.z) - a0).rem_euclid(TAU);
                    if a >= step.min(TAU) { continue; }
                    let q = e.p;
                    self.hurt(n, st.dmg, Dt::Blast, id);
                    self.knock(n, 1.5);
                    if !ENEMIES[self.enemies[n].kind].boss { self.enemies[n].stun = self.enemies[n].stun.max(0.35); }
                    self.ev(Ev::Bonk, q, 1.2);
                    self.puff(q, 5, 0.8, [0.75, 0.7, 0.6, 0.6]);
                    self.shake = (self.shake + 0.04).min(0.6);
                }
            }
            LLANTAS | TRUCK | TORNADO => {
                if cd > 0. || !wave || self.roams.len() >= MAX_ROAMS || !self.enemies.iter().any(|e| e.hp > 0. && !ENEMIES[e.kind].air) { return; }
                let (path, s) = self.road_at(p);
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                for k in 0..if br == 2 { 2 } else { 1 } {
                    let (sp, t, r) = match kind { LLANTAS => (8.5, if br == 1 { 5.4 } else { 3.4 }, 0.85), TRUCK => (if br == 1 { 11.5 } else { 8.5 }, 5.2, 1.6), _ => (2.5, 6.8, st.splash * if br == 1 { 1.4 } else { 1. }) };
                    self.roams.push(Roam { kind, path, s: s + 1.5 - k as f32 * if kind == TORNADO { 5. } else { 2.8 }, p, yaw: self.towers[i].yaw, sp, t, max: t, r, dmg: st.dmg, src: id, tick: 0., hit: vec![], from: p, dir: v3(0., 0., 0.), big: br == 1 });
                }
                self.ev(match kind { TRUCK => Ev::Roar, TORNADO => Ev::Plane, _ => Ev::Thump }, p, 1.);
                self.puff(p, 12, 1.2, [0.55, 0.5, 0.45, 0.5]);
            }
            TREN => {
                if cd > 0. || !wave || self.roams.len() >= MAX_ROAMS { return; }
                // Take the road where most of them are.
                let mut n = vec![0.; self.map.paths.len()];
                for e in &self.enemies { if e.hp > 0. && !ENEMIES[e.kind].air { n[e.path] += e.hp; } }
                let Some(path) = (0..n.len()).max_by(|&a, &b| n[a].total_cmp(&n[b])) else { return };
                if n[path] <= 0. { return; }
                let s = self.map.paths[path].len - 1.;
                let q = self.map.paths[path].at(s).0;
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                self.roams.push(Roam { kind, path, s, p: q, yaw: 0., sp: 15., t: 14., max: 14., r: 1.9, dmg: st.dmg, src: id, tick: 0., hit: vec![], from: p, dir: v3(0., 0., 0.), big: br == 2 });
                self.ev(Ev::Whistle, p, 1.);
                self.puff(p + v3(0., 1., 0.), 20, 1.6, [0.4, 0.95, 0.85, 0.5]);
            }
            TIEMPO => {
                if cd > 0. || !wave { return; }
                let l: Vec<usize> = (0..self.enemies.len()).filter(|&n| self.enemies[n].hp > 0. && self.enemies[n].s > self.map.door()).collect();
                if l.len() < 3 && !l.iter().any(|&n| ENEMIES[self.enemies[n].kind].boss) { return; }
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                self.halt = self.halt.max(2.7 + lvl as f32 * 0.3 + if br == 1 { 2. } else { 0. });
                self.ev(Ev::Clock, p, 1.);
                self.halo(p + v3(0., 1.6, 0.), 34., [0.35, 1., 0.95, 0.9], 90, 0.9);
                self.lights.push(Light { p: p + v3(0., 2.5, 0.), c: [2., 9., 8.], r: 26., t: 0.7, max: 0.7 });
                for n in l {
                    let q = Self::aim_p(&self.enemies[n]);
                    self.glow(q, v3(0., 0.3, 0.), [0.4, 1., 0.95, 0.9], 0.5, 0.8);
                    self.hurt(n, st.dmg, Dt::Pierce, id);
                }
            }
            PARCA => {
                if cd > 0. { return; }
                let l = self.close(p, st.range, true);
                if l.is_empty() { self.towers[i].target = 0; return; }
                let first = l.iter().copied().max_by(|&a, &b| self.enemies[a].s.total_cmp(&self.enemies[b].s)).unwrap_or(l[0]);
                let q = self.enemies[first].p;
                let t = &mut self.towers[i];
                (t.cd, t.recoil, t.target) = (st.every, 1., self.enemies[first].id);
                t.yaw = (q.x - p.x).atan2(q.z - p.z);
                self.ev(Ev::Reap, p, 1.);
                self.shake = (self.shake + 0.1).min(0.8);
                // The blade's track, all the way round.
                for ring in 0..3 {
                    let r = st.range * (0.45 + 0.26 * ring as f32);
                    let mut a = p + v3(0., 1.1, r);
                    for k in 1..=26 { let b = k as f32 / 26. * TAU; let q = p + v3(b.sin() * r, 1.1 + (b * 2.).sin() * 0.25, b.cos() * r); self.still(a, q, [0.25, 1., 0.7, 0.8 - ring as f32 * 0.2], 0.16 - ring as f32 * 0.03, 0.22 + k as f32 * 0.008); a = q; }
                }
                let line = if br == 2 { 0.85 } else { 0.45 };
                for n in l {
                    let e = &self.enemies[n];
                    let boss = ENEMIES[e.kind].boss;
                    let gone = !boss && e.hp - st.dmg < e.max * line;
                    let (q, d) = (Self::aim_p(e), if gone { e.hp * 9. } else if boss { st.dmg * 2.4 } else { st.dmg });
                    if gone {
                        // The soul leaves upward.
                        for k in 0..3 { let v = v3(self.rng.r(-0.3, 0.3), 1.8 + k as f32 * 0.7, self.rng.r(-0.3, 0.3)); self.glow(q, v, GREEN, 0.34 - k as f32 * 0.07, 1.1); }
                    }
                    self.hurt(n, d, Dt::Pierce, id);
                }
            }
            CERBERO => {
                let l = self.close(p, st.range, true);
                if l.is_empty() { self.towers[i].target = 0; return; }
                let mut l = l;
                l.sort_by(|&a, &b| self.enemies[b].s.total_cmp(&self.enemies[a].s));
                let q = self.enemies[l[0]].p;
                self.towers[i].target = self.enemies[l[0]].id;
                let want = (q.x - p.x).atan2(q.z - p.z);
                self.towers[i].yaw = turn(self.towers[i].yaw, want, dt * 5.);
                if cd > 0. { return; }
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                let yaw = self.towers[i].yaw;
                let (f, s) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
                let blue = br == 1;
                for (h, o) in HEADS.iter().enumerate() {
                    let n = l[(h * l.len() / 3).min(l.len() - 1)];
                    let a = p + s * o.0 + f * (o.2 + 1.1) + v3(0., o.1 + 0.35, 0.);
                    let b = Self::aim_p(&self.enemies[n]);
                    let d = b - a;
                    for _ in 0..2 {
                        let j = v3(self.rng.r(-1.1, 1.1), self.rng.r(-0.5, 0.9), self.rng.r(-1.1, 1.1));
                        self.fx.push(Fx { p: a, v: d * 2.1 + j, c: if blue { [0.25, 0.5, 1., 0.9] } else { [1., 0.45, 0.06, 0.9] }, size: 0.32, grow: 3.4, life: 0.46, max: 0.46, grav: 0., drag: 0.3, kind: 0, rot: 0. });
                    }
                    // Everybody standing in this head's fire.
                    let to = d.norm();
                    let far = d.len();
                    for m in l.clone() {
                        let q = Self::aim_p(&self.enemies[m]) - a;
                        let along = q.dot(to);
                        if along < -0.5 || along > far + 2.5 || (q - to * along).len() > 0.9 + along.max(0.) * 0.13 { continue; }
                        if blue { self.enemies[m].melt = 2.; }
                        self.hurt(m, st.dmg, if blue { Dt::Pierce } else { Dt::Fire }, id);
                        self.ignite(m, st.dmg * 2., 3.);
                    }
                    self.lights.push(Light { p: a + to * (far * 0.5), c: if blue { [1., 2., 7.] } else { [7., 3., 0.7] }, r: 9., t: 0.12, max: 0.12 });
                }
                self.ev(Ev::Flame, p, 1.4);
                if self.towers[i].cd2 <= 0. { self.towers[i].cd2 = 7.; self.ev(Ev::Roar, p, 0.7); }
            }
            PUERTA => {
                if cd > 0. { return; }
                let mut l = self.close(p, st.range, true);
                l.retain(|&n| self.enemies[n].lift <= 0.);
                if l.is_empty() { self.towers[i].target = 0; return; }
                l.sort_by(|&a, &b| self.enemies[b].hp.total_cmp(&self.enemies[a].hp));
                let q = self.enemies[l[0]].p;
                let t = &mut self.towers[i];
                (t.cd, t.recoil, t.target) = (st.every, 1., self.enemies[l[0]].id);
                t.yaw = (q.x - p.x).atan2(q.z - p.z);
                let gate = p + v3(0., 2.05, 0.);
                for &n in l.iter().take(if br == 1 { 2 } else { 1 }) {
                    let k = &ENEMIES[self.enemies[n].kind];
                    let b = Self::aim_p(&self.enemies[n]);
                    self.bolt(gate, b, VIOLET, 0.14);
                    self.still(gate, b, [0.9, 0.7, 1., 1.], 0.06, 0.3);
                    if k.boss { self.enemies[n].slow = 0.9; self.hurt(n, st.dmg, Dt::Pierce, id); }
                    else if k.air { self.hurt(n, st.dmg * 2., Dt::Pierce, id); }
                    else { self.grab(n, 0.85, 0., id, true); }
                    for j in 0..9 { let u = j as f32 / 9.; self.glow(b + (gate - b) * u, (gate - b) * 0.9, [0.7, 0.25, 1., 0.8], 0.22, 0.6); }
                }
                self.ev(Ev::Void, p, 0.7);
            }
            _ => {
                // Sol Negro: it grinds everybody in reach, and every few seconds it bursts.
                let star = p + v3(0., 2.35, 0.);
                let l = self.close(p, st.range, true);
                if l.is_empty() { self.towers[i].target = 0; return; }
                self.towers[i].target = self.enemies[l[0]].id;
                for &n in &l { self.enemies[n].slow = self.enemies[n].slow.max(0.82); }
                if self.rng.f() < 0.8 {
                    let q = Self::aim_p(&self.enemies[l[self.rng.i(l.len())]]);
                    let side = v3(q.z - star.z, 0.6, star.x - q.x) * 0.5;
                    self.fx.push(Fx { p: q, v: (star - q) * 1.3 + side, c: [1., 0.55, 0.15, 0.9], size: 0.12, grow: -0.05, life: 0.7, max: 0.7, grav: 0., drag: 0., kind: 2, rot: 0. });
                }
                if cd <= 0. {
                    self.towers[i].cd = st.every;
                    for &n in &l { self.hurt(n, st.dmg * if ENEMIES[self.enemies[n].kind].boss { 1.8 } else { 1. }, Dt::Pierce, id); }
                }
                if self.towers[i].cd2 <= 0. {
                    self.towers[i].cd2 = 6.;
                    self.towers[i].recoil = 1.;
                    self.ev(Ev::Void, p, 1.6);
                    self.shake = (self.shake + 0.45).min(1.);
                    self.halo(star, st.range, [1., 0.6, 0.2, 1.], 70, 0.45);
                    self.lights.push(Light { p: star, c: [12., 6., 2.], r: 22., t: 0.5, max: 0.5 });
                    self.fx.push(Fx { p: star, v: v3(0., 0., 0.), c: [1., 0.8, 0.5, 1.], size: 2., grow: 26., life: 0.22, max: 0.22, grav: 0., drag: 0., kind: 0, rot: 0. });
                    self.blast(p, st.splash + 2., st.dmg * 26., id, true, true, Dt::Pierce);
                    for n in l { self.knock(n, 2.5); }
                }
            }
        }
    }
    /// Builds of round three that aim at somebody.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fire_card2(&mut self, i: usize, kind: usize, br: usize, id: u32, k: usize, st: Stat, p: V3, f: V3, s: V3, man: usize, ep: V3, ev: V3, eh: V3, tid: u32) {
        let up = |y: f32| v3(0., y, 0.);
        let far = ep.flat(p);
        match kind {
            RESORTERA => {
                for n in 0..if br == 2 { 2 } else { 1 } {
                    let o = if n == 0 { up(0.) } else { s * self.rng.r(-1.2, 1.2) + f * 0.9 };
                    let t = 0.55 + far * 0.035 + n as f32 * 0.12;
                    self.lob(Sk::Melon, p + up(1.75) - f * 0.3, v3(ep.x, 0., ep.z) + o + ev * (t * 0.9), t, st.dmg, st.splash, id, br == 1, 0.);
                }
                self.ev(Ev::Thump, p, 0.5);
            }
            CHANCLA => {
                if self.roams.len() >= MAX_ROAMS { return; }
                for n in 0..if br == 2 { 2 } else { 1 } {
                    let a = f.x.atan2(f.z) + n as f32 * 0.22 - if br == 2 { 0.11 } else { 0. };
                    let t = 1.15 + n as f32 * 0.12;
                    self.roams.push(Roam { kind, path: 0, s: 0., p: p + up(1.), yaw: 0., sp: st.range * 1.1, t, max: t, r: 0.95, dmg: st.dmg, src: id, tick: 0., hit: vec![], from: p + up(0.85), dir: v3(a.sin(), 0., a.cos()), big: br == 1 });
                }
                self.ev(Ev::Slash, p, 1.);
            }
            CASTILLO => {
                for n in 0..if br == 1 { 3 } else { 1 } {
                    let a = self.rng.r(0., TAU);
                    self.shots.push(Shot { kind: Sk::Cohete, p: p + up(2.6) + s * (n as f32 - 1.) * 0.3, v: v3(a.cos() * 3., 8., a.sin() * 3.), goal: eh, target: tid, dmg: st.dmg, splash: st.splash, t: 3.2, src: id, mega: br == 2, fire: 0. });
                }
                self.ev(Ev::Launch, p, 0.4);
            }
            RANA => {
                let a = p + up(0.92) + f * 0.55;
                self.still(a, eh, [1., 0.28, 0.45, 1.], 0.085, 0.13);
                self.still(a, eh, [1., 0.6, 0.7, 1.], 0.04, 0.17);
                let e = &mut self.enemies[k];
                e.poison = e.poison.max(st.dmg * if br == 1 { 1.1 } else { 0.55 });
                e.poison_t = if br == 1 { 7. } else { 4. };
                e.lift_src = id;
                self.hurt(k, st.dmg, Dt::Pierce, id);
                self.knock(k, 0.5);
                for _ in 0..4 { let v = v3(self.rng.r(-1., 1.), self.rng.r(0.4, 1.6), self.rng.r(-1., 1.)); self.glow(eh, v, [0.55, 1., 0.15, 0.8], 0.12, 0.45); }
                self.ev(Ev::Croak, p, 0.8);
            }
            PISTOLERO => {
                let mut a = p + f * 0.9 + s * if man % 2 == 0 { 0.22 } else { -0.22 } + up(1.05);
                self.muzzle(a, 0.24);
                let (mut n, mut hit) = (k, vec![]);
                for j in 0..3 + self.towers[i].lvl {
                    let b = Self::aim_p(&self.enemies[n]);
                    self.tracer(a, b, [1., 0.85, 0.4], 0.055);
                    if j > 0 { self.glow(a, up(0.), [1., 0.9, 0.5, 1.], 0.2, 0.08); }
                    hit.push(n);
                    self.hurt(n, st.dmg * 0.85f32.powi(j as i32), if br == 1 { Dt::Pierce } else { Dt::Bullet }, id);
                    a = b;
                    let Some(q) = (0..self.enemies.len()).filter(|m| !hit.contains(m) && self.enemies[*m].hp > 0. && !self.enemies[*m].taken && (Self::aim_p(&self.enemies[*m]) - a).len() < 5.5)
                        .min_by(|&x, &y| (self.enemies[x].p - a).len().total_cmp(&(self.enemies[y].p - a).len())) else { break };
                    n = q;
                }
                self.ev(Ev::Sniper, p, 0.35);
            }
            SOLAR => {
                // Same target: hotter and hotter. New target: start again.
                let t = &mut self.towers[i];
                if t.man as u32 != tid { t.man = tid as usize; t.cd2 = 0.; t.spin = 0.; }
                let top = if br == 1 { 9. } else { 4.5 };
                t.spin = (t.spin + st.every * if br == 2 { 0.5 } else { 0.28 }).min(1.);
                let heat = t.spin;
                let a = p + up(1.7) + f * 0.85;
                self.still(p + up(1.7) + s * 0.5, a, [1., 0.95, 0.7, 0.35], 0.03, 0.1);
                self.still(p + up(1.7) - s * 0.5, a, [1., 0.95, 0.7, 0.35], 0.03, 0.1);
                self.still(a, eh, [1., 0.8, 0.35, 0.7], 0.05 + heat * 0.12, 0.11);
                self.still(a, eh, [1., 1., 0.9, 1.], 0.02 + heat * 0.04, 0.11);
                self.glow(eh, up(0.5), [1., 0.75, 0.25, 0.9], 0.2 + heat * 0.35, 0.15);
                self.hurt(k, st.dmg * (1. + heat * top), Dt::Pierce, id);
                if heat > 0.6 { self.ignite(k, st.dmg * 2., 2.); }
                self.ev(Ev::Laser, p, 0.4 + heat * 0.5);
            }
            LUCHADOR => {
                let t = 0.62;
                self.lob(Sk::Slam, p + up(0.6), v3(ep.x, 0., ep.z) + ev * (t * 0.9), t, st.dmg, st.splash, id, br == 1, 0.);
                self.ev(Ev::Bark, p, 0.4);
            }
            NITRO => {
                let a = p + f * 1.05 + up(1.05);
                let to = (eh - a).norm();
                for _ in 0..3 {
                    let v = to * (self.rng.r(1.8, 2.3) * st.range) + v3(self.rng.r(-1., 1.), self.rng.r(-0.5, 0.7), self.rng.r(-1., 1.));
                    self.fx.push(Fx { p: a, v, c: [0.75, 0.93, 1., 0.55], size: 0.22, grow: 2.4, life: 0.5, max: 0.5, grav: 0.4, drag: 0.6, kind: 1, rot: v.x });
                }
                for m in (0..self.enemies.len()).filter(|&m| { let e = &self.enemies[m]; let d = e.p - p; let l = d.flat(v3(0., 0., 0.)); e.hp > 0. && !e.taken && l < st.range + 0.4 && (d.x * f.x + d.z * f.z) / l.max(0.01) > 0.84 }).collect::<Vec<_>>() {
                    let boss = ENEMIES[self.enemies[m].kind].boss;
                    let air = ENEMIES[self.enemies[m].kind].air;
                    let chance = if br == 1 { 0.075 } else { 0.03 };
                    let freeze = !boss && !air && self.enemies[m].ice <= 0. && self.enemies[m].slow > 0.6 && self.rng.f() < chance;
                    let e = &mut self.enemies[m];
                    e.slow = e.slow.max(if air { 0.5 } else { 0.78 });
                    if freeze { e.stun = e.stun.max(1.8); e.ice = 1.8; let q = e.p; self.ev(Ev::Freeze, q, 0.8); }
                    self.hurt(m, st.dmg, Dt::Pierce, id);
                }
                self.ev(Ev::Water, p, 0.7);
            }
            VOLCAN => {
                for n in 0..if br == 2 { 7 } else { 4 } {
                    let l = self.close(p, st.range, false);
                    let g = if n == 0 || l.is_empty() { ep } else { self.enemies[l[self.rng.i(l.len())]].p };
                    let g = v3(g.x + self.rng.r(-0.9, 0.9), 0., g.z + self.rng.r(-0.9, 0.9));
                    let t = 1.0 + g.flat(p) * 0.045 + n as f32 * 0.1;
                    self.lob(Sk::Lava, p + up(1.9), g, t, st.dmg, st.splash, id, false, st.dmg * if br == 1 { 0.32 } else { 0.12 });
                }
                self.puff(p + up(2.), 14, 1.4, [0.2, 0.17, 0.16, 0.7]);
                for _ in 0..12 { let v = v3(self.rng.r(-2., 2.), self.rng.r(3., 7.), self.rng.r(-2., 2.)); self.fx.push(Fx { p: p + up(1.8), v, c: [1., 0.45, 0.1, 1.], size: 0.12, grow: 0., life: 0.9, max: 0.9, grav: 9., drag: 0., kind: 2, rot: 0. }); }
                self.shake = (self.shake + 0.06).min(0.6);
                self.ev(Ev::Boom, p, 1.2);
            }
            DIRIGIBLE => {
                let a = blimp(p, self.time, id as f32) + up(-1.) + f * 0.4;
                let mut l = self.close(p, st.range, true);
                l.sort_by(|&a, &b| self.enemies[b].s.total_cmp(&self.enemies[a].s));
                for (j, &m) in l.iter().take(if br == 1 { 5 } else { 3 }).enumerate() {
                    let b = Self::aim_p(&self.enemies[m]);
                    let o = a + s * if j % 2 == 0 { 0.35 } else { -0.35 };
                    self.tracer(o, b, [1., 0.8, 0.35], 0.055);
                    if j < 2 { self.muzzle(o, 0.22); }
                    self.hurt(m, st.dmg, Dt::Bullet, id);
                }
                self.ev(Ev::Fifty, p, 0.6);
                if self.towers[i].cd2 <= 0. {
                    if let Some(&m) = l.iter().find(|&&m| !ENEMIES[self.enemies[m].kind].air) {
                        self.towers[i].cd2 = 2.2;
                        let q = self.enemies[m].p;
                        self.lob(Sk::Bomb, a, v3(q.x, 0., q.z), 0.8, st.dmg * if br == 2 { 13. } else { 6. }, st.splash * if br == 2 { 1.5 } else { 1. }, id, false, 0.);
                    }
                }
            }
            AZUCAR => {
                for n in 0..if br == 2 { 3 } else { 1 } {
                    self.shots.push(Shot { kind: Sk::Skull, p: p + f * 0.9 + up(1.45), v: f * 9. + s * (n as f32 * 5. - if br == 2 { 5. } else { 0. }) + up(1.5), goal: eh, target: tid, dmg: st.dmg, splash: st.splash, t: 4., src: id, mega: false, fire: if br == 1 { 5. } else { 2. } });
                }
                self.muzzle(p + f * 0.9 + up(1.45), 0.5);
                self.ev(Ev::Launch, p, 0.6);
            }
            PULPO => {
                self.blast(v3(ep.x, ep.y, ep.z), st.splash, st.dmg, id, true, true, Dt::Pierce);
                if !ENEMIES[self.enemies[k].kind].boss && !ENEMIES[self.enemies[k].kind].air { self.enemies[k].stun = self.enemies[k].stun.max(0.45); }
                self.puff(ep, 6, 0.8, [0.55, 0.75, 0.8, 0.6]);
                for _ in 0..6 { let v = v3(self.rng.r(-2.2, 2.2), self.rng.r(2., 4.5), self.rng.r(-2.2, 2.2)); self.fx.push(Fx { p: ep + up(0.3), v, c: [0.6, 0.85, 0.95, 0.8], size: 0.08, grow: 0., life: 0.6, max: 0.6, grav: 9., drag: 0., kind: 2, rot: 0. }); }
                self.ev(Ev::Splash, ep, 0.8);
            }
            CUERNO => {
                let a = p + f * 3.1 + up(1.72);
                let b = p + f * st.range + up(0.7);
                if br == 1 {
                    self.tracer(a, b, [0.4, 1., 0.55], 0.12);
                    let l: Vec<usize> = (0..self.enemies.len()).filter(|&m| { let e = &self.enemies[m]; let d = e.p - p; let al = d.x * f.x + d.z * f.z; e.hp > 0. && !e.taken && al > 0. && al < st.range && (d.x * f.z - d.z * f.x).abs() < 0.45 + ENEMIES[e.kind].radius * 0.7 }).collect();
                    for m in l { self.hurt(m, st.dmg, Dt::Pierce, id); }
                } else {
                    let j = v3(self.rng.r(-0.2, 0.2), self.rng.r(-0.2, 0.2), self.rng.r(-0.2, 0.2));
                    self.tracer(a, eh + j, [1., 0.82, 0.25], 0.12);
                    self.hurt(k, st.dmg, Dt::Pierce, id);
                }
                self.muzzle(a, 0.7);
                let v = s * 2.6 + v3(self.rng.r(-0.4, 0.4), 3.2, self.rng.r(-0.4, 0.4));
                self.fx.push(Fx { p: p + up(1.9), v, c: [1., 0.75, 0.25, 1.], size: 0.07, grow: 0., life: 0.9, max: 0.9, grav: 9., drag: 0., kind: 2, rot: 0. });
                self.ev(Ev::Fifty, p, 1.1);
                self.ev(Ev::Rifle, p, 1.);
            }
            TITAN => {
                // Each arm has its own opinion about who is next.
                let l = self.close(p, st.range, true);
                let other = l.iter().copied().max_by(|&a, &b| self.enemies[a].hp.total_cmp(&self.enemies[b].hp)).unwrap_or(k);
                for (m, x) in [(k, 1.02), (other, -1.02)] {
                    let a = p + s * x + f * 2.0 + up(2.95);
                    let b = Self::aim_p(&self.enemies[m]);
                    let j = v3(self.rng.r(-0.25, 0.25), self.rng.r(-0.2, 0.2), self.rng.r(-0.25, 0.25));
                    self.tracer(a, b + j, if br == 2 { [1., 0.85, 0.2] } else { [1., 0.7, 0.3] }, 0.08);
                    if man == 0 { self.muzzle(a, 0.5); }
                    self.hurt(m, st.dmg, Dt::Pierce, id);
                }
                self.ev(Ev::Fifty, p, 1.);
                if self.towers[i].cd2 <= 0. && !l.is_empty() {
                    self.towers[i].cd2 = 2.6;
                    for n in 0..if br == 1 { 24 } else { 12 } {
                        let m = l[(n * 7 + 1) % l.len()];
                        let (g, tid) = (Self::aim_p(&self.enemies[m]), self.enemies[m].id);
                        let side = if n % 2 == 0 { 0.95 } else { -0.95 };
                        let v = f * 3. + s * (side * (1. + n as f32 * 0.25)) + up(6. + (n % 5) as f32);
                        self.shots.push(Shot { kind: Sk::Missile, p: p + s * side + up(3.6), v, goal: g, target: tid, dmg: st.dmg * 6.5, splash: st.splash, t: 4., src: id, mega: false, fire: 0. });
                    }
                    self.puff(p + up(3.4), 12, 1.2, [0.8, 0.78, 0.75, 0.6]);
                    self.ev(Ev::Launch, p, 1.4);
                }
            }
            _ => {}
        }
    }
    /// Endings of the new shots. True when it was handled here.
    pub(crate) fn land2(&mut self, s: &Shot) -> bool {
        let p = v3(s.p.x, 0.1, s.p.z);
        match s.kind {
            Sk::Melon => {
                self.blast(p, s.splash * if s.mega { 1.25 } else { 1. }, s.dmg, s.src, false, true, Dt::Blast);
                for n in self.close(p, s.splash, false) { self.enemies[n].slow = self.enemies[n].slow.max(0.45); }
                for k in 0..16 { let (a, l) = (self.rng.r(0., TAU), self.rng.r(0.4, 0.8)); let v = v3(a.cos() * 3.2, self.rng.r(1.5, 4.5), a.sin() * 3.2); self.fx.push(Fx { p: p + v3(0., 0.2, 0.), v, c: if k % 4 == 0 { [0.2, 0.55, 0.2, 1.] } else { [0.95, 0.15, 0.2, 1.] }, size: 0.12, grow: 0., life: l, max: l, grav: 10., drag: 0.6, kind: if k % 4 == 0 { 1 } else { 2 }, rot: a }); }
                self.puff(p, 4, 0.6, [0.95, 0.35, 0.4, 0.6]);
                self.ev(Ev::Splat, p, 0.9);
            }
            Sk::Cohete => {
                self.blast(s.p, s.splash, s.dmg, s.src, true, true, Dt::Blast);
                if s.mega { for n in self.close(p, s.splash, false) { if !ENEMIES[self.enemies[n].kind].boss { self.enemies[n].stun = self.enemies[n].stun.max(0.5); } } }
                let c = [[1., 0.25, 0.6, 1.], [1., 0.8, 0.2, 1.], [0.3, 0.9, 1., 1.], [0.5, 1., 0.35, 1.]][self.rng.i(4)];
                for k in 0..22 { let (a, u) = (k as f32 * 2.4, 1. - 2. * (k as f32 + 0.5) / 22.); let q = (1f32 - u * u).sqrt(); let v = v3(a.cos() * q, u, a.sin() * q) * 5.2; self.fx.push(Fx { p: s.p, v, c, size: 0.085, grow: 0., life: 0.62, max: 0.62, grav: 3., drag: 2.2, kind: 2, rot: 0. }); }
                self.lights.push(Light { p: s.p, c: [c[0] * 6., c[1] * 6., c[2] * 6.], r: 6., t: 0.2, max: 0.2 });
                self.glow(s.p, v3(0., 0., 0.), [1., 0.95, 0.85, 1.], 0.8, 0.09);
                self.ev(Ev::Boom, s.p, 0.6);
            }
            Sk::Skull => {
                self.blast(s.p, s.splash, s.dmg, s.src, true, true, Dt::Pierce);
                for k in 0..12 { let a = k as f32 / 12. * TAU; self.fx.push(Fx { p: s.p, v: v3(a.cos() * 3.4, self.rng.r(0., 2.), a.sin() * 3.4), c: [1., 0.3, 0.7, 1.], size: 0.1, grow: 0., life: 0.4, max: 0.4, grav: 2., drag: 1., kind: 2, rot: 0. }); }
                self.glow(s.p, v3(0., 0.4, 0.), [1., 0.4, 0.8, 0.9], 0.7, 0.18);
                self.ev(Ev::Boom, s.p, 0.7);
                if s.fire >= 1. {
                    let next = (0..self.enemies.len()).filter(|&n| { let e = &self.enemies[n]; e.hp > 0. && !e.taken && e.id != s.target && (Self::aim_p(e) - s.p).len() < 7.5 }).min_by(|&a, &b| (self.enemies[a].p - s.p).len().total_cmp(&(self.enemies[b].p - s.p).len()));
                    if let Some(n) = next {
                        let (g, tid) = (Self::aim_p(&self.enemies[n]), self.enemies[n].id);
                        self.shots.push(Shot { kind: Sk::Skull, p: s.p + v3(0., 0.4, 0.), v: v3(0., 5., 0.) + (g - s.p).norm() * 5., goal: g, target: tid, dmg: s.dmg * 0.8, splash: s.splash, t: 3., src: s.src, mega: true, fire: s.fire - 1. });
                    }
                }
            }
            Sk::Slam => {
                self.blast(p, s.splash, s.dmg, s.src, false, true, Dt::Blast);
                self.shove(p, s.splash * if s.mega { 1.5 } else { 1. }, 1.3, if s.mega { 1.1 } else { 0.7 });
                self.halo(p, s.splash * 1.4, [1., 0.85, 0.5, 0.8], 24, 0.3);
                self.puff(p, 12, 1.1, [0.7, 0.62, 0.5, 0.6]);
                self.shake = (self.shake + 0.14).min(0.7);
                self.ev(Ev::Thump, p, 1.5);
                self.ev(Ev::Bonk, p, 1.);
            }
            _ => return false,
        }
        true
    }
    pub(crate) fn step_roams(&mut self, dt: f32) {
        self.halt = (self.halt - dt).max(0.);
        let door = self.map.door();
        let mut rs = std::mem::take(&mut self.roams);
        for r in &mut rs {
            r.t -= dt;
            if r.kind == CHANCLA {
                // Out and back in a loop.
                let u = 1. - (r.t / r.max).clamp(0., 1.);
                if u > 0.5 && r.tick == 0. { r.tick = 1.; r.hit.clear(); }
                let side = v3(r.dir.z, 0., -r.dir.x);
                r.p = r.from + r.dir * ((u * PI).sin() * r.sp) + side * ((u * TAU).sin() * 1.5) + v3(0., -0.25 * (u * PI).sin(), 0.);
            } else {
                r.s -= r.sp * dt;
                let (q, yaw) = self.map.paths[r.path].at(r.s.max(0.));
                let to = q - r.p;
                let l = to.len();
                // From the build to the road first, then along it.
                if l > 0.8 && r.kind != TREN { r.p = r.p + to * (((r.sp * 1.7).max(6.) * dt).min(l) / l); r.yaw = turn(r.yaw, to.x.atan2(to.z), dt * 8.); } else { r.p = q; r.yaw = if r.kind == TREN && r.yaw == 0. { yaw + PI } else { turn(r.yaw, yaw + PI, dt * 9.) }; }
                match r.kind {
                    TORNADO => {
                        for _ in 0..2 { let a = self.rng.r(0., TAU); let q = r.p + v3(a.cos() * r.r * 0.6, 0.2, a.sin() * r.r * 0.6); self.fx.push(Fx { p: q, v: v3(-a.sin() * 5., self.rng.r(1.5, 5.), a.cos() * 5.), c: [0.62, 0.55, 0.45, 0.4], size: 0.35, grow: 0.8, life: 0.7, max: 0.7, grav: 0., drag: 0.8, kind: 1, rot: a }); }
                    }
                    TREN => {
                        let f = v3(r.yaw.sin(), 0., r.yaw.cos());
                        self.fx.push(Fx { p: r.p + f * 0.9 + v3(0., 2.6, 0.), v: v3(0., 1.6, 0.) - f * 2., c: [0.35, 0.9, 0.8, 0.45], size: 0.5, grow: 1.4, life: 1., max: 1., grav: 0., drag: 0.5, kind: 1, rot: r.t * 7. });
                        self.lights.push(Light { p: r.p + f * 2. + v3(0., 1.2, 0.), c: [1., 5., 4.], r: 8., t: 0.05, max: 0.05 });
                    }
                    LLANTAS => { let q = r.p + v3(0., 0.8, 0.); self.fx.push(Fx { p: q, v: v3(0., 1.2, 0.), c: [1., 0.45, 0.1, 0.8], size: 0.35, grow: 0.3, life: 0.35, max: 0.35, grav: 0., drag: 0., kind: 0, rot: 0. }); if self.rng.f() < dt * 14. { self.puff(q, 1, 0.8, [0.12, 0.11, 0.1, 0.6]); } }
                    _ => if self.rng.f() < dt * 22. { let q = r.p; self.puff(q, 1, 0.9, [0.65, 0.55, 0.42, 0.5]); },
                }
            }
            if r.kind == TORNADO {
                r.tick -= dt;
                if r.tick > 0. { continue; }
                r.tick = 0.25;
                self.ev(Ev::Haze, r.p, 1.2);
                for n in self.close(r.p, r.r, true) {
                    let k = &ENEMIES[self.enemies[n].kind];
                    self.enemies[n].slow = self.enemies[n].slow.max(0.75);
                    self.hurt(n, r.dmg, Dt::Pierce, r.src);
                    let id = self.enemies[n].id;
                    if k.foot && !k.boss && !r.hit.contains(&id) { r.hit.push(id); self.grab(n, 1.5, r.dmg * 4., r.src, false); }
                }
                continue;
            }
            let (air, stun, push, dk) = match r.kind { CHANCLA => (true, 0.35, 0.8, Dt::Blast), LLANTAS => (false, 0.2, 0.5, Dt::Fire), TREN => (false, 0.9, 2.5, Dt::Pierce), _ => (false, 0.8, 2.2, Dt::Blast) };
            for n in self.close(r.p, r.r, air) {
                let e = &self.enemies[n];
                if r.hit.contains(&e.id) { continue; }
                let (q, boss, car) = (e.p, ENEMIES[e.kind].boss, !ENEMIES[e.kind].foot);
                r.hit.push(e.id);
                self.knock(n, push);
                if !boss { self.enemies[n].stun = self.enemies[n].stun.max(stun); }
                let k = if r.kind == TRUCK && car { 1.7 } else if r.kind == TREN && r.big { 1. } else { 1. };
                self.hurt(n, r.dmg * k * if r.kind == TREN || r.kind == TRUCK { 1. + self.wave as f32 * 0.05 } else { 1. }, dk, r.src);
                if r.kind == LLANTAS || r.kind == TRUCK && r.big { self.ignite(n, r.dmg * 0.35, 2.5); }
                self.puff(q, 4, 0.8, [0.75, 0.7, 0.6, 0.6]);
                self.ev(if r.kind == CHANCLA { Ev::Bonk } else { Ev::Hit }, q, 1.);
                if r.kind == TREN || r.kind == TRUCK { self.shake = (self.shake + 0.07).min(0.7); }
            }
        }
        rs.retain(|r| r.t > 0. && (r.kind == CHANCLA || r.s > door + 1.));
        self.roams.append(&mut rs);
    }
}
