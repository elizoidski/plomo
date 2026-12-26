"""Everybody: one skeleton, many outfits, hats and weapons, and the shared animations."""
from lib import *
V3 = lambda *a: np.array(a, 'd')
BONES = ['hips', 'chest', 'head', 'uaR', 'faR', 'haR', 'uaL', 'faL', 'haL', 'thR', 'shR', 'foR', 'thL', 'shL', 'foL', 'prop', 'prop2']
BI = {b: i for i, b in enumerate(BONES)}
# Rest pose. x is negative on the character's right.
J = dict(hips=V3(0, .665, 0), chest=V3(0, .80, -.005), head=V3(0, 1.085, .0), uaR=V3(-.143, 1.022, -.005), faR=V3(-.196, .815, -.012), haR=V3(-.222, .632, .018), thR=V3(-.070, .655, 0), shR=V3(-.077, .36, .008), foR=V3(-.080, .068, -.012))
for b in ('ua', 'fa', 'ha', 'th', 'sh', 'fo'): J[b + 'L'] = J[b + 'R'] * V3(-1, 1, 1)
END = dict(hips=V3(0, .78, 0), chest=V3(0, 1.05, 0), head=V3(0, 1.28, .01), uaR=J['faR'], faR=J['haR'], haR=J['haR'] + V3(-.008, -.085, .015), thR=J['shR'], shR=J['foR'], foR=J['foR'] + V3(0, -.03, .11))
for b in ('ua', 'fa', 'ha', 'th', 'sh', 'fo'): END[b + 'L'] = END[b + 'R'] * V3(-1, 1, 1)
PAR = dict(hips=None, chest='hips', head='chest', uaR='chest', faR='uaR', haR='faR', uaL='chest', faL='uaL', haL='faL', thR='hips', shR='thR', foR='shR', thL='hips', shL='thL', foL='shL')

def wt(*bones, soft=.016):
    def f(p):
        p = np.asarray(p); d = []
        for b in bones:
            a, e = J[b], END[b]; t = np.clip(np.dot(p - a, e - a) / np.dot(e - a, e - a), 0, 1); d.append(np.linalg.norm(p - a - (e - a) * t))
        o = np.argsort(d)[:2]; w = np.exp(-(np.array(d)[o] - d[o[0]]) / soft); w /= w.sum(); r = [(BI[bones[i]], x) for i, x in zip(o, w)]; return r if len(r) > 1 else r + [(0, 0)]
    return f
def rigid(b): return lambda p: [(BI[b], 1.), (0, 0.)]
class P(Kit):
    """Kit that also remembers which bone moves each point."""
    wf = staticmethod(rigid('hips'))
    def w(s, *b, **k): s.wf = rigid(b[0]) if len(b) == 1 else wt(*b, **k); return s
    def add(s, V, F, uv=None, col=None, mats=None, w=None, xf=True):
        V = np.asarray(V, 'd').reshape(-1, 3); M = np.array(s.stack[-1]); Q = V @ M[:3, :3].T + M[:3, 3]
        if np.linalg.det(M[:3, :3]) < 0: F = [f[::-1] for f in F]
        return Kit.add(s, Q, F, uv, col, mats, [s.wf(p) for p in Q], xf=False)
    def limb(s, pts, rad, n=12, k=5, wr=.06, fq=26, flat=1., cap=True):
        """Sleeve or trouser leg with cloth folds that bunch where it bends."""
        P0 = [Vector(p) for p in pts]; O, R0 = [], []
        for i in range(len(P0) - 1):
            a, b, c, d = P0[max(i - 1, 0)], P0[i], P0[i + 1], P0[min(i + 2, len(P0) - 1)]
            for j in range(k): t = j / k; O.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)); R0.append(rad[i] + (rad[i + 1] - rad[i]) * t)
        O.append(P0[-1]); R0.append(rad[-1]); V = []; F = []; m = len(O); sd = Vector((1, 0, 0))
        for i, p in enumerate(O):
            t = (O[min(i + 1, m - 1)] - O[max(i - 1, 0)]).normalized(); u = t.cross(sd).normalized(); x = u.cross(t).normalized()
            for j in range(n):
                a = j / n * tau; r = R0[i]; q = p + x * cos(a) * r + u * sin(a) * r * flat
                f = mnoise.noise(Vector((q.x * fq * .6, q.y * fq * 1.7, q.z * fq * .6 + s.rng.random() * .0)) + Vector((len(s.V) * 3.1, 0, 0))); V.append(p + (q - p) * (1 + wr * 2.2 * f * (0 if i in (0, m - 1) else 1)))
        for i in range(m - 1): F += [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for j in range(n)]
        if cap: F += [list(range(n))[::-1], [(m - 1) * n + j for j in range(n)]]
        b = bmesh.new(); vs = [b.verts.new(p) for p in V]
        for f in F: b.faces.new([vs[i] for i in f])
        return s.bm(b)
    def rings(s, R0, n=20, wr=0, fq=16, cap=True, pw=2.35):
        """Torso-like shape from (y, half width, half depth, z centre)."""
        V = []; F = []
        for y, rx, rz, zc in R0:
            for j in range(n):
                a = j / n * tau; c, d = cos(a), sin(a); e = 2 / pw; x = math.copysign(abs(c) ** e, c) * rx; z = math.copysign(abs(d) ** e, d) * rz + zc
                f = 1 + wr * 2 * mnoise.noise(Vector((x * fq, y * fq * 1.6, z * fq))); V.append((x * f, y, z * f))
        m = len(R0)
        for i in range(m - 1): F += [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for j in range(n)]
        if cap: F += [list(range(n))[::-1], [(m - 1) * n + j for j in range(n)]]
        b = bmesh.new(); vs = [b.verts.new(p) for p in V]
        for f in F: b.faces.new([vs[i] for i in f])
        return s.bm(b)

SKIN = [0xc08a63, 0xa8704a, 0x8a5636, 0xd0a07c]
TORSO = [(.625, .112, .086, -.002), (.66, .121, .092, -.002), (.71, .118, .090, 0), (.77, .112, .086, .004), (.83, .118, .091, .006), (.90, .130, .100, .006), (.96, .138, .102, .002), (1.01, .138, .092, -.004), (1.045, .112, .074, -.008), (1.07, .066, .055, -.006)]
def fat(R0, k, z=0): return [(y, a + k, b + k, c + z) for y, a, b, c in R0]

def face(k, skin, hair=None, beard=None, brow=0x1e1510, eyes=True, seed=0, vox=.0085):
    """Sculpted head: skull, jaw, brow, nose, ears, eyes and hair."""
    k.w('head'); k.m('skin', skin); y = 1.165
    def shade(p, n):
        c = lin(skin) * (1 + .10 * mnoise.noise(Vector(p) * 40)); x = abs(p[0]); q = p[1] - y
        if x < .026 and -.063 < q < -.049 and p[2] > .06: return lin(0x8a4a3a) * .9
        if .012 < x < .044 and .000 < q < .022 and p[2] > .04: c = c * .72
        if beard and p[2] > .0 and q < -.026 and not (x < .024 and q > -.062 and p[2] > .078): return lin(beard) * .6 + c * .3
        if hair and (q > .062 or (p[2] < -.012 and q > -.028)) : return lin(hair)
        return c
    k.blob([(0, y + .020, -.008, .076, .083, .087), (0, y - .030, .022, .055, .062, .062), (0, y - .066, .044, .030, .022, .030), (-.034, y - .022, .046, .026, .024, .026), (.034, y - .022, .046, .026, .024, .026), (0, y + .034, .060, .050, .014, .022), (0, y - .006, .083, .0115, .028, .017), (0, y - .020, .090, .017, .011, .014), (0, y - .053, .072, .024, .013, .014), (-.077, y - .002, -.006, .010, .024, .016), (.077, y - .002, -.006, .010, .024, .016), (0, y - .075, -.012, .046, .05, .046)], vox, 3, 1500, paint=shade)
    k.w('head', 'chest').m('skin', skin).cyl(0, 1.045, -.006, .050, .046, .10, 14, bev=0); k.w('head')
    for s in (-1, 1):
        if eyes: k.m('plastic', 0xe9e2d6).ball(s * .0285, y + .010, .0665, .0125, .0095, .010, 10); k.m('glass', 0x1a0f0a).ball(s * .0285, y + .010, .0755, .0058, .0062, .0035, 8)
        k.m('hair', brow).tube([(s * .012, y + .028, .083), (s * .030, y + .034, .079), (s * .047, y + .027, .064)], [.0045, .006, .003], 5)
    if hair:
        k.m('hair', hair).blob([(0, y + .044, -.018, .083, .072, .086), (0, y + .0, -.050, .074, .055, .045)], .014, 2, 420, disp=lambda p, n: .010 * mnoise.noise(Vector(p) * 60) - .004 - (.05 if p[2] > .055 and p[1] < y + .05 else 0))
    return k
