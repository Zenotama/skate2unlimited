# Taxi travel and Scenic idle skating

The mounted Skate animation banks contain vehicle poses and pedestrian motion. The original game's named anim.big has 21 entries. Reading the little-endian record sizes and packed names found vehiclerig, taxi_car_vehicle, taxi_minivan_vehicle and stand-to-walk cycles. Skate 2 and Skate 3 both contain taxi_sedan_01. Examples of on-foot motion include Skate 2 ofb_step_nb_0 and Skate 3 br_walk_fwd_cyc. The inspected names did not establish a passenger boarding clip. This is a custom presentation sequence.

Use the intact vehicle and a cut between two stationary cameras. The pickup lasts about 3.8 seconds. The taxi brakes beside the skater, holds for 0.3 seconds, then accelerates down the road. At the cut the camera switches to a low rear angle and the skater and board disappear together. Test the opposite kerb, near kerb and a higher view for obstructions before choosing the departure position. The vehicle uses its original meshes and closed doors throughout.

The destination shot lasts about 2.3 seconds after the initial settling interval. Keep the last presented frame until the destination lane is ready, including when the travel cover is disabled. Start with the skater in place and the cab already moving forward, then blend back to the live camera. All staging is visual. It creates no passenger physics or active traffic slot.

At each endpoint query the loaded RAIN road manager through GetRoadData (827267a8) and the super-road transform evaluator (82e5da28). The sampled curve provides position, grade and forward heading. A missing corridor or blocked approach uses the existing local clearance probes. This follows lane geometry only. It cannot reserve a gap, negotiate traffic lights or extend the route through unloaded roads.

Circle is the orbit. Scenic drives the existing local skater through the normal input filter, aiming at nearby ambient path nodes with collision sweeps, pushes and flicks. Without a usable path it steers locally. It does not substitute the native NPC actor or its recorded motion. A manual steering, button or trigger sample wins immediately. The right stick controls the view. The simulation keeps its current mode, contacts and momentum. Online, Party Play, active challenges and menus are excluded.

## Validation

The travel camera tests exercise curved roads on both sides of the skater, the first frame of the camera cut, a delayed map publish, forward distance at drop-off and the final return to the live view. Use SKATE2_DIAGNOSTIC_TRAVEL_SHOTS to capture the stages in a live run.

The Windows release ran from Waterfront to the road near [800, -47, 775] with Blur and None. Both captures showed the skater until the reverse angle, a moving taxi at the destination on the sampled RAIN lane and the gameplay camera returning. A further run used the live challenge map, switched to Skate 3, opened Locations and selected the first University District destination. The shots used local clearance probes at both ends. The taxi left the skater at the running track and control returned in DIST_University. A direct XYZ probe using another world's coordinates without loading it can put both subjects in midair. Use the map to exercise cross-world travel.

With the optional wardrobe files absent, a scratch profile saved with the retired gesture set and cosmetic entries opened in Edit Skater. Hair and Gestures offered Skate 2 and Skate 3. The profile reader treats set ID 2 as Skate 2 and preserves alternate assignments. The camera tests and profile tests passed. The formats suite passed 302 enabled checks on x86-64-v3. Generic GNU code generation had four separate numerical assertion failures in Andale, collision and ICE camera math.

For Scenic, set Idle Delay to 10 seconds, stay still in local gameplay, then steer after activation. Trace with SKATE2_TRACE_IDLE, SKATE2_TRACE_STUDIO_CAMERA and SKATE2_TRACE_DRAWN_SKATER. Waterfront acquired an ambient target. The movement trace continued across takeover without a position reset. This does not establish rail-by-rail parity with native pro skating.

The mounted linked_solo_challenges test checks the map row, minimap pin, sign-up prompt at the pin, removal on leaving the district and scripted scoring. All 24 linked spots passed including Garden Rail and Danny's Pool in DLC_DW_MegaCompund. The source rows ots_ind_01 and ots_dwgh_01 lack matching locator transforms in this corpus. They have no safe placement. Archived film, photo and lot conversions stay disabled.
