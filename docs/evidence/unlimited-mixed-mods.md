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
