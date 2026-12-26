"""Ground surfaces: real scattered geometry (blades, leaves, pebbles, stones) on a tile
that wraps at its edges, photographed from above in Cycles as colour, normal and height."""
from lib import *
import textures as TX
from textures import noise as fn, eq, cells, ss, blur
from PIL import Image
G = 512; g = np.random.default_rng(11)
def lerp3(a, b, t): return lin(a) + (lin(b) - lin(a)) * np.clip(t, 0, 1)[..., None]
def base(h, c):
    """Grid from a wrapping height map (metres, tile = 1 unit) and a colour map; padded so nothing ends at the edge."""
    P = 40; H = np.pad(h, P, mode='wrap'); C = np.pad(c, ((P, P), (P, P), (0, 0)), mode='wrap'); n = G + 2 * P; X, Y = np.meshgrid((np.arange(n) - P + .5) / G, (np.arange(n) - P + .5) / G)
    V = np.stack([X, Y, H], -1).reshape(-1, 3); i = np.arange(n * n).reshape(n, n); F = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4); return V, F, C.reshape(-1, 3)
def wrap(p, r):
    """Positions plus the copies needed across the edges."""
    o = []
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1): q = p + [dx, dy]; o.append((q, np.all((q > -r) & (q < 1 + r), 1)))
    return np.concatenate([q[m] for q, m in o]), np.concatenate([np.where(m)[0] for q, m in o])
def at(h, p): return h[(p[:, 1] * G).astype(int) % G, (p[:, 0] * G).astype(int) % G]
def blades(h, n, L, w, cols, lean=.9, seg=4, mask=None, dry=0.):
    p = g.random((n, 2)); p = p if mask is None else p[at(mask, p) > g.random(n)]; q, i = wrap(p, L * 1.6); m = len(p); a = g.uniform(0, tau, m)[i]; l = (L * g.uniform(.5, 1.3, m))[i]; k = (lean * g.uniform(.4, 1.5, m))[i]; W = (w * g.uniform(.7, 1.4, m))[i]
    c = np.array([lin(x) for x in cols])[g.integers(0, len(cols), m)][i] * g.uniform(.7, 1.3, m)[i][:, None]; z0 = at(h, q % 1); V, C = [], []; dx, dy = np.cos(a), np.sin(a)
    for j in range(seg + 1):
        t = j / seg; r = l * np.sin(np.minimum(k * t, 1.5)) * t; z = z0 + l * t * np.cos(np.minimum(k * t, 1.5)); ww = W * (1 - t ** 1.6) + 1e-5
        for s in (-1, 1): V.append(np.stack([q[:, 0] + dx * r - dy * ww * s, q[:, 1] + dy * r + dx * ww * s, z + .0006 * (s > 0)], -1)); C.append(c * (.45 + .75 * t))
    N = len(q); V = np.stack(V, 1).reshape(-1, 3); C = np.stack(C, 1).reshape(-1, 3); b = np.arange(N)[:, None] * (2 * seg + 2); F = np.concatenate([b + [2 * j, 2 * j + 1, 2 * j + 3, 2 * j + 2] for j in range(seg)]); return V, F, C