def hands(k, col, mat='skin'):
    k.m(mat, col)
    for s, b in ((-1, 'haR'), (1, 'haL')):
        k.w(b); h = J[b]
        k.ball(h[0] + s * .003, h[1] - .030, h[2] + .006, .015, .034, .025, 8)
        for i in range(4): k.tube([(h[0] - s * .002, h[1] - .052, h[2] + .024 - i * .0125), (h[0] - s * .009, h[1] - .078, h[2] + .026 - i * .0125), (h[0] - s * .024, h[1] - .086, h[2] + .025 - i * .012)], [.0085, .008, .006], 6)
        k.tube([(h[0] - s * .008, h[1] - .018, h[2] + .026), (h[0] - s * .024, h[1] - .045, h[2] + .038)], [.010, .0075], 6)
def boots(k, col=0x1c1815, tall=.17, mat='leather', sole=0x0f0e0d):
    for s, a, b in ((-1, 'foR', 'shR'), (1, 'foL', 'shL')):
        x = J[a][0]; k.w(a); k.m(mat, col).blob([(x, .040, .012, .036, .036, .062), (x + s * .003, .030, .075, .039, .026, .046), (x, .075, -.018, .038, .05, .042)], .0105, 3, 420)
        k.m('rubber', sole).ext([(x + s * u, v) for u, v in [(-.034, -.062), (.034, -.062), (.038, 0), (.046, .075), (.03, .122), (-.012, .124), (-.036, .08), (-.034, 0)]], .02, .004, 'xz', .010)
        if tall > .1: k.w(a, b).m(mat, col).limb([(x, .065, -.014), (x, .11, -.010), (x, tall, -.004)], [.043, .045, .050], 12, 3, .03)
def legs(k, col, mat='denim', tint=False, r=1., short=False, boot_in=True):
    k.m(mat, col, tint=tint)
    for s, t, h in ((-1, 'thR', 'shR'), (1, 'thL', 'shL')):
        k.w('hips', t, h); a, b, c = J[t], J[h], J['foR' if s < 0 else 'foL']
        if short: k.limb([(a[0] * .92, .665, 0), (a[0], .52, .006), (b[0], .40, .008)], [.083 * r, .080 * r, .078 * r], 14, 5, .07); k.m('skin', SKIN[0]).limb([(b[0], .46, .008), (b[0], .36, .012), (b[0], .24, -.012), (c[0], .07, -.012)], [.052, .043, .046, .032], 12, 4, .0); k.m(mat, col, tint=tint)
        else: k.limb([(a[0] * .92, .67, 0), (a[0], .53, .006), (b[0], .37, .010), (b[0], .25, -.004), (c[0], .10, -.010)], [.082 * r, .076 * r, .060 * r, .057 * r, .053 * r], 14, 5, .075)
def sleeves(k, col, mat='fabric', tint=False, r=1., short=False, skin=None):
    for u, f, h in (('uaR', 'faR', 'haR'), ('uaL', 'faL', 'haL')):
        s = -1 if u == 'uaR' else 1; a, b, c = J[u], J[f], J[h]; k.w('chest', u, f, h)
        if short:
            k.m('skin', skin).limb([a + (b - a) * .4, b, b + (c - b) * .4, c], [.041, .037, .037, .024], 10, 4, .0); k.m(mat, col, tint=tint).limb([a + V3(-s * .035, .012, 0), a + V3(s * .006, -.03, 0), a + (b - a) * .62], [.052, .057 * r, .053 * r], 12, 4, .05)
        else: k.m(mat, col, tint=tint).limb([a + V3(-s * .035, .012, 0), a + V3(s * .006, -.035, 0), b, b + (c - b) * .5, c + (b - c) * .06], [.052, .056 * r, .046 * r, .042 * r, .034 * r], 12, 5, .075)
def shirt(k, col, mat='fabric', tint=False, g=.004, collar=True, open_=None, wr=.022, long=0):
    R0 = fat(TORSO, g)
    if long: y, a, b, c = R0[0]; R0 = [(y - long, a + .012, b + .012, c)] + R0
    k.w('hips', 'chest', soft=.03).m(mat, col, tint=tint).rings(R0, 22, wr)
    k.w('chest')
    if collar: k.lathe([(.060, 1.062), (.070, 1.086), (.064, 1.092), (.052, 1.070)], 16, cap=False, z=-.004)
    if open_: k.m('skin', open_).solid([(-.028, 1.07, .055), (.028, 1.07, .055), (0, .985, .104), (-.028, 1.07, .035), (.028, 1.07, .035), (0, .985, .08)], [(0, 1, 2), (5, 4, 3), (0, 2, 5, 3), (1, 4, 5, 2), (0, 3, 4, 1)])
def belt(k, col=0x15110e, buckle=0xb08d3c, gear=True, y=.665):
    k.w('hips').m('leather', col).rings([(y - .016, .134, .104, -.002), (y + .016, .134, .104, -.002)], 22); k.m('brass', buckle).box(0, y - .015, .101, .036, .03, .008, bev=.004)
    if gear:
        k.m('leather', 0x141210).box(-.128, y - .10, .0, .034, .115, .055, bev=.008); k.m('gun', 0x1a1a1c).box(-.134, y - .002, -.006, .02, .045, .03, bev=.004)
        for x, z, w in ((.10, .062, .034), (.125, .0, .036), (.085, -.085, .05), (-.07, -.09, .045)): k.m('leather', 0x17140f).box(x, y - .035, z, w, .055, .032, bev=.007)
def vest(k, col=0x23262b, mat='fabric', pouches=True, text=None, g=.0, tint=False, plate=True):
    k.w('chest').m(mat, col, tint=tint)
    k.rings([(.755, .124 + g, .101 + g, .004), (.80, .130 + g, .110 + g, .006), (.90, .138 + g, .118 + g, .006), (.965, .138 + g, .116 + g, .004)], 22, .008)
    for s in (-1, 1): k.tube([(s * .075, .955, .112), (s * .078, 1.045, .062), (s * .076, 1.058, 0), (s * .075, 1.04, -.062), (s * .072, .955, -.108)], .021, 6, flat=.5)
    if plate: k.solid([(x * .095, y0, z) for x, y0, z in [(-1, .79, .108), (1, .79, .108), (1, .95, .112), (.68, 1.0, .10), (-.68, 1.0, .10), (-1, .95, .112), (-1, .79, .134), (1, .79, .134), (1, .95, .136), (.68, 1.0, .122), (-.68, 1.0, .122), (-1, .95, .136)]], [(0, 1, 2, 3, 4, 5), (11, 10, 9, 8, 7, 6)] + [(i, (i + 1) % 6, 6 + (i + 1) % 6, 6 + i) for i in range(6)], .01, 2)
    if pouches:
        for x in (-.066, 0, .066): k.box(x, .765, .138, .052, .085, .034, bev=.008); k.box(x, .835, .142, .054, .022, .036, bev=.006)
        k.box(.112, .80, .085, .05, .07, .05, bev=.01).box(-.07, .90, .134, .07, .045, .024, bev=.006); k.m('plastic', 0x111111).box(-.085, .93, .13, .028, .07, .026, bev=.004).tube([(-.092, .99, .125), (-.092, 1.12, .10)], .003, 4)
    if text: k.m('plastic', text).box(0, .90, .130, .11, .032, .006, bev=.001).box(0, .90, -.122, .16, .04, .006, bev=.001)

def human(name, skin=0, top=('fabric', 0x1d2745), pants=('fabric', 0x161c30), boot=0x15120f, hair=0x17110d, beard=None, short=False, shorts=False, tint=False, extra=None, belt_=True, glove=None, head=True, sr=1., lr=1., g=.004, long=0, open_=False, group='People', collar=True, lod=.24):
    k = P(name, ao=.5, ground=False, lod=lod, sharp=50); sk = SKIN[skin]
    legs(k, pants[1], pants[0], r=lr, short=shorts); boots(k, boot)
    shirt(k, top[1], top[0], tint, g=g, open_=sk if open_ else None, long=long, collar=collar); sleeves(k, top[1], top[0], tint, sr, short, sk); hands(k, glove or sk, 'leather' if glove else 'skin')
    if belt_: belt(k, gear=belt_ != 'plain')
    if head: face(k, sk, hair, beard)
    if extra: extra(k)
    return k.done(skin=True, group=group)

