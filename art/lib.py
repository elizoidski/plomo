"""Modelling kit used by every Plomo asset. Runs inside Blender (bpy).

Assets are written in the game's axes: x right, y up, z forward, metres.
In the .blend file they are turned to Blender's z-up. Every asset ends as one
Blender mesh object with materials, baked ambient occlusion and edge wear, plus
a lighter version for distance, and is then packed for the game.
"""
import bpy, bmesh, math, random, struct, json, os, sys, zlib, base64, time
import numpy as np
from mathutils import Matrix, Vector, noise as mnoise
from math import sin, cos, pi, tau, radians, sqrt, atan2

# name: (detail layer, repeats per metre, normal strength, colour variation, roughness, metalness, edge wear)
MATS = {
    'paint':    ('paint', 1.0, .35, .22, .42, .0, .85), 'mil':      ('paint', 1.0, .5, .3, .68, .0, .7),
    'camo':     ('camo', .55, .2, .9, .72, .0, .55),    'steel':    ('metal', 1.6, .4, .3, .42, .9, .5),
    'gun':      ('metal', 5.0, .3, .3, .40, .75, .9),    'chrome':   ('metal', 1.0, .1, .1, .14, 1., .0),
    'brass':    ('metal', 4.0, .3, .3, .28, 1., .2),     'gold':     ('metal', 4.0, .15, .15, .2, 1., .0),
    'rust':     ('rust', .8, .8, .9, .85, .25, .3),      'alu':      ('metal', 1.5, .3, .2, .36, .9, .3),
    'rubber':   ('rubber', 2.5, .6, .3, .88, .0, .1),    'plastic':  ('paint', 2.0, .15, .1, .5, .0, .15),
    'glass':    ('paint', .5, .02, .05, .06, .0, .0),    'fabric':   ('weave', 5.0, .7, .35, .92, .0, .15),
    'denim':    ('weave', 7.0, .8, .5, .95, .0, .25),    'knit':     ('knit', 4.0, 1., .45, .97, .0, .0),
    'burlap':   ('weave', 2.2, 1., .5, .97, .0, .2),     'leather':  ('leather', 3.0, .8, .35, .55, .0, .5),
    'skin':     ('skin', 3.0, .55, .25, .55, .0, .0),    'hide':     ('hide', 1.0, 1., .5, .6, .0, .0),
    'hair':     ('fur', 3.0, 1., .7, .7, .0, .0),        'fur':      ('fur', 2.0, 1., .7, .9, .0, .0),
    'wood':     ('wood', .8, .8, .7, .78, .0, .5),       'bark':     ('bark', .8, 1.2, .8, .95, .0, .0),
    'plaster':  ('plaster', .5, .6, .4, .92, .0, .3),    'concrete': ('concrete', .4, .7, .6, .9, .0, .35),
    'tile':     ('clay', 1.2, .6, .6, .8, .0, .4),       'thatch':   ('straw', .8, 1.4, .9, .97, .0, .0),
    'stone':    ('rock', .35, 1.2, .8, .9, .0, .35),     'sandst':   ('strata', .3, 1.1, .8, .93, .0, .35),
    'leaf':     ('leaf', 1.5, .7, .6, .6, .0, .0),       'snow':     ('snow', .5, .5, .15, .75, .0, .0),
    'ice':      ('ice', .4, .6, .5, .12, .0, .0),        'bone':     ('plaster', 2.0, .4, .4, .7, .0, .0),
    'cloth':    ('weave', 4.0, .5, .3, .85, .0, .0),     'dirt':     ('dirt', .6, 1.2, .8, .98, .0, .0),
    'lava':     ('rock', .5, 1.4, .8, .8, .0, .0),       'marble':   ('concrete', .5, .1, .5, .3, .0, .1),
    'glow':     ('paint', 1., 0., 0., .5, .0, .0),       'lamp':     ('paint', 1., 0., 0., .3, .0, .0),
    'water':    ('ice', .5, .5, .1, .05, .0, .0),        'card':     ('leaf', 1., 0., 0., .7, .0, .0),
    'flag':     ('weave', 3.0, .4, .2, .9, .0, .0),      'magma':    ('rock', .6, 1., 1., .8, .0, .0),
    'crystal':  ('ice', 1., .3, .3, .08, .0, .0),        'shell':    ('hide', 2., .8, .5, .4, .0, .3),
}
MAT_ID = {k: i for i, k in enumerate(MATS)}
TINT = 64          # flag: multiply by the colour the game asks for
SWAY = 128         # flag: moves in the wind

