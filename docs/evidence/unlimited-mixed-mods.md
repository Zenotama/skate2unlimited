# Unlimited mixed-mod city regression

This is a PC-only check for the Studio backdrop, local wardrobe switches and
online All of New San Van. Use two separate scratch save roots and an
isolated loopback server. No public sign-in or shared profile is needed.

## Changes to check

- Studio should leave the visible district, menu cues and playlist active
  with zero hidden front-end skaters in the mixer. The original park
  should load on demand when switching back. Confirm that a menu exit
  restores the world in either order.
- The saved CAC recipe is a snapshot of an earlier editor visit. For the
  local player, recompose fitted shirts, hoodies and lined tops from the
  saved choices on spawn. A missing catalogue or unknown top must leave
  the saved recipe usable. Changing the Clothing master should preserve
  individual choices. The same preferences must not rewrite peer recipes.
- A raised hood and a hat can occupy the same volume. One retail pairing
  measured 1.772 m at the hood and 1.783 m at the cap in bind space.
  Check the crown and back while retaining the projecting bill. Check
  a cropped tee from behind with fixed-waist trousers, plus raised denim
  with the tucked style. The vertex adjustments use the shared shadow and
  colour path. Bounds are cached on a mesh binding and expire with it.
- Studio editor descriptions should wrap at the measured text width.

## Repeatable route

Use the main-menu controls demo with a local input file named by
`SKATE2_DIAGNOSTIC_ROUTE`. Use one decimal frontend tick, a colon and a
hexadecimal controller mask or the word `capture` per line. Ticks must
be multiples of six. The file is read on those ticks so later steps can
be scheduled after loading. Use `--live-capture` for the output path,
`SKATE2_PROFILE_REDRAW=1` for elapsed redraw times,
`SKATE2_TRACE_FRONTEND_FADE=1` for the fade state and
`SKATE2_TRACE_FRONTEND_AUDIO=1` to log the hidden roster once. Set
`SKATE2_AUDIO_DUMP=NUL` for both clients and the server on Windows.

1. Host a public city on loopback with a saved crop, one cuff step on
   each leg, Clothing off and the skating effects disabled individually.
2. Use another profile with a long shirt, two cuff steps and the mods on.
   Open Play, Online and the lobby browser, then join the city.
3. Check both peers at spawn, try the pants shortcut on both, then
   open Challenge Map, Locations, Landmarks and teleport to The Stacks.
4. Open Edit Skater from pause, finish and return to skating. Quit to
   the front end. Check the Mods directory in both the city and front end.
5. Compare redraw timestamps across the route. Captures can add stalls,
   and an opaque fade value alone does not prove that the final composite
   is black while the menu is drawn on top.

## Coverage

The initial disabled client wore a cropped shirt until opening the editor.
Rebuilding from the saved choices corrected this at spawn. Enabling Clothing
again in the connected pause menu restored the remembered cut on the next
Edit Skater rebuild. The other peer retained a long tee. In the denim run the enabled client
reported two cuff steps locally and one remotely, both with live motion.
The disabled client produced no trouser motion updates. Its pants shortcut
left the outfit in place. The enabled player could drop and raise theirs.

The turntable caught crown intersections and both cropped and long tee
intersections missed from the front. The hat uses the detected roof height
to ease its crown, with less adjustment toward the bill. The cropped panel
uses the detected trouser height and a rounded waist profile. A separate
clearance adjustment accounts for the wider hip area of long cuts. These
are bounded visual adjustments, not a general cloth collision solver.

The real-data probe checked 16 cloth bindings across retail, beta and linked
wardrobes and six denim cuts with all 16 independent left/right cuff settings.
It verified finite positions in the inspected mesh for each combination.
The female Skate 3 track jacket, flannel jacket and sweatshirt retain the
base shape for six high/low thin morph targets without matching body zones.
The turntable sample covers selected combinations only.

A Studio view facing out beyond the boat in the Industrial district exposed
a solid pink plane. It is excluded from random menu shots. The destination
remains available in gameplay.

A subsequent pass used a hood and cap for the joining player, a female
cropped tee on the host and the previously generated overview cache.
The host started with the disabled mask `25883082996`. It covers Sidekick,
trouser motion, chain motion, pants drop, deck wear, Clothing, deck break,
animated graphics, node arrows, Spot, Hall of Meat and Sound. Being off
in this run is evidence of coexistence. It does not exercise every trigger
for every mod in a match.

### Sample inputs

For a 60 Hz demo with the city already listed first, the joining client
used these button presses. Keep one event per line and append later
events when the next screen is ready. The pause sequence assumes Save
Replay is unavailable and the first list item is Challenge Map.

