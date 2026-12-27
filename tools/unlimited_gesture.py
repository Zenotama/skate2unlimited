"""Bake an approved armature action to an Unlimited D-pad slot."""
bl_info = {
    "name": "Skate 2 Unlimited Gesture",
    "author": "Skate 2 Unlimited",
    "version": (1, 0, 0),
    "blender": (3, 6, 0),
    "location": "File > Export > Unlimited Gesture",
    "category": "Import-Export",
}

import math
import struct
from pathlib import Path

import bpy
from bpy_extras.io_utils import ExportHelper
from mathutils import Matrix, Quaternion, Vector


def tracks(obj, torso, fingers):
    """Map the loaded packed rig or an armature named for Skate's full rig."""
    bones = {b.name.lower(): b for b in obj.pose.bones}
    packed = "l-upperarmtwist1" in bones
    spine = ("spine", "spine1", "spine2")
    names = {}
    if torso:
        names.update(zip((2, 3, 4), spine))
        names.update({6: "neck", 8: "head"})
        if not packed:
            names.update({5: "spine3", 7: "neck1"})
    for prefix, side, shoulder, start in (("r-", "right", 9, 49), ("l-", "left", 13, 32)):
        if packed:
            # Sample the last twist segment to include roll down the limb.
            arm = [prefix + b for b in ("clavicle", "upperarmtwist2", "foretwist1", "hand")]
        else:
            arm = [side + b for b in ("shoulder", "arm", "forearm", "hand")]
        names.update(enumerate(arm, shoulder))
        if fingers:
            for digit, (kind, offset) in enumerate(zip(
                    ("thumb", "index", "middle", "ring", "pinky"), (0, 3, 6, 10, 14))):
                if packed:
                    base = prefix + ("thumb1" if not digit else "finger" + str(digit))
                    # The 64-bone rigs animate the index separately and
                    # group the last three fingers under Finger2.
                    if digit >= 3 and base not in bones:
                        base = prefix + "finger2"
                    # Two phalanges map to three. The distal bend is shared.
                    names[start + offset] = base
                    names[start + offset + 1] = base + "1"
                else:
                    for joint in range(3):
                        names[start + offset + joint] = side + "hand" + kind + str(joint + 1)
    missing = [names[i] for i in (10, 11, 12, 14, 15, 16) if names[i] not in bones]
    if missing:
        raise ValueError("Missing arm joints " + ", ".join(missing))
    selected = {i: bones[n] for i, n in names.items() if n in bones}
    # Infer handedness and vertical from the skeleton, independent of the
    # object's display rotation or unit scale in the Blender scene.
    def point(name):
        if name not in bones:
            raise ValueError("Missing reference joint " + name)
        return bones[name].bone.head_local

    up = (point("head") - point("spine")).normalized()
    left = (selected[14].bone.head_local - selected[10].bone.head_local).normalized()
    front = left.cross(up)
    if front.length < 0.5:
        raise ValueError("Degenerate shoulder or spine reference")
    front.normalize()
    basis = Matrix((left, front.cross(left), front)).to_quaternion()
    # The packed Xbox rigs face down the negative depth axis. A rotation
    # alone cannot correct handedness. Reflect directions and conjugate
    # rotations by the same reflection, keeping the left/right labels.
    flip_depth = (packed and "l-toe0" in bones and "l-foot" in bones
                  and front.dot(point("l-toe0") - point("l-foot")) < 0)

    def vector(delta):
        v = basis @ delta
        if flip_depth:
            v.z = -v.z
        return v

    rest = {i: p.bone.matrix_local.to_quaternion().inverted() for i, p in selected.items()}
    correction = {}
    split = set()
    for i in (10, 14):
        # Despite its name, rig_Tpose has lowered arms and bent elbows.
        # Use the arm, forearm and hand pivot differences measured in the
        # native reference pose so both A and T source rigs align.
        sign = 1 if i == 14 else -1
        target = (Vector((sign * .1925, -.2247, .0293)),
                  Vector((sign * .1406, -.1637, .1111)))
        for j in (i, i + 1):
            first = selected[j].parent if packed else selected[j]
            last = selected[j + 1]
            if packed and j == i:
                last = last.parent
            direction = vector(last.bone.head_local - first.bone.head_local)
            if direction.length < 1e-5:
                raise ValueError("Degenerate rest arm")
            correction[j] = target[j - i].normalized().rotation_difference(direction.normalized())
        correction[i + 2] = correction[i + 1]
        if flip_depth:
            # Align the palm independently of the forearm twist, using
            # index and grouped finger pivots in the two rest poses.
            prefix = "l-" if sign > 0 else "r-"
            if all(prefix + key in bones for key in ("finger1", "finger2")):
                wrist = point(prefix + "hand")
                index = vector(point(prefix + "finger1") - wrist)
                group = vector(point(prefix + "finger2") - wrist)

                def palm(along, across):
                    x = along.normalized()
                    z = x.cross(across).normalized()
                    if z.length < .5:
                        raise ValueError("Degenerate hand reference")
                    return Matrix((x, z.cross(x), z)).transposed().to_quaternion()

                source = palm((index + group) * .5, index - group)
                target_palm = palm(Vector((sign * .081, -.037, .033)),
                                   Vector((-sign * .001, .017, .072)))
                correction[i + 2] = source @ target_palm.inverted()
    for start, hand in ((32, 16), (49, 12)):
        for offset in (0, 3, 6, 10, 14):
            for joint in range(3):
                correction[start + offset + joint] = correction[hand]
            if packed and start + offset + 1 in selected:
                split.add(start + offset + 1)

    # Omitted joints (e.g. an extra spine or neck segment) remain at their
    # in-game rotation. Remove locomotion above each selected chain.
    slots = {bone.name: i for i, bone in selected.items()}
    parent = {}
    for i, bone in selected.items():
        ancestor = bone.parent
        while ancestor and ancestor.name not in slots:
            ancestor = ancestor.parent
        parent[i] = slots[ancestor.name] if ancestor else None
    ids = sorted(set(selected) | {i + 1 for i in split})
    identity = Quaternion()
    inverse = basis.inverted()

    def change(bone, inv_rest):
        q = basis @ bone.matrix.to_quaternion() @ inv_rest @ inverse
        return Quaternion((q.w, -q.x, -q.y, q.z)) if flip_depth else q

    def sample():
        model = {i: change(p, rest[i]) @ correction.get(i, identity) for i, p in selected.items()}
        result = {}
        for i, bone in selected.items():
            if parent[i] is not None:
                previous = model[parent[i]]
            elif bone.parent:
                previous = change(bone.parent, bone.parent.bone.matrix_local.to_quaternion().inverted())
            else:
                previous = identity
            q = (previous.inverted() @ model[i]).normalized()
            if i in split:
                result[i] = result[i + 1] = identity.slerp(q, 0.5)
            else:
                result[i] = q
        return [result[i] for i in ids]

    return ids, sample


