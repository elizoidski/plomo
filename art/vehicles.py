"""Trucks, tanks, aircraft and bosses."""
from lib import *

def body(k, secs, n=0, bev=.02, sub=0, holes=None):
    """Car body skin: each section is z and a half-outline [(x,y)...] from the bottom centre to the top centre."""
    S = []
    for z, h in secs:
        S.append([(x, y, z) for x, y in h] + [(-x, y, z) for x, y in h[::-1]])
    return k.cutloft(S, holes, sub) if sub else k.loft(S, bev=bev)
def lightbar(k, y, z, w=1.0):
    k.m('plastic', 0x111113).box(0, y, z, w, .035, .2, bev=.01)
    k.m('glow', 0xff1812).box(-w * .27, y + .03, z, w * .42, .085, .17, bev=.02); k.m('glow', 0x1b46ff).box(w * .27, y + .03, z, w * .42, .085, .17, bev=.02); k.m('plastic', 0xdadada).box(0, y + .03, z, w * .1, .08, .16, bev=.01)
def head(k, x, y, z, r=.09, back=False, w=None):
    for s in (-1, 1):
        k.m('chrome', 0xbbbbbb).cyl(s * x, y, z - .03, r * 1.2, h=.05, ax='z', n=16) if not back else k.m('plastic', 0x300808).box(s * x, y - .06, z, .26, .13, .04)
        k.m('glow', 0xff1510 if back else 0xfff0c8); (k.cyl(s * x, y, z, r, r * .8, h=.035, ax='z', n=16) if not back else k.box(s * x, y - .045, z - .012, .2, .1, .04))
def mirrorarm(k, x, y, z):
    for s in (-1, 1): k.m('plastic', 0x141414).box(s * (x + .08), y, z, .16, .11, .07); k.m('chrome', 0xccd2d8).box(s * (x + .08), y + .015, z - .034, .12, .08, .01, bev=0)

def cruiser(name='Cruiser', main=0x101318, door=0xe9e9e4, cop=True, group='Vehicles', lod=.3):
    k = Kit(name, group and 1.0, lod=lod)
    P = lambda w, y0, y1, r=.06: [(0, y0), (w * .9, y0), (w, y0 + r), (w * 1.005, (y0 + y1) / 2), (w * .965, y1 - r * .6), (w * .88, y1), (0, y1 + .015)]
    k.m('paint', main)
    body(k, [(-1.72, P(.58, .36, .74)), (-1.66, P(.67, .27, .80)), (-1.30, P(.70, .24, .83)), (-.5, P(.71, .23, .82)), (.55, P(.71, .23, .81)), (1.15, P(.70, .24, .77)), (1.55, P(.67, .27, .70)), (1.70, P(.58, .33, .60))], sub=2, holes=[(0, .3, z, .37, 3) for z in (-1.02, 1.02)])
    k.m('plastic', 0x0a0a0b).box(0, .24, 0, 1.0, .4, 3.0, bev=0)
    # Glasshouse: black glass skin with painted roof and pillars over it.
    G = lambda w, y: [(0, .78), (w, .78), (w * .985, .79), (w * .9 if y > .85 else w * .98, y - .02), (w * .8 if y > .85 else w * .9, y), (0, y + .012)]
    k.m('glass', 0x0b0f13); body(k, [(-1.12, G(.60, .83)), (-.72, G(.62, 1.14)), (-.2, G(.63, 1.2)), (.25, G(.63, 1.18)), (.78, G(.61, .82))], sub=1)
    k.m('paint', door); k.loft([[(-.47, 1.155, z), (.47, 1.155, z), (.45, 1.205 + b, z), (-.45, 1.205 + b, z)] for z, b in [(-.76, -.03), (-.6, 0), (-.1, .015), (.2, 0), (.32, -.03)]], bev=.012)
    for s in (-1, 1):
        k.m('paint', door).tube([(s * .625, .80, -1.10), (s * .52, 1.13, -.74)], .035, 6).tube([(s * .625, .80, .76), (s * .5, 1.165, .26)], .028, 6).tube([(s * .655, .79, -.18), (s * .545, 1.18, -.18)], .03, 6)
        for z, d in [(.20, .74), (-.56, .70)]:
            k.m('paint', door if cop else main).box(s * .712, .30, z, .022, .46, d, bev=.008); k.m('chrome', 0x777777).box(s * .728, .66, z - d * .3, .02, .03, .12)
        if cop: k.m('plastic', 0xc9a13a).ext([(cos(a) * r, sin(a) * r) for i in range(10) for a, r in [(i / 10 * tau + pi / 2, .09 if i % 2 == 0 else .045)]], .012, .002, plane='zy', off=0) if False else None
        k.m('plastic', 0x0c0c0d)
    k.mirror(lambda s: [k.wheel(s * .62, .3, z, .3, .2, hub='alu', hubc=0x9a9da0, side=s, tread=16) for z in (-1.02, 1.02)])
    k.m('plastic', 0x151516).box(0, .26, 1.66, 1.12, .16, .14, bev=.03).box(0, .28, -1.68, 1.12, .18, .1, bev=.03).box(0, .44, 1.655, .62, .12, .03, bev=.01)
    head(k, .46, .56, 1.655); head(k, .47, .62, -1.72, back=True); mirrorarm(k, .68, .82, .62)
    k.m('alu', 0x999999).box(0, .4, -1.735, .3, .09, .012, bev=0)
    if cop:
        lightbar(k, 1.215, -.2, .95); k.m('gun', 0x1b1b1d).tube([(-.45, .25, 1.78), (-.45, .62, 1.80), (.45, .62, 1.80), (.45, .25, 1.78)], .028, 8).tube([(-.45, .42, 1.8), (.45, .42, 1.8)], .022, 8)
        k.m('plastic', 0x0f0f10).tube([(.4, .8, -1.5), (.4, 1.35, -1.62)], .006, 5)
    return k.done(group=group)

