//! Balance tables and text: towers, enemies, powers, waves.
use crate::math::Rng;

pub struct TowerDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: i32,
    pub range: f32,
    pub min: f32,
    pub dmg: f32,
    pub every: f32,
    pub splash: f32,
    pub air: bool,
    pub ground: bool,
    pub radius: f32,
    pub hp: f32,
    pub branch: [(&'static str, &'static str); 2],
    /// 0 starter, 1 common, 2 rare, 3 epic, 4 legendary (the super rares).
    pub tier: u8,
    /// For card towers: damage, range and reload multipliers of each branch.
    pub mul: [[f32; 3]; 2],
}
pub const SICARIO: usize = 0;
pub const FIFTY: usize = 1;
pub const RPG: usize = 2;
pub const SNIPER: usize = 3;
pub const FLAME: usize = 4;
pub const MORTAR: usize = 5;
pub const SAM: usize = 6;
pub const HAZE: usize = 7;
pub const HELI: usize = 8;
pub const HIPPO: usize = 9;
pub const GROW: usize = 10;
pub const LAB: usize = 11;
pub const MINE: usize = 12;
pub const MACHETE: usize = 13;
pub const ESCOPETA: usize = 14;
pub const ABUELA: usize = 15;
pub const PINATA: usize = 16;
pub const CACTUS: usize = 17;
pub const COCO: usize = 18;
pub const NAILS: usize = 19;
pub const BOOMBOX: usize = 20;
pub const WATER: usize = 21;
pub const TACO: usize = 22;
pub const DOGS: usize = 23;
pub const BALLESTA: usize = 24;
pub const TESLA: usize = 25;
pub const ICECREAM: usize = 26;
pub const BEES: usize = 27;
pub const MARIACHI: usize = 28;
pub const FLAK: usize = 29;
pub const ACID: usize = 30;
pub const MAGNET: usize = 31;
pub const CROCPIT: usize = 32;
pub const HARPOON: usize = 33;
pub const LAUNDRY: usize = 34;
pub const CHILE: usize = 35;
pub const DISCO: usize = 36;
pub const MINIGUN: usize = 37;
pub const TREBUCHET: usize = 38;
pub const JAGUAR: usize = 39;
pub const DRONES: usize = 40;
pub const KATYUSHA: usize = 41;
pub const TANQUE: usize = 42;
pub const RADAR: usize = 43;
pub const RAILGUN: usize = 44;
pub const SILO: usize = 45;
pub const GOLDDRAGON: usize = 46;
pub const QUETZAL: usize = 47;
pub const OJO: usize = 48;
pub const PLATILLO: usize = 49;
pub const RESORTERA: usize = 50;
pub const CHANCLA: usize = 51;
pub const GANSOS: usize = 52;
pub const LLANTAS: usize = 53;
pub const CASTILLO: usize = 54;
pub const RANA: usize = 55;
pub const MELAZA: usize = 56;
pub const COBRAS: usize = 57;
pub const PISTOLERO: usize = 58;
pub const CAMPANA: usize = 59;
pub const SOLAR: usize = 60;
pub const LUCHADOR: usize = 61;
pub const CHUPA: usize = 62;
pub const AGUILAS: usize = 63;
pub const NITRO: usize = 64;
pub const BOLA: usize = 65;
pub const TRUCK: usize = 66;
pub const VOLCAN: usize = 67;
pub const DIRIGIBLE: usize = 68;
pub const TORNADO: usize = 69;
pub const AZUCAR: usize = 70;
pub const TREN: usize = 71;
pub const PULPO: usize = 72;
pub const CUERNO: usize = 73;
pub const TIEMPO: usize = 74;
pub const PARCA: usize = 75;
pub const CERBERO: usize = 76;
pub const PUERTA: usize = 77;
pub const TITAN: usize = 78;
pub const SOLNEGRO: usize = 79;
pub const N_TOWERS: usize = 80;
/// The first of the five secret builds.
pub const SECRET: usize = PARCA;
/// Things that are buried in the road instead of built beside it.
pub fn is_trap(k: usize) -> bool { k == MINE || k == NAILS }
/// Builds that never shoot, so aiming options make no sense for them.
pub fn is_support(k: usize) -> bool { matches!(k, GROW | LAB | LAUNDRY | TACO | MARIACHI | RADAR) }

