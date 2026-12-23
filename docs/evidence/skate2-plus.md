# Skate 2 Plus

**Paused.** The following notes describe the earlier experimental build.
A profile saved with Plus now plays as Skate 2. The stored value is retained
until you change physics. Plus is absent from the physics selector, trick
guide, diagnostic choices and scoring catalog. Linked Skate 3 remains available.
See the [stability review](unlimited-stability.md) for regression checks.

## Earlier build

Choose **Options → Physics Settings → Physics → Skate 2 Plus**. Skate 2
remains the default. Profile values 0 and 1 retain Skate 2 and Skate 3,
retired value 2 still loads Skate 2, and Plus uses 3. Skate 3 is optional.
Linking it supplies point values for its underflips and darkslides.

| Move | Controller input |
| --- | --- |
| Kickflip or heelflip underflip | Flick the flip and quickly reverse the horizontal right-stick direction. Also supports nollie. |
| Darkslide | Hold RB through a kickflip or heelflip into a boardslide. Pop off to return wheels-down. |
| One-foot manual, nose manual or grind | Establish balance or lock on first. Hold A or X. Release to put the foot down. The grind keeps its original name after the One Foot prefix. |
| Chained revert | Repeat the same left-stick revert gesture during the first turn, before it finishes braking. |
| One-foot nose or tail grab plant | Hold the trigger and one push button through the approach. The game must predict reachable foot contact. |
| Impossible / Dolphin flip | Hold R3 through a pop shuvit / kickflip respectively. |
| Pressure flip | Hold L3 through an inward heelflip. |
| Primo / Manual Primo | Click L3 with the right stick sideways while riding or balancing. Click again to leave. Holding L3 through a regular flip can also catch the board on edge. |
| Railflip / Rollo | Center after entering Primo, then flick to the same / opposite side. |
| Casper | Center in Primo, pull down. Flick up to exit. |
| Truckstand | Hold RT and click L3 with the right stick down. |
| Pogo / Truckstand fingerflip | Center in Truckstand, press A to hop or flick up with RT held for a fingerflip. |

Trick Guide → Skate 2 Plus describes the inputs. Guide clips show base
moves. Late BS / FS Shuvit retain the existing Skate 2 IDs 102 and 103.

## Source checks

- Skate 1's sk8 executable contains MonitorUnderflip. Its animationDB and
  trick data do not establish a playable scored underflip. The Gonz high
  kickflip shares 23 cycle and 7 exit samples at 60 Hz with Skate 2.
- Skate 2 has separate one-foot-air and board-adjust paths. Plus connects
  the nose and tail paths to the existing footplant graph and blend hook.
  Motion condition 0x82ca7700 reads time to foot landing. CalculateFootToTest
  (0x82dbbd10), UpdatePrediction (0x82dc1220) and CalculateLanding
  (0x82dbbfd0) still choose the foot and test the surface. A descending
  edge can change this prediction.
- Skate 3's gesture mapping and MonitorUnderflip process a second input
  after launch. SetDark is a distinct path. TU3 scoring IDs 269–270 and
  277/281/285/289 are separate records. Plus uses IDs above both tables.
- Sampled skateboard_root from the December Skate 3 beta OnBoard bank with
  the Andale VBR reader. The first high uflip exits for kickflip, heelflip,
  nollie kickflip and nollie heelflip span 20, 22, 21 and 21 intervals at
  60 Hz. Roll reverses near 127°, 88°, 97° and 126°. The dcatch entries
  span 15, 8, 15 and 10 intervals. Straight dslide exits span 22. Nose
  grab cycles have 30 samples at 30 Hz in Skate 2 and the beta.

## Scope

Plus uses the native Skate 2 launch, collision hull, grind lock, wipeout
and landing. Additional board rotations and foot placement are procedural
visual poses. The solver has no separate inverted truck collision model or
physical truckstand pivot. Plus poses follow local in-session replay. The
extra pose channel is omitted from remote skaters and reloaded replay
archives. No replacement game archive is required.

## Verification

