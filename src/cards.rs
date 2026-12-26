//! Unlocking builds with card packs. Packs cost pesos, which only come from playing.
//! The chances never change and the page always shows the real ones, from this file.
//! A card is any build of its kind, so duplicates happen. A duplicate is a gold star for
//! the one you own. Builds with every star no longer come up, and a card that is certain
//! after a dry spell is always a new build while there is one, so no pack is ever wasted.
use crate::data::*;
use crate::math::Rng;

pub const PRICE: u32 = 50;
pub const PER_PACK: usize = 3;
/// Kinds of card: 1 common, 2 uncommon, 3 rare, 4 epic, 5 legendary, 6 mythic, 7 secret.
pub const KINDS: usize = 7;
/// Chance of each secret build, in percent, on every card.
pub const SECRET_EACH: f32 = 0.1;
/// Chance of each kind of card, in percent.
pub const ODDS: [f32; KINDS] = [42., 28., 17., 9., 2.7, 0.8, SECRET_EACH * 5.];
/// The last card of every pack is at least this kind.
pub const LAST: u8 = 3;
/// A pack with no epic or better counts toward this; the pack that reaches it has one for sure.
pub const PITY: u32 = 4;
/// The same for secret builds: this many packs without one, and the next is certain.
pub const PITY_SECRET: u32 = 100;
pub const MAX_STARS: u8 = 3;
/// Pesos back when a card has nothing left to give.
pub const REFUND: u32 = 25;

/// What somebody owns: 0 not yet, 1 owned, 2 to 4 owned with one to three gold stars.
pub type Own = [u8; N_TOWERS];

#[rustfmt::skip]
static KIND: [u8; N_TOWERS] = [
    0, 0, 0, 0, 0, 0, 0, 1, 4, 4, 0, 2, 0,
    1, 2, 1, 2, 1, 1, 1, 1, 2, 2, 2, 2,
    3, 3, 3, 3, 2, 3, 3, 3, 2, 2, 2,
    4, 4, 4, 4, 4, 4, 4, 3, 5, 5, 5, 6, 6, 6,
    1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3,
    4, 4, 4, 4, 4, 4, 5, 5, 5, 6, 7, 7, 7, 7, 7,
];
pub fn tier(k: usize) -> u8 { KIND[k] }
pub fn starters(own: &mut Own) { for k in 0..N_TOWERS { if KIND[k] == 0 { own[k] = own[k].max(1); } } }
fn left(own: &Own, t: u8) -> Vec<usize> { (0..N_TOWERS).filter(|&k| own[k] == 0 && KIND[k] == t).collect() }
/// Builds of a kind that still have a star to give. The first builds join once every common one is found.
fn open_to(own: &Own, t: u8) -> Vec<usize> { let all = left(own, t).is_empty(); (0..N_TOWERS).filter(|&k| own[k] <= MAX_STARS && (KIND[k] == t || t == 1 && all && KIND[k] == 0)).collect() }

/// Real chances of a card when it has to be at least kind `floor`. Secrets keep theirs.
pub fn odds(own: &Own, floor: u8) -> [f32; KINDS] {
    let mut o = [0.; KINDS];
    let secret = open_to(own, 7).len() as f32 * SECRET_EACH;
    if floor >= 7 && secret > 0. { o[6] = 100.; return o; }
    for t in (floor as usize).min(6)..=6 { o[t - 1] = ODDS[t - 1]; }
    let s: f32 = o.iter().sum();
    o.iter_mut().for_each(|x| *x *= (100. - secret) / s);
    o[6] = secret;
    o
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Card {
    New(usize),
    /// A gold star for a build you own.
    Star(usize),
    Pesos(u8),
}
impl Card {
    pub fn kind(self) -> u8 { match self { Card::New(k) | Card::Star(k) => tier(k), Card::Pesos(t) => t } }
}
fn draw(own: &Own, floor: u8, sure: bool, r: &mut Rng) -> Card {
    let o = odds(own, floor);
    let mut x = r.f() * 100.;
    let mut t = 0;
    for (i, c) in o.iter().enumerate() {
        if *c <= 0. { continue; }
        t = i as u8 + 1;
        if x < *c { break; }
        x -= c;
    }
    let fresh = left(own, t);
    let l = if sure && !fresh.is_empty() { fresh } else { open_to(own, t) };
    if l.is_empty() { return Card::Pesos(t); }
    let k = l[r.i(l.len())];
    if own[k] == 0 { Card::New(k) } else { Card::Star(k) }
}
/// Packs without luck so far.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Dry { pub epic: u32, pub secret: u32 }
/// Opens a pack and adds it to what you own. Cards come weakest first.
pub fn open(own: &mut Own, dry: &mut Dry, r: &mut Rng) -> Vec<Card> {
    starters(own);
    let mut v: Vec<Card> = vec![];
    for i in 0..PER_PACK {
        let last = i == PER_PACK - 1;
        // The best new build in this pack so far.
        let best = v.iter().filter(|c| matches!(c, Card::New(_))).map(|c| c.kind()).max().unwrap_or(0);
        let floor = if !last { 1 } else if dry.secret + 1 >= PITY_SECRET && best < 7 { 7 } else if dry.epic + 1 >= PITY && best < 4 { 4 } else { LAST };
        let c = draw(own, floor, floor > LAST, r);
        if let Card::New(k) | Card::Star(k) = c { own[k] += 1; }
        v.push(c);
    }
    v.sort_by_key(|c| c.kind());
    let best = v.last().map_or(0, |c| c.kind());
    dry.epic = if best >= 4 { 0 } else { dry.epic + 1 };
    // Only a secret build that is new ends the wait for one.
    dry.secret = if v.iter().any(|c| matches!(c, Card::New(k) if tier(*k) == 7)) || left(own, 7).is_empty() { 0 } else { dry.secret + 1 };
    v
}
/// What the page keeps, as text: "build:value,build:value;epic;secret".
pub fn read(s: &str) -> (Own, Dry) {
    let mut own = [0; N_TOWERS];
    let mut p = s.split(';');
    for q in p.next().unwrap_or("").split(',') {
        let mut n = q.split(':').map(|x| x.trim().parse::<usize>());
        if let (Some(Ok(k)), Some(Ok(v))) = (n.next(), n.next()) { if k < N_TOWERS { own[k] = v.min(MAX_STARS as usize + 1) as u8; } }
    }
    starters(&mut own);
    let mut n = || p.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    let dry = Dry { epic: n(), secret: n() };
    (own, dry)
}
/// Pesos for holding out through a wave.
pub fn pay(wave: u32, diff: usize) -> u32 {
    ((14 + wave.min(30) * 3) as f32 * [0.8, 1.0, 1.3][diff.min(2)]) as u32 + if wave % 5 == 0 { 40 } else { 0 } + if wave == FINAL_WAVE { 250 } else { 0 }
}