# ---------------- outfits ----------------
def chain(k): k.w('chest').m('gold', 0xe0a83a).tube([(.058 * sin(a), 1.055 - .055 * (1 + cos(a)) + (.0 if cos(a) > 0 else 0), .058 + .042 * (1 + cos(a)) / 2 + (.012 if cos(a) > 0 else 0)) if cos(a) > -.6 else (.058 * sin(a), 1.062, .02) for a in np.linspace(-pi, pi, 25)[:-1]], .0055, 5, close=True)
def rig(k):
    k.w('chest').m('leather', 0x3a2a1a)
    for s in (-1, 1): k.tube([(s * .08, .80, .108), (s * .085, .95, .116), (s * .078, 1.05, .058), (s * .06, 1.05, -.055), (s * -.05, .85, -.106)], .013, 6, flat=.5)
    k.m('fabric', 0x57503a).box(0, .775, .118, .2, .05, .02, bev=.006)
    for x in (-.075, -.025, .025, .075): k.box(x, .79, .124, .043, .088, .03, bev=.006); k.m('gun', 0x202022).box(x, .87, .125, .03, .022, .02, bev=.003); k.m('fabric', 0x57503a)
def tattoos(k): chain(k); k.w('chest').m('leather', 0x2b2018).tube([(-.12, 1.0, .03), (-.02, .9, .108), (.09, .77, .1)], .011, 6, flat=.5); k.box(.115, .73, .05, .05, .09, .05, bev=.01)
def suit(k, col=0xf2ede0, tie=0x8a1020, lap=0xe6dfce):
    k.w('chest').m('cloth', 0x1a1a1f if tie else 0x8a1020).solid([(-.04, 1.065, .062), (.04, 1.065, .062), (0, .86, .113), (-.04, 1.065, .03), (.04, 1.065, .03), (0, .86, .06)], [(0, 1, 2), (5, 4, 3), (0, 2, 5, 3), (1, 4, 5, 2), (0, 3, 4, 1)]); k.m('cloth', tie).solid([(-.010, 1.05, .072), (.010, 1.05, .072), (.017, .89, .119), (0, .865, .121), (-.017, .89, .119), (-.010, 1.05, .055), (.010, 1.05, .055), (.017, .89, .10), (0, .865, .10), (-.017, .89, .10)], [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5)] + [(i, (i + 1) % 5, 5 + (i + 1) % 5, 5 + i) for i in range(5)])
    k.m('fabric', lap)
    for s in (-1, 1): k.solid([(s * x, y, z) for x, y, z in [(.034, 1.075, .062), (.070, 1.055, .062), (.078, .975, .108), (.052, .965, .120), (.004, .855, .124), (.03, 1.07, .045), (.066, 1.05, .045), (.075, .97, .095), (.05, .96, .10), (.004, .855, .10)]], [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5)] + [(i, (i + 1) % 5, 5 + (i + 1) % 5, 5 + i) for i in range(5)], .003)
    k.w('hips', 'chest').m('plastic', 0x1a1410).cyl(.006, .80, .108, .007, h=.006, ax='z', n=8).cyl(.006, .74, .106, .007, h=.006, ax='z', n=8)
def pads(k, c=0x1b1d20):
    for s, a, b in ((-1, 'shR', 'faR'), (1, 'shL', 'faL')): k.w(a).m('plastic', c).ball(J[a][0], .365, .052, .044, .055, .026, 10); k.w(b); e = J[b]; k.ball(e[0] + s * .006, e[1], e[2] - .034, .034, .042, .022, 10)
def goggles(k, c=0xd07a20, strap=0x15171a): k.w('head').m('rubber', strap).lathe([(.084, -.012), (.088, 0), (.084, .012)], 18, cap=False, y=1.178, z=.0); k.box(0, 1.152, .078, .118, .045, .024, bev=.010, seg=2); k.m('glass', c).box(0, 1.157, .088, .102, .034, .018, bev=.009, seg=2)
def mask(k, c=0x15161a, holes=True):
    k.w('head').m('knit', c).blob([(0, 1.185, -.008, .082, .089, .092), (0, 1.137, .020, .062, .062, .066), (0, 1.105, .036, .040, .030, .042), (0, 1.157, .085, .015, .02, .012), (0, 1.09, -.01, .055, .05, .052)], .012, 2, 700)
    if holes: k.m('skin', SKIN[0]).box(0, 1.160, .066, .088, .026, .022, bev=.009, seg=2); [k.m('glass', 0x120b08).ball(s * .0285, 1.174, .089, .008, .007, .004, 8) for s in (-1, 1)]
def gasmask(k, c=0x1d1f1c, lens=0x4a5a50):
    k.w('head').m('rubber', c).blob([(0, 1.150, .045, .066, .078, .050), (0, 1.118, .085, .030, .030, .030)], .011, 2, 500); [k.m('glass', lens).cyl(s * .031, 1.176, .082, .021, h=.014, ax='z', n=14) for s in (-1, 1)]; k.m('plastic', 0x2f332b).cyl(0, 1.112, .102, .021, h=.026, ax='z', n=14)
    for s in (-1, 1): k.cyl(s * .030, 1.105, .083, .017, h=.028, ax='z', n=12)
def parka(k, c, fur=0xcfc6b2):
    k.w('chest').m('fabric', c).lathe([(.072, 1.04), (.098, 1.075), (.092, 1.11), (.075, 1.09)], 18, cap=False, z=-.018); k.m('fur', fur).lathe([(.092, 1.09), (.107, 1.108), (.092, 1.124), (.080, 1.108)], 18, cap=False, z=-.018); k.w('hips', 'chest').m('plastic', 0x33363a).box(0, .68, .100, .009, .36, .012, bev=.001)
    k.w('chest').m('fabric', c); [k.box(s * .062, .92, .10, .055, .05, .02, bev=.008) for s in (-1, 1)]; k.w('hips'); [k.box(s * .066, .655, .09, .06, .06, .02, bev=.008) for s in (-1, 1)]
def backpack(k, c=0x4b5236, big=1.):
    k.w('chest').m('fabric', c).blob([(0, .89, -.165, .10 * big, .125 * big, .060), (0, .80, -.17, .09 * big, .06, .055), (0, .99, -.15, .085 * big, .045, .055)], .018, 2, 420); k.m('leather', 0x2a231b); [k.tube([(s * .072, .99, -.11), (s * .078, 1.05, 0), (s * .078, .95, .108), (s * .10, .80, .05), (s * .09, .80, -.11)], .011, 5, flat=.5) for s in (-1, 1)]; k.box(0, .845, -.232 * (.5 + big / 2), .09, .06, .03, bev=.01)
def skullpaint(k):
    k.w('head'); y = 1.165; k.m('bone', 0xf1ecdf).blob([(0, y + .010, .014, .072, .078, .074), (0, y - .045, .038, .046, .036, .046), (-.036, y - .018, .050, .026, .02, .026), (.036, y - .018, .050, .026, .02, .026)], .011, 2, 500); [k.m('plastic', 0x0c0a0b).cyl(s * .031, y + .008, .074, .021, .019, .012, 14, ax='z') for s in (-1, 1)]; [k.m('glow', 0xff7a1a).ball(s * .031, y + .008, .086, .006, .006, .004, 8) for s in (-1, 1)]
    k.m('plastic', 0x0c0a0b).solid([(-.010, y - .030, .096), (.010, y - .030, .096), (0, y - .008, .096), (-.010, y - .030, .08), (.010, y - .030, .08), (0, y - .008, .08)], [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)]); k.box(0, y - .058, .084, .062, .004, .008, bev=0)
    for i in range(7): k.box(-.027 + i * .009, y - .064, .085, .002, .015, .007, bev=0)
    for i in range(10): a = i / 10 * tau; [k.m('plastic', [0xe2307a, 0xf0a020][i % 2]).ball(s * .031 + cos(a) * .026, y + .008 + sin(a) * .026, .079, .0055, .0055, .004, 6) for s in (-1, 1)]