def lin(h):
    if not isinstance(h, int): return np.array(h, 'f')
    c = np.array([(h >> 16) & 255, (h >> 8) & 255, h & 255]) / 255.
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4).astype('f')
def srgb(c):
    c = np.clip(c, 0, 1); return np.where(c <= .0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - .055)

def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene; s.render.engine = 'CYCLES'; s.cycles.device = 'CPU'; s.cycles.samples = 48
    s.render.bake.margin = 0
    w = bpy.data.worlds.new('w'); s.world = w; w.light_settings.distance = 1.2
    for n, m in MATS.items():
        b = bpy.data.materials.new(n); b.use_nodes = True; p = b.node_tree.nodes.get('Principled BSDF')
        if p:
            p.inputs['Roughness'].default_value = m[4]; p.inputs['Metallic'].default_value = m[5]
            a = b.node_tree.nodes.new('ShaderNodeVertexColor'); a.layer_name = 'col'
            b.node_tree.links.new(a.outputs['Color'], p.inputs['Base Color'])
reset()

G2B = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))   # game axes to Blender axes
def T(x=0, y=0, z=0): return Matrix.Translation((x, y, z))
def R(ax, a): return Matrix.Rotation(a, 4, ax.upper())
def S(x, y=None, z=None):
    y = x if y is None else y; z = x if z is None else z
    return Matrix.Diagonal((x, y, z, 1))