```text
360:capture
396:1000
468:1000
720:1000
1020:1000
1416:capture
1512:c2
1620:capture
1692:c2
1932:10
2040:1000
2196:1000
2304:1000
2412:2
2448:2
2484:2
2520:2
2556:1000
2664:1000
2988:capture
3102:10
3174:2
3246:1000
3462:capture
3612:2000
3720:1000
3900:capture
4110:10
4182:1
4254:1000
4362:2
4398:1000
4758:capture
```

## Timing observations

During the Industrial pass, the joining client's longest redraws were 57 ms
at join, 43 ms on teleport, 327 ms entering Edit Skater, 213 ms on exit
and 456 ms returning to the menu. The original return sample was 699 ms.
Different district views and capture timing prevent a controlled speedup
claim. The initial setup redraw was still 3.38 seconds even with an overview
cache hit. The 99th percentile during the short city segment was 5.4 ms,
with a 44 ms outlier. These are diagnostic redraw intervals under capture,
not a gameplay FPS benchmark.

The join and travel fully opaque fades were about 865 and 709 ms respectively.
Both progressed to visible play. Editor and quit captures also showed
transient fades. No persistent black screen, unexpected disconnect or
softlock occurred on the tested route. Audio was routed silently and
checked via the mixer input trace. No listening test was performed.

After the final crown adjustment, the Downtown to University pass gave
70 ms at join, 41 ms on teleport, 283 ms entering Edit Skater, 212 ms
on exit and 251 ms returning to the menu. Setup still recorded a 3.45 s
redraw. The city sample had a 5.5 ms 99th percentile and a 39 ms peak.
Join and travel recorded opaque fades of 878 ms and 711 ms. Both hoods
were also rechecked in the editor from the front, side and rear.

## Loading and imported tops follow-up

### Loading

Timing the last controlled boot poll independently from the first menu
scene on Windows isolated 2.95–2.99 seconds in the poll. Choosing a district
took about 20 ms. With `SKATE2_TRACE_PEDESTRIANS=1`, the initial queue
started with 15 regular models and still had one waiting at update 1,800.
Each update used to sleep for a millisecond, including the countdown
between requests. The PC loading pump now calls the same updates without
those sleeps. Exact delivery still joins each worker on its due update
before dispatching the callback. No simulation frames are skipped.
`SKATE2_PROFILE_REDRAW=1` logs the update count and elapsed time.

The local player retains the joined catalogue across editor visits.
Recheck with newly mounted DLC or changed Skate 3 data. Archive identities
and ordering are compared, including replacement under the same path.
Profile and shop state still reload on entry. The local scene can be
reused only with matching recipe, graphics, component flags, mounts and
board settings. This shortcut keeps the registration and profile flow.
Independent room and animation reads can overlap, as can the Studio
district presentation and texture reads. GPU setup stays on the render
thread.

### Clothing

The English discs' skater Vault class `7f47ca62f4100f41` gives the female
Size row `eb261b591cb399d8` zone 0, minimum 0, maximum 0.5 and neutral
0.15 in Skate 2. Zone 1 is a face parameter. Skate 3 has a separate
Thin row `5cbca9c10f9f9361` at zone 1, default 0. The imported female
tops have both size and thin deltas. On the Skate 2 female model we
use the distance below the Size default, capped at the lower stop, as the
additional thin weight. This conservative mapping is a PC fit choice.
The linked Skate 3 female model keeps its independent controls.

With `SKATE2_GAME_ROOT` and `SKATE3_DATA` pointing at the discs and
`SKATE2_SAVE_ROOT` set to a scratch directory, run
`cargo test -p skate2-core --test unlimited_garment_fit --release -- --ignored`.
The test compares every position at both detail levels on each of the
three tops with Skate 3 at the corresponding weights. It also checks that
changing the second Skate 2 morph slot cannot drive thinness and that
no slim adjustment occurs at and above neutral.

The original sweatshirt showed skin through its shoulders on the Skate 2
head. Hiding only Rostral in a diagnostic capture isolated the source.
At maximum Size the front edge of the same mesh also crossed the fabric
below the collar. A local adjustment to the lower edge of that neck mesh
is shared between the colour and shadow vertex paths for this combination.
This is a PC fit correction for the linked sweatshirt on the Skate 2
female model. Front, side and rear editor captures at both ends of the
Size slider showed the shoulder and chest clear after the correction.

### Repeat run