def everyone():
    h = human
    h('CrewA', 0, ('fabric', 0xffffff), ('denim', 0x2d3f5e), 0x4a2f1c, tint=True, extra=rig, belt_='plain', open_=True, beard=0x1a120d, sr=1.05)
    h('CrewB', 1, ('fabric', 0xffffff), ('denim', 0x23262c), 0x1b1815, tint=True, extra=lambda k: (rig(k), chain(k)), belt_='plain', lr=1.12, sr=1.1, hair=0x0f0c0a)
    h('CrewC', 2, ('cloth', 0xffffff), ('fabric', 0x4e5138), 0x2b2119, tint=True, short=True, extra=tattoos, belt_='plain', lr=1.12, collar=False, open_=True, hair=0x0d0a08, beard=0x0f0b09)
    h('Patron', 0, ('fabric', 0xf1ece0), ('fabric', 0xeae4d6), 0x4a2212, extra=lambda k: (suit(k), chain(k)), belt_=False, g=.010, long=.05, sr=1.06, lr=1.06, collar=False, hair=0x2a2522, beard=None)
    h('Cop', 3, ('fabric', 0x24325c), ('fabric', 0x1a2340), 0x0f0f10, extra=lambda k: (vest(k, 0x10131a, pouches=False, text=0xe8e8e0, plate=False), k.w('chest').m('gold', 0xe2b23c).ext([(.055 + cos(a) * r, .945 + sin(a) * r) for a, r in [(i / 10 * tau + pi / 2, .018 if i % 2 == 0 else .009) for i in range(10)]], .008, .001, off=.128)), hair=0x2a1c12)
    h('Swat', 0, ('fabric', 0x23272d), ('fabric', 0x1c2025), 0x0c0c0d, glove=0x111214, extra=lambda k: (vest(k, 0x14171b, g=.006, text=0xf0f0ea), pads(k), mask(k), k.w('thR').m('fabric', 0x14171b).box(-.155, .47, .0, .04, .13, .07, bev=.01)), sr=1.12, lr=1.12, hair=None, g=.010)
    h('Agent', 3, ('cloth', 0xd8443a), ('fabric', 0xcdb98c), 0xe8e2d4, short=True, shorts=True, belt_=False, long=.055, g=.010, open_=True, extra=lambda k: (flowers(k), k.w('chest').m('leather', 0x241a12).tube([(-.10, 1.0, .06), (.0, .90, .118), (.11, .74, .09)], .007, 5), k.w('hips').m('plastic', 0x1a1a1c).box(.0, .80, .120, .075, .055, .045, bev=.008), k.m('chrome', 0x777777).cyl(0, .827, .142, .02, h=.03, ax='z', n=14)), hair=0x7a5a30)
    h('Medic', 0, ('fabric', 0xe9e7df), ('fabric', 0xa81c26), 0x1a1a1a, extra=lambda k: (vest(k, 0xc02530, pouches=True, plate=False), k.w('chest').m('plastic', 0xf6f6f2).box(0, .895, .125, .09, .028, .010, bev=.001).box(0, .864, .125, .028, .09, .010, bev=.001), backpack(k, 0xb81e2b, 1.15), k.m('plastic', 0xf6f6f2).box(0, .87, -.262, .09, .028, .01, bev=.001).box(0, .84, -.262, .028, .09, .01, bev=.001)))
    h('Rival', 1, ('cloth', 0xb41c6a), ('cloth', 0x1b1620), 0xe9e6de, extra=lambda k: (chain(k), [k.w('chest', a, b).m('plastic', 0xf3c23a).tube([J[a] + V3(s * .052, .0, 0), J[b] + V3(s * .046, 0, 0)], .007, 4) for s, a, b in ((-1, 'uaR', 'faR'), (1, 'uaL', 'faL'))], k.w('hips', 'chest').m('plastic', 0xf3c23a).box(0, .66, .098, .012, .38, .012, bev=.001)), belt_=False, open_=True, sr=1.15, lr=1.15, hair=0x100c0a, beard=0x120d0a)
    # Troops of the ten new places.
    h('Alpine', 0, ('camo', 0xe9eef0), ('camo', 0xdfe6ea), 0x2a2d30, glove=0x22262b, g=.018, sr=1.25, lr=1.25, long=.05, extra=lambda k: (parka(k, 0xe4eaee), mask(k, 0x2b3a4a), goggles(k, 0xe07a1c), backpack(k, 0x55626a)), hair=None, collar=False)
    h('Ranger', 0, ('fabric', 0x6c7048), ('rubber', 0x3a4230), 0x23281e, lr=1.22, extra=lambda k: (vest(k, 0x4a5434, plate=False), k.w('hips', 'chest').m('rubber', 0x3a4230).rings([(.62, .130, .102, 0), (.74, .128, .101, .002), (.82, .127, .103, .004)], 22, .015), [k.w('chest').tube([(s * .07, .82, .105), (s * .07, 1.05, .05), (s * .06, 1.04, -.06), (s * .05, .82, -.1)], .011, 5, flat=.5) for s in (-1, 1)]), beard=0x3a2a1a, hair=0x3a2a1a, belt_=False)
    h('Hazmat', 0, ('plastic', 0xe6b31c), ('plastic', 0xdda918), 0x20221f, glove=0x1f5a35, g=.022, sr=1.35, lr=1.35, long=.03, extra=lambda k: (k.w('head', 'chest').m('plastic', 0xe6b31c).blob([(0, 1.19, -.014, .096, .102, .100), (0, 1.09, -.012, .088, .07, .076)], .015, 3, 600), gasmask(k), k.w('chest').m('steel', 0xc9ccc8).cyl(-.052, .80, -.165, .045, h=.21, n=14).cyl(.052, .80, -.165, .045, h=.21, n=14), k.m('rubber', 0x222222).curve([(.052, 1.01, -.165), (.13, 1.08, -.06), (.06, 1.09, .09), (.03, 1.11, .10)], .011, 7), k.m('plastic', 0x141414).ext([(cos(a) * .035, .90 + sin(a) * .035) for a in np.linspace(0, tau, 13)[:-1]], .006, 0, off=.126)), hair=None, belt_=False, collar=False)
    h('Raider', 3, ('leather', 0x6a4526), ('fabric', 0xa58a5c), 0x3a2414, open_=True, beard=0x5a3a20, hair=0x5a3a20, extra=lambda k: (backpack(k, 0x7a6238), k.w('chest').m('leather', 0x2b1c10).tube([(-.12, 1.0, .05), (0, .88, .115), (.12, .74, .09)], .012, 5, flat=.5), k.w('hips').m('steel', 0x9a9a92).lathe([(.028, -.006), (.036, 0), (.028, .006)], 14, cap=False, x=.13, y=.62, z=.02, ax='x')), glove=0x4a3020)
    h('Coast', 3, ('fabric', 0x2b4a72), ('fabric', 0x22395a), 0x15161a, hair=0x8a6a3a, extra=lambda k: (vest(k, 0xf0611a, 'fabric', plate=False, pouches=False, g=.012), k.w('chest').m('plastic', 0xd9dde0).box(0, .86, .130, .23, .018, .012, bev=.002).box(0, .80, .128, .23, .018, .012, bev=.002).box(0, .86, -.125, .23, .018, .012, bev=.002)))
    h('Riot', 0, ('fabric', 0x15181d), ('fabric', 0x13161a), 0x0b0b0c, glove=0x0d0e10, sr=1.25, lr=1.2, g=.014, hair=None, extra=lambda k: (vest(k, 0x0e1013, g=.012, text=0xf2f2ea, pouches=False), pads(k, 0x0c0d0f), mask(k, 0x0e0f12), [k.w(a).m('plastic', 0x0e1013).ball(s * .160, 1.03, -.005, .062, .05, .062, 12) for s, a in ((-1, 'uaR'), (1, 'uaL'))], [k.w(a).ball(J[a][0], .24, .036, .046, .10, .036, 10) for a in ('shR', 'shL')]))
    h('Miner', 1, ('fabric', 0x2f4660), ('denim', 0x3a3f46), 0x5a3a1a, glove=0x8a6a3a, beard=0x241a12, extra=lambda k: (vest(k, 0xe8801a, 'fabric', pouches=False, plate=False, g=.006), [k.w('chest').m('plastic', 0xe9eec0).tube([(s * .062, .76, .116), (s * .07, .96, .123), (s * .076, 1.055, .0), (s * .07, .95, -.118), (s * .062, .76, -.106)], .010, 5, flat=.4) for s in (-1, 1)]))
    h('Calavera', 0, ('fabric', 0x121013), ('fabric', 0x0f0d10), 0x1a1410, belt_='plain', g=.008, long=.02, hair=0x0b0909, extra=lambda k: (suit(k, tie=0xc21f4a, lap=0x201b20), skullpaint(k), [k.w(a, b).m('gold', 0xe0b040).ball(*(J[a] + (J[b] - J[a]) * t + V3(s * .055, 0, 0)), .009, .009, .009, 6) for s, a, b in ((-1, 'thR', 'shR'), (1, 'thL', 'shL')) for t in (.15, .4, .65, .9)]), collar=False)
    h('Desert', 3, ('camo', 0xc8ac7a), ('camo', 0xbfa372), 0x8a6a42, glove=0x7a6242, extra=lambda k: (vest(k, 0x9a8258, text=None), pads(k, 0x8a7448), backpack(k, 0x8a7448), k.w('chest', 'head').m('cloth', 0xd8c69a).blob([(0, 1.078, .010, .082, .036, .078), (0, 1.06, .075, .05, .03, .03)], .013, 2, 300)), hair=0x5a4024)
    h('Suit', 3, ('fabric', 0x131417), ('fabric', 0x111215), 0x0a0a0b, belt_=False, g=.010, long=.05, collar=False, hair=0x0c0a09, extra=lambda k: (suit(k, tie=0x0a0a0b, lap=0x1a1b1f), k.w('head').m('glass', 0x050506).box(0, 1.163, .084, .112, .026, .014, bev=.006, seg=2), [k.box(s * .062, 1.170, .045, .004, .008, .08, bev=.001) for s in (-1, 1)], k.m('plastic', 0xd9d2c0).tube([(.082, 1.16, -.01), (.085, 1.12, -.015), (.07, 1.06, -.03)], .003, 4)))
    alien()

