"""Plants, rocks and buildings for all thirteen maps."""
from vehicles2 import *
from people import *   # chain, face helpers for statues are not needed; keeps one kit

G = random.Random(9)
def K_(name, grp='Nature', ao=1.5, **k): return name and Kit(name, ao, **k), grp
class Plant(Kit):
    def cards(s, n, x, y, z, r, w, h, cells, tone=(0xffffff, 0xd8e0c8, 0xc0d0a8), rx=(.2, 1.2), sq=1., bend=.4, seg=1):
        """Leaf cards spread over a crown."""
        for i in range(n):
            a = i * 2.39996 + s.rng.uniform(-.2, .2); u = 1 - 2 * (i + .5) / n; q = sqrt(1 - u * u); p = (x + r * q * cos(a) * .55, y + r * u * .55 * sq, z + r * q * sin(a) * .55); s.m('card', s.rng.choice(tone), sway=True)
            s.card(*p, w * s.rng.uniform(.8, 1.2), h * s.rng.uniform(.8, 1.2), s.rng.choice(cells), ry=pi / 2 - a, rx=rx[0] + (rx[1] - rx[0]) * (1 - (u + 1) / 2) + s.rng.uniform(-.15, .15), rz=s.rng.uniform(-.3, .3), bend=bend, n=seg)
        return s
def trunk(k, pts, r, col=0x6a5038, n=9, mat='bark'): k.m(mat, col, var=.05).curve(pts, r, n, 4)
def fin(k, grp='Nature'): return k.done(group=grp)

def palm(name, lean, H, seed):
    k = Plant(name, 1.6, seed=seed, lod=.45); P = [(lean * (t ** 1.8), H * t, .2 * sin(t * 3) * lean) for t in np.linspace(0, 1, 6)]; k.m('bark', 0x8a7050); k.curve(P, [.17, .12, .105, .10, .095, .10], 10, 5)
    for i in range(18): t = i / 18; q = Vector(P[int(t * 5)]).lerp(Vector(P[min(int(t * 5) + 1, 5)]), t * 5 % 1); k.lathe([(.12 + .04 * (1 - t) ** 3, 0), (.14 + .04 * (1 - t) ** 3, .05), (.11, .06)], 9, cap=False, x=q.x, y=q.y, z=q.z)
    x, y, z = P[-1]; k.m('wood', 0x7a5a2a); [k.ball(x + .13 * cos(a), y - .08, z + .13 * sin(a), .085, .1, .085, n=8) for a in (0, 2, 4.2)]
    for i in range(15): a = i * 2.39996; up = .35 + (i / 14) * 1.05; k.m('card', k.rng.choice((0xffffff, 0xe0e8c0, 0xc8d8a0)), sway=True).card(x, y, z, .95, 1.75 * k.rng.uniform(.85, 1.1), (3, 0), ry=a, rx=up, bend=1.6, n=4)
    k.m('card', 0xb09058, sway=True); [k.card(x, y - .05, z, .7, 1.2, (3, 0), ry=a, rx=2.5, bend=.4, n=2) for a in (.5, 2.4, 4.4)]; fin(k)