class Kit:
    def __init__(s, name, ao=1.2, ground=True, lod=.3, sharp=38, seed=None):
        s.name, s.ao, s.ground, s.lod, s.sharp = name, ao, ground, lod, sharp
        s.rng = random.Random(seed if seed is not None else name); s.V = []; s.F = []; s.M = []; s.C = []; s.UV = []; s.W = []
        s.mt = 'plastic'; s.co = lin(0xffffff); s.fl = 0; s.var = 0.; s.stack = [Matrix()]; s.bone = None; s.n = 0; s.sm = {}
    # ---- state ----
    def m(s, mat, col=0xffffff, tint=False, sway=False, var=.0):
        s.mt, s.co, s.fl, s.var = mat, lin(col), (TINT if tint else 0) | (SWAY if sway else 0), var; return s
    class _At:
        def __init__(c, k, m): c.k, c.m = k, m
        def __enter__(c): c.k.stack.append(c.k.stack[-1] @ c.m)
        def __exit__(c, *a): c.k.stack.pop()
    def at(s, x=0, y=0, z=0, rx=0, ry=0, rz=0, sc=1):
        return Kit._At(s, T(x, y, z) @ R('Y', ry) @ R('X', rx) @ R('Z', rz) @ (S(*sc) if isinstance(sc, (tuple, list)) else S(sc)))
    def mirror(s, fn):
        for k in (-1, 1):
            fn(k)
        return s
    # ---- low level ----
    def add(s, V, F, uv=None, col=None, mats=None, w=None, xf=True):
        """V: n*3 points, F: list of faces. Winding is repaired at the end for closed pieces."""
        V = np.asarray(V, 'd').reshape(-1, 3)
        if xf:
            M = np.array(s.stack[-1]); V = V @ M[:3, :3].T + M[:3, 3]
            if np.linalg.det(M[:3, :3]) < 0: F = [f[::-1] for f in F]
        b = s.n; s.n += len(V); s.V.append(V)
        c = s.co * (1 + s.rng.uniform(-s.var, s.var)) if s.var else s.co
        s.F += [[i + b for i in f] for f in F]
        mid = MAT_ID[s.mt] | s.fl
        s.M += list(mats) if mats is not None else [mid] * len(F)
        s.C.append(np.tile(c, (len(V), 1)) if col is None else np.asarray(col, 'f').reshape(-1, 3))
        s.UV.append(np.zeros((len(V), 2)) if uv is None else np.asarray(uv, 'd'))
        s.W.append([s.bone] * len(V) if w is None else w)
        return s
    def bm(s, b, **k):
        """Add a bmesh (in local coordinates) and free it."""
        bmesh.ops.recalc_face_normals(b, faces=b.faces)
        b.verts.index_update(); s.add([v.co[:] for v in b.verts], [[v.index for v in f.verts] for f in b.faces], **k); b.free(); return s
    # ---- shapes ----
    def box(s, x, y, z, w, h, d, bev=None, tw=None, td=None, sh=0, seg=1, sx=0):
        """Box with its base centre at x,y,z. tw/td taper the top, sh/sx slide it."""
        a, b, c, e = w / 2, d / 2, (w if tw is None else tw) / 2, (d if td is None else td) / 2
        P = [(x - a, y, z - b), (x + a, y, z - b), (x + a, y, z + b), (x - a, y, z + b), (x + sx - c, y + h, z + sh - e), (x + sx + c, y + h, z + sh - e), (x + sx + c, y + h, z + sh + e), (x + sx - c, y + h, z + sh + e)]
        F = [(0, 1, 2, 3), (7, 6, 5, 4), (3, 2, 6, 7), (1, 0, 4, 5), (2, 1, 5, 6), (0, 3, 7, 4)]
        return s.solid(P, F, min(w, h, d) * .12 if bev is None else bev, seg)
    def solid(s, P, F, bev=0, seg=1):
        b = bmesh.new(); vs = [b.verts.new(p) for p in P]
        for f in F:
            try: b.faces.new([vs[i] for i in f])
            except ValueError: pass
        bmesh.ops.recalc_face_normals(b, faces=b.faces)
        if bev > 1e-4:
            es = [e for e in b.edges if len(e.link_faces) == 2 and e.calc_face_angle(0) > .35]
            bmesh.ops.bevel(b, geom=es, offset=bev, segments=seg, profile=.6, affect='EDGES', clamp_overlap=True)
        return s.bm(b)
    def ext(s, poly, d, bev=.01, plane='xy', off=0, seg=1):
        """Extrude a 2D outline by d (centred), in the xy, zy or xz plane."""
        n = len(poly); g = {'xy': lambda u, v, w: (u, v, w), 'zy': lambda u, v, w: (w, v, u), 'xz': lambda u, v, w: (u, w, v)}[plane]
        P = [g(u, v, off - d / 2) for u, v in poly] + [g(u, v, off + d / 2) for u, v in poly]
        return s.solid(P, [list(range(n))[::-1], list(range(n, 2 * n))] + [[i, (i + 1) % n, n + (i + 1) % n, n + i] for i in range(n)], bev, seg)
    def lathe(s, prof, n=24, arc=tau, cap=True, x=0, y=0, z=0, ax='y'):
        """Turn a profile of (radius, height) about an axis."""
        full = abs(arc - tau) < 1e-6; m = n if full else n + 1; V = []; F = []
        for r, h in prof:
            for i in range(m):
                a = i / n * arc; p = (r * cos(a), h, r * sin(a))
                if ax == 'z': p = (p[0], -p[2], p[1])
                elif ax == 'x': p = (p[1], -p[0], p[2])
                V.append((p[0] + x, p[1] + y, p[2] + z))
        for j in range(len(prof) - 1):
            for i in range(n):
                k = (i + 1) % m; a, b, c, d = j * m + i, j * m + k, (j + 1) * m + k, (j + 1) * m + i
                F.append((a, d, c, b))
        if cap and full:
            if prof[0][0] > 1e-4: F.append(list(range(m)))
            if prof[-1][0] > 1e-4: F.append([(len(prof) - 1) * m + i for i in range(m)][::-1])
        b = bmesh.new(); vs = [b.verts.new(p) for p in V]
        for f in F: b.faces.new([vs[i] for i in f])
        bmesh.ops.remove_doubles(b, verts=b.verts, dist=1e-5)
        return s.bm(b)
    def cyl(s, x, y, z, r0, r1=None, h=1, n=20, bev=None, ax='y'):
        """Cylinder or cone from its base; ax is the direction it grows in. Edges are rounded."""
        r1 = r0 if r1 is None else r1; e = min(r0, max(r1, .001), h) * .12 if bev is None else bev
        k = (r1 - r0) / h
        pr = [(max(r0 - e, 0), 0), (r0 + k * e, e), (r1 - k * e, h - e), (max(r1 - e, 0), h)] if e > 1e-4 and r1 > .002 else [(r0, 0), (r1, h)]
        return s.lathe(pr, n, x=x, y=y, z=z, ax=ax)
    def ball(s, x, y, z, rx, ry=None, rz=None, n=16, rot=None):
        ry = rx if ry is None else ry; rz = rx if rz is None else rz
        b = bmesh.new(); bmesh.ops.create_uvsphere(b, u_segments=n, v_segments=max(6, n * 5 // 8), radius=1)
        M = T(x, y, z) @ (rot or Matrix()) @ S(rx, ry, rz) @ R('X', -pi / 2)
        bmesh.ops.transform(b, matrix=M, verts=b.verts); return s.bm(b)
    def tube(s, pts, r, n=10, cap=True, flat=1., close=False):
        """Pipe through points. r may be a number or one value per point."""
        P = [Vector(p) for p in pts]; k = len(P); rs = [r] * k if np.isscalar(r) else list(r); V = []; F = []; up = None
        for i, p in enumerate(P):
            t = ((P[(i + 1) % k] - P[i - 1]) if close else (P[min(i + 1, k - 1)] - P[max(i - 1, 0)])).normalized()
            if up is None: up = Vector((0, 1, 0)) if abs(t.y) < .9 else Vector((0, 0, 1))
            sd = t.cross(up).normalized(); up = sd.cross(t).normalized()
            for j in range(n):
                a = j / n * tau; V.append(p + sd * cos(a) * rs[i] + up * sin(a) * rs[i] * flat)
        for i in range(k if close else k - 1):
            for j in range(n):
                q = (i + 1) % k; F.append((i * n + j, i * n + (j + 1) % n, q * n + (j + 1) % n, q * n + j))
        if cap and not close: F += [list(range(n))[::-1], [(k - 1) * n + j for j in range(n)]]
        b = bmesh.new(); vs = [b.verts.new(p) for p in V]
        for f in F: b.faces.new([vs[i] for i in f])
        return s.bm(b)
    def curve(s, pts, r, n=10, k=6, **a):
        """Pipe through a smooth curve (Catmull-Rom) with radii interpolated."""
        P = [Vector(p) for p in pts]; rs = [r] * len(P) if np.isscalar(r) else r; o = []; q = []
        for i in range(len(P) - 1):
            p0, p1, p2, p3 = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, len(P) - 1)]
            for j in range(k):
                t = j / k; o.append(.5 * ((2 * p1) + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3)); q.append(rs[i] + (rs[i + 1] - rs[i]) * t)
        return s.tube(o + [P[-1]], q + [rs[-1]], n, **a)
    def loft(s, secs, cap=True, bev=0, sub=0, seg=1, close=True):
        """Skin through cross-sections with equal point counts. sub smooths it with subdivision."""
        n = len(secs[0]); V = [p for q in secs for p in q]; F = []
        for i in range(len(secs) - 1):
            for j in range(n if close else n - 1):
                F.append((i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j))
        if cap: F += [list(range(n))[::-1], [(len(secs) - 1) * n + j for j in range(n)]]
        if sub:
            b = bmesh.new(); vs = [b.verts.new(p) for p in V]
            for f in F: b.faces.new([vs[i] for i in f])
            return s.sub(b, sub)
        return s.solid(V, F, bev, seg)
    def cutloft(s, secs, holes, sub=2, tris=None):
        """Smooth body: skin, subdivide, then cut wheel wells or windows. holes: (x,y,z,r,length) along x, or (x,y,z,w,h,d)."""
        n = len(secs[0]); b = bmesh.new(); vs = [b.verts.new(p) for q in secs for p in q]
        for i in range(len(secs) - 1):
            for j in range(n): b.faces.new([vs[a] for a in (i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j)])
        for e in (0, len(secs) - 1):
            # Close each end with a strip of quads so it stays smooth.
            h = n // 2
            for j in range(h - 1): b.faces.new([vs[e * n + a] for a in (j, j + 1, n - 2 - j, n - 1 - j)])
        bmesh.ops.recalc_face_normals(b, faces=b.faces); me = bpy.data.meshes.new('t'); b.to_mesh(me); b.free(); o = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(o)
        q = o.modifiers.new('s', 'SUBSURF'); q.levels = sub; c = None
        if holes:
            h = bmesh.new()
            for t in holes:
                if len(t) == 5: bmesh.ops.create_cone(h, cap_ends=True, segments=26, radius1=t[3], radius2=t[3], depth=t[4], matrix=T(*t[:3]) @ R('Y', pi / 2))
                else: bmesh.ops.create_cube(h, size=1, matrix=T(*t[:3]) @ S(*t[3:]))
            m2 = bpy.data.meshes.new('c'); h.to_mesh(m2); h.free(); c = bpy.data.objects.new('c', m2); bpy.context.collection.objects.link(c); q = o.modifiers.new('b', 'BOOLEAN'); q.operation = 'DIFFERENCE'; q.object = c; q.solver = 'EXACT'
        if tris: q = o.modifiers.new('d', 'DECIMATE'); q.ratio = tris
        V, F = grab(o)
        if c: d = c.data; bpy.data.objects.remove(c); bpy.data.meshes.remove(d)
        return s.add(V, F)
    def sub(s, b, lv, crease=None, **k):
        me = bpy.data.meshes.new('t'); bmesh.ops.recalc_face_normals(b, faces=b.faces); b.to_mesh(me); b.free(); o = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(o)
        q = o.modifiers.new('s', 'SUBSURF'); q.levels = lv; q.render_levels = lv
        V, F = grab(o); return s.add(V, F, **k)
    def blob(s, items, vox=.03, smooth=4, tris=1500, paint=None, disp=None, w=None, sharp=None):
        """Sculpt: ellipsoids (x,y,z,rx,ry,rz[,rotation]) fused by voxel remesh, smoothed, then reduced."""
        b = bmesh.new()
        for it in items:
            x, y, z, rx, ry, rz = it[:6]; q = bmesh.new(); bmesh.ops.create_icosphere(q, subdivisions=3, radius=1)
            rot = it[6] if len(it) > 6 else Matrix(); bmesh.ops.transform(q, matrix=T(x, y, z) @ rot @ S(rx, ry, rz), verts=q.verts)
            me = bpy.data.meshes.new('q'); q.to_mesh(me); q.free(); b.from_mesh(me); bpy.data.meshes.remove(me)
        me = bpy.data.meshes.new('t'); b.to_mesh(me); b.free(); o = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(o)
        r = o.modifiers.new('r', 'REMESH'); r.mode = 'VOXEL'; r.voxel_size = vox
        if smooth: q = o.modifiers.new('s', 'SMOOTH'); q.iterations = smooth; q.factor = .5
        V, F = grab(o)
        if disp is not None:
            N = vnormals(V, F); V = np.array([Vector(p) + Vector(n) * disp(p, n) for p, n in zip(V, N)])
        if tris and len(F) * 2 > tris: V, F = reduce(V, F, tris)
        kw = {}
        if paint is not None:
            N = vnormals(V, F); r = [paint(p, n) for p, n in zip(V, N)]; kw['col'] = [lin(c) if isinstance(c, int) else c for c in r]
        if w is not None: kw['w'] = [w(p) for p in V]
        return s.add(V, F, **kw)
    def rock(s, x, y, z, rx, ry=None, rz=None, rough=.35, f=1.4, tris=260, seed=0, cuts=7):
        """Boulder: sphere sliced by random planes, then broken up with noise."""
        ry = rx if ry is None else ry; rz = rx if rz is None else rz; g = random.Random(f'{seed}{s.name}')
        b = bmesh.new(); bmesh.ops.create_icosphere(b, subdivisions=4, radius=1); pl = []
        for _ in range(cuts):
            n = Vector((g.gauss(0, 1), g.gauss(0, 1), g.gauss(0, 1))).normalized(); pl.append((n, g.uniform(.55, .85)))
        o = Vector((seed * 7.1, 3.3, seed * 2.7))
        for v in b.verts:
            for n, d in pl:
                k = v.co.dot(n)
                if k > d: v.co -= n * (k - d) * .92
            v.co *= 1 + rough * (mnoise.fractal(v.co * f + o, 1, 2.1, 4) * .5)
        V = [(v.co.x * rx + x, v.co.y * ry + y, v.co.z * rz + z) for v in b.verts]; F = [[v.index for v in fc.verts] for fc in b.faces]; b.free()
        V, F = reduce(np.array(V), F, tris); return s.add(V, F)
    def card(s, x, y, z, w, h, cell, ry=0, rx=0, rz=0, bend=0., n=1):
        """Leaf card: a (possibly bent) picture of foliage. cell is (column,row) in the 4x4 leaf atlas."""
        M = T(x, y, z) @ R('Y', ry) @ R('X', rx) @ R('Z', rz); V = []; U = []; F = []
        for j in range(n + 1):
            t = j / n
            for i in (0, 1): V.append(M @ Vector(((i - .5) * w, t * h * cos(bend * t * .6), t * h * sin(bend * t * .6)))); U.append(((cell[0] + .01 + .98 * i) / 4, (cell[1] + .99 - .98 * t) / 4))
        for j in range(n): F.append((j * 2, j * 2 + 1, j * 2 + 3, j * 2 + 2))
        return s.add([v[:] for v in V], F, uv=U)
    def bolts(s, pts, r=.015, h=.012, ax='y'):
        for p in pts: s.cyl(*p, r, r * .8, h, n=6, bev=0, ax=ax)
        return s
    def wheel(s, x, y, z, r, w, hub='steel', hubc=0x8a8a86, tread=26, side=1, spokes=5):
        """Road wheel along x: tyre with tread blocks, sidewall, rim, spokes and nuts."""
        s.m('rubber', 0x1b1a19)
        s.lathe([(r * .62, -w * .5), (r * .82, -w * .5), (r * .97, -w * .38), (r, -w * .2), (r, w * .2), (r * .97, w * .38), (r * .82, w * .5), (r * .62, w * .5)], 26, cap=False, x=x, y=y, z=z, ax='x')
        for i in range(tread):
            a = i / tread * tau
            with s.at(x, y, z, rx=a): s.box(w * .22 * (1 if i % 2 else -1), r * .97, 0, w * .46, r * .045, tau * r / tread * .62, bev=0)
        s.m(hub, hubc)
        s.lathe([(r * .66, -w * .42), (r * .63, w * .1), (r * .56, w * .30), (r * .60, w * .44), (r * .66, w * .46)] if side > 0 else [(r * .66, -w * .46), (r * .60, -w * .44), (r * .56, -w * .30), (r * .63, -w * .1), (r * .66, w * .42)], 22, cap=False, x=x, y=y, z=z, ax='x')
        s.cyl(x + side * w * .06 - (w * .1 if side < 0 else 0), y, z, r * .58, h=w * .1, n=20, ax='x', bev=0)
        for i in range(spokes):
            with s.at(x + side * w * .2, y, z, rx=i / spokes * tau): s.box(0, r * .1, 0, w * .1, r * .48, r * .16)
        s.cyl(x + side * w * .24 - (w * .2 if side < 0 else 0), y, z, r * .16, h=w * .2, n=12, ax='x'); return s
    # ---- finish ----
    def mesh(s, name=None):
        V = np.concatenate(s.V); C = np.concatenate(s.C); U = np.concatenate(s.UV); W = [w for q in s.W for w in q]
        me = bpy.data.meshes.new(name or s.name); B = np.array(G2B)[:3, :3]; me.from_pydata((V @ B.T).tolist(), [], s.F)
        n = len(me.polygons); assert n == len(s.F), s.name
        used = sorted({m & 63 for m in s.M})
        for i in used: me.materials.append(bpy.data.materials[list(MATS)[i]])
        look = {i: k for k, i in enumerate(used)}
        me.polygons.foreach_set('material_index', [look[m & 63] for m in s.M])
        a = me.attributes.new('mat', 'INT', 'FACE'); a.data.foreach_set('value', s.M)
        a = me.color_attributes.new('col', 'FLOAT_COLOR', 'POINT'); a.data.foreach_set('color', np.c_[C, np.ones(len(C))].astype('f').ravel())
        a = me.attributes.new('uvp', 'FLOAT2', 'POINT'); a.data.foreach_set('vector', U.astype('f').ravel())
        if any(w is not None for w in W):
            for c in range(2):
                a = me.attributes.new(f'bi{c}', 'FLOAT', 'POINT'); a.data.foreach_set('value', [float(w[c][0]) for w in W]); b = me.attributes.new(f'bw{c}', 'FLOAT', 'POINT'); b.data.foreach_set('value', [float(w[c][1]) for w in W])
        me.polygons.foreach_set('use_smooth', [True] * n); me.set_sharp_from_angle(angle=radians(s.sharp)); me.update(); return me
    def done(s, skin=False, tex=None, group=None):
        """Bake, build the lighter version, and register for packing."""
        t = time.time(); me = s.mesh(); o = bpy.data.objects.new(s.name, me); bpy.context.collection.objects.link(o)
        # Long flat faces get extra points so the baked shade has something to hold on to.
        ext = np.array(o.dimensions).max(); b = bmesh.new(); b.from_mesh(me); L = max(ext / 7, .18)
        cards = {MAT_ID['card'], MAT_ID['flag']}; lay = b.faces.layers.int['mat']
        for _ in range(2):
            es = [e for e in b.edges if e.calc_length() > L and not any((f[lay] & 63) in cards for f in e.link_faces)]
            if not es or len(b.faces) > 26000: break
            bmesh.ops.subdivide_edges(b, edges=es, cuts=1, use_grid_fill=True)
        b.to_mesh(me); b.free(); me.set_sharp_from_angle(angle=radians(s.sharp))
        q = o.modifiers.new('n', 'WEIGHTED_NORMAL'); q.keep_sharp = True; q.weight = 60
        bpy.context.view_layer.objects.active = o; o.select_set(True); bpy.ops.object.modifier_apply(modifier='n'); me = o.data
        bake(o, s.ao, s.ground); wear(me)
        lo = None
        if s.lod and len(me.polygons) > 260:
            lo = o.copy(); lo.data = me.copy(); lo.name = s.name + '_far'; bpy.context.collection.objects.link(lo)
            d = lo.modifiers.new('d', 'DECIMATE'); d.ratio = s.lod; bpy.ops.object.select_all(action='DESELECT'); lo.select_set(True); bpy.context.view_layer.objects.active = lo; bpy.ops.object.modifier_apply(modifier='d')
        A = pack(me); B2 = pack(lo.data) if lo else None
        OUT[s.name] = dict(hi=A, lo=B2, skin=skin, tex=tex, group=group); o.select_set(False)
        coll = bpy.data.collections.get(group or 'Assets') or bpy.data.collections.new(group or 'Assets')
        if coll.name not in bpy.context.scene.collection.children: bpy.context.scene.collection.children.link(coll)
        for x in [o] + ([lo] if lo else []):
            for c in list(x.users_collection): c.objects.unlink(x)
            coll.objects.link(x); x.hide_render = True; x.hide_set(True)
        print(f'{s.name:22s} {len(A[0]):6d} v {len(A[1]) // 3:6d} t | far {len(B2[1]) // 3 if B2 else 0:5d} | {np.ptp(A[2], axis=0).round(2) if len(A) > 2 else ""} {time.time() - t:.1f}s', flush=True)
        return o