def flowers(k):
    k.w('hips', 'chest', soft=.03)
    for i in range(38):
        a = k.rng.uniform(0, tau); y = k.rng.uniform(.62, 1.0); r = np.interp(y, [t[0] for t in TORSO], [t[1] for t in TORSO]) + .012; q = np.interp(y, [t[0] for t in TORSO], [t[2] for t in TORSO]) + .012
        k.m('cloth', k.rng.choice([0xffe08a, 0xffffff, 0x2f8a5a, 0xf79a3a])).ball(cos(a) * r, y, sin(a) * q, .016, .016, .016, 6)
def alien():
    k = P('Alien', ao=.5, ground=False, lod=.24, sharp=60); g = 0x8f9a86
    k.m('hide', g); k.w('hips', 'chest', 'thR', 'thL', 'shR', 'shL', 'foR', 'foL')
    for s, t, h, f in ((-1, 'thR', 'shR', 'foR'), (1, 'thL', 'shL', 'foL')):
        a, b, c = J[t], J[h], J[f]; k.w('hips', t, h, f).limb([(a[0], .67, 0), (a[0], .52, .008), (b[0], .37, .014), (b[0], .24, -.012), (c[0], .05, -.014)], [.056, .044, .032, .034, .024], 12, 5, 0); k.w(f).ball(c[0], .026, .035, .030, .024, .072, 10)
    k.w('hips', 'chest', soft=.03).rings([(.61, .075, .06, 0), (.68, .092, .066, 0), (.77, .070, .052, .004), (.86, .092, .066, .006), (.95, .108, .07, .002), (1.02, .085, .055, -.004), (1.06, .036, .034, -.004)], 20)
    for u, f, h in (('uaR', 'faR', 'haR'), ('uaL', 'faL', 'haL')): a, b, c = J[u], J[f], J[h]; s = -1 if u == 'uaR' else 1; k.w('chest', u, f, h).limb([a + V3(-s * .05, .01, 0), a, b, c], [.034, .036, .026, .020], 10, 5, 0)
    hands(k, g, 'hide'); k.w('head', 'chest').cyl(0, 1.04, -.004, .030, .028, .08, 12, bev=0); k.w('head').blob([(0, 1.245, -.022, .118, .115, .130), (0, 1.165, .030, .068, .070, .062), (0, 1.115, .045, .032, .030, .032)], .012, 4, 1300)
    for s in (-1, 1): k.m('glass', 0x050507).ball(s * .050, 1.190, .078, .036, .024, .018, 14, rot=R('Z', s * .55) @ R('Y', s * .55))
    k.m('plastic', 0x3a4238).box(0, 1.120, .076, .024, .003, .006, bev=0); k.m('steel', 0x9fb4b8).w('hips').rings([(.645, .100, .074, 0), (.675, .100, .074, 0)], 20); k.m('glow', 0x60ffb0).cyl(0, .660, .074, .014, h=.012, ax='z', n=12); k.done(skin=True, group='People')

# ---------------- hats ----------------
def hats():
    def H(n, fn, lod=.35): k = P(n, ao=.3, ground=False, lod=lod, sharp=50); k.w('head'); fn(k); k.done(skin=True, group='People')
    def cow(k, tint=True, c=0xffffff, band=0x2b1a12, br=.185):
        y = 1.222; k.m('leather', c, tint=tint); V, F = [], []; n = 32; R0 = [(.080, 0, 0), (br * .72, -.002, .0), (br, .012, .04), (br * 1.012, .017, .045), (br, .021, .045), (br * .72, .008, .0), (.083, .012, 0), (.082, .05, 0), (.074, .095, 0), (.055, .108, -.012), (.02, .096, -.02), (0, .094, -.02)]
        for r, h, up in R0:
            for i in range(n):
                a = i / n * tau; e = abs(cos(a)) ** 2.5; q = 1.0 if r > .09 else 1.08; V.append((cos(a) * r * (.92 if r < .09 else 1), y + h + up * e - (.02 * (abs(sin(a)) ** 3) if r > .12 else 0) + (-.018 * abs(cos(a)) ** 4 * (sin(a) > -.4) if .03 < r < .06 else 0), sin(a) * r * q - .006))
        for j in range(len(R0) - 1): F += [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for i in range(n)]
        b = bmesh.new(); vs = [b.verts.new(p) for p in V]; [b.faces.new([vs[i] for i in f]) for f in F]; bmesh.ops.remove_doubles(b, verts=b.verts, dist=1e-5); k.bm(b); k.m('leather', band).lathe([(.080, .012), (.0855, .014), (.0845, .036), (.079, .036)], 28, cap=False, y=y, z=-.006)
    H('HatCowboy', cow); H('HatStraw', lambda k: cow(k, True, 0xffffff, 0x8a2020, .20))
    H('HatBand', lambda k: (k.m('cloth', 0xffffff, tint=True).lathe([(.079, 1.195), (.088, 1.20), (.087, 1.232), (.078, 1.236)], 24, cap=False, z=-.006), k.box(.02, 1.19, -.10, .03, .035, .02, bev=.006), k.tube([(.02, 1.2, -.10), (.045, 1.15, -.125), (.04, 1.11, -.12)], [.010, .012, .006], 5, flat=.4), k.blob([(0, 1.112, .042, .066, .036, .056), (0, 1.085, .062, .042, .032, .036)], .012, 2, 420)))
    H('HatShades', lambda k: (k.m('glass', 0x07080a).box(-.030, 1.158, .080, .046, .030, .012, bev=.008, seg=2).box(.030, 1.158, .080, .046, .030, .012, bev=.008, seg=2), k.m('gold', 0xd9a63c).box(0, 1.176, .086, .11, .005, .006, bev=0), [k.box(s * .066, 1.176, .045, .004, .006, .085, bev=0) for s in (-1, 1)], k.m('cloth', 0xffffff, tint=True).ball(0, 1.215, -.008, .087, .075, .094, 16), k.box(0, 1.215, -.115, .11, .010, .08, bev=.004)))
    H('HatCop', lambda k: (k.m('fabric', 0x1b2546).lathe([(.082, 1.205), (.085, 1.235), (.112, 1.262), (.108, 1.275), (.06, 1.287), (0, 1.289)], 26, z=-.004), k.m('plastic', 0x0b0c10).lathe([(.0835, 1.206), (.088, 1.208), (.0875, 1.228), (.083, 1.228)], 26, cap=False, z=-.004), k.solid([(cos(a) * r, 1.208 - (.020 if r > .1 else 0), sin(a) * r + (.01 if r > .1 else 0)) for r in (.080, .128) for a in np.linspace(.35, pi - .35, 9)] + [(cos(a) * r, 1.203 - (.020 if r > .1 else 0), sin(a) * r + (.01 if r > .1 else 0)) for r in (.080, .128) for a in np.linspace(.35, pi - .35, 9)], [(i, i + 1, i + 10, i + 9) for i in range(8)] + [(18 + i, 27 + i, 28 + i, 19 + i) for i in range(8)] + [(9 + i, 10 + i, 28 + i, 27 + i) for i in range(8)]), k.m('gold', 0xe8bc48).ball(0, 1.248, .098, .016, .018, .008, 10)))
    def helmet(c, mat='fabric', tint=False, gog=True, vis=False):
        def f(k):
            k.m(mat, c, tint=tint).blob([(0, 1.213, -.008, .102, .085, .112), (-.082, 1.165, -.022, .024, .045, .044), (.082, 1.165, -.022, .024, .045, .044), (0, 1.155, -.075, .075, .035, .035)], .012, 3, 700, disp=lambda p, n: -.06 if (p[1] < 1.17 and p[2] > .045) else 0)
            k.m('plastic', 0x141618).box(0, 1.245, .092, .04, .03, .02, bev=.005); [k.box(s * .099, 1.195, -.01, .012, .018, .10, bev=.004) for s in (-1, 1)]
            if gog: k.m('rubber', 0x101214).box(0, 1.215, .098, .12, .042, .03, bev=.010, seg=2); k.m('glass', 0x2a3338).box(0, 1.220, .110, .10, .03, .02, bev=.008, seg=2)
            if vis: k.m('glass', 0x9fb6c0).loft([[(cos(a) * r, y, sin(a) * r * 1.05) for a in np.linspace(.35, pi - .35, 11) for r in ()] or [(cos(a) * .122, y, sin(a) * .125) for a in np.linspace(.45, pi - .45, 11)] + [(cos(a) * .117, y, sin(a) * .12) for a in np.linspace(pi - .45, .45, 11)] for y in (1.105, 1.17, 1.235)])
        return f
    H('HatSwat', helmet(0x16191d)); H('HatRiot', helmet(0x0d0f12, 'paint', gog=False, vis=True)); H('HatDesert', helmet(0xb89c6a, 'camo')); H('HatMedic', helmet(0xe8e6de, 'paint', gog=False)); H('HatCrew', helmet(0x4a5434, 'mil', gog=False))
    H('HatBoonie', lambda k: (k.m('camo', 0x6a7048).lathe([(.084, 1.215), (.14, 1.204), (.143, 1.208), (.086, 1.224), (.084, 1.262), (.07, 1.276), (0, 1.28)], 26, cap=False, z=-.004), k.m('fabric', 0x3e4428).lathe([(.0845, 1.226), (.088, 1.228), (.0875, 1.242), (.084, 1.242)], 24, cap=False, z=-.004)))
    H('HatHard', lambda k: (k.m('plastic', 0xf2c21a).blob([(0, 1.215, -.004, .100, .080, .112), (0, 1.20, .078, .062, .014, .046)], .011, 2, 520), k.box(0, 1.285, -.01, .025, .014, .17, bev=.005), k.m('gun', 0x222222).cyl(0, 1.238, .095, .024, h=.026, ax='z', n=14), k.m('glow', 0xfff4d0).cyl(0, 1.238, .119, .019, h=.006, ax='z', n=14, bev=0)))
    H('HatFedora', lambda k: cow(k, False, 0x6a4a2a, 0x24180f, .150)); H('HatBlack', lambda k: cow(k, False, 0x17141a, 0xc21f4a, .215))
    H('HatNavy', lambda k: (k.m('fabric', 0x1f3658).ball(0, 1.215, -.008, .088, .072, .096, 18), k.box(0, 1.214, .110, .12, .010, .085, bev=.005), k.m('plastic', 0xf0f0ea).box(0, 1.232, .080, .06, .022, .012, bev=.003)))

