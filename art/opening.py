"""The card pack opening, animated in Blender. Writes the baked motion for the game (web/packs/opening.js) and,
with an argument, renders a strip of frames to look at.  python opening.py [picture.jpg]
Frames 0 to 30 drop the pack in, and it waits there. The cut is its own set of poses, one for each spot the blade can
be at, so it follows the player's hand. Frames 58 to END are what comes after: the strip flies off and the cards come out."""
import sys, json, os
from towers2 import *
FPS = 30; END = 160; CUT = 200; STEPS = 40
def key(o, f, loc=None, rot=None, sc=None):
    if loc is not None: o.location = loc; o.keyframe_insert('location', frame=f)
    if rot is not None: o.rotation_euler = rot; o.keyframe_insert('rotation_euler', frame=f)
    if sc is not None: o.scale = (sc,) * 3; o.keyframe_insert('scale', frame=f)
def build():
    pack3d(); s = bpy.context.scene; s.frame_start = 0; s.frame_end = CUT + STEPS; s.render.fps = FPS; D_ = bpy.data.objects
    def empty(n): o = D_.new(n, None); s.collection.objects.link(o); return o
    root = empty('PackRoot'); strip = empty('StripRoot'); strip.parent = root; N = {'root': root, 'strip': strip}
    D_['PackBody'].parent = root; N['PackBody'] = D_['PackBody']
    for i in range(3): c = D_['Card3d'].copy(); c.name = f'Card{i}'; s.collection.objects.link(c); N[c.name] = c
    for o in N.values(): o.rotation_mode = 'XYZ'; o.hide_set(False); o.hide_viewport = False
    # Blender: x right, -y toward the viewer, z up. The pack drops in and settles.
    key(root, 0, (0, 0, 3.4), (.7, -.5, -2.6), 1); key(root, 13, (0, 0, -.13), (-.10, .06, .12)); key(root, 19, (0, 0, .07), (.05, -.03, -.05)); key(root, 25, (0, 0, -.02), (-.02, .01, .02)); key(root, 30, (0, 0, 0), (0, 0, 0))
    # The last of the film lets go with a small nod, then the empty pack sinks away while the cards leave it.
    key(root, 58, (0, 0, 0), (0, 0, 0)); key(root, 63, (0, .03, -.05), (.05, 0, 0)); key(root, 71, (0, .01, -.07), (0, 0, 0)); key(root, 90, (0, .12, -.62), (.05, .02, 0)); key(root, 110, (.12, .5, -3.9), (.5, .3, .2))
    key(strip, 58, (0, 0, 0), (0, 0, 0)); key(strip, 62, (.05, -.12, .12), (-.25, .10, .05)); key(strip, 70, (.55, -.75, .62), (-1.3, .5, .7)); key(strip, 80, (1.55, -1.3, .70), (-2.9, .9, 1.9)); key(strip, 96, (3.7, -1.7, -1.9), (-5.2, 1.4, 3.6))
    for o in (root, strip): key(o, CUT, (0, 0, 0), (0, 0, 0))
    # The strip hangs together slice by slice. Behind the blade it bends out toward the viewer, lifts, and rolls up.
    w = 1 / TIRAS; T = [D_[f'Tira{i}'] for i in range(TIRAS)]
    for i, o in enumerate(T):
        o.rotation_mode = 'XYZ'; o.hide_set(False); o.hide_viewport = False
        if i == TIRAS - 1: o.parent = strip; o.location = (.5, 0, 0)
        else: o.parent = T[i + 1]; o.location = (-w, 0, 0)
        for f in range(0, STEPS + 1, 2):
            edge = f / STEPS * 1.04; q = edge - (i + 1) * w  # how far the blade is past this joint
            on = max(0, min(1, q / w)); bend = on * (.30 * math.exp(-max(q, 0) / .07) + .095 + .15 * max(q, 0)); lift = on * .045 * (1 - min(1, q)); roll = on * .035 * (.5 + q)
            if i == TIRAS - 1: bend = lift = roll = 0
            key(o, CUT + f, rot=(roll, lift, bend))
        for f, g in ((58, 1.), (66, 1.5), (80, 1.8), (96, 1.9)):
            r = [x * g for x in o.rotation_euler]; key(o, f, rot=r); o.rotation_euler = [x / g for x in r]
    for i, o in enumerate(T): N[f'Tira{i}'] = o
    # The cards slip up out of the pack one just behind the other in a single long breath, drift toward you, and are dealt face down.
    for i in range(3):
        c = N[f'Card{i}']; d = .014 * (i - 1); x = (i - 1) * 1.02; b = pi; o_ = i * 5; lag = (2 - i) * 3
        key(c, 0, (0, d, 3.4), (0, 0, b), .80); key(c, 13, (0, d * .5, -.13), (0, 0, b)); key(c, 30, (0, d * .5, -.06), (0, 0, b)); key(c, 58, (0, d * .5, -.06), (0, 0, b), .80); key(c, 64 + lag, (0, d * .5, -.05), (0, 0, b), .80)
        key(c, 92 + lag, (0, -.12 + d, .80), (-.05, 0, b), .84); key(c, 112, (0, -1.0 + d * 3, .12), (0, 0, b), .96)
        key(c, 113 + o_, (0, -1.0 + d * 3, .12), (0, 0, b), .96); key(c, 131 + o_, (x, -.62, 0), (0, 0, b), 1.); key(c, 122 + o_, (x * .60, -1.32, .10), (-.10, (i - 1) * .12, b + (i - 1) * .18), 1.01); key(c, END, (x, -.62, 0), (0, 0, b), 1.)
        key(c, CUT, (0, d * .5, -.06), (0, 0, b), .80)
    for o in N.values():
        if not o.animation_data: continue
        a = o.animation_data.action
        for fc in (a.fcurves if hasattr(a, 'fcurves') else a.layers[0].strips[0].channelbags[0].fcurves):
            for k in fc.keyframe_points: k.interpolation = 'BEZIER'; k.handle_left_type = k.handle_right_type = 'AUTO_CLAMPED'
    return N
