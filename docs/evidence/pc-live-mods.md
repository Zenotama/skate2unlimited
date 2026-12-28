# Unlimited Mods

Choose **Mods** on the main menu or **Options > Mods** before or during play.
Each entry shows its current state. Select it to open its settings and use
the first row as the master switch. Back returns to that same mod.
The old Unlimited Settings page has been retired.

Turning a mod off keeps its saved choices. A disabled parent takes priority
over the switches inside it. For example, turning Sound & Music back on
respects both Disc Music and each game's previous selection.

## Where to find each control

| Mod | What changes |
| --- | --- |
| Theme Settings | UI Themes switches to Original and retains the chosen layout. Open the Studio sections for HUD editing, map style, screen edges, revert help and award replays. The base HUD and minimap remain available during play. |
| Menus & Startup | Off restores the original menu flow, manual startup and normal pause behavior. Startup, hub spawn and reconnect preferences take effect on their next use. |
| Camera Settings | Off restores the default look controls and disables custom idle views. Skate 1 camera options appear when the city is available. |
| Travel Camera | Choose separate map and time travel cameras and a loading cover. Disabling either camera uses a fade on the next trip of that type. |
| Skater Effects | Animated Graphics freezes artwork on a still frame. Pants and chain motion are independent of static fit. Scuffs control visible wear separately from board breakage. Turning off Pants Drop clears the gag and its trick lock. Set just the chance to Off to keep the shortcut. |
| Clothing | Enable shirt fits, shirt layering and hats under hoods separately. Rebuild the outfit in Edit Skater for changes to appear. Shirt fits control the existing cropped, long and tucked choices. |
| Gore | Uses the existing master and detail controls. Online match rules still apply. |
| Sidekick | Toggle the prop, its opening and closing sounds, and zoom. Phone controls remain available without the prop. |
| Sound & Music | Includes Mute Reda, Disc Music, Skate 1 Music and Skate 3 Music. The player updates linked playlists during play. See [disc soundtracks](pc-soundtracks.md). |
| Online Challenge Nodes | Choose Spot Battle, S.K.A.T.E., Best Trick, Jam, 1-Up, Lap, Death Race and Hall of Meat separately. World Arrows can be hidden while keeping proximity prompts. Filtering affects discovery in the online hub and leaves lobby browsing alone. |
| Graphics & Lighting | Graphics Mod selects Vanilla or Remastered. Remastered enables Advanced Graphics and Lighting Settings, including city activity. Vanilla restores the saved PostFX choice. |
| Graphics Improvements and HDR | Each has its own existing switch and calibration or quality settings, independent of the lighting mode. |
| Map Settings | Requires linked Skate 1 or the standalone city. Off uses the default city population, rosters and gate access. Re-enter the city for roster and gate changes. |

Installed Content is a read-only inventory on the main menu. Use DLC to
link discs. Mounting archives, device setup and network negotiation still
follow the normal game lifecycle.

## Compatibility and validation

The decimal disabled mask in `unlimited-components.txt` now uses 64 bits.
Positions 0 through 13 retain their previous meanings. New switches start
enabled. Existing preferences for graphics, HDR, gore, travel, camera and
theme details stay in their original files.

The release-linked controller check exercised the main and pause routes,
with and without the Skate 1 disc. It toggled every master, made 50 child
switch round trips per run and checked parent locks and Back navigation.
The eight settings integration tests cover linked and unlinked menus,
graphics, PostFX, travel, themes, camera, music and saved menu positions.
Focused checks covered older masks, high bits, playlist changes, freezing
and resuming animation, disabling an active deck split and filtering
challenges at shared locations. The native link integration test passed
against the Skate 1 and Skate 2 discs.

Five silent release runs used isolated profiles. Studio and Original showed
the directory and individual controls. Turning Skater Effects off and on
restored the saved drop chance. Turning challenge nodes off and on preserved
the Hall of Meat exclusion. The Theme Settings route reached HUD Layout.
From pause, UI Themes switched between Studio and Original and back. With
both imported discs linked, Sound Mods changed the All Songs queue from
166 to 52 and restored 166 without a restart.

These checks did not include a connected multiplayer match, a full clothing
catalogue pass or an HDR display calibration.
