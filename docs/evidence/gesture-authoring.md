# Custom gestures in Skate 2 Unlimited

## Try an action

1. Close the game and create `custom/gestures` beside `skate2-pc.exe`.
2. Copy one exported action to that folder as `up.s2g`, `down.s2g`, `left.s2g` or `right.s2g`. Back up a previous file before replacing it.
3. Start the game, enter offline free roam or online Freeskate, and tap that direction alone. The action plays once. Tap again to replay it.
4. To restore the usual gesture, move that file out and restart. Unassigned directions keep their usual behavior. Edit Skater continues to show the underlying preset.

## Edit the sample wave

The optional tool bundle contains an original `Wave.blend` made in Blender 5.2 and its exported `up.s2g`. Open the scene, select the Wave armature, and play frames 1 through 81. Adjust the RightArm, RightForeArm and RightHand keys to change the wave. Save a copy before exporting. The scene uses a simple upper-body rig with named joints and no game data. The source script `tools/unlimited_wave.py` builds the same action in an empty Blender scene.

## Make an action

Install `tools/unlimited_gesture.py` using **Preferences → Add-ons → Install from Disk** in Blender and enable **Skate 2 Unlimited Gesture**. The add-on contains no models, skeletons or animations.

Select an armature that uses the full Skate joint names or the packed armature created by the existing SR2 Blender rig tool. The exporter needs a head, spine and both arm chains. Animate in Pose Mode using the rig's original rest pose. Keep the first and last poses relaxed. Object-level motion and bone translation or scaling are ignored. The game retains control over movement, feet, hips and board.

Set the scene frame rate and start and end frames for the desired action. Keep it under 20 seconds. In **File → Export → Unlimited Gesture (.s2g)** choose the destination above. Disable **Spine, neck and head** for an arms-only pose, or **Fingers** to retain the normal hand pose. The exporter samples evaluated rotations including constraints. The player blends the edges of the action during gameplay. Check the result in game, particularly wrist roll and contact between hands. A different character's proportions can change those contacts.

## Online behavior

The sender applies rotations to the local presentation skeleton before native correction and pose publication. Other players receive the ordinary skater pose stream. They need no Blender installation, gesture pack or new message type. The action stays on the author's machine. Recordings and live poses cannot recover the original editable action. The server's custom wardrobe item transfer is separate.

## Checks

`tools/check_unlimited_gesture.py` uses an externally supplied rig loader and rig. In background Blender, pass the loader directory and rig filename after `--`. The script creates a temporary original action, samples a 30 fps timeline at 60 Hz, and checks duration, finger splitting, arm rotation, track filtering, restoration of the timeline position and identical export through the menu operator. Run on a fresh scene. The Rust tests cover invalid files, joint bounds, playback and control handling.

For isolated tests set `SKATE2_GESTURE_DIR` to a directory of local actions and enable `SKATE2_TRACE_GESTURES=1` to trace playback. The game loads the library once. Diagnostic variables are optional.

## Reference frames and compatibility

This is an Unlimited authoring feature. The runtime reads the presentation skeleton's bind pose and joint parents. Despite its name, the 148-joint `rig_Tpose` record in `SkaterPresentationDB.abin` places the elbow below the shoulder and the hand forward of the elbow. The exporter uses the left and right arm-to-elbow and elbow-to-hand offsets averaged after lateral reflection. It rotates those directions onto the source rest axes before applying the animated deltas. This is an approximation for other skeletons. A native bind probe of the sample put the raised hand at 1.69 m and the other at 0.93 m at frame 45.

In silent loopback Freeskate, the host alone loaded an original 43-track two-arm action built on the packed rig. The stock Rust Port spectator showed the rise and return in New San Van. On whole_university the S3CE spectator with Skate 2 mounted showed the same motion. The only custom item uploaded for CE was a 328,240-byte fitted pants item. CE's rig and remote interpolation can affect the appearance of individual fingers. These checks cover the live animation path, without claiming exact finger parity or compatibility with an external editor's native file format.

A second Unlimited client with an empty action directory spectated the same action in full-city Freeskate and showed the rise and return. The offline sample wave was checked at simulation tick 149 with the right hand by the head. These are visual checks on loopback and offline. Internet latency and the other clients' gesture-authoring tools were outside the test.
