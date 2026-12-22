# Skate 3 tricks that could be added to Skate 2 mode

This audit compares the 269 retail Skate 2 scoring identifiers in [the native catalog](../../crates/skate2-core/src/physics/player/output/conditioning/scoring/catalog.rs) with the 332 TU3 identifiers in [the Skate 3 catalog](../../vendor/skate3-engine/crates/skate-core/src/scoring/catalog.rs). The comparison excludes Unlimited's custom table. Every Skate 2 identifier appears in Skate 3. Skate 3 adds 63 scoring identifiers, including variations and transitions that share one set of controls.

| TU3 IDs | Count | Family | Scope for Skate 2 mode |
| --- | ---: | --- | --- |
| 269–276 | 8 | Frontside and backside darkslides, including nose, tail and double-support variants | Include confirmed grinds. Test the basic backside and frontside slides before adding contact variants and grab combinations. |
| 277–296 | 20 | Kickflip, heelflip and shuvit underflips, including nollie and multi-flip entries | Include upright underflips. Begin with kickflip and heelflip reversals. |
| 297–320 and 331 | 25 | In-air dark catches, including the late-flip variant | Exclude as playable standalone tricks. An inverted board orientation may be an internal approach state for a darkslide when the current grind prediction has a valid rail or ledge. |
| 321–324 | 4 | Dark-to-light flips and shuvits | Consider only as exits from an established darkslide. |
| 325–330 | 6 | Directional darkslide exits | Keep inside the grind system. These are exit directions, not six additional input gestures. |

EA's original description names darkslides and underflips as new in Skate 3. The catalog comparison accounts for the individual variants and transition records. [EA's Skate 3 overview](https://www.ea.com/en-gb/games/skate/skate-3?isLocalized=true)

## Where the existing code helps

- **Underflips.** Skate 3's [gesture mapping](../../crates/skate2-core/src/physics/modes/skate3/input/gesture_mapping.rs) adds the `U_` prefix to a selected mirrored gesture. Its [motion monitor](../../crates/skate2-core/src/physics/modes/skate3/graph_host/motion_tricks.rs) consumes the request after the initial flip begins. Its [animation attribute](../../vendor/skate3-engine/crates/skate-core/src/animation/skeleton_input/extended_attributes.rs) marks the underflip's board contact. The Skate 2 bridge should begin with native Skate 2 takeoff and landing, then add the midair reversal and a foot-contact pose timed to the deck. Reuse TU3 scoring data via the existing [catalog adapter](../../crates/skate2-core/src/physics/player/output/conditioning/scoring/skate3_catalog.rs). Test regular, goofy and nollie input, correct reversal direction, a missed input window and a normal upright catch.
- **Grind-only darkslides.** The authored Skate 3 mode already has a [darkslide grind family](../../crates/skate2-core/src/physics/modes/skate3/physics/grind_chromosome.rs) and connected exits. The earlier [TU3 comparison](../skate-3-physics/07-verifying-against-tu3.md) reproduced a kickflip into a darkslide at the University ledge. In Skate 2 mode, gate inversion on the predicted rail or ledge, verify upside-down deck contact, then let the grind collector score it. Keep the inversion local to a candidate grind and cancel it on a miss. Open-air and flatground tests should yield no dark catch or dark-flip score.
- **Trick Guide.** The current guide opens the Skate 2 career attribute database and reads Skate 2 scene clips. A new guide entry can use a verified compatible local clip or a procedural preview. Scoring-table import on its own cannot install new controls, motion, or a matching guide demonstration.

## What this says about Unlimited's existing moves

- **Frontside 180 No-Comply** has retail ID 230 in both games. The Unlimited change connects the push and frontside input to the physical plant and rotation. The existing backside and 360 scoring entries do not establish that every variant has a complete control and motion path. Audit those paths before adding more IDs.
- **No-Comply Shuvit, Pressure Flip, Primo, Railflip, Rollo, Casper, Truckstand and Truckstand Fingerflip** have no matching retail scoring IDs in either catalog. Skate 3's ordinary grab fingerflips are separate shared entries, available as pose and hand-release references for Truckstand Fingerflip.
- Skate 3's board-contact animation attributes suggest a useful shared model for future tricks. Tag the frame when the foot hooks, the hand releases or the catch occurs. Keep the physics event and the live pose synchronized. That would improve underflips and hand-assisted tricks, and is a better foundation for an original impossible than reusing a kickflip's roll angle.

The catalog and mode trace in this audit establish porting routes. The follow-up [Skate 2 Plus](skate2-plus.md) mode adds optional underflips and darkslides while retaining the original Skate 2 mode.