def technical(k0=None):
    k = Kit('Technical', 1.1); P = lambda w, y0, y1: [(0, y0), (w * .92, y0), (w, y0 + .07), (w * 1.01, y1 - .14), (w * .96, y1 - .03), (w * .88, y1), (0, y1 + .01)]
    k.m('paint', 0xffffff, tint=True)
    body(k, [(.62, P(.70, .42, .90)), (.95, P(.70, .42, .90)), (1.5, P(.67, .44, .86)), (1.68, P(.60, .5, .8))], sub=2, holes=[(0, .38, 1.12, .46, 3)]); body(k, [(-.12, P(.70, .42, .92)), (.65, P(.70, .42, .92))], bev=.02)
    k.m('plastic', 0x0a0a0b).box(0, .4, .4, 1.0, .4, 2.3, bev=0); k.m('paint', 0xffffff, tint=True)
    G = lambda w, y: [(0, .9), (w, .9), (w * .99, .92), (w * .88, y - .03), (w * .8, y), (0, y + .01)]
    k.m('glass', 0x0c1014); body(k, [(-.10, G(.64, 1.36)), (.35, G(.65, 1.40)), (.52, G(.65, 1.36)), (.92, G(.64, .95))], bev=.01)
    k.m('paint', 0xffffff, tint=True).loft([[(-.53, 1.37, z), (.53, 1.37, z), (.51, 1.42, z), (-.51, 1.42, z)] for z in (-.14, .1, .5)], bev=.015)
    for s in (-1, 1): k.tube([(s * .66, .9, .92), (s * .55, 1.37, .5)], .03, 6).tube([(s * .67, .9, -.1), (s * .57, 1.38, -.1)], .04, 6).tube([(s * .67, .9, .4), (s * .57, 1.38, .4)], .025, 6)
    # Load bed with ribs.
    k.box(0, .56, -.95, 1.36, .05, 1.62, bev=.01)
    for s in (-1, 1):
        k.box(s * .67, .56, -.95, .06, .40, 1.62, bev=.015).box(s * .69, .93, -.95, .11, .04, 1.62, bev=.012)
        for i in range(5): k.box(s * .71, .6, -1.62 + i * .33, .03, .3, .05, bev=.005)
    k.box(0, .56, -1.74, 1.4, .40, .05, bev=.015); k.m('mil', 0x2a2723)
    for i in range(9): k.box(-.56 + i * .14, .61, -.95, .04, .015, 1.55, bev=0)
    k.box(0, .36, -.1, .9, .14, 3.3, bev=.02); k.mirror(lambda s: [k.wheel(s * .64, .38, z, .38, .25, hub='mil', hubc=0xb8b09a, side=s, tread=18) for z in (-1.08, 1.12)])
    k.m('rust', 0x7a4a2e).box(0, .42, 1.76, 1.36, .15, .1, bev=.025).box(0, .42, -1.80, 1.3, .12, .08, bev=.02); k.m('gun', 0x222222).tube([(-.5, .4, 1.84), (-.5, .92, 1.86), (.5, .92, 1.86), (.5, .4, 1.84)], .03, 8).tube([(-.17, .5, 1.85), (-.17, .92, 1.86)], .02, 6).tube([(.17, .5, 1.85), (.17, .92, 1.86)], .02, 6)
    k.tube([(-.55, .9, -.2), (-.52, 1.62, -.2), (.52, 1.62, -.2), (.55, .9, -.2)], .028, 8); k.m('plastic', 0x141414).box(0, .56, 1.68, .72, .2, .04)
    for x in (-.36, -.12, .12, .36): k.m('gun', 0x222222).cyl(x, 1.68, -.2, .075, .085, h=.08, ax='z', n=14); k.m('glow', 0xffe9b0).cyl(x, 1.68, -.115, .07, h=.012, ax='z', n=14, bev=0)
    head(k, .5, .72, 1.665, .085); head(k, .56, .72, -1.77, back=True); mirrorarm(k, .68, .96, .74)
    k.m('fabric', 0x5d5238).box(-.4, .61, -.45, .35, .25, .4, bev=.08, seg=2); k.m('mil', 0x4c5a30).box(.42, .61, -.42, .22, .2, .34); k.m('rubber', 0x1b1a19).lathe([(.2, -.07), (.33, -.07), (.36, 0), (.33, .07), (.2, .07)], 20, cap=False, x=.0, y=.72, z=-1.4)
    k.done(group='Vehicles')

