"""Picture of the secret builds, as black shapes or (with "color") as they are. python shapes.py out.jpg [color]"""
from lib import *
bpy.ops.wm.open_mainfile(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'plomo-assets.blend'))
s = bpy.context.scene; COLOR = len(sys.argv) > 2
if COLOR: import preview; preview.detail_nodes()
for o in list(s.objects): o.hide_render = True
A = np.array(G2B); G = Matrix(A.tolist()); I = G.inverted()
def put(n, M, x):
    o = bpy.data.objects[n].copy(); s.collection.objects.link(o); o.hide_render = False; o.hide_set(False); o.matrix_world = G @ T(x, 0, 0) @ R('Y', .45) @ M @ I
    if not COLOR: o.data = o.data.copy(); o.data.materials.clear(); o.data.materials.append(BK)
BK = bpy.data.materials.new('bk'); BK.use_nodes = True; BK.node_tree.nodes.clear(); e = BK.node_tree.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (.004, .001, .004, 1); u = BK.node_tree.nodes.new('ShaderNodeOutputMaterial'); BK.node_tree.links.new(e.outputs[0], u.inputs[0])
g = 6.2
put('TParca', T(0, 0, 0), 0); put('HParca', T(0, .45, 0), 0); put('Guadana', T(-.75, 2.25, .85) @ R('Z', .28), 0)
K = S(1.18); put('TCerbero', K, g)
for x, y, z, r in ((-.62, 1.62, .62, -.5), (0, 1.95, .72, 0), (.62, 1.62, .62, .5)): put('HCerbero', K @ T(x, y - .12, z) @ R('Y', r), g)
put('TPuerta', T(0, 0, 0), 2 * g); put('HPuerta', T(0, 2.05, 0), 2 * g)
put('TTitan', T(0, 0, 0), 3 * g); put('HTitan', T(0, 2.08, 0), 3 * g); [put('ArmTitan', T(q * 1.12, 3.0, .05) @ R('X', .1), 3 * g) for q in (-1, 1)]
put('TSolNegro', T(0, 0, 0), 4 * g); put('HSolNegro', T(0, 2.35, 0) @ R('X', .3), 4 * g); put('AnilloNegro', T(0, 2.35, 0) @ R('Z', .7) @ S(.72), 4 * g)
w = s.world; w.use_nodes = True; w.node_tree.nodes['Background'].inputs[0].default_value = (.23, .02, .06, 1); w.node_tree.nodes['Background'].inputs[1].default_value = 1
cam = bpy.data.cameras.new('c'); co = bpy.data.objects.new('c', cam); s.collection.objects.link(co); s.camera = co; cam.type = 'ORTHO'; cam.ortho_scale = 5 * g; co.matrix_world = G @ T(2 * g, 2.9, 40) ; co.rotation_euler = (radians(84), 0, 0); co.location.z += 3.4
if COLOR:
    co.rotation_euler = (radians(80), 0, 0); co.location.z += 3.2; w.node_tree.nodes['Background'].inputs[0].default_value = (.20, .17, .24, 1); w.node_tree.nodes['Background'].inputs[1].default_value = 1.1
    sun = bpy.data.lights.new('sun', 'SUN'); sun.energy = 4.2; sun.angle = .04; sun.color = (1, .88, .72); so = bpy.data.objects.new('sun', sun); so.rotation_euler = (.85, .15, .55); s.collection.objects.link(so)
    q = bpy.data.meshes.new('fl'); q.from_pydata([(-99, -99, 0), (199, -99, 0), (199, 99, 0), (-99, 99, 0)], [], [(0, 1, 2, 3)]); fl = bpy.data.objects.new('fl', q); s.collection.objects.link(fl); fm = bpy.data.materials.new('fl'); fm.use_nodes = True; fm.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.12, .085, .10, 1); q.materials.append(fm)
s.render.resolution_x = 2000 if COLOR else 1800; s.render.resolution_y = 560 if COLOR else 480; s.cycles.samples = 40 if COLOR else 8; s.cycles.use_denoising = COLOR; s.view_settings.view_transform = 'AgX' if COLOR else 'Standard'; s.render.image_settings.file_format = 'JPEG'; s.render.filepath = '/tmp/shapes_raw.jpg'; bpy.ops.render.render(write_still=True)
from PIL import Image, ImageDraw, ImageFont
im = Image.open('/tmp/shapes_raw.jpg').convert('RGB'); d = ImageDraw.Draw(im); f = ImageFont.truetype('/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf', 32 if COLOR else 150)
for i, n in enumerate(('La Parca', 'Cerbero', 'Puerta del Mictlán', 'El Titán', 'Sol Negro')):
    if COLOR: d.text((200 + i * 400, 530), n, font=f, fill=(255, 215, 140), anchor='mm', stroke_width=2, stroke_fill=(30, 8, 14))
    else: d.text((180 + i * 360, 262), '?', font=f, fill=(255, 181, 46), anchor='mm', stroke_width=5, stroke_fill=(42, 15, 20))
im.save(sys.argv[1], quality=92)