def tree(name, H, R, cells, tone=(0xffffff, 0xd8e4c0, 0xb8cc98), col=0x5e4a36, seed=1, n=46, buttress=False, moss=False, flat=.8, sz=1.):
    k = Plant(name, 2.2, seed=seed, lod=.45); g = k.rng; k.m('bark', col, var=.05); tips = [(0, H * .78, 0)]; k.curve([(0, -.1, 0), (.05, H * .3, .04), (-.04, H * .6, -.03), (0, H * .85, 0)], [H * .055, H * .04, H * .032, H * .015], 10, 4)
    for i in range(6): a = i * 2.4 + .3; h = H * g.uniform(.38, .62); q = (R * .62 * cos(a), H * g.uniform(.66, .88), R * .62 * sin(a)); k.curve([(0, h, 0), (q[0] * .5, h + (q[1] - h) * .4, q[2] * .5), q], [H * .022, H * .015, H * .006], 7, 3); tips.append(q)
    if buttress: [k.loft([[(cos(a) * r - sin(a) * .05, y, sin(a) * r + cos(a) * .05), (cos(a) * r + sin(a) * .05, y, sin(a) * r - cos(a) * .05), (cos(a) * .1 + sin(a) * .05, y, sin(a) * .1 - cos(a) * .05), (cos(a) * .1 - sin(a) * .05, y, sin(a) * .1 + cos(a) * .05)] for y, r in ((-.1, H * .17), (H * .07, H * .10), (H * .2, H * .035))]) for a in np.arange(6) / 6 * tau]
    else: [k.curve([(cos(a) * .06 * H, .12, sin(a) * .06 * H), (cos(a) * .11 * H, -.03, sin(a) * .11 * H)], [H * .025, H * .008], 6, 2) for a in np.arange(5) / 5 * tau]
    for q in tips: k.cards(n // len(tips), q[0], q[1] + .1, q[2], R * .62, R * .85 * sz, R * .8 * sz, cells, tone, (.0, 1.5), flat, .5)
    if moss:
        for i in range(16): q = tips[i % len(tips)]; a = g.uniform(0, tau); k.m('card', 0xc8d0b8, sway=True).card(q[0] + cos(a) * R * .35, q[1] - .1, q[2] + sin(a) * R * .35, R * .55, R * .8, (3, 2), ry=a, rx=pi, bend=.1, n=2)
    fin(k)
def pine(name, H, snow, seed=3):
    k = Plant(name, 1.8, seed=seed, lod=.5); trunk(k, [(0, -.1, 0), (0, H * .5, 0), (0, H * .97, 0)], [H * .032, H * .02, .01], 0x5a4030); c = (1, 1) if snow else (0, 1); L = 11
    for i in range(L):
        t = i / L; y = H * (.16 + .80 * t); R = H * .30 * (1 - t) ** .8 + .08; m = 7 - int(t * 3)
        for j in range(m): a = j / m * tau + i * 1.1 + k.rng.uniform(-.15, .15); k.m('card', k.rng.choice((0xffffff, 0xd8e0d8, 0xc0ccc4)), sway=True).card(0, y, 0, R * .95, R * 1.12, c, ry=a, rx=1.45 + .30 * (1 - t), bend=.5, n=2)
    k.card(0, H * .9, 0, H * .07, H * .14, c); k.card(0, H * .9, 0, H * .07, H * .14, c, ry=pi / 2)
    if snow: k.m('snow', 0xf6fafe).blob([(0, .02, 0, H * .10, .10, H * .10)], vox=.05, tris=120)
    fin(k)
def tuftp(name, cell, w, h, n=4, tone=(0xffffff, 0xe0e8c8), rx=.12, r=.05, sway=True):
    k = Plant(name, .5, lod=0)
    for i in range(n): a = i / n * pi + .3; k.m('card', tone[i % len(tone)], sway=sway).card(r * cos(a * 3), 0, r * sin(a * 3), w * (1 - .12 * (i % 3)), h * (1 - .15 * (i % 2)), cell, ry=a, rx=rx * (1 if i % 2 else -1), bend=.3, n=2)
    fin(k)
def ringp(name, cell, w, h, n=9, tone=(0xffffff,), rx=.9, bend=.9, extra=None, seg=3):
    k = Plant(name, .6, lod=.5)
    for i in range(n): a = i * 2.39996; k.m('card', tone[i % len(tone)], sway=True).card(0, .02, 0, w, h * (1 - .25 * i / n), cell, ry=a, rx=rx * (1 - .8 * i / n), bend=bend, n=seg)
    if extra: extra(k)
    fin(k)
def nature():
    palm('Palm', .7, 3.9, 1); palm('PalmB', 1.9, 4.6, 5); tree('Tree', 4.2, 1.7, [(0, 0), (1, 0)]); tree('Kapok', 7.6, 2.7, [(1, 0), (0, 0)], seed=4, n=64, buttress=True, col=0x7a6a56, flat=.5); tree('Cypress', 5.4, 2.0, [(0, 3), (0, 0)], (0xb8c8a0, 0xa0b48c, 0xc8d0b0), 0x6a5e50, 6, 40, True, True, .5); tree('Mesquite', 2.6, 1.7, [(0, 3)], (0xe0dcb0, 0xc8c898), 0x4a3a2c, 8, 34, flat=.45); tree('Jacaranda', 3.8, 2.1, [(1, 2), (0, 0)], (0xc89af0, 0xb080e0, 0xd8b4f8), 0x5a4a40, 9, 50)
    pine('Pine', 4.4, False); pine('PineSnow', 4.8, True, 7); pine('PineSmall', 2.4, True, 11)
    tuftp('Grass', (2, 1), .62, .48); tuftp('GrassDry', (3, 1), .62, .48); tuftp('Reeds', (0, 2), .8, 1.25, 4); tuftp('Flower', (1, 2), .55, .55, 3, (0xffffff,)); tuftp('Marigold', (2, 2), .62, .60, 4, (0xffffff,)); tuftp('Twigs', (1, 3), .9, .8, 3, (0xd8c8b0,)); ringp('Fern', (2, 0), .42, .85, 11, (0xffffff, 0xe0ecc8), 1.05, 1.1); ringp('Agave', (3, 3), .95, .62, 5, (0xffffff,), .5, .4)
    k = Plant('Bush', .9, lod=.5); [k.m('bark', 0x5a4634).curve([(0, 0, 0), (.15 * cos(a), .25, .15 * sin(a)), (.3 * cos(a), .5, .3 * sin(a))], [.03, .02, .01], 5, 2) for a in np.arange(5) / 5 * tau]; k.cards(20, 0, .30, 0, .55, .72, .62, [(0, 3), (0, 0)], (0xffffff, 0xd0dcb8), (-.1, 1.3), .6); fin(k)
    k = Plant('BushSnow', .9, lod=.5); k.cards(18, 0, .28, 0, .5, .62, .55, [(1, 3), (1, 1)], (0xffffff,), (-.1, 1.2), .7); k.m('snow', 0xf6fafe).blob([(0, .03, 0, .5, .09, .45), (.2, .05, .2, .3, .1, .3)], vox=.05, tris=180); fin(k)
    k = Plant('Crop', .8, lod=.5); k.m('bark', 0x5c7034).tube([(0, 0, 0), (.01, .5, 0), (0, .92, .01)], [.022, .016, .008], 6)
    for i in range(12): a = i * 2.4; t = i / 11; k.m('card', k.rng.choice((0xffffff, 0xe4f0d0)), sway=True).card(0, .12 + t * .68, 0, .30, .44 * (1 - .45 * t), (2, 3), ry=a, rx=1.05 - .6 * t, bend=.7, n=2)
    fin(k)
    def cact(k, x, y0, z, r, h, n=11, col=0x5b7a3e):
        k.m('leaf', col); V = 9; pr = [(r * (.82 if j == 0 else 1 if j < V - 2 else (.8 if j == V - 2 else .35)), y0 + h * j / (V - 1)) for j in range(V)]; S = [[(x + q * (1 + .13 * (1 if i % 2 else -1)) * cos(i / (2 * n) * tau), y, z + q * (1 + .13 * (1 if i % 2 else -1)) * sin(i / (2 * n) * tau)) for i in range(2 * n)] for q, y in pr]; k.loft(S)
        k.m('bone', 0xe8dcb0); [k.solid([(x + r * 1.1 * cos(a) - .004, y, z + r * 1.1 * sin(a)), (x + r * 1.1 * cos(a) + .004, y, z + r * 1.1 * sin(a)), (x + r * 1.45 * cos(a + e), y + .03, z + r * 1.45 * sin(a + e))], [(0, 1, 2)]) for i in range(n) for a in [(2 * i + 1) / (2 * n) * tau] for y in np.linspace(y0 + h * .1, y0 + h * .92, max(3, int(h / .22))) for e in (-.18, .18)]
    k = Kit('Cactus', 1.); cact(k, 0, 0, 0, .19, 2.3); [(k.m('leaf', 0x5b7a3e).curve([(s * .1, h, 0), (s * .38, h, 0), (s * .47, h + .16, 0)], [.10, .115, .115], 12, 4), cact(k, s * .47, h + .10, 0, .115, l, 8)) for s, h, l in ((1, .85, .85), (-1, 1.15, .62))]; k.m('leaf', 0xe8508a); [k.lathe([(.02, 0), (.06, .05), (.03, .06)], 8, x=.09 * cos(a), y=2.27, z=.09 * sin(a)) for a in (0, 2, 4)]; fin(k)
    k = Kit('CactusPear', .8); L = [(0, .22, 0, .24, 0, 0), (.22, .55, .03, .2, -.6, .2), (-.18, .58, 0, .21, .5, -.3), (.05, .72, -.05, .18, .1, .8), (.42, .80, .05, .15, -.7, .1), (-.32, .88, .02, .15, .5, 0), (.12, 1.02, -.05, .13, -.2, .9)]
    for i, (x, y, z, r, a, b) in enumerate(L):
        k.m('leaf', (0x6a8c4e, 0x5c8046)[i % 2]).ball(x, y, z, r * .85, r * 1.15, r * .25, n=14, rot=R('Y', b) @ R('Z', a)); k.m('leaf', 0xd8305a if i % 2 else 0xf0a030); [k.ball(x - sin(a) * r * 1.1 + q * cos(a), y + cos(a) * r * 1.1 + q * sin(a), z, .035, .05, .035, n=6) for q in (-.07, .05)] if i > 2 else None
    fin(k)
    k = Kit('CactusBarrel', .5); cact(k, 0, -.05, 0, .28, .5, 14, 0x5a7a40); k.m('leaf', 0xf0d040); [k.ball(.12 * cos(a), .46, .12 * sin(a), .04, .05, .04, n=6) for a in np.arange(6) / 6 * tau]; fin(k)
    k = Kit('LilyPads', .3, lod=0); [k.m('leaf', 0x4f7a34).lathe([(.0, .01), (r * .9, .012), (r, .035)], 14, arc=5.7, cap=False, x=x, z=z) for x, z, r in ((0, 0, .34), (.55, .2, .26), (-.35, .45, .22), (.2, -.5, .28))]; k.m('leaf', 0xf4b0d0); [k.ball(.1 * cos(a), .06, .1 * sin(a), .05, .04, .03, n=6, rot=R('Y', -a)) for a in np.arange(8) / 8 * tau]; k.m('leaf', 0xf8e060).ball(0, .08, 0, .045, n=6); fin(k)
    k = Kit('Log', .7); k.m('bark', 0x5e4c3a); k.curve([(-1.1, .2, 0), (-.3, .23, .05), (.4, .2, -.04), (1.1, .16, .06)], [.2, .22, .2, .15], 12, 4); k.curve([(.3, .3, 0), (.55, .65, .1), (.6, .8, .15)], [.08, .06, .03], 7, 3); k.m('wood', 0xb89468); [k.cyl(x - .01, y, z, r, h=.02, ax='x', n=12, bev=0) for x, y, z, r in ((-1.11, .2, 0, .17), (1.105, .16, .06, .12))]; k.m('leaf', 0x5a7a34).blob([(-.4, .40, .05, .4, .05, .14), (.2, .38, 0, .3, .05, .12)], vox=.035, tris=300); k.m('bone', 0xd8a070); [k.lathe([(.01, 0), (.09, .02), (.05, .05), (0, .055)], 9, x=x, y=.33, z=.17) for x in (-.6, -.45, .1)]; fin(k)
    for nm, c, lave in (('DeadTree', 0x5a4c40, 0), ('BurntTree', 0x1c1816, 1)):
        k = Plant(nm, 1.6, seed=nm); k.m('bark', c)
        def br(p, d, L, r, lv):
            q = [Vector(p)]; dd = Vector(d).normalized()
            for i in range(3): dd = (dd + Vector([k.rng.uniform(-.3, .3) for _ in range(3)])).normalized(); q.append(q[-1] + dd * L / 3)
            k.curve(q, [r, r * .85, r * .7, r * .5], 7 if lv > 1 else 5, 2)
            if lv: [br(q[k.rng.choice((2, 3))], dd + Vector([k.rng.uniform(-1, 1), k.rng.uniform(-.1, .7), k.rng.uniform(-1, 1)]), L * .62, r * .5, lv - 1) for _ in range(3)]
        br((0, -.05, 0), (0, 1, .1), 1.7, .16, 3); [k.curve([(0, .15, 0), (.25 * cos(a), .02, .25 * sin(a)), (.45 * cos(a), -.05, .45 * sin(a))], [.09, .06, .02], 6, 2) for a in np.arange(5) / 5 * tau]
        if lave: k.m('glow', 0xff5a10); [k.box(.10 * cos(a), .3 + a * .12, .10 * sin(a), .03, .10, .03, bev=0) for a in (0, 1.7, 3.4, 5)]
        fin(k)
    # --- rocks ---
    def rk(name, parts, mat, col, tint=False, extra=None, paint=None, tris=240, ao=1., cuts=7, rough=.35):
        k = Kit(name, ao, sharp=30); [k.m(mat, col, tint=tint, var=.08).rock(*p, seed=i, tris=tris, cuts=cuts, rough=rough) for i, p in enumerate(parts)]; extra(k) if extra else None; fin(k)
    rk('Rock', [(0, .18, 0, .55, .38, .45), (.45, .08, .2, .25, .2, .22)], 'stone', 0x9a948a, True); rk('Boulder', [(0, .6, 0, 1.3, 1.0, 1.1), (1.1, .3, .4, .6, .5, .55), (-.8, .2, .7, .45, .35, .4)], 'stone', 0x9a948a, True, tris=420)
    rk('Mesa', [(0, 1.6, 0, 3.0, 2.2, 2.6), (.4, 3.6, -.1, 2.3, 1.7, 2.0), (2.2, .5, 1.2, 1.4, 1.1, 1.3), (-2.3, .4, .8, 1.2, .9, 1.2)], 'sandst', 0xc4683e, tris=700, ao=2.5, cuts=10); rk('Butte', [(0, 2.2, 0, 1.3, 2.6, 1.2), (.2, 4.6, 0, 1.0, 1.9, .95), (.8, .5, .8, 1.0, .9, 1.0)], 'sandst', 0xb85c38, tris=560, ao=2.5, cuts=9)
    snowcap = lambda items: lambda k: k.m('snow', 0xf6fafe).blob(items, vox=.09, tris=500)
    rk('RockSnow', [(0, .5, 0, 1.1, .85, .95), (.9, .25, .3, .55, .45, .5)], 'stone', 0x7a7e86, extra=snowcap([(0, 1.12, 0, .75, .16, .62), (.92, .60, .3, .4, .1, .36), (0, .0, .1, 1.35, .10, 1.2)])); rk('Peak', [(0, 3, 0, 4.2, 5.2, 3.8), (3.2, 1.4, .8, 2.8, 3.2, 2.6), (-3.0, 1.0, .5, 2.6, 2.6, 2.6)], 'stone', 0x6a6e78, tris=900, ao=4, cuts=12, extra=lambda k: None)
    rk('LavaRock', [(0, .35, 0, .9, .7, .8), (.7, .15, .3, .4, .35, .4)], 'lava', 0x2c2624, tris=360, cuts=10); rk('SaltRock', [(0, .15, 0, .6, .35, .5), (.4, .1, .3, .3, .25, .3)], 'ice', 0xf0ece6, tris=240, cuts=12)
    k = Kit('Basalt', 1.5, sharp=20)
    for i in range(-2, 3):
        for j in range(-2, 3): x = i * .52 + (j % 2) * .26; z = j * .45; d = sqrt(x * x + z * z); (k.m('lava', 0x3c3a3c, var=.12).cyl(x, -.1, z, .295, .285, max(.25, 2.4 - d * 1.5 + G.uniform(-.35, .35)), n=6, bev=.02) if d < 1.35 else None)
    fin(k); k = Kit('IceSpikes', 1., sharp=20)
    for i in range(9): a = i * 2.4; d = .12 * i; h = 1.9 - .17 * i; k.m('ice', 0xb8e0f0, var=.06).solid([(d * cos(a) + .17 * cos(b), -.1, d * sin(a) + .17 * sin(b)) for b in np.arange(6) / 6 * tau] + [(d * cos(a) * 1.7, h, d * sin(a) * 1.7)], [(q, (q + 1) % 6, 6) for q in range(6)], .01)
    fin(k); k = Kit('Crystals', .8, sharp=20)
    for i in range(10): a = i * 2.4; d = .1 * i ** .8; h = 1.1 - .08 * i; r = .11; k.m('crystal', tint := 0xffffff, tint=True); P = [(d * cos(a) + r * cos(b), -.05, d * sin(a) + r * sin(b)) for b in np.arange(6) / 6 * tau]; Q = [(p[0] + d * cos(a) * .6, h * .8, p[2] + d * sin(a) * .6) for p in P]; k.solid(P + Q + [(d * cos(a) * 1.7, h, d * sin(a) * 1.7)], [(q, (q + 1) % 6, 6 + (q + 1) % 6, 6 + q) for q in range(6)] + [(6 + q, 6 + (q + 1) % 6, 12) for q in range(6)], .008)
    k.m('stone', 0x6a625a).rock(0, .02, 0, .5, .2, .45); fin(k)
    k = Kit('Shells', .3, lod=0); [k.m('shell', c).lathe([(.001, 0), (.05, .02), (.085, .06), (.09, .085), (.07, .06), (.03, .04)], 10, arc=pi, cap=False, x=x, z=z) for x, z, c in ((0, 0, 0xf4d8c0), (.3, .15, 0xf0b0a0), (-.2, .3, 0xffffff))]; k.m('shell', 0xf07840); [k.lathe([(.05, 0), (.03, .03), (0, .04)], 6, x=.25, z=-.2)]; [k.curve([(.25, .02, -.2), (.25 + .1 * cos(a), .025, -.2 + .1 * sin(a)), (.25 + .17 * cos(a), .012, -.2 + .17 * sin(a))], [.035, .028, .008], 6, 2) for a in np.arange(5) / 5 * tau]; fin(k)
    k = Kit('Skull', .5); k.m('bone', 0xeee4cc).blob([(0, .22, -.08, .17, .15, .18), (0, .15, .16, .10, .09, .20), (0, .13, .33, .085, .07, .07), (-.13, .24, .0, .07, .06, .07), (.13, .24, 0, .07, .06, .07)], vox=.022, tris=900); k.m('plastic', 0x1a100a); [k.ball(s * .115, .22, .08, .045, .05, .035, n=8) for s in (-1, 1)]; [k.ball(s * .035, .14, .385, .02, .03, .012, n=6) for s in (-1, 1)]; k.m('bone', 0xd8c8a4); [k.curve([(s * .15, .28, -.05), (s * .36, .32, -.05), (s * .50, .44, .02), (s * .52, .58, .08)], [.045, .04, .028, .004], 8) for s in (-1, 1)]; fin(k)

def tiled(k, x, y, z, w, d, h, col=0xb0552f, over=.2, hip=False):
    """Pitched roof of clay tiles, ridge along x."""
    W, D = w / 2 + over, d / 2 + over; n = max(4, int(2 * W / .24)); L = sqrt(D * D + h * h); a = atan2(h, D)
    for s in (-1, 1):
        k.m('tile', col); k.solid([(x - W, y, z + s * D), (x + W, y, z + s * D), (x + W - (h if hip else 0), y + h, z), (x - W + (h if hip else 0), y + h, z), (x - W, y - .06, z + s * D), (x + W, y - .06, z + s * D), (x + W - (h if hip else 0), y + h - .06, z), (x - W + (h if hip else 0), y + h - .06, z)], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)])
        for i in range(n):
            u = -W + (i + .5) * 2 * W / n; c = k.rng.uniform(.8, 1.15); k.co = lin(col) * c; q = max(0, min(1, (W - abs(u)) / h)) if hip else 1
            k.tube([(x + u, y + .02, z + s * (D + .03)), (x + u, y + .02 + h * q, z + s * D * (1 - q))], .055, 6)
    k.m('tile', col).tube([(x - W + (h if hip else 0), y + h + .03, z), (x + W - (h if hip else 0), y + h + .03, z)], .085, 8)
