# Advanced Off-Board Controls

This Unlimited option is on by default. Under **Mods → Advanced Off-Board Controls**, choose On or Off, or adjust **Tap/Hold Threshold** from 100 to 500 ms in 25 ms steps. It starts at 200 ms. Shorter times start a throw sooner. Longer times leave more time to drop. Press X on either setting to restore its default. The threshold is hidden while Off. Neither setting changes with a HUD preset.

| While carrying a board | Result |
| --- | --- |
| Tap LT or Z | Drop from the left hand on release |
| Hold LT or Z | Throw from the left hand at the threshold |
| Tap RT or C | Drop from the right hand on release |
| Hold RT or C | Throw from the right hand at the threshold |
| Pull both together | Change hands once. Release both to rearm |

If the board starts on the other side, the skater passes it across first and completes the requested release automatically. Carry left to remount Regular or right to remount Goofy. This changes the current stance relative to the skater's natural stance. It leaves the profile and spawn choice alone. Switching the feature off hands trigger handling back to the game.

## Implementation

The local simulation reads the logical pad axes before PlayerUI queues the sample. A press begins at 40% and releases below 16%. An overlapping second press wins through the decision sample, including the threshold. For short staggered pulls, a side change in one sample within 75 ms also counts. Once a throw has fired it cannot be recalled. A transfer consumes both inputs through release. There is one pending action at most. Menus, loss of focus, player or session changes, loss of possession and teleportation cancel the pending action.

The native recognizer still receives a single full left edge for OB_DropBoard or a full right edge for OB_ThrowBoard. With a free board the original OB_RetrieveBoard path remains available. The native motion graph, hand drives and release code own board motion and collision. The handoff changes the retained controller hand and the active drive at double support. The animation player sets relative stance for the next mount at the same time.

### Walking transfers

Changing the native mirror in the middle of a stride can rotate the walking frame by half a turn and select the preceding foot slot. That slot has already been retired. The intent update fills the next two slots and the air calculation requires an initialized current foot. Hold the native mirror and board direction until both current and previous locomotion have cleared. A second hand change can cancel the pending mirror. A spawn or animation reset discards it.

The 540 ms pass uses the pelvis and shoulder lines to follow the skater's heading. Separated wrist targets and two-bone reaches guide the deck in front of the torso. While the stride is still running, reflect the carrying arm rotations and the grip offset for the new hand. Apply the reach once to the synchronized local and global physics targets so the drives and recorded pose use the same hands and deck. The source clip, legs, foot history and root stay untouched. Replay and remote viewers use the existing pose path. There is no new message, server option or threshold data. The suspended [World Interactions](world-interactions.md) feature has no role in this control path.

## Verification boundaries

Automated checks cover input timing, stance, possession, settings, menus and pose transport. The walking test exercises the native intent and physics parameter updates with an expired foot slot. The mounted clip test measures signed wrist separation and forward clearance through contact at four headings. Distance alone missed crossed arms in the original test. These checks cannot establish clearance for every outfit or exclude a live collision or bail.

Start by walking forward with the board, pull both triggers together, keep walking and release both. Repeat in the other direction without stopping. Check that the skater stays upright and that the board crosses in front without interrupting the stride. Repeat while turning and running, then remount on each side. Check the receiving fingers, wrist roll, elbow and hip clearance. Compare drops and throws with the original controls. Interrupt a pass with a menu, marker return, bail and remount. Verify retrieval, sprint, jump, prop movement, D-pad Up near a vending machine, replay and a second player's view.
