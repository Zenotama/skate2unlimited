# Taxi travel and Scenic idle skating

The mounted Skate animation banks contain vehicle poses and pedestrian motion. The original game's named anim.big has 21 entries. Reading the little-endian record sizes and packed names found vehiclerig, taxi_car_vehicle, taxi_minivan_vehicle and stand-to-walk cycles. Skate 2 and Skate 3 both contain taxi_sedan_01. Examples of on-foot motion include Skate 2 ofb_step_nb_0 and Skate 3 br_walk_fwd_cyc. The inspected names did not establish a passenger boarding clip. This is a custom presentation sequence.

For the stock taxi the LOD0 solid and glass draws contain 10,344 and 168 indices. The rear door split leaves 9,510 and 126 for the fixed sections and 417 and 21 per door. Split by the local sill, arch and pillars before upload. Keep the skin streams and material bindings. Apply the same hinge to the selected door and its window. Unknown mesh layouts keep their original draws. The skater's displayed joint branches turn, step, reach, duck and sit. The board is stowed for boarding. No passenger physics or active traffic slot is created.

At each endpoint query the loaded RAIN road manager through GetRoadData (827267a8) and the super-road transform evaluator (82e5da28). The sampled curve provides position, grade and forward heading. A missing corridor or blocked approach uses the existing local clearance probes. This follows lane geometry only. It cannot reserve a gap, negotiate traffic lights or extend the route through unloaded roads.

Circle is the orbit. Scenic drives the existing local skater through the normal input filter, aiming at nearby ambient path nodes with collision sweeps, pushes and flicks. Without a usable path it steers locally. It does not substitute the native NPC actor or its recorded motion. A manual steering, button or trigger sample wins immediately. The right stick controls the view. The simulation keeps its current mode, contacts and momentum. Online, Party Play, active challenges and menus are excluded.

## Validation

The release travel check went from Waterfront to DIST_University. The captured approach, open rear door, seated pose and exit used clearance probes in both parks. At a separate street destination [800, -47, 775] the route trace reported a RAIN stop at [799.75525, -49.712738, 769.20996]. The synthetic curved-road check covers both travel directions and both hinge sides. Inspecting the two retail triangle lists confirmed the partition sizes above, with no index count loss. The shell has little interior geometry and the hand and feet have no exact contact constraints.

For Scenic, set Idle Delay to 10 seconds, stay still in local gameplay, then steer after activation. Trace with SKATE2_TRACE_IDLE, SKATE2_TRACE_STUDIO_CAMERA and SKATE2_TRACE_DRAWN_SKATER. Waterfront acquired an ambient target. The movement trace continued across takeover without a position reset. This does not establish rail-by-rail parity with native pro skating.

The mounted linked_solo_challenges test checks the map row, minimap pin, sign-up prompt at the pin, removal on leaving the district and scripted scoring. All 24 linked spots passed including Garden Rail and Danny's Pool in DLC_DW_MegaCompund. The source rows ots_ind_01 and ots_dwgh_01 lack matching locator transforms in this corpus. They have no safe placement. Archived film, photo and lot conversions stay disabled.