# ---------------- weapons, in weapon space: grip at the origin, barrel along +z ----------------
def weapons():
    def G(n, fn, skin=True, lod=.4): k = P(n, ao=.25, ground=False, lod=lod, sharp=35); k.w('prop'); fn(k); k.done(skin=skin, group='Weapons')
    def ak(k, metal=('gun', 0x1d1d1f), wood=('wood', 0x7a3f1c)):
        k.m(*metal).box(0, .018, .045, .026, .042, .19, bev=.004).box(0, .055, .035, .022, .012, .16, bev=.004).cyl(0, .043, .24, .0075, h=.24, ax='z', n=8).cyl(0, .058, .16, .008, h=.14, ax='z', n=8).box(0, .045, .30, .012, .03, .014, bev=.002).cyl(0, .043, .47, .011, h=.035, ax='z', n=8).box(0, .066, .125, .014, .014, .03, bev=.002)
        with k.at(0, .02, .085): k.loft([[(-.011, -y - .000, z - .021 + b), (.011, -y, z - .021 + b), (.011, -y, z + .021 + b), (-.011, -y, z + .021 + b)] for y, z, b in ((0, 0, 0), (.05, .008, 0), (.10, .024, 0), (.135, .046, 0))], bev=.003)
        k.box(0, .002, .025, .006, .018, .045, bev=0); k.m(*wood).box(0, .022, .195, .032, .030, .13, bev=.007).box(0, .054, .20, .024, .014, .11, bev=.005); k.loft([[(-.009, a, z), (.009, a, z), (.012, b, z), (-.012, b, z)] for z, a, b in ((-.05, .022, .050), (-.12, .006, .046), (-.225, -.030, .040))], bev=.005)
        with k.at(0, .012, .004, rx=.28): k.box(0, -.075, 0, .020, .08, .030, bev=.006)
    def m4(k, c=0x17181a):
        k.m('gun', c).box(0, .015, .04, .026, .045, .17, bev=.004).cyl(0, .038, .26, .0075, h=.20, ax='z', n=8).box(0, .06, .04, .012, .012, .16, bev=.002).cyl(0, .085, .0, .013, h=.09, ax='z', n=10).box(0, .068, .04, .012, .014, .03, bev=0).cyl(0, .038, .45, .010, h=.03, ax='z', n=8); k.m('plastic', 0x1c1d1f).box(0, .018, .185, .036, .040, .13, bev=.006).box(0, -.07, .075, .018, .09, .042, bev=.004).box(0, .012, -.12, .022, .045, .10, bev=.007).cyl(0, .036, -.08, .010, h=.06, ax='z', n=8).box(0, -.035, .20, .02, .055, .024, bev=.005)
        with k.at(0, .012, .004, rx=.28): k.box(0, -.07, 0, .020, .075, .028, bev=.006)
    G('GunAK', ak); G('GunGold', lambda k: ak(k, ('gold', 0xf0b840), ('leather', 0x2a1208))); G('GunM4', m4)
    G('GunSniper', lambda k: (k.m('camo', 0x6a6a48).loft([[(-.012, a, z), (.012, a, z), (.015, b, z), (-.015, b, z)] for z, a, b in ((-.26, -.03, .045), (-.12, .0, .045), (.0, .0, .03), (.30, .012, .038))], bev=.006), k.m('gun', 0x19191b).box(0, .03, .06, .026, .036, .20, bev=.005).cyl(0, .052, .16, .011, .009, h=.52, ax='z', n=10).box(0, .036, .66, .034, .032, .055, bev=.006).box(0, -.045, .10, .02, .06, .055, bev=.004), k.cyl(0, .108, -.03, .017, h=.20, ax='z', n=12).cyl(0, .108, .15, .017, .025, h=.05, ax='z', n=12).cyl(0, .108, -.055, .022, .017, h=.04, ax='z', n=12), k.m('glass', 0x7a2a5a).cyl(0, .108, .199, .022, h=.003, ax='z', n=12, bev=0), k.m('gun', 0x19191b), [k.tube([(0, .03, .46), (s * .06, -.085, .50)], .006, 5) for s in (-1, 1)]))
    G('GunRPG', lambda k: (k.m('mil', 0x3f4a30).cyl(0, .085, -.40, .026, h=.72, ax='z', n=16).cyl(0, .085, -.50, .048, .028, h=.12, ax='z', n=16), k.m('wood', 0x7a4a24).cyl(0, .085, -.16, .034, h=.24, ax='z', n=16), k.m('gun', 0x1b1b1d).box(0, .0, .0, .02, .07, .03, bev=.004).box(0, .005, .13, .02, .065, .028, bev=.004).box(.03, .11, .04, .016, .07, .03, bev=.004), k.m('mil', 0x5c6a34).cyl(0, .085, .32, .020, .044, h=.06, ax='z', n=14).cyl(0, .085, .38, .044, .044, h=.04, ax='z', n=14).cyl(0, .085, .42, .044, .006, h=.13, ax='z', n=14)))
    G('GunShotgun', lambda k: (k.m('gun', 0x1b1b1d).box(0, .015, .05, .026, .042, .16, bev=.005).cyl(0, .046, .12, .011, h=.36, ax='z', n=10).cyl(0, .022, .12, .010, h=.28, ax='z', n=10), k.m('wood', 0x5a3318).cyl(0, .022, .20, .019, h=.10, ax='z', n=10).loft([[(-.010, a, z), (.010, a, z), (.013, b, z), (-.013, b, z)] for z, a, b in ((-.03, .015, .05), (-.10, -.005, .042), (-.22, -.035, .035))], bev=.006)))
    G('GunRay', lambda k: (k.m('chrome', 0xc8d6da).cyl(0, .03, -.05, .026, .034, h=.14, ax='z', n=16).cyl(0, .03, .09, .034, .014, h=.05, ax='z', n=16).cyl(0, .03, .14, .010, h=.14, ax='z', n=12), [k.lathe([(.013, -.004), (.030 - i * .004, 0), (.013, .004)], 16, cap=False, y=.03, z=.16 + i * .032, ax='z') for i in range(4)], k.m('glow', 0x5affa8).ball(0, .03, .29, .014, .014, .018, 10), k.m('rubber', 0x20242a).box(0, -.06, -.01, .022, .08, .03, bev=.006)))
    G('GunSpray', lambda k: (k.m('steel', 0x9aa09a).cyl(0, .02, .0, .012, h=.42, ax='z', n=10).cyl(0, .02, .42, .026, .034, h=.05, ax='z', n=14), k.m('plastic', 0xc42a1a).box(0, -.055, .0, .024, .08, .034, bev=.006).box(0, .035, .02, .026, .018, .07, bev=.004), k.m('rubber', 0x1a1a1a).curve([(0, .01, 0), (-.03, -.08, -.10), (-.02, .04, -.22)], .012, 7)))
    G('GunMachete', lambda k: (k.m('wood', 0x3a2412).box(0, -.02, -.03, .018, .034, .11, bev=.006), k.m('steel', 0xb8bcc0).ext([(-.016, .08), (.016, .08), (.026, .34), (.012, .42), (-.018, .38)], .006, .002, 'zy') if False else k.m('steel', 0xb8bcc0).solid([(.003 * s, y, z) for s in (-1, 1) for y, z in ((-.018, .08), (.016, .08), (.030, .34), (.014, .43), (-.022, .38))], [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5)] + [(i, (i + 1) % 5, 5 + (i + 1) % 5, 5 + i) for i in range(5)])))
    G('GunCutter', lambda k: (k.m('plastic', 0xe8641a).box(0, .0, -.05, .07, .09, .18, bev=.015), k.m('steel', 0x9a9a9a).cyl(-.006, .04, .24, .10, h=.010, ax='x', n=22).box(.012, .02, .10, .014, .03, .18, bev=.003)))
    G('PropShield', lambda k: (k.m('glass', 0x90a8b4).loft([[(x, y, .03 - (x * 2.2) ** 2 * .22) for x in np.linspace(-.19, .19, 9)] + [(x, y, .018 - (x * 2.2) ** 2 * .22) for x in np.linspace(.19, -.19, 9)] for y in (-.36, -.1, .15, .36)], bev=.002), k.m('plastic', 0x14161a).box(0, .02, .036, .34, .07, .012, bev=.003), k.m('plastic', 0xf2f2ec).box(0, .036, .043, .28, .038, .004, bev=0), k.m('rubber', 0x111214).box(0, -.375, .0, .39, .022, .05, bev=.005).box(0, .355, .0, .39, .022, .05, bev=.005)))
    G('PropBrick', lambda k: brick_shape(k))
