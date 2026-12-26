//! What the card towers do, the satellite's beam, and what each map does by itself.
use crate::data::*;
use crate::map::{Hazard, INFO};
use crate::math::*;
use crate::mesh::Mesh;
use crate::sim::*;
use std::f32::consts::{PI, TAU};

impl Game {
    /// A straight beam that hangs in the air for a moment.
    pub(crate) fn still(&mut self, a: V3, b: V3, c: [f32; 4], w: f32, life: f32) {
        let d = b - a;
        let l = d.len();
        if l < 0.05 { return; }
        self.fx.push(Fx { p: (a + b) * 0.5, v: d * 0.0001, c, size: w, grow: 0., life, max: life, grav: 0., drag: 0., kind: 2, rot: l });
    }
    fn jitter(&mut self, r: f32) -> V3 { v3(self.rng.r(-r, r), self.rng.r(-r, r), self.rng.r(-r, r)) }
    /// A crooked bolt of lightning.
    pub(crate) fn bolt(&mut self, a: V3, b: V3, c: [f32; 4], w: f32) {
        let n = ((b - a).len() / 0.9).clamp(2., 9.) as usize;
        let mut p = a;
        for i in 1..=n {
            let u = i as f32 / n as f32;
            let k = if i == n { 0. } else { 0.38 };
            let q = a + (b - a) * u + v3(self.rng.r(-k, k), self.rng.r(-k, k), self.rng.r(-k, k));
            self.still(p, q, c, w, 0.14);
            p = q;
        }
        self.lights.push(Light { p: b, c: [c[0] * 4., c[1] * 4., c[2] * 4.], r: 5., t: 0.12, max: 0.12 });
    }
    /// Pushes an enemy back the way it was going, by about this many units.
    pub(crate) fn knock(&mut self, i: usize, d: f32) {
        let e = &mut self.enemies[i];
        let k = &ENEMIES[e.kind];
        if k.air { return; }
        let w = if k.boss { 0.08 } else if k.foot { 1. } else { (0.8 / k.radius).min(0.7) };
        // Shoved a moment ago: brace against it, so nobody is held in place forever.
        let tired = 1. / (1. + e.push * 0.12);
        e.push = e.push.max(0.) + d * 6. * w * tired;
    }
    pub(crate) fn shove(&mut self, p: V3, r: f32, d: f32, stun: f32) {
        for i in 0..self.enemies.len() {
            if self.enemies[i].hp > 0. && self.enemies[i].p.flat(p) < r {
                self.knock(i, d);
                if !ENEMIES[self.enemies[i].kind].boss { self.enemies[i].stun = self.enemies[i].stun.max(stun); }
            }
        }
    }
    /// Lifts somebody. Taken ones never come back; the rest are dropped from a height.
    pub(crate) fn grab(&mut self, i: usize, t: f32, dmg: f32, src: u32, taken: bool) {
        let e = &mut self.enemies[i];
        if ENEMIES[e.kind].boss || ENEMIES[e.kind].air || e.lift > 0. { return; }
        (e.lift, e.lift_max, e.lift_dmg, e.lift_src, e.taken) = (t, t, dmg, src, taken);
    }
    /// The spot where the most health is walking close together.
    pub(crate) fn crowd(&self, r: f32) -> Option<V3> {
        let mut b = (0., None);
        for e in &self.enemies {
            if e.hp <= 0. || ENEMIES[e.kind].air || e.taken { continue; }
            let s: f32 = self.enemies.iter().filter(|f| f.hp > 0. && !ENEMIES[f.kind].air && f.p.flat(e.p) < r).map(|f| f.hp).sum();
            if s > b.0 { b = (s, Some(v3(e.p.x, 0., e.p.z))); }
        }
        b.1
    }
    /// Nails wear out: true when nothing is left of them.
    pub(crate) fn nails(&mut self, i: usize, st: Stat, dt: f32) -> bool {
        let (p, id) = (self.towers[i].p, self.towers[i].id);
        let mut worn = 0.;
        for n in 0..self.enemies.len() {
            let e = &mut self.enemies[n];
            let d = &ENEMIES[e.kind];
            if d.air || e.hp <= 0. || e.p.flat(p) > st.range + d.radius * 0.4 { continue; }
            e.slow = e.slow.max(if d.foot { 0.55 } else { 0.68 });
            let car = if d.foot { 1. } else { 3. };
            worn += car;
            self.hurt(n, st.dmg * car * 2. * dt * (1. + self.wave as f32 * 0.08), Dt::Pierce, id);
        }
        let t = &mut self.towers[i];
        t.hp -= worn * dt;
        t.hp <= 0.
    }
    /// Builds that act on everyone around them at once.
    pub(crate) fn pulse(&mut self, i: usize, kind: usize, br: usize, st: Stat) {
        let (p, id, lvl) = (self.towers[i].p, self.towers[i].id, self.towers[i].lvl);
        let near: Vec<usize> = (0..self.enemies.len()).filter(|&n| { let e = &self.enemies[n]; e.hp > 0. && !e.taken && !ENEMIES[e.kind].air && e.p.flat(p) < st.range }).collect();
        if near.is_empty() { return; }
        match kind {
            CROCPIT => {
                // The biggest mouthful it can manage.
                let cap = st.dmg * (1. + self.wave as f32 * 0.09);
                let Some(&n) = near.iter().filter(|&&n| { let d = &ENEMIES[self.enemies[n].kind]; (d.foot || br == 1) && !d.boss }).max_by(|&&a, &&b| self.enemies[a].hp.total_cmp(&self.enemies[b].hp)) else { return };
                let q = self.enemies[n].p;
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                self.towers[i].yaw = (q.x - p.x).atan2(q.z - p.z);
                self.hurt(n, cap, Dt::Pierce, id);
                self.ev(Ev::Chomp, q, 1.);
                self.puff(q, 6, 0.8, [0.6, 0.75, 0.8, 0.5]);
            }
            PINATA => {
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                for n in near {
                    let e = &mut self.enemies[n];
                    if ENEMIES[e.kind].foot { e.stun = e.stun.max(1.9 + lvl as f32 * 0.35 + if br == 1 { 0.9 } else { 0. }); }
                    self.hurt(n, st.dmg, Dt::Blast, id);
                }
                self.ev(Ev::Gold, p, 1.);
                self.ev(Ev::Bonk, p, 1.);
                for k in 0..46 {
                    let a = self.rng.r(0., TAU);
                    let sp = self.rng.r(1.5, st.range * 1.3);
                    let v = v3(a.cos() * sp, self.rng.r(3., 7.), a.sin() * sp);
                    let c = [[1., 0.2, 0.5, 1.], [1., 0.75, 0.1, 1.], [0.2, 0.8, 0.9, 1.], [0.5, 0.9, 0.25, 1.]][k % 4];
                    let l = self.rng.r(0.8, 1.6);
                    self.fx.push(Fx { p: p + v3(0., 1.7, 0.), v, c, size: 0.13, grow: 0., life: l, max: l, grav: 9., drag: 0.6, kind: 4, rot: a });
                }
            }
            _ => {
                self.towers[i].cd = st.every;
                self.towers[i].recoil = 1.;
                for n in near {
                    self.knock(n, 0.75 * if br == 1 { 1.8 } else { 1. } + lvl as f32 * 0.1);
                    self.enemies[n].slow = self.enemies[n].slow.max(0.35);
                    self.hurt(n, st.dmg, Dt::Blast, id);
                }
                self.ev(Ev::Bass, p, 1.);
                for k in 0..30 {
                    let a = k as f32 / 30. * TAU;
                    self.fx.push(Fx { p: p + v3(a.cos(), 0.5, a.sin()), v: v3(a.cos(), 0., a.sin()) * (st.range * 2.6), c: [1., 0.25, 0.8, 0.9], size: 0.14, grow: 0.2, life: 0.38, max: 0.38, grav: 0., drag: 0., kind: 2, rot: 0. });
                }
            }
        }
    }
    pub(crate) fn pets(&mut self, i: usize, st: Stat, rdt: f32, dt: f32) {
        let (kind, pad, br, id, mode, want) = { let t = &self.towers[i]; (t.kind, t.p, t.branch, t.id, t.mode, t.pack()) };
        let fly = matches!(kind, DRONES | AGUILAS);
        let mut ps = std::mem::take(&mut self.towers[i].pets);
        while ps.len() < want { ps.push(Pet { p: pad + v3(0., if fly { 0.8 } else { 0. }, 0.), v: v3(0., 0., 0.), yaw: 0., cd: 0., phase: ps.len() as f32, busy: false }); }
        ps.truncate(want);
        // Hand out targets so they do not all pile on to the same one.
        let mut l: Vec<(f32, usize)> = (0..self.enemies.len()).filter(|&n| {
            let e = &self.enemies[n];
            let d = &ENEMIES[e.kind];
            e.hp > 0. && !e.taken && e.lift <= 0. && (fly || !d.air) && e.p.flat(pad) < st.range
        }).map(|n| {
            let e = &self.enemies[n];
            (if matches!(kind, JAGUAR | CHUPA) || mode == 1 { -e.hp } else if mode == 2 { e.p.flat(pad) } else { -(e.s + if e.carry > 0 { 500. } else { 0. }) }, n)
        }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (top, bite) = match kind { JAGUAR => (10.5, 1.0), DOGS => (8., 0.8), GANSOS => (6.5, 0.7), CHUPA => (11.5, 0.9), AGUILAS => (13., 1.4), _ => (8.5, 4.2) };
        for (k, q) in ps.iter_mut().enumerate() {
            let tgt = if l.is_empty() { None } else { Some(l[k % l.len()].1) };
            q.cd -= rdt;
            let a = k as f32 * TAU / want as f32 + self.time * if fly { 0.7 } else { 0. };
            let (goal, face) = match tgt {
                Some(n) => {
                    let e = &self.enemies[n];
                    if kind == AGUILAS && q.cd <= 0. { (e.p + v3(0., 0.7, 0.), Some(e.p)) } else if fly { (e.p + v3(a.cos() * 2.6, 2.6 + (k % 3) as f32 * 0.4 - e.p.y * 0.2, a.sin() * 2.6), Some(e.p)) } else { (v3(e.p.x + a.cos() * 0.5, 0., e.p.z + a.sin() * 0.5), Some(e.p)) }
                }
                None => (pad + if fly { let u = [(-0.42, -0.42), (0.42, -0.42), (0.42, 0.42), (-0.42, 0.42)][k % 4]; v3(u.0, if kind == AGUILAS { 2.4 + if self.phase == Phase::Wave { 1.6 + (self.time + k as f32).sin() * 0.3 } else { 0. } } else if self.phase == Phase::Wave { 2.2 + (self.time * 2. + k as f32).sin() * 0.15 } else { 0.85 + (k / 4) as f32 * 0.4 }, u.1) } else { let b = k as f32 * 1.3 + 0.8; v3(b.cos() * 1.05, 0., b.sin() * 1.05) }, None),
            };
            let d = goal - q.p;
            let len = if fly { d.len() } else { d.flat(v3(0., 0., 0.)) };
            let sp = (len * 5.).min(top);
            let v = d * (1. / len.max(0.01)) * sp;
            q.v = q.v + (v - q.v) * (dt * if fly { 4. } else { 9. }).min(1.);
            q.p = q.p + q.v * dt;
            if !fly { q.p.y = 0.; }
            q.phase += dt * q.v.len();
            q.busy = tgt.is_some();
            let f = match face { Some(p) if len < 2.5 || fly => (p.x - q.p.x).atan2(p.z - q.p.z), _ if q.v.len() > 0.4 => q.v.x.atan2(q.v.z), _ => q.yaw };
            q.yaw = turn(q.yaw, f, dt * 10.);
            let Some(n) = tgt else { continue };
            let (ep, eh, er) = { let e = &self.enemies[n]; (e.p, Self::aim_p(e), ENEMIES[e.kind].radius) };
            if ep.flat(q.p) > bite + er || q.cd > 0. || self.enemies[n].hp <= 0. { continue; }
            q.cd = st.every;
            if kind == AGUILAS {
                self.puff(ep + v3(0., 0.7, 0.), 2, 0.5, [0.75, 0.6, 0.45, 0.7]);
                self.ev(Ev::Slash, q.p, 1.);
                self.hurt(n, st.dmg, if br == 2 { Dt::Pierce } else { Dt::Blast }, id);
                q.v = q.v * 0.5 + v3(0., 6., 0.);
                continue;
            }
            if fly {
                self.tracer(q.p, eh, [0.5, 0.95, 1.], 0.05);
                self.ev(Ev::Rifle, q.p, 0.5);
                self.hurt(n, st.dmg, if br == 2 { Dt::Pierce } else { Dt::Bullet }, id);
                continue;
            }
            self.ev(match kind { JAGUAR | CHUPA => Ev::Slash, GANSOS => Ev::Honk, _ => Ev::Bark }, q.p, 1.);
            self.puff(ep, 1, 0.4, [0.7, 0.6, 0.5, 0.4]);
            let e = &mut self.enemies[n];
            if kind == CHUPA {
                // It drinks, and whatever it drinks patches up its den.
                e.slow = e.slow.max(0.4);
                let t = &mut self.towers[i];
                t.hp = (t.hp + st.dmg * 0.4).min(t.max);
            } else if kind == JAGUAR { if ENEMIES[e.kind].foot { e.stun = e.stun.max(0.4); } } else { e.slow = e.slow.max(0.35); }
            if kind == DOGS && br == 1 { e.poison = e.poison.max(st.dmg * 0.8); e.poison_t = 2.5; e.lift_src = id; }
            self.hurt(n, st.dmg, if matches!(kind, JAGUAR | CHUPA) { Dt::Pierce } else { Dt::Bullet }, id);
        }
        self.towers[i].pets = ps;
    }
    /// Everybody inside a cone in front of a tower.
    fn cone(&self, p: V3, f: V3, r: f32, c: f32, air: bool) -> Vec<usize> {
        (0..self.enemies.len()).filter(|&n| {
            let e = &self.enemies[n];
            let k = &ENEMIES[e.kind];
            if e.hp <= 0. || e.taken || (k.air && !air) { return false; }
            let d = e.p - p;
            let l = d.flat(v3(0., 0., 0.));
            l < r + k.radius * 0.5 && (d.x * f.x + d.z * f.z) / l.max(0.01) > c
        }).collect()
    }
    /// Everybody on a line.
    fn line(&self, a: V3, f: V3, r: f32, w: f32, air: bool) -> Vec<usize> {
        (0..self.enemies.len()).filter(|&n| {
            let e = &self.enemies[n];
            let k = &ENEMIES[e.kind];
            if e.hp <= 0. || e.taken || (k.air && !air) { return false; }
            let d = e.p - a;
            let along = d.x * f.x + d.z * f.z;
            along > 0. && along < r && (d.x * f.z - d.z * f.x).abs() < w + k.radius * 0.7
        }).collect()
    }
    /// Jumps from one enemy to the next.
    fn chain(&mut self, from: V3, first: usize, n: usize, dmg: f32, c: [f32; 4], src: u32, hop: f32) {
        let (mut a, mut k) = (from, first);
        let mut hit = vec![];
        for j in 0..n {
            let b = Self::aim_p(&self.enemies[k]);
            self.bolt(a, b, c, 0.07);
            hit.push(k);
            if !ENEMIES[self.enemies[k].kind].foot && !ENEMIES[self.enemies[k].kind].boss { self.enemies[k].stun = self.enemies[k].stun.max(0.22); }
            self.hurt(k, dmg * 0.88f32.powi(j as i32), Dt::Pierce, src);
            a = b;
            let Some(q) = (0..self.enemies.len()).filter(|m| !hit.contains(m) && self.enemies[*m].hp > 0. && !self.enemies[*m].taken && (Self::aim_p(&self.enemies[*m]) - a).len() < hop)
                .min_by(|&x, &y| (self.enemies[x].p - a).len().total_cmp(&(self.enemies[y].p - a).len())) else { break };
            k = q;
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fire_card(&mut self, i: usize, kind: usize, br: usize, id: u32, k: usize, st: Stat, p: V3, f: V3, s: V3, man: usize, ep: V3, ev: V3, eh: V3, tid: u32) {
        let up = |y: f32| v3(0., y, 0.);
        let far = ep.flat(p);
        match kind {
            MACHETE => {
                let n = if br == 2 { 5 } else { 2 };
                let mut l = self.cone(p, f, st.range, -1., false);
                l.sort_by(|&a, &b| self.enemies[a].p.flat(p).total_cmp(&self.enemies[b].p.flat(p)));
                for &m in l.iter().take(n) {
                    self.hurt(m, st.dmg, Dt::Bullet, id);
                    if br == 1 { let e = &mut self.enemies[m]; e.poison = e.poison.max(st.dmg * 0.6); e.poison_t = 3.; e.lift_src = id; }
                }
                let a = f.x.atan2(f.z) + (man as f32 - 1.) * 0.5;
                let c = v3(a.sin(), 0., a.cos()) * (far.min(st.range) * 0.8);
                self.still(p + c + s * 0.5 + up(0.5), p + c - s * 0.5 + up(1.1), [1., 1., 1., 0.8], 0.05, 0.1);
                self.ev(Ev::Slash, p, 1.);
            }
            ESCOPETA => {
                let a = p + f * 1.1 + s * (man as f32 % 2. - 0.5) * 0.8 + up(0.95);
                for j in 0..9 {
                    let w = (j as f32 - 4.) * 0.075;
                    let d = v3(f.x + s.x * w, self.rng.r(-0.06, 0.03), f.z + s.z * w) * st.range;
                    self.tracer(a, a + d, if br == 1 { [1., 0.4, 0.1] } else { [1., 0.85, 0.5] }, 0.045);
                }
                self.muzzle(a, 0.55);
                for m in self.cone(p, f, st.range, 0.84, true) {
                    self.hurt(m, st.dmg, Dt::Bullet, id);
                    self.knock(m, if br == 2 { 0.75 } else { 0.5 });
                    if br == 1 { self.ignite(m, st.dmg * 0.6, 2.5); }
                }
                self.ev(Ev::Sniper, p, 0.6);
            }
            ABUELA => self.throw(Sk::Bottle, p + up(1.4) + f * 0.4, ep, ev, 0.8 + far * 0.03, st.dmg, st.splash, id, false, st.dmg * 0.42),
            COCO => {
                self.throw(Sk::Coconut, p + up(0.9) + f * 0.9, ep, ev, 0.5 + far * 0.035, st.dmg, st.splash, id, br == 1, 0.);
                self.muzzle(p + up(0.9) + f, 0.4);
                self.ev(Ev::Thump, p, 0.7);
            }
            CHILE => {
                self.throw(Sk::Gas, p + up(1.) + f * 0.5, ep, ev, 0.7 + far * 0.035, st.dmg * 0.3, st.splash, id, false, st.dmg);
                self.ev(Ev::Thump, p, 0.6);
            }
            TREBUCHET => {
                for n in 0..if br == 2 { 3 } else { 1 } {
                    let o = if n == 0 { up(0.) } else { s * (n as f32 * 2. - 3.) * 2.4 + f * 1.5 };
                    self.throw(Sk::Boulder, p + up(3.2), ep + o, ev, 1.5 + far * 0.03, st.dmg, st.splash, id, false, if br == 1 { st.dmg * 0.1 } else { 0. });
                }
                self.ev(Ev::Thump, p, 1.);
            }
            KATYUSHA => {
                for n in 0..if br == 1 { 16 } else { 10 } {
                    let (a, r) = (self.rng.r(0., TAU), self.rng.r(0., 3.4));
                    let o = v3(a.cos() * r, 0., a.sin() * r);
                    self.throw(Sk::Katy, p + up(1.5 + n as f32 * 0.12) + s * ((n % 5) as f32 * 0.24 - 0.48) - f * (n as f32 * 0.25), ep + o, ev, 1.1 + far * 0.03 + n as f32 * 0.07, st.dmg, st.splash, id, false, if br == 2 { st.dmg * 0.2 } else { 0. });
                }
                self.puff(p - f * 1.2 + up(0.8), 14, 1.4, [0.85, 0.8, 0.75, 0.6]);
                self.ev(Ev::Launch, p, 1.3);
            }
            CACTUS => {
                let a = p + f * 0.95 + up(1.25);
                for j in 0..3 {
                    let b = eh + self.jitter(0.3);
                    self.tracer(a + up(j as f32 * 0.04), b, [0.65, 1., 0.45], 0.04);
                    self.hurt(k, st.dmg, if br == 1 { Dt::Pierce } else { Dt::Bullet }, id);
                }
                let e = &mut self.enemies[k];
                e.slow = e.slow.max(0.38);
                e.poison = e.poison.max(st.dmg * 0.7);
                e.poison_t = 2.;
                e.lift_src = id;
                self.ev(Ev::Rifle, p, 0.7);
            }
            WATER => {
                let a = p + f * 1.1 + up(0.95);
                let to = (eh - a).norm();
                for _ in 0..2 {
                    let v = to * (st.range * 2.4) + v3(self.rng.r(-0.8, 0.8), self.rng.r(0., 1.2), self.rng.r(-0.8, 0.8));
                    self.fx.push(Fx { p: a, v, c: [0.55, 0.8, 1., 0.5], size: 0.16, grow: 1.1, life: 0.42, max: 0.42, grav: 5., drag: 0.4, kind: 5, rot: 0. });
                }
                self.ev(Ev::Water, p, 1.);
                for m in self.cone(p, f, st.range, 0.93, false) {
                    self.hurt(m, st.dmg, Dt::Blast, id);
                    self.knock(m, if br == 1 { 0.085 } else { 0.05 });
                    let e = &mut self.enemies[m];
                    e.slow = e.slow.max(if br == 2 { 0.72 } else { 0.35 });
                    e.burn_t = 0.;
                }
            }
            ACID => {
                let a = p + f * 0.95 + up(0.8);
                let to = (eh - a).norm();
                for _ in 0..2 {
                    let v = to * (st.range * 2.2) + v3(self.rng.r(-0.9, 0.9), self.rng.r(0., 1.4), self.rng.r(-0.9, 0.9));
                    self.fx.push(Fx { p: a, v, c: [0.4, 1., 0.15, 0.7], size: 0.12, grow: 1., life: 0.42, max: 0.42, grav: 4., drag: 0.4, kind: 5, rot: 0. });
                }
                self.ev(Ev::Water, p, 0.7);
                for m in self.cone(p, f, st.range, 0.9, false) { self.enemies[m].melt = if br == 1 { 7. } else { 4. }; self.hurt(m, st.dmg, Dt::Pierce, id); }
            }
            GOLDDRAGON => {
                let a = p + f * 1.0 + up(2.55);
                let to = (eh - a).norm();
                let blue = br == 1;
                for _ in 0..3 {
                    let v = to * (self.rng.r(1.7, 2.2) * st.range) + v3(self.rng.r(-1.2, 1.2), self.rng.r(-0.6, 1.), self.rng.r(-1.2, 1.2));
                    self.fx.push(Fx { p: a, v, c: if blue { [0.25, 0.5, 1., 0.9] } else { [1., 0.52, 0.08, 0.9] }, size: 0.3, grow: 3.2, life: 0.5, max: 0.5, grav: 0., drag: 0.5, kind: 0, rot: 0. });
                }
                if man == 0 { self.lights.push(Light { p: a + f * 3., c: if blue { [1., 2., 6.] } else { [6., 3., 0.7] }, r: 9., t: 0.18, max: 0.18 }); }
                self.ev(Ev::Flame, p, 1.);
                for m in self.cone(p, f, st.range, 0.8, true) {
                    if blue { self.enemies[m].melt = 2.; }
                    self.hurt(m, st.dmg, if blue { Dt::Pierce } else { Dt::Fire }, id);
                    self.ignite(m, st.dmg * 2.2, 3.);
                }
            }
            BALLESTA | RAILGUN => {
                let rail = kind == RAILGUN;
                let a = p + f * if rail { 2.2 } else { 1. } + up(1.05);
                let l = self.line(p, f, st.range, if rail { 0.75 } else { 0.4 }, rail);
                for m in l { self.hurt(m, st.dmg, if rail || br == 1 { Dt::Pierce } else { Dt::Bullet }, id); }
                let e = p + f * st.range + up(0.8);
                if rail {
                    self.still(a, e, [0.35, 0.65, 1., 1.], 0.3, 0.32);
                    self.still(a, e, [1., 1., 1., 1.], 0.1, 0.22);
                    for j in 0..26 { let q = a + (e - a) * (j as f32 / 26.); let v = v3(self.rng.r(-1., 1.), self.rng.r(-0.3, 1.4), self.rng.r(-1., 1.)); self.fx.push(Fx { p: q, v, c: [0.4, 0.7, 1., 0.9], size: 0.1, grow: 0.1, life: 0.6, max: 0.6, grav: 0., drag: 1., kind: 0, rot: 0. }); }
                    self.lights.push(Light { p: a, c: [2., 4., 9.], r: 11., t: 0.25, max: 0.25 });
                    self.shake = (self.shake + 0.12).min(0.8);
                    self.ev(Ev::Zap, p, 2.);
                } else {
                    self.tracer(a, e, [0.95, 0.85, 0.6], 0.09);
                    self.ev(Ev::Bonk, p, 0.7);
                }
                self.ev(Ev::Sniper, p, 0.8);
            }
            TESLA => {
                self.chain(p + up(2.35), k, (3 + self.towers[i].lvl) + if br == 1 { 4 } else { 0 }, st.dmg, [0.45, 0.75, 1., 1.], id, 4.2);
                self.ev(Ev::Zap, p, 1.);
            }
            QUETZAL => {
                let n = if br == 1 { 16 } else { 7 };
                self.chain(p + up(2.9) + f * 0.6, k, n, st.dmg, [0.3, 1., 0.65, 1.], id, 5.5);
                let sky = eh + v3(0., 14., 0.) + self.jitter(2.);
                self.bolt(sky, eh, [0.6, 1., 0.8, 1.], 0.12);
                self.blast(ep, 1.6, st.dmg * 0.6, id, true, true, Dt::Pierce);
                self.ev(Ev::Zap, p, 1.4);
            }
            ICECREAM | BEES => {
                let bee = kind == BEES;
                for n in 0..if bee { 2 } else { 1 } {
                    let a = p + if bee { v3(self.rng.r(-0.6, 0.6), 0.9, self.rng.r(-0.6, 0.6)) } else { f * 0.8 + up(2.4) };
                    let v = if bee { v3(self.rng.r(-1., 1.), 1., self.rng.r(-1., 1.)) * 5. } else { f * 9. };
                    self.shots.push(Shot { kind: if bee { Sk::Bee } else { Sk::Scoop }, p: a, v, goal: eh, target: tid, dmg: st.dmg, splash: st.splash, t: 3. + n as f32 * 0.1, src: id, mega: br == 1, fire: 0. });
                }
                self.ev(if bee { Ev::Bees } else { Ev::Thump }, p, 0.4);
            }
            FLAK => {
                let a = p + f * 1.3 + s * if man % 2 == 0 { 0.3 } else { -0.3 } + up(1.3);
                self.tracer(a, eh, [1., 0.8, 0.4], 0.07);
                self.muzzle(a, 0.3);
                self.ev(Ev::Fifty, p, 0.8);
                self.fx.push(Fx { p: eh, v: up(0.4), c: [0.1, 0.09, 0.09, 0.7], size: 0.4, grow: 0.9, life: 0.7, max: 0.7, grav: 0., drag: 0., kind: 1, rot: self.time * 9. });
                self.fx.push(Fx { p: eh, v: up(0.), c: [1., 0.7, 0.3, 1.], size: 0.7, grow: 1., life: 0.07, max: 0.07, grav: 0., drag: 0., kind: 0, rot: 0. });
                self.blast(eh, st.splash, st.dmg, id, true, false, Dt::Blast);
            }
            MAGNET => {
                let e = &self.enemies[k];
                if e.lift > 0. { return; }
                let boss = ENEMIES[e.kind].boss;
                self.still(p + up(2.2) + f * 1.2, eh, [0.7, 0.5, 1., 0.9], 0.16, 0.5);
                self.ev(Ev::Magnet, ep, 1.);
                if boss { self.enemies[k].stun = 0.8; self.hurt(k, st.dmg, Dt::Pierce, id); } else { self.grab(k, 1.5, st.dmg * (1. + self.wave as f32 * 0.05), id, false); }
            }
            HARPOON => {
                self.still(p + up(1.1) + f, eh, [0.85, 0.78, 0.6, 1.], 0.04, 0.35);
                self.hurt(k, st.dmg, Dt::Pierce, id);
                self.knock(k, if br == 1 { 7.5 } else { 5. });
                if ENEMIES[self.enemies[k].kind].air { self.enemies[k].slow = 0.9; }
                self.puff(ep, 5, 0.8, [0.75, 0.68, 0.55, 0.5]);
                self.ev(Ev::Bonk, p, 1.);
            }
            DISCO => {
                let n = if br == 1 { 8 } else { 4 };
                let a = p + up(1.95);
                let l: Vec<usize> = { let mut l = self.cone(p, f, st.range, -1., true); l.sort_by(|&a, &b| self.enemies[b].s.total_cmp(&self.enemies[a].s)); l.truncate(n); l };
                for (j, m) in l.into_iter().enumerate() {
                    let c = [[1., 0.15, 0.6, 0.9], [0.2, 0.9, 1., 0.9], [1., 0.9, 0.2, 0.9], [0.4, 1., 0.3, 0.9]][(j + (self.time * 3.) as usize) % 4];
                    let b = Self::aim_p(&self.enemies[m]);
                    self.still(a, b, c, 0.05, 0.1);
                    let e = &mut self.enemies[m];
                    if ENEMIES[e.kind].foot && e.trip <= 0. && self.rng.f() < 0.012 { e.trip = 1.6; }
                    self.hurt(m, st.dmg, if br == 2 { Dt::Pierce } else { Dt::Bullet }, id);
                }
                self.ev(Ev::Laser, p, 0.6);
            }
            MINIGUN => {
                let a = p + f * 1.7 + up(1.05);
                let b = eh + self.jitter(0.3);
                self.tracer(a, b, [1., 0.75, 0.3], 0.07);
                if man == 0 { self.muzzle(a, 0.42); }
                let v = s * 1.8 + v3(self.rng.r(-0.4, 0.4), 2., self.rng.r(-0.4, 0.4));
                self.fx.push(Fx { p: p + up(1.), v, c: [1., 0.7, 0.25, 0.8], size: 0.035, grow: 0., life: 0.6, max: 0.6, grav: 9., drag: 0., kind: 2, rot: 0. });
                self.ev(Ev::Fifty, p, 0.8);
                self.hurt(k, st.dmg, Dt::Bullet, id);
                if br == 1 { self.enemies[k].melt = self.enemies[k].melt.max(0.6); }
            }
            TANQUE => {
                let a = p + f * 2.5 + up(0.8);
                self.shots.push(Shot { kind: Sk::Round, p: a, v: f * 34., goal: ep + v3(0., 0.4, 0.) + ev * (far / 34.), target: tid, dmg: st.dmg, splash: st.splash, t: 1.2, src: id, mega: false, fire: 0. });
                self.muzzle(a, 1.1);
                self.puff(a, 6, 0.9, [0.8, 0.74, 0.62, 0.5]);
                self.shake = (self.shake + 0.05).min(0.8);
                self.ev(Ev::Thump, p, 1.3);
            }
            _ => {}
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn throw(&mut self, sk: Sk, a: V3, ep: V3, ev: V3, t: f32, dmg: f32, splash: f32, src: u32, mega: bool, fire: f32) {
        self.lob(sk, a, v3(ep.x, 0., ep.z) + ev * (t * 0.9), t, dmg, splash, src, mega, fire);
    }
    /// Shots that end with something other than a plain explosion. True when it was handled here.
    pub(crate) fn land(&mut self, s: &Shot) -> bool {
        let p = v3(s.p.x, 0.1, s.p.z);
        match s.kind {
            Sk::Bottle => {
                self.ev(Ev::Splat, p, 1.);
                self.blast(p, s.splash, s.dmg, s.src, false, true, Dt::Fire);
                self.pools.push(Pool { p: v3(p.x, 0., p.z), r: s.splash, dps: s.fire * 2., t: 3.2, src: s.src, gas: false });
                self.lights.push(Light { p, c: [6., 2.6, 0.6], r: 6., t: 0.3, max: 0.3 });
                for _ in 0..14 { let (a, l) = (self.rng.r(0., TAU), self.rng.r(0.3, 0.6)); let v = v3(a.cos() * 3., self.rng.r(1., 4.), a.sin() * 3.); self.fx.push(Fx { p, v, c: [1., 0.45, 0.08, 1.], size: 0.4, grow: 0.8, life: l, max: l, grav: 3., drag: 1., kind: 0, rot: a }); }
            }
            Sk::Coconut => {
                self.ev(Ev::Bonk, p, 1.);
                self.blast(p, s.splash, s.dmg, s.src, false, true, Dt::Blast);
                self.shove(p, s.splash, 0.3, if s.mega { 1.1 } else { 0.55 });
                self.puff(p, 6, 0.7, [0.95, 0.92, 0.85, 0.7]);
            }
            Sk::Gas => {
                self.ev(Ev::Splat, p, 0.8);
                self.blast(p, s.splash, s.dmg, s.src, false, true, Dt::Pierce);
                self.pools.push(Pool { p: v3(p.x, 0., p.z), r: s.splash, dps: s.fire, t: 4., src: s.src, gas: true });
            }
            Sk::Scoop => {
                self.ev(Ev::Freeze, s.p, 1.);
                self.blast(s.p, s.splash, s.dmg, s.src, true, true, Dt::Blast);
                for e in &mut self.enemies {
                    let d = &ENEMIES[e.kind];
                    if e.hp <= 0. || (e.p - s.p).len() > s.splash + d.radius * 0.6 + 0.5 { continue; }
                    e.slow = e.slow.max(0.8);
                    if !d.boss && !d.air { let t = if s.mega { 2. } else { 0.95 }; e.stun = e.stun.max(t); e.ice = e.ice.max(t); }
                }
                for _ in 0..16 { let a = self.rng.r(0., TAU); let v = v3(a.cos() * 2.4, self.rng.r(0.5, 3.), a.sin() * 2.4); self.fx.push(Fx { p: s.p, v, c: [[1., 0.6, 0.8, 0.9], [0.7, 0.95, 1., 0.9]][(a * 9.) as usize % 2], size: 0.16, grow: 0.3, life: 0.6, max: 0.6, grav: 5., drag: 1., kind: 1, rot: a }); }
            }
            Sk::Bee => {
                if let Some(k) = self.enemies.iter().position(|e| e.id == s.target && e.hp > 0.) {
                    let e = &mut self.enemies[k];
                    if s.mega { e.poison = e.poison.max(s.dmg * 0.8); e.poison_t = 3.; e.lift_src = s.src; }
                    e.slow = e.slow.max(0.15);
                    self.hurt(k, s.dmg, Dt::Pierce, s.src);
                }
            }
            Sk::Nuke => {
                self.boom(p, s.splash * 0.9, true);
                self.blast(p, s.splash, s.dmg * (1. + self.wave as f32 * 0.03), s.src, true, true, Dt::Blast);
                if !s.mega { self.shake = 1.; for k in 0..5 { let a = k as f32 * 1.257; self.boom(p + v3(a.cos() * 2.6, 0., a.sin() * 2.6), 1.8, false); } }
            }
            _ => return false,
        }
        true
    }
    pub(crate) fn step_beams(&mut self, dt: f32) {
        let mut bs = std::mem::take(&mut self.beams);
        for b in &mut bs {
            b.t -= dt;
            if let Some(g) = self.crowd(2.5) {
                let d = g - b.p;
                let l = d.flat(v3(0., 0., 0.));
                b.p = b.p + d * ((6.5 * dt).min(l) / l.max(0.01));
            }
            b.tick -= dt;
            if b.tick <= 0. {
                b.tick = 0.1;
                self.blast(b.p, b.r + 0.4, b.dps * 0.12, b.src, false, true, Dt::Pierce);
                let rot = self.rng.r(0., TAU);
                self.marks.push(Mark { p: b.p, r: b.r * 0.6, t: 10., rot });
                if self.marks.len() > 70 { self.marks.remove(0); }
                self.ev(Ev::Laser, b.p, 1.);
            }
            for _ in 0..2 { let a = self.rng.r(0., TAU); let v = v3(a.cos() * 4., self.rng.r(1., 6.), a.sin() * 4.); self.fx.push(Fx { p: b.p, v, c: [1., 0.4, 0.2, 1.], size: 0.09, grow: 0., life: 0.4, max: 0.4, grav: 9., drag: 0.5, kind: 2, rot: 0. }); }
            self.lights.push(Light { p: b.p + v3(0., 1.5, 0.), c: [7., 2., 1.2], r: 9., t: 0.05, max: 0.05 });
        }
        bs.retain(|b| b.t > 0.);
        self.beams = bs;
        for g in &mut self.guests { g.t -= dt; }
        self.guests.retain(|g| g.t > 0.);
    }
    /// A spot on a random road, inside the picture.
    fn anywhere(&mut self) -> (usize, f32, V3) {
        let k = self.rng.i(self.map.paths.len());
        let (a, b) = (self.map.door() + 14., self.map.paths[k].len - 9.);
        let s = self.rng.r(a, b);
        (k, s, self.map.paths[k].at(s).0)
    }
    pub(crate) fn step_hazard(&mut self, dt: f32) {
        self.storm = (self.storm - dt).max(0.);
        let kind = INFO[self.map.id].hazard;
        if kind == Hazard::None || self.phase != Phase::Wave || self.wave < 2 { return; }
        self.hazard_t -= dt;
        if self.hazard_t > 0. || !self.enemies.iter().any(|e| !ENEMIES[e.kind].air && e.s > self.map.door() + 8.) { return; }
        self.hazard_t = self.rng.r(17., 26.);
        if !self.warned { self.warned = true; self.say(1, INFO[self.map.id].hint); }
        let power = self.hp_scale();
        let foot: Vec<usize> = (0..self.enemies.len()).filter(|&i| { let e = &self.enemies[i]; ENEMIES[e.kind].foot && e.hp > 0. && e.lift <= 0. && e.s > self.map.door() + 6. }).collect();
        let aim = foot.first().map(|&i| self.enemies[i].p);
        self.ev(Ev::Hazard, v3(0., 0., 0.), kind as u8 as f32);
        match kind {
            Hazard::Avalanche => {
                let (_, _, q) = self.anywhere();
                let c = aim.unwrap_or(q);
                for i in 0..self.enemies.len() {
                    let e = &mut self.enemies[i];
                    if ENEMIES[e.kind].air || (e.p.x - c.x).abs() > 6.5 { continue; }
                    if !ENEMIES[e.kind].boss { e.stun = e.stun.max(2.6); e.ice = 2.6; }
                    self.hurt(i, 45. * power, Dt::Blast, 0);
                }
                for k in 0..5 {
                    let (x, w) = (c.x - 5.6 + k as f32 * 2.8, self.rng.r(0., 6.));
                    let t = 2.3 + self.rng.r(0., 0.8);
                    self.guests.push(Guest { mesh: Mesh::Snowball, p: v3(x, 0., -34. - (k * 3 % 5) as f32 * 2.), yaw: w, t, max: t });
                }
                for k in 0..150 {
                    let z = -26. + (k as f32 / 150.) * 46.;
                    let p = v3(c.x + self.rng.r(-6.5, 6.5), self.rng.r(0.3, 1.6), z);
                    let l = 0.8 + k as f32 / 150. * 1.1;
                    let r = self.rng.r(0., 6.);
                    self.fx.push(Fx { p, v: v3(0., self.rng.r(0., 1.), 13.), c: [0.95, 0.97, 1., 0.85], size: 0.9, grow: 1.3, life: l, max: l, grav: 0., drag: 1.4, kind: 1, rot: r });
                }
                self.shake = 0.7;
            }
            Hazard::Crocs => {
                for &i in foot.iter().take(2) {
                    let e = &self.enemies[i];
                    let (p, yaw) = (e.p, e.yaw);
                    self.guests.push(Guest { mesh: Mesh::Croc, p: v3(p.x, 0., p.z), yaw: yaw + 2.4, t: 1.6, max: 1.6 });
                    self.hurt(i, 420. * power, Dt::Pierce, 0);
                    self.ev(Ev::Chomp, p, 1.);
                    self.puff(p, 10, 1., [0.45, 0.5, 0.35, 0.7]);
                }
            }
            Hazard::Eruption => {
                for n in 0..7 {
                    let (_, _, q) = self.anywhere();
                    let q = if n < 2 { aim.unwrap_or(q) } else { q };
                    self.lob(Sk::Lava, v3(-30. + n as f32, 17., -36.), q, 2.2 + n as f32 * 0.17, 115. * power, 2.4, 0, false, 16. * power);
                }
                self.shake = 0.6;
            }
            Hazard::Darts => {
                for n in 0..3 {
                    let (k, s, q) = self.anywhere();
                    let yaw = self.map.paths[k].at(s).1;
                    let d = v3(yaw.cos(), 0., -yaw.sin());
                    let q = if n == 0 { aim.unwrap_or(q) } else { q };
                    for j in 0..12 {
                        let o = v3(yaw.sin(), 0., yaw.cos()) * (j as f32 * 0.35 - 2.) + v3(0., 0.5 + (j % 3) as f32 * 0.3, 0.);
                        self.tracer(q + d * -5. + o, q + d * 5. + o, [0.9, 0.8, 0.5], 0.05);
                    }
                    self.blast(q, 2.6, 130. * power, 0, false, true, Dt::Pierce);
                    self.ev(Ev::Slash, q, 1.);
                }
            }
            Hazard::Tide => {
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    if ENEMIES[e.kind].air || e.p.z < 4. { continue; }
                    self.knock(i, 6.);
                    self.enemies[i].slow = 0.8;
                }
                for k in 0..9 { self.guests.push(Guest { mesh: Mesh::Wave, p: v3(-38. + k as f32 * 9.6, 0., 21.5 + (k * 5 % 3) as f32 * 0.5), yaw: 0., t: 3.6, max: 3.6 }); }
                for k in 0..170 {
                    let p = v3(self.rng.r(-36., 36.), 0.3, 24. - (k % 17) as f32 * 1.2);
                    let l = self.rng.r(0.9, 1.8);
                    let r = self.rng.r(0., 6.);
                    self.fx.push(Fx { p, v: v3(0., 0.7, -5. + (k % 5) as f32), c: [0.8, 0.95, 1., 0.3], size: 0.8, grow: 0.9, life: l, max: l, grav: 0.6, drag: 1., kind: 1, rot: r });
                }
            }
            Hazard::Lightning => {
                let mut l: Vec<usize> = (0..self.enemies.len()).filter(|&i| self.enemies[i].hp > 0. && self.enemies[i].s > self.map.door() + 5.).collect();
                l.sort_by(|&a, &b| ENEMIES[self.enemies[a].kind].foot.cmp(&ENEMIES[self.enemies[b].kind].foot).then(self.enemies[b].hp.total_cmp(&self.enemies[a].hp)));
                for &i in l.iter().take(4) {
                    let q = Self::aim_p(&self.enemies[i]);
                    self.bolt(q + v3(1.5, 16., -2.), q, [0.7, 0.8, 1., 1.], 0.2);
                    self.lights.push(Light { p: q, c: [9., 10., 14.], r: 16., t: 0.3, max: 0.3 });
                    if !ENEMIES[self.enemies[i].kind].boss { self.enemies[i].stun = 1.2; }
                    self.hurt(i, 190. * power, Dt::Pierce, 0);
                    self.ev(Ev::Zap, q, 2.);
                }
            }
            Hazard::Cart => {
                let k = self.rng.i(self.map.paths.len());
                let s = self.map.paths[k].len - 3.;
                let p = self.map.paths[k].at(s).0;
                self.hippos.push(Hippo { path: k, s, p, yaw: 0., dmg: 210. * power, sp: 13., phase: 0., left: 999., hit: vec![], glow: false, small: false, src: 0, cart: true });
            }
            Hazard::Ghosts => {
                for &i in foot.iter().take(9) {
                    let e = &mut self.enemies[i];
                    e.trip = e.trip.max(3.);
                    let p = e.p;
                    self.guests.push(Guest { mesh: Mesh::Calavera, p, yaw: self.enemies[i].yaw + PI, t: 3., max: 3. });
                    self.hurt(i, 40. * power, Dt::Pierce, 0);
                }
            }
            Hazard::Storm => self.storm = 8.,
            Hazard::Abduct => {
                if let Some(&i) = foot.get(self.rng.i(foot.len().max(1))) {
                    let p = self.enemies[i].p;
                    self.guests.push(Guest { mesh: Mesh::Saucer, p: v3(p.x, 8.5, p.z), yaw: 0., t: 2.6, max: 2.6 });
                    self.ev(Ev::Beam, p, 1.);
                    for j in (0..self.enemies.len()).filter(|&j| self.enemies[j].p.flat(p) < 1.8).collect::<Vec<_>>().into_iter().take(3) { if ENEMIES[self.enemies[j].kind].foot { self.grab(j, 1.7, 0., 0, true); } }
                }
            }
            Hazard::None => {}
        }
    }
}
