"""Thirty more builds. T... stays put, H... turns or moves. The last five are the secret ones,
so each of them has to be recognisable as nothing but a black shape."""
from towers2 import *
STONE, DARK, BONE, GOLD = 0x8a8070, 0x1a1620, 0xeee4cc, 0xe0a838
ring = lambda n, a0=0.: [a0 + i / n * tau for i in range(n)]
def star(r0, r1, n, rot=pi / 2): return [(cos(rot + i / (2 * n) * tau) * (r0 if i % 2 == 0 else r1), sin(rot + i / (2 * n) * tau) * (r0 if i % 2 == 0 else r1)) for i in range(2 * n)]
def chain(k, pts, r=.045, col=0x3a3d42, sag=0.):
    """Real links along a line, every other one turned."""
    P = [Vector(p) for p in pts]; L = sum((b - a).length for a, b in zip(P, P[1:])); n = max(3, int(L / (r * 2.5))); k.m('gun', col)
    def at(t):
        d = t * L
        for a, b in zip(P, P[1:]):
            l = (b - a).length
            if d <= l or b is P[-1]: q = a + (b - a) * min(1, d / l); break
            d -= l
        return q + Vector((0, -sag * 4 * t * (1 - t), 0))
    for i in range(n):
        a, b = at(i / n), at((i + 1) / n); c = (a + b) / 2; d = (b - a).normalized(); u = d.cross(Vector((0, 1, 0)) if abs(d.y) < .9 else Vector((1, 0, 0))).normalized(); v = d.cross(u); w = u if i % 2 else v
        k.tube([(c + d * cos(t) * r * 1.75 + w * sin(t) * r)[:] for t in ring(9)], r * .32, 5, close=True)
def skull(k, x, y, z, s, ry=0, rx=0, eye=0xff5a18, jaw=True, col=BONE, vox=.055, tris=1800):
    """Human skull about 1 tall at s = 1, facing +z."""
    with k.at(x, y, z, ry=ry, rx=rx, sc=s):
        def paint(p, n): d = min(1, max(0, .5 + .9 * mnoise.noise(Vector(p) * 5))); return lin(col) * (.72 + .28 * d) * (.55 if p[2] < .1 and p[1] < -.1 else 1)
        k.m('bone', col).blob([(0, .16, -.04, .37, .36, .43), (0, .02, .22, .28, .22, .20), (-.24, -.02, .20, .10, .09, .13), (.24, -.02, .20, .10, .09, .13), (0, -.17, .27, .17, .11, .13), (-.16, .15, .345, .13, .035, .05, R('Z', -.22)), (.16, .15, .345, .13, .035, .05, R('Z', .22))] + ([(0, -.37, .20, .20, .085, .17), (-.22, -.24, .06, .05, .17, .08), (.22, -.24, .06, .05, .17, .08)] if jaw else []), vox=vox, tris=tris, smooth=2, paint=paint)
        k.m('plastic', 0x080406); [k.ball(q * .15, .04, .375, .098, .088, .05, n=12) for q in (-1, 1)]; k.solid([(-.05, -.12, .41), (.05, -.12, .41), (0, -.0, .425), (-.05, -.12, .36), (.05, -.12, .36), (0, 0, .36)], [(0, 1, 2), (3, 5, 4), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)])
        if eye is not None: k.m('glow', eye); [k.ball(q * .15, .04, .405, .042, .042, .025, n=9) for q in (-1, 1)]
        k.m('bone', 0xf6eed8); [k.box(-.125 + i * .05, -.29, .385 - abs(i - 2.5) * .012, .040, .085, .035, bev=.008) for i in range(6)]
        if jaw: [k.box(-.10 + i * .05, -.37, .355 - abs(i - 2) * .012, .038, .07, .03, bev=.008) for i in range(5)]
