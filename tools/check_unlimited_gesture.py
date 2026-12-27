"""Exercise the exporter with a locally supplied packed armature and original motion.

Run Blender in background mode with --python-exit-code 1 --python this_script
followed by -- and paths to the existing rig add-on directory and rig file.
"""
from pathlib import Path
import math
import struct
import sys
import tempfile

import bpy
from mathutils import Quaternion

sys.dont_write_bytecode = True
addon, filename = sys.argv[sys.argv.index("--") + 1:]
sys.path.insert(0, addon)
sys.path.insert(0, str(Path(__file__).resolve().parent))
import sr2_anim_blender_io as io
import unlimited_gesture as g

rig = io.load_sr2_packed_rig(filename)
obj = io.create_armature_from_sr2_packed_rig(
    bpy.context, rig, "Probe", 1., .04, "CHILD_POS", False)
g.register()
scene = bpy.context.scene
scene.render.fps = 30
scene.render.fps_base = 1.
scene.frame_start = 1
scene.frame_end = 106


def key(name, frame, axis, angle):
    bone = obj.pose.bones[name]
    bone.rotation_mode = "QUATERNION"
    q = bone.bone.matrix_local.to_quaternion()
    bone.rotation_quaternion = q.inverted() @ Quaternion(axis, math.radians(angle)) @ q
    bone.keyframe_insert(data_path="rotation_quaternion", frame=frame)


for f, h in [(1, 0), (13, 1), (34, 1), (45, .78), (55, 1), (82, 1), (96, .1), (106, 0)]:
    for side, sign in [('L-', -1), ('R-', 1)]:
        key(side + 'UpperArmTwist1', f, (0, 0, 1), sign * 86 * h)
        key(side + 'ForeTwist', f, (0, 0, 1), sign * 17 * h)
        key(side + 'Hand', f, (0, 0, 1), -sign * 12 * h)
        key(side + 'Finger21', f, (1, 0, 0), -18 * h)
    key('Spine1', f, (1, 0, 0), -5 * h)

scene.frame_set(16, subframe=.25)
data = g.bake(scene, obj, 1, 106, True, True)
assert abs(scene.frame_current_final - 16.25) < .001
magic, n, hz, count = struct.unpack_from('<4sBBH', data)
ids = list(data[8:8 + n])
assert magic == b'S2G1' and hz == 60 and n == 43
assert len(set(ids)) == n and set(ids) <= set(range(2, 17)) | set(range(32, 66))
assert count == 211 and len(data) == 8 + n + 16 * n * count


def sample(frame, bone):
    return struct.unpack_from('<4f', data, 8 + n + 16 * (frame * n + ids.index(bone)))


for i in (10, 11, 14, 15, 39, 56):
    assert math.dist(sample(0, i), sample(60, i)) > .05
    assert math.dist(sample(0, i), sample(210, i)) < .001
for i in (39, 56):
    assert sample(60, i) == sample(60, i + 1)
assert g.bake(scene, obj, 1, 106, False, False)[4] == 8
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'up.s2g'
    assert bpy.ops.export_scene.unlimited_gesture(filepath=str(path)) == {'FINISHED'}
    assert path.read_bytes() == data
g.unregister()
