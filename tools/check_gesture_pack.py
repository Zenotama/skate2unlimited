"""Validate the editable pack and compare every action with the bundled game inputs.
Run in background Blender with Unlimited.blend open.
"""
import math
from pathlib import Path
import struct
import sys

import bpy

sys.dont_write_bytecode = True
tools = Path(__file__).resolve().parent
sys.path.insert(0, str(tools))
from unlimited_gesture import bake

pack = tools.parent / "crates/skate2-core/src/unlimited_animations/pack"
obj = bpy.data.objects["Unlimited"]
scene = bpy.context.scene
previous = obj.animation_data.action
try:
    assert {a.name for a in bpy.data.actions} == {p.stem for p in pack.glob("*.s2g")}
    assert len(bpy.data.actions) == 12
    for action in bpy.data.actions:
        obj.animation_data.action = action
        first, last = map(int, action.frame_range)
        data = bake(scene, obj, first, last)
        expected = (pack / (action.name+".s2g")).read_bytes()
        assert data == expected, action.name
        count = data[4]
        assert count == 45
        rotations = list(struct.iter_unpack("<4f", data[8+count:]))
        # Check each joint against the preceding sample, including wrists.
        # Snapping into a T and intentional lag jumps are the fastest cues.
        angle = max(math.degrees(2*math.acos(min(1., abs(sum(a*b for a,b in zip(q,r))))))
                    for q,r in zip(rotations,rotations[count:]))
        limit = 30 if action.name in {"disconnected", "lag_spike"} else 18
        assert angle < limit, (action.name, angle)
        # Shoulder tracks used to be identities. Both blades should move,
        # even if one hand is the stationary target of the other.
        slots = data[8:8+count]
        for joint in (9, 13):
            samples = rotations[slots.index(joint)::count]
            first_q = samples[0]
            assert any(abs(sum(a*b for a,b in zip(first_q, q))) < math.cos(math.radians(.5))
                       for q in samples), (action.name, joint)
        if action.name == "slow_clap":
            def gap(tick):
                scene.frame_set(first+tick)
                hands = [obj.pose.bones[side+"Hand"] for side in ("Left", "Right")]
                return abs(hands[0].head.x-hands[1].head.x)
            for strike in (39,83,125):
                assert .025 < gap(strike) < .07, (strike,gap(strike))
                assert gap(strike-6) > .20 and gap(strike+9) > .19, strike
        print(action.name, last-first+1, "samples, maximum step", round(angle, 2))
finally:
    obj.animation_data.action = previous
