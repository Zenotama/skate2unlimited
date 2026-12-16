# Unlimited Hall of Meat

## Player behavior

After a local bail, **A** requests recovery. The normal minimum recovery time and manual reset restrictions still apply. AI recovery and the time limit for online turns remain active. The skater keeps the regular world lighting and minimap. The points overlay and modal results screen are suppressed. Career statistics, objectives and awards still receive the original score. The results handler sends the same Continue event and progression callback that selecting Continue used to send.

## Source and limits

The source of truth is the same `ho_m_bail_data.bones` array exposed to missions. The scoring conditioner publishes the previous step's damage level. The index order and six levels come from `EBoneIndex` and `EDamageLevel` in the challenge bindings. The presentation copy adds one, reserving zero for no damage. Ordinary breaks use the original game thresholds. Severe separation has an additional direct-impact requirement.

The local player's mesh palettes supply the named joints and inverse bind matrices. The material pass applies wounds in rest coordinates. Complete long-bone fractures can add tapered geometry attached to a corresponding CAS joint. The geometry is procedural and uses no external skeleton model.

## Unlimited physics and impact marks

During a wipeout, a partial or full break releases the injured limb segment and softens its immediate distal joint. The four physical chains are parts 3–6, 7–10, 15–18 and 19–22. The torso, neck and head retain their normal constraints. This uses the existing rigid segments, collision shapes and linear attachment constraints. There is no new rigid body partway along a bone. The old vertex bend has been removed. Exposed fragments follow their joint and have no separate collision shape.

Skate 2 and Realistic rebuild the angular drive parameters before attenuating them. The initial drive scale is 0.24 for partial breaks and 0.025 for complete breaks. The solver widens swing and twist only as needed and updates both cached cosines. Normal skeleton setup restores the limits. Skate 3 applies the same limits to a temporary joint copy and reduces angular impulse targets and caps in the current solve. These are Unlimited tuning choices. The new movement can change subsequent impacts and their scores.