OUT = {}

def grab(o):
    """Evaluated vertices and faces of a temporary object, which is then removed."""
    e = o.evaluated_get(bpy.context.evaluated_depsgraph_get()); me = e.to_mesh(); V = np.empty(len(me.vertices) * 3); me.vertices.foreach_get('co', V)
    F = [list(p.vertices) for p in me.polygons]; e.to_mesh_clear(); d = o.data; bpy.data.objects.remove(o); bpy.data.meshes.remove(d); return V.reshape(-1, 3), F
def reduce(V, F, tris):
    me = bpy.data.meshes.new('t'); me.from_pydata(np.asarray(V).tolist(), [], F); o = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(o)
    n = sum(len(f) - 2 for f in F); d = o.modifiers.new('d', 'DECIMATE'); d.ratio = min(1, tris / n); return grab(o)
def vnormals(V, F):
    V = np.asarray(V); T3 = np.array([(f[0], f[i], f[i + 1]) for f in F for i in range(1, len(f) - 1)]); n = np.cross(V[T3[:, 1]] - V[T3[:, 0]], V[T3[:, 2]] - V[T3[:, 0]])
    N = np.zeros_like(V)
    for i in range(3): np.add.at(N, T3[:, i], n)
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)
def bake(o, dist, ground):
    me = o.data; a = me.color_attributes.get('ao') or me.color_attributes.new('ao', 'FLOAT_COLOR', 'POINT'); me.color_attributes.active_color = a
    bpy.context.scene.world.light_settings.distance = dist; g = None
    if ground:
        q = bpy.data.meshes.new('g'); r = 60; q.from_pydata([(-r, -r, -.004), (r, -r, -.004), (r, r, -.004), (-r, r, -.004)], [], [(0, 1, 2, 3)]); g = bpy.data.objects.new('g', q); bpy.context.collection.objects.link(g)
    bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o; o.hide_render = False
    bpy.ops.object.bake(type='AO', target='VERTEX_COLORS')
    if g: d = g.data; bpy.data.objects.remove(g); bpy.data.meshes.remove(d)