def brick_shape(k):
    k.m('plastic', 0xf1ead9).box(0, 0, 0, .17, .085, .27, bev=.016, seg=2); k.m('plastic', 0xb8901f).box(0, -.001, 0, .173, .087, .035, bev=.005).box(0, -.001, 0, .045, .087, .273, bev=.005); k.m('plastic', 0xc4202f).ext([(cos(a) * .028, sin(a) * .028) for a in np.linspace(0, tau, 15)[:-1]], .004, 0, 'xz', .088)

# ---------------- animation ----------------
def per(ts, vs, t):
    """Smooth periodic interpolation."""
    ts = np.array(ts); vs = np.array(vs, 'd'); t = t % 1; n = len(ts); i = np.searchsorted(ts, t, 'right') - 1; j = (i + 1) % n; i = i % n; a = ts[i]; b = ts[j] + (1 if ts[j] <= a else 0); tt = t if t >= a else t + 1; u = (tt - a) / (b - a); u = u * u * (3 - 2 * u); return vs[i] + (vs[j] - vs[i]) * u
def rot(ax, d): return np.array(R(ax, radians(d)).to_3x3())
def solve(pose):
    """Pose: rotations in degrees and hand targets; returns 17 matrices that move the rest pose."""
    W = {}; g = lambda k, d=0: pose.get(k, d)
    def put(b, Rw, pos): W[b] = (Rw, np.asarray(pos, 'd'))
    H = rot('Y', g('hy')) @ rot('X', g('hx')) @ rot('Z', g('hz')); put('hips', H, J['hips'] + V3(*g('off', (0, 0, 0))))
    def child(b, Rl): p = PAR[b]; Rp, pp = W[p]; put(b, Rp @ Rl, pp + Rp @ (J[b] - J[p]))
    child('chest', rot('Y', g('cy')) @ rot('X', g('cx')) @ rot('Z', g('cz'))); child('head', rot('Y', g('ny')) @ rot('X', g('nx')) @ rot('Z', g('nz')))
    for s in 'RL':
        q = 1 if s == 'L' else -1
        child('th' + s, rot('X', -g('hip' + s)) @ rot('Z', q * g('spread', 2))); child('sh' + s, rot('X', g('knee' + s))); child('fo' + s, rot('X', g('ank' + s)))
    if 'prop' in pose: p, e = pose['prop']; Rp = rot('Y', e[1]) @ rot('X', e[0]) @ rot('Z', e[2]); base = W['chest'] if pose.get('propc') else (np.eye(3), np.zeros(3)); o = J['chest'] if pose.get('propc') else 0; W['prop'] = (base[0] @ Rp, base[1] + base[0] @ (V3(*p) - o))
    else: W['prop'] = (np.eye(3), V3(0, -50, 0))
    for s in 'RL':
        q = 1 if s == 'L' else -1; ua, fa, ha = 'ua' + s, 'fa' + s, 'ha' + s; tgt = pose.get('hand' + s)
        if tgt is None:
            a = pose.get('arm' + s, (0, 6, 12)); child(ua, rot('X', -a[0]) @ rot('Z', q * a[1])); child(fa, rot('X', -a[2])); child(ha, np.eye(3)); continue
        if len(tgt) == 2 and isinstance(tgt[0], str): Rp, pp = W[tgt[0]]; tgt = pp + Rp @ V3(*tgt[1])
        Rc, pc = W['chest']; S0 = pc + Rc @ (J[ua] - J['chest']); T0 = np.asarray(tgt, 'd'); l1 = np.linalg.norm(J[fa] - J[ua]); l2 = np.linalg.norm(J[ha] - J[fa]) + .045; d = T0 - S0; L = np.clip(np.linalg.norm(d), .05, (l1 + l2) * .995); d /= np.linalg.norm(d)
        pole = V3(q * .75, -1., -.35); pole -= d * pole.dot(d); pole /= np.linalg.norm(pole); c = np.clip((l1 ** 2 + L ** 2 - l2 ** 2) / (2 * l1 * L), -1, 1); E = S0 + d * l1 * c + pole * l1 * sqrt(1 - c * c); Tt = S0 + d * L
        def aim(a0, a1, b0, b1, hint0, hint1):
            def fr(u, h): u = u / np.linalg.norm(u); h = h - u * h.dot(u); h /= np.linalg.norm(h); return np.stack([u, h, np.cross(u, h)], 1)
            return fr(b1 - b0, hint1) @ fr(a1 - a0, hint0).T
        Ru = aim(J[ua], J[fa], S0, E, V3(0, 0, 1), np.cross(V3(q, 0, 0), E - S0) * -q if False else (Tt - E)); Rf = aim(J[fa], J[ha], E, Tt, V3(0, 0, 1), (Tt - S0) - (E - S0) * .2 if np.linalg.norm(Tt - S0) > 0 else V3(0, 0, 1))
        put(ua, Ru, S0); put(fa, Rf, E); put(ha, Rf, E + Rf @ (J[ha] - J[fa]))
    out = []
    for b in BONES:
        if b == 'prop': Rr, pp = W['prop']; out.append((Rr, pp))
        elif b == 'prop2': Rr, pp = W['prop']; out.append((Rr, pp))
        else: Rr, pp = W[b]; out.append((Rr, pp - Rr @ J[b]))
    return out
