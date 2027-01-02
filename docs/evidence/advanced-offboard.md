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

The native recognizer still receives a single full left edge for OB_DropBoard or a full right edge for OB_ThrowBoard. With a free board the original OB_RetrieveBoard path remains available. The native motion graph, hand drives and release code own board motion and collision. The handoff changes the retained controller hand and the active drive at double support. The animation player mirrors its stance flags and sets relative stance for the next mount.

The 540 ms pose pass uses the current shoulder line, torso and arm lengths, separated wrist targets, a forward clearance arc and two-bone reaches. It writes the arms and deck before replay extraction and twist correction. The original upper body supplies the endpoints. The solver leaves the legs and root untouched. Replay and remote viewers use the existing pose path. There is no new message, server option or threshold data. The suspended [World Interactions](world-interactions.md) feature has no role in this control path.

## Verification boundaries

Tests exercise the input timeline, stance mapping, possession, settings reload, menu visibility and pose transport. The optional mounted test uses the skater hierarchy. Its spatial checks cannot establish clearance for every moving outfit, camera and board shape.

In a live session, try each starting stance, then pass in both directions while standing, walking, turning and running. Check the receiving fingers, wrist roll, elbow, hip clearance, deck angle and foot placement on remount. Compare a drop and a throw from each hand with the original controls. Interrupt a pending pass with a menu, marker return, bail and remount. Verify an empty-hand retrieval, sprint, jump, prop movement, D-pad Up by a vending machine, and the same sequence in replay and from another player's view.
