# Unlimited physics and styles

These additions use the native port and the installed retail animations.

## How to play

Choose **Realistic** under **Physics Settings**. It works without linked Skate 3 data. Grind Assist starts at 70. At 0 the capture radius is 18% of the original, at 100 it is the original radius. X resets the slider. Realistic changes rolling resistance, grade acceleration, compression response and wheel vibration. A single axle landing receives a larger boost to the original wheel impact input. This uses existing audio samples.

Scraping, grinding and hard impacts wear the local deck in Realistic mode. Automatic wear lasts until deck replacement or the end of a session. Board Wear in Edit Skater can override the visible wear from Fresh through 100%. The cosmetic override leaves automatic damage tracking intact. A force bail with both triggers and both stick clicks snaps the deck when the wipeout starts. Other breaks require an impact.

**Living World** is independent of physics. Traffic looks farther ahead and pedestrians anticipate approaching riders earlier. Ambient skaters favor longer eligible branches with authored trick events. Their camera distance limit increases by a quarter. Challenge AI retains its normal path scoring.



## Edit Skater

**Edit Style** has separate selections for kickflip, 360 flip, varial heelflip, FS pop shuvit, manual, nose manual, nose brake, BS and FS feeble, BS smith, BS tailslide, BS Board, stalefish, Christ air, rocket air, hard landing and stationary idle. Preview sequences sample the original animation clips in place. Speed, trajectory, nearby rails and landing physics are provided only in gameplay. Options control the local created skater's Skate 2 motion graph. Native pro actors keep their own choices. Selections are shared by local created skater models.

| Retail choice | Additional variants available in Edit Style |
| --- | --- |
| Kickflip | Mark Gonzales, Mike Carroll |
| 360 flip | Mark Gonzales, Jerry Hsu |
| Varial heelflip, manual | Jason Dill |
| FS pop shuvit, nose brake | Mike Carroll |
| Nose manual | Jason Dill, Jerry Hsu, Mike Carroll |
| BS and FS feeble, BS smith, BS tailslide | Mike Carroll |
| BS Board, stalefish | Mark Gonzales |
| Christ air, rocket air | Danny Way |
| Hard landing | Jerry Hsu, Danny Way |
| Stationary idle | Mark Gonzales, Jason Dill, Jerry Hsu, PJ Ladd, Mike Carroll (two poses) |

Some retail variants change only the takeoff or the hold. For example, 360 flips have separate entry clips and a shared cycle. No new athlete motion was generated.

**Running Mount** and **Air Mount** appear with the existing Animations.big. Auto inherits Beta Off-Board Transitions. Retail and October explicitly choose that transition bank. The running mount preview alternates left and right foot entries.

**Outfits** has six slots per skater model. Browse with left and right to preview, then choose Wear Outfit to apply. Save Outfit writes the equipped clothes into the selected slot, even when a different outfit is being previewed.

Fabric Wear uses a shading effect for washing and fraying, including simulated tears. Stubble is adjustable in Face Details. Board includes Standard, Football, Shaped, Old School and Cruiser. Shape affects the rendered outline and its shadow, leaving wheelbase, collision and truck physics alone.

## Custom stationary pose and BS Board

Default and AggressiveOrLoose come before Still in the riding idle graph. On a local custom skater with a pro idle selected, an uninterrupted riding idle of more than three seconds can now take the original Still transition to Random. Entry also checks speed below 0.1, no input and slope below five degrees. Moving before reaching a stop can affect the timing. The game supplies the animation and its recovery.

The HUD calls the backside boardslide BS Board. Its retail blend is b_bs_slideboard. The center uses the retail selector for both balance heights. The left and right lean children directly name the standard clips, so a Gonzales selection aliases those leaves to gonz_gr_bslidehdgrb_bs_hi and gonz_gr_bslidehdgrb_bs_lo. The substitution is restricted to the local custom skater and the ungrabbed BS Board. A focused harness checked the high and low alias lookup. A full rail approach was not reproduced.

## Evidence and boundaries

The retail OnBoard.abin scan found 1,988 distinct clip names. All 44 preview choices across the 17 rows resolve. The 15 selector-backed rows cover 44 non-push type 8 controller records. Kickflips use named phase blends in the original motion graph. Stationary idles come from the eight entries grouped in generated_motion_load_data.rs, including both Mike Carroll idle variants. The normal idle selection preserves the game's random choice. No named off-board pro walk/run bank or separate pro powerslide was established in this scan.

Comparing the October companion and retail OffBoard.abin by name and raw clip record payload found 34 changed or additional records. They cover stair descents, drops and four mount clips. The right-foot running entry has 15 October frames and 12 retail frames, both at 30 fps. The left entry and both airborne mounts also have differing payloads. The October editor idle is a separate 501-frame clip. Existing alias tables handle the retargeting. No additional archive is required.

Cut Activities.big already registers its seven-export vault. MondoCorp and the October pedestrian companion have separate validation. These existing imports were retained. No speculative activity, dialogue, level, or career event was added.

## Storage and verification

The save root holds unlimited-world.txt (assist and Living World), skate2-trick-styles.txt (ordered indices), skate2-mounts.txt (two two-bit choices) and outfit-{model}-{slot}.bin (FIT1). Realistic uses physics value 2 in the normal PC gameplay chunk. The profile round-trip check exercised all three modes in memory using a scratch profile. Older executables may reject mode 2, so switch back to Skate 2 before downgrading.
