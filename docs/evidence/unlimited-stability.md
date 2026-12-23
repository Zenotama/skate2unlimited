# Unlimited stability review

This pass pauses [Skate 2 Plus](skate2-plus.md). Skate 2 keeps its original
physics. A linked Skate 3 installation still enables its existing mode.
The experiment stays in source and profile value 3 stays readable. Do not
reuse that value or migrate saves to clear it.

## Checks completed for this release

- Round-tripped a 4,194,308-byte scratch profile with the Plus preference.
  Compared the controller and runtime across three saved preferences, three
  entry screens and linked/unlinked data (18 cases). With one usable mode,
  stepping either way leaves the saved preference clean. A stale Plus
  diagnostic override cannot reactivate it.
- Ran 13 silent live diagnostics with scratch saves, installed companion
  archives and linked data. Compared the kickflip reversal at +6 and the
  backside repeat at +19 to explicit Skate 2 controls. Both pairs matched
  all 210 board and state samples and all scoring traces. The repeat stayed
  in physical state 102 for 23 ticks in both runs. The diagnostic trace
  prefix "Plus revert angle" also appears for the standard solver.
  The late reversal banked 20. The linked Skate 3 control banked 22 on
  the +6 reversal. Other inputs covered a manual, nose-grab plant attempt,
  Primo entry attempt and two SoHo rail approaches from the earlier notes.
  Both rails banked 110 with ordinary IDs. Two runs checked the
  [music-to-marker handoff](unlimited-studio.md#music-and-marker-input).
- Ran the party, navigation and settings integration suites against the
  release library (13 tests). The new [Party Play checks](../../crates/skate2-core/tests/unlimited_party.rs)
  cover 18 combinations of mode, player count and pad sharing. With
  SKATE3_DATA set, they also walk 32 Spot Battle, 9 S.K.A.T.E. and 17
  Hall of Meat entries from the tested disc, then verify switch and restart.
  These are setup tests. No new full match was played in this pass.
- Rechecked 21 existing two-player match logs across four styles with
  [check-party-matches.ps1](../../tools/check-party-matches.ps1). For the
  scripted Campus run require five set/miss pairs in player order. For each
  style verify the actual requested post-results action through to the next
  prompt or menu. Negative controls with missing turns, incorrect player,
  reversed outcomes, wrong action and a missing follow-up were rejected.

## What to work on next

These are proposed checks and extensions. The priorities reflect the cost of
losing a match, a save or a session. A suspicion in this list is not evidence
of a new bug.

### 1. Finish a match and get back to skating

- Start with three and four players. Finish Spot Battle, S.K.A.T.E. and Hall
  of Meat with a shared pad and individual pads. Trace who owns the next
  turn, the score before and after each handoff, the winner and the first
  playable frame after Rematch, Change Game and Quit. Include a tie and a
  zero-score finish. Repeat in each menu style. Check the last turn and
  return input even when the correct results graphic appears.
- Compare the linked [Skate 3 rules](../../crates/skate2-core/src/skate3/skate3.rs)
  with actual score events at Library Exit, Stadium Bank and Megapark.
  Exercise a single line, two lines and 65-second accumulation separately.
  Compare the clock, line bank and end condition. Switching venues must reset
  only match state and preserve the roster.
- Then extend [Party Play](../../crates/skate2-core/src/ui/party_play.rs).
  Skate 1 currently contributes Spot Battle locations. First prove a flat
  S.K.A.T.E. start and a safe Hall of Meat approach from real locators.
  A local version of 1-Up could reuse the ten linked online definitions once
  local handoffs work. Keep that mode opt-in until scoring and restarts pass.

### 2. Make cross-city travel reliable

- Start with the [Mini Mega approach](unlimited-skate3-community-edition.md).
  The exact target hits a trigger volume. Check the nearest rideable approach,
  a bridge above a street, a ramp, a ledge and a roof. Test both directions
  across cities with a marker and a return trip. Record surface, axle contact,
  overhead clearance, restored heading and time until input works. Reject
  trigger-only hits. Do not invent a floor on a missed probe.
- Apply the same checks to proposed new spawn points. Check camera paths
  separately for walls and clipping. A good overhead view does not prove a
  safe landing. Add verified alternate approaches before expanding the map list.

### 3. Protect saved skaters and replays

- Run [Edit Skater](../../crates/skate2-core/src/session/edit_skater_randomize.rs)
  against owned, locked, modded and missing items with repeatable rolls.
  Report why an item is ineligible. Check tops sharing slot 23 for unwanted
  cross-category changes. Test save/load after removing one required mod
  from the test setup. Identify the missing item before changing the skater.
  Add lockable items and Undo Last Roll once isolation is proven.
- Exercise [replay archives](../../crates/skate2-core/src/session/replay_editor_archive.rs)
  from earlier versions and the current writer. Record, scrub, save and reopen
  after a city switch with a broken board and custom artwork. Compare timestamps,
  pose, board state and camera direction at the same frames. Keep the original
  file on failed import. Verify animated artwork in playback and multiplayer
  before adding more supported surfaces.

### 4. Measure parity in motion

- Replay identical stick histories under standard Skate 2 and linked Skate 3
  with both stances. Compare manual entry, grind to grab and back, reverts,
  score banking and bail recovery with recorded reference events. Separate
  timing errors from incorrect labels and poses. Keep Plus out of the baseline.
- Expand [graphics checks](unlimited-hdr.md) from still views to the same
  30-minute moving route at noon and night with weather changes and city
  swaps. Capture frame-time percentiles, peak and retained memory, light
  changes and streaming stalls. Compare SDR and HDR on the same route.
- For [menu parity](unlimited-studio.md), compare the mounted camera takes
  to the nested navigation and return paths. Time the first visible frame,
  selection, exit and first accepted input. Investigate stationary player-space
  shots before adding themes. For Windows music, switch between sessions
  with identical track names and different cover art, then close the session.
  Check for stale artwork, lost playback state and duplicate transport input.
