# Trouser movement and the pants shortcut

These are local Unlimited visuals and input behavior. There is no change to saved outfit identifiers, network packets, or skateboard physics.

## Motion

The surveyed bottoms lacked matching readable cloth effects. Selected loose cuts use damped thigh and shin responses to the skinned pose. Motion resets on discontinuities. The fitted waistband stays anchored. Shin tilt and deceleration lift each hem independently, up to 18 mm on straight hems or 15 mm on rolled cuffs with a 25 mm overlap. Color and shadow use the same garment fit.

The original-data probe checked finite primary mesh positions for all 16 paired rolls on each of six retail and beta bottoms. The tests exercise tilt, settling and rewind. The in-game checks use separate low and high waist profiles with unequal cuff rolls.

## Shortcut

Hold both stick clicks and tap D-pad Down to drop or raise supported pants. A separate boxer model and outer pants are required. The state lives on the active controller path and clears on a model switch or tick rewind. Each third qualifying free-skate wipeout also drops the pants on recovery. Eligibility requires 6 to 180 simulation ticks, peak center of mass speed at most 7.5 m/s, and no Hall of Meat bail. The thresholds are a design choice.

The pose borrows the phone rig's arm reach and uses a forward bend for recovery. Feet and board stay on the game trajectory. The cuff bundle uses a separate draw of the original lower garment panels, with the shin joints driving its pose. Opaque compression tights cover the gap where the game's cuff system cuts leg geometry.

The controller filter consumes the chord and suppresses flicks, grabs, shoulder inputs and the two-button hippy jump while lowered. It leaves the left stick, single pushes, braking and menus available. It does not cancel an existing trick, change scoring rules, or prevent passive contact such as rolling onto a grind. The controller tests cover held clicks, releases, steering, pushes, recovery, mild versus hard falls and unsupported outfits.

## Native checks

A silent release playtest used scratch saves at 60 simulation ticks per second. The diagnostic pants flag injects the same controller chord at ticks 154 and 340. A high waist hippy-spin run with the shortcut active at the jump stayed on the board. With the shortcut disabled, the same demo scored a 90-point Hippy Jump. A low waist run at tick 455 showed the restored waist and cuffs. Three separate captures of the slim cut at ticks 169, 256 and 356 checked the reach, the dropped state and the recovery bend. A separate compiler check validated all 15 character shader entry points.

The recovery uses a waist bend. It does not change the physics crouch. The liner follows the authored leg length so unequal rolls can leave unequal tights lengths. Automatic drops were tested with synthetic fall sequences. Online play, controller remapping and every possible footwear combination remain outside these checks.