macro_rules! t {
    ($n:expr, $d:expr, $c:expr, $r:expr, $min:expr, $dm:expr, $ev:expr, $s:expr, $a:expr, $g:expr, $rad:expr, $hp:expr, $b0:expr, $b1:expr) => {
        TowerDef { name: $n, desc: $d, cost: $c, range: $r, min: $min, dmg: $dm, every: $ev, splash: $s, air: $a, ground: $g, radius: $rad, hp: $hp, branch: [$b0, $b1], tier: 0, mul: [[1.; 3]; 2] }
    };
}
macro_rules! c {
    ($tier:expr, $n:expr, $d:expr, $c:expr, r $r:expr, $min:expr, d $dm:expr, $ev:expr, s $s:expr, $a:expr, $g:expr, $rad:expr, $hp:expr, $n0:expr, $d0:expr, $m0:expr, $n1:expr, $d1:expr, $m1:expr) => {
        TowerDef { name: $n, desc: $d, cost: $c, range: $r, min: $min, dmg: $dm, every: $ev, splash: $s, air: $a, ground: $g, radius: $rad, hp: $hp, branch: [($n0, $d0), ($n1, $d1)], tier: $tier, mul: [$m0, $m1] }
    };
}
pub static TOWERS: [TowerDef; N_TOWERS] = [
    t!("Sicarios", "Three riflemen behind sandbags. Cheap, quick, and they can shoot at aircraft.", 100, 7.5, 0., 9., 0.24, 0., true, true, 1.35, 240.,
        ("Grenadiers", "They also lob grenades into crowds."), ("Blood Money", "Every kill by this squad pays 75% more.")),
    t!("Fifty Cal", "Heavy machine gun. Chews through crowds, struggles with thick armor.", 240, 8.5, 0., 17., 0.12, 0., true, true, 1.35, 340.,
        ("Twin Fifties", "A second gun. Fires twice as fast."), ("Incendiary Belt", "Rounds set targets on fire and bite through armor.")),
    t!("Rocket Crew", "RPG team. Slow, splashy, and very bad news for armor and helicopters.", 300, 10.5, 0., 105., 1.9, 2.3, true, true, 1.35, 280.,
        ("Triple Tube", "Launches three rockets per salvo."), ("Thermobaric", "Huge blast that leaves the ground burning.")),
    t!("Lookout", "Sniper tower with the longest reach. Spots undercover agents.", 280, 17., 0., 190., 2.3, 0., true, true, 1.2, 220.,
        ("Golden Barrett", "Ignores armor and hits far harder."), ("Headhunter", "Finishes off anyone below 25% health. Bosses take double.")),
    t!("Dragon", "Flamethrower. Short reach, but it cooks everything in front of it.", 260, 5.4, 0., 9., 0.09, 0., false, true, 1.2, 380.,
        ("Napalm", "Leaves burning ground behind."), ("Blue Flame", "Longer reach and hot enough to melt armor.")),
    t!("Mortar Pit", "Lobs shells across the map. Cannot hit aircraft or anything close.", 380, 21., 6., 125., 3.3, 3.2, false, true, 1.35, 240.,
        ("Cluster Shells", "Each shell scatters five bomblets."), ("Big Bertha", "One monstrous shell. Slower, much bigger.")),
    t!("Stinger Site", "Homing missiles. Aircraft only, and it rarely misses.", 320, 16., 0., 165., 1.5, 1.7, true, false, 1.3, 260.,
        ("Missile Swarm", "Four missiles at a time."), ("Bunker Buster", "Can lock on to ground vehicles too.")),
    t!("Haze Vent", "Pumps out house-blend fog. Slows them down, and some forget which way they were going.", 260, 5.8, 0., 6., 0.5, 0., false, true, 1.2, 300.,
        ("Bad Trip", "Hallucinating enemies attack each other."), ("Couch Lock", "Far heavier slow and a wider cloud.")),
    t!("Helipad", "Your own attack helicopter. It hunts anything near its pad.", 900, 20., 0., 16., 0.09, 0., true, true, 2.1, 420.,
        ("Second Bird", "Adds another helicopter."), ("Rocket Pods", "Adds rocket salvos against armor.")),
    t!("Hippo Pen", "Imported at great expense. Charges down the road and flattens everybody.", 650, 0., 0., 230., 13., 0., false, true, 1.8, 450.,
        ("Nose Candy", "The hippo got into the product. Faster, angrier, glowing."), ("The Herd", "Releases three at once.")),
    t!("Grow House", "Adds 2 bricks to the stash every wave. Raises heat a little.", 260, 0., 0., 0., 0., 0., false, false, 1.6, 260.,
        ("Hydroponics", "Three more bricks every wave."), ("Low Profile", "Adds no heat at all, plus one more brick.")),
    t!("Powder Lab", "Adds 4 bricks to the stash every wave. Raises heat a lot.", 560, 0., 0., 0., 0., 0., false, false, 1.7, 300.,
        ("Purest Cut", "All shipments sell for 15% more."), ("Night Shift", "Four more bricks every wave.")),
    t!("Road Mine", "Bury it in the road. One big surprise.", 45, 0., 0., 330., 0., 3.0, false, true, 0.7, 1., ("", ""), ("", "")),
    // ---- common cards ----
    c!(1, "Machete Crew", "Three cousins with garden tools. Up close, nobody argues.", 130, r 3.6, 0., d 40., 0.36, s 0., false, true, 1.3, 520.,
        "Butchers", "Slower swings that leave deep cuts.", [2.0, 1.1, 1.35], "Whirlwind", "They never stop swinging.", [0.85, 1.25, 0.5]),
    c!(1, "La Escopeta", "Shotgun pair. Hits everybody in a wide cone and shoves them back.", 170, r 5.6, 0., d 60., 1.0, s 0., true, true, 1.3, 320.,
        "Dragon's Breath", "Flaming shells set the whole crowd on fire.", [1.25, 1.1, 1.0], "Double Barrel", "Two blasts, twice the shove.", [1.05, 1.0, 0.52]),
    c!(1, "Abuelita", "She knits. She rocks. She throws flaming bottles with terrifying accuracy.", 210, r 9.5, 0., d 46., 2.3, s 1.9, false, true, 1.25, 260.,
        "Abuela's Recipe", "A bigger, hotter puddle of fire.", [1.8, 1.1, 1.0], "Both Hands", "She throws twice as often. Do not ask how.", [0.95, 1.05, 0.5]),
    c!(1, "Piñata", "They have to hit it. It is the law. Everyone on foot stops, then it pops.", 180, r 4.6, 0., d 40., 8.5, s 0., false, true, 1.1, 300.,
        "Party Size", "A wider party, and they stay longer.", [1.4, 1.4, 1.0], "Fireworks Inside", "The candy explodes.", [5.0, 1.1, 0.95]),
    c!(1, "Cactus Launcher", "Fires needles in threes. They slow down and bleed.", 160, r 8.0, 0., d 13., 0.62, s 0., true, true, 1.2, 280.,
        "Saguaro Grande", "Long needles go straight through armor.", [1.9, 1.25, 1.0], "Prickly Storm", "Far more needles.", [0.9, 1.0, 0.46]),
    c!(1, "Coconut Cannon", "It is a hollow log full of coconuts. Bonk. They need a moment after.", 200, r 11.0, 0., d 78., 1.7, s 1.5, false, true, 1.25, 280.,
        "Coco Loco", "Heavier coconuts, longer naps.", [1.7, 1.1, 1.0], "Rapid Bonk", "Twice the coconuts.", [0.9, 1.0, 0.5]),
    c!(1, "Nail Strip", "Lay it on the road. Tires pop, boots regret everything. Wears out in time.", 60, r 1.0, 0., d 34., 0.5, s 0., false, true, 0.8, 1., "", "", [1.; 3], "", "", [1.; 3]),
    c!(1, "El Boombox", "The bass pushes people backwards. The neighbors have complained.", 230, r 5.0, 0., d 17., 1.5, s 0., false, true, 1.3, 340.,
        "Subwoofer", "A much harder shove.", [1.9, 1.1, 1.0], "Wall of Sound", "Bigger reach, faster beat.", [1.1, 1.35, 0.7]),
    c!(1, "Water Cannon", "A fire hose with a grudge. Pushes the front of the line back down the road.", 220, r 7.0, 0., d 5.5, 0.1, s 0., false, true, 1.25, 360.,
        "Fire Main", "Pressure turned all the way up.", [2.4, 1.15, 1.0], "Ice Water", "Cold enough to slow them to a crawl.", [1.3, 1.1, 1.0]),
    c!(1, "Taco Truck", "A fed crew shoots faster. Boosts every build nearby.", 260, r 6.5, 0., d 0., 0., s 0., false, false, 1.5, 420.,
        "Extra Salsa", "An even bigger boost.", [1.5, 1.0, 1.0], "Two Windows", "Feeds a much wider area.", [1.0, 1.45, 1.0]),
    c!(1, "Guard Dogs", "Three good boys with bad manners. They chase whoever comes close.", 240, r 9.0, 0., d 30., 0.5, s 0., false, true, 1.3, 300.,
        "Big Bites", "Bites that keep hurting.", [1.9, 1.0, 1.0], "The Whole Litter", "Five dogs instead of three.", [1.05, 1.15, 0.95]),
    c!(1, "Ballesta", "A giant crossbow. One bolt goes through everybody in the line.", 230, r 12.0, 0., d 160., 2.2, s 0., false, true, 1.25, 260.,
        "Tank Bolt", "Armor stops mattering.", [2.1, 1.1, 1.1], "Repeater", "Reloads in half the time.", [0.95, 1.05, 0.48]),
    // ---- rare cards ----
    c!(2, "Tesla Coil", "Lightning that jumps from one to the next. Stops engines too.", 380, r 6.8, 0., d 52., 0.85, s 0., true, true, 1.25, 320.,
        "Overload", "Jumps to four more targets.", [1.15, 1.1, 0.95], "High Voltage", "Fewer sparks, far more hurt.", [2.0, 1.1, 1.0]),
    c!(2, "Paletero", "Ice cream truck. Direct hit with a frozen scoop and they stop to think about it.", 340, r 8.5, 0., d 34., 1.6, s 1.7, true, true, 1.45, 380.,
        "Brain Freeze", "Frozen for twice as long.", [1.5, 1.1, 1.0], "Rainbow Swirl", "Scoops fly twice as fast.", [1.0, 1.1, 0.5]),
    c!(2, "Bee Hives", "The bees find you. On foot, in a truck, in a helicopter. The bees find you.", 330, r 9.5, 0., d 17., 0.38, s 0., true, true, 1.25, 260.,
        "Africanized", "Meaner bees with a sting that lingers.", [1.9, 1.05, 1.0], "Third Hive", "Twice as many bees.", [0.95, 1.15, 0.5]),
    c!(2, "Mariachi", "Nothing hits harder than a man with a soundtrack. Nearby builds do more damage.", 420, r 6.5, 0., d 0., 0., s 0., false, false, 1.5, 320.,
        "El Corrido", "They sing about you. Everybody hits even harder.", [1.6, 1.0, 1.0], "Louder", "They can be heard much farther away.", [1.0, 1.5, 1.0]),
    c!(2, "Quad Flak", "Four barrels pointed at the sky. Aircraft only, and it empties the sky.", 360, r 14.0, 0., d 42., 0.24, s 1.8, true, false, 1.3, 340.,
        "Proximity Fuse", "Bigger bursts.", [1.6, 1.1, 1.0], "Hot Barrels", "Fires nearly twice as fast.", [1.0, 1.05, 0.55]),
    c!(2, "Acid Sprayer", "Eats armor. Anything it touches takes more damage from everyone.", 350, r 5.6, 0., d 11., 0.1, s 0., false, true, 1.25, 340.,
        "Royal Water", "Melts almost all armor.", [1.7, 1.1, 1.0], "Long Hose", "Much longer reach.", [1.15, 1.5, 1.0]),
    c!(2, "Scrap Magnet", "Picks up cars. Puts them down again, harder.", 440, r 8.0, 0., d 460., 4.6, s 0., false, true, 1.4, 420.,
        "Junkyard Drop", "From much higher up.", [2.2, 1.0, 1.1], "Fast Crane", "Grabs twice as often.", [1.0, 1.1, 0.5]),
    c!(2, "Croc Pit", "One bite, one policeman. Then he needs a nap.", 400, r 3.8, 0., d 900., 3.8, s 0., false, true, 1.6, 480.,
        "Big Pedro", "Pedro can eat a car.", [4.0, 1.15, 1.1], "Twins", "Two crocs, half the wait.", [1.0, 1.1, 0.5]),
    c!(2, "Harpoon", "Hooks somebody at the front and drags them back where they came from.", 360, r 12.0, 0., d 170., 3.8, s 0., true, true, 1.25, 280.,
        "White Whale", "Hits like a truck. Drags trucks.", [2.4, 1.1, 1.05], "Quick Winch", "Throws twice as often.", [0.95, 1.05, 0.5]),
    c!(2, "Laundromat", "Very clean money at the end of every wave. Cools the heat a little as well.", 420, r 0., 0., d 0., 0., s 0., false, false, 1.7, 320.,
        "Franchise", "Pays far more each wave.", [1.7, 1.0, 1.0], "Front Business", "Cools the heat much more.", [1.1, 1.0, 1.0]),
    c!(2, "Habanero Gas", "Lobs a cloud that hurts to look at. Poisons and slows anyone inside.", 370, r 10.5, 0., d 26., 2.6, s 2.5, false, true, 1.25, 280.,
        "Ghost Pepper", "Much stronger poison.", [2.1, 1.05, 1.0], "Whole Harvest", "Clouds twice as often.", [1.0, 1.1, 0.5]),
    // ---- epic cards ----
    c!(3, "Laser Disco", "Every mirror is a laser. Some of them start dancing and forget why they came.", 720, r 7.6, 0., d 17., 0.09, s 0., true, true, 1.35, 380.,
        "Studio 54", "Twice the lasers.", [1.1, 1.1, 0.9], "Burning Up", "Lasers hot enough to cut armor.", [2.0, 1.1, 1.0]),
    c!(3, "Minigun", "Six barrels, no patience. Takes a second to spin up, then there is only noise.", 760, r 9.5, 0., d 17., 0.05, s 0., true, true, 1.35, 480.,
        "Tungsten", "Rounds that ignore most armor.", [1.55, 1.05, 1.0], "Brrrrt", "Never spins down.", [1.25, 1.1, 0.78]),
    c!(3, "Trebuchet", "Very old, very accurate, very large rock. Launches people backwards.", 800, r 27., 7., d 470., 4.8, s 3.6, false, true, 1.7, 420.,
        "Flaming Boulder", "Leaves the crater on fire.", [1.5, 1.0, 1.0], "Three Rocks", "Three boulders at once.", [0.75, 1.0, 1.0]),
    c!(3, "Jaguar Den", "She belongs to the family. She hunts the strongest thing on the road.", 780, r 14., 0., d 150., 0.55, s 0., false, true, 1.6, 480.,
        "Moon Hunter", "Pounces for enormous damage.", [1.9, 1.1, 1.0], "Mated Pair", "Two jaguars.", [1.05, 1.1, 1.0]),
    c!(3, "Drone Hive", "Four small drones, four big opinions. They hunt in the air and on the ground.", 740, r 14., 0., d 15., 0.16, s 0., true, true, 1.35, 320.,
        "Swarm", "Seven drones.", [0.95, 1.1, 1.0], "Hellfires", "Every drone hits far harder.", [2.0, 1.1, 1.0]),
    c!(3, "Katyusha", "Ten rockets, one general direction.", 820, r 22., 5., d 92., 7.0, s 2.0, false, true, 1.5, 420.,
        "Full Rack", "Sixteen rockets.", [1.0, 1.05, 1.0], "Napalm Tips", "Every rocket leaves a fire.", [1.1, 1.0, 1.0]),
    c!(3, "El Tanque", "A golden tank turret on a hill. It takes a beating so the others do not have to.", 900, r 11.5, 0., d 380., 2.1, s 2.3, false, true, 1.7, 1900.,
        "Autoloader", "Fires twice as fast.", [1.0, 1.05, 0.5], "Gold Shells", "Expensive, and worth it.", [2.2, 1.1, 1.05]),
    c!(3, "Radar Station", "Everyone nearby sees farther, and nobody undercover stays undercover.", 620, r 9.5, 0., d 0., 0., s 0., false, false, 1.35, 340.,
        "Targeting Computer", "Nearby builds also hit harder.", [1.4, 1.0, 1.0], "Long Wave", "Covers most of the map.", [1.0, 1.7, 1.0]),
    // ---- legendary cards ----
    c!(4, "Railgun", "One straight line through everything between here and the horizon.", 1500, r 24., 0., d 1050., 2.8, s 0., true, true, 1.4, 480.,
        "Capacitor Bank", "Charges nearly twice as fast.", [1.05, 1.0, 0.55], "Hypervelocity", "The bosses will feel this one.", [2.1, 1.1, 1.05]),
    c!(4, "Missile Silo", "A smiling rocket for the biggest crowd on the map, wherever they are.", 1900, r 0., 0., d 2300., 8.5, s 5.5, true, true, 1.6, 700.,
        "Multiple Warheads", "Splits into five.", [0.5, 1.0, 1.0], "City Buster", "One. Very. Big. Boom.", [2.2, 1.0, 1.1]),
    c!(4, "Golden Dragon", "Pure gold, breathes fire, and every kill pays half as much again.", 1700, r 9.5, 0., d 27., 0.08, s 0., true, true, 1.6, 900.,
        "Dragon King", "The fire turns blue and melts armor.", [1.7, 1.1, 1.0], "Hoard", "Kills pay double.", [1.25, 1.1, 1.0]),
    c!(4, "Quetzalcóatl", "The feathered serpent is awake, and it has picked a side. Storms on command.", 1800, r 12., 0., d 175., 0.75, s 0., true, true, 1.7, 900.,
        "Sky Father", "Lightning finds everyone in reach.", [1.1, 1.15, 1.0], "Rain of Feathers", "It strikes twice as often.", [1.0, 1.05, 0.5]),
    c!(4, "Ojo de Dios", "A satellite with a very hot eye. It writes your name on the road.", 2000, r 0., 0., d 130., 8., s 1.9, false, true, 1.5, 700.,
        "Never Blinks", "The beam stays on much longer.", [1.1, 1.0, 0.75], "Second Sun", "Twice the heat.", [2.0, 1.0, 1.0]),
    c!(4, "El Platillo", "You found it in the desert. You learned to drive it. People on foot just float away.", 1900, r 22., 0., d 62., 0.14, s 0., true, true, 2.0, 800.,
        "Mothership Codes", "A second saucer joins in.", [1.0, 1.05, 1.0], "Hungry Beam", "Abducts far more often.", [1.4, 1.1, 1.0]),
    // ---- round three ----
    c!(1, "La Resortera", "A tree-sized slingshot loaded with watermelons. Splat.", 150, r 11.0, 2., d 72., 1.8, s 1.8, false, true, 1.3, 280.,
        "Prize Melons", "Bigger melons, bigger mess.", [1.9, 1.05, 1.0], "Two at a Time", "Loads a second melon.", [0.95, 1.0, 1.0]),
    c!(1, "La Chancla", "The slipper every family fears. It flies out, hits everybody, and comes back.", 190, r 8.5, 0., d 66., 1.9, s 0., true, true, 1.25, 300.,
        "Wooden Sole", "They will remember this one.", [2.1, 1.05, 1.0], "The Pair", "She took off the other one too.", [1.0, 1.05, 1.0]),
    c!(1, "Attack Geese", "Four geese with no fear and no manners. Nobody has ever won against a goose.", 170, r 8.0, 0., d 17., 0.42, s 0., false, true, 1.35, 300.,
        "Bad Tempered", "Every peck hurts far more.", [2.0, 1.0, 1.0], "The Whole Flock", "Seven geese.", [1.05, 1.15, 0.95]),
    c!(1, "Tire Hill", "Sends burning tires rolling down the road, straight through the line.", 210, r 0., 0., d 74., 4.2, s 0., false, true, 1.35, 320.,
        "Tractor Tires", "Heavier, and they roll much farther.", [2.0, 1.0, 1.0], "Tire Fire", "Sends two at once.", [1.0, 1.0, 1.0]),
    c!(2, "El Castillo", "The fireworks tower from the village fair, pointed at the wrong people.", 330, r 12.0, 0., d 46., 0.7, s 1.5, true, true, 1.25, 280.,
        "Grand Finale", "Three rockets at a time.", [0.85, 1.05, 1.0], "Thunder Shells", "Loud enough to stun.", [1.9, 1.05, 1.0]),
    c!(2, "La Rana", "Golden poison frog. The tongue is quick and the poison is not.", 300, r 8.0, 0., d 62., 0.95, s 0., true, true, 1.35, 320.,
        "Most Poisonous", "One touch keeps hurting for ages.", [1.9, 1.05, 1.0], "Long Tongue", "Licks faster, from farther away.", [1.0, 1.35, 0.6]),
    c!(2, "La Melaza", "Leaky molasses barrels. Everybody who walks past gets stuck in it.", 270, r 5.4, 0., d 7., 0.5, s 0., false, true, 1.35, 340.,
        "Boiling Sugar", "Hot molasses. Very sticky, very painful.", [4.0, 1.05, 1.0], "Extra Thick", "They can barely lift their feet.", [1.0, 1.25, 1.0]),
    c!(2, "Las Cobras", "Three baskets, three bad moods. Quick bites with real venom.", 310, r 4.4, 0., d 29., 0.5, s 0., false, true, 1.3, 340.,
        "King Cobras", "The venom gets much worse.", [2.0, 1.1, 1.0], "Snake Charmer", "They strike twice as fast.", [1.0, 1.2, 0.52]),
    c!(3, "El Pistolero", "Two pistols and a trick shot. Every bullet bounces to the next one.", 420, r 10.5, 0., d 64., 0.42, s 0., true, true, 1.35, 340.,
        "Dead Eye", "Bullets that ignore armor.", [1.6, 1.15, 1.0], "Fan the Hammer", "Empties both guns twice as fast.", [0.95, 1.0, 0.5]),
    c!(3, "La Campana", "One ring and everybody in earshot stops and holds their head.", 440, r 8.0, 0., d 58., 5.6, s 0., true, true, 1.35, 460.,
        "Cathedral Bell", "They stay stunned much longer.", [1.6, 1.15, 1.0], "Ringing Twice", "Rings far more often.", [1.0, 1.05, 0.6]),
    c!(3, "Solar Mirrors", "One hundred mirrors, one very hot dot. The longer it holds, the hotter it gets.", 460, r 11.0, 0., d 13., 0.1, s 0., true, true, 1.3, 320.,
        "High Noon", "Heats up twice as far.", [1.5, 1.05, 1.0], "Magnifier", "Reaches farther and warms up faster.", [1.15, 1.35, 1.0]),
    c!(3, "El Luchador", "Undefeated since 1987. Jumps out of the ring and lands on them.", 480, r 8.5, 0., d 270., 2.7, s 2.4, false, true, 1.75, 700.,
        "Championship Belt", "The whole road shakes.", [1.9, 1.05, 1.0], "No Bell", "Hardly touches the ring between jumps.", [1.0, 1.05, 0.55]),
    c!(3, "Chupacabra", "Something lives in that cave. It is fast, it is thirsty, and it is on your side.", 470, r 12.0, 0., d 88., 0.36, s 0., false, true, 1.4, 420.,
        "Blood Moon", "Hits harder and drinks deeper.", [1.9, 1.05, 1.0], "There Are Two", "Nobody wanted to know that.", [1.05, 1.1, 1.0]),
    c!(3, "Las Águilas", "Three golden eagles. They dive on trucks, soldiers and helicopters alike.", 450, r 14.0, 0., d 84., 1.0, s 0., true, true, 1.35, 320.,
        "Five Eagles", "Two more join the nest.", [1.0, 1.1, 1.0], "Steel Talons", "Straight through the roof.", [1.9, 1.05, 1.0]),
    c!(3, "Nitro Hose", "Liquid nitrogen. Slows a whole crowd down until they freeze solid.", 460, r 6.2, 0., d 7., 0.1, s 0., true, true, 1.3, 360.,
        "Absolute Zero", "They freeze much sooner.", [1.6, 1.1, 1.0], "Pressure Tank", "Sprays much farther.", [1.2, 1.5, 1.0]),
    // ---- epic ----
    c!(4, "Wrecking Ball", "Round and round it goes. Anybody inside the circle finds out why.", 700, r 4.6, 0., d 235., 1.5, s 0., false, true, 1.5, 700.,
        "Four Tons", "A much heavier ball.", [2.0, 1.05, 1.0], "Full Throttle", "Swings nearly twice as fast.", [1.0, 1.1, 0.55]),
    c!(4, "El Monstruo", "A monster truck with horns. Drives over everything on the road, and then the road.", 780, r 0., 0., d 400., 9.0, s 0., false, true, 1.75, 520.,
        "Nitrous", "Faster, louder, on fire.", [1.8, 1.0, 0.95], "Double Feature", "Two trucks.", [0.95, 1.0, 1.0]),
    c!(4, "El Volcán", "A small volcano. Small for a volcano, anyway.", 820, r 13.0, 2.5, d 118., 3.2, s 2.1, false, true, 1.75, 700.,
        "Lava Lakes", "Leaves far hotter pools behind.", [1.7, 1.05, 1.0], "Eruption", "Throws nearly twice as many bombs.", [0.95, 1.05, 1.0]),
    c!(4, "El Dirigible", "A war blimp on a long rope. Guns on both sides and bombs underneath.", 840, r 11.5, 0., d 25., 0.12, s 2.2, true, true, 1.35, 420.,
        "More Guns", "Shoots at five at once.", [1.2, 1.1, 1.0], "Bomb Bay", "Drops far bigger bombs.", [1.35, 1.05, 1.0]),
    c!(4, "Tornado Machine", "Makes a small tornado and lets it walk up the road. People come down later.", 800, r 0., 0., d 50., 10.5, s 2.5, true, true, 1.4, 420.,
        "Category Five", "A wider, meaner storm.", [2.0, 1.0, 1.0], "Twins", "Two of them.", [1.0, 1.0, 1.0]),
    c!(4, "La Calavera", "A sugar skull that spits laughing skulls. They bounce from one to the next.", 850, r 12.0, 0., d 190., 1.15, s 1.4, true, true, 1.5, 460.,
        "Last Laugh", "The skulls bounce twice as long.", [1.25, 1.05, 1.0], "Choir", "Three skulls at a time.", [0.75, 1.05, 1.0]),
    // ---- legendary ----
    c!(5, "Tren Fantasma", "The midnight train still runs. Tonight it leaves from your house.", 1650, r 0., 0., d 1500., 13.0, s 0., false, true, 1.75, 800.,
        "Express", "Leaves far more often.", [1.05, 1.0, 0.62], "Full Steam", "Twice the train.", [2.1, 1.0, 1.0]),
    c!(5, "El Pulpo", "Something very old lives in this pond. Eight arms, all of them angry.", 1700, r 7.6, 0., d 270., 0.36, s 1.5, true, true, 1.75, 1100.,
        "Crushing Grip", "Every slam hits twice as hard.", [2.0, 1.05, 1.0], "Deep Water", "Reaches much farther and strikes faster.", [1.05, 1.35, 0.7]),
    c!(5, "Cuerno de Oro", "A solid gold rifle the size of a car. It sounds exactly as you think it does.", 1800, r 13.5, 0., d 88., 0.11, s 0., true, true, 1.6, 600.,
        "Emerald Rounds", "Every bullet goes through the whole line.", [1.75, 1.1, 1.0], "Two Triggers", "Fires nearly twice as fast.", [1.05, 1.05, 0.55]),
    // ---- mythic ----
    c!(6, "El Quinto Sol", "The sun stone. When it turns, time stops for everybody but you.", 2200, r 0., 0., d 420., 12.5, s 0., true, true, 1.75, 1000.,
        "Long Noon", "Time stands still much longer.", [1.2, 1.0, 1.0], "Day After Day", "It turns more often, and it hurts more.", [1.7, 1.0, 0.72]),
    // ---- secret ----
    c!(7, "La Parca", "Death owes you a favor. One swing, and everybody who was already limping is gone.", 2600, r 12.5, 0., d 1900., 1.5, s 0., true, true, 1.8, 3000.,
        "Harvest Night", "Swings nearly twice as fast.", [1.1, 1.1, 0.55], "No Appeal", "Takes them at almost full strength.", [2.0, 1.1, 1.0]),
    c!(7, "Cerbero", "Three heads, three fires, one very long chain. Good boy. Good boy. Good boy.", 2700, r 11.5, 0., d 88., 0.1, s 0., true, true, 1.8, 3400.,
        "Hellhound", "The fire turns blue and melts armor.", [1.9, 1.1, 1.0], "Off the Leash", "Reaches much farther.", [1.3, 1.45, 1.0]),
    c!(7, "Puerta del Mictlán", "The door to the other side is open, and it is pulling. It always takes the strongest first.", 2800, r 14.0, 0., d 2600., 0.7, s 0., true, true, 1.8, 3000.,
        "Wide Open", "Takes two at a time.", [1.1, 1.15, 1.0], "Hungry Dark", "Hardly pauses between them.", [1.1, 1.1, 0.5]),
    c!(7, "El Titán", "Forty tons of steel in a sombrero. Two miniguns, twelve rockets, one moustache.", 2900, r 17.0, 0., d 62., 0.05, s 2.4, true, true, 1.8, 4500.,
        "Rocket Fiesta", "Twice as many rockets.", [1.15, 1.05, 1.0], "Barrels of Gold", "Every bullet hits twice as hard.", [2.0, 1.1, 1.0]),
    c!(7, "Sol Negro", "A dead star on a leash. The road, the trucks and the light all bend toward it.", 3000, r 12.5, 0., d 90., 0.1, s 9.0, true, true, 1.8, 3000.,
        "Event Horizon", "Its pull reaches much farther.", [1.25, 1.35, 1.0], "Supernova", "Bursts far more violently.", [1.9, 1.05, 1.0]),
];
/// Damage multiplier at each level.
pub const LVL_DMG: [f32; 4] = [1.0, 1.65, 2.6, 4.3];
pub const LVL_RANGE: [f32; 4] = [1.0, 1.08, 1.16, 1.24];
pub const LVL_COST: [f32; 4] = [1.0, 0.8, 1.35, 2.6];

