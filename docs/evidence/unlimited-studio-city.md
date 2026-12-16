# Edit Skater Studio and New San Vanelona

These are new features in Unlimited. Their controls, fit limits, weather timing and map acceptance rules are design choices for the fork. They do not describe the original console game.

## Edit Skater

The entry menu now separates Body, Clothing, Accessories, Board, Style, Custom Graphics, Browse by game and Backdrop. Backdrop toggles Pete's room and a plain studio. The renderer sizes the translucent panel to the visible rows, draws a selection counter and help strip, and uses a four by four thumbnail grid for pooled merchandise. X cycles available sources in the pooled browser. The original game-specific route remains available. The grid still uses the installed catalog art, and item actions still delegate to the underlying color, wear and graphic screens. Returning through the menu stack preserves the parent cursor where possible. Filtering can change which items are available.

LT and RT rotate the skater again. The temporary orbit and zoom overrides have been retired. HUD at Screen Edges expands the footer across an ultrawide display and anchors the panel to the left. The same option moves the phone, side panels, projected menu wall, letterbox headings and prompts while keeping the original aspect of artwork and text. Graphic and tattoo adjust keep priority over the camera. The frontend and input logic live in skate2-core under session/edit_skater_*.rs and ui/edit_skater.rs. The PC overlay lives in marker_ui/studio.rs.

## Customization and movement

- Body Shape adds shoulder width, independent arm lengths and thigh sizes, and muscle bulk. Mesh changes are cosmetic and do not change collision or reach. Face controls include separate eye colors, brow tint, lips and blush.
- Belts add Oxblood, Olive Webbing, Checkerboard and Racing Stripe, with one bevelled silver frame. Earlier buckle choices display the same frame. Strap style appears above Finish. Finish is independent of Classic, Slim, Utility Web, Double Prong and Pyramid Studs. The widths, depths, keepers and hardware differ. The independent boxer layer remains on the hips while denim and belts travel together. Grips adds four cutouts, bolt variants, wheel colors and a custom image as a print or cutout.
- Custom Graphics has eight slots. The first four remain compatible with the original profile entries. Extra images use the PC extension. Select the layer with X in the source list for supported torso graphics. In Adjust, the D-pad changes width and height, triggers change opacity and X mirrors. The compact garment format reads earlier records.
- Tattoos support two layers per region, including the two new palm regions. X in the sources list selects the layer. In Adjust, X mirrors, left and right change ink and triggers change opacity. The decorated skin texture can reach 2048 pixels. Enlarging the working texture preserves more decal detail but cannot recover missing detail in the base skin.
- The movement menu reuses available clips. Relaxed and Restless change standing idle timing. Easy and Brisk adjust the walk blend, Athletic and Jog adjust the run blend, and the push menu includes additional style choices. Previews depend on which pro clips exist. Celebrate, Showboat and Reactions are gesture presets. No new motion capture was made.

## Challenge Map

The original map and teleport flow are active again. The collision survey and cursor are dormant. October Tour was an experimental six-stop sightseeing checklist using locations from Cut Activities. The tour is shelved, with no check-ins or buckle requirements. The original Cut Activities content remains available.

## Saving an outfit

A native recipe can use 8,192 bytes. Larger outfits keep their full recipe in a keyed SK82_PC extension alongside the compact fallback. Replacing a large outfit with a smaller one clears the extension. A client that only reads the native block may miss customizations on oversize outfits. The portrait cache hashes the full recipe separately.

## Rendering and weather

Coastal Fog and Passing Storm use the existing weather renderer. The storm changes over a five-minute cycle with the existing wet-surface response. Spring and Autumn affect foliage separately from frozen water. Material shading changes cover hair and cloth highlights, snow and frost, vegetation and puddle reflections. The renderer softens contact shadow boundaries, filters character textures, smooths high-contrast edges before drawing the HUD and uses hysteresis for pedestrian detail changes. It does not provide full temporal antialiasing, a new high-resolution texture pack or a global fix for scenery popping.

Bail wear builds over separate falls during the session. Clothing wear, fraying and board scratches are shading effects. There are no physical holes or cross-restart wear saves.

Weather Settings adds Vanilla, PC Clock, Fixed, 6x, 12x, 24x and 60x modes. Start Hour sets the fixed or accelerated origin. Accelerated time measures wall time since initialization or a settings change, so it continues while paused and starts over on launch. The directional light moves with the hour and the final scene pass grades daylight, twilight and night. The LB quick menu shows blue seven-segment 24-hour time inside the phone header when a mode is active. The custom sky uses the stock diffuse by day and a procedural dusk, night and dawn. Sunrise and sunset are fixed at 06:00 and 18:00. The moon is opposite the sun. This is a stylized 24-hour orbit with no lunar calendar or seasons. Existing cloud photos and the winter sky can obscure it. No new archives are required.

At dusk, incandescent, glare and vehicle light surfaces brighten. Highlights on high, reflective vertical surfaces approximate lit windows. The renderer budgets eight nearby pools or cones shared by vehicle headlights, guard flashlights and street glare positions. These are material effects on supported receiving surfaces. They have no shadow maps, guard hand props or per-building schedules.

The custom Edit Style previews sample OffBoard clips in the editor via the push preview rig. They use the selected movement rates. Main menu walls and prompts stay on the original projection when HUD at Screen Edges is active. The highest fitted waist is 1.033 in bind space. The underlayer tucks under the waistband, and the lower torso extends behind it.

