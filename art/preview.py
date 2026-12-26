"""Contact sheet of finished models, rendered in Blender with Cycles."""
from lib import *
TMP = f'/tmp/pv{os.getpid()}.jpg'
def detail_nodes():
    """Give the Blender materials the same surface detail that the game uses."""
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../web/tex/detail.jpg')
    if not os.path.exists(p): return
    layers = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'layers.txt')).read().split(); im = bpy.data.images.load(p); im.colorspace_settings.name = 'Non-Color'
    for n, (lay, rep, ns, var, ro, me, we) in MATS.items():
        b = bpy.data.materials[n]; t = b.node_tree; P = t.nodes['Principled BSDF']; N, L = t.nodes, t.links
        if n == 'card':
            f = os.path.join(os.path.dirname(p), 'leaves.webp'); u = N.new('ShaderNodeAttribute'); u.attribute_name = 'uvp'; k = N.new('ShaderNodeVectorMath'); k.operation = 'MULTIPLY_ADD'; k.inputs[1].default_value = (1, -1, 0); k.inputs[2].default_value = (0, 1, 0); L.new(u.outputs['Vector'], k.inputs[0]); x = N.new('ShaderNodeTexImage'); x.image = bpy.data.images.load(f); L.new(k.outputs[0], x.inputs[0]); a = N.new('ShaderNodeVertexColor'); a.layer_name = 'col'; q = N.new('ShaderNodeVectorMath'); q.operation = 'MULTIPLY'; L.new(x.outputs[0], q.inputs[0]); L.new(a.outputs[0], q.inputs[1]); L.new(q.outputs[0], P.inputs['Base Color']); L.new(x.outputs[1], P.inputs['Alpha']); continue
        if n in ('glow', 'magma', 'lamp'):
            a = N.new('ShaderNodeVertexColor'); a.layer_name = 'col'; L.new(a.outputs[0], P.inputs['Emission Color']); P.inputs['Emission Strength'].default_value = 4; continue
        i = layers.index(lay); tc = N.new('ShaderNodeTexCoord'); mp = N.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = (rep,) * 3; L.new(tc.outputs['Object'], mp.inputs[0]); L.new(mp.outputs[0], (fr := N.new('ShaderNodeVectorMath')).inputs[0]); fr.operation = 'FRACTION'
        sc = N.new('ShaderNodeVectorMath'); sc.operation = 'MULTIPLY_ADD'
        # Box projection with a picture that holds many layers: pick the cell after wrapping.
        geo = N.new('ShaderNodeNewGeometry'); vt = N.new('ShaderNodeVectorTransform'); vt.convert_from, vt.convert_to, vt.vector_type = 'WORLD', 'OBJECT', 'NORMAL'; L.new(geo.outputs['Normal'], vt.inputs[0]); ab = N.new('ShaderNodeVectorMath'); ab.operation = 'ABSOLUTE'; L.new(vt.outputs[0], ab.inputs[0]); sx = N.new('ShaderNodeSeparateXYZ'); L.new(ab.outputs[0], sx.inputs[0]); sp = N.new('ShaderNodeSeparateXYZ'); L.new(fr.outputs[0], sp.inputs[0])
        def cmp(a, c): q = N.new('ShaderNodeMath'); q.operation = 'GREATER_THAN'; L.new(a, q.inputs[0]); L.new(c, q.inputs[1]); return q.outputs[0]
        def mix(f, a, c): q = N.new('ShaderNodeMix'); L.new(f, q.inputs[0]); L.new(a, q.inputs[2]); L.new(c, q.inputs[3]); return q.outputs[0]
        xz = cmp(sx.outputs[0], sx.outputs[1]); top = N.new('ShaderNodeMath'); top.operation = 'GREATER_THAN'; L.new(sx.outputs[2], top.inputs[0]); top.inputs[1].default_value = .7
        u = mix(xz, sp.outputs[0], sp.outputs[1]); v = mix(top.outputs[0], sp.outputs[2], sp.outputs[1]); u = mix(top.outputs[0], u, sp.outputs[0])
        cb = N.new('ShaderNodeCombineXYZ'); L.new(u, cb.inputs[0]); L.new(v, cb.inputs[1]); L.new(cb.outputs[0], sc.inputs[0]); sc.inputs[1].default_value = (.98 / 6, .98 / 6, 0); sc.inputs[2].default_value = ((i % 6 + .01) / 6, 1 - (i // 6 + .99) / 6, 0)
        tx = N.new('ShaderNodeTexImage'); tx.image = im; L.new(sc.outputs[0], tx.inputs[0]); sr = N.new('ShaderNodeSeparateColor'); L.new(tx.outputs[0], sr.inputs[0])
        a = N.new('ShaderNodeVertexColor'); a.layer_name = 'col'; m = N.new('ShaderNodeMapRange'); L.new(sr.outputs[2], m.inputs[0]); m.inputs[3].default_value = 1 - var; m.inputs[4].default_value = 1 + var
        ao = N.new('ShaderNodeVertexColor'); ao.layer_name = 'ao'; k = N.new('ShaderNodeVectorMath'); k.operation = 'SCALE'; L.new(a.outputs[0], k.inputs[0]); L.new(m.outputs[0], k.inputs[3]); L.new(k.outputs[0], P.inputs['Base Color'])
        bp = N.new('ShaderNodeBump'); bp.inputs['Strength'].default_value = min(1, ns * .5); bp.inputs['Distance'].default_value = .02 / rep; L.new(sr.outputs[2], bp.inputs['Height']); L.new(bp.outputs[0], P.inputs['Normal'])
def sheet(names, path, cols=4, size=420, spp=40, yaw=.6, pitch=.32, bg=(.55, .58, .62)):
    detail_nodes(); s = bpy.context.scene; s.cycles.samples = spp; s.cycles.use_denoising = True; s.view_settings.view_transform = 'AgX'
    w = s.world; w.use_nodes = True; w.node_tree.nodes['Background'].inputs[0].default_value = (*bg, 1); w.node_tree.nodes['Background'].inputs[1].default_value = .75
    sun = bpy.data.lights.new('sun', 'SUN'); sun.energy = 4; sun.angle = .03; sun.color = (1, .9, .76); so = bpy.data.objects.new('sun', sun); so.rotation_euler = (.75, .25, -.7 + yaw); s.collection.objects.link(so)
    cam = bpy.data.cameras.new('c'); co = bpy.data.objects.new('c', cam); s.collection.objects.link(co); s.camera = co; cam.lens = 70
    q = bpy.data.meshes.new('floor'); q.from_pydata([(-99, -99, 0), (99, -99, 0), (99, 99, 0), (-99, 99, 0)], [], [(0, 1, 2, 3)]); fl = bpy.data.objects.new('floor', q); s.collection.objects.link(fl); fm = bpy.data.materials.new('floor'); fm.use_nodes = True; fm.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.22, .2, .18, 1); q.materials.append(fm)
    s.render.resolution_x = s.render.resolution_y = size; s.render.image_settings.file_format = 'JPEG'; from PIL import Image, ImageDraw; ims = []
    for n in names:
        o = bpy.data.objects[n]; o.hide_render = False; o.hide_set(False); bb = np.array([v[:] for v in o.bound_box]); lo, hi = bb.min(0), bb.max(0); c = Vector((lo + hi) / 2); r = np.linalg.norm(hi - lo) / 2; fl.location.z = min(lo[2], 0) - .002
        d = Vector((sin(yaw) * cos(pitch), -cos(yaw) * cos(pitch), sin(pitch))); co.location = c + d * r * 4.3; co.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler(); s.render.filepath = TMP; bpy.ops.render.render(write_still=True); o.hide_render = True
        im = Image.open(TMP).convert('RGB'); ImageDraw.Draw(im).text((8, 6), n, fill=(255, 255, 255)); ims.append(im.copy())
    rows = -(-len(ims) // cols); S = Image.new('RGB', (cols * size, rows * size))
    for i, im in enumerate(ims): S.paste(im, (i % cols * size, i // cols * size))
    S.save(path, quality=88)