The release was exercised using live skating with original game data,
linked games, custom archives and disposable profiles. To repeat the
late reversal, set `SKATE2_DIAGNOSTIC_PHYSICS=Skate2Plus`,
`SKATE2_TRACE_PLUS=1`, `SKATE2_TRACE_SCORING=1` and
`SKATE2_DIAGNOSTIC_OLLIE_PAD=14,18,0,0,0,-32768,0`. Run with
`--live-skating --live-ollie-demo --live-ollie-pattern Kickflip --live-ollie-hold 22 --live-completions 210`.
Each semicolon-separated pad range contains start and exclusive end ticks
relative to the start of the flick, decimal button mask, LT, RT, right
stick X and Y, and optional left stick X and Y. Out-of-range right stick values
preserve the recorded flick. The test feeds controller input, without
forcing motion, contacts or trick IDs.

- At rest, the kickflip reversal at tick +6 or +14 landed with one score
  of 30. The later input converted the original flip at scoring tick 44.
  Identical +6 input in Skate 2 banked 20 for the original kickflip.
  Heelflip and both nollie reversals also landed with a single score.
- With the Ollie pattern and hold 22, hold the right stick down from +4,
  add RT at +16, add A at +20, release at +64. The nose route went from
  motion 1305 into 1221, absorbed and jumped out, with raw trick 223.
  Right stick up and LT instead took the tail route 1300 to 1191 with
  raw trick 225. Both returned to riding. Releasing before foot contact
  can cancel the rebound.
- The profile read/write test cycled Plus, Skate 3 and Skate 2 on a
  4,194,308-byte profile. Six isolated state tests cover revert chaining, reversal timing,
  grind gating, lifting and replacing a foot and plant conditions.
- The SoHo hill grind test uses `ol_fa_soho_05_simultrick_hillgrind_locator`.
  At hold 185, tap A for three ticks every 20 ticks from tick 20 to
  tick 120 inclusive. Keep the right stick neutral through -52, hold
  left X at 12000 from -48 to -11 and 32767 from -4 to +15, hold RB
  from -2 to +59. The first eligible grind frame switched from native
  BS Board to BS Darkslide. Flat-ground RB gave only a kickflip.
  Rotating into a lipslide instead retained the lipslide.
- For the one-foot comparison, use the same SoHo start with hold 183,
  left X 13000 for the approach, no spin, then X from +43 to +74.
  Scoring transitioned from BS 5-0 at tick 225 to one foot at tick 238.
  While held, the underlying grind changed from BS 5-0 to BS 50-50.
  On release BS 50-50 resumed at tick 268 with 4.69 m already counted.
  A control using RT instead transitioned through the original grab
  grind (ID 243) and resumed BS 50-50 at tick 267.
- The revert input is the original left-stick SlideFs180 or SlideBs180
  from `data/joystick/skaterls.pat`. Once state 102 is active and a
  second matching gesture has arrived, the solver extends the target
  by half a turn with at most 60 degrees remaining. No second wind-up
  or velocity reset occurs. This scores as one continuous revert.
  On flat ground the backside repeat at 16 or 19 ticks remained in
  state 102 for 47 consecutive ticks and returned to 100. At 19 ticks
  the angular speed across the target change was 4.74 then 4.50 rad/s.
  The same pair with original physics and a single gesture in Plus both
  stayed in 102 for 23 ticks. A push or kickturn can prevent the first
  revert from starting, as in the original.
  With the profile stance reversed, the matching frontside pair 19 ticks
  apart stayed in 102 for 46 consecutive ticks in Plus and 22 in Skate 2.
  The test held left X at 31600 for 10 ticks, followed by (28900, -12100),
  (-9800, -29000) and (-30600, -4400) for two ticks each. The same
  stick trace in the first stance started a kickturn in both modes.
- The two stances also produced BS and FS Darkslide on the SoHo edge.
  Held-X captures showed One Foot BS Smith, One Foot FS Willy and One
  Foot BS 50-50. Repeating the latter through release showed BS 50-50,
  with the score increasing from 157 to 194 across those captures.
- Additional live scoring checks covered both one-foot manuals, Impossible,
  Dolphin Flip, Pressure Flip, Primo, Railflip, Rollo, Casper, Truckstand,
  Pogo and Truckstand Fingerflip. Existing grab and manual links use
  Skate 2's original combination rules.
