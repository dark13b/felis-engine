"""Run with Blender --background --factory-startup --python export.py -- CLI DIRECTORY."""
import bpy
import json
import sys
import math
import subprocess
from pathlib import Path
from mathutils import Quaternion, Vector

cli, output = sys.argv[sys.argv.index("--")+1:]
out = Path(output)
out.mkdir(parents=True, exist_ok=True)
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start = 1
scene.frame_end = 451
bpy.ops.object.select_all(action='SELECT')
bpy.ops.object.delete(use_global=False)
basis = Quaternion((1,0,0), math.pi/2)
objects = []
materials = []

def material(i, rgb):
    m = bpy.data.materials.new("Coat %02d" % i)
    linear = [((x/255+0.055)/1.055)**2.4 for x in rgb]
    m.diffuse_color = (*linear,1)
    m.use_nodes = True
    shader = m.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (*linear,1)
    shader.inputs["Roughness"].default_value = 0.82
    return m

def primitive(i, part):
    if part['ear']:
        bpy.ops.mesh.primitive_cone_add(vertices=8,radius1=1,radius2=0,depth=2)
        obj = bpy.context.object
        obj.data.transform(basis.inverted().to_matrix().to_4x4())
    else:
        bpy.ops.mesh.primitive_uv_sphere_add(segments=20, ring_count=12)
        obj = bpy.context.object
        for poly in obj.data.polygons:
            poly.use_smooth = True
    obj.name = f"Felis.{i:03}"
    obj.data.materials.append(materials[part['paint']])
    obj.rotation_mode = 'QUATERNION'
    return obj

with subprocess.Popen([cli, 'model'],stdout=subprocess.PIPE,text=True) as proc:
    for row in proc.stdout:
        tick, colors, parts = json.loads(row)
        if not objects:
            materials = [material(i,c) for i,c in enumerate(colors)]
            objects = [primitive(i,p) for i,p in enumerate(parts)]
        for obj, part in zip(objects,parts,strict=True):
            obj.location = basis @ Vector(part["center"])
            x,y,z,w = part["rotation"]
            q = basis @ Quaternion((w,x,y,z))
            if q.dot(obj.rotation_quaternion) < 0:
                q.negate()
            obj.rotation_quaternion = q
            obj.scale = part["radii"]
            for path in ('location','rotation_quaternion','scale'):
                obj.keyframe_insert(data_path=path,frame=tick//4+1)
    if proc.wait() or tick != 1800:
        raise RuntimeError("Incomplete trace")

scene.frame_set(1)
bpy.ops.wm.save_as_mainfile(filepath=str(out/"Felis001.blend"),compress=True)
bpy.ops.export_scene.gltf(filepath=str(out/"Felis001.glb"),export_format='GLB',
    export_animations=True,export_force_sampling=False,export_animation_mode='SCENE')
print("FELIS EXPORT",len(objects),tick)

sys.path.insert(0,str(Path(__file__).resolve().parent))
from merge_clip import merge
merge(out/"Felis001.glb")