Two silent clients used independent profiles and a loopback server with
the same hood/cap and cropped tee inputs as the earlier pass. The overview
cache was warm. Host and joiner completed 1,815 model updates in 25 and
27 ms respectively. The joining client completed the city route via The
Stacks, Edit Skater and Quit. Its longest diagnostic redraws in ms were

| Segment | Previous | Follow-up |
| --- | ---: | ---: |
| Initial setup redraw | 3452 | 672 |
| Join | 70 | 66 |
| Short city sample | 39 | 31 |
| Teleport | 41 | 41 |
| Enter editor | 283 | 247 |
| Leave editor unchanged | 212 | 88 |
| Return to menu | 251 | 305 |

The return used Downtown instead of University. The sampled camera angles
also vary. These are individual captured passes, and startup here measures
one redraw. These figures exclude the rest of the launch sequence.
No general gain on the return is established. The city p99 stayed at 5.5 ms. Opaque fades at join and warp
lasted about 871 and 709 ms. No persistent black screen was observed.
Switching themes in the menu still produced a 229 ms peak.

After the joining player quit, the host enabled Clothing and returned to
the editor twice. The local scene trace across all three host exits was
reuse, rebuild, reuse. The corresponding peaks were 68, 100 and 66 ms.
The settings and effects probes passed, as did the original 16 cloth
bindings and 96 cuff combinations. The garment test passed for 24
size, style and detail combinations. A separate before/after comparison
found only the six expected changes across 30 position checksums,
including unchanged linked Skate 3 controls and larger Skate 2 bodies.

The final release repeated the route. The two queues took 26 and 27 ms.
The joining client's peak setup redraw was 695 ms, join 69 ms, teleport
42 ms, editor entry 249 ms, unchanged exit 86 ms and return to Downtown
350 ms. The 99th percentile during the short city segment was 5.8 ms.
The remaining editor and main menu loads still block the render thread.

## Preparing pause destinations and the initial Studio backdrop

This is a PC scheduling change. On the earlier two-client route, the
return frame included 2,935 mesh uploads and 1,049 texture uploads for
one Downtown camera. Each trip should still get a fresh choice of location.

The PC client now prepares a Studio shot during controlled boot and on
Quit. On Edit Skater it prepares the room, lighting and animation bank.
Hovering for 75 ms qualifies, and a confirmation can start preparation
immediately. The session snapshots city transforms. A worker reads
the remaining locations and builds a resident scene using the same
creation context as city streaming. The window thread retains the
surface, resets the camera clock and applies the lens when the shot
becomes visible. The editor still opens the current save on entry and
checks for a changed gender or idle bank. The original park can decode
its geometry and textures concurrently.

Only one speculative scene can be in flight. Moving to another target
drops the receiver after the new hover qualifies. Leaving the menu gives
an in-progress fade two seconds to consume the result. A cancelled
handoff releases the resources on the worker. Changing the graphics
generation, dimensions, archive identities or linked Skate 3 data rejects
the old scene. An unavailable worker or failed preparation falls back to
the ordinary load. A fast selection can still wait for unfinished work.

### Reproduction

Use two separate scratch profiles, a loopback server and the same
hood/cap and cropped tee outfits as above. Enable
`SKATE2_PROFILE_REDRAW=1` and `SKATE2_TRACE_FRONTEND_FADE=1`. Choose
Studio, pin the joining client's diagnostic district with
`SKATE2_DIAGNOSTIC_STUDIO_WORLD=DIST_DownTown`, and use a warm overview
cache. Join full-city freeskate, travel to The Stacks, enter and leave
Edit Skater, then confirm Quit. Compare consecutive redraw timestamps
through the entire pause and return, including the time on the Quit row.
The Menu prepare logs distinguish build time from handoff wait.

In a cancellation pass the first prepared Downtown scene was discarded.
The player reopened the map, hovered Edit Skater, then selected Quit
again. A fresh shot took 258 ms to build. The handoff waited 6.5 µs.
The slowest redraw from leaving the map through return was 29.4 ms.

### Release comparison

The same scripted loop on the preceding release and this build gave the
following longest intervals between redraws on the Downtown client (ms).
These samples include diagnostic capture overhead. The district was
fixed and the camera positions varied. Each column is a single run.

| Phase | Previous | Prepared scenes |
| --- | ---: | ---: |
| First Studio backdrop redraw | 694.6 | 345.8 |
| Join full city | 68.7 | 68.8 |
| Teleport | 41.6 | 41.7 |
| Open Edit Skater | 248.9 | 204.6 |
| Close unchanged editor | 86.0 | 82.3 |
| Return to Studio | 350.4 | 40.2 |
| Switch to original park | 210.4 | 184.8 |