def leaves(h, n, L, cols, asp=.42, lift=.25, mask=None):
    p = g.random((n, 2)); p = p if mask is None else p[at(mask, p) > g.random(n)]; q, i = wrap(p, L); m = len(p); a = g.uniform(0, tau, m)[i]; l = (L * g.uniform(.5, 1.2, m))[i]; t = g.uniform(-lift, lift, (m, 2))[i]; cu = g.uniform(-.4, .5, m)[i]
    c = np.array([lin(x) for x in cols])[g.integers(0, len(cols), m)][i] * g.uniform(.6, 1.3, m)[i][:, None]; z0 = at(h, q % 1) + g.uniform(0, .012, m)[i]; pr = [(0, 0), (.25, .75), (.55, .9), (.8, .55), (1, 0)]; V, C = [], []
    for u, v in pr:
        for s in (-1, 0, 1): x = (u - .5) * l; y = v * s * asp * l * .6; V.append(np.stack([q[:, 0] + np.cos(a) * x - np.sin(a) * y, q[:, 1] + np.sin(a) * x + np.cos(a) * y, z0 + x * t[:, 0] + y * t[:, 1] + abs(s) * v * l * .12 * (1 + cu) + .004], -1)); C.append(c * (1.25 if s == 0 else 1))
    N = len(q); b = np.arange(N)[:, None] * 15; F = np.concatenate([b + [3 * j + s, 3 * j + s + 1, 3 * j + s + 4, 3 * j + s + 3] for j in range(4) for s in (0, 1)]); return np.stack(V, 1).reshape(-1, 3), F, np.stack(C, 1).reshape(-1, 3)
def stones(h, n, r, cols, flat=.6, mask=None, sink=.35, kinds=6, rough=.35):
    b = bmesh.new(); bmesh.ops.create_icosphere(b, subdivisions=2, radius=1); B = np.array([v.co[:] for v in b.verts]); F0 = np.array([[v.index for v in f.verts] for f in b.faces]); b.free(); K = np.stack([B * (1 + rough * np.array([mnoise.fractal(Vector(p) * 1.1 + Vector((k * 5.3, 0, 0)), 1, 2, 3) for p in B]))[:, None] for k in range(kinds)])
    p = g.random((n, 2)); p = p if mask is None else p[at(mask, p) > g.random(n)]; rr = r[0] * (r[1] / r[0]) ** (g.random(len(p)) ** 2.2); q, i = wrap(p, r[1] * 1.3); m = len(p); a = g.uniform(0, tau, m)[i]; s = rr[i]; k = g.integers(0, kinds, m)[i]; e = g.uniform(.65, 1.2, (m, 2))[i]
    c = np.array([lin(x) for x in cols])[g.integers(0, len(cols), m)][i] * g.uniform(.65, 1.3, m)[i][:, None]; V = K[k]; x = V[..., 0] * (s * e[:, 0])[:, None]; y = V[..., 1] * (s * e[:, 1])[:, None]; z = V[..., 2] * (s * flat)[:, None]
    V = np.stack([q[:, :1] + x * np.cos(a)[:, None] - y * np.sin(a)[:, None], q[:, 1:] + x * np.sin(a)[:, None] + y * np.cos(a)[:, None], at(h, q % 1)[:, None] + z + (s * flat * (1 - 2 * sink))[:, None]], -1); N = len(q); F = (np.arange(N)[:, None, None] * len(B) + F0[None]).reshape(-1, 3); return V.reshape(-1, 3), F, np.repeat(c, len(B), 0)
def twigs(h, n, L, r, cols):
    p = g.random((n, 2)); q, i = wrap(p, L); a = g.uniform(0, tau, n)[i]; l = (L * g.uniform(.3, 1, n))[i]; V, C = [], []; c = np.array([lin(x) for x in cols])[g.integers(0, len(cols), n)][i]; z0 = at(h, q % 1)
    for t in (-.5, .5):
        for s, z in ((-1, 0), (0, 1.4), (1, 0)): V.append(np.stack([q[:, 0] + np.cos(a) * l * t - np.sin(a) * r * s, q[:, 1] + np.sin(a) * l * t + np.cos(a) * r * s, z0 + r * z + .006], -1)); C.append(c * (1.1 if s == 0 else .8))
    b = np.arange(len(q))[:, None] * 6; F = np.concatenate([b + [0, 1, 4, 3], b + [1, 2, 5, 4]]); return np.stack(V, 1).reshape(-1, 3), F, np.stack(C, 1).reshape(-1, 3)