def window(k, x, y, z, w=.5, h=.7, ry=0, glow=0xffc870, frame=0x5a3a22, bars=True, shutter=None):
    with k.at(x, y, z, ry=ry):
        k.m('glow' if glow else 'glass', glow or 0x101820).box(0, 0, 0, w, h, .03, bev=0); k.m('wood', frame); [k.box(s * w / 2, -.03, .02, .06, h + .06, .07, bev=.01) for s in (-1, 1)]; [k.box(0, yy, .02, w + .1, .06, .08, bev=.01) for yy in (-.05, h)]; k.box(0, 0, .02, .035, h, .04, bev=0).box(0, h * .5, .02, w, .035, .04, bev=0)
        if shutter: k.m('wood', shutter); [k.box(s * w * .78, 0, .01, w * .46, h, .04, bev=.01) for s in (-1, 1)]
def door(k, x, y, z, w=.6, h=1.2, ry=0, col=0x6a3a1c):
    with k.at(x, y, z, ry=ry): k.m('wood', col); [k.box(-w / 2 + w * (i + .5) / 4, 0, 0, w / 4 * .95, h, .07, bev=.01) for i in range(4)]; k.m('gun', 0x222222); [k.box(0, h * q, .03, w * .95, .05, .04, bev=0) for q in (.2, .75)]; k.ball(w * .32, h * .5, .08, .035, n=8); k.m('wood', 0x4a2a16); [k.box(s * (w / 2 + .05), 0, .01, .1, h + .1, .14, bev=.02) for s in (-1, 1)]; k.box(0, h, .01, w + .2, .12, .14, bev=.02)
