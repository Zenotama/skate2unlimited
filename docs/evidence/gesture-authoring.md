# Custom gestures in Skate 2 Unlimited

## Unlimited gesture set

Open **Edit Skater → Skate Style → Gestures** and cycle **Gesture Set** to
**Unlimited**. This works with just Skate 2 installed. Pick a preset or
highlight a direction and use left or right to cycle through all twenty.
The highlighted action loops with a short rest. Continue to save. Tap one
D-pad direction on its own in free roam, online Freeskate, a challenge
lobby or a live online round. You can also taunt while waiting for your turn.

| Preset | Up | Right | Left | Down |
|---|---|---|---|---|
| Taunts | Cry About It | Slow Clap | Double Bird | Choke Artist |
| Spot Crew | Count It | Bankroll | That Was Filthy | Film This |
| Glitches | Disconnected | Rage Quit | Pants Check | Lag Spike |
| Respect | Thumbs Up | Salute | Chest Bump | Take a Bow |
| Heckle | Ha Ha! | Middle Finger | You Crazy? | Neck Slice |

Respect and Heckle revisit the names from the retired social set with
original Blender choreography. The new actions occupy indices 12 through
19. Existing assignments keep their indices. Earlier twelve-action builds
cannot load bindings to these newer indices. Choose an earlier preset
and save before rolling back.

The game ships all twenty original actions in the executable. Each set
retains its own bindings. The native Skate 2 choices and the previously
saved Skate 3 choices stay in their existing fields. A separate
`SK82_PC::UnlimitedGestures` leaf stores activation and the four new
assignments in up, down, left, right order. Saved skater slots now use
`SKR2` and the loader also accepts earlier `SKR1` slots. An older executable
cannot read a new slot. Switching away from Unlimited restores any loose
D-pad overrides described below.

These are upper-body performances. Chest Bump is a solo chest tap and
pop. Take a Bow bends through the spine while the feet stay on the board.
Bankroll and Rage Quit mime props,
Pants Check leaves the clothing setting alone, Lag Spike leaves the network
alone, and the lower body continues skating through Disconnected. Hand
contact can vary with the skater's build. Online receivers see the animation
as it plays through the normal pose stream. Seeing another skater perform it
does not put the clip in the receiver's gesture menu or cosmetics cache.

### Motion and hand posing

The revised pack uses a separate shoulder, elbow and wrist solve on each
side. Curved paths carry velocity through intermediate keys and preserve
deliberate holds. The chest turns into the reach, the head leads a change
of focus and the hand can finish turning after the elbow. The two hands
share timing where contact matters. Disconnected and Lag Spike retain
their deliberate freezes. In Edit Skater, fractional display frames blend
the adjacent 60 Hz rotation samples. Gameplay and the online pose stream
use the same baked samples at simulation ticks.

Each finger bends relative to its own starting direction. The thumb moves
across the palm for the fist, stays clear during claps and changes pressure
during the controller mime. The hand shapes are authored for the neutral
rig. There is no runtime collision solver for different hand or arm sizes.

### Edit the twenty actions

Open `Unlimited.blend` in Blender 5.2. Select the Unlimited armature and
choose an action in the Action Editor. Match the scene end to the selected
action's last key before exporting. The source and the baked clips live in
`tools/make_gesture_pack.py` and
`crates/skate2-core/src/unlimited_animations/pack` respectively.

To regenerate the pack, run these from the repository root. Use an empty
output folder. The second command verifies the saved actions against the
bundled clips, including checks for shoulder movement, angular steps and hand spacing
at each of the three claps.

```sh
blender --background --factory-startup --python-exit-code 1 --python tools/make_gesture_pack.py -- output
blender --background output/Unlimited.blend --python-exit-code 1 --python tools/check_gesture_pack.py
```

For repeatable editor footage, set `SKATE2_DIAGNOSTIC_GESTURE_CAPTURE`
to a comma-separated list of zero-based catalog indices in an Edit Skater
diagnostic run with a capture path. The selected previews advance at
30 fps for up to 96 frame requests each. Normal previews use elapsed time.

