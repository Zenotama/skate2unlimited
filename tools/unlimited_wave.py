"""Build an original, editable wave on a minimal gesture rig in a fresh Blender scene."""
import math
import bpy
from mathutils import Quaternion, Vector


def make_rig():
    rig = bpy.data.armatures.new("Gesture")
    obj = bpy.data.objects.new("Wave", rig)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")

    def joint(name, parent, start, end):
        b = rig.edit_bones.new(name)
        b.head, b.tail = start, end
        if parent:
            b.parent = rig.edit_bones[parent]

    previous = None
    y = 0.96
    for name, height in zip(("Spine", "Spine1", "Spine2", "Spine3", "Neck", "Neck1", "Head"),
                            (.12, .12, .12, .12, .06, .06, .21)):
        joint(name, previous, (0, 0, y), (0, 0, y + height))
        previous, y = name, y + height
    for side, sign in (("Left", 1.), ("Right", -1.)):
        last = "Spine3"
        x = 0.02
        for part, length in zip(("Shoulder", "Arm", "ForeArm", "Hand"), (.16, .29, .25, .11)):
            joint(side + part, last, (sign * x, 0, 1.44), (sign * (x + length), 0, 1.44))
            last, x = side + part, x + length
        for i, name in enumerate(("Thumb", "Index", "Middle", "Ring", "Pinky")):
            base = Vector((sign * (x if i else x - .07), (i - 2) * .022, 1.44))
            last = side + "Hand"
            for k, length in enumerate((.04, .026, .019), 1):
                end = base + Vector((sign * length, 0 if i else -length * .65, 0))
                current = side + "Hand" + name + str(k)
                joint(current, last, base, end)
                last, base = current, end
    bpy.ops.object.mode_set(mode="POSE")
    return obj


def turn(obj, name, axis, degrees, frame):
    p = obj.pose.bones[name]
    basis = p.bone.matrix_local.to_quaternion()
    p.rotation_mode = 'QUATERNION'
    p.rotation_quaternion = basis.inverted() @ Quaternion(axis, math.radians(degrees)) @ basis
    p.keyframe_insert(data_path="rotation_quaternion", frame=frame)


def example():
    obj = make_rig()
    scene = bpy.context.scene
    scene.render.fps = 30
    scene.render.fps_base = 1.
    scene.frame_start, scene.frame_end = 1, 81
    y = (0, 1, 0)
    for f, lift, wave in ((1, 0, 0), (15, 1, -1), (23, 1, 1), (31, 1, -1),
                          (39, 1, 1), (47, 1, -1), (55, 1, 1), (63, 1, 0), (81, 0, 0)):
        turn(obj, 'LeftArm', y, 72 - 4 * lift, f)
        turn(obj, 'LeftForeArm', (1, 0, 0), -12, f)
        turn(obj, 'RightArm', y, -72 + 76 * lift, f)
        turn(obj, 'RightForeArm', y, 82 * lift + 13 * wave, f)
        turn(obj, 'RightHand', y, 16 * wave, f)
        turn(obj, 'Head', y, -5 * lift, f)
    scene.frame_set(23)
    return obj


if __name__ == "__main__":
    example()