def shoot(name, parts, out, px=1024, depth=.05, aod=.05):
    s = bpy.context.scene
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    for me in list(bpy.data.meshes): bpy.data.meshes.remove(me)
    for V, F, C in parts:
        me = bpy.data.meshes.new(name); me.vertices.add(len(V)); me.vertices.foreach_set('co', V.astype('f').ravel()); k = F.shape[1]; me.loops.add(F.size); me.loops.foreach_set('vertex_index', F.ravel().astype('i')); me.polygons.add(len(F)); me.polygons.foreach_set('loop_start', np.arange(len(F)) * k); me.polygons.foreach_set('use_smooth', np.ones(len(F), bool)); me.update(); a = me.color_attributes.new('col', 'FLOAT_COLOR', 'POINT'); a.data.foreach_set('color', np.c_[np.clip(C, 0, 1), np.ones(len(C))].astype('f').ravel()); o = bpy.data.objects.new(name, me); s.collection.objects.link(o)
    cam = bpy.data.cameras.new('c'); cam.type = 'ORTHO'; cam.ortho_scale = 1; co = bpy.data.objects.new('c', cam); co.location = (.5, .5, 3); s.collection.objects.link(co); s.camera = co; s.render.resolution_x = s.render.resolution_y = px; s.render.image_settings.file_format = 'PNG'; s.render.filter_size = 1.2; ims = {}
    for kind in ('col', 'nrm', 'hgt'):
        m = bpy.data.materials.new(kind); m.use_nodes = True; t = m.node_tree; t.nodes.clear(); N, L = t.nodes, t.links; e = N.new('ShaderNodeEmission'); L.new(e.outputs[0], N.new('ShaderNodeOutputMaterial').inputs[0])
        if kind == 'col': c = N.new('ShaderNodeVertexColor'); c.layer_name = 'col'; ao = N.new('ShaderNodeAmbientOcclusion'); ao.inputs['Distance'].default_value = aod; ao.samples = 8; p = N.new('ShaderNodeMath'); p.operation = 'POWER'; p.inputs[1].default_value = .8; L.new(ao.outputs['AO'], p.inputs[0]); k = N.new('ShaderNodeVectorMath'); k.operation = 'SCALE'; L.new(c.outputs[0], k.inputs[0]); L.new(p.outputs[0], k.inputs[3]); L.new(k.outputs[0], e.inputs[0])
        elif kind == 'nrm': q = N.new('ShaderNodeNewGeometry'); k = N.new('ShaderNodeVectorMath'); k.operation = 'MULTIPLY_ADD'; k.inputs[1].default_value = k.inputs[2].default_value = (.5, .5, .5); L.new(q.outputs['Normal'], k.inputs[0]); L.new(k.outputs[0], e.inputs[0])
        else: q = N.new('ShaderNodeNewGeometry'); x = N.new('ShaderNodeSeparateXYZ'); L.new(q.outputs['Position'], x.inputs[0]); k = N.new('ShaderNodeMapRange'); k.inputs[1].default_value = -depth; k.inputs[2].default_value = depth; L.new(x.outputs[2], k.inputs[0]); L.new(k.outputs[0], e.inputs[0])
        s.view_settings.view_transform = 'Standard' if kind == 'col' else 'Raw'; s.cycles.samples = 40 if kind == 'col' else 10; s.cycles.use_denoising = False; s.cycles.max_bounces = 0
        for o in bpy.data.objects:
            if o.type == 'MESH': o.data.materials.clear(); o.data.materials.append(m)
        s.render.filepath = f'/tmp/g_{name}_{kind}.png'; bpy.ops.render.render(write_still=True); ims[kind] = np.asarray(Image.open(s.render.filepath).convert('RGB')).copy()
    N = ims['nrm']; N[..., 2] = ims['hgt'][..., 0]; Image.fromarray(ims['col']).save(f'{out}/{name}.jpg', quality=84); Image.fromarray(N).resize((512, 512), Image.LANCZOS).save(f'{out}/{name}_n.jpg', quality=88, subsampling=0); print('ground', name, flush=True)