def track(k, x, z0, z1, r=.3, w=.34, y=None, col=0x2b2a28, wheels=5, links=44, top=0, rubber=False):
    """Crawler track along z: shoes round the loop, road wheels, sprocket and idler."""
    y = r if y is None else y; s = 1 if x > 0 else -1; L = z1 - z0; per = 2 * L + tau * r
    for i in range(links):
        d = i / links * per
        if d < L: p, q, a = z0 + d, y - r, 0
        elif d < L + pi * r: t = (d - L) / r; p, q, a = z1 + r * sin(t), y - r * cos(t), t
        elif d < 2 * L + pi * r: p, q, a = z1 - (d - L - pi * r), y + r - top * sin((d - L - pi * r) / L * pi), pi
        else: t = pi + (d - 2 * L - pi * r) / r; p, q, a = z0 + r * sin(t), y - r * cos(t), t
        k.m('rubber' if rubber else 'steel', 0x1a1a1a if rubber else col)
        with k.at(x, q, p, rx=-a): k.box(0, -.035, 0, w, .06, per / links * .84, bev=.008); k.box(0, -.06, 0, w * .92, .035, .025, bev=0)
    k.m('rubber', 0x1a1918)
    for i in range(wheels):
        z = z0 + L * (i + .5) / wheels; rr = min(r * .80, L / wheels * .47); k.cyl(x - w * .36, y - r + rr + .03, z, rr, h=w * .72, n=20, ax='x'); k.m('mil', col).cyl(x + s * w * .36 - .02, y - r + rr + .03, z, rr * .74, h=.04, n=18, ax='x'); k.cyl(x + s * w * .40 - .03, y - r + rr + .03, z, rr * .28, h=.06, n=10, ax='x'); k.m('rubber', 0x1a1918)
    for z in (z0, z1):
        k.m('steel', col).cyl(x - w * .38, y, z, r * .78, h=w * .76, n=14, ax='x'); k.cyl(x + s * w * .40 - .03, y, z, r * .3, h=.06, n=10, ax='x')
def rail(k, pts, h=.3, r=.018, every=1, mat=('gun', 0x3a3a3a)):
    k.m(*mat); k.tube([(x, y + h, z) for x, y, z in pts], r, 6); k.tube([(x, y + h * .5, z) for x, y, z in pts], r * .7, 5)
    for p in pts[::every]: k.tube([p, (p[0], p[1] + h, p[2])], r, 5)
def barrel(k, y, z, r, L, x=0, brake=True, col=0x26272a, mat='gun', n=14):
    k.m(mat, col).lathe([(r * 1.5, 0), (r * 1.5, L * .12), (r * 1.15, L * .14), (r, L * .9), (r * .9, L)], n, x=x, y=y, z=z, ax='z')
    if brake: k.lathe([(r * 1.5, L * .9), (r * 1.6, L * .92), (r * 1.6, L * 1.0), (r * 1.2, L * 1.02)], n, x=x, y=y, z=z, ax='z')
    k.m('plastic', 0x050505).cyl(x, y, z + L * 1.0, r * .7, h=L * .03, ax='z', n=10, bev=0)