def mansion():
    k = Kit('Mansion', 2.2); w = 0xf2e2c4; k.m('stone', 0xa09078).box(0, -.2, -.3, 9.2, .4, 6.4, bev=.05); k.m('plaster', w).box(0, .2, -1.2, 7.4, 2.7, 3.6, bev=.03).box(-2.9, .2, .8, 2.0, 2.2, 2.4, bev=.03).box(2.9, .2, .8, 2.0, 2.2, 2.4, bev=.03).box(0, 2.8, -1.4, 4.0, 1.7, 2.6, bev=.03)
    tiled(k, 0, 4.5, -1.4, 4.0, 2.6, .75); tiled(k, 0, 2.9, -1.2, 7.4, 3.6, .55, hip=True) if False else None
    for s in (-1, 1):
        tiled(k, s * 2.9, 2.4, .8, 2.0, 2.4, .6); k.m('tile', 0xb0552f); tiled(k, s * 2.85, 2.9, -1.2, 1.7, 3.6, .6)
        window(k, s * 2.9, .85, 2.02, .6, .85, shutter=0x2f6f6a); window(k, s * 3.72, 1.2, -1.2, .6, .8, ry=s * pi / 2, shutter=0x2f6f6a); [window(k, s * q, 3.2, -.08, .5, .8, shutter=0x2f6f6a) for q in (1.35,)]
        k.m('gun', 0x2a2422); rail(k, [(s * 2.4, .75, 2.25), (s * 2.4, .75, 2.4), (s * 3.4, .75, 2.4), (s * 3.4, .75, 2.25)], .35, .015, mat=('gun', 0x2a2422)); k.m('leaf', 0xe8407a, sway=True); [k.ball(s * (2.45 + i * .16), .86 + .06 * (i % 2), 2.38, .07, n=6) for i in range(7)]; k.m('tile', 0xa04a2a).box(s * 2.9, .70, 2.32, 1.1, .1, .3, bev=.02)
        k.m('tile', 0xb0552f).lathe([(.18, 0), (.28, .3), (.24, .42), (.2, .4)], 14, x=s * 1.5, y=.2, z=2.6); k.m('leaf', 0x4a7a30, sway=True).ball(s * 1.5, .85, 2.6, .3, .34, .3, n=10)
    # Arcade along the front with columns and arches.
    k.m('plaster', w); xs = [-1.8, -.6, .6, 1.8]
    for x in xs: k.lathe([(.18, 0), (.18, .1), (.13, .16), (.11, 1.5), (.16, 1.58), (.17, 1.68)], 14, x=x, y=.2, z=1.65)
    for i in range(3):
        c = -1.2 + i * 1.2; k.ext([(c - .6, 1.85), (c - .5, 1.85)] + [(c + .5 * cos(a), 1.85 + .42 * sin(a)) for a in np.linspace(pi, 0, 9)] + [(c + .6, 1.85), (c + .6, 2.5), (c - .6, 2.5)], .28, .01, off=1.65)
    k.box(0, 2.5, 1.0, 4.0, .16, 1.75, bev=.03); rail(k, [(-1.9, 2.66, .2), (-1.9, 2.66, 1.8), (1.9, 2.66, 1.8), (1.9, 2.66, .2)], .5, .022, mat=('gun', 0x2a2422)); k.m('gun', 0x2a2422); [k.tube([(-1.8 + i * .2, 2.66, 1.8), (-1.8 + i * .2, 3.16, 1.8)], .012, 4) for i in range(19)]
    door(k, 0, .2, .62, 1.1, 1.75); door(k, 0, 2.8, -.08, .9, 1.35, col=0x2f6f6a); [k.m('stone', 0xb0a088).box(0, -.2, 3.35 - i * .22, 3.0 - i * .2, .13 + i * .13, .5, bev=.02) for i in range(3)]; k.m('gold', 0xd8a030).ball(0, 5.42, -1.4, .16, n=12); k.tube([(0, 5.2, -1.4), (0, 5.95, -1.4)], .03, 6)
    k.m('plaster', w).box(-1.2, 4.6, -2.0, .4, 1.1, .4, bev=.03); k.m('tile', 0xb0552f).box(-1.2, 5.7, -2.0, .55, .1, .55, bev=.02); [(k.m('gun', 0x2a2422).box(x, 1.6, 1.86, .1, .06, .1), k.m('glow', 0xffc060).box(x, 1.42, 1.86, .1, .17, .1, bev=.02)) for x in (-1.8, 1.8)]; k.m('card', 0xffffff, sway=True); [k.card(x, 2.5, 1.86, .9, .9, (3, 2), rx=pi, ry=0) for x in (-1.5, 1.55)]; k.done(group='Hacienda')