F = lambda b, lo=1, hi=200, **k: fn(b, lo, hi, **k)
def grass(cols, dirt, L=.045): h = F(1.9, 1, 40) * .03; c = lerp3(dirt, cols[0], eq(F(1.6, 2, 60)) * .5); return [base(h, c), blades(h, 30000, L, .0013, cols, 1.0), stones(h, 60, (.003, .010), [0x8a8272, 0x6d675a])]
def earth(a, b, n=900, r=(.0018, .014), st=(0x9a8f7c, 0x7a7060, 0x5e564a), amp=.022): m = eq(F(1.5, 2, 200)); h = F(1.7, 1, 120) * amp + F(.8, 20, 256) * amp * .12; return h, lerp3(a, b, m * .8 + F(.6, 20, 256) * .3 - .05), stones(h, n, r, list(st))
def recipes():
    R = {}; add = lambda n: lambda f: R.__setitem__(n, f)
    add('grass')(lambda: grass([0x5d7a2c, 0x6f8c36, 0x4d6a26, 0x86983f], 0x4a3a22)); add('dry')(lambda: grass([0xb79a55, 0xa68745, 0xc9b06c, 0x8a7a3c], 0x7a5c38, .05))
    def jungle(): h, c, s = earth(0x3a2a18, 0x54402a, 300, (.002, .010)); return [base(h, c), s, leaves(h, 1500, .055, [0x6a4a22, 0x8a5e2a, 0x4d3a1c, 0x7a7030, 0x4f6a28]), twigs(h, 160, .12, .0016, [0x4a3624, 0x6a543a]), blades(h, 6000, .05, .0014, [0x4a7028, 0x5c8430, 0x3c5c22], mask=eq(F(1.8, 1, 14)) ** 2)]
    add('jungle')(jungle)
    def road(): h, c, s = earth(0x7a5836, 0x9a7448, 1500, (.0015, .011)); return [base(h, c), s]
    add('road')(road); add('redroad')(lambda: (lambda e: [base(e[0], e[1]), e[2]])(earth(0x8a4526, 0xb0653a, 1100, st=(0xa86a4a, 0x7a4028, 0xc08a60)))); add('dark')(lambda: (lambda e: [base(e[0], e[1]), e[2]])(earth(0x2c241e, 0x4a3c30, 1100, st=(0x6a6258, 0x4a443e))))
    def sand(a, b, extra=None, k=.009):
        rp = np.sin((TX.Y * 15 + (F(1.8, 1, 10) - .5) * 3.2 + 0) * tau); h = F(2, 1, 20) * .02 + rp * k * (.4 + .6 * eq(F(2, 1, 6))) + F(.5, 40, 256) * .003; c = lerp3(a, b, .5 + rp * .18 + (eq(F(1.5, 1, 40)) - .5) * .5 + (F(.4, 60, 256) - .5) * .8); return [base(h, c), stones(h, 90, (.002, .008), [0xb09a78, 0x8a7a60])] + (extra(h) if extra else [])
    add('sand')(lambda: sand(0xc4965c, 0xe0b87c)); add('beach')(lambda: sand(0xd8c096, 0xeedcb4, lambda h: [stones(h, 70, (.004, .012), [0xf4e6d2, 0xe8b8a0, 0xffffff], .35)], .005)); add('ash')(lambda: sand(0x26231f + 0x040404, 0x4a4540, lambda h: [stones(h, 700, (.002, .012), [0x3a3431, 0x5a4a42, 0x231f1d])], .004))
    def cracked(a, b, n=46, w=.014, d=.03, dome=.012): d1, d2, t = cells(n, seed=21); e = d2 - d1 + (F(1.2, 5, 90) - .5) * .02; k = ss(0, w, e); h = k * d - d1 * dome * 6 + F(1.4, 4, 150) * .008; return h, lerp3(a, b, k * .75 + (t - .5) * .35 + (F(.8, 10, 256) - .5) * .5)
    add('cracked')(lambda: (lambda e: [base(*e), stones(e[0], 160, (.002, .009), [0x9a7a58, 0xb8987a])])(cracked(0x4a2c1a, 0xb98a5c)))
    def salt(): d1, d2, t = cells(17, seed=31); e = d2 - d1; r = np.exp(-(e / .020) ** 2); f = F(.7, 12, 256); h = r * .022 * (.6 + f) + F(1.3, 5, 200) * .006; return [base(h, lerp3(0xcfcac2, 0xfbfaf6, .45 + r * .7 + (eq(F(1.6, 1, 60)) - .5) * .5)), stones(h, 1400, (.001, .005), [0xffffff, 0xeeeae4], .7, mask=np.clip(r + .08, 0, 1))]
    add('salt')(salt)
    def concrete(slab=True): c = eq(F(2., 1, 14)); q = np.minimum(np.abs((TX.X * 2) % 1 - .5), np.abs((TX.Y * 2) % 1 - .5)); j = ss(0, .008, .5 - np.maximum(np.abs((TX.X * 2) % 1 - .5), np.abs((TX.Y * 2) % 1 - .5))); d1, d2, _ = cells(8, seed=5); ck = (1 - ss(0, .004, d2 - d1 + (F(1.3, 4, 90) - .5) * .05)) * (c > .5); h = j * .02 - ck * .012 + F(.6, 20, 256) * .004; b = .55 + (c - .5) * .5 + (F(.5, 30, 256) - .5) * .4 - ck * .5 - (1 - j) * .6 - ss(.8, 1, eq(F(1.9, 2, 20))) * .4; return [base(h, lerp3(0x3c3b3a, 0x9c9890, b))]
    add('concrete')(concrete)
    def asphalt(): f = F(.35, 50, 256); h = f * .010 + F(1.8, 1, 30) * .006; d1, d2, _ = cells(10, seed=8); ck = (1 - ss(0, .004, d2 - d1 + (F(1.3, 4, 90) - .5) * .05)) * (eq(F(2, 1, 8)) > .55); return [base(h - ck * .01, lerp3(0x1c1c1e, 0x4c4b4c, .3 + (eq(f) - .5) * .5 + (eq(F(2., 1, 12)) - .5) * .4 - ck * .5)), stones(h, 2600, (.0012, .0032), [0x6a6866, 0x504e4e, 0x8a8682], .5, sink=.6)]
    add('asphalt')(asphalt)
    add('snow')(lambda: (lambda h: [base(h, lerp3(0xd4dfea, 0xffffff, .55 + (eq(F(1.8, 1, 60)) - .5) * .5 + (F(.4, 60, 256) - .5) * .3)), stones(h, 40, (.003, .012), [0xe8eef4], .5)])(F(2.1, 1, 50) * .05 + F(.6, 30, 256) * .003))
    def snowroad(): h, c, s = earth(0x5a4c40, 0x7a6a58, 700); m = ss(.35, .6, eq(F(1.6, 1, 60))); return [base(h + m * .012, c * (1 - m[..., None]) + lin(0xe4ebf2) * m[..., None]), s]
    add('snowroad')(snowroad)
    def mud(): h = eq(F(1.8, 2, 40)) * .035 + F(.9, 12, 200) * .006; return [base(h, lerp3(0x2a2014, 0x57452c, eq(h) * .8 + (F(.7, 20, 256) - .5) * .3)), leaves(h, 220, .045, [0x5a4a22, 0x4a5a28, 0x6a4a20]), twigs(h, 60, .1, .0016, [0x3a2c1c])]
    add('mud')(mud)
    add('moss')(lambda: (lambda h: [base(h, lerp3(0x24341a, 0x56702e, eq(F(1.2, 4, 120)))), blades(h, 26000, .014, .0011, [0x5a7a2e, 0x486a26, 0x7a9a3c], 1.2, 2), leaves(h, 160, .04, [0x7a5a2a, 0x5a6a2a])])(eq(F(1.7, 2, 50)) * .035))
    def lavarock(): h, c = cracked(0x120e0d, 0x3c3431, 34, .03, .035, .02); return [base(h + F(.9, 8, 200) * .014, c), stones(h, 700, (.002, .016), [0x2e2826, 0x443a36, 0x1c1817], .8)]
    add('lavarock')(lavarock)
    def gravel(cols=(0x8a8278, 0xa49a8c, 0x6a645c, 0x57504a)): h = F(1.6, 1, 40) * .014; return [base(h, lerp3(0x3e3830, 0x5a5248, F(1, 5, 200))), stones(h, 5200, (.004, .015), list(cols), .7)]
    add('gravel')(gravel)
    def paved(n, a, b, gc, moss=None, w=.022, seed=3, sq=False):
        if sq: ry = np.floor(TX.Y * n); sx = (TX.X * n * .5 + (ry % 2) * .5) % 1; e = np.minimum(np.minimum(sx, 1 - sx) * 2 / n, np.minimum(TX.Y * n % 1, 1 - TX.Y * n % 1) / n); t = np.random.default_rng(2).random((n, n * 2))[ry.astype(int) % n, np.floor(TX.X * n * .5 + (ry % 2) * .5).astype(int) % (n // 2)]
        else: d1, d2, t = cells(n, seed=seed, jitter=.5); e = d2 - d1
        k = ss(0, w, e + (F(1.3, 6, 120) - .5) * w); h = k * .03 + (t - .5) * .008 + F(1.2, 6, 200) * .008; c = lerp3(a, b, .5 + (t - .5) * .7 + (F(1, 6, 256) - .5) * .7); m = (1 - k)[..., None]; c = c * (1 - m) + lin(gc) * m; P = [base(h, c)]
        if moss: P.append(blades(h, 26000, .018, .0012, moss, 1.1, 3, mask=np.clip((1 - k) * 1.2 + ss(.72, .95, eq(F(1.7, 1, 20))) * .7, 0, 1)))
        return P
    add('cobble')(lambda: paved(110, 0x4e4a48, 0x8a8480, 0x2a2622, w=.018)); add('ruin')(lambda: paved(6, 0x6e6a58, 0xa09a82, 0x3a3a22, [0x5a7a2e, 0x7a9a3c, 0x4a6a26], .02, sq=True)); add('pavers')(lambda: paved(12, 0x8a5a44, 0xc08a6a, 0x4a3a30, w=.010, sq=True))
    def petals(): h, c, s = earth(0x2e2018, 0x4c3626, 260); return [base(h, c), s, leaves(h, 1700, .020, [0xf08a1a, 0xf7a62a, 0xe06a10, 0xc9235a], .8, .5, mask=eq(F(1.8, 1, 12))), blades(h, 7000, .04, .0012, [0x4a5a28, 0x5a6a30], mask=1 - eq(F(1.8, 1, 12)))]
    add('petals')(petals)
    add('ice')(lambda: (lambda d: [base(F(1.6, 1, 60) * .008, lerp3(0x8fb8cc, 0xeaf6fb, .35 + (eq(F(2, 1, 16)) - .5) * .5 + (1 - ss(0, .010, d[1] - d[0] + (TX.noise(1.4, 4, 60) - .5) * .02)) * .6 + ss(.6, .9, eq(F(1.7, 1, 40))) * .3))])(cells(14, seed=44)))
    add('ore')(lambda: (lambda e: [base(e[0], e[1]), e[2]])(earth(0x6a5038, 0xa88058, 3200, (.003, .018), st=(0x9a6a44, 0x7a5a44, 0x4a8a7a, 0xb08a60, 0x5a4a3e))))
    return R
if __name__ == '__main__':
    out = sys.argv[1]; R = recipes(); names = sys.argv[2].split(',') if len(sys.argv) > 2 else list(R); print(len(R), 'surfaces')
    for n in names:
        depth = .05; shoot(n, R[n](), out, depth=depth)