The first Studio redraw ended 1.37 s and 1.14 s into the respective
window traces. Process startup precedes these traces. The initial
presentation alone still took 585 ms on the new build. Join and teleport
fades stayed near 0.88 s and 0.71 s. The profile and skater work on
editor entry still ran during the covered transition.

The Downtown return built the next scene in 279 ms with a 6.6 µs wait.
The other client returned to BAM with a 477 ms build, 5.9 µs wait and
41.8 ms peak redraw. Its three editor visits peaked at 73, 71 and 62 ms.
It reused the skater on the first and third exits and rebuilt on the
second after enabling Clothing. Both clients left and the lobby closed.
Frame captures showed both returned menus. Cold caches, slower storage,
and immediate confirmation can change these results.

## Loading follow-up

These are PC scheduling changes. They retain the game data and completion
checks. The timings below measure a local pair of clients with warm storage.

- The window asks for the initial display sample count before compiling
  graphics pipelines. Startup and live changes share the same supported
  sample selection. Map pipelines can build alongside character pipelines
  and shadow setup on the same device and graphics profile.
- City streaming runs the presentation and texture collection moves in
  the existing bounded Rayon pool. Binding and proxy registration wait for
  both. During teleport preparation, after the normal focus pass, the
  resident loader can take two further steps if less than 2 ms have
  elapsed. A step is indivisible. Registration and the terrain, hull and
  presentation gates still run on the regular passes. Free skating keeps
  its normal update rate.
- Confirming Edit Skater in pause starts a worker with the catalogue,
  mounts, vault and shop inputs. It reads the profile and builds the skater
  during the fade. The worker scopes artwork to the preview thread.
  Acceptance checks registration and mounted sources before publishing.
  A lobby cancellation drops the pending result. New career creation
  and the fallback still use the synchronous path.
- The theme page prepares the other menu environment when absent. Cycling
  packages on Menu Style also anticipates the base-city override for Beta
  and Dev Kit. The same single worker and resource checks apply. Immediate
  switching can still wait for an unfinished scene.

### Test route

Repeat the two-client procedure above at the default 4× MSAA with
`SKATE2_TRACE_CITY_STREAM=1` and `SKATE2_TRACE_TRAVEL=1`. Time terrain
from the first location wait until the teleport or presentation gate.
Measure the fully covered period separately using consecutive presented
fade values. The route ends by switching UI Themes off and on at the
main menu. In a separate scratch session use
`SKATE2_DIAGNOSTIC_MSAA=0:1` and cycle right on Menu Style every 144
ticks through Original, Skate 1, Skate 3, Beta, Dev Kit and Studio. Check
for a single initial sample-count selection and a complete menu after
every change. Redraw time starts after renderer and client initialization.

### Measured results

One scripted pass per release on the same machine, with captures and
different random camera shots. The first three rows time the fully
covered screen. The remaining rows measure the longest redraw interval.

| Phase | Previous (ms) | Updated (ms) |
| --- | ---: | ---: |
| Join full city, covered | 888 | 713 |
| Teleport to The Stacks, covered | 708 | 594 |
| Open Edit Skater, covered | 398 | 171 |
| Open Edit Skater, peak | 243.6 | 36.1 |
| Editor exit without changes, peak | 82.4 | 81.6 |
| Toggle UI Themes off and on, peak | 197.7 | 29.4 |
| Return to Studio, peak | 43.0 | 49.1 |
| Initial Studio backdrop, peak | 368.7 | 401.6 |

The joining client spent 30 ms on shop data and 182 ms preparing
the profile and outfit during the fade. The menu worker prepared the
original park in 187 ms. The default 4× first presentation stayed close
to 27 ms on both releases. Initial GPU setup took 5.86 s on the new
build before the redraw trace began. The older trace did not measure
that stage independently. The first Studio draw remains a bottleneck.

A second 4× run without screenshot capture measured 724, 581 and
180 ms covered for joining, teleport and editor entry respectively.
Peak intervals were 75 ms for joining, 58 ms for teleport, 19 ms
entering the editor, 82 ms leaving it, 17 ms returning to Studio and
9 ms toggling themes. Initial GPU setup took 4.89 s and the initial
Studio backdrop peaked at 352 ms. The new timing trace separates
these costs from presenting the first frame.

The 1× run selected 1× immediately and took 23 ms in the first
presentation, avoiding the previous 4× to 1× rebuild. Peak intervals
for the six menu switches in the order above were 13, 8, 23, 34,
22 and 41 ms. All six rendered. These are local observations with
time to prepare between selections, not worst-case bounds.
