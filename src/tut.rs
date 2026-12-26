//! Tío Skeeter's tutorial script and his one-off comments.
use crate::data::*;
use crate::sim::*;

/// (voice clip, what he says, what the player has to do or "" for a Next button)
pub static LINES: [(&str, &str, &str); 13] = [
    ("t1", "Buenas noches, jefe. I am Tío Skeeter. Forty years I have worked this business, and I still have most of my teeth. Siéntate. I teach you.", ""),
    ("t2", "You see those bricks by the hacienda? That is la mercancía. If they take it all, adiós, we are finished.", ""),
    ("t3", "Look around, amigo. Drag to move, scroll to get close. Despacio. A smart man knows his own land.", "Move the camera"),
    ("t4", "Now, muchachos! Pick the Sicarios down there and put them next to the road. ¡Ándale, ándale!", "Build Sicarios by the road"),
    ("t5", "¡Muy bien! One more. The fifty cal. She is loud, she is angry, she reminds me of my ex-wife. Put her by a curve.", "Build a Fifty Cal"),
    ("t6", "Here comes la policía. Take a breath, jefe, then send the first wave.", "Press Send wave"),
    ("t7", "They grab the bricks and run, ¡los ladrones! Shoot the runner, and the brick comes home.", "Survive the wave"),
    ("t8", "Not bad, amigo! Now spend the dinero. Click on your sicarios and upgrade them.", "Upgrade a build"),
    ("t9", "A full stash is bonito, but bricks do not pay the rent. Ship some on the plane. The price goes up, the price goes down, like my knees.", "Ship some bricks"),
    ("t10", "Careful with the heat, eh? More stars, more policía. When it is too hot, you bribe somebody. Everybody has a price, amigo.", ""),
    ("t11", "You have powers also. The avioneta drops bombs. And if you throw money on the ground, they stop to pick it up. Every time! Qué tontos.", ""),
    ("t12", "And that one in the white suit, that is you. El jefe. Send him where the fighting is, and the muchachos shoot faster.", "Move El Jefe"),
    ("t13", "That is everything I know. Well, everything that is legal to say. Vaya con Dios, sobrino.", ""),
];
pub static BARKS: [(&str, &str); 11] = [
    ("", ""),
    ("b1", "Helicopter, jefe. Mira, look up. Rifles and rockets can hit it. The mortar cannot."),
    ("b2", "Ay, Dios mío. They brought a tank. Rockets, jefe, rockets!"),
    ("b3", "Madre de Dios. That one is big. Use everything, jefe, everything!"),
    ("b4", "Jefe, the stash is almost gone! ¡No me hagas esto!"),
    ("b5", "Se acabó, jefe. It is over. Come, we go live with my sister."),
    ("b6", "We did it, jefe. ¡Viva el jefe! Tonight, tequila for everybody. And a sandwich for Tío Skeeter."),
    ("b7", "Who bought a hippo? Qué locura. I love him."),
    ("b8", "Some of these people are not tourists, jefe. Undercover! The sniper can see them."),
    ("b9", "The heat is too much, jefe. Pay somebody, rápido."),
    ("b10", "¡Eso! Another day, another funeral that is not ours."),
];

pub struct Tut {
    pub step: usize,
    pub on: bool,
    pub moved: f32,
    ups: u32,
    goal: (f32, f32),
}
impl Tut {
    pub fn new(on: bool) -> Tut {
        Tut { step: 0, on, moved: 0., ups: 0, goal: (0., 0.) }
    }
    fn levels(g: &Game) -> u32 {
        g.towers.iter().map(|t| t.lvl as u32).sum()
    }
    fn enter(&mut self, g: &mut Game) {
        // Make sure each lesson can actually be done.
        let need = match self.step { 3 => 340., 4 => 240., 7 => 80., _ => 0. };
        g.cash = g.cash.max(need);
        if self.step == 8 { g.stash = g.stash.max(12); }
        self.ups = Self::levels(g);
        self.goal = (g.patron.goal.x, g.patron.goal.z);
        self.moved = 0.;
        g.ev(Ev::Say, crate::math::v3(0., 0., 0.), self.step as f32);
    }
    pub fn start(&mut self, g: &mut Game) {
        self.enter(g);
    }
    pub fn next(&mut self, g: &mut Game) {
        self.step += 1;
        if self.step >= LINES.len() {
            self.on = false;
            g.countdown = 45.;
        } else {
            self.enter(g);
        }
    }
    pub fn tick(&mut self, g: &mut Game) {
        if !self.on { return; }
        if g.phase == Phase::Build { g.countdown = -1.; }
        if g.phase == Phase::Lost { self.on = false; return; }
        let done = match self.step {
            2 => self.moved > 160.,
            3 => g.towers.iter().any(|t| t.kind == SICARIO),
            4 => g.towers.iter().any(|t| t.kind == FIFTY),
            5 => g.phase == Phase::Wave,
            6 => g.phase == Phase::Build && g.wave >= 1,
            7 => Self::levels(g) > self.ups,
            8 => g.planes.iter().any(|p| p.cargo > 0),
            11 => (g.patron.goal.x, g.patron.goal.z) != self.goal,
            _ => false,
        };
        if done { self.next(g); }
    }
}
