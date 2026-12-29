# Unlimited wardrobe, input and HUD checks

These are PC options. They do not change the server protocol or save-game format.

## Community Edition wardrobe

The validated S3CI v1 container supplies vertex streams in metres. Mesh role 0
is clothing and role 1 supplies the skin cut. Keep the local Arm or Leg
material on the second mesh so skin tones and stamps remain local. When
long trousers or sleeves omit a limb, use the other limb's skin atlas
with the covered limb's garment rig, then try a mounted native donor if
neither limb is available. Rebuild the remote palette after attaching
accessories or extra skin. Use the
local rig and the nearest donor weights when joints cannot be mapped by name.
An accessory with no matching retail model can borrow a local renderer with a
private diffuse binding. A missing donor, unsupported slot or invalid payload
leaves the corresponding replacement unavailable.

Cloth motion is approximate. A spring driven by the remote pose displaces
vertices according to distance below the highest bind vertex. The rope flag
selects a different falloff. This does not implement collision constraints,
or guarantee matching bone weights and placement for all custom models.
The integrated character shader also reduces cloth self-shadow in gameplay
while preserving world occlusion and the separate dressing-room treatment.

## Controls and presentation

The active pad reserves Down briefly for the two-stick chord. Release of a
short ordinary tap forwards one Down. No automatic bail trigger remains.
Keep gameplay gesture input away from live front-end navigation. Stretch the
four local Stilwater clips to twice the old duration by quaternion interpolation.
The new rate is based on the playback report. Exact source timing remains unverified. Scenic retains a path cursor and uses recorded pace, takeoff and
board flags to drive normal inputs. It cannot reproduce every AI trick.

Classic uses its stored anchor and Rail owns its placement. Preserve legacy
renderer indices, skip retired choices on input and migrate old profiles
without dropping the placements. Grid steps are fractions of the viewport.
Player heading and map rotation are separate. Peer marker smoothing is for
presentation only. Challenge marker previews illustrate the route colours
and direction in 2D. Actual world indicators still use the mounted packs.

## World music

The mounted World projects have a different graph from the song catalogues.
Choose the branch nearest neutral and end the pass at the first repeat or
section boundary. Entries in the two iPod playback sections share a run of
sample nodes. The queue uses a separate identifier range and a separate
preference. The game still streams samples from the mounted discs. The
ambient queue does not reproduce the dynamic event logic of the donor games.
The song card uses the original chyron timeline after HUD layout.

## Reproduction

Run the core library tests filtered to ce_receive, hud_theme, music_player,
user_steering_preempts and unlimited_animations::gestures. Run the PC
pants_drop tests and validate the combined character shader with Naga.
For the ignored audio test set SKATE1_TEST_ROOT, SKATE2_TEST_ROOT and
SKATE3_TEST_ROOT to the local disc images and run
`cargo test -p skate2-audio --lib world_cues_have -- --ignored`.
It checks both sections of all 29 cue entries and their first stream
references. A zero song number is reserved in the original 53-entry
table and section lookup is one-based.

## Release checks

Use a loopback host and a stock Community Edition peer. Mount Skate 2
on the peer for one run and remove its mount for the next. Use a synthetic
high-contrast hat, shoes and deck so a missing replacement is visible.
The separate attachment probe uses deliberately oversized test geometry
for a skin cut under full-length trousers and a separate ear prop. Verify
the skin application result, the new leg in the remote pose, and the
independent material. These checks establish that the parts reach the
renderer. They cannot establish the fit of every authored garment.

During development, exercise Play with all four menu packages and both
Studio layouts. Check all nine Classic anchors at 115% text, original
scoring at screen edges, and the ambient source and volume controls.
The original Play screen retained stale entries, and a San Van scene
looked into a bright wall. Hide unused picker rows and skip that shot.
The mounted Skate 3 menu bank resolves 18 named core cues. Skate 1 still
uses indexed pause-bank slots. Silent runs do not judge audible parity.

The installed release was built with the Windows release script.
SHA-256 `46A16C66667FDCFDAE5EE2DE86036FEE2F4C99D56B6119C40C4B3AC932120D89`.
Both S3CE mount cases displayed the procedural hat, shoes and deck.
The additional run applied the secondary Feet cut to a profile with no
Leg component and drew a separate Piercings prop. The Skate 1 scene,
gameplay and ambient music diagnostics exited successfully. The ambient
menu queued four and 25 entries respectively. Focused tests passed for
27 core cases, two hotkey cases, seven isolated HUD checks and one
mounted audio check. The combined garment shader passed Naga validation.

The exact moving T-shirt shadow, gesture timing against source playback,
physical controller input across all live menus, jitter under real network
loss and complete panel parity remain visual playtest items.