pub const COP: usize = 0;
pub const K9: usize = 1;
pub const SWAT: usize = 2;
pub const CRUISER: usize = 3;
pub const BEARCAT: usize = 4;
pub const AGENT: usize = 5;
pub const MEDIC: usize = 6;
pub const DRONE: usize = 7;
pub const HAWK: usize = 8;
pub const GUNSHIP: usize = 9;
pub const TANK: usize = 10;
pub const RIVAL: usize = 11;
pub const TECHNICAL: usize = 12;
pub const WAGON: usize = 13;
pub const EYE: usize = 14;
pub const CLOWN: usize = 15;
pub const GENERAL: usize = 16;
pub const ALPINE: usize = 17;
pub const WOLF: usize = 18;
pub const SNOWMOBILE: usize = 19;
pub const SNOWCAT: usize = 20;
pub const RANGER: usize = 21;
pub const CROC: usize = 22;
pub const AIRBOAT: usize = 23;
pub const IRONCLAD: usize = 24;
pub const HAZMAT: usize = 25;
pub const ROVER: usize = 26;
pub const DRILLRIG: usize = 27;
pub const RAIDER: usize = 28;
pub const JEEP: usize = 29;
pub const STONEJAG: usize = 30;
pub const COAST: usize = 31;
pub const BUGGY: usize = 32;
pub const LANDER: usize = 33;
pub const HOVERCRAFT: usize = 34;
pub const RIOT: usize = 35;
pub const MOTO: usize = 36;
pub const RIOTBUS: usize = 37;
pub const MINER: usize = 38;
pub const LOADER: usize = 39;
pub const HAULTRUCK: usize = 40;
pub const CALAVERA: usize = 41;
pub const BONES: usize = 42;
pub const LOWRIDER: usize = 43;
pub const HEARSE: usize = 44;
pub const CATRINA: usize = 45;
pub const DESERT: usize = 46;
pub const LANDTRAIN: usize = 47;
pub const SUIT: usize = 48;
pub const ALIEN: usize = 49;
pub const SUV: usize = 50;
pub const SAUCER: usize = 51;
pub const MOTHERSHIP: usize = 52;
/// The golden burro. Never part of a wave plan; it turns up on its own now and then.
pub const BURRO: usize = 53;
pub const N_ENEMIES: usize = 54;
/// Which of the original units a map's own unit behaves like.
pub fn like(k: usize) -> usize {
    match k {
        ALPINE | RANGER | COAST | DESERT | MINER | SUIT | HAZMAT => COP,
        WOLF | CROC | BONES => K9,
        RAIDER | CALAVERA | ALIEN => RIVAL,
        RIOT => SWAT,
        SNOWMOBILE | AIRBOAT | ROVER | BUGGY | MOTO | LOWRIDER | SUV => CRUISER,
        JEEP => TECHNICAL,
        LANDER | LOADER | HEARSE => BEARCAT,
        SAUCER => DRONE,
        SNOWCAT | IRONCLAD | DRILLRIG | STONEJAG | HOVERCRAFT | RIOTBUS | HAULTRUCK | CATRINA | LANDTRAIN | MOTHERSHIP => GENERAL,
        _ => k,
    }
}
/// Who climbs out when it is destroyed or stops: unit and how many.
pub fn cargo(k: usize) -> Option<(usize, usize)> {
    Some(match k {
        BEARCAT => (SWAT, 4), WAGON => (SWAT, 8), LANDER => (COAST, 5), HEARSE => (CALAVERA, 5), LOADER => (MINER, 3),
        SNOWCAT => (ALPINE, 8), RIOTBUS => (RIOT, 10), HOVERCRAFT => (COAST, 10), HAULTRUCK => (MINER, 8), IRONCLAD => (RANGER, 8), _ => return None,
    })
}
/// Bosses that keep calling for company: unit, how many, seconds between.
pub fn calls(k: usize) -> Option<(usize, usize, f32)> {
    Some(match k {
        EYE => (DRONE, 3, 6.5), CLOWN => (RIVAL, 4, 7.), SNOWCAT => (WOLF, 4, 9.), IRONCLAD => (AIRBOAT, 1, 9.), DRILLRIG => (HAZMAT, 4, 8.),
        STONEJAG => (RAIDER, 3, 8.), HOVERCRAFT => (BUGGY, 1, 9.), RIOTBUS => (MOTO, 2, 9.), CATRINA => (CALAVERA, 5, 8.), LANDTRAIN => (BUGGY, 1, 10.),
        MOTHERSHIP => (SAUCER, 3, 7.), _ => return None,
    })
}