def bake_out(N):
    B = np.array(G2B); s = bpy.context.scene; L = ['PackBody', 'Card0', 'Card1', 'Card2']; TI = [f'Tira{i}' for i in range(TIRAS)]; out = {k: [] for k in L}; fly = []; cut = []
    pose = lambda o, n: [round(float(x), n) for x in (B.T @ np.array(o.matrix_world) @ B)[:3].ravel()]
    # The pack's own motion is left out of the strip's poses, so the page can put the two together.
    slack = lambda o, n: [round(float(x), n) for x in (B.T @ np.array(N['root'].matrix_world.inverted() @ o.matrix_world) @ B)[:3].ravel()]
    for f in range(END + 1):
        s.frame_set(f)
        for k in L: out[k].append(pose(N[k], 4))
        if 58 <= f <= 96: fly.append([x for k in TI for x in slack(N[k], 3)])
    s.frame_set(58); 
    for f in range(STEPS + 1): s.frame_set(CUT + f); cut.append([x for k in TI for x in slack(N[k], 3)])
    open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../web/packs/opening.js'), 'w').write('// Motion baked from the Blender scene in art/opening.py.\nwindow.OPENING=' + json.dumps(dict(fps=FPS, frames=END + 1, tear=58, ready=144, n=TIRAS, tracks=out, cut=cut, fly=fly), separators=(',', ':')) + ';\n')
if __name__ == '__main__':
    os.makedirs(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../web/packs'), exist_ok=True); N = build(); bake_out(N)
    if len(sys.argv) > 1:
        import preview; from PIL import Image; preview.detail_nodes(); s = bpy.context.scene; s.cycles.samples = 20; s.cycles.use_denoising = True; w = s.world; w.use_nodes = True; w.node_tree.nodes['Background'].inputs[0].default_value = (.10, .03, .05, 1)
        for o in N.values(): o.hide_render = False; o.hide_set(False)
        for e, p, sz, c in ((260, (-3, -4, 4), 2, (1, .85, .7)), (160, (4, -3, 1), 2, (1, .3, .6)), (140, (0, 3, 3), 2, (1, .7, .2))): l = bpy.data.lights.new('a', 'AREA'); l.energy = e; l.size = sz; l.color = c; o = bpy.data.objects.new('a', l); o.location = p; o.rotation_euler = (-Vector(p)).to_track_quat('-Z', 'Y').to_euler(); s.collection.objects.link(o)
        cam = bpy.data.cameras.new('c'); co = bpy.data.objects.new('c', cam); s.collection.objects.link(co); s.camera = co; cam.lens = 50; co.location = (0, -6.2, .35); co.rotation_euler = (pi / 2 - .03, 0, 0); s.render.resolution_x, s.render.resolution_y = 480, 380; s.render.image_settings.file_format = 'JPEG'; ims = []
        for f in (CUT + 22, 62, 72, 80, 88, 98, 106, 126): s.frame_set(f); s.render.filepath = f'/tmp/op{os.getpid()}.jpg'; bpy.ops.render.render(write_still=True); ims.append(Image.open(s.render.filepath).copy())
        S = Image.new('RGB', (480 * 4, 760)); [S.paste(m, (i % 4 * 480, i // 4 * 380)) for i, m in enumerate(ims)]; S.save(sys.argv[1], quality=88)