## Try a loose action

1. Close the game and create `custom/gestures` beside `skate2-pc.exe`.
2. Copy one exported action to that folder as `up.s2g`, `down.s2g`, `left.s2g` or `right.s2g`. Back up a previous file before replacing it.
3. Start the game, enter free roam, online Freeskate or an online challenge lobby, and tap that direction alone. The action plays once. Tap again to replay it.
4. To restore the usual gesture, move that file out and restart. Unassigned directions keep their usual behavior. Edit Skater continues to show the underlying preset.

## Edit the sample wave

The optional tool bundle contains an original `Wave.blend` made in Blender 5.2 and its exported `up.s2g`. Open the scene, select the Wave armature, and play frames 1 through 81. Adjust the RightArm, RightForeArm and RightHand keys to change the wave. Save a copy before exporting. The scene uses a simple upper-body rig with named joints and no game data. The source script `tools/unlimited_wave.py` builds the same action in an empty Blender scene.

## Make an action

Install `tools/unlimited_gesture.py` using **Preferences → Add-ons → Install from Disk** in Blender and enable **Skate 2 Unlimited Gesture**. The add-on contains no models, skeletons or animations.

Select an armature that uses the full Skate joint names or the packed armature created by the existing SR2 Blender rig tool. The exporter needs a head, spine and both arm chains. Animate in Pose Mode using the rig's original rest pose. Keep the first and last poses relaxed. Object-level motion and bone translation or scaling are ignored. The game retains control over movement, feet, hips and board.

Set the scene frame rate and start and end frames for the desired action. Keep it under 20 seconds. In **File → Export → Unlimited Gesture (.s2g)** choose the destination above. Disable **Spine, neck and head** for an arms-only pose, or **Fingers** to retain the normal hand pose. The exporter samples evaluated rotations including constraints. The player blends the edges of the action during gameplay. Check the result in game, particularly wrist roll and contact between hands. A different character's proportions can change those contacts.

## Online behavior

Unlimited previously excluded every lobby whose game type was a challenge.
This left the original Skate 2 gesture bound to the same direction in control.
The custom player and the native input filter now share the assigned
directions whenever the online simulation is running and the local skater
has control. The game keeps menu, chat and spectator inputs. D-pad Up
opens an accepting activity proposal. Other assigned directions still
work while that prompt is visible. Bumper combinations keep their normal
functions.

The sender applies rotations to the local presentation skeleton before native correction and pose publication. Other players receive the ordinary skater pose stream. They need no Blender installation, gesture pack or new message type. The pose stream does not contain a reusable action file. Recordings and live poses cannot recover the original editable action. The server's custom wardrobe item transfer is separate.

## Challenge lobby regression

On loopback, the previous client logged stock gestures while pinned in Own
the Spot and S.K.A.T.E. with the Unlimited set selected. Neither client
logged any custom poses. Repeat with two clients on the same server, using
`SKATE2_TRACE_GESTURES=1`, `SKATE2_TRACE_ONLINE=1` and four-frame presses
of 1, 2, 4 and 8 separated by 205 ticks in `SKATE2_DIAGNOSTIC_LIVE_BUTTONS`.
Trigger the challenge after lobby skate. Check for custom poses both before
and after the round starts, including while waiting for another player.

The rebuilt host and guest started all four assigned actions during both
rounds with no stock pinned gesture events. Regular and full-city Freeskate
also played all four. In a separate S.K.A.T.E. lobby, a spectator with an
empty gesture directory saw the host extend and lower their arms. On both
clients in full-city Freeskate, opening the hub stopped gesture input and
closing it restored the bindings. These checks cover Unlimited on loopback.
They did not require a protocol change.

## Checks

`tools/check_unlimited_gesture.py` uses an externally supplied rig loader and rig. In background Blender, pass the loader directory and rig filename after `--`. The script creates a temporary original action, samples a 30 fps timeline at 60 Hz, and checks duration, finger splitting, arm rotation, track filtering, restoration of the timeline position and identical export through the menu operator. Run on a fresh scene. The Rust tests cover invalid files, joint bounds, playback and control handling.

