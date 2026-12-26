"""Leaf atlas: sixteen sprays of modelled leaves, photographed from the front in Blender with a clear background."""
from ground import *
from scipy import ndimage as nd
class Sp:
    def __init__(s, seed): s.g = np.random.default_rng(seed); s.V, s.F, s.C, s.n = [], [], [], 0
    def add(s, V, F, C): s.V.append(np.asarray(V, 'd')); s.F += [[i + s.n for i in f] for f in F]; s.C.append(np.asarray(C)); s.n += len(V)
    def leaf(s, x, y, a, L, W, col, z=0, tip=.0, fold=.25, droop=0., var=.25, prof=None):
        """Leaf from (x,y) growing at angle a (0 = up), with a midrib and a slight curl."""
        c = lin(col) * s.g.uniform(1 - var, 1 + var); P = prof or [(0, .06), (.12, .55), (.35, 1), (.6, .85), (.85, .4), (1, .02)]; V, C = [], []
        for t, w in P:
            b = a + droop * t; px, py = x + sin(b) * L * t, y + cos(b) * L * t; nx, ny = cos(b), -sin(b)
            for k in (-1, 0, 1): V.append((px + nx * w * W * k / 2, py + ny * w * W * k / 2, z + abs(k) * w * W * fold + .02 * sin(t * 3))); C.append(c * (1.35 if k == 0 else (.85 if k < 0 else 1.05)) * (.7 + .4 * t))
        s.add(V, [[3 * j + k, 3 * j + k + 1, 3 * j + k + 4, 3 * j + k + 3] for j in range(len(P) - 1) for k in (0, 1)], C)
    def stem(s, pts, r, col, z=-.02):
        c = lin(col); V, C = [], []; n = len(pts)
        for i, (x, y) in enumerate(pts):
            q = pts[min(i + 1, n - 1)]; p = pts[max(i - 1, 0)]; dx, dy = q[0] - p[0], q[1] - p[1]; l = max(sqrt(dx * dx + dy * dy), 1e-6); w = r * (1 - .7 * i / max(n - 1, 1))
            for k in (-1, 0, 1): V.append((x + dy / l * w * k, y - dx / l * w * k, z + (w if k == 0 else 0))); C.append(c * (1.2 if k == 0 else .7))
        s.add(V, [[3 * j + k, 3 * j + k + 1, 3 * j + k + 4, 3 * j + k + 3] for j in range(n - 1) for k in (0, 1)], C)
def bend(a, L, n=9, x=.5, y=0., k=0.): return [(x + sin(a + k * t) * L * t, y + cos(a + k * t) * L * t) for t in np.linspace(0, 1, n)]
def broad(cols, nb=7, n=130, L=.13, W=.07, seed=1, rag=1.):
    s = Sp(seed); g = s.g; tips = []
    for i in range(nb): a = (i / (nb - 1) - .5) * 1.9 + g.uniform(-.1, .1); p = bend(a, g.uniform(.62, .84) * (1 - .22 * abs(a)), 9, k=g.uniform(-.2, .2)); s.stem(p, .010, 0x4a3828); tips += [(q, a) for q in p[2:]]
    for i in range(n): (x, y), a = tips[g.integers(len(tips))]; b = a + g.uniform(-1.5, 1.5) * rag; s.leaf(x + g.uniform(-.03, .03), y + g.uniform(-.03, .03), b, L * g.uniform(.7, 1.2), W * g.uniform(.8, 1.2), cols[g.integers(len(cols))], z=g.uniform(0, .12), droop=g.uniform(-.3, .3))
    return s
def frond(cols, n=30, L=.95, l=.36, w=.030, seed=2, up=.75, droop=.7, taper=1.):
    s = Sp(seed); g = s.g; s.stem([(.5, y * L) for y in np.linspace(0, 1, 8)], .011, 0x7a7a3a)
    for i in range(n):
        t = (i + .5) / n
        for k in (-1, 1): s.leaf(.5, .03 + t * L * .95, k * (up + g.uniform(-.06, .06)) * (1.25 - .7 * t), l * (sin(min(t * 2.6 + .35, pi / 2)) * (1 - .62 * t ** 2 * taper)) * g.uniform(.9, 1.08), w, cols[g.integers(len(cols))], z=.02 * g.random(), droop=k * droop, prof=[(0, .5), (.3, 1), (.7, .75), (1, .03)])
    return s
def tuft(cols, n=90, seed=3, L=.8, w=.02, sp=.75, head=None):
    s = Sp(seed); g = s.g
    for i in range(n): a = g.uniform(-sp, sp); l = L * g.uniform(.45, 1.15) * (1 - .3 * abs(a)); x = .5 + g.uniform(-.14, .14) + a * .06; s.leaf(x, 0, a * .6, l, w * g.uniform(.7, 1.4), cols[g.integers(len(cols))], z=g.uniform(0, .1), droop=a * g.uniform(.3, 1.2), prof=[(0, .8), (.25, 1), (.6, .8), (.85, .45), (1, .02)]); (head(s, x + sin(a) * l * .8, l * .92) if head and i % 9 == 0 else None)
    return s
