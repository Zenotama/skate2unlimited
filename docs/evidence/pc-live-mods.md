# Unlimited Mods

The main menu and Unlimited Settings open the same options controller.
Back returns to the calling row. Installed Content is a front-end inventory
of linked data and optional files. DLC handles linking. The file indicators
do not claim that a mounted asset can be unloaded during play.

## When changes take effect

| Group | Controls | Behavior |
| --- | --- | --- |
| Mods | Gore, UI Themes, Travel Camera, Sidekick Prop, Disc Music | Reuses the existing gore master and its online restrictions. Original UI leaves the selected theme intact. Camera changes apply to the next trip. The phone controls still work without its prop. Music switches update the player lists. |
| Skater Effects | Baggy Pants Physics, Chain Physics, Board Scuffs, Pants Drop, Pants Drop Chance | Movement switches reset the motion history for local and remote rendering. Static fit and cuffs remain. Scuffs hide accumulated wear without clearing it. Disabling the gag clears the local pose and trick lock, leaving the saved chance alone. |
| World & Camera | Map Travel Camera, Time Travel Camera, Travel Cover, Sidekick Zoom, New Map, Online Challenge Nodes, City Activity | Map and time travel can independently fall back to fade. Cover controls the transition effect. Map and phone options apply when opened. Disabling nodes hides prompts and arrows and skips new proximity checks. It leaves an accepted join and normal lobby browsing alone. City activity applies as the game updates population. |
| HUD & Menus | HUD at Screen Edges, Revert Pop Helper, Unpaused Menus, Owned/Killed Replay | Uses the existing HUD, simulation and award preferences. Replay applies on the next award. Online rules still take priority. |
| Sound & Music | Skate 1 Music, Skate 3 Music, Mute Reda | Linked banks can be selected independently and are included in All Songs. Voice changes affect subsequent cues. See [disc soundtracks](pc-soundtracks.md). |

The component flags in `unlimited-components.txt` use a decimal disabled
mask. Bits 0 through 3 keep the existing order for themes, travel, Sidekick
and disc music. New switches default to enabled. Parent switches leave child
values intact. Shared options use the same files as their detailed settings
pages. Game data, graphics device setup and network protocol negotiation
remain outside this switch system.

## Validation

A release-linked controller probe changed and restored all 24 values, checked
the two entry points, parent locks, and focus on return from each group and
the inventory. A separate process loaded a legacy mask of 15, changed a
mix of old and new flags and checked the results after relaunch. Map travel
fell back to fade, Time Travel kept Taxi and the saved cover was unchanged.

Targeted tests covered removing both the playing and a different music
bank, preserving exclusions, avoiding a restart for a retained song and
keeping World mode quiet. The real-disc integration test passed. Clothing
checks covered trouser movement, the drop shortcut, trick unlock and
resetting the chain solver on disable.

Silent release runs with isolated profiles traversed the four groups in
Studio and Original, changed Baggy Pants Physics and Skate 1 Music and
returned to Mods. A separate run checked Installed Content and Back.
In the main-menu diagnostic, navigate back up to Play before ending the
test because the final camera check requires row zero. In game the UI
switched from Studio to Original and back during pause. With both discs
linked and All Songs selected, disabling Skate 1 Music changed the active
queue from 166 to 98. Re-enabling it restored 166 without restarting.

Coverage is high for menu routing and queue contents. No connected
multiplayer session or in-progress travel sequence was used for this check.
