"""Things that show up on any map: the golden burro, a piñata donkey stuffed with money."""
from lib import *
PAPER = (0xe8308a, 0xf0a020, 0x20a8c0, 0x6cc038, 0x8a40c8, 0xf0c838)
def fringe(k, path, rad, n=26, flare=.022, cols=PAPER, start=0):
    """Rows of cut tissue paper around a bent tube. path: centre points, rad: (width, height) at each."""
    P = [np.array(p, 'd') for p in path]; m = len(P)
    for i in range(m - 1):
        a, b = P[i], P[i + 1]; d = (P[min(i + 2, m - 1)] - P[max(i - 1, 0)]); d /= np.linalg.norm(d); sx = np.array([1., 0, 0]); up = np.cross(d, sx); up /= np.linalg.norm(up)
        k.m('cloth', cols[(i + start) % len(cols)]); V = []
        for q, (c, (w, h), g, z) in enumerate(((a, rad[i], .004, 0), ((a + b) / 2, [(rad[i][j] + rad[i + 1][j]) / 2 for j in (0, 1)], flare * .7, 0), (b, rad[i + 1], flare, 1))):
            for j in range(n):
                t = j / n * tau; tip = d * (.5 * np.linalg.norm(b - a) * (.45 if j % 2 else -.1)) if z else 0
                V.append(c + sx * cos(t) * (w + g) + up * sin(t) * (h + g) + tip)
        F = [(r * n + j, r * n + (j + 1) % n, (r + 1) * n + (j + 1) % n, (r + 1) * n + j) for r in (0, 1) for j in range(n)]
        k.add(V, F)
def burro():
    k = Kit('Burro', .6, ground=False, sharp=60)
    z = np.linspace(-.52, .50, 13); R = [(.05, .05), (.17, .16), (.215, .205), (.23, .22), (.232, .225), (.23, .228), (.228, .23), (.228, .23), (.226, .228), (.22, .222), (.20, .20), (.15, .15), (.05, .05)]
    fringe(k, [(0, .74 + .02 * sin(i), q) for i, q in enumerate(z)], R)
    # Neck, head and muzzle.
    N = [(0, .78, .36), (0, .87, .43), (0, .96, .49), (0, 1.05, .54), (0, 1.14, .58)]; fringe(k, N, [(.145, .17), (.13, .15), (.118, .13), (.11, .12), (.10, .11)], 20, start=2)
    H = [(0, 1.20, .46), (0, 1.19, .55), (0, 1.17, .64), (0, 1.13, .73), (0, 1.09, .82), (0, 1.055, .90)]; fringe(k, H, [(.05, .05), (.115, .125), (.118, .125), (.10, .105), (.085, .088), (.082, .08)], 20, start=4)
    k.m('gold', 0xf0c048).ball(0, 1.045, .915, .078, .072, .045, n=12); k.m('hair', 0x2a1a14); [k.ball(s * .032, 1.055, .955, .012, n=6) for s in (-1, 1)]
    for s in (-1, 1):
        k.m('paint', 0xf6f2ea).ball(s * .098, 1.215, .665, .036, n=10); k.m('paint', 0x140c10).ball(s * .116, 1.215, .682, .022, n=8); k.m('hair', 0x1a1014).curve([(s * .10, 1.262, .63), (s * .125, 1.268, .67), (s * .115, 1.25, .715)], .009, 5)
        # Long ears, pink inside.
        with k.at(s * .075, 1.27, .50, rz=-s * .28, rx=-.22):
            k.m('cloth', 0xf0a020).loft([[(w * cos(t), y, d * sin(t)) for t in np.linspace(0, tau, 12, endpoint=False)] for y, w, d in ((0, .035, .03), (.08, .056, .034), (.19, .058, .03), (.29, .036, .022), (.35, .006, .006))]); k.m('cloth', 0xe8308a).ball(0, .17, .024, .034, .115, .014, n=10)
    # Mane, tail, saddle blanket with a fringe, and two bags stuffed with cash.
    for i in range(9): t = i / 8; k.m('cloth', PAPER[i % 6]).box(0, .92 + .38 * t, .27 + .2 * t, .035, .13, .075, bev=.012, sx=0)
    k.m('cloth', 0xe8308a).curve([(0, .80, -.50), (0, .82, -.60), (0, .68, -.68), (0, .50, -.70)], [.02, .022, .03, .02], 8); [k.m('cloth', c).ball(0, .47 - i * .035, -.70, .05 - i * .006, .05, .05 - i * .006, n=8) for i, c in enumerate((0xf0a020, 0x20a8c0, 0x6cc038))]
    a = np.linspace(-.35, pi + .35, 15)
    for i, c in enumerate((0xc8283a, 0xf0c838, 0x188878, 0xf0c838, 0xc8283a)):
        z0 = -.17 + i * .068; k.m('fabric', c); V = [(cos(t) * .268, .745 + sin(t) * .265, z0 + q) for q in (0, .068) for t in a]; F = [(j, j + 1, j + 16, j + 15) for j in range(14)]; k.add(V, F)
    for s in (-1, 1):
        k.m('burlap', 0xc8a868).blob([(s * .32, .66, 0, .10, .14, .17), (s * .31, .56, 0, .11, .10, .18), (s * .30, .80, 0, .06, .04, .09)], vox=.03, tris=500); k.m('leather', 0x5a3018).tube([(s * .30, .80, -.09), (s * .30, .80, .09)], .02, 6)
        for i in range(4):
            with k.at(s * (.29 + .02 * (i % 2)), .80, -.075 + i * .05, rz=-s * (.2 + .15 * i % .4), rx=.2 * (-1) ** i): k.m('cloth', 0x6ea860).box(0, 0, 0, .018, .13, .055, bev=0); k.m('cloth', 0xe8e0b8).box(0, .04, 0, .020, .03, .057, bev=0)
    k.m('leather', 0x5a3018).curve([(-.30, .79, 0), (-.2, .96, 0), (0, 1.02, 0), (.2, .96, 0), (.30, .79, 0)], .016, 6)
    # A garland of marigolds and the gold star that makes this one worth chasing.
    for i in range(13): t = i / 13 * tau; k.m('cloth', 0xff9a10 if i % 2 else 0xffc020).ball(.17 * cos(t), .93 + .12 * sin(t), .40 + .10 * sin(t), .042, .042, .036, n=7)
    o = [(cos(i / 10 * tau + pi / 2) * (.11 if i % 2 == 0 else .05), sin(i / 10 * tau + pi / 2) * (.11 if i % 2 == 0 else .05)) for i in range(10)]
    with k.at(0, .80, .535, rx=-.25): k.m('gold', 0xffd040).ext(o, .03, .008)
    k.done()
    k = Kit('BurroLeg', .4, ground=False, sharp=60); y = np.linspace(.02, -.40, 6); fringe(k, [(0, q, 0) for q in y], [(.072, .085), (.068, .075), (.058, .062), (.052, .054), (.05, .052), (.052, .054)], 14, start=1); k.m('gold', 0xe8b838).lathe([(.05, -.47), (.062, -.47), (.056, -.39), (0, -.39)], 12); k.done()