def bake(scene, obj, first, last, torso=True, fingers=True):
    if obj is None or obj.type != 'ARMATURE':
        raise ValueError("Select an armature")
    fps = scene.render.fps / scene.render.fps_base
    frames = round((last - first) * 60.0 / fps) + 1
    if not 2 <= frames <= 1200:
        raise ValueError("Select at least two samples and less than 20 seconds")
    ids, sample = tracks(obj, torso, fingers)
    out = bytearray(struct.pack("<4sBBH", b"S2G1", len(ids), 60, frames))
    out.extend(ids)
    saved = scene.frame_current, scene.frame_subframe
    previous = [Quaternion() for i in ids]
    try:
        for k in range(frames):
            t = min(last, first + k * fps / 60.0)
            scene.frame_set(math.floor(t), subframe=t - math.floor(t))
            for i, q in enumerate(sample()):
                if not math.isfinite(q.magnitude) or abs(q.magnitude - 1) > 0.001:
                    raise ValueError(f"Invalid rotation at frame {t} on joint {ids[i]}")
                if previous[i].dot(q) < 0:
                    q.negate()
                previous[i] = q
                out.extend(struct.pack("<4f", q.x, q.y, q.z, q.w))
    finally:
        scene.frame_set(saved[0], subframe=saved[1])
    return bytes(out)


class ExportUnlimitedGesture(bpy.types.Operator, ExportHelper):
    """Bake the scene range on the active armature to up, down, left or right.s2g"""
    bl_idname = "export_scene.unlimited_gesture"
    bl_label = "Export Unlimited Gesture"
    filename_ext = ".s2g"
    filter_glob: bpy.props.StringProperty(default="*.s2g", options={'HIDDEN'})
    torso: bpy.props.BoolProperty(name="Spine, neck and head", default=True)
    fingers: bpy.props.BoolProperty(name="Fingers", default=True)

    def execute(self, context):
        scene = context.scene
        try:
            data = bake(scene, context.active_object, scene.frame_start, scene.frame_end,
                        self.torso, self.fingers)
            Path(self.filepath).write_bytes(data)
        except (OSError, ValueError, RuntimeError) as exc:
            self.report({'ERROR'}, str(exc))
            return {'CANCELLED'}
        self.report({'INFO'}, f"Exported {data[4]} tracks at 60 Hz")
        return {'FINISHED'}


def menu(self, context):
    self.layout.operator(ExportUnlimitedGesture.bl_idname, text="Unlimited Gesture (.s2g)")


def register():
    bpy.utils.register_class(ExportUnlimitedGesture)
    bpy.types.TOPBAR_MT_file_export.append(menu)


def unregister():
    bpy.types.TOPBAR_MT_file_export.remove(menu)
    bpy.utils.unregister_class(ExportUnlimitedGesture)


if __name__ == "__main__":
    register()