def wear(me):
    """How exposed each vertex is: raised edges rub down to metal, hollows gather dirt."""
    n = len(me.vertices); W = np.zeros(n); b = bmesh.new(); b.from_mesh(me)
    for e in b.edges:
        if len(e.link_faces) == 2:
            k = e.calc_face_angle_signed(0)
            if k > .3:
                for v in e.verts: W[v.index] = max(W[v.index], min(k / 1.2, 1))
    b.free(); a = me.attributes.get('wear') or me.attributes.new('wear', 'FLOAT', 'POINT'); a.data.foreach_set('value', W.astype('f'))
def pack(me):
    """Split into game vertices: 24 bytes each (see render.js) plus an index list."""
    me.calc_loop_triangles(); nl = len(me.loops); g = lambda d, k, n, w: (lambda x: (d.foreach_get(k, x), x.reshape(-1, w) if w > 1 else x)[1])(np.empty(n * w, 'f' if k not in ('vertices', 'vertex_index', 'loops', 'polygon_index') else 'i'))
    nv = len(me.vertices); P = g(me.vertices, 'co', nv, 3); vi = g(me.loops, 'vertex_index', nl, 1); N = g(me.corner_normals, 'vector', nl, 3); at = lambda k, f, w: g(me.attributes[k].data, f, nv, w)
    C = at('col', 'color', 4)[:, :3]; AO = at('ao', 'color', 4)[:, 0]; WR = at('wear', 'value', 1); U = at('uvp', 'vector', 2); tl = g(me.loop_triangles, 'loops', len(me.loop_triangles), 3).astype('i'); tp = g(me.loop_triangles, 'polygon_index', len(me.loop_triangles), 1).astype('i')
    M = np.empty(len(me.polygons), 'i'); me.attributes['mat'].data.foreach_get('value', M)
    Q = np.array(G2B.inverted())[:3, :3]; P = P @ Q.T; N = N @ Q.T; P = P.astype('f'); N = N.astype('f')
    lm = np.zeros(nl, 'i'); lm[tl.ravel()] = np.repeat(M[tp], 3)
    if 'bi0' in me.attributes: B = np.stack([at('bi0', 'value', 1), at('bi1', 'value', 1), at('bw0', 'value', 1) * 255, at('bw1', 'value', 1) * 255], 1).round()
    else: B = np.zeros((nv, 4))
    lo, hi = P.min(0), P.max(0); half = np.maximum(np.abs(P).max(), 1e-3)
    A = np.zeros(nl, dtype=[('p', '<i2', 3), ('m', '<u2'), ('n', 'i1', 3), ('w', 'u1'), ('c', 'u1', 4), ('u', '<u2', 2), ('b', 'u1', 4)])
    A['p'] = (P[vi] / half * 32767).round(); A['m'] = lm; A['n'] = (N * 127).round(); A['w'] = (np.clip(WR[vi], 0, 1) * 255).round()
    A['c'][:, :3] = (srgb(C[vi]) * 255).round(); A['c'][:, 3] = (np.clip(AO[vi], 0, 1) * 255).round(); A['u'] = (np.clip(U[vi], 0, 1) * 65535).round(); A['b'] = B[vi]
    u, inv = np.unique(A.view(('V', 24)), return_inverse=True); I = inv[tl.ravel()].reshape(-1, 3); ok = (I[:, 0] != I[:, 1]) & (I[:, 1] != I[:, 2]) & (I[:, 0] != I[:, 2])
    # Keep neighbours close in memory, in the order triangles use them.
    I = I[ok].ravel(); first = np.unique(I, return_index=True); order = first[0][np.argsort(first[1])]; back = np.empty(len(u), 'i'); back[order] = np.arange(len(order))
    return u[order], back[I], np.array([lo, hi]), float(half)

