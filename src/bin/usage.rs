//! Works out which models each map needs and prints them as JSON for art/build.py.
//! `core` holds what every map uses; the rest is split per map so a phone only loads one map.
use plomo::{data::*, map::*, mesh::*, view::*};
use std::collections::BTreeSet;

fn main() {
    let mut core: BTreeSet<usize> = BTreeSet::new();
    let mut maps = vec![BTreeSet::new(); N_MAPS];
    // Everything that is not scenery or a unit is always loaded: builds, crew, shots, cards, Tío Skeeter.
    let mut units: BTreeSet<usize> = BTreeSet::new();
    for k in 0..N_ENEMIES { units.extend(meshes_of(k).iter().map(|m| *m as usize)); }
    for id in 0..N_MAPS {
        let g = Map::new(id);
        let s = &mut maps[id];
        if INFO[id].hazard == Hazard::Avalanche { s.insert(Mesh::Snowball as usize); }
        if INFO[id].hazard == Hazard::Tide { s.insert(Mesh::Wave as usize); }
        s.extend(g.props.iter().map(|p| p.mesh as usize));
        for w in 1..=45 { for x in compose(id, w, 5.) { s.extend(meshes_of(x.kind).iter().map(|m| *m as usize)); if let Some(c) = cargo(x.kind) { s.extend(meshes_of(c.0).iter().map(|m| *m as usize)); } if let Some(c) = calls(x.kind) { s.extend(meshes_of(c.0).iter().map(|m| *m as usize)); } } }
    }
    let placed: BTreeSet<usize> = maps.iter().flatten().copied().collect();
    let used = |i: usize| maps.iter().filter(|m| m.contains(&i)).count();
    for i in 0..COUNT { if (!placed.contains(&i) && !units.contains(&i)) || used(i) >= 9 { core.insert(i); } }
    // Drawn by code on every map, whatever the props say.
    for m in [Mesh::Burro, Mesh::BurroLeg, Mesh::Rotor, Mesh::TailRotor, Mesh::HeliArms, Mesh::HeliBody, Mesh::Drone, Mesh::DroneRotor, Mesh::Dog, Mesh::DogLeg, Mesh::Croc, Mesh::Saucer, Mesh::PropBrick, Mesh::PropShield, Mesh::GunAK, Mesh::GunShotgun, Mesh::GunMachete, Mesh::HatBand, Mesh::HatStraw, Mesh::HatCowboy, Mesh::HatShades] { core.insert(m as usize); }
    let show = |s: &BTreeSet<usize>| s.iter().map(|i| format!("\"{}\"", NAMES[*i])).collect::<Vec<_>>().join(",");
    let list = maps.iter().map(|m| format!("[{}]", show(&m.difference(&core).copied().collect()))).collect::<Vec<_>>().join(",\n");
    println!("{{\"core\":[{}],\n\"maps\":[{list}]}}", show(&core));
}
