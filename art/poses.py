"""Check pictures: the walking, firing and falling poses on real skins, and Tío Skeeter put together."""
from people import *
import preview, towers
def posed(names, M, label):
    vs, fs, me0 = [], [], None; objs = []
    for n in names:
        o = bpy.data.objects[n]; c = o.copy(); c.data = o.data.copy(); me = c.data; nv = len(me.vertices); V = np.empty(nv * 3, 'f'); me.vertices.foreach_get('co', V); V = V.reshape(-1, 3) @ np.array(G2B)[:3, :3]
        g = lambda k: (lambda x: (me.attributes[k].data.foreach_get('value', x), x)[1])(np.empty(nv, 'f'))
        b0, b1, w0, w1 = g('bi0').astype(int), g('bi1').astype(int), g('bw0'), g('bw1'); s = np.maximum(w0 + w1, 1e-6); Q = np.einsum('nij,nj->ni', M[b0][:, :, :3], V) + M[b0][:, :, 3]; Q2 = np.einsum('nij,nj->ni', M[b1][:, :, :3], V) + M[b1][:, :, 3]; V = (Q * w0[:, None] + Q2 * w1[:, None]) / s[:, None]
        me.vertices.foreach_set('co', (V @ np.array(G2B)[:3, :3].T).astype('f').ravel()); bpy.context.collection.objects.link(c); c.hide_render = True; objs.append(c)
    bpy.ops.object.select_all(action='DESELECT')
    for c in objs: c.hide_set(False); c.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]; bpy.ops.object.join(); objs[0].name = label; bpy.context.view_layer.update(); objs[0].hide_render = True; return label
if __name__ == '__main__':
    everyone(); hats(); weapons(); h, D = anims(); L = []
    w = {'slash': ['GunMachete'], 'carry': ['PropBrick'], 'shield': ['PropShield']}
    for a, (s, n, _) in h.items():
        for f in ((0, n // 2) if a in ('walk', 'run', 'slash', 'die', 'load') else (n // 4,)):
            if a == 'die' and f == 0: f = 5
            L.append(posed(['Cop'] + (w.get(a, ['GunAK']) if a not in ('stroll', 'sprint', 'idle', 'stun', 'cheer', 'die', 'guns', 'load', 'drive') else []), D[s + f], f'{a} {f}'))
    preview.sheet(L, '/home/user/p1.jpg', 7, 260, spp=16, yaw=.75, pitch=.1)
