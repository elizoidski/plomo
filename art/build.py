"""Builds every model once, saves the .blend, the packed models and the list of names the Rust side uses.
   python build.py models      everything (a few minutes)
   python build.py packs       only splits the saved models into the files the page loads"""
import sys, pickle, os, json
HERE = os.path.dirname(os.path.abspath(__file__)); CACHE = os.path.join(HERE, 'cache.pkl'); PACKS = os.path.join(HERE, '../web/packs')
def models():
    from lib import OUT
    import people, vehicles, vehicles2, scenery, scenery2, towers, towers2, bpy
    people.everyone(); people.hats(); people.weapons(); head, D = people.anims()
    vehicles.everything(); vehicles2.bosses(); vehicles2.newmaps(); scenery.nature(); scenery.hacienda(); scenery.props(); scenery2.everymap(); towers.basic(); towers.animals(); towers.skeeter(); towers2.common(); towers2.rare(); towers2.epic(); towers2.legendary(); towers2.pack3d()
    import extras; extras.burro(); extras.surprises()
    import towers4; towers4.everything()
    from lib import MATS
    pickle.dump(dict(out=dict(OUT), anims=head, bones=D, mats=MATS), open(CACHE, 'wb'))
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, 'plomo-assets.blend'), compress=True)
    names(OUT, head)
def add():
    """python build.py add extras.burro   builds a few models and puts them with the ones already saved"""
    import lib, bpy, importlib; C = pickle.load(open(CACHE, 'rb')); blend = os.path.join(HERE, 'plomo-assets.blend'); bpy.ops.wm.open_mainfile(filepath=blend); lib.OUT.clear()
    for a in sys.argv[2:]: m, f = a.split('.'); getattr(importlib.import_module(m), f)()
    C['out'].update(lib.OUT); C['mats'] = lib.MATS; pickle.dump(C, open(CACHE, 'wb')); bpy.ops.wm.save_as_mainfile(filepath=blend, compress=True); names(C['out'], C['anims'])
def names(OUT, head):
    import numpy as np; L = sorted(OUT); snake = lambda s: s
    r = [max(float(np.abs(OUT[n]['hi'][2]).max()), .05) for n in L]
    with open(os.path.join(HERE, '../src/names.rs'), 'w') as f:
        f.write('//! Written by art/build.py from the Blender models. Do not edit.\n#[derive(Clone, Copy, PartialEq, Eq, Debug)]\n#[repr(u16)]\npub enum Mesh {\n' + ''.join(f'    {n},\n' for n in L) + '}\n')
        f.write(f'pub const COUNT: usize = {len(L)};\npub static NAMES: [&str; COUNT] = [' + ', '.join(f'"{n}"' for n in L) + '];\n/// Size of each model, for level of detail and culling.\n#[rustfmt::skip]\npub static RAD: [f32; COUNT] = [' + ', '.join(f'{x:.2f}' for x in r) + '];\n')
        f.write('/// Animations: first frame, number of frames, loops.\n#[derive(Clone, Copy)]\npub struct Anim(pub f32, pub f32, pub bool);\n' + ''.join(f'pub const A_{k.upper()}: Anim = Anim({v[0]}., {v[1]}., {"true" if v[2] else "false"});\n' for k, v in head.items()))
def packs():
    """use.json comes from `cargo run --bin usage`: which models each map needs."""
    import numpy as np, lib, struct; C = pickle.load(open(CACHE, 'rb')); lib.OUT.update(C['out']); names(C['out'], C['anims']); use = json.load(open(os.path.join(HERE, 'use.json'))); os.makedirs(PACKS, exist_ok=True)
    maps = use['maps']; cnt = {}
    for m in maps:
        for n in set(m): cnt[n] = cnt.get(n, 0) + 1
    core = set(use['core']) | {n for n, c in cnt.items() if c > 3}; unused = set(C['out']) - core - set(cnt); print('unused:', sorted(unused))
    B = np.asarray(C['bones'], '<f4'); layers = open(os.path.join(HERE, 'layers.txt')).read().split()
    import base64
    lib.write_pack(os.path.join(PACKS, 'core.js'), sorted(core), dict(bones=base64.b64encode(B.tobytes()).decode(), frames=B.shape[0], nb=B.shape[1], mats=[[layers.index(v[0]) if v[0] in layers else 0, *v[1:]] for v in C['mats'].values()]))
    for i, m in enumerate(maps): lib.write_pack(os.path.join(PACKS, f'map{i}.js'), sorted(set(m) - core))
if __name__ == '__main__': globals()[sys.argv[1]]()