def truss(k, a, b, w=.12, n=6, r=.014, mat=('steel', 0x8a7a30)):
    """Lattice beam between two points."""
    A, B = Vector(a), Vector(b); d = (B - A).normalized(); u = d.cross(Vector((0, 1, 0)) if abs(d.y) < .9 else Vector((1, 0, 0))).normalized(); v = d.cross(u); k.m(*mat)
    c = [(u * p + v * q) * w / 2 for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    for q in c: k.tube([A + q, B + q], r, 5)
    for i in range(n):
        p0, p1 = A.lerp(B, i / n), A.lerp(B, (i + 1) / n)
        for j in range(4): k.tube([p0 + c[j], p1 + c[(j + 1) % 4]], r * .7, 4)
def rider(k, x, y, z, col=0x22252b, helmet=0xd8452a, lean=.25, sc=1., skin=0x15161a):
    """Seated driver, arms forward to the bars."""
    with k.at(x, y, z, sc=sc):
        k.m('fabric', col).blob([(0, .10, -.02, .13, .10, .13), (0, .28, .03, .13, .18, .10), (0, .45, .07, .17, .08, .10), (-.08, .06, .16, .065, .065, .20), (.08, .06, .16, .065, .065, .20), (-.11, -.12, .33, .05, .18, .055), (.11, -.12, .33, .05, .18, .055)], vox=.022, tris=900)
        for s in (-1, 1): k.curve([(s * .17, .46, .06), (s * .23, .30, .16), (s * .16, .26, .38)], [.055, .05, .04], 8); k.m('leather', skin).ball(s * .16, .26, .40, .045, n=8); k.box(s * .11, -.34, .37, .08, .08, .18, bev=.02); k.m('fabric', col)
        k.m('paint', helmet).ball(0, .66, .10, .115, .125, .13, n=18); k.m('glass', 0x101418).ball(0, .665, .155, .095, .06, .09, n=14)

def bearcat(name='Bearcat', c=0x1c2229, text=True):
    k = Kit(name, 1.4); P = lambda w, y0, y1, t=.84: [(0, y0), (w * .85, y0), (w, y0 + .25), (w, y0 + .9), (w * t, y1), (0, y1 + .01)]
    k.m('mil', c); body(k, [(-2.0, P(.88, .62, 2.12)), (-1.9, P(.95, .58, 2.2)), (.55, P(.95, .58, 2.2)), (.98, P(.95, .58, 1.52, .93))], bev=.025); body(k, [(.95, P(.90, .6, 1.42, .92)), (1.72, P(.88, .62, 1.34, .9)), (1.95, P(.8, .66, 1.24, .9))], bev=.03)
    k.m('glass', 0x0a1014)
    for s in (-1, 1):
        with k.at(s * .37, 1.60, .82, rx=-.555): k.box(0, 0, 0, .62, .52, .05, bev=.01)
        for z in (-1.5, -.9, -.2, .35): k.box(s * .885, 1.55, z, .06, .30, .42 if z > -.5 else .3, bev=.01)
        k.m('mil', c)
        for z, d in ((.3, .72), (-1.2, .8)):
            k.box(s * .955, .78, z, .05, .7, d, bev=.012); k.m('gun', 0x111111).box(s * .99, 1.2, z - d * .35, .03, .04, .14); [k.cyl(s * .985 - .01, yy, z + d * .46, .03, h=.03, ax='x', n=8) for yy in (.9, 1.3)]; k.m('mil', c)
        k.m('mil', 0x0f1215).box(s * 1.0, .50, -.4, .2, .05, 2.0, bev=.015); k.m('gun', 0x15171a)
        for z in (-1.7, -.9, -.2, .5): k.cyl(s * .93 - .012, 1.42, z, .05, h=.024, ax='x', n=10)
        k.m('glass', 0x0a1014)
    k.m('mil', c); k.box(0, 2.2, -.7, 1.3, .06, 1.9, bev=.02); k.lathe([(.44, 0), (.44, .10), (.38, .14)], 24, y=2.24, z=-.35); k.m('mil', 0x12161a)
    for a in (-.9, .9): k.ext([(-.34, 0), (.34, 0), (.28, .36), (-.28, .36)], .03, .008, off=.40) if a > 0 else k.ext([(-.34, 0), (.34, 0), (.28, .3), (-.28, .3)], .03, .008, plane='zy', off=-.40).ext([(-.34, 0), (.34, 0), (.28, .3), (-.28, .3)], .03, .008, plane='zy', off=.40) if False else None
    with k.at(0, 2.32, -.35): barrel(k, .16, .1, .028, .95); k.m('gun', 0x202226).box(0, .08, -.1, .12, .16, .5); k.m('mil', 0x4a5230).box(.14, .04, .02, .13, .2, .22); k.m('mil', c).box(-.24, 0, .3, .28, .36, .03).box(.24, 0, .3, .28, .36, .03)
    lightbar(k, 2.2, .42, 1.1); head(k, .62, .98, 1.93, .10); head(k, .72, 1.05, -2.0, back=True); mirrorarm(k, .92, 1.42, 1.0)
    k.m('gun', 0x1a1b1d).tube([(-.8, .56, 2.08), (-.8, 1.12, 2.1), (.8, 1.12, 2.1), (.8, .56, 2.08)], .045, 8).tube([(-.8, .84, 2.09), (.8, .84, 2.09)], .035, 8).box(0, .5, 2.02, 1.7, .18, .12, bev=.03); k.m('plastic', 0x08090a)
    for i in range(6): k.box(0, .9 + i * .05, 1.92, .62, .022, .04, bev=0)
    k.m('steel', 0x55585c).box(0, .55, 2.12, .16, .14, .5).box(0, .46, 2.36, .7, .34, .05); k.m('plastic', 0x08080a).box(0, .5, 0, 1.3, .25, 3.6, bev=0)
    k.mirror(lambda s: [k.wheel(s * .80, .48, z, .48, .34, hub='mil', hubc=0x33383d, side=s, tread=22, spokes=8) for z in (-1.25, 1.25)])
    k.m('mil', c); k.mirror(lambda s: [k.lathe([(.52, -.2), (.60, -.2), (.60, .18), (.52, .18)], 16, arc=pi, cap=False, x=s * .82, y=.52, z=z, ax='x') for z in ()])
    k.done(group='Vehicles')
def warwagon():
    k = Kit('WarWagon', 1.8); c = 0x3a4046; k.m('mil', c)
    body(k, [(z, [(0, .7), (1.05, .7), (1.32, 1.05), (1.32, 1.9), (w, h), (0, h + .02)]) for z, w, h in ((-3.0, 1.0, 2.7), (-2.8, 1.12, 2.95), (.9, 1.12, 2.95), (1.55, 1.2, 2.1))], bev=.04)
    body(k, [(1.5, [(0, .7), (1.05, .7), (1.28, 1.0), (1.2, 1.95), (0, 1.98)]), (2.5, [(0, .75), (.95, .75), (1.12, 1.0), (1.02, 1.72), (0, 1.75)])], bev=.04)
    k.m('steel', 0x6a6e72)
    for s in (-1, 1):   # bolt-on slabs of armour, welded on crooked
        for i in range(5):
            with k.at(s * 1.34, 1.02, -2.45 + i * .82, rx=(-.03, .02, 0, .035, -.02)[i]): k.m('steel' if i % 2 else 'rust', (0x6a6e72, 0x8a5a3a, 0x74787c, 0x7a5236, 0x62666a)[i]).box(0, 0, 0, .07, .92, .76, bev=.012); k.m('steel', 0x9a9a98); [k.cyl(s * .035 - .012, yy, zz, .028, h=.024, ax='x', n=6, bev=0) for yy in (.08, .84) for zz in (-.31, 0, .31)]
        k.m('glass', 0x0c1216); [k.box(s * 1.19, 2.12, -2.2 + i * .85, .07, .3, .5, bev=.01) for i in range(4)]
        k.m('gun', 0x26282b); [k.tube([(s * 1.26, 2.02, -2.4 + i * .85 + j * .12), (s * 1.20, 2.5, -2.4 + i * .85 + j * .12)], .014, 5) for i in range(4) for j in range(4)]
        with k.at(s * .5, 2.12, 1.50, rx=-.61): k.m('glass', 0x0c1216).box(0, 0, 0, .8, .58, .06, bev=.01); k.m('gun', 0x26282b); [k.box(-.3 + j * .2, -.02, .05, .03, .62, .03, bev=0) for j in range(4)]
        k.wheel(s * 1.1, .62, -2.0, .62, .46, hub='mil', hubc=0x2a2e33, side=s, tread=22, spokes=8); k.wheel(s * 1.1, .62, -.7, .62, .46, hub='mil', hubc=0x2a2e33, side=s, tread=22, spokes=8); k.wheel(s * 1.1, .62, 1.75, .62, .46, hub='mil', hubc=0x2a2e33, side=s, tread=22, spokes=8)
        k.m('rust', 0x5a4030).tube([(s * 1.0, 1.9, .9), (s * 1.42, 1.95, .7), (s * 1.42, 3.4, .7)], .09, 12); k.m('gun', 0x15110f).cyl(s * 1.42, 3.4, .7, .075, h=.02, bev=0)
    # Ram plough.
    k.m('steel', 0x8a8d90); k.solid([(-1.45, .15, 2.75), (0, .15, 3.65), (1.45, .15, 2.75), (-1.45, 1.35, 2.55), (0, 1.35, 3.15), (1.45, 1.35, 2.55), (-1.4, .15, 2.6), (1.4, .15, 2.6), (-1.4, 1.35, 2.42), (1.4, 1.35, 2.42)], [(0, 1, 4, 3), (1, 2, 5, 4), (6, 8, 9, 7), (0, 3, 8, 6), (2, 7, 9, 5), (3, 4, 5, 9, 8), (0, 6, 7, 2, 1)], .03)
    k.m('rust', 0xc9a21a); [k.box(s * (.25 + i * .42), .2 + .0, 3.42 - i * .26, .12, 1.1, .05, bev=.01) for s in (-1, 1) for i in range(3)]
    k.m('gun', 0x202225).lathe([(.8, 0), (.82, .12), (.7, .2)], 26, y=2.96, z=-1.1); k.m('mil', 0x2c3136); body(k, [(-1.65, [(0, 3.1), (.45, 3.1), (.4, 3.5), (0, 3.52)]), (-.65, [(0, 3.1), (.52, 3.1), (.42, 3.58), (0, 3.6)]), (-.4, [(0, 3.1), (.35, 3.1), (.3, 3.45), (0, 3.46)])], bev=.03)
    for x in (-.2, .2): barrel(k, 3.32, -.45, .05, 1.5, x=x)
    lightbar(k, 2.97, .55, 1.7); k.m('plastic', 0xe8e8e0); [k.box(-.82 + i * .0, 0, 0, .01, .01, .01) for i in range(0)]
    k.m('chrome', 0xb0b0b0); [k.lathe([(.02, 0), (.05, .1), (.05, .16), (.13, .34)], 14, x=x, y=2.98, z=-.1 + .0, ax='z') for x in ()]
    for x in (-.75, .75): k.m('plastic', 0x8a1b16).lathe([(.05, 0), (.06, .14), (.2, .4), (.21, .41), (.06, .16)], 18, x=x, y=3.12, z=.35, ax='z')
    head(k, .82, 1.35, 2.5, .13); k.m('gun', 0x202020).box(0, .55, 0, 1.9, .3, 5.2, bev=.03); k.m('plastic', 0x0a0a0a); [k.box(0, 1.05 + i * .08, 2.5, .9, .035, .05, bev=0) for i in range(7)]
    k.done(group='Bosses')
def tank():
    c = 0x55593a; k = Kit('TankHull', 1.4); k.m('camo', c); H = lambda w, y0, y1: [(0, y0), (w * .92, y0), (w, y0 + .1), (w, y1 - .06), (w * .95, y1), (0, y1 + .01)]
    body(k, [(-1.95, H(.72, .5, .85)), (-1.8, H(.74, .38, .92)), (1.35, H(.74, .36, .92)), (2.0, H(.72, .60, .72))], bev=.02)
    for s in (-1, 1):
        k.m('camo', c); k.loft([[(s * .70, .84, z), (s * 1.17, .84, z), (s * 1.17, .90 + d, z), (s * .70, .92 + d, z)] for z, d in ((-2.05, -.03), (-1.9, 0), (1.7, 0), (2.08, -.14))], bev=.012)
        for i in range(6): k.box(s * 1.165, .55, -1.58 + i * .62, .035, .34, .58, bev=.012); k.m('steel', 0x77776a).cyl(s * 1.17 - (0 if s > 0 else .03), .82, -1.58 + i * .62, .025, h=.03, ax='x', n=6, bev=0); k.m('camo', c)
        track(k, s * .94, -1.62, 1.62, .34, .40, .38, wheels=7, links=56); k.m('mil', 0x4c4a34).box(s * .96, .90, -1.2, .34, .2, .7, bev=.02).box(s * .96, .90, .2, .3, .14, .5, bev=.02)
        k.m('gun', 0x202020).tube([(s * .96, .98, 1.0), (s * .96, .98, 1.5)], .03, 8)
    k.m('plastic', 0x15160f); [k.box(-.42 + j * .28, .92, -1.55, .2, .03, .5, bev=.01) for j in range(4)]; k.m('camo', c).box(-.3, .90, .95, .42, .07, .4, bev=.03); head(k, .52, .86, 1.70, .07)
    k.m('steel', 0x5a5a50).lathe([(.68, 0), (.68, .08)], 30, y=.90); k.curve([(-.6, .55, 2.0), (-.3, .48, 2.06), (.3, .48, 2.06), (.6, .55, 2.0)], .03, 6); k.m('wood', 0x6a4a2a).cyl(-.8, .78, -2.12, .12, h=1.6, ax='x', n=12); k.done(group='Vehicles')
    k = Kit('TankTurret', .9, ground=False); k.m('camo', c); Q = lambda w, y: [(0, .02), (w * .82, .02), (w, .2), (w * .78, y), (0, y + .02)]
    body(k, [(-1.0, Q(.55, .42)), (-.7, Q(.80, .50)), (.25, Q(.84, .52)), (.75, Q(.55, .42)), (.95, Q(.3, .34))], bev=.03, sub=0); k.box(0, .08, .80, .5, .32, .4, bev=.05, seg=2)
    k.m('camo', c); k.lathe([(.12, 0), (.125, .5), (.09, .55), (.085, 1.1), (.115, 1.12), (.12, 1.4), (.082, 1.42), (.075, 2.0)], 18, y=.24, z=1.0, ax='z'); k.lathe([(.075, 2.0), (.12, 2.02), (.12, 2.28), (.08, 2.3)], 16, y=.24, z=1.0, ax='z'); k.m('plastic', 0x030303).cyl(0, .24, 3.3, .055, h=.01, ax='z', bev=0)
    k.m('camo', c).lathe([(.24, 0), (.24, .1), (.18, .16)], 20, x=-.32, y=.5, z=-.15); k.lathe([(.2, 0), (.2, .07), (.15, .11)], 20, x=.34, y=.5, z=-.2); k.m('glass', 0x101820); [k.box(-.32 + .22 * sin(a), .54, -.15 + .22 * cos(a), .08, .05, .04) for a in np.arange(6) / 6 * tau]
    with k.at(-.32, .72, .0, ry=.3): barrel(k, 0, .1, .018, .7); k.m('gun', 0x202226).box(0, -.05, -.1, .08, .1, .34); k.m('mil', 0x4a5230).box(.09, -.06, 0, .08, .12, .12)
    k.m('mil', 0x4c4a34); [k.box(s * .72, .12, -.72, .22, .3, .4, bev=.03) for s in (-1, 1)]; rail(k, [(-.6, .2, -.95), (-.55, .2, -1.25), (.55, .2, -1.25), (.6, .2, -.95)], .25, .014); k.m('fabric', 0x6a6044).box(-.2, .2, -1.1, .5, .2, .24, bev=.08, seg=2)
    for s in (-1, 1): [k.m('mil', 0x3a3a2c).cyl(s * (.66 + i * .05), .30, .32 + i * .08, .035, h=.13, ax='z', n=8) for i in range(3)]
    k.m('gun', 0x111111).tube([(.45, .5, -.6), (.47, 1.5, -.75)], .007, 4); k.done(group='Vehicles')
def truckgun():
    k = Kit('TruckGun', .6, ground=False); k.m('gun', 0x2a2c30).cyl(0, 0, 0, .06, .045, .42).lathe([(.2, 0), (.2, .03), (.07, .06)], 16); k.box(0, .42, -.1, .14, .16, .56, bev=.02); barrel(k, .52, .15, .026, 1.05); k.m('gun', 0x222222)
    k.lathe([(.05, 0), (.05, .42)], 12, y=.52, z=.18, ax='z'); k.m('mil', 0x5a5a38).box(.18, .38, .02, .18, .24, .30, bev=.015); k.m('steel', 0x55584a); [k.ext([(-.28, -.18), (.28, -.18), (.28, .22), (.14, .34), (-.28, .34)] if s > 0 else [(-.28, -.18), (.28, -.18), (.28, .34), (-.14, .34), (-.28, .22)], .02, .005, off=.16) if False else k.box(s * .23, .36, .16, .30, .44, .025, bev=.006) for s in (-1, 1)]
    k.m('gun', 0x222222); [k.tube([(s * .05, .5, -.36), (s * .1, .5, -.48), (s * .1, .6, -.5)], .015, 6) for s in (-1, 1)]; k.done(group='Vehicles')
def heli(name='HeliBody', attack=False):
    k = Kit(name, 1.0, ground=False); c = 0xffffff; E = lambda w, y0, y1, p=2.4, n=9: [(w * abs(sin(t)) ** (2 / p), (y0 + y1) / 2 - (y1 - y0) / 2 * np.sign(cos(t)) * abs(cos(t)) ** (2 / p)) for t in np.linspace(0, pi, n)]
    k.m('mil', c, tint=True); body(k, [(-3.35, E(.05, .98, 1.2)), (-2.4, E(.13, .78, 1.12)), (-1.5, E(.26, .52, 1.12)), (-.95, E(.56, .22, 1.22, 3)), (-.2, E(.64, .12, 1.24, 3.4)), (.6, E(.64, .12, 1.24, 3.4)), (1.2, E(.58, .18, 1.16, 3)), (1.7, E(.42, .28, .86, 2.6)), (2.05, E(.14, .42, .62))], sub=2)
    # Glazing sits just proud of the nose.
    k.m('glass', 0x0b1218); Gz = lambda w, y0, y1: [(x, y) for x, y in E(w, y0, y1, 2.8)[4:]]
    k.loft([[(x, y, z) for x, y in E(w, y0, y1, 2.7)[4:]] + [(-x, y, z) for x, y in E(w, y0, y1, 2.7)[4:][::-1]] for z, w, y0, y1 in ((.86, .652, .1, 1.262), (1.2, .60, .18, 1.185), (1.55, .52, .2, 1.03), (1.82, .36, .30, .80))], bev=0)
    k.m('mil', c, tint=True); k.tube([(0, 1.27, .85), (0, 1.2, 1.2), (0, 1.045, 1.55), (0, .81, 1.83)], .03, 6)
    for s in (-1, 1): k.tube([(s * .55, 1.12, .9), (s * .50, 1.02, 1.22), (s * .42, .88, 1.56)], .022, 6); k.m('plastic', 0x0b0d0f).box(s * .635, .34, -.05, .04, .66, .95, bev=.02); k.m('gun', 0x44484c).box(s * .655, 1.0, -.05, .03, .03, 1.25, bev=0).box(s * .655, .3, -.05, .03, .03, 1.25, bev=0); k.m('mil', c, tint=True)
    body(k, [(-1.45, E(.12, 1.1, 1.4)), (-1.0, E(.34, 1.05, 1.5, 2.8)), (-.2, E(.40, 1.05, 1.56, 3)), (.4, E(.34, 1.05, 1.48, 2.8)), (.7, E(.14, 1.08, 1.3))], sub=1)
    for s in (-1, 1): k.m('gun', 0x1a1c1f).lathe([(.13, 0), (.15, .06), (.15, .5), (.09, .7), (.07, .7), (.10, .5)], 14, x=s * .3, y=1.32, z=.35 - 1.75 + .55, ax='z'); k.m('plastic', 0x050505).cyl(s * .22, 1.3, .52, .10, h=.03, ax='z', n=14)
    k.m('mil', c, tint=True).loft([[(-.04, 1.0, -2.95), (.04, 1.0, -2.95), (.04, 1.0, -3.35), (-.04, 1.0, -3.35)], [(-.025, 1.72, -3.32), (.025, 1.72, -3.32), (.025, 1.72, -3.62), (-.025, 1.72, -3.62)]], bev=.01); k.box(0, .98, -2.95, 1.1, .03, .28, bev=.01); [k.box(s * .55, .86, -2.95, .025, .3, .3, bev=.008) for s in (-1, 1)]
    k.m('gun', 0x3a3d40).cyl(0, 1.5, 0, .09, .06, .12); k.m('gun', 0x2a2c2e)
    if attack: k.cyl(0, .0, 1.2, .1, h=.16); barrel(k, .02, 1.2, .025, .8)
    for s in (-1, 1): k.m('gun', 0x202225).tube([(s * .5, .2, .55), (s * .78, .06, .65)], .035, 7); k.m('rubber', 0x151515).cyl(s * .80 - .05, -.02, .65, .15, h=.1, ax='x', n=16)
    k.tube([(0, .8, -2.7), (0, .42, -2.9)], .025, 6); k.cyl(-.04, .38, -2.92, .09, h=.08, ax='x', n=12); k.m('glow', 0xff2010).ball(0, 1.75, -3.45, .035, n=8); k.m('glow', 0xfff4d0).cyl(0, .22, 1.62, .07, h=.05, ax='z', n=12); k.m('gun', 0x2a2c2e).tube([(.2, .5, 1.95), (.2, .5, 2.5)], .012, 5)
    k.done(group='Aircraft')
def helibits():
    k = Kit('HeliArms', .5, ground=False)
    for s in (-1, 1):
        k.m('mil', 0xffffff, tint=True).box(s * .92, .62, -.1, .75, .07, .42, bev=.02); k.m('mil', 0x3c4030).lathe([(.02, -.5), (.10, -.42), (.13, -.35), (.13, .38), (.12, .42)], 16, x=s * 1.12, y=.44, z=-.05, ax='z'); k.m('plastic', 0x080808); [k.cyl(s * 1.12 + .07 * cos(a), .44 + .07 * sin(a), .37, .024, h=.008, ax='z', n=7, bev=0) for a in np.arange(7) / 7 * tau]
        k.m('mil', 0x5a5a4a); [k.lathe([(.0, 1.1), (.035, 1.0), (.035, 0), (.03, 0)], 8, x=s * (.82 + i * .1), y=.45 + .07 * (i % 2), z=-.55, ax='z') for i in range(0)]; k.lathe([(.05, -.55), (.05, .45), (.01, .58)], 10, x=s * .85, y=.47, z=0, ax='z'); [k.box(s * .85, .47, -.45, .2 if a else .012, .012 if a else .2, .12, bev=0) for a in (0, 1)]
    k.done(group='Aircraft')
    k = Kit('Rotor', .4, ground=False, lod=0); k.m('gun', 0x33363a).lathe([(.13, -.06), (.15, 0), (.13, .08), (.05, .12)], 14)
    for i in range(4):
        with k.at(ry=i * pi / 2): k.m('gun', 0x3c4044).box(.28, -.02, 0, .4, .05, .09, bev=.01); k.m('plastic', 0x17181a).loft([[(x, .012 * 1, -.10), (x, .03 - x * .008, -.02), (x, .012, .13), (x, -.004, 0)] for x in (.45, 1.4, 2.5)], bev=0); k.m('plastic', 0xc8a020).box(2.54, 0, .015, .08, .022, .2, bev=0)
    k.done(group='Aircraft')
    k = Kit('TailRotor', .3, ground=False, lod=0); k.m('gun', 0x33363a).cyl(-.04, 0, 0, .06, h=.1, ax='x', n=10)
    for i in range(4):
        with k.at(rx=i * pi / 2): k.m('plastic', 0x17181a).box(.02, .04, 0, .018, .46, .08, bev=0); k.m('plastic', 0xc8a020).box(.02, .46, 0, .02, .05, .082, bev=0)
    k.done(group='Aircraft')
    k = Kit('Drone', .5, ground=False); k.m('plastic', 0x24272b); body(k, [(z, [(0, .0), (w * .8, 0), (w, .05), (w * .7, h), (0, h + .01)]) for z, w, h in ((-.24, .06, .09), (-.14, .12, .13), (.12, .13, .14), (.25, .07, .10))], sub=1)
    for a in (pi / 4, 3 * pi / 4, 5 * pi / 4, 7 * pi / 4): x, z = .38 * sin(a), .38 * cos(a); k.m('gun', 0x3a3d41).tube([(x * .2, .06, z * .2), (x, .10, z)], .02, 7); k.m('plastic', 0x15171a).cyl(x, .05, z, .045, h=.09, n=12); k.tube([(x + .19 * cos(t), .1, z + .19 * sin(t)) for t in np.arange(16) / 16 * tau], .008, 5, close=True); k.m('glow', 0xff2a18 if z > 0 else 0x28e060).ball(x, .04, z, .015, n=6)
    k.m('gun', 0x111111).ball(0, -.05, .14, .065, n=12); k.m('glass', 0x101a26).cyl(0, -.05, .185, .035, h=.03, ax='z', n=12); k.m('gun', 0x222222); [k.tube([(s * .08, .02, z), (s * .14, -.13, z * 1.2)], .01, 5) for s in (-1, 1) for z in (-.12, .12)]; [k.tube([(s * .14, -.13, -.2), (s * .14, -.13, .2)], .01, 5) for s in (-1, 1)]; k.done(group='Aircraft')
    k = Kit('DroneRotor', .2, ground=False, lod=0); k.m('plastic', 0x202225).cyl(0, 0, 0, .02, h=.03, n=8, bev=0); [k.loft([[(s * x, .02, -.012), (s * x, .026, .014)] for x in (.02, .09, .17)], cap=False, close=False) for s in (-1, 1)]; k.done(group='Aircraft')
def eyeship():
    k = Kit('EyeShip', 2., ground=False); E = lambda r, y, n=12: [(r * sin(t), y - r * .72 * cos(t)) for t in np.linspace(0, pi, n)]
    k.m('fabric', 0xc9ced4); body(k, [(z, E(r, 1.2 + .1 * (z < -2))) for z, r in ((-3.3, .12), (-2.8, .55), (-1.8, 1.05), (-.4, 1.4), (1.0, 1.38), (2.2, .98), (2.9, .5), (3.15, .12))], sub=1); k.m('paint', 0x1d3f7a); [k.tube([(1.415 * sin(t) * f, 1.2 - 1.03 * cos(t) * f, z) for t in np.arange(40) / 40 * tau], .03, 6, close=True) for z, f in ((-.4, .99), (1.0, .975))]
    for a in (0, pi / 2, pi, -pi / 2):
        with k.at(0, 1.25, -2.5, rz=a): k.m('paint', 0x1d3f7a).loft([[(-.04, .45, -.75), (.04, .45, -.75), (.04, .5, .45), (-.04, .5, .45)], [(-.02, 1.35, -.95), (.02, 1.35, -.95), (.02, 1.25, -.2), (-.02, 1.25, -.2)]], bev=.01)
    k.m('mil', 0x2c3238); body(k, [(-1.4, [(0, -.3), (.3, -.3), (.4, .2), (0, .3)]), (-1.2, [(0, -.42), (.5, -.42), (.62, .1), (0, .3)]), (1.2, [(0, -.42), (.5, -.42), (.62, .1), (0, .3)]), (1.75, [(0, -.2), (.3, -.2), (.36, .05), (0, .3)])], bev=.03)
    k.m('glass', 0x0e1820); [k.box(s * .56, -.22, -.9 + i * .45, .05, .22, .3, bev=.01) for s in (-1, 1) for i in range(5)]
    k.m('chrome', 0x8a8f94).lathe([(.62, 0), (.66, -.1), (.6, -.22), (.5, -.25)], 28, y=-.42, z=.2); k.m('glass', 0xf0f2f4).ball(0, -.62, .2, .5, .42, .5, n=26); k.m('glow', 0xff3018).ball(0, -.76, .34, .30, .32, .30, n=20); k.m('plastic', 0x050505).ball(0, -.90, .45, .17, .19, .17, n=16)
    for s in (-1, 1):
        k.m('mil', 0x2c3238).box(s * 1.35, -.1, -.6, 1.2, .1, .3, bev=.02); k.m('paint', 0x1d3f7a).lathe([(.42, -.25), (.48, -.2), (.48, .2), (.42, .28), (.38, .1)], 24, x=s * 2.0, y=-.05, z=-.6, ax='z'); k.m('gun', 0x202225); [k.box(s * 2.0 + .19 * cos(a), -.05 + .19 * sin(a) - .025, -.55, .36 if abs(cos(a)) > .5 else .04, .05 if abs(cos(a)) > .5 else .36, .05, bev=0) for a in (0, pi / 2, pi, 3 * pi / 2)]; k.cyl(s * 2.0, -.05, -.7, .1, h=.3, ax='z')
        k.m('gun', 0x202225).cyl(s * .42, -.62, .9, .1, h=.2); barrel(k, -.58, .9, .035, .9, x=s * .42)
    k.m('glow', 0xff2010).ball(0, 2.3, 0, .06, n=8); k.m('glow', 0xfff0c0).cyl(0, -.2, 1.72, .12, h=.05, ax='z'); k.done(group='Bosses')

def everything():
    cruiser(); technical(); bearcat(); warwagon(); tank(); truckgun(); heli(); helibits(); eyeship()
if __name__ == '__main__':
    everything(); import preview; preview.sheet(list(OUT), '/home/user/pv.jpg', 5, 400)