The local deck break is custom presentation. It needs a board or wheel contact, a large change in deck velocity, and a wipeout within four ticks of the hit. Wheel contacts and truck flags take precedence over the deck-only estimate from tilt and incoming direction. Each end has a rigid axle, spin, velocity, gravity and bounce on a local impact plane. The halves are visual, without independent world collision bodies. A normal break ends on recovery. Replays use the intact model.

A recorded [plywood break](../../apps/skate2-pc/assets/audio/CREDITS.md) plays once when the local deck separates. Both controller backends pass the triggers and B through to normal gameplay. There are no dedicated throw or stomp controls.

## Male skater mesh boundaries

The stock 0.3.7 assembly in `session/edit_skater_record.rs` requires OuterTorso (slot 23) and disallows empty Pants (slot 15) through Remove. Assembly clears Leg (slot 1) and only repopulates it if the chosen bottoms request exposed legs. The fork's underwear selection is a replacement item with its own geometry.

Measured from the retail male LOD 0 triangle boundaries after welding coincident positions and converting local Y to bind height with `2*y + 0.8`.

| Component | Open edge height in metres | Topology |
| --- | --- | --- |
| Shirtless torso, 0000065803e387df | 1.025-1.055 | One waist ring of 24 vertices |
| Bare thigh-down legs, 0000115903e387df | 0.822-0.926 | Two separate upper rings, 18 vertices each |
| Bare knee-down legs, 0000058a03e387df | 0.598-0.607 | Two separate upper rings, 16 vertices each |

Both leg cuts have short-sock and long-sock variants. None of the six male leg choices closes the pelvis. Retro Shorts (0000115403e387df) and low-rise baggy jeans (00000af103e387df) match all 24 waist positions within 0.1 mm. The closest pair of vertices between the torso waist and the bare thigh rings is 12.9 cm apart. These are stock reference measurements before fit, morphs or animation.

The [shared boxer layer](unlimited-pants-waist-fit.md) has a continuous waistband and two fitted leg openings. The denim has a separate moving waistband.

## Current checks

- An isolated copy of the installed profile retained a 7,964-byte recipe after the slider exercise. A separate regression check saved and reloaded successive 8,192, 8,196, 9,724, 7,964 and 8,192 byte recipes. The exact reported crash did not recur. A 9,724-byte recipe round-tripped through profile encoding and was then replaced with the original shorter one.
- In a scratch game with the installed custom archives, the editor displayed at 1680 by 720 with the edges option both on and off. Captures covered grip print with alternate hardware, a rotated blank underside, movement settings, pause, the original map, and the LB phone at midnight. The classic map travel diagnostic returned to gameplay.
- Clock tests checked PC time against a 23:45 input, fixed hour rollover at midnight, advancement on each time scale and return to Vanilla.
- The former high-speed demo broke the board at tick 294 before contact. The revised demo ran 465 ticks without that false break. Focused impact tests check both ends of the board, release on recovery, no-contact deceleration and low-load contact. Separate input captures exercised movement previews, and 06:00, 18:00 and midnight. Test more outfits, terrain and NPC lighting in play.
- Three isolated contact checks passed, including a supported landing without a wipeout followed by an unrelated later bail. The release with the recorded snap completed the 394-tick hippie jump and 465-tick high-speed bail runs using isolated saves and the 18 custom archives.
- In the 1680 by 720 main menu captures the Select prompt held the same screen position with HUD at Screen Edges enabled and disabled. Belt preview showed Strap Style above Finish and no progression rows. The raised camo pants covered the plaid in the front view. Lowering the waist exposed the plaid without a visible opening in the rear view.

See [the day and night comparison](unlimited-day-night-comparison.md) for other games' systems and possible next steps.

## Earlier prototype checks, including since-retired camera and map

Release builds were exercised with the installed game data and a scratch copy of the 18 custom archives from Skate2New. Diagnostic sessions used isolated profiles. No new archive is needed. The original game, imports and existing optional archives remain external.

- The final camera test captured the initial view, turn and tilt, bumper zoom, and reset as separate frames. Moving the projection calculation after the camera transform fixed a zoom issue found in the first run. The same test switched the gesture catalog and selected Celebrate.
- The merged Bottoms grid showed 81 entries and the Skate 2 filter returned 30. Captures also covered the studio switch, body sliders, grip patterns, bolt heads, two different grip prints, a wood-revealing cutout, wheel picker, graphic slot five and both tattoo layers on one region.
- Two garment serialization checks and two city map checks passed in isolated Rust harnesses. Map tests cover water, slope, voids, map edges and clearing a pending confirmation on cancel, movement or recenter. This was not a full workspace test.
- The city survey reported 281 tiles and 6,745,273 square metres. The Waterfront cursor moved from X 786.09 and Z 882.53 to X 792 and Z 883. A preview returned Y -59.2575 and the second press returned to revealed gameplay. The game resolved six tour stops. The travel flow was exercised during Passing Storm and again with Autumn selected.
- Test further with mixed outfits and saves, extreme limb proportions, all wheel orientations, palm placement, the full tour unlock, long weather cycles and moving scenes. No frame-time comparison or exhaustive city clearance test has been made.
