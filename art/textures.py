"""Close-up surface detail for every material, painted as tiling height maps and
turned into: normal (r,g), brightness (b) and roughness (second image)."""
import numpy as np, os, sys
from PIL import Image
N = 512; rng = np.random.default_rng(7); Y, X = np.mgrid[0:N, 0:N] / N
def noise(beta=1.8, lo=1, hi=N, ax=1., ay=1., seed=None):
    r = np.random.default_rng(seed if seed is not None else rng.integers(1 << 30)); f = np.fft.fft2(r.standard_normal((N, N)))
    k = np.hypot(np.fft.fftfreq(N)[None, :] * N * ax, np.fft.fftfreq(N)[:, None] * N * ay); a = np.where((k >= lo) & (k <= hi), np.maximum(k, 1e-3) ** (-beta), 0); a[0, 0] = 0
    v = np.fft.ifft2(f * a).real; v -= v.min(); return v / v.max()
def eq(v):  # flatten the histogram to 0..1
    return (np.argsort(np.argsort(v.ravel())) / v.size).reshape(v.shape)
def blur(v, s):
    k = np.exp(-2 * (np.pi * s) ** 2 * (np.fft.fftfreq(N)[None, :] ** 2 + np.fft.fftfreq(N)[:, None] ** 2)); return np.fft.ifft2(np.fft.fft2(v) * k).real
def cells(n, jitter=1., second=False, sx=1, sy=1, seed=1):
    r = np.random.default_rng(seed); P = r.random((n, 2)); I = np.arange(n); d1 = np.full((N, N), 9.); d2 = d1.copy(); w = np.zeros((N, N), 'i')
    for i, (a, b) in enumerate(P):
        dx = np.abs(X - a); dx = np.minimum(dx, 1 - dx) * sx; dy = np.abs(Y - b); dy = np.minimum(dy, 1 - dy) * sy; d = np.hypot(dx, dy); c = d < d1
        d2 = np.where(c, d1, np.minimum(d2, d)); w = np.where(c, i, w); d1 = np.where(c, d, d1)
    return d1, d2, r.random(n)[w]