def hacienda():
    mansion(); k = Kit('Wall', .9); k.m('plaster', 0xeedcbc).box(0, -.3, 0, 2.6, 1.35, .28, bev=.03); k.m('tile', 0xb0552f); [k.tube([(-1.22 + i * .222, 1.06, -.24), (-1.22 + i * .222, 1.16, 0), (-1.22 + i * .222, 1.06, .24)], .075, 6) for i in range(12)]; k.m('stone', 0x9a8a72).box(0, -.3, 0, 2.62, .55, .36, bev=.03); k.done(group='Hacienda')
    k = Kit('Pillar', .9); k.m('plaster', 0xeedcbc).box(0, -.3, 0, .55, 2.0, .55, bev=.04); k.m('tile', 0xb0552f).lathe([(.52, 0), (.2, .2), (0, .34)], 4, y=1.7); k.m('stone', 0x9a8a72).box(0, -.3, 0, .66, .6, .66, bev=.04); k.m('gun', 0x222222).tube([(0, 1.9, 0), (0, 2.15, 0)], .02, 5); k.m('glow', 0xffc060).ball(0, 2.2, 0, .12, n=10); k.done(group='Hacienda')
    k = Kit('Fountain', 1.); k.m('stone', 0xb8a88c); k.lathe([(1.15, 0), (1.2, .1), (1.12, .2), (1.15, .42), (1.22, .5), (1.05, .5), (1.0, .2), (0, .18)], 28); k.lathe([(.22, .15), (.14, .4), (.12, .8), (.2, .95), (.62, 1.05), (.66, 1.12), (.5, 1.1), (.12, 1.06), (.09, 1.4), (.16, 1.5), (.32, 1.58), (.34, 1.63), (.1, 1.6), (0, 1.8)], 22); k.m('water', 0x6ab8c8).lathe([(1.04, .41), (0, .43)], 26, cap=False).lathe([(.58, 1.11), (0, 1.12)], 20, cap=False); [k.tube([(.62 * cos(a), 1.1, .62 * sin(a)), (.74 * cos(a), .9, .74 * sin(a)), (.78 * cos(a), .42, .78 * sin(a))], .018, 5) for a in np.arange(8) / 8 * tau]; k.done(group='Hacienda')
    k = Kit('Crate', .6); k.m('wood', 0xa07a4c).box(0, 0, 0, .8, .78, .8, bev=.01); [k.box(s * .41, .02 + i * .195, 0, .02, .18, .8, bev=.004) for s in (-1, 1) for i in range(4)]; [k.box(0, .02 + i * .195, s * .41, .8, .18, .02, bev=.004) for s in (-1, 1) for i in range(4)]; k.m('wood', 0x7a5a34); [k.box(sx * .40, 0, sz * .40, .09, .80, .09, bev=.01) for sx in (-1, 1) for sz in (-1, 1)]; [k.box(0, .78, z, .84, .035, .12, bev=.005) for z in (-.33, -.11, .11, .33)]; [k.tube([(-.36, .06, s * .425), (.36, .72, s * .425)], .035, 4) for s in (-1, 1)]; k.done(group='Props')
    k = Kit('Pallet', .4); k.m('wood', 0xa8845a); [k.box(-.78 + i * .26, .11, 0, .2, .03, 1.3, bev=.005) for i in range(7)]; [k.box(0, .0, z, 1.75, .1, .1, bev=.01) for z in (-.58, 0, .58)]; k.done(group='Props')
    k = Kit('Brick', .25, lod=0); k.m('plastic', 0xf2ede0, tint=True).box(0, 0, 0, .36, .15, .24, bev=.022, seg=2); k.m('plastic', 0xb82a2a).box(0, -.001, 0, .366, .153, .035, bev=.0); k.box(0, -.001, 0, .035, .153, .246, bev=0); k.m('gold', 0xe0b040).lathe([(.05, 0), (.05, .004)], 12, y=.151); k.done(group='Props')
    k = Kit('Tarp', 1.4); k.m('wood', 0x6a4a2c); [k.tube([(x, 0, z), (x, 2.3 + .4 * (z == 0), z)], .05, 7) for x in (-1.9, 1.9) for z in (-1.7, 1.7)]; k.tube([(-2.0, 2.75, 0), (2.0, 2.75, 0)], .045, 7); [k.tube([(x, 2.3, -1.7), (x, 2.75, 0), (x, 2.3, 1.7)], .035, 6) for x in (-1.9, 1.9)]
    k.m('flag', 0xffffff, tint=True); U = np.linspace(-1, 1, 11); k.loft([[(u * 2.15, 2.78 - .47 * abs(v) - .07 * (1 - u * u) * (1 - (abs(v) * 2 - 1) ** 2), v * 1.95) for v in np.linspace(-1, 1, 11)] for u in U], cap=False, close=False)
    for i in range(12): x = -2.05 + i * .373; [k.m('flag', 0xffffff if i % 2 else 0xf4e6c8, tint=not i % 2).loft([[(x - .18, 2.31, s * 1.95), (x + .18, 2.31, s * 1.95)], [(x - .16, 2.12, s * 1.99), (x + .16, 2.12, s * 1.99)], [(x - .02, 2.04, s * 2.0), (x + .02, 2.04, s * 2.0)]], cap=False, close=False) for s in (-1, 1)]
    k.done(group='Hacienda'); k = Kit('Flag', .5); k.m('wood', 0x7a5a38).tube([(0, 0, 0), (0, 2.4, 0)], [.035, .025], 6); k.m('gold', 0xd8a030).ball(0, 2.44, 0, .05, n=8); k.m('flag', 0xffffff, tint=True, sway=True).loft([[(.03 + t * .85, 1.75 + .06 * sin(t * 5), .06 * sin(t * 6)), (.03 + t * .85, 2.32 + .05 * sin(t * 5 + .4), .06 * sin(t * 6 + .3))] for t in np.linspace(0, 1, 8)], cap=False, close=False); k.done(group='Hacienda')
    k = Kit('Star', .2, lod=0); k.m('gold', 0xffc030).ext([(cos(a) * r, .22 + sin(a) * r) for i in range(10) for a, r in [(i / 10 * tau + pi / 2, .24 if i % 2 == 0 else .10)]], .07, .015); k.done(group='Props'); k = Kit('Chunk', .3, lod=0); k.m('steel', 0xffffff, tint=True).rock(0, 0, 0, .2, .14, .17, tris=40); k.done(group='Props')