def gait(t, run=0.):
    a = 1 - run; f = lambda w, r: w * a + r * run; o = {}
    for s, d in (('R', 0), ('L', .5)):
        q = t + d
        o['hip' + s] = f(per([0, .12, .32, .52, .66, .84], [26, 23, 4, -13, 4, 29], q), per([0, .15, .35, .5, .72, .9], [32, 24, -6, -14, 30, 46], q)); o['knee' + s] = f(per([0, .13, .38, .52, .70, .94], [4, 17, 5, 32, 60, 5], q), per([0, .14, .36, .5, .68, .92], [18, 42, 18, 48, 104, 22], q)); o['ank' + s] = f(per([0, .1, .42, .60, .78], [2, 8, -9, 16, -2], q), per([0, .16, .36, .52, .75], [-4, -16, 14, 22, 0], q))
    b = cos(4 * pi * t); o['off'] = (.008 * sin(2 * pi * t), f(-.014 - .009 * b, -.032 - .02 * b), 0); o['hy'] = f(5, 8) * cos(2 * pi * t); o['hz'] = 2.5 * sin(2 * pi * t); o['cy'] = -2 * o['hy']; o['cx'] = f(3, 13); o['nx'] = f(-2, -9); return o
AIM = dict(prop=((-.052, .965, .165), (0, 0, 0)), handR=('prop', (0, -.035, -.012)), handL=('prop', (.008, .012, .205)), ny=0)
def anims():
    A = {}; C = lambda n: [i / n for i in range(n)]
    def aim(o, k=1., kick=0, low=0):
        q = dict(o); q.update(AIM); q['prop'] = ((-.056 + low * .02, .972 - low * .10, .165 - kick * .035), (kick * -5 + low * 24, low * 18, 0)); q['propc'] = 1; q['cy'] = q.get('cy', 0) * .3 - 16; q['ny'] = 14; q['nz'] = -5; q['nx'] = q.get('nx', 0) + 5; return q
    st = lambda t: dict(hipR=-9, kneeR=6, ankR=2, hipL=17, kneeL=20, ankL=2, off=(0, -.016 + .003 * sin(t * tau), 0), hy=-20, cy=20, cx=4 + .8 * sin(t * tau), spread=6)
    def stand(t): o = st(t); o = aim(o); o['cy'] = 10; o['ny'] = 9; return o
    A['aim'] = [stand(t) for t in C(12)]
    A['fire'] = []
    for i in range(6): o = st(0); k = [1, .7, .35, .15, .05, 0][i]; o = aim(o, kick=k); o['cy'] = 10 + k * 2; o['ny'] = 9; A['fire'].append(o)
    A['walk'] = [aim(gait(t), low=1) for t in C(24)]; A['run'] = [aim(gait(t, 1), low=1.4) for t in C(18)]
    def free(t, r):
        o = gait(t, r); s = sin(2 * pi * t + pi / 2)
        for q, k in (('R', -1), ('L', 1)): o['arm' + q] = ((26 + 22 * r) * k * s, 7, 18 + 62 * r + 12 * k * s)
        return o
    A['stroll'] = [free(t, 0) for t in C(24)]; A['sprint'] = [free(t, 1) for t in C(18)]
    def carry(t): o = gait(t, .8); o.update(prop=((0, .90, .21), (0, 90, 0)), propc=1, handR=('prop', (.0, .02, -.115)), handL=('prop', (.0, .02, .115)), cx=-2); o['cy'] *= .4; return o
    A['carry'] = [carry(t) for t in C(18)]
    def shield(t): o = gait(t, .1); o.update(prop=((.04, .78, .30), (-4, 0, 0)), propc=1, handL=('prop', (.03, .02, -.04)), handR=('prop', (-.10, .10, -.06)), cx=8); o['cy'] *= .3; return o
    A['shield'] = [shield(t) for t in C(24)]
    A['idle'] = [dict(hipR=-1, kneeR=2, hipL=2, kneeL=5, spread=5, off=(.012 * sin(t * tau), -.004, 0), hz=-1.5 * sin(t * tau), cx=1 + 1.2 * sin(t * tau * 2), cy=5 * sin(t * tau), ny=14 * sin(t * tau + .7), armR=(6 + 3 * sin(t * tau), 9, 18), armL=(-4 - 3 * sin(t * tau), 9, 14)) for t in C(24)]
    A['stun'] = [dict(hipR=6 + 10 * sin(t * tau), kneeR=22, hipL=10 - 12 * sin(t * tau), kneeL=26, spread=9, off=(.05 * sin(t * tau), -.045, .02 * cos(t * tau)), hz=9 * sin(t * tau), cx=20 + 8 * sin(2 * t * tau), cz=-8 * cos(t * tau), nx=20, nz=16 * sin(t * tau), handR=(-.07, 1.13, .10), handL=(.09, 1.12, .11)) for t in C(20)]
    A['guns'] = [dict(hipR=-14, kneeR=12, ankR=2, hipL=16, kneeL=20, spread=8, off=(0, -.022, 0), cx=9 + sin(t * tau), prop=((0, .93, .30), (0, 0, 0)), handR=(-.055, .925, .235), handL=(.055, .925, .235), nx=-4) for t in C(8)]
    A['load'] = [dict(hipR=8, kneeR=16, hipL=-4, kneeL=14, spread=7, off=(0, -.02, 0), cx=14 * per([0, .3, .5, .8], [0, 1, .4, .1], t) + 2, cy=30 * per([0, .3, .6], [0, 1, 0], t), handR=(-.10, .75 + .32 * per([0, .4, .7], [0, 1, 0], t), .26), handL=(.08, .75 + .32 * per([0, .4, .7], [0, 1, 0], t), .26)) for t in C(24)]
    A['drive'] = [dict(hipR=84, kneeR=80, hipL=84, kneeL=80, spread=8, off=(0, -.05, 0), cx=4, handR=(-.10, .84, .30), handL=(.10, .84, .30)) for t in C(2)]
    A['slash'] = [dict(gait(t, .7), prop=None) for t in C(18)]
    for i, o in enumerate(A['slash']): t = i / 18; u = per([0, .3, .45, .7], [0, 1, 0, 0], t); o.pop('prop'); o.update(prop=((-.20 + .16 * (1 - u), .92 + .34 * u, .20 + .08 * (1 - u)), (-95 * u + 20, 0, 0)), propc=1, handR=('prop', (0, -.005, -.03)), armL=(20 * sin(t * tau), 12, 50)); o['cy'] = -20 * u + 8
    A['cheer'] = [dict(hipR=4, kneeR=10 + 8 * abs(sin(t * tau)), hipL=4, kneeL=10 + 8 * abs(sin(t * tau)), spread=8, off=(0, .02 * abs(sin(t * tau)) - .01, 0), cx=-6, nx=-14, handR=(-.22, 1.42 + .05 * sin(t * tau), .06), handL=(.22, 1.42 - .05 * sin(t * tau), .06)) for t in C(12)]
    die = []
    for i in range(16):
        t = i / 15; f = min(1, t * 1.25) ** 1.8; b = max(0, sin((t - .8) * 5 * pi)) * .025 if t > .8 else 0
        die.append(dict(hx=-86 * f, off=(0, -.56 * f + b, -.10 * f), cx=-10 * sin(t * pi) + 4 * f, nx=-16 * sin(min(t * 1.6, 1) * pi) + 6 * f, hipR=24 * sin(t * pi) + 8 * f, kneeR=48 * sin(t * pi * .9) + 14 * f, hipL=10 * sin(t * pi) + 2 * f, kneeL=26 * sin(t * pi) + 4 * f, spread=4 + 8 * f, armR=(70 * sin(t * pi) + 8, 20 + 48 * f, 30 * (1 - f) + 14), armL=(50 * sin(t * pi) + 4, 18 + 62 * f, 24 * (1 - f) + 22)))
    A['die'] = die
    head = {}; M = []
    for n, fr in A.items():
        head[n] = [len(M), len(fr), 0 if n in ('fire', 'die') else 1]
        for p in fr: M.append(solve(p))
    D = np.array([[np.c_[Rr, pp] for Rr, pp in f] for f in M], 'f'); return head, D
if __name__ == '__main__':
    everyone(); hats(); weapons(); h, D = anims(); print('frames', len(D), D.shape)
    if len(sys.argv) > 1:
        import preview; only = sys.argv[1].split(',') if sys.argv[1] != 'all' else list(OUT); preview.sheet(only, '/home/user/pv.jpg', int(sys.argv[2]), int(sys.argv[3]), yaw=.5, pitch=.12)
