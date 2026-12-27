"""Reopen both exported assets and compare animated object centres."""
import bpy
import sys
from pathlib import Path

out = Path(sys.argv[-1])
def positions():
    scene = bpy.context.scene
    points = []
    for tick in (1,106,306,451):
        scene.frame_set(tick)
        points.append([obj.matrix_world.translation.copy() for obj in
                       sorted(scene.objects, key=lambda o:o.name) if obj.type=="MESH"])
    assert all(len(p)==76 for p in points)
    assert (points[0][0]-points[-1][0]).length > 2
    return points

bpy.ops.wm.open_mainfile(filepath=str(out/"Felis001.blend"))
reference = positions()
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=str(out/"Felis001.glb"))
check = positions()
err = max((a-b).length for row,other in zip(reference,check) for a,b in zip(row,other))
print("GLB round trip max centre delta (m)", err)
assert err < 0.001