For isolated tests set `SKATE2_GESTURE_DIR` to a directory of local actions and enable `SKATE2_TRACE_GESTURES=1` to trace playback. The game loads the library once. Diagnostic variables are optional.

## Reference frames and compatibility

This is an Unlimited authoring feature. The runtime reads the presentation skeleton's bind pose and joint parents. Despite its name, the 148-joint `rig_Tpose` record in `SkaterPresentationDB.abin` places the elbow below the shoulder and the hand forward of the elbow. The exporter uses the left and right arm-to-elbow and elbow-to-hand offsets averaged after lateral reflection. It rotates those directions onto the source rest axes before applying the animated deltas. This is an approximation for other skeletons. A native bind probe of the sample put the raised hand at 1.69 m and the other at 0.93 m at frame 45.

In silent loopback Freeskate, the host alone loaded an original 43-track two-arm action built on the packed rig. The stock Rust Port spectator showed the rise and return in New San Van. On whole_university the S3CE spectator with Skate 2 mounted showed the same motion. The only custom item uploaded for CE was a 328,240-byte fitted pants item. CE's rig and remote interpolation can affect the appearance of individual fingers. These checks cover the live animation path, without claiming exact finger parity or compatibility with an external editor's native file format.

A second Unlimited client with an empty action directory spectated the same action in full-city Freeskate and showed the rise and return. The offline sample wave was checked at simulation tick 149 with the right hand by the head. These are visual checks on loopback and offline. Internet latency and the other clients' gesture-authoring tools were outside the test.

### Bundled action checks

For the first pack, Blender 5.2 reopened all twelve actions and reproduced the embedded files
byte for byte. An Edit Skater diagnostic cycled the Up row through the
catalog and exercised all three presets and all four direction rows.
The four assigned actions in a separate probe matched the gameplay pose
when sampled against the same Skate 2 bind pose and base animation.

An isolated codec check sampled each action for 190 ticks on the Skate 2
presentation skeleton, with one acknowledged pose per frame. For each
tick, the probe filled the normal scale, rotation and translation lanes,
used `FrameSender` and `FrameReceiver`, then compared normalized rotations
on joints 2–16 and 32–65. The maximum error across the twelve actions was
under 0.107 degrees for the revised gestures. This measures quantization alone. Network sampling,
packet loss, different rigs and interpolation can change the visible pose.

In three separate loopback Freeskate sessions, an Unlimited host triggered
Disconnected from a saved Up binding with no loose actions. The S3CE
spectator with Skate 2 mounted, the stock Rust Port spectator and the
second Unlimited spectator each showed the arm extension, hold and return
to idle. This verifies one live gesture on each client. The moves travel
as part of the skater's pose, independently of any clothing transfers.

After revising the actions, the same three loopback pairings showed Slow
Clap on the receiving side. Spectator captures confirm the arm motion
and return to skating. They do not resolve individual finger contacts.
The Edit Skater comparison uses the same camera and 30 fps sampling
for Double Bird, Slow Clap, Bankroll and Rage Quit in both builds.

### Social action checks

The twenty-action Blender library re-exported every bundled clip byte
for byte, including the twelve existing clips. The validation script
checked both shoulder tracks and limited the maximum rotation step on
each new action to 18 degrees per 60 Hz frame. The two new sets of four
bindings survived a profile round trip and played the same poses in
the editor and simulation probes on the neutral rig. The codec check
above measured under 0.106 degrees of quantization error on all eight
new actions.

Both presets and all eight actions were captured in Edit Skater. In three
separate loopback sessions, Thumbs Up was visible on a second Unlimited
client, the standard Rust Port and S3CE with Skate 2 mounted. The captured
views show the extended thumb and curled fingers. Only Thumbs Up was
checked on remote clients. The S3CE view also shows a clothing mismatch
at the waist, outside the scope of the gesture changes.