def candle(k, x, z, h=.2, y=.08, r=.045, col=0xf2ead6, fl=0xffa030): k.m('plaster', col).lathe([(r * 1.3, 0), (r * 1.05, .02), (r, h), (r * .5, h - .01), (0, h)], 9, x=x, y=y, z=z); k.m('glow', fl).ball(x, y + h + .05, z, .022, .05, .022, n=7)
def ribbon(k, A, B): k.loft([[a, b] for a, b in zip(A, B)], cap=False, close=False)
def fold(r, n, y, amp, m=9, ph=0., sx=1., sz=1., cx=0., cz=0.): return [(cx + (r + amp * sin(a * m + ph) + amp * .5 * sin(a * (m * 2 + 1) + ph * 2)) * cos(a) * sx, y, cz + (r + amp * sin(a * m + ph) + amp * .5 * sin(a * (m * 2 + 1) + ph * 2)) * sin(a) * sz) for a in ring(n)]
# ---------------------------------------------------------------- secrets
def parca():
    k = Kit('TParca', 1.2); k.m('stone', 0x54505c).lathe([(1.75, -.05), (1.75, .14), (1.62, .20), (1.35, .20), (1.35, .34), (1.2, .40), (0, .40)], 9)
    k.m('glow', 0x30ffb0); [k.box(1.62 * cos(a), .065, 1.62 * sin(a), .05, .05, .05, bev=0) for a in ring(18)]
    for i, a in enumerate(ring(5, .3)):
        with k.at(1.42 * cos(a), .16, 1.42 * sin(a), ry=pi / 2 - a, rx=-.10, rz=.12 * (-1) ** i): k.m('stone', 0x6e6a72).ext([(-.19, 0), (.19, 0), (.19, .42)] + [(.19 * cos(t), .42 + .19 * sin(t)) for t in np.linspace(.3, pi - .3, 6)] + [(-.19, .42)], .10, .02); k.m('stone', 0x3a363e); k.box(0, .18, .052, .05, .30, .01, bev=0); k.box(0, .33, .052, .18, .05, .01, bev=0)
    for i, a in enumerate(ring(5, .93)): skull(k, 1.36 * cos(a), .36, 1.36 * sin(a), .30, ry=pi / 2 - a, eye=0x30ffb0, jaw=False, vox=.09, tris=420)
    [candle(k, 1.15 * cos(a) + .1 * (i % 2), 1.15 * sin(a), .12 + .10 * (i % 3), y=.36, fl=0x40ffc0) for i, a in enumerate(ring(11, .1))]; k.done(group='Secret')
    k = Kit('HParca', 1.4, ground=False, lod=.5, sharp=70); n = 72
    # The robe is in rags at the bottom and gathers at the waist.
    rob = []
    for i, (y, r, am) in enumerate(((.12, .98, .16), (.5, .86, .13), (1.0, .66, .09), (1.5, .50, .055), (1.85, .44, .04), (2.2, .52, .035), (2.5, .50, .02), (2.66, .30, .01))): q = fold(r, n, y, am, 8, i * .22, 1.0, .82, 0, -.05); rob.append([(x, y + (.30 * mnoise.noise(Vector((x * 4, 0, z * 4))) + .20 * (j % 3 == 0) if i == 0 else 0), z) for j, (x, y, z) in enumerate(q)])
    k.m('cloth', 0x17131d, var=.25); k.loft(rob, cap=False)
    k.m('cloth', 0x241c30); [ribbon(k, [(x0 * (1 + .1 * t), 1.9 - t * 1.75, .48 + .42 * t + .06 * sin(t * 6 + x0 * 9)) for t in np.linspace(0, 1, 8)], [(x0 * (1 + .1 * t) + .17 * (1 - .5 * t), 1.9 - t * (1.75 - .2 * (x0 > 0)), .47 + .42 * t + .06 * sin(t * 6 + x0 * 9 + 1)) for t in np.linspace(0, 1, 8)]) for x0 in (-.30, -.08, .16)]
    # Rope belt with little skulls.
    k.m('burlap', 0x8a7448); k.tube([(.50 * cos(a), 1.78 + .02 * sin(a * 5), -.05 + .42 * sin(a)) for a in ring(30)], .035, 6, close=True); [skull(k, .20 * i, 1.62 - .05 * (i % 2 == 0), .42 - .05 * abs(i), .20, eye=None, jaw=False, vox=.1, tris=300) for i in (-1, 0, 1)]
    # Ribs, collar bones and neck showing where the robe falls open.
    k.m('bone', 0xd8cdb0); [k.curve([(0, y, .44), (s * .16, y + .03, .41), (s * .27, y + .10, .26)], [.024, .028, .02], 6, 4) for s in (-1, 1) for y in (2.04, 2.17, 2.30)]; k.box(0, 1.98, .43, .05, .42, .04, bev=.015); [k.ball(0, 2.52 + i * .09, .02, .07, .045, .07, n=9) for i in range(4)]
    # Hood: a deep shell, open in front, drooping forward at its peak.
    H_ = []
    for y, r, d, z0, op in ((2.40, .52, .40, -.02, .95), (2.62, .46, .42, .00, .86), (2.88, .42, .44, .03, .80), (3.14, .40, .45, .06, .74), (3.36, .32, .42, .11, .62), (3.52, .19, .32, .18, .45), (3.60, .07, .18, .26, .3)):
        A = np.linspace(op, tau - op, 22); H_.append([(r * sin(a), y + .05 * cos(a) * (r / .4), z0 + d * cos(a)) for a in A] + [((r - .05) * sin(a), y - .01 + .05 * cos(a) * (r / .4), z0 + (d - .05) * cos(a)) for a in A[::-1]])
    k.m('cloth', 0x1b1622); k.loft(H_); k.m('fabric', 0x3a2a52); [k.curve([(s * .42, 2.40, .22), (s * .37, 2.75, .33), (s * .32, 3.10, .40), (s * .22, 3.40, .47), (0, 3.60, .45)], .028, 6, 5) for s in (-1, 1)]
    skull(k, 0, 2.96, .14, .64, rx=.10, eye=0x30ffb0, vox=.045, tris=2600); k.m('gold', 0xc89a30)
    # A crown of bone spikes over the hood.
    for i in range(7): a = (i - 3) * .42; h = .55 - .06 * abs(i - 3); b = Vector((.33 * sin(a), 3.38, .06 + .05 * cos(a))); k.m('bone', 0xe6dabc).curve([b, b + Vector((.16 * sin(a), h * .5, -.03)), b + Vector((.17 * sin(a) * 1.4, h, .05))], [.045, .032, .004], 7, 5)
    # Sleeves and hands of bone.
    for s in (-1, 1):
        k.m('cloth', 0x1a1521); a, b, c = Vector((s * .42, 2.46, 0)), Vector((s * .86, 2.05, .22)), Vector((s * .70, 1.86, .72)); P = [a.lerp(b, t) if t <= 1 else b.lerp(c, t - 1) for t in np.linspace(0, 2, 9)]; k.curve([a, b, c], [.20, .19, .27], 14, 7, cap=False); [ribbon(k, [(c + Vector((dx, -.20, -.05)))[:], (c + Vector((dx * .8, -.62, -.12)))[:], (c + Vector((dx * 1.3, -.95 + dx, -.10)))[:]], [(c + Vector((dx + .13, -.20, -.02)))[:], (c + Vector((dx + .13, -.60, -.05)))[:], (c + Vector((dx + .06, -1.05, -.05)))[:]]) for dx in (-.18, -.04, .08)]
        k.m('bone', 0xe0d4b4); k.tube([(b + (c - b) * .55)[:], (c + (c - b) * .12)[:]], [.05, .045], 7); h = c + (c - b) * .18; k.ball(*h, .075, .06, .08, n=9)
        for f in range(4): q = h + Vector((s * (-.05 + .035 * f), .02, .06)); k.curve([q, q + Vector((0, .03, .09)), q + Vector((-s * .01, -.05, .14)), q + Vector((0, -.11, .10))], [.022, .019, .017, .008], 6, 3)
    # Wings: bare finger bones with torn skin between them.
    for s in (-1, 1):
        root = Vector((s * .30, 2.35, -.30)); el = Vector((s * 1.05, 3.35, -.62)); wr_ = Vector((s * 1.55, 4.25, -.55)); k.m('bone', 0xd2c6a6); k.curve([root, el * .55 + root * .45 + Vector((0, .1, -.05)), el], [.085, .06, .08], 9, 5); k.curve([el, (el + wr_) / 2 + Vector((s * .05, .05, 0)), wr_], [.075, .05, .065], 9, 5); k.lathe([(.05, 0), (.03, .15), (0, .34)], 7, x=wr_.x, y=wr_.y, z=wr_.z)
        tips = [Vector((s * 2.75, 3.75, -.75)), Vector((s * 2.95, 2.85, -.85)), Vector((s * 2.55, 1.95, -.85)), Vector((s * 1.80, 1.35, -.75)), Vector((s * .55, 1.30, -.50))]; F = []
        for j, t in enumerate(tips):
            o = wr_ if j < 4 else root; m_ = (o + t) / 2 + Vector((s * .22, .22, -.12)) * (1 if j < 4 else 0); F.append([(o * (1 - u) ** 2 + m_ * 2 * u * (1 - u) + t * u * u) for u in np.linspace(0, 1, 9)])
            if j < 4: k.m('bone', 0xd2c6a6); k.tube([p[:] for p in F[-1]], [.045 - .038 * u for u in np.linspace(0, 1, 9)], 7); k.ball(*F[-1][4], .045, n=7)
        k.m('hide', 0x2a1c38, var=.3)
        for j in range(4):
            G = []
            for q in range(7):
                w = q / 6; row = []
                for u in range(9): sag = 1 - .30 * sin(w * pi) * (u / 8) ** 2; p = F[j][u].lerp(F[j + 1][u], w); o = wr_; p = o + (p - o) * sag; row.append((p + Vector((0, 0, -.10 * sin(w * pi) * (u / 8) + .035 * mnoise.noise(p * 5))))[:])
                G.append(row)
            hole = lambda q, u: u > 3 and mnoise.noise(Vector((q * 1.1 + j * 5, u * .9, s * 3.))) > .42
            V = [p for r in G for p in r]; FF = [(q * 9 + u, q * 9 + u + 1, (q + 1) * 9 + u + 1, (q + 1) * 9 + u) for q in range(6) for u in range(8) if not hole(q, u)]; k.add(V, FF)
    k.done(group='Secret')
    k = Kit('Guadana', .6, ground=False, lod=.5); k.m('wood', 0x3a2a22, var=.2).curve([(0, -1.75, .05), (.03, -.8, -.03), (-.02, .2, .04), (.02, 1.2, 0), (0, 2.0, .05)], [.05, .055, .05, .055, .06], 9, 7); k.m('burlap', 0x7a6440); [k.lathe([(.058, 0), (.074, .02), (.058, .04)], 10, cap=False, y=y) for y in [-.45 + i * .05 for i in range(8)] + [.55 + i * .05 for i in range(8)]]; skull(k, 0, 2.02, .10, .42, eye=0x30ffb0, vox=.07, tris=700)
    # Blade: a long crescent, thick at its back, with a lit edge.
    n = 22; t = np.linspace(0, 1, n); up = [(0 + 2.45 * u, 2.05 + .62 * sin(u * 2.0) - 1.05 * u * u) for u in t]; dn = [(0.05 + 2.40 * u, 1.66 + .60 * sin(u * 2.25) - .92 * u * u + .27 * u ** 3) for u in t]; k.m('chrome', 0xb8c4c8); S = []
    for (x0, y0), (x1, y1), u in zip(up, dn, t): h = .035 * (1 - u) + .006; S.append([(x0, y0, .05 - h), (x0, y0, .05 + h), (x1, y1, .05 + .003), (x1, y1, .05 - .003)])
    k.loft(S); k.m('glow', 0x40ffc0); k.tube([(x, y, .05) for x, y in dn], .014, 5); k.m('gun', 0x20242a); [k.box(.25 + i * .28, 2.10 + .52 * sin((.10 + i * .115) * 2.0) - 1.05 * (.1 + i * .115) ** 2 - .16, .05, .05, .05, .095, bev=0) for i in range(5)]; chain(k, [(.0, -1.7, .05), (.12, -2.0, .10), (.04, -2.35, .05)], .04); k.done(group='Secret')
