# Studio theme controls and online rosters

In **Options → Unlimited Settings → Theme Settings**, pick Studio as Menu Style
to mix individual modules. Original, Skate 1 and Skate 3 keep their shorter
package menus. The main page keeps UI Scale and the transition control, plus
HUD and minimap visibility during gameplay.

| Studio section | Controls |
| --- | --- |
| Menu Appearance | Windows, palette, type, case, button symbols, movement, sounds and background |
| Tricks & Challenges | Trick meter, match standings, Owned and Killed, timers, Hall of Meat, helper and replay |
| Maps & Markers | Map interface, paths, pins, radar and its applicable compass or location label |
| Session & Online | Lobby roster, events, Sidekick, phone, bar, song order and clock |
| HUD Layout | HUD scale, edges, panel palette and individual positions |

Back returns to the selected section. HUD Preset sits above the sections.
When leaving Custom with the preset selector, Unlimited remembers the fields
that presets overwrite in the profile's `skate2-hud-custom.txt`. Cycle left
from Skate 1 or right from Sideline to return to the saved mix. If there is no
valid saved mix, the built-in choices wrap as before. Changing a module and
then leaving the new custom mix saves it over the previous one. Unrelated
preferences such as layout and gameplay switches stay independent.

## Lobby Roster

Hover over this control to see a six-player example without connecting.
By challenge follows Challenge Style. Choose another roster to override it.
Hidden suppresses the lobby list alone. It leaves names in the world, the
pause player list, match scores and voting alone. The setting is local and
uses existing lobby data, with no additional network messages.

- Skate 1 reads the linked screens archive, hud/hud_online_players. The
  1280 × 720 stage has eight name fields at x 884.95, with matching score
  fields at x 976.90 and an 18.75 step starting at y 480.45. The movie
  names Raven Stroke. Unlimited uses its linked Trade Bold Stroke face.
  During freeskate the value column shows client and host information.
  A second group of eight and a spectator count extend the original.
  Missing movie data falls back to those anchors.
- Skate 2 uses the original lobby leaderboard and keeps its existing city
  summary when there are more than six people.
- Skate 3 CE follows the local Community Edition viewer's online lobby
  setup in viewer-main.cpp, layout 11. The reference capture has a glass
  frame with title, place, color blocks, player names, a local highlight
  and a separate host marker. The linked fedynamic archive supplies the
  hud2/leaderboardhud timeline. Unlimited measures the frame for its text,
  uses the city or challenge name when available, and uses the Rust card
  if the movie is unavailable or there are more than eight members.
- Skate 3 Rust follows the separate skate-game multiplayer HUD's local-first
  card, ten visible rows and overflow count. Unlimited shows client or role
  in the right column because it lacks per-player latency here.
- Studio lists players and spectators, with smaller row spacing for large
  groups. Compact uses two columns above eight skaters and a spectator count.

These are Unlimited adaptations. The game reads local UI placements and
renders with the existing font and movie paths. No game files are bundled.

## Release checks

- A focused Rust harness ran the five relevant settings and grouping tests
  plus a scratch-file round trip through presets in both directions.
  The Skate 1 display-list dump confirmed all eight name and score pairs.
- A silent Windows release run with both games linked traversed Options,
  Unlimited Settings and the Studio sections. The theme diagnostic cycled
  all eight roster values, backed out to Session & Online, then scripted
  Back inputs returned to the first main menu item.
- Three two-client loopback city sessions paired Skate 1 with Skate 3 CE,
  Compact with Skate 3 Rust over original match standings, and Skate 2
  with Hidden. Both peers joined each time. Screenshots showed separate
  styles and no duplicate standings. Hiding the list preserved the public
  session prompt, chat and radar.
- These runs used Unlimited on both sides. Comparison used the local
  Skate 1 movie and previous live CE frames. Full spectator overflow and
  a fresh cross-client match were not exercised in this pass.