def write_pack(path, names=None, extra=None):
    """One pack: JSON head, vertex block, index block, deflated and wrapped as a script."""
    names = names or list(OUT); vb = b''; ib = b''; head = {}
    for n in names:
        o = OUT[n]; e = dict(skin=int(o['skin']))
        if o['tex']: e['tex'] = o['tex']
        for k in ('hi', 'lo'):
            if o[k] is None: continue
            u, I, bb, half = o[k]; assert len(u) < 65536, (n, len(u))
            e[k] = [len(vb) // 24, len(u), len(ib) // 2, len(I), round(half, 5)]; vb += u.tobytes(); ib += I.astype('<u2').tobytes()
            if k == 'hi': e['bb'] = bb.round(3).ravel().tolist()
        head[n] = e
    h = json.dumps(dict(meshes=head, **(extra or {})), separators=(',', ':')).encode(); h += b' ' * (-len(h) % 4); ib += b'\0' * (-len(ib) % 4)
    # Bytes of a vertex are stored plane by plane, which compresses far better.
    pl = np.frombuffer(vb, 'u1').reshape(-1, 24).T; d = np.diff(pl.astype('i2'), axis=1, prepend=0).astype('u1').tobytes()
    raw = struct.pack('<III', len(h), len(vb), len(ib)) + h + d + ib; c = zlib.compressobj(9, zlib.DEFLATED, -15); z = c.compress(raw) + c.flush()
    key = os.path.basename(path)[:-3]
    with open(path, 'w') as f: f.write(f'// Packed by art/ from the Blender models.\n(window.PACKS=window.PACKS||{{}})["{key}"]="{base64.b64encode(z).decode()}";\n')
    print(f'pack {key}: {len(names)} meshes, {len(vb) // 24} vertices, {len(ib) // 6} triangles, {len(raw) >> 10} KB raw, {os.path.getsize(path) >> 10} KB', flush=True)