def props():
    k = Kit('Container', 1.3); k.m('paint', 0xffffff, tint=True); 
    for s in (-1, 1): k.loft([[(s * (.86 - .035 * (i // 2 % 2)), y, -2.0 + i // 2 * .143 + (.05 if i % 2 else 0)) for i in range(56)] for y in (.08, 1.7)], cap=False, close=False)
    k.box(0, .05, 0, 1.70, 1.66, 3.92, bev=0); [k.box(x, 0, z, .12, 1.78, .12, bev=.01) for x in (-.86, .86) for z in (-2.0, 2.0)]; [k.box(0, y, z, 1.7, .1, .1, bev=.01) for y in (0, 1.69) for z in (-2., 2.)]; [k.box(x, y, 0, .1, .1, 4.0, bev=.01) for x in (-.86, .86) for y in (0, 1.69)]; [k.box(0, 1.70, -1.8 + i * .3, 1.6, .035, .14, bev=0) for i in range(13)]
    [k.box(s * .41, .1, 1.98, .78, 1.55, .04, bev=.01) for s in (-1, 1)]; k.m('steel', 0xa0a0a0); [k.tube([(x, .1, 2.04), (x, 1.68, 2.04)], .018, 6) for x in (-.6, -.25, .25, .6)]; [k.box(x, .75, 2.06, .16, .03, .03, bev=0) for x in (-.6, -.25, .25, .6)]; k.m('paint', 0xf0ece0).box(.878, 1.15, -1.2, .012, .28, 1.0, bev=0); k.done(group='Puerto')
    k = Kit('Lamp', .8); k.m('gun', 0x24282c).lathe([(.15, 0), (.15, .12), (.07, .2), (.05, .5)], 12).curve([(0, .4, 0), (0, 2.6, 0), (0, 2.85, .15), (0, 2.85, .6)], .038, 7); k.box(0, 2.78, .62, .2, .08, .36, bev=.02); k.m('lamp', 0xffd890).box(0, 2.76, .62, .15, .03, .3, bev=0); k.done(group='Puerto')
    k = Kit('Warehouse', 2.5); k.m('steel', 0xffffff, tint=True).box(0, 0, 0, 7.0, 3.0, 5.0, bev=.0); [k.box(s * 3.52, 0, -2.4 + i * .2, .05, 3.0, .09, bev=0) for s in (-1, 1) for i in range(25)]; [k.box(-3.4 + i * .2, 0, s * 2.52, .09, 3.0, .05, bev=0) for s in (-1, 1) for i in range(35)]; k.m('rust', 0x7a5a4a); k.ext([(-2.75, 3.0), (2.75, 3.0), (0, 4.2)], 7.3, 0, 'zy'); [k.tube([(-3.6 + i * .3, 3.04, s * 2.75), (-3.6 + i * .3, 4.25, 0)], .035, 4) for s in (-1, 1) for i in range(25)]; k.m('steel', 0x55585c).box(0, 0, 2.55, 2.6, 2.4, .08, bev=.01); [k.box(0, .1 + i * .19, 2.61, 2.5, .1, .03, bev=0) for i in range(12)]; [window(k, x, 1.6, 2.56, .8, .6) for x in (-2.5, 2.5)]; k.m('glow', 0xffd890).box(0, 2.62, 2.75, .5, .1, .2); k.done(group='Puerto')
    k = Kit('Crane', 3.); c = ('steel', 0xd8a020); [truss(k, (x, 0, z), (x * .8, 7.4, z * .6), .28, 9, .04, c) for x in (-2.2, 2.2) for z in (-1.4, 1.4)]; [truss(k, (-1.8, y, z), (1.8, y, z), .24, 6, .035, c) for y in (4.0, 7.4) for z in (-.9, .9)]; [truss(k, (x, 7.7, -4.0), (x, 7.7, 9.5), .4, 18, .04, c) for x in (-.7, .7)]; k.m('mil', 0xd8a020).box(0, 7.9, -2.2, 2.4, 1.1, 2.4, bev=.05); k.m('glass', 0x101820).box(0, 6.6, 2.0, 1.0, .9, 1.0, bev=.04); k.m('mil', 0x8a2a20).box(0, 7.4, 4.8, 1.7, .3, 1.0, bev=.03); k.m('gun', 0x222222); [k.tube([(x, 7.4, 4.8 + z), (x, 4.6, 4.8 + z)], .02, 4) for x in (-.5, .5) for z in (-.3, .3)]; k.m('mil', 0xd8a020).box(0, 4.4, 4.8, 1.8, .2, 1.0, bev=.02)
    [k.box(x, 0, 0, .5, .35, 3.4, bev=.05) for x in (-2.2, 2.2)]; truss(k, (0, 7.9, -.4), (0, 10.2, -.4), .4, 4, .04, c); [k.tube([(0, 10.2, -.4), (0, 8.0, z)], .03, 5) for z in (-3.9, 5.0, 9.2)]; k.m('glow', 0xff3020).ball(0, 10.35, -.4, .12, n=8); k.done(group='Puerto')
    k = Kit('Ship', 4.); H = lambda w, y0, y1: [(0, y0), (w * .7, y0), (w, y0 + .6), (w * 1.02, y1), (0, y1 + .01)]; k.m('mil', 0x7a2420); body(k, [(-11, H(1.6, -1, .7)), (-10, H(2.5, -1.2, .7)), (7, H(2.7, -1.2, .7)), (10.5, H(1.4, -1.0, 1.0)), (12.5, H(.1, -.4, 1.3))], bev=0); k.m('mil', 0x20303e); body(k, [(-11, H(1.65, .7, 2.6)), (-10, H(2.6, .7, 2.6)), (7, H(2.8, .7, 2.6)), (10.5, H(1.6, .9, 3.0)), (12.8, H(.12, 1.2, 3.4))], bev=0); k.m('mil', 0x6a5a4a).box(0, 2.55, -1.5, 5.0, .08, 16.5)
    g = random.Random(3); [k.m('paint', g.choice([0xb8442e, 0x2c7a74, 0xd9a032, 0x5f6b72, 0x3a5a9a, 0x99375c]), var=.1).box(-1.75 + ix * 1.18, 2.65 + iy * 1.12, iz * 2.75 - 4.6, 1.12, 1.08, 2.6, bev=.02) for ix in range(4) for iz in range(5) for iy in range(g.randint(1, 3))]; k.m('plaster', 0xeae6da).box(0, 2.6, -8.6, 4.4, 3.4, 2.4, bev=.06).box(0, 6.0, -8.4, 5.2, .9, 1.8, bev=.06); k.m('glow', 0xffd890); [k.box(-1.8 + i * .6, 3.2 + j * 1.0, -7.38, .3, .3, .02, bev=0) for i in range(7) for j in range(3)]; k.m('glass', 0x102030).box(0, 6.25, -7.5, 4.9, .4, .05); k.m('mil', 0x7a2420).lathe([(.55, 0), (.5, 1.6), (.4, 1.6)], 18, y=6.0, z=-9.6); k.m('gun', 0x222222).tube([(0, 6.9, -8.2), (0, 8.8, -8.2)], .06, 6); k.done(group='Puerto')
    barrelprop('Barrel', 0x3a5a7a); barrelprop('BarrelToxic', 0xe0b818, True)
def barrelprop(n, c, tox=False):
    k = Kit(n, .5); k.m('paint', c).lathe([(.27, 0), (.29, .02), (.28, .05), (.28, .27), (.30, .30), (.28, .33), (.28, .55), (.30, .58), (.28, .61), (.28, .84), (.29, .87), (.27, .89), (.26, .86), (0, .86)], 20); k.m('steel', 0x777777).cyl(.13, .86, 0, .035, h=.02, n=8)
    if tox: k.m('plastic', 0x111111); [k.box(.284 * cos(a), .42, .284 * sin(a), .10, .10, .10, bev=.02) for a in (0, 2.1, 4.2)]; k.m('glow', 0x60ff30).lathe([(.15, .862), (.1, .875), (0, .88)], 12, cap=False)
    k.done(group='Props')
if __name__ == '__main__':
    import preview; OUT.clear(); [globals()[f]() for f in sys.argv[1].split(',')]; preview.sheet(list(OUT), sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), spp=20)
