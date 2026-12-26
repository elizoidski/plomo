//! A simple player. Used by the balance tests and the title-screen demo.
use crate::data::*;
use crate::map::{HX, HZ};
use crate::math::*;
use crate::sim::*;

pub struct Bot {
    pub t: f32,
    rng: Rng,
    plan: usize,
    /// Card towers mixed into the plan.
    pub cards: Vec<usize>,
    /// 0..1: how good its placement is.
    pub skill: f32,
}
const PLAN: [usize; 26] = [
    SICARIO, SICARIO, FIFTY, GROW, SICARIO, RPG, HAZE, FIFTY, SNIPER, SAM, LAB, FLAME, MORTAR, RPG, FIFTY, SAM, HELI, SNIPER, HAZE, RPG, HIPPO, MORTAR,
    SAM, FIFTY, RPG, HELI,
];
impl Bot {
    pub fn new(seed: u64, skill: f32) -> Bot {
        Bot { t: 0., rng: Rng::new(seed), plan: 0, cards: vec![], skill }
    }
    /// Plays with ten random cards, for the title screen and for looking at late waves.
    pub fn all_cards(&mut self) {
        while self.cards.len() < 10 {
            let k = MACHETE + self.rng.i(SECRET - MACHETE);
            if !is_trap(k) && !self.cards.contains(&k) { self.cards.push(k); }
        }
    }
    fn spot(&mut self, g: &Game, k: usize) -> Option<(f32, f32)> {
        let mut best = (-1., None);
        let tries = (20. + 100. * self.skill) as usize;
        for _ in 0..tries {
            let (x, z) = (self.rng.r(-HX, HX), self.rng.r(-HZ, HZ));
            if g.blocked(k, x, z).is_some() { continue; }
            let q = v3(x, 0., z);
            let s = if is_support(k) && k != TACO && k != MARIACHI { g.map.road(x, z).min(12.) } else if k == SAM || k == FLAK {
                // Aircraft ignore the road and fly straight at the stash.
                let p = &g.map.paths[self.rng.i(g.map.paths.len())];
                let far = g.map.id > 2 && g.map.stash.len() > 9.;
                let to = if far { g.map.stash * -1. } else { p.at(g.map.door()).0 - g.map.stash };
                40. - (g.map.stash + to.norm() * 7.).flat(q)
            } else {
                let r = TOWERS[k].range.max(6.) * 0.9;
                let mut s = 0.;
                for p in &g.map.paths {
                    for (i, a) in p.p.iter().enumerate().step_by(6) {
                        if a.flat(q) < r && a.flat(q) > TOWERS[k].min { s += 1. + i as f32 / p.p.len() as f32; }
                    }
                }
                s
            };
            if s > best.0 { best = (s, Some((x, z))); }
        }
        best.1
    }
    pub fn act(&mut self, g: &mut Game, dt: f32) {
        self.t -= dt;
        if self.t > 0. { return; }
        self.t = 0.6;
        if matches!(g.phase, Phase::Won | Phase::Lost) { return; }
        // Spend. Alternate between the plan and upgrades.
        let mut want = PLAN[self.plan % PLAN.len()];
        if !self.cards.is_empty() && self.plan > 2 && self.plan % 3 != 0 { want = self.cards[self.plan * 7 % self.cards.len()]; }
        let up = (0..g.towers.len())
            .filter(|&i| g.towers[i].lvl < 3 && !is_trap(g.towers[i].kind))
            .map(|i| (g.up_cost(&g.towers[i]), i))
            .min();
        let first_up = self.plan >= 4 && up.is_some_and(|u| (u.0 as f32) < g.cost(want) as f32 * 1.4) && self.rng.f() < 0.5;
        if first_up {
            let (c, i) = up.unwrap();
            if g.cash >= c as f32 {
                let b = 1 + self.rng.i(2);
                g.upgrade(i, b);
            }
        } else if g.cash >= g.cost(want) as f32 && g.towers.len() < 34 {
            if let Some((x, z)) = self.spot(g, want) {
                if g.build(want, x, z).is_ok() { self.plan += 1; }
            } else { self.plan += 1; }
        } else if g.towers.len() >= 34 {
            self.plan = 4;
            if let Some((c, i)) = up { if g.cash >= c as f32 { let b = 1 + self.rng.i(2); g.upgrade(i, b); } }
        }
        if g.stash > 34 && (g.price >= 42 || g.stash > 50) { g.ship(8); }
        if g.heat > 3. && g.cash > g.bribe as f32 * 3. { g.power(3, g.map.stash); }
        if g.phase == Phase::Wave && g.enemies.len() > 7 {
            let q = g.enemies.iter().filter(|e| !ENEMIES[e.kind].air).max_by(|a, b| a.s.total_cmp(&b.s)).map(|e| (e.p, e.s));
            if let Some((p, s)) = q {
                if s > 45. { g.power(0, p); }
                if s > 60. && g.cash > 200. { g.power(1, p); }
                if g.stash > 20 && s > 70. { g.power(2, p); }
            }
        }
        if g.phase == Phase::Build && (g.countdown < 20. && g.countdown > 0. || g.wave == 0 && self.plan >= 3) { g.start_wave(); }
    }
}