def pine(cols, snow=False, seed=4):
    s = Sp(seed); g = s.g; s.stem([(.5, y) for y in np.linspace(0, .95, 8)], .016, 0x4a3526)
    for i in range(15):
        t = i / 14
        for k in (-1, 1):
            a = k * (1.0 - .45 * t); L = .44 * (1 - .72 * t); x0, y0 = .5, .04 + t * .82; p = [(x0 + sin(a) * L * u, y0 + cos(a) * L * u * .75) for u in np.linspace(0, 1, 7)]; s.stem(p, .007, 0x4a3526)
            for u in np.linspace(.03, 1, 30):
                x, y = x0 + sin(a) * L * u, y0 + cos(a) * L * u * .75
                for q in (-1, 1): s.leaf(x, y, a + q * .75 + g.uniform(-.15, .15), .062, .008, cols[g.integers(len(cols))], z=.01 + .02 * g.random(), prof=[(0, .8), (.5, 1), (1, .1)])
                if snow and g.random() < .55: s.leaf(x + g.uniform(-.01, .01), y + .006, a, .07, .030, 0xf2f6fa, z=.05, var=.04, prof=[(0, .4), (.3, 1), (.7, .9), (1, .2)])
    for q in np.linspace(-.6, .6, 9): s.leaf(.5, .88, q, .09, .009, cols[0])
    return s
def flowers(cols, leafc, n=46, r=.036, seed=5, pet=9, W=.7):
    s = broad(leafc, n=95, L=.11, W=.05, seed=seed); g = s.g
    for i in range(n):
        a = g.uniform(-1, 1); d = g.uniform(.35, .84) * (1 - .15 * abs(a)); x, y = .5 + sin(a) * d * .62, cos(a) * d; q = cols[g.integers(len(cols))]; R = r * g.uniform(.8, 1.25)
        for ring_ in ((1, .16), (.62, .19)) if pet > 7 else ((1, .16),):
            for j in range(pet): s.leaf(x, y, j / pet * tau + ring_[0], R * ring_[0], R * W, q, z=ring_[1], var=.12, fold=.1)
        s.leaf(x, y - R * .15, 0, R * .3, R * .3, 0xe8a820, z=.21)
    return s
def cells_():
    G3 = [0x3f6b22, 0x4f7d2a, 0x5f8c34, 0x355a1e]; o = {}
    o[0, 0] = broad(G3, 7, 170, .12, .06, 1); o[1, 0] = broad([0x2f6326, 0x3f7a2c, 0x57903a, 0x2a5522], 6, 95, .22, .10, 12); o[2, 0] = frond([0x4a7f2c, 0x5c9236, 0x3d6e26], 26, .95, .30, .055, 6, .95, .35); o[3, 0] = frond([0x55802e, 0x6b943a, 0x47702a, 0x8a9a44], 44, .97, .44, .026, 7, .95, .75, .85)
    o[0, 1] = pine([0x26482c, 0x2f5534, 0x1f3d26]); o[1, 1] = pine([0x2c4a34, 0x35563c, 0x243f2c], True); o[2, 1] = tuft([0x5f8a30, 0x73993a, 0x4d7628, 0x8fa648]); o[3, 1] = tuft([0xc0a45c, 0xad8c46, 0xd4bb78, 0x937a3c], 80, 9)
    def cat(s, x, y): s.leaf(x, y, 0, .16, .035, 0x5a3418, z=.15, prof=[(0, .5), (.08, 1), (.9, 1), (1, .3)], fold=-.3)
    o[0, 2] = tuft([0x5d7d34, 0x6f8f3e, 0x4c6a2c], 60, 10, .92, .022, .42, cat); o[1, 2] = flowers([0xffffff, 0xf4f0f8], G3, 44, .040, 15, 6, .55); o[2, 2] = flowers([0xf08a14, 0xf7a626, 0xe86c0c], [0x3f6b22, 0x54802c], 62, .044, 16, 12, .5)
    s = Sp(20); g = s.g
    for i in range(15):
        x = .08 + i * .06; l = g.uniform(.5, .97); p = [(x + .03 * sin(t * 6 + i), 1 - t * l) for t in np.linspace(0, 1, 12)]; s.stem(p, .006, 0x4a5a30)
        for (px, py) in p * 2: s.leaf(px, py, pi + g.uniform(-.9, .9), g.uniform(.05, .10), .035, [0x5c7a3a, 0x7a8f56, 0x48682e][g.integers(3)], z=g.uniform(0, .05))
    o[3, 2] = s; o[0, 3] = broad([0x57762c, 0x6a8a36, 0x44621f, 0x86973f], 9, 260, .085, .050, 21)
    s = Sp(22); g = s.g
    def br(x, y, a, L, r, d):
        p = bend(a, L, 6, x, y, g.uniform(-.5, .5)); s.stem(p, r, 0x5a4a3c)
        if d: [br(*p[k], a + q * g.uniform(.35, .9), L * g.uniform(.45, .7), r * .6, d - 1) for k, q in ((2, 1), (3, -1), (4, 1), (5, -.4))]
    [br(.5, 0, a, .5, .016, 3) for a in (-.35, .05, .4)]; o[1, 3] = s
    s = Sp(23); g = s.g; s.stem([(.5, y) for y in np.linspace(0, .85, 6)], .016, 0x6a7a34)
    for i in range(20): t = i / 19; [s.leaf(.5, .1 + t * .75, k * (1.25 - .75 * t), .34 * (1 - .4 * t), .13, [0x4f8a34, 0x63a040, 0x3f7429][g.integers(3)], z=.03 + .06 * g.random(), droop=k * .4) for k in (-1, 1)]
    o[2, 3] = s; s = Sp(24)
    for a in np.linspace(-1.35, 1.35, 23): s.leaf(.5, .02, a, .9 * (1 - .28 * abs(a)), .085, [0x6f9478, 0x5a8066, 0x84a68a][s.g.integers(3)], z=.05 * s.g.random(), droop=a * .12, prof=[(0, 1), (.3, 1.05), (.7, .7), (1, .02)], var=.12)
    o[3, 3] = s; return o