def cerbero():
    k = Kit('TCerbero', 1.2, sharp=50); r = random.Random(5)
    k.m('lava', 0x2c2426); [k.rock(1.35 * cos(a), .10 + .12 * (i % 2), 1.35 * sin(a), .46, .34, .46, seed=i, tris=130) for i, a in enumerate(ring(11))]; k.lathe([(1.7, -.05), (1.5, .2), (1.0, .36), (0, .42)], 18); k.m('glow', 0xff5a10); [k.curve([(1.62 * cos(a), .05, 1.62 * sin(a)), (1.35 * cos(a + .12), .25, 1.35 * sin(a + .12)), (.95 * cos(a - .05), .37, .95 * sin(a - .05))], .025, 5, 4) for a in ring(9, .2)]
    # One huge body, planted and pulling at its chains.
    fur = lambda p, n: lin(0x241a1c) * (.75 + .7 * max(0, mnoise.noise(Vector((p[0] * 9, p[1] * 3, p[2] * 9))))) + lin(0x7a2010) * max(0, .5 * (p[1] < .9) * mnoise.noise(Vector(p) * 4))
    B_ = [(0, 1.15, -.25, .62, .55, .85), (0, 1.35, .38, .72, .62, .50), (0, 1.10, -.95, .50, .50, .42), (0, 1.72, .25, .52, .32, .42)]
    for s in (-1, 1): B_ += [(s * .56, 1.15, .52, .25, .46, .27), (s * .62, .70, .66, .17, .34, .18), (s * .64, .48, .82, .20, .12, .30), (s * .46, .95, -.95, .26, .40, .40), (s * .56, .62, -1.18, .15, .32, .17), (s * .58, .47, -1.02, .17, .11, .28)]
    k.m('fur', 0x241a1c).blob(B_, vox=.05, tris=7000, smooth=3, paint=fur, disp=lambda p, n: .045 * abs(mnoise.noise(Vector((p[0] * 6, p[1] * 2.5, p[2] * 6)))) + .02 * mnoise.noise(Vector(p) * 14))
    k.m('bone', 0xd8ccb0)
    for s in (-1, 1): [k.curve([(s * .64 + (q - 1) * .11, .46, 1.02), (s * .64 + (q - 1) * .12, .48, 1.17), (s * .64 + (q - 1) * .12, .39, 1.26)], [.045, .036, .004], 7, 4) for q in range(3)]
    # Spikes down its back and a tail that ends in a snake's head.
    for i in range(8): z = .45 - i * .22; h = .42 - .10 * abs(i - 2.5) * .5; k.curve([(0, 1.70 - .06 * i, z), (0, 1.70 - .06 * i + h * .6, z - .08), (0, 1.70 - .06 * i + h, z - .22)], [.075, .05, .004], 7, 4)
    k.m('leather', 0x3a5a2a).curve([(0, 1.2, -1.25), (0, 1.1, -1.75), (.35, 1.4, -2.0), (.15, 1.95, -1.9), (-.15, 2.2, -1.6)], [.15, .12, .10, .085, .10], 10, 6); k.blob([(-.18, 2.24, -1.46, .13, .09, .20), (-.18, 2.22, -1.30, .09, .06, .10)], vox=.03, tris=400); k.m('glow', 0xffe020); [k.ball(-.18 + s * .085, 2.29, -1.38, .026, n=7) for s in (-1, 1)]
    k.m('gun', 0x3c4046); [k.lathe([(.23, 0), (.27, .05), (.23, .10)], 16, cap=False, x=s * .63, y=.60, z=.70) for s in (-1, 1)]; [k.cyl(s * 1.45, .2, 1.15, .10, .08, .5, n=8) for s in (-1, 1)]; [chain(k, [(s * .82, .64, .78), (s * 1.1, .42, 1.0), (s * 1.42, .6, 1.12)], .055) for s in (-1, 1)]; [skull(k, 1.38 * cos(a), .42, 1.38 * sin(a), .30, ry=pi / 2 - a + .4, eye=None, jaw=False, vox=.09, tris=380) for a in (.75, 2.6, 4.0, 5.5)]
    k.done(group='Secret')
    k = Kit('HCerbero', 1., ground=False, lod=.5, sharp=50)
    N_ = [(0, .02, .02, .30, .28, .30), (0, .22, .20, .26, .27, .28), (0, .42, .38, .24, .25, .26), (0, .56, .52, .27, .25, .27), (0, .53, .74, .19, .14, .22), (0, .55, .92, .15, .10, .18), (0, .60, 1.02, .11, .07, .09), (0, .30, .66, .15, .06, .22), (0, .25, .86, .115, .05, .14)]
    for s in (-1, 1): N_ += [(s * .15, .60, .60, .11, .12, .15), (s * .13, .70, .68, .09, .05, .09, R('Z', s * .4)), (s * .20, .84, .40, .055, .20, .05, R('X', -.35)), (s * .20, .35, .60, .08, .13, .10)]
    k.m('fur', 0x241a1c).blob(N_, vox=.032, tris=5200, smooth=2, paint=fur, disp=lambda p, n: .035 * abs(mnoise.noise(Vector((p[0] * 7, p[1] * 7, p[2] * 3)))) * (p[2] < .6)); k.m('glow', 0xff6a10).ball(0, .40, .72, .11, .055, .20, n=12); [k.ball(s * .13, .655, .765, .040, .026, .03, n=9) for s in (-1, 1)]; k.m('plastic', 0x0a0606).ball(0, .635, 1.10, .065, .045, .045, n=9)
    k.m('bone', 0xf4ead0)
    for s in (-1, 1):
        k.curve([(s * .10, .47, 1.02), (s * .105, .38, 1.04), (s * .10, .30, 1.02)], [.032, .024, .003], 7, 3); k.curve([(s * .085, .28, .94), (s * .09, .37, .96), (s * .085, .44, .95)], [.028, .020, .003], 7, 3); [k.lathe([(.018, 0), (0, -.075)], 5, x=s * .125, y=.46, z=.62 + i * .08) for i in range(5)]; [k.lathe([(.016, 0), (0, .07)], 5, x=s * .11, y=.31, z=.62 + i * .075) for i in range(4)]
        k.curve([(s * .13, .78, .50), (s * .26, .98, .36), (s * .30, 1.22, .42)], [.065, .045, .004], 8, 5)
    with k.at(0, .16, .13, rx=-.72): k.m('gun', 0x3c4046).lathe([(.31, -.07), (.345, 0), (.31, .07)], 22, cap=False); k.m('steel', 0xb8bcc4); [k.lathe([(.035, 0), (0, .16)], 6, x=.33 * cos(a), z=.33 * sin(a), ax='y') if False else k.curve([(.33 * cos(a), 0, .33 * sin(a)), (.50 * cos(a), 0, .50 * sin(a))], [.038, .003], 6, 1) for a in ring(11)]
    k.done(group='Secret')
