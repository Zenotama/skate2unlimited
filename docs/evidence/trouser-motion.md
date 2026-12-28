# Trouser movement and the pants shortcut

The local controller owns the trick restriction and the decision to drop. Updated Unlimited peers receive the resulting pose. The saved outfit identifiers and skateboard physics stay unchanged.

## Motion

The surveyed bottoms lacked matching readable cloth effects. Selected loose cuts use damped thigh and shin responses to the skinned pose. Motion resets on discontinuities. The fitted waistband stays anchored. Shin tilt and deceleration lift each hem independently, up to 18 mm on straight hems or 15 mm on rolled cuffs with a 25 mm overlap. Color and shadow use the same garment fit.

The original-data probe checked finite primary mesh positions for all 16 paired rolls on each of six retail and beta bottoms. The tests exercise tilt, settling and rewind. The in-game checks use separate low and high waist profiles with unequal cuff rolls.

## Shortcut

Hold both stick clicks and tap D-pad Down to drop or raise supported pants. A separate boxer model and outer pants are required. The state lives on the active controller path and clears on a model switch or tick rewind. On recovery from each eligible wipeout, the owner rolls once using a random source separate from simulation. Options → Mods → Skater Effects → Pants Drop Chance defaults to 33%. Off disables automatic drops and keeps the shortcut. The other choices are 1%, 5%, 10%, 15%, 20%, 25%, 50%, 75% and 100%. Eligibility requires 6 to 180 simulation ticks, peak center of mass speed at most 7.5 m/s, and no Hall of Meat bail. The thresholds are a design choice.

The pose borrows the phone rig's arm reach and uses a forward bend for recovery. Feet and board stay on the game trajectory. One pass keeps the entire outer garment connected as it moves from the fitted pose to the ankles. The render recipe pairs the boxer with the retail thigh-down leg cut for the skater's tone and sock style. The color and shadow passes uncover that geometry as the pants fall. A skater without compatible legs and a separate boxer stays dressed and retains full input.

The controller filter consumes the chord and suppresses flicks, grabs, shoulder inputs and the two-button hippy jump while lowered. It leaves the left stick, single pushes, braking and menus available. It does not cancel an existing trick, change scoring rules, or prevent passive contact such as rolling onto a grind. The controller tests cover held clicks, releases, steering, pushes, recovery, mild versus hard falls and unsupported outfits.

## Dropped garment fit

This is an Unlimited rendering effect. The previous ankle draw discarded everything above 0.69 m in the fitted mesh, including the fly, waistband and belt. The color and shadow shaders now use the original cut to gather the legs and compress the rise while preserving the top 65 mm for the belt. Each cuff follows its own shin. The upper panels span the live shin positions and dip in the middle. This keeps the inseam connected and uses the ordinary garment texture coordinates throughout the motion.

The waist slides along the animated thighs and shins through the knee bend. The lining uses the same 72 samples as the belt, including when no belt is equipped. Three double-sided strips fold from the rim under the calves, with the cuff fabric tint and a darker recess. U offsets of 32, 36, 40 and 44 identify the fold rows. All four rows share a position and skin weights at rest. The material and shadow passes unfold them together.

The thigh mask opens just above the boxer seam and reveals more of the legs through the middle of the bend. This accounts for low waist settings at which the moving belt could uncover a gap before the thighs appeared. The fit is a visual approximation. It does not solve cloth collisions when the legs cross.

A mesh probe checked 216 double-sided quads, the wraparound seam, the UV row encoding and coincident rows at rest. Naga validated 15 character and three shadow entry points. Eight silent release runs used the live idle demo with `SKATE2_DIAGNOSTIC_PANTS=1`. Captures checked a low waist and asymmetric cuffs during lowering (169 ticks), at the ankles on and off the board (256), during recovery (369) and back at the selected fit (455). The midpoint views showed continuous thighs and a clear belt. Wide jeans, knee shorts and a beltless outfit also showed a lined waist at tick 256. These fit checks were local.

## Unlimited peers

The effects header reserves bits 4 through 27 for three normalized bytes (drop, hand reach and bend depth) and bit 28 for raising. A pose alone costs one effects word plus framing. At rest with pants up it costs zero. The state travels with each applicable snapshot, so a late join or a missed transition needs no replay of a trigger. Only the owner filters input. The portable stream for other games omits Unlimited effects. Older Unlimited readers may discard a whole effects sample containing these bits.

## Native checks

A silent release playtest used scratch saves at 60 simulation ticks per second. The diagnostic pants flag injects the same controller chord at ticks 154 and 340. A high waist hippy-spin run with the shortcut active at the jump stayed on the board. With the shortcut disabled, the same demo scored a 90-point Hippy Jump. A low waist run at tick 455 showed the restored waist and cuffs. Three separate captures of the slim cut at ticks 169, 256 and 356 checked the reach, the dropped state and the recovery bend. A separate compiler check validated all 15 character shader entry points.

The recovery bend is visual. The focused release-library probe checked the boxer, leg variant and finite vertices across 960 recipe combinations covering two cuts, retail leg material entries, three sock choices and 16 paired cuff configurations. A separate controller probe ran 100,000 equal-speed recoveries per setting. The 33% default dropped 32,949 times. Off dropped zero times and 100% dropped every time.

Two silent release clients with separate scratch profiles joined the same full-city Freeskate on a loopback server. The guest's first traced remote sample at tick 60 already had the host's pants down. Both receivers then showed intermediate drop fractions with the arm pose applied during lowering and raising, and returned to zero. Traces covered each outer garment, the boxer and the short- and long-sock leg meshes. Captures confirmed the guest's view of the host. An offline bail-respawn check with the same input dropped the pants after a 93-tick wipeout at 100% and kept them up at Off. The menu saved 50% at 115% text size.

These checks cover updated Unlimited clients on loopback. They do not establish internet latency behavior, compatibility with older effects readers or visual fit on every footwear combination.

## Remote clothing

Each retained skater palette now owns its trouser and jewellery integrators. Derive secondary motion from the received thigh, shin and necklace transforms with the same solvers as the local character. Existing cloth restoration continues to drive authored mesh bindings. No additional network payload or shared spring state is required. Sampling and interpolation mean the folds need not be frame-identical.

In two silent full-city Freeskate clients on loopback with the same denim cut, the owner and receiver material inputs agreed in both directions. One profile used a 0.856 m waist and rolls [1, 2], the other 1.0167 m and [3, 0]. With periodic right-stick flicks both remote integrations produced changing folds and up to about 6.2 mm of observed lift. The two profiles were checked from the receiving material views with SKATE2_TRACE_SOCKS enabled.