def render(out, px=512):
    s = bpy.context.scene; A = np.zeros((4 * px, 4 * px, 4), 'u1'); o = cells_()
    for (cx, cy), sp in o.items():
        for q in list(bpy.data.objects): bpy.data.objects.remove(q)
        me = bpy.data.meshes.new('l'); me.from_pydata(np.concatenate(sp.V).tolist(), [], sp.F); C = np.concatenate(sp.C); a = me.color_attributes.new('col', 'FLOAT_COLOR', 'POINT'); a.data.foreach_set('color', np.c_[np.clip(C, 0, 1), np.ones(len(C))].astype('f').ravel()); ob = bpy.data.objects.new('l', me); s.collection.objects.link(ob)
        m = bpy.data.materials.new('l'); m.use_nodes = True; t = m.node_tree; t.nodes.clear(); N, L = t.nodes, t.links; e = N.new('ShaderNodeEmission'); L.new(e.outputs[0], N.new('ShaderNodeOutputMaterial').inputs[0]); c = N.new('ShaderNodeVertexColor'); c.layer_name = 'col'; ao = N.new('ShaderNodeAmbientOcclusion'); ao.inputs['Distance'].default_value = .06; ao.samples = 8; q = N.new('ShaderNodeNewGeometry'); d = N.new('ShaderNodeVectorMath'); d.operation = 'DOT_PRODUCT'; d.inputs[1].default_value = (-.35, .6, .72); L.new(q.outputs['Normal'], d.inputs[0]); r = N.new('ShaderNodeMath'); r.operation = 'MULTIPLY_ADD'; r.inputs[1].default_value = .55; r.inputs[2].default_value = .6; L.new(d.outputs['Value'], r.inputs[0]); w = N.new('ShaderNodeMath'); w.operation = 'MULTIPLY'; L.new(r.outputs[0], w.inputs[0]); L.new(ao.outputs['AO'], w.inputs[1]); k = N.new('ShaderNodeVectorMath'); k.operation = 'SCALE'; L.new(c.outputs[0], k.inputs[0]); L.new(w.outputs[0], k.inputs[3]); L.new(k.outputs[0], e.inputs[0]); me.materials.append(m)
        cam = bpy.data.cameras.new('c'); cam.type = 'ORTHO'; cam.ortho_scale = 1; co = bpy.data.objects.new('c', cam); co.location = (.5, .5, 3); s.collection.objects.link(co); s.camera = co; s.render.resolution_x = s.render.resolution_y = px; s.render.film_transparent = True; s.render.image_settings.file_format = 'PNG'; s.render.image_settings.color_mode = 'RGBA'; s.view_settings.view_transform = 'Standard'; s.cycles.samples = 24; s.cycles.use_denoising = False; s.cycles.max_bounces = 0; s.render.filepath = '/tmp/leaf.png'; bpy.ops.render.render(write_still=True)
        I = np.asarray(Image.open('/tmp/leaf.png')).copy(); al = I[..., 3]; ix = nd.distance_transform_edt(al < 140, return_distances=False, return_indices=True); I[..., :3] = I[..., :3][ix[0], ix[1]]; I[:3], I[-1:], I[:, :3], I[:, -3:] = I[:3] * [1, 1, 1, 0], I[-1:], I[:, :3] * [1, 1, 1, 0], I[:, -3:] * [1, 1, 1, 0]; A[cy * px:cy * px + px, cx * px:cx * px + px] = I
    Image.fromarray(A).save(out + '/leaves.webp', quality=88, alpha_quality=90, exact=True, method=5); b = Image.new('RGB', (4 * px, 4 * px), (150, 160, 170)); im = Image.fromarray(A); b.paste(im, mask=im.split()[3]); b.resize((1024, 1024)).save('/home/user/lf.jpg')
if __name__ == '__main__': render(sys.argv[1])