def puerta():
    k = Kit('TPuerta', 1.4); k.m('stone', 0x4a4452); [k.box(0, i * .16, .10 - i * .0, 3.0 - i * .42, .17, 2.3 - i * .46, bev=.03) for i in range(3)]; k.m('glow', 0xb040ff); [k.box(-1.2 + i * .3, .06, 1.26, .12, .05, .01, bev=0) for i in range(9)]
    # The gate itself: a ring of ribs and black stone.
    c = (0, 2.05, 0); R0 = 1.32; k.m('stone', 0x2a2632)
    for i, a in enumerate(ring(20, .16)):
        if 1.2 < a < 1.94 or 4.3 < a < 5.1: continue
        with k.at(R0 * cos(a), c[1] + R0 * sin(a), 0, rz=a): k.rock(.06, 0, 0, .27, .23, .30, seed=i, tris=90, rough=.2)
    k.m('bone', 0xd6c9a8)
    for i, a in enumerate(ring(26, .1)):
        if 1.15 < a < 2.0: continue
        for s in (-1, 1): d = Vector((cos(a), sin(a), 0)); o = Vector(c); k.curve([o + d * 1.62 + Vector((0, 0, s * .06)), o + d * 1.42 + Vector((0, 0, s * .34)), o + d * 1.02 + Vector((0, 0, s * .16))], [.03, .045, .006], 6, 4)
    skull(k, 0, 3.52, .12, 1.12, rx=.08, eye=0xc050ff, vox=.045, tris=3600)
    # Two great horns.
    for s in (-1, 1):
        P = [(s * .36, 3.72, .0), (s * .95, 4.05, -.10), (s * 1.62, 4.02, .0), (s * 2.05, 4.45, .18), (s * 1.98, 5.10, .30)]; k.m('bone', 0x3a3036, var=.2).curve(P, [.24, .22, .17, .10, .008], 14, 8); k.m('gold', 0xc89a34); [k.lathe([(.235 - i * .02, -.04), (.27 - i * .02, 0), (.235 - i * .02, .04)], 16, cap=False, x=s * (.62 + i * .34), y=3.88 + i * .10, ax='x') for i in range(2)]
        # Hands of stone that hold the ring from below, and pillars of skulls.
        for j in range(5): a = -pi / 2 + s * (.55 + j * .16); d = Vector((cos(a), sin(a), 0)); o = Vector(c); k.m('bone', 0xd6c9a8).curve([o + d * 1.95 + Vector((0, 0, -.2)), o + d * 1.78 + Vector((0, 0, .32)), o + d * 1.45 + Vector((0, 0, .42)), o + d * 1.22 + Vector((0, 0, .25))], [.075, .07, .055, .02], 8, 4)
        k.m('stone', 0x3a3442).box(s * 1.62, .30, -.1, .50, .34, .50, bev=.04); [skull(k, s * 1.62 + .06 * (-1) ** j, .82 + j * .34, -.05, .46 - .06 * j, ry=s * .35 * (j % 2), eye=0xb040ff if j == 2 else None, jaw=False, vox=.085, tris=460) for j in range(3)]; k.m('glow', 0xb040ff).ball(s * 1.62, 1.86, -.05, .09, .18, .09, n=10); chain(k, [(s * 1.78, 4.02, .05), (s * 1.95, 2.9, .3), (s * 1.70, 1.8, .4)], .055, sag=.05); chain(k, [(s * .52, 3.85, .38), (s * .62, 3.2, .52)], .05)
    [candle(k, x, 1.02, .14 + .05 * (i % 3), y=.17, fl=0xd070ff) for i, x in enumerate((-1.1, -.9, -.72, .72, .9, 1.1))]; k.done(group='Secret')
    k = Kit('HPuerta', .3, ground=False, lod=0)
    # Swirl: arms that wind into a dark middle.
    n = 40; m = 10; col = [lin(0x05010a), lin(0x2a0a50), lin(0x8a30e8), lin(0xf0a0ff)]; V = []; C = []
    for i in range(m + 1):
        q = i / m
        for j in range(n): a = j / n * tau + 2.6 * q; w = .5 + .5 * sin(3 * j / n * tau); h = min(2.99, 3 * q * (.35 + .65 * w)); u = int(h); V.append((1.24 * q * cos(a), 1.24 * q * sin(a), -.22 * (1 - q) ** 2 * 2)); C.append(col[u] + (col[u + 1] - col[u]) * (h - u))
    k.m('glow', 0xffffff); k.add(V, [(i * n + j, (i + 1) * n + j, (i + 1) * n + (j + 1) % n, i * n + (j + 1) % n) for i in range(m) for j in range(n)], col=C); k.done(group='Secret')