Skate 2 supplies main and sub-part contacts. Skate 3 supplies one point per part. The world mark requires an injury at render level four or above, a direct ratio of at least 0.26 and a reported acceleration of at least 3. The contacts must be with static scenery. The previous step is considered first because the score lags the collision. Repeat transfers require a fresh strike, and nearby coplanar deposits merge. The shader grows a horizontal pool, draws runs down walls and places smaller droplets from a stable site seed. It projects in the contact plane before lighting. It uses the layered approach described in [The Rendering of The Callisto Protocol](https://advances.realtimerendering.com/s2023/SIGGRAPH2023-Advances-The-Rendering-of-The-Callisto-Protocol-JimenezPetersen.pdf#page=176). The effects do not simulate fluid transport across separate surfaces.

A live session keeps 96 sites for up to 36,000 simulation steps each. Respawn preserves the bank. The twelve closest sites to the player enter the fixed-size shader packet and instant replay. Exported replay files omit these sites.

The local player now stays in the solver. A supported, slow bail for 32 ticks, eight seconds down, loss of the head or two detached parts suppresses angular pose drives and facial animation until recovery. Native joint limits, linear constraints and contact motion remain. Low-speed damping reduces residual lateral motion in the original solver. Neutral face transforms come from the selected base pose at the full rig's Face0, Face1 and Face2 indices. Copying the complete submission would stop a falling limb in the air.

### Independent impacts

Each arm, each leg and the head can qualify independently throughout one bail, including on the same step. The gate uses the direct contact damage divided by that region's own positive BreakAll threshold before propagation and accumulation. The legacy full-break path requires a ratio of at least 1.8. A second path requires a world contact, a render level of four or higher on that same region and one of two combinations. A direct ratio of at least 0.66 needs a reported acceleration of at least 16. A full direct ratio of 1.0 or above needs at least 14.8. Skate 2 and Realistic can supply that higher direct ratio through a board landing during the first six bail steps, after a fast descent has stopped and a sweep confirms support under the affected foot. Both paths have a six-step matching window. These are Unlimited tuning decisions. An earlier weak hit leaves later contacts eligible. A shoulder maps to its upper arm. Severe impacts at the hand select the forearm, and foot and toe impacts select the lower leg. This is an art direction choice for the cut and does not change scoring. The head, face and neck share one neck section. Native telemetry on these entries reported a zero direct ratio even during high-load contacts. A separate zero-ratio fallback requires a direct static-world head, neck or face contact with at least 17 in the acceleration field and 0.25 in the force field. This fallback only changes the effect, leaving mission data intact. A subsequent hit on the same detached part cannot duplicate it.

Feet-first landings in the Skate 2 and Realistic modes can register fracture scores through the deck before any skeleton contact is available. The first scoring step retains each foot's own unpropagated landing damage divided by its full-break threshold. During the first six ticks the presentation checks for an incoming descent of at least 14.8 m/s over the last eight ticks, a slowdown to less than 4 m/s downward, a full fracture and a full direct ratio. For a foot without a simultaneous native contact, a short cast under that foot must also find an upward-facing support. In this case the approach speed is used as the impact magnitude. The original score and the ordinary fracture drive thresholds are unchanged. Skate 3 has a separate scoring conditioner and uses direct skeleton contacts.

The renderer draws complementary sections of equipped meshes in the shadow and surface passes. The boundary closes with the garment vertices and a two-sided cross section at each cut. Separate procedural layers suggest tissue and bone. The visual references were [Motive's Dead Space breakdown](https://careers.ea.com/ea-studios/motive/news/inside-dead-space-2-new-necromorph-nightmare) and [Dambuster's FLESH interview](https://gameinformer.com/exclusive-interview/2023/01/30/how-dead-island-2s-flesh-system-procedurally-breaks-skin-and-bones). No assets were imported.

Independent pieces sweep the world at several points. The post-solve pass exchanges impulses with native dynamic bodies using a capsule and centre-of-mass proxies, waking sleeping objects on contact. The local owner's body observations identify already removed segments and exclude them from this pass. The native ragdoll still has its original hidden segments. Static scenery cannot move. Externally driven player mirrors, including the Skate 3 solver, do not accept reaction impulses through this pass.

Each cut has paired pulsed emitters and a short ballistic sweep from the moving piece every twelve ticks for five seconds. The sweep seeds a smaller mark on the move and a larger pool at rest. A site uses smoothly joined off-centre shapes with a narrow wet edge. Droplets are illustrative and the deposition sweep is representative, without tracking every particle on the CPU.

The in-memory replay records debris poses and the age of each effect alongside the contact marks. The on-disk version records only the underlying break.

Transient injuries clear on recovery. The existing dirt and fading damage layers are independent. The PC replay container now writes version 6 with a presence byte and 25 damage values on injured frames. Versions 1 through 5 load without these new marks. Older executables cannot read version 6.

## Diagnostics

The career probe requested the existing results action at frontend tick 850. On this scratch profile it issued the location unlock sequence. The Skate 101 movie now detects a changed title or text even when its old state closed and reopened between presentations, so the next notification can acknowledge its own intro. The retest completed 900 simulation ticks and returned to riding. The career log still reports state 79 already open when two notification requests arrive together. It can skip a duplicate popup. The probe does not prove individual rewards were saved.

Use a scratch save and the native live-skating diagnostics. Set `SKATE2_TRACE_HOM_INJURIES=1` to trace changes in offset levels, the actual bind anchors and which meshes emit fragments. For a combined solver and renderer test, set `SKATE2_DIAGNOSTIC_HOM_RIG=1` with `--live-controls-demo bail-speed`. Once an actual injury occurs, this demo injects two complete breaks, a partial break and a bruise into the injury samples used during the run. It does not edit the score table. Recordings from this demo can contain the test injuries and the resulting motion.

The focused host harness passed nine recovery tests, including local manual reset and online timeout. A separate packing check exercised all 25 entries, all eight long bones and duplicate prevention. Naga parsed and validated the color and shadow programs. Native RTX 3060 Vulkan runs with the 17 active companion archives and scratch saves confirmed that the normal speed bail registered scrapes, stayed down through completion 1400 after the forced bail at 290, and recovered when A was supplied at 632 in a separate run. The Mega Ramp signup run produced a bruise and a scrape. Neither route produced a natural complete fracture. The severe cases in the original visual test used the earlier renderer-only fixture. Saved replay round trips, online play and career rewards remain unverified.


For the extreme-contact fixture, add `SKATE2_DIAGNOSTIC_HOM_SEVER=1` to the rig demo. It overrides the direct ratio to 2.1 at actual contacts and promotes nonzero injuries to complete breaks. Both flags and the bail-speed demo are required. This is a renderer and state-transition exercise, not a measurement of natural injury frequency.


For the neck seam check only, `SKATE2_DIAGNOSTIC_HOM_HEAD=1` alongside the extreme bail-speed fixture mirrors its right foot debris pose above the foot and selects the neck section. This rendering test does not constitute a natural qualifying head hit. The separate host tests exercise head and limb eligibility using explicit impact ratios. The shader emits both ends of each spray from a single eligible mesh per region. Its streaks use tapered elliptical silhouettes and a time-limited sequence of pulses. The paths follow the current emitters rather than persistent world-space particles.

## Earlier motion and wardrobe calibration

Use the live game with a scratch save. Set `SKATE2_TRACE_HOM_INJURIES=1` and `SKATE2_TRACE_CHAINS=1`. Leave the synthetic rig, sever and head flags unset for calibration. For launch comparisons use the Waterfront save and `--live-controls-demo bail-speed --live-completions 640`. A route of `3:180:-36:830,940` sets a target, not a measured height. Measure the actual vertical excursion from the trace. The diagnostic route can now be released at a fixed tick using `SKATE2_DIAGNOSTIC_BOARD_ROUTE_END` for hands-off tests with the idle demo. A direct teleport snaps to the ground and is unsuitable for this experiment.


### Motion validation

The release ran on the RTX 3060 with the 17 companion archives and scratch saves. The launch profiles below are small deterministic samples. They cannot establish a population rate for ordinary play.

- During tuning, the controlled speed bail at tick 290 with native contact scoring separated one part on three of four high launch profiles. Realistic 180/24 and Skate 2 185/28 released a foot, Realistic 245/30 released a hand, and Skate 2 210/17 did neither. Measured rises ranged from 12.5 to 15 m. The two earlier comparison runs, 180/24 and 210/17, originally released nothing. The final release repeated 180/24 and the piece settled after 0.62 s.
- The ordinary speed bail and 230/8 control had no separations or ground deposits. In the final ordinary speed rerun the pose held after 152 bail steps.
- The final hands-off idle-demo runs used scripted launches without any bail or injury command. Four runs actually bailed. Two 12.7 m rises and an 11.5 m rise produced no separation. The Skate 2 route 20:90:-23:660,900 released at tick 122 reached a 20.3 m rise. Both feet registered 1.27 on impact, separated and settled independently at 0.58 and 0.60 seconds. The skater pose held after 90 steps. One additional route never launched or bailed and was excluded.
- A separate artificial multi-contact run settled three independent pieces and recovered on A. The forced neck rendering fixture and the host swept-floor test cover head rendering and collision separately. No unforced head separation was observed. The host fracture and persistence checks passed ten cases. Manual slow-motion and saved replay round trips remain unverified.


## Contact and emitter validation

The intermediate collision build used scratch copies of the player's save and 17 active companion archives. Every trial in this series verified the executable SHA-256 before launch. The earlier harness that replaced the test executable with a prior build is excluded. All counts below use real contact scoring without synthetic injury, head, or severity flags.

- Five Waterfront launch profiles with a bail input at tick 290 produced head separation twice. A recorded impact of 16.94 with force 0.35 failed the acceleration threshold. Another exceeded 17 but had force 0.19 and also failed. One Skate 2 test separated only the head. All five pieces settled independently in the most severe trial.
- In the idle demo three high launch profiles produced three bails and one head separation. The two push trials used A from step 30 for 240 steps. The routes were 23:214:-20:722,890 ending at 290 and 19:207:-15:805,936 ending at 290. The third used 20:90:-23:660,900 ending at 122 without pushing. The first route used Realistic, the other two Skate 2. The first produced a direct head hit at acceleration 20.31 and force 3.55. Impulse traces included the local spine and other dynamic bodies. The non-local traces do not identify the kind of object hit.
- A host harness passed 13 focused tests covering impact selection, momentum exchange, wake-up, head sweep, aging, transfer and recovery. Naga validated both character programs and 21 environment variants. Deliberately severe routes cannot predict typical play frequency.


The final Windows release (SHA-256 621FA105774A315C88392E0B2BA4BD8C6644DFD8FD5AACBF3C238B6865F21610) repeated the first and third idle-demo routes, the second route with scripted bail, and a level-ground speed bail. The first repeated the unforced head event and a spine reaction, the third registered a non-local reaction and three settled parts. The scripted repeat separated only the head. The level-ground control left no sites and released no parts. Final captures showed grounded poses. No per-joint motion capture or exhaustive drift survey was performed. The first trial build with incorrect face indices is superseded.


### Skate 3 owner and shoe contacts

These are Unlimited additions, with no console parity claim. Host bodies driven by TU3 remain excluded from the native pool contact pass. During a bail the active Skate 3 player now tests the detached proxies against the live skeleton and board and applies the opposing impulse to their owning linear velocities for the next integration. Skipped ticks, teleports, the root and already detached joints are excluded. Static sweeps and reactions against other native dynamic bodies still use the host scene. The proxy is a swept, spinning approximation. The original rig still contains the hidden links. The Skate 3 route diagnostic must set the velocity on the TU3 deck as well as the host proxy to reproduce these tests.

The session publishes a separate optional pose per shoe. A direct foot or toe contact during a bail needs acceleration of at least 8.5 in the game's contact metric and either force of 0.12 or direct ratio of 0.35. These are gameplay choices. Shoes do not add injury points or count toward the passive bail state. An already absent foot cannot eject a shoe. Recovery clears both poses, while an offline passive bail defers automatic recovery without blocking a manual or safety reset. The rolling replay buffer retains the poses. Imported archives use empty poses and the archive format has not changed.

Validation used an isolated copy of SKATER.P, 17 enabled archives and a native release with no forced injury flags. In Skate 3 mode the scripted speed bail on route 19:207:-15:805,936 ejected only the right shoe at 10.36 with both feet retained. A separate A press at tick 632 returned the skater to riding. The earlier lower threshold also ejected the opposite shoe at 7.65. On the unrestricted collision route 23:214:-20:722,890 with push from tick 30 through 269 and steering released at 290, both shoes came off. The left lower leg subsequently separated and transferred a 0.2741 impulse to body 23. The leg and shoes reported independent rest at 0.55, 2.88 and 3.90 seconds. The level-ground Skate 3 control released nothing. A Skate 2 comparison on 20:90:-23:660,900 released both shoes and three parts. The Realistic 12:210:-33:734,880 control in development released nothing. Fifteen focused host checks and the two character shader validations passed. These selected impacts do not measure frequency in ordinary gameplay.


### Superseding shoe and replay rules

These PC-only rules supersede the direct foot threshold and the archive limitation above. ShoeMotion samples six previous centre-of-mass velocities and checks for a collision anywhere on the skater during a wipeout. The incoming speed must be at least 8 m/s and the change at least 6 m/s, with at least 4 m/s lost along the approach direction. The leading foot is selected by projecting the foot positions onto the change vector. At a change of 11 m/s both eligible shoes release. The response uses the incoming motion and live foot positions. Missing feet, invalid motion, position jumps and ordinary braking are excluded.

Unlimited archive SK2PCR07 appends a mask per frame after the version 6 injury information. Bits 0 through 4 identify active part poses, bits 5 and 6 are left and right shoes, and bit 7 retains the rendered surface deposits. Each active part stores three rows of four big-endian floats, each shoe two rows and the deposits 24 rows. These are the world-space gameplay values from the rolling recorder, before camera subtraction. Versions 1 through 6 retain their original field boundaries and read with no new rows. No physical simulation runs to guess missing poses. Older builds do not understand version 7.

The isolated physics harness passed 16 cases. The archive harness re-encoded all 256 masks identically and rejected incorrect IDs, non-finite poses and every truncated prefix of the full payload. SKATE2_DIAGNOSTIC_BAIL_ARCHIVE enables an additional in-memory round trip of the retained recording on wipeout step 170.

### Release verification and fitted ends

The local createacharacter replay catalog had rejected a real profile with eleven stacked Piercings models. Replay-only loading now accepts a single expanded Piercings component up to 21 pieces with two additional LODs and 24 shader parameters per piece above the retail cap. The network catalog still enforces its original limits. Two focused catalog tests passed.

Separate fixed-radius discs could appear outside trousers or detached from a hand. The fitted shader now uses the crossing triangles themselves and interpolates their centre weight for the interior material. The colour and shadow passes split at the same fitted coordinates. The wrist direction comes from available bind joints. Hair, hats, glasses, piercings, beard and organ meshes use the complete detached head transform without clipping at the neck height. The standard hair vertex path also takes the draw instance.

For 71787FC2C68514FFD35102BE2D72183A3C4C312B32FD4833C4F70D418F84A141 the in-memory check ran on bail steps 170 and 340. It compared all recorded injury levels and all float bits in the part, shoe and deposit rows after encoding and decoding the full catalog. Final checks by route (frames / any detached part / any loose shoe) in tooling/source-fork-build/appearance-finish/runtime/fit-break-arc-*-fitmotion:

- Realistic 214-40-76-23-722-890-free-push-polka, 627 / 338 / 340. Parts 16, 20, 0 and 3 separated.
- Skate 3 214-40-76-23-722-890-free-push, 556 / 149 / 271. Part 16 separated after the first archive check.
- Skate 2 207-45-0-19-805-936-polka, 630 / 208 / 208. Part 0 separated. No hair remained on the torso in the final capture.

These are real recorded simulation frames with diagnostic inputs. This checks the archive codec, catalog and retained state. A manually saved file was not reopened through the Replay Editor UI. The old archives have no data from which to recover motion.

### Unlimited headwear, shortcut and archive 8

The PC shortcut is a rising edge of both stick clicks plus D-pad Up. The focused session arms once and consumes the request on the first actual wipeout with a usable pose within 24 ticks. It fills only unoccupied separation groups and leaves scores alone. The new intention is WipeOutRequest, suppressing the upward emote. A first run worked on the Skate 2 path but did nothing with Skate 3 physics. TU3 uses separate packed controller history (raw update 82598FE0, Fill 825999F0). The PC addition in physics/modes/skate3/physics/controls.rs checks bits 31, 30 and 27 on that path. The stock four-button force bail is still a separate input.

A contact and rapid velocity loss or redirection feed the same Stop into shoe and headwear simulation. Entries 27 and 28 are independent bodies for a worn hat and glasses. Newly recorded files use SK2PCR08 with optional poses for each after the sparse v7 rows. Earlier versions default the absent rows to zero. There is no way to synthesize the exact motion for old recordings.

The gearfit Realistic free-push route at 214-40-76-23-722-890 returned 627 frames with 338 detached and 340 loose-footwear frames. In the Skate 3 207-45-0-19-805-936 gear replay, 201 of 630 frames included loose headwear. The probe reloaded the assets and compared every injury, pose and deposit row with the recorded source, including float bits. This is an in-memory archive round trip and does not exercise manual editor file selection.

Release 845EFB48F4D5A5627EA1DE49B9D766A1C4C1F08E0BE071904A751E9A09D33354 was built with build-release.bat and installed in Skate2New with a verified pre-gearplay backup. In runtime/fit-break-burst-polka-{stock,real,s3}-gearplay, buttons held from tick 165 produced exactly one manual event per run with groups 5, 9, 18, 22 and 1. Each probe verified 335 frames, 170 detached. In fit-break-arc-207-45-0-19-805-936-gear-s3-gearplay, both accessories released, with 201 of 630 frames containing headwear and loose footwear, and no separated body parts. Scratch profiles and 16 companion archives were used for the final Waterfront tests. The separate Skate 1 city archive was omitted from this last pass for disk space. The preceding headgear test used all 17. The standalone injury harness passed 18 tests, and the rotated leg test and two shader validation probes passed. No full workspace gate or visual sweep across every outfit was run.

## 2026-12-16 — Contact-driven flow and injury variants

A direct, scored hit can start a short emitter on its rigid body. Each separation has a body source and a source at the moving debris pivot. Pulses decay to drips. At 60 Hz up to 32 airborne drops sweep their actual trajectory in batches of eight. Initial prints require a confirmed surface. A missed or failed cast cannot plant a pool at a guessed position. Compatible close deposits combine by area and the material joins overlapping boundaries, spreads with age and biases toward downhill. Of 96 retained sites, up to 12 visible footprints are prioritized by area, range and age. Moving surfaces do not carry stains with them. The contact-plane approximation does not simulate fluid volume on a mesh.

The sixth separation slot is the lower half. A waist candidate requires direct world contact, acceleration of at least 18 internal units and a direct ratio of at least 1.45, plus the existing injury gate. A hash of the impact and motion varies the outcome, bevel and local recess. Some severe facial hits compress the face instead of releasing the head. The manual burst exercises all six slots. The archive now writes SK2PCR09. The older readers retain their original masks and use empty defaults for missing fields. Earlier executable versions cannot read new clips.

Design references include [Surface Tension](https://www.gdcvault.com/play/1020145/Surface-Tension-Liquid-Effects-in) for particle-driven liquid effects and [Valve's wound rendering presentation](https://cdn.akamai.steamstatic.com/apps/valve/2010/gdc2010_vlachos_l4d2wounds.pdf) for localized masks in bind space. The implementation uses the fork's existing rigid bodies and character passes.

Windows build-release.bat, RTX 3060 Vulkan, copied profile, existing custom archives and scratch saves. Standalone fractures harness passed 19 tests including movement, recovery, small-hit rejection, variant stability, plane separation, merging and visibility of a remote pool. The focused tests cover waist and facial variants. Their natural frequency has not been measured.

- Waterfront manual burst at tick 165 in fit-loop-timefin and fit-loop-timefin3. All six groups and all twelve impact sources appeared in each run. Skate 2 logged 292 droplet impacts through 430 ticks and Skate 3 logged 258 through 370. Both archives round-tripped 335 frames with 170 detached.
- fit-loop-arcfin, Skate 2 bail-speed route 19:207:-15:805,936. Direct head contact at 17.107 internal acceleration triggered separation. 30 droplet hits per side. Archive matched 630 frames with 208 detached.
- fit-loop-timefreefin, Skate 3 free push 23:214:-20:722,890 with route end 290. Direct hit 14 released part 16. 129 hits across seven sources, including a wall. Archive matched 556 frames with 149 detached and 271 with dropped shoes and headwear.
- Archive checks used the in-memory diagnostic, without manually reopening editor files. No full workspace gate or older-version clip survey. Installed executable SHA-256 683B6E7F776059F82DFF88A647FC389D7AF22718903500F68F9AB5DBF005F40D.