def tri(v): return 1 - np.abs(v * 2 % 2 - 1)
def ss(a, b, v): t = np.clip((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def warp(fn, amt, lo=2, hi=12):
    u, v = (noise(1.5, lo, hi) - .5) * amt, (noise(1.5, lo, hi) - .5) * amt; return fn((X + u) % 1, (Y + v) % 1)
L = {}   # name -> (height, brightness, roughness)
def put(n, h, b=None, r=None): L[n] = (h, h if b is None else b, np.full((N, N), .5) if r is None else r)
fine = noise(.6, 40, 256); mid = noise(1.4, 4, 90); big = noise(2.0, 1, 20)
scr = np.zeros((N, N))
for _ in range(70):
    x, y, a, l = rng.random(4); t = np.linspace(0, 1, 300) * l * .35; a *= 6.28; i = ((y + t * np.sin(a)) % 1 * N).astype(int) % N; j = ((x + t * np.cos(a)) % 1 * N).astype(int) % N; scr[i, j] = rng.uniform(.3, 1)
scr = np.clip(blur(scr, .6) * 2, 0, 1)
put('paint', fine * .25 + mid * .5 - scr * .6, .5 + (eq(big) - .5) * .5 + (fine - .5) * .2 + scr * .3 - ss(.7, 1, eq(mid)) * .25, .45 + eq(mid) * .35 - scr * .2)
br = noise(.7, 3, 256, ax=.06, ay=1.); put('metal', br * .8 + mid * .3 - scr * .5, .5 + (br - .5) * .5 + (eq(big) - .5) * .35 + scr * .25, .4 + (br - .5) * .5 + eq(mid) * .25)
c = eq(noise(2.2, 1, 14)); f2 = eq(noise(2., 2, 18)); put('camo', fine * .3, np.where(c > .62, .15, np.where(f2 > .6, .5, np.where(c < .25, .72, .95))) + (fine - .5) * .12, .5 + fine * .2)
p = eq(noise(1.7, 2, 128)); pits = ss(.55, .9, p); put('rust', p * .8 + fine * .4, .75 - pits * .55 + (fine - .5) * .25, .5 + pits * .4)
put('rubber', fine * .6 + ss(.4, .6, tri(Y * 16)) * .5, .5 + (fine - .5) * .4 + (eq(big) - .5) * .4, .5 + eq(mid) * .4)
k = 48; wv = np.where((np.floor(X * k) + np.floor(Y * k)) % 2 < 1, np.sin(X * k % 1 * np.pi), np.sin(Y * k % 1 * np.pi)); cr = noise(1.9, 2, 14); put('weave', wv * .5 + cr * 3 + fine * .2, .35 + wv * .3 + (cr - .5) * .7 + (fine - .5) * .3, .6 + wv * .1)
kx, ky = 24, 32; u, v = X * kx % 1, (Y * ky + np.abs((X * kx % 1) - .5) * 1.3) % 1; kn = np.sin(np.pi * u) ** .6 * np.sin(np.pi * v) ** .5; put('knit', kn * 1.6 + fine * .3, .2 + kn * .7 + (fine - .5) * .2, .8 + 0 * X)
d1, d2, _ = cells(1100, seed=3); le = ss(0, .012, d2 - d1); put('leather', le * .7 + mid * .8, .35 + le * .3 + (eq(big) - .5) * .5, .4 + (1 - le) * .3 + eq(mid) * .2)
d1, d2, _ = cells(2600, seed=4); po = ss(0, .006, d2 - d1); put('skin', po * .35 + mid * .5 + fine * .2, .5 + (eq(mid) - .5) * .35 + (po - .5) * .1 + (eq(big) - .5) * .3, .45 + (1 - po) * .2 + eq(mid) * .15)
d1, d2, _ = cells(420, seed=5, sy=1.8); wr = ss(0, .02, d2 - d1); w2 = noise(1.2, 3, 40, ax=.35); put('hide', wr * .9 + w2 * 1.2 + fine * .1, .3 + wr * .3 + (eq(w2) - .5) * .5 + .1, .4 + (1 - wr) * .4)
st = noise(.5, 6, 256, ax=1., ay=.07); st2 = noise(1.2, 3, 60, ax=1., ay=.15); put('fur', st * 1.2 + st2, .5 + (st - .5) * .9 + (eq(st2) - .5) * .5, .7 + 0 * X)
gx = warp(lambda x, y: x, .05, 1, 5); ring = noise(1.0, 2, 200, ax=1., ay=.04); pl = 5; e = X * pl % 1; gap = ss(0, .03, e) * ss(0, .03, 1 - e); tone = np.random.default_rng(3).random(pl)[np.floor(X * pl).astype(int)]
put('wood', ring * .8 + gap * 1.5 + fine * .2, (.35 + eq(ring) * .4 + (tone - .5) * .35) * (.3 + .7 * gap), .55 + eq(ring) * .25)
rd = 1 - np.abs(noise(1.3, 3, 90, ax=1., ay=.28) * 2 - 1); put('bark', ss(.55, 1., rd) * -2.4 + mid, .75 - ss(.6, 1, rd) * .65 + (fine - .5) * .3, .8 + 0 * X)
tr = noise(1.0, 10, 200); stain = eq(noise(2.2, 1, 12, ax=1.6, ay=.5)); put('plaster', tr * .8 + mid * .6, .62 + (tr - .5) * .35 - ss(.72, 1, stain) * .35, .8 + 0 * X)
ck = np.zeros((N, N)); d1, d2, _ = cells(9, seed=9); ck = 1 - ss(0, .005, d2 - d1 + (noise(1.4, 4, 60) - .5) * .05); ck *= eq(big) > .45; pit = ss(.86, .97, eq(noise(.5, 20, 200)))
put('concrete', mid * .7 + fine * .3 - pit * .8 - ck * 1.2, .55 + (eq(big) - .5) * .4 + (fine - .5) * .25 - pit * .25 - ck * .35, .75 - (eq(big) - .5) * .3)
put('clay', mid * .9 + fine * .4, .5 + (eq(mid) - .5) * .5 + (fine - .5) * .3 - ss(.8, 1, eq(big)) * .3, .75 + 0 * X)
s1 = noise(.4, 8, 256, ax=1, ay=.05); s2 = noise(.6, 8, 200, ax=1, ay=.12); put('straw', s1 * 1.4 + s2, .15 + eq(s1) * .55 + eq(s2) * .3, .85 + 0 * X)
rk = 1 - np.abs(noise(1.5, 2, 200) * 2 - 1); d1, d2, t = cells(26, seed=11); put('rock', eq(noise(1.7, 2, 200)) * 1.4 + ss(0, .04, d2 - d1) * .8 + fine * .4, .3 + eq(noise(1.6, 2, 120)) * .5 + (t - .5) * .2 + (fine - .5) * .3, .7 + (fine - .5) * .3)
yb = (Y + (noise(1.8, 1, 10) - .5) * .12) % 1; bd = np.interp(yb, np.linspace(0, 1, 23), np.r_[np.random.default_rng(5).random(22), np.random.default_rng(5).random(22)[0]]); put('strata', bd * 1.4 + mid * .8 + fine * .4, .25 + bd * .55 + (fine - .5) * .35 + (eq(mid) - .5) * .2, .8 + 0 * X)
vn = np.abs(X * 8 % 1 - .5) * 2; ve = 1 - ss(.0, .12, 1 - vn); sv = 1 - ss(0, .15, np.abs((Y * 24 + vn * 3) % 1 - .5) * 2); put('leaf', -ve * .6 - sv * .3 + mid * .4, .5 + ve * .25 + sv * .1 + (eq(mid) - .5) * .5, .45 + eq(mid) * .3)
put('snow', noise(2., 1, 60) * 2 + fine * .4, .75 + (noise(1.5, 2, 50) - .5) * .3 + (fine > .8) * .15, .7 - (fine > .82) * .5)
d1, d2, t = cells(18, seed=13); cr = 1 - ss(0, .012, d2 - d1 + (mid - .5) * .02); put('ice', mid * .4 - cr * .4, .5 + (eq(big) - .5) * .5 + cr * .35, .25 + cr * .5 + eq(mid) * .15)
pb = np.zeros((N, N)); d1, d2, t = cells(500, seed=14); pb = np.clip(1 - d1 / .022, 0, 1) ** .5 * (t > .55); put('dirt', pb * 1.2 + eq(noise(1.4, 3, 200)) + fine * .3, .4 + pb * .2 + (eq(noise(1.5, 2, 90)) - .5) * .5 + (fine - .5) * .3, .85 + 0 * X)
if __name__ == '__main__':
    out = sys.argv[1]; from importlib import util
    order = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'layers.txt')).read().split(); assert set(order) == set(L), set(order) ^ set(L)
    A = np.zeros((N * 6, N * 6, 3), 'u1'); B = np.zeros((N * 6, N * 6), 'u1')
    for i, n in enumerate(order):
        h, b, r = L[n]; h = blur(h, .7); gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)); gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)); s = 1 / max(np.percentile(np.hypot(gx, gy), 97), 1e-6); q = 1 / np.sqrt((gx * s) ** 2 + (gy * s) ** 2 + 1)
        y, x = i // 6 * N, i % 6 * N; A[y:y + N, x:x + N] = np.stack([-gx * s * q * .5 + .5, -gy * s * q * .5 + .5, np.clip(b, 0, 1)], -1) * 255; B[y:y + N, x:x + N] = np.clip(r, 0, 1) * 255
    Image.fromarray(A).save(out + '/detail.jpg', quality=88, subsampling=0); Image.fromarray(B).save(out + '/rough.jpg', quality=80); Image.fromarray(np.stack([A[..., 2]] * 3, -1)).resize((1536, 1536)).save('/home/user/detail.png')