def titan():
    k = Kit('TTitan', 1.2); base(k, 1.7, stone=True); k.m('paint', 0xe0b020); [k.box(1.5 * cos(a), .13, 1.5 * sin(a), .22, .05, .22, bev=0) for a in ring(10)]
    for s in (-1, 1):
        k.m('mil', 0x3a4048).box(s * .62, .17, .16, .62, .24, 1.10, bev=.07); [k.box(s * .62 + (q - 1) * .20, .17, .76, .17, .18, .24, bev=.04) for q in range(3)]; k.m('gold', GOLD).box(s * .62, .40, .02, .50, .10, .60, bev=.03); k.m('gun', 0x24272c).cyl(s * .62, .4, -.04, .17, .14, .5); k.m('mil', 0x3a4048); k.loft([[(s * .62 + x * .27, y, z * .30 - .02 + dz) for x, z in ((-1, -1), (1, -1), (1, .8), (.5, 1.15), (-.5, 1.15), (-1, .8))] for y, dz in ((.55, .06), (.9, .10), (1.22, .02))], bev=.03); k.m('gold', GOLD).ball(s * .62, 1.34, .02, .25, n=16); k.ext(star(.17, .07, 5), .05, .01, off=.30) if False else None
        k.m('mil', 0x2f343c); k.loft([[(s * (.60 - .10 * t) + x * .22, y, z * .24 - .02) for x, z in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for y, t in ((1.36, 0), (1.72, .5), (1.95, 1))], bev=.03); k.m('chrome', 0xc0c4c8); [k.tube([(s * .62 + q * .22, .5, -.24), (s * .58 + q * .20, 1.25, -.26)], .035, 7) for q in (-1, 1)]
    k.m('mil', 0x3a4048).box(0, 1.76, -.02, .90, .32, .56, bev=.07); k.m('gun', 0x24272c).cyl(0, 2.0, 0, .30, .26, .2); k.done(group='Secret')
    k = Kit('HTitan', 1.2, ground=False, lod=.5); Q = lambda w, d, z=0: [(-w, z - d), (w, z - d), (w * 1.02, z + d * .55), (w * .62, z + d), (-w * .62, z + d), (-w * 1.02, z + d * .55)]
    k.m('mil', 0x3f464f); k.loft([[(x, y, z) for x, z in Q(w, d, z0)] for y, w, d, z0 in ((.0, .40, .32, 0), (.28, .55, .40, .02), (.72, .86, .52, .06), (1.05, .90, .50, .03), (1.22, .62, .38, 0))], bev=.05); k.m('gold', GOLD); [k.box(s * .30, .52, .52, .46, .34, .10, bev=.04) for s in (-1, 1)]; [k.box(0, .10 + i * .11, .40 + .03 * i, .52 - .03 * i, .07, .06, bev=.02) for i in range(3)]
    k.m('gun', 0x1c1e22).lathe([(.22, 0), (.20, .06), (.15, .05)], 22, y=.88, z=.52, ax='z', cap=False); k.m('glow', 0xffa020).ball(0, .88, .54, .15, .15, .05, n=16)
    # A striped steel serape over one shoulder.
    for i, c in enumerate((0xc82838, 0xf0e8d4, 0x188878, 0xe8a820, 0xc82838, 0x2a4aa0, 0xf0e8d4)): u0, u1 = i / 7, (i + 1) / 7; g = lambda u, v: (-.98 + 1.30 * u, 1.26 - .80 * v - .28 * u * (1 - v) * 0 + .10 * sin(u * pi) - .35 * u * v, (.62 + .06 * sin(u * 9)) * (1 if v > .12 else .55) + .05 * v); k.m('paint', c); ribbon(k, [g(u0, v) for v in np.linspace(0, 1, 6)], [g(u1, v) for v in np.linspace(0, 1, 6)])
    # Head: visor, brass moustache, and a sombrero that could stop a tank shell.
    k.m('mil', 0x4a525c); k.loft([[(x, y, z) for x, z in Q(w, d, .06)] for y, w, d in ((1.20, .20, .20), (1.32, .29, .28), (1.62, .30, .30), (1.78, .22, .22))], bev=.03); k.m('glow', 0xff3020).box(0, 1.55, .36, .42, .075, .03, bev=.01); k.m('gun', 0x202226); [k.box(-.16 + i * .08, 1.28, .33, .045, .10, .03, bev=0) for i in range(5)]; k.m('brass', 0xd09830); [k.curve([(0, 1.475, .39), (s * .17, 1.45, .43), (s * .33, 1.42, .36), (s * .43, 1.53, .30)], [.05, .075, .05, .008], 9, 5, flat=.8) for s in (-1, 1)]
    k.m('steel', 0x5a5248).lathe([(.05, .02), (.85, -.03), (1.10, .05), (1.22, .19), (1.18, .22), (1.05, .10), (.84, .03), (.37, .05), (.34, .30), (.27, .52), (.16, .62), (0, .60)], 40, y=1.76, z=.03); k.m('gold', GOLD); k.lathe([(1.215, .185), (1.245, .21), (1.20, .235)], 40, cap=False, y=1.76, z=.03); k.lathe([(.375, .06), (.395, .11), (.365, .17)], 30, cap=False, y=1.76, z=.03)
    for a in ring(12): r_ = .80; k.m('gold', GOLD).ball(r_ * cos(a), 1.80, .03 + r_ * sin(a), .055, .025, .055, n=8)
    # Rocket racks on the shoulders, smoke stacks behind.
    for s in (-1, 1):
        k.m('mil', 0x343a42).box(s * .92, 1.16, -.16, .56, .46, .74, bev=.05); [(k.m('gun', 0x101216).cyl(s * .92 + (i - 1) * .16, 1.29 + j * .20, .19, .068, h=.05, ax='z', n=12), k.m('paint', 0xd02a20).lathe([(.05, 0), (.04, .06), (0, .12)], 10, x=s * .92 + (i - 1) * .16, y=1.29 + j * .20, z=.22, ax='z')) for i in range(3) for j in range(2)]; k.m('gun', 0x24272c).ball(s * 1.02, .92, .02, .27, n=16); k.m('chrome', 0xa8acb0).curve([(s * .34, .7, -.5), (s * .38, 1.3, -.62), (s * .44, 2.05, -.66)], [.09, .09, .08], 12, 5); k.lathe([(.08, 0), (.12, .03), (.10, .14), (.07, .12)], 12, x=s * .44, y=2.03, z=-.66)
        # Lower pair of arms with claws.
        k.m('mil', 0x343a42).curve([(s * .55, .42, .05), (s * .95, .25, .25), (s * .88, .15, .72)], [.12, .11, .10], 10, 5); k.m('gold', GOLD).ball(s * .95, .25, .27, .15, n=12); k.m('steel', 0xaeb2b8); [k.curve([(s * .88 + .09 * cos(a), .15 + .09 * sin(a), .72), (s * .88 + .22 * cos(a), .15 + .22 * sin(a), .92), (s * .88 + .05 * cos(a), .15 + .05 * sin(a), 1.12)], [.05, .04, .008], 7, 4) for a in ring(3, pi / 2)]
    k.done(group='Secret')
    k = Kit('ArmTitan', .8, ground=False, lod=.5); k.m('mil', 0x3f464f).ball(0, 0, 0, .20, n=14); k.box(0, -.17, .30, .34, .34, .62, bev=.05); k.m('gold', GOLD); k.lathe([(.24, 0), (.27, .04), (.24, .08)], 20, cap=False, z=.62, ax='z'); k.m('gun', 0x1e2024); k.lathe([(.23, .55), (.23, .72)], 20, ax='z'); [k.lathe([(.045, 0), (.045, 1.05), (.028, 1.05), (.028, .9)], 9, x=.14 * cos(a), y=.14 * sin(a), z=.70, ax='z') for a in ring(7)]; k.m('steel', 0x7a7e84); [k.lathe([(.20, z), (.215, z + .03), (.20, z + .06)], 20, ax='z') for z in (1.0, 1.55)]; k.m('brass', 0xd0a040).curve([(.18, .05, .25), (.36, -.02, .10), (.30, -.30, -.10)], .06, 7, flat=.4); k.m('glow', 0xff3020).box(0, .175, .30, .05, .02, .40, bev=0); k.done(group='Secret')
def solnegro():
    k = Kit('TSolNegro', 1.3); k.m('stone', 0x26222c).lathe([(1.75, -.05), (1.72, .12), (1.5, .20), (1.3, .20), (1.22, .34), (.8, .38), (0, .30)], 12); k.m('glow', 0xff7a20); k.lathe([(1.36, .205), (1.44, .205)], 36, cap=False); [k.box(1.62 * cos(a), .12, 1.62 * sin(a), .07, .06, .07, bev=0) for a in ring(24)]
    r = random.Random(3)
    # Claws of black glass that close over the star.
    for i, a in enumerate(ring(6, .3)):
        d = Vector((cos(a), 0, sin(a))); sd = Vector((-sin(a), 0, cos(a))); hgt = 3.7 if i % 2 == 0 else 2.7; P = [d * 1.45 + Vector((0, .15, 0)), d * 1.80 + Vector((0, hgt * .35, 0)), d * 1.62 + Vector((0, hgt * .72, 0)), d * .95 + Vector((0, hgt, 0))]; S = []; n = 10
        for q in range(n + 1):
            u = q / n; p = P[0] * (1 - u) ** 3 + P[1] * 3 * u * (1 - u) ** 2 + P[2] * 3 * u * u * (1 - u) + P[3] * u ** 3; w = .34 * (1 - u) ** .8 + .004; j = r.uniform(-.06, .06) * (1 - u); up = Vector((0, 1, 0)); S.append([(p + d * w * 1.05 + sd * j)[:], (p + sd * w * .75 + d * j)[:], (p - d * w * .8)[:], (p - sd * w * .75 + d * j)[:]])
        k.m('plastic', 0x120e18).loft(S, bev=.012); k.m('glow', 0xff7a20); [k.box(*(P[0].lerp(P[1], .30 + .22 * q) + d * (.33 - .05 * q) + Vector((0, .05, 0)))[:], .05, .12, .05, bev=0) for q in range(3)]
    # Broken pieces of road and stone being pulled up off the ground.
    k.m('stone', 0x3a3440); [k.rock(1.0 * cos(i * 2.4) * (.6 + .4 * r.random()), .5 + i * .11, 1.0 * sin(i * 2.4), r.uniform(.05, .13), seed=i, tris=40) for i in range(14)]; k.done(group='Secret')
    k = Kit('HSolNegro', .3, ground=False, lod=0); k.m('plastic', 0x020103).ball(0, 0, 0, .62, n=40); k.m('glow', 0xffffff); n = 64
    # Disc of hot gas, brightest on the inside, and thin bright arcs bent over the top.
    rr = np.linspace(.70, 1.42, 7); V = []; C = []
    for i, q in enumerate(rr):
        for j in range(n): a = j / n * tau; b = .5 + .5 * mnoise.noise(Vector((cos(a - q * 2) * 3, sin(a - q * 2) * 3, q * 6))); u = (i / 6) ** .8; c = lin(0xfff0c8) * (1 - u) + lin(0xff5a08) * u; V.append((q * cos(a), .015 * sin(a * 5 + i), q * sin(a))); C.append(c * (.35 + .9 * b) * (.42 - .20 * u))
    k.add(V, [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(6) for j in range(n)], col=C); k.m('glow', 0xb0701c); k.tube([(.665 * cos(a), .665 * sin(a), 0) for a in ring(48)], .022, 6, close=True); k.tube([(0, .665 * cos(a), .665 * sin(a)) for a in ring(48)], .014, 6, close=True); k.done(group='Secret')
    k = Kit('AnilloNegro', .4, ground=False, lod=0); n = 14
    for i, a in enumerate(ring(n)):
        if i in (4, 9): continue
        A = np.linspace(a + .03, a + tau / n - .05, 5); k.m('stone', 0x2c2634 if i % 3 else 0x3a3244); k.loft([[(q * cos(t), y, q * sin(t)) for q, y in ((1.62, -.10), (1.88, -.08), (1.88, .08), (1.62, .10))] for t in A], bev=.012); k.m('glow', 0xff8a28); t = (A[0] + A[-1]) / 2; k.ball(1.75 * cos(t), .095, 1.75 * sin(t), .055, .015, .055, n=8); k.ball(1.75 * cos(t), -.095, 1.75 * sin(t), .055, .015, .055, n=8)
    k.done(group='Secret')
def secrets(): parca(); cerbero(); puerta(); titan(); solnegro()
if __name__ == '__main__':
    import preview; OUT.clear(); [globals()[f]() for f in sys.argv[1].split(',')]; preview.sheet(list(OUT), sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), spp=20)