pub struct EnemyDef {
    pub name: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub armor: f32,
    pub bounty: f32,
    pub steal: i32,
    pub air: bool,
    pub foot: bool,
    pub radius: f32,
    /// Height of the health bar and of the aim point.
    pub h: f32,
    /// Weapon: range, damage, interval (0 range = unarmed).
    pub gun: (f32, f32, f32),
    pub boss: bool,
}
macro_rules! e {
    ($n:expr, $hp:expr, $sp:expr, $ar:expr, $b:expr, $st:expr, $air:expr, $foot:expr, $r:expr, $h:expr, $g:expr, $boss:expr) => {
        EnemyDef { name: $n, hp: $hp, speed: $sp, armor: $ar, bounty: $b, steal: $st, air: $air, foot: $foot, radius: $r, h: $h, gun: $g, boss: $boss }
    };
}
pub static ENEMIES: [EnemyDef; N_ENEMIES] = [
    e!("Beat Cop", 75., 2.5, 0., 9., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("K-9", 55., 4.9, 0., 8., 1, false, true, 0.4, 1.0, (0., 0., 0.), false),
    e!("SWAT", 210., 2.1, 0.45, 17., 1, false, true, 0.45, 1.4, (0., 0., 0.), false),
    e!("Cruiser", 360., 4.3, 0.3, 28., 2, false, false, 0.9, 1.6, (0., 0., 0.), false),
    e!("BearCat", 1250., 2.3, 0.6, 75., 3, false, false, 1.2, 2.5, (6., 14., 0.5), false),
    e!("Undercover", 165., 3.0, 0., 19., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("Medic", 180., 2.4, 0., 22., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("Drone", 60., 4.2, 0., 8., 1, true, false, 0.4, 0.5, (0., 0., 0.), false),
    e!("Black Hawk", 1000., 3.2, 0.3, 85., 3, true, false, 1.3, 2.0, (0., 0., 0.), false),
    e!("Gunship", 1900., 2.2, 0.4, 150., 3, true, false, 1.3, 2.0, (9., 30., 0.35), false),
    e!("Tank", 4000., 1.7, 0.75, 220., 5, false, false, 1.4, 2.2, (9.5, 130., 3.4), false),
    e!("Rival Gunman", 130., 2.9, 0., 13., 1, false, true, 0.4, 1.4, (5.5, 7., 0.7), false),
    e!("Rival Technical", 720., 3.6, 0.3, 50., 2, false, false, 1.0, 1.9, (7., 10., 0.25), false),
    e!("WAR WAGON", 3600., 1.9, 0.5, 550., 8, false, false, 1.9, 3.8, (7., 26., 0.3), true),
    e!("EYE IN THE SKY", 6800., 1.45, 0.35, 850., 10, true, false, 2.2, 3.0, (9., 34., 0.4), true),
    e!("EL PAYASO", 17000., 2.0, 0.5, 1300., 12, false, false, 2.3, 4.2, (8., 60., 0.8), true),
    e!("THE GENERAL", 52000., 1.15, 0.7, 3000., 25, false, false, 2.8, 4.2, (12., 210., 2.2), true),
    e!("Alpine Trooper", 110., 2.4, 0.1, 11., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("Wolf", 80., 5.3, 0., 9., 1, false, true, 0.4, 1.0, (0., 0., 0.), false),
    e!("Snowmobile", 330., 5.2, 0.2, 30., 2, false, false, 0.7, 1.6, (0., 0., 0.), false),
    e!("EL ABOMINABLE", 44000., 1.25, 0.65, 3000., 25, false, false, 2.6, 4.0, (11., 150., 1.6), true),
    e!("Swamp Ranger", 125., 2.3, 0., 11., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("Police Croc", 260., 2.9, 0.35, 16., 1, false, true, 0.6, 0.8, (0., 0., 0.), false),
    e!("Airboat", 420., 4.6, 0.2, 32., 2, false, false, 0.9, 2.0, (0., 0., 0.), false),
    e!("THE IRONCLAD", 50000., 1.1, 0.75, 3000., 25, false, false, 2.8, 4.8, (13., 190., 2.0), true),
    e!("Hazmat Team", 150., 2.2, 0.1, 13., 1, false, true, 0.42, 1.4, (0., 0., 0.), false),
    e!("Lava Rover", 560., 3.4, 0.4, 38., 2, false, false, 1.0, 2.2, (0., 0., 0.), false),
    e!("EL TALADRO", 56000., 1.05, 0.7, 3000., 25, false, false, 2.6, 4.0, (7., 120., 0.7), true),
    e!("Tomb Raider", 150., 3.0, 0., 14., 1, false, true, 0.4, 1.4, (5.5, 8., 0.8), false),
    e!("Expedition Jeep", 640., 3.9, 0.25, 46., 2, false, false, 1.0, 1.8, (7., 10., 0.3), false),
    e!("THE STONE JAGUAR", 54000., 1.35, 0.72, 3000., 25, false, false, 2.4, 4.4, (6., 260., 2.4), true),
    e!("Coast Guard", 115., 2.6, 0., 11., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("Beach Buggy", 380., 5.0, 0.15, 30., 2, false, false, 0.9, 2.0, (0., 0., 0.), false),
    e!("Landing Craft", 1350., 2.4, 0.5, 80., 3, false, false, 1.3, 2.6, (6., 14., 0.5), false),
    e!("ADMIRAL TIBURÓN", 47000., 1.3, 0.6, 3000., 25, false, false, 2.8, 4.0, (12., 120., 1.2), true),
    e!("Riot Officer", 240., 1.9, 0.55, 18., 1, false, true, 0.45, 1.4, (0., 0., 0.), false),
    e!("Motorcycle Cop", 240., 5.8, 0.1, 24., 1, false, false, 0.6, 1.6, (0., 0., 0.), false),
    e!("THE RIOT BUS", 45000., 1.35, 0.65, 3000., 25, false, false, 2.4, 4.0, (9., 40., 0.3), true),
    e!("Angry Miner", 140., 2.2, 0.2, 12., 1, false, true, 0.42, 1.4, (0., 0., 0.), false),
    e!("Wheel Loader", 1700., 2.0, 0.6, 90., 3, false, false, 1.3, 2.8, (0., 0., 0.), false),
    e!("LA MONTAÑA", 64000., 1.0, 0.72, 3000., 25, false, false, 2.9, 5.0, (0., 0., 0.), true),
    e!("Calavera", 95., 3.1, 0., 11., 1, false, true, 0.4, 1.4, (5., 6., 0.8), false),
    e!("Bone Hound", 60., 5.4, 0., 9., 1, false, true, 0.4, 1.0, (0., 0., 0.), false),
    e!("Lowrider", 520., 3.8, 0.2, 38., 2, false, false, 1.1, 1.5, (0., 0., 0.), false),
    e!("Hearse", 900., 3.0, 0.35, 64., 3, false, false, 1.2, 2.0, (0., 0., 0.), false),
    e!("LA CATRINA", 48000., 1.2, 0.55, 3000., 25, false, false, 2.7, 7.2, (9., 60., 0.5), true),
    e!("Desert Trooper", 120., 2.6, 0.1, 11., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("THE LAND TRAIN", 58000., 1.15, 0.7, 3000., 25, false, false, 2.6, 3.8, (16., 240., 3.0), true),
    e!("Man in Black", 130., 2.8, 0., 13., 1, false, true, 0.4, 1.4, (0., 0., 0.), false),
    e!("Little Gray", 120., 3.4, 0., 14., 1, false, true, 0.36, 1.4, (6., 9., 0.9), false),
    e!("Black SUV", 620., 4.2, 0.4, 42., 2, false, false, 1.0, 2.1, (0., 0., 0.), false),
    e!("Saucer", 150., 4.6, 0.15, 14., 1, true, false, 0.8, 0.8, (0., 0., 0.), false),
    e!("THE MOTHERSHIP", 30000., 1.35, 0.45, 3000., 25, true, false, 2.8, 3.0, (10., 90., 0.6), true),
    e!("Golden Burro", 420., 4.4, 0., 120., 0, false, true, 0.6, 1.7, (0., 0., 0.), false),
];
/// On each map some of the usual units are replaced by locals: (usual, local).
pub static ROSTER: [&[(usize, usize)]; 13] = [
    &[], &[], &[],
    &[(COP, ALPINE), (K9, WOLF), (CRUISER, SNOWMOBILE), (RIVAL, ALPINE), (GENERAL, SNOWCAT)],
    &[(COP, RANGER), (K9, CROC), (CRUISER, AIRBOAT), (TECHNICAL, AIRBOAT), (GENERAL, IRONCLAD)],
    &[(COP, HAZMAT), (CRUISER, ROVER), (RIVAL, HAZMAT), (GENERAL, DRILLRIG)],
    &[(COP, RAIDER), (RIVAL, RAIDER), (CRUISER, JEEP), (TECHNICAL, JEEP), (GENERAL, STONEJAG)],
    &[(COP, COAST), (CRUISER, BUGGY), (BEARCAT, LANDER), (RIVAL, COAST), (GENERAL, HOVERCRAFT)],
    &[(SWAT, RIOT), (CRUISER, MOTO), (GENERAL, RIOTBUS)],
    &[(COP, MINER), (BEARCAT, LOADER), (RIVAL, MINER), (GENERAL, HAULTRUCK)],
    &[(COP, CALAVERA), (K9, BONES), (RIVAL, CALAVERA), (CRUISER, LOWRIDER), (BEARCAT, HEARSE), (TECHNICAL, LOWRIDER), (GENERAL, CATRINA)],
    &[(COP, DESERT), (CRUISER, BUGGY), (RIVAL, DESERT), (GENERAL, LANDTRAIN)],
    &[(COP, SUIT), (CRUISER, SUV), (RIVAL, ALIEN), (DRONE, SAUCER), (MEDIC, HAZMAT), (GENERAL, MOTHERSHIP)],
];
pub fn local(map: usize, k: usize) -> usize {
    ROSTER[map].iter().find(|r| r.0 == k).map_or(k, |r| r.1)
}
/// Radio line for the last wave of each map.
pub static FINALE: [&str; 13] = [
    "The General: I have come for my percentage. All one hundred of it.",
    "The General: I have come for my percentage. All one hundred of it.",
    "The General: I have come for my percentage. All one hundred of it.",
    "Mountain radio: the big snowcat is loose. Nobody tell it about the gift shop.",
    "River radio: the captain says the Ironclad does not do U-turns.",
    "Geology department: we told them not to put wheels on the drill.",
    "Expedition radio: the statue moved. I repeat, the STATUE moved.",
    "Admiral Tiburón: I have crossed two oceans and a hotel pool for this.",
    "Dispatch: everyone on the bus. No, Kevin, you may not drive the bus.",
    "Mine office: La Montaña has no brakes. It has never needed brakes.",
    "A soft voice: every year they leave me flowers. This year I came to say thank you.",
    "Desert command: the Land Train is on schedule for the first time in history.",
    "Unknown frequency: we would like our saucer back, please.",
];

pub struct PowerDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cd: f32,
}
pub static POWERS: [PowerDef; 4] = [
    PowerDef { name: "Airstrike", desc: "The avioneta carpets a strip of road with bombs.", cd: 45. },
    PowerDef { name: "Money Rain", desc: "Throw cash. Everyone on foot stops to grab it. Costs $80.", cd: 32. },
    PowerDef { name: "White Rage", desc: "Your crew samples the product. Double fire rate for 9 seconds. Costs 3 bricks.", cd: 55. },
    PowerDef { name: "Bribe", desc: "Pay a friend in the department. Heat drops by 1.5 stars. The price climbs each time.", cd: 20. },
];

pub const FINAL_WAVE: u32 = 20;

/// Headline and radio chatter for each campaign wave.
pub static CHATTER: [(&str, &str); 20] = [
    ("Neighborhood Watch", "Dispatch: anonymous tip about a very large amount of flour."),
    ("Good Boys", "Dispatch: K-9 units en route. The dogs are excited. Too excited."),
    ("Dog Day Afternoon", "Dispatch: whoever is petting the suspects' dogs, please stop."),
    ("Knock Knock", "Dispatch: SWAT is on scene. They brought the good door-ram."),
    ("BOSS: The War Wagon", "Captain Ironside: I sold a school library to pay for this truck."),
    ("Old Friends", "Rival radio: El Payaso sends his regards. And forty of his cousins."),
    ("Totally Normal Tourists", "Agent Chad: Hello fellow criminals. Where is the drug store?"),
    ("Rush Hour", "Dispatch: all cars respond. Yes, Kevin, you may use the siren."),
    ("Family Reunion", "Rival radio: nobody leaves until we get the recipe."),
    ("BOSS: Eye in the Sky", "Director Vance: I can see your house from here. I can see everyone's house."),
    ("Heavy Metal", "Dispatch: BearCats rolling. Please stop calling them kitties."),
    ("Rope Trick", "Pilot: dropping the team in three, two... Kevin, not yet!"),
    ("Hostile Takeover", "Rival radio: we are here about your extended warranty."),
    ("Tank You Very Much", "Dispatch: who signed out a tank? Who HAS a tank?"),
    ("BOSS: El Payaso", "El Payaso: honk honk, hermano. The circus is in town."),
    ("Air Superiority", "Pilot: this gunship costs nine hundred dollars a second. Make it count."),
    ("Budget Surplus", "Dispatch: end of the fiscal year, people. Use it or lose it."),
    ("Black Sky", "Director Vance: send every helicopter. No, the tourist one too."),
    ("All In", "Dispatch: this is every unit we have. And the band."),
    ("FINAL BOSS: The General", "The General: I have come for my percentage. All one hundred of it."),
];

#[derive(Clone, Debug)]
pub struct Group {
    pub kind: usize,
    pub n: u32,
    pub gap: f32,
    pub at: f32,
}
fn g(kind: usize, n: u32, gap: f32, at: f32) -> Group {
    Group { kind, n, gap, at }
}
pub fn compose(map: usize, w: u32, heat: f32) -> Vec<Group> {
    let mut v = match w {
        1 => vec![g(COP, 8, 1.3, 0.)],
        2 => vec![g(COP, 9, 1.1, 0.), g(K9, 4, 0.8, 7.)],
        3 => vec![g(COP, 8, 0.9, 0.), g(K9, 9, 0.6, 5.)],
        4 => vec![g(COP, 9, 0.8, 0.), g(SWAT, 4, 1.6, 4.), g(DRONE, 5, 1.0, 9.)],
        5 => vec![g(COP, 10, 0.7, 0.), g(WAGON, 1, 1., 5.), g(K9, 6, 0.6, 12.)],
        6 => vec![g(RIVAL, 14, 0.8, 0.), g(CRUISER, 4, 2.2, 5.)],
        7 => vec![g(SWAT, 9, 1.0, 0.), g(AGENT, 8, 0.9, 5.)],
        8 => vec![g(CRUISER, 7, 1.4, 0.), g(DRONE, 10, 0.6, 5.), g(COP, 12, 0.5, 8.)],
        9 => vec![g(RIVAL, 14, 0.6, 0.), g(TECHNICAL, 5, 2.4, 3.), g(MEDIC, 3, 2.5, 6.)],
        10 => vec![g(DRONE, 8, 0.6, 0.), g(EYE, 1, 1., 5.), g(SWAT, 10, 0.9, 9.)],
        11 => vec![g(BEARCAT, 3, 4.0, 0.), g(AGENT, 12, 0.6, 4.), g(MEDIC, 3, 2., 8.)],
        12 => vec![g(HAWK, 4, 3.4, 0.), g(K9, 14, 0.4, 5.)],
        13 => vec![g(TECHNICAL, 8, 1.5, 0.), g(RIVAL, 22, 0.4, 3.)],
        14 => vec![g(TANK, 2, 8., 0.), g(SWAT, 14, 0.7, 3.), g(MEDIC, 4, 1.6, 6.)],
        15 => vec![g(RIVAL, 16, 0.5, 0.), g(CLOWN, 1, 1., 6.), g(TECHNICAL, 6, 2.0, 10.)],
        16 => vec![g(GUNSHIP, 3, 5.0, 0.), g(DRONE, 18, 0.35, 4.), g(BEARCAT, 3, 3.5, 6.)],
        17 => vec![g(TANK, 3, 5.0, 0.), g(CRUISER, 12, 0.9, 3.), g(AGENT, 14, 0.5, 8.)],
        18 => vec![g(HAWK, 6, 2.2, 0.), g(GUNSHIP, 3, 4.5, 5.), g(SWAT, 18, 0.5, 6.)],
        19 => vec![g(TANK, 4, 4.0, 0.), g(BEARCAT, 6, 2.4, 4.), g(RIVAL, 26, 0.35, 8.), g(MEDIC, 5, 1.5, 9.)],
        20 => vec![g(TANK, 2, 5., 0.), g(GENERAL, 1, 1., 7.), g(GUNSHIP, 3, 6., 14.), g(SWAT, 18, 0.7, 10.), g(HAWK, 3, 5., 24.)],
        _ => {
            let mut r = Rng::new(w as u64 * 7919);
            let mut v = vec![];
            let mut budget = 2600.0 + (w - 20) as f32 * 420.0;
            if w % 5 == 0 {
                let k = [WAGON, EYE, CLOWN, GENERAL][((w / 5) % 4) as usize];
                v.push(g(k, 1, 1., 6.));
                budget *= 0.7;
            }
            let mut at = 0.0;
            while budget > 0. && v.len() < 8 {
                let k = [SWAT, K9, CRUISER, BEARCAT, AGENT, DRONE, HAWK, GUNSHIP, TANK, RIVAL, TECHNICAL, MEDIC][r.i(12)];
                let d = &ENEMIES[k];
                let n = ((budget * r.r(0.25, 0.5)) / d.bounty).clamp(1., 26.) as u32;
                v.push(g(k, n, (d.radius * 1.5).clamp(0.35, 3.0), at));
                budget -= n as f32 * d.bounty;
                at += r.r(2., 5.);
            }
            v
        }
    };
    // Heat brings more people to the party.
    for x in v.iter_mut() {
        if !ENEMIES[x.kind].boss {
            // Crowds grow through the campaign; the first waves stay gentle.
            let crowd = 1.0 + 0.75 * ((w as f32 - 1.) / 9.).min(1.);
            let n = ((x.n as f32) * crowd * (1.0 + heat * 0.1)).round().max(1.);
            x.gap *= (x.n as f32 / n).max(0.45);
            x.n = n as u32;
        }
    }
    if heat >= 3.0 && w >= 4 {
        v.push(g(AGENT, heat as u32 + w / 4, 0.7, 6.));
    }
    if heat >= 4.0 && w >= 8 {
        v.push(g(BEARCAT, 1 + w / 8, 3., 9.));
    }
    for x in v.iter_mut() { x.kind = local(map, x.kind); }
    v
}
/// How tough units are on each map, set so that a computer player with only starter builds wins about as often everywhere.
pub static EASE: [f32; 13] = [1.0, 0.91, 0.72, 1.06, 0.98, 0.80, 1.0, 0.98, 1.04, 0.96, 1.0, 0.80, 0.84];