def surprises():
    # A snowball as tall as a truck, with the things it picked up on the way down.
    k = Kit('Snowball', .5, ground=False); k.m('snow', 0xf4f8ff).rock(0, 0, 0, 1.25, rough=.16, f=2.2, tris=900, seed=5, cuts=0)
    r = random.Random(4)
    for i in range(9):
        a, b = r.uniform(0, tau), math.asin(r.uniform(-.9, .9)); d = Vector((cos(b) * cos(a), sin(b), cos(b) * sin(a))); p = d * 1.2; q = p + (d + Vector((r.uniform(-.6, .6), r.uniform(-.6, .6), r.uniform(-.6, .6)))).normalized() * r.uniform(.35, .7)
        k.m('bark', 0x5a4232).tube([p[:], ((p + q) / 2 + Vector((0, .05, 0)))[:], q[:]], .035, 6)
    k.m('wood', 0xc83020); k.box(.3, .95, .55, .10, .03, 1.5, bev=.01, sx=0); k.m('rubber', 0x2a2a30).tube([(-.7, .85, -.3), (-1.0, 1.25, -.5)], .05, 7); [k.m('stone', 0x6a6660).rock(1.1 * cos(a), 1.1 * sin(a) * .8, .5 * cos(3 * a), .22, tris=80, seed=i) for i, a in enumerate((.4, 2.1, 3.6, 5.0))]; k.done()
    # A breaking wave: a hollow curl, streaks up its face and foam along the lip.
    k = Kit('Wave', .4, ground=False, sharp=80); n = 49; X = np.linspace(-6.5, 6.5, n); pr = [(1.9, 0), (1.2, .28), (.6, .75), (.15, 1.35), (-.15, 1.95), (-.62, 2.32), (-1.15, 2.30), (-1.48, 1.98), (-1.50, 1.66)]; back = [(-1.30, 1.72), (-1.05, 1.98), (-.72, 1.98), (-.50, 1.60), (-.42, 1.05), (-.62, .5), (-1.1, .15), (-1.7, 0)]
    prof = pr + back; m = len(prof); V = []; C = []; nz = lambda x, y: mnoise.noise(Vector((x, y, 3.)))
    for x in X:
        e = max(0, 1 - (abs(x) / 6.6) ** 4); h = e * (.82 + .28 * nz(x * .35, 0) + .10 * nz(x * 1.3, 5))
        for j, (z, y) in enumerate(prof):
            w = .10 * nz(x * 1.1, j * .7); V.append((x, y * h + (w * h if y > .2 else 0), z * (.55 + .45 * h) + w + .5 * nz(x * .3, 9)))
            foam = max(0, 1 - abs(j - 8) / 2.6) + .55 * max(0, nz(x * 2.6, j * .35 + 20)) * (y > .3) + (.8 if y < .1 else 0); foam = min(1, foam); deep, thin = np.array(lin(0x05323f)), np.array(lin(0x14757c)); b = deep + (thin - deep) * min(1, y / 2.2); C.append(b + (np.array(lin(0xf4fcff)) - b) * foam)
    F = [(i * m + j, (i + 1) * m + j, (i + 1) * m + j + 1, i * m + j + 1) for i in range(n - 1) for j in range(m - 1)]
    k.m('water', 0xffffff); k.add(V, F, col=C); r = random.Random(8)
    k.m('snow', 0xf6fcff)
    for i in range(70):
        x = r.uniform(-5.8, 5.8); e = max(0, 1 - (abs(x) / 6.6) ** 4) * (.82 + .28 * nz(x * .35, 0)); k.ball(x, 1.72 * e + r.uniform(-.25, .2), -1.45 * (.55 + .45 * e) + r.uniform(-.22, .15) + .5 * nz(x * .3, 9), r.uniform(.08, .24), n=7)
    for i in range(60): x = r.uniform(-6, 6); k.ball(x, r.uniform(0, .12), -1.6 + r.uniform(-.5, .2), r.uniform(.10, .28), .10, n=7)
    k.done()
if __name__ == '__main__':
    import preview; OUT.clear(); burro(); surprises(); preview.sheet(list(OUT), sys.argv[1], 2, 640, spp=24, yaw=.8)
