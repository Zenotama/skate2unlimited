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
| Session & Online | Lobby roster, online panels, events, Sidekick, phone, bar, song order and clock |
| HUD Layout | HUD Editor, Saved Presets, HUD scale, edges, panel palette and visibility |

Back returns to the selected section. HUD Preset sits above the sections.
When leaving Custom with the preset selector, Unlimited remembers the fields
that presets overwrite in the profile's `skate2-hud-custom.txt`. Cycle left
from Skate 1 or right from Dev Kit to return to the saved mix. If there is no
valid saved mix, the built-in choices wrap as before. Changing a module and
then leaving the new custom mix saves it over the previous one. Unrelated
preferences such as layout and gameplay switches stay independent.

## HUD Editor and Saved Presets

Open Studio → HUD Layout → HUD Editor. LB and RB select one of 12 modules,
including a separate lobby list. LS moves, the D-pad nudges, and LT / RT
resize between 40% and 200%. X returns one module to automatic placement.
Y resets the draft. A commits the layout and B discards the draft.
Unedited modules keep the previous anchor and automatic stacking.
Screen Edges changes the margin. The editor dims other common landmarks.
A manually placed module can intentionally overlap another module.

The renderer uses the same position function on the preview and the final
HUD batches, including native movies. It scales projected geometry as a
group and stores progress across the remaining space after sizing a widget.
The ends of each axis align the edges. A large widget is capped to fit.
Content and motion in a live game can differ from the sample. An automatic
placement in the editor shows its anchor without the full live HUD stack.

Saved Presets has eight slots. X opens naming for the chosen slot. Up and
down change a character, left and right move the cursor and X clears the
name. A confirms the save or loads a highlighted preset in the list.
Y exports a saved slot to saves/hud-exports. To use a shared file, copy
it to an empty saves/hud-presets/slot-N.hud with N from 1 to 8, then
reopen the list. The versioned text includes styles, visibility, legacy
anchors and all manual transforms. It excludes gameplay, account and
startup settings. No user-supplied file paths are read from a preset.
Built-in HUD presets leave the free placement file alone.

## Online and visibility controls

Online Panels follows Challenge Style by default. The override is scoped to
online lists, matchmaking, player actions, invitations, public prompts and
voting. The Skate 2 path keeps native movies where they exist. The other
styles adapt the linked panel and package renderers to Unlimited state.
Online events and the lobby list retain their independent controls.
Voting uses hudonlinevoting states 3 through 6, X/A/B/Y from
online_challenge::online_vote_press and ChallengeVotingManager::Update
(0x825b1a18). Presentation changes never synthesize votes.

Always preserves the normal lifetime. Dynamic fades radar, clock and
roster to 28% after six seconds. Minimal fades those panels out after
2.5 seconds. The transition lasts 650 ms. LB, pause, map, travel, new
districts and active challenges restore visibility. A roster change
also wakes the player list. Objectives, voting, timer, scores, chat
and session prompts keep their own lifetimes.

## Concept packages

Skate 2 Beta and Dev Kit are original concepts with HUD-only preset
counterparts. These are design interpretations, not claims about a
particular prerelease build. Beta pairs a paper header and warm ink with
the original HUD. Dev Kit pairs a compact indexed list with a compass,
rail trick display and compact roster. The packages are effective views
of Studio's saved profile. Switch back to Studio for manual customization.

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

## HUD Editor release checks

- The focused Rust harness exercised settings, legacy presets, grouping,
  invalid profiles, layout bounds and passive fading. A second matrix
  used projected test geometry for all 66 module and style pairs. It
  checked both axes and scale for each dock, then saved, exported, reset
  and restored all twelve transforms in each of eight slots.
- Silent Windows release runs with both games linked opened the editor in
  Studio using Studio, Skate 1, Skate 2 and Skate 3 modules. Each selected
  all 12 modules, moved the trick display to X 0.4%, set scale to 101%,
  saved a named slot, exported a byte-identical file, loaded the slot and
  returned to the first main menu item. The saved transform matched the
  active layout on disk after loading.
- Offscreen Vulkan captures stalled during simultaneous play. The Skate 2
  and Skate 3 passes completed with an isolated windowed profile using
  DirectX 12 and DXC. Forcing DirectX 12 with FXC instead failed to compile
  the water shader before UI testing. No renderer defaults were changed.
- The menu diagnostic cycled Studio, Dev Kit, Skate 2 Beta, Skate 3, Skate 1
  and Original, then returned to the main menu. The compact Dev Kit list
  truncates the unselected Owned / Killed Replay label at this width.
- Two local Unlimited clients joined a city lobby. The host displayed a
  Skate 1 roster at 122% near the upper right, and a 75% radar on the left.
  The guest displayed the Skate 3 list and radar on join, then both faded
  in Minimal while chat and the public spot prompt remained visible.
- A second local session exercised Alphabet Spot Battle, including a
  waiting player joining the next challenge. Two players do not trigger
  run voting. A third local client exceeded available memory with the
  regular game also running. An isolated test passed ratings 3–6 through
  the vote state mapping and checked the draw calls for X/A/B/Y, the
  four labels and a single highlight. The live three-player presentation
  and cross-client play remain unverified.
- The geometry check covers the placement code independently of texture
  loading. A hidden module stays hidden. Individual animations, artwork,
  edge overhang and stacking still need visual checks in live gameplay.

## Lobby roster release checks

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

## Original score docking

A heelflip with the original UI and HUD at Screen Edges enabled moved
the score toward center and brought parked meter pieces into the picture.
The offscreen vertices were included in the bounds used for docking. The
edge path now uses the same fixed projected reference rectangle as Studio's
Skate 2 score module. It translates the authored score and active ABD
history together. The history helper keeps parked labels out of this group.
Screen edges off retains the original transforms.

Compared against the previous release at 1600×900. Checked the score
at two points in the animation, with edges off and on, at 120%
UI scale, and with edges on at 1920×810. The edge-aligned score remained
in the lower left without exposing the parked meter pieces.

## Studio layouts

Open Options → Unlimited Settings → Theme Settings with Studio selected.
Menu Appearance → Menu Layout changes the shared browser, leaving the HUD
modules and the other menu packages independent. Classic is the default.
Studio presets store this choice. Older version 1 preset files load Classic.

- Rail uses horizontal cards for the main menu, Play and unpaired pause
  menus. The D-pad and stick can move left and right. Up and down remain
  available. Paired and value-based lists keep their column for artwork,
  previews and setting changes.
- Stack puts the current action on a raised ticket with adjacent stubs
  on either side. Move left or right to deal the next ticket. District
  binds destinations to buildings and raises the selected sign over the
  street. Both support up and down as well. The secondary lists still
  use ticket stubs and street signs. The [CARI Urbling collection](https://www.are.na/consumer-aesthetics-research-institute/urbling-mitca3lrqj8)
  informed the art direction. The shapes are original vector geometry.
- The new selection motion respects Menu Animation Off and Animation Speed.
  The live preview uses the same home renderer. Bespoke screens such as
  the map, replay timeline and skater editor retain their own layouts.

### Layout checks

Tested the release in the game using a scratch profile. Moved from Play
to DLC and back, opened Play, moved to Offline and backed out. In pause,
Right selected Challenge Map. Navigated through settings to Menu Layout
and cycled the previews. Recorded each new browser in motion. The focused
tests covered legacy and current presets. No live lobby was used.

### Y2K Chrome and Magazine

The two additional Studio choices follow District. Home, Play and Pause
use both axes. In settings, up and down step through the fields and left
and right edit the selected value.
Their names in the existing preset format are `chrome` and `magazine`.
The other game styles still use their own menus.

- Y2K Chrome turns a dial around a central readout. The selected action
  rotates to the bottom. Right or down advances through the ring. Settings
  use a compact five-row selector with the same glass controls.
- Magazine prints the home and pause actions in a three-column grid.
  Left and right step through the cells in reading order. Up and down
  move to the nearest enabled column on the next available row. Play
  has a two-tile spread. Settings read down two columns per page, with
  the selected value beneath its label. The cover shrinks to a clipping
  beside detail panes. Menu Animation Off stops selection motion.
- The chrome wordmark and fictional magazine cover are original generated
  artwork embedded as JPEGs in the executable. Neither image holds any
  selectable text. The game supplies the labels, values and button hints.
  No new files are needed in the game data directory.

#### Initial artwork layout checks

- Checked the release on the main, Play and pause menus and navigated
  through Menu Appearance to switch from Chrome to Magazine and back.
  Checked Chrome pause with motion disabled and Magazine pause at
  1920×810 with the smallest window, bottom-right anchor and 115% text.
- A separate bounds harness called the layout renderer with placeholder
  text rectangles. It checked 13,824 combinations of anchor, width, list
  length, focus and motion for finite coordinates, stage overflow and
  separation from paired panes. Rotating around the cover's upper left
  originally pushed its corner past the screen. Adjusting its vertical
  pivot kept the full spread on screen. Actual font checks used the game.
- The focused tests include the two preset round trips. No live lobby
  or full workspace test was run for this visual change.

### Independent menu placement

Menu Anchor now appears only in Classic. Changing Menu Layout preserves
that choice for the next time Classic is selected. Rail runs along the
lower third, Stack fans out above the bottom edge, and District grows up
from the street. The Chrome dial centers on the screen and Magazine opens
its spread just above center. These scenes handle Home, Play and Pause.
The map and Edit Skater retain their dedicated controls.

Secondary panels reserve space for a companion preview. Chrome and
District take the right side when paired. Rail, Stack and Magazine leave
the right side clear. The stored Classic anchor has no part in this
decision. Long names on small tickets and signs split at word boundaries.

#### Navigation checks

- Sixteen focused tests covered presets, grid movement, disabled entries
  and restoring all nine Classic anchor choices. An isolated renderer
  harness with placeholder text measured 55,296 cases across Stack,
  District, Chrome and Magazine. It checked finite coordinates, stage
  bounds and clearance of the other pane on paired screens.
- Twelve silent release runs used the game fonts. For all five alternatives
  move from Home to Play, switch Online to Offline and back out. For
  Magazine also move right, down, left and up from Play before opening it.
  Verify Chrome stays centered with both default and bottom-right anchor.
  In Menu Appearance switch Classic to Rail and back with Bottom right
  saved, then check Chrome to Magazine and back on a separate profile.
- Check pause in the four new designs, including Stack with animation off
  and Magazine at 1920×810, minimum window size, 115% text and a saved
  bottom-right Classic anchor. Scope excludes live lobbies and the full
  workspace suite.

### Deeper Studio menus

The root, Play, pause and Online screens share each layout's navigation.
Use either axis to browse the hubs. Magazine moves vertically by column and
horizontally in reading order. Inside a list, up and down still move between
settings and left and right still change values. Empty lobby browsers retain
their actions. An explicit Online Panel override still takes precedence.

- Rail puts the index along the left of the map or character and uses a
  moving selection band.
- Stack opens the selected ticket in a pile and gives the detail panel
  room to its right.
- District uses right-hand street signs and places the map on the left.
- Chrome puts a chapter selector beside its spindle. The map and skater
  occupy the opposite side of the screen.
- Magazine uses two columns for chapter cards and staggered photo tiles.

The viewport determines the projection for the map, location pins, player
and compass. The full map keeps the large viewport. Page changes restart
the entry motion. Selection changes move focus separately. Changing the
layout preserves Classic's saved anchor. The Play screen omits the redundant
choice explanation. Contextual help stays on pages that explain an action.

### Desktop controls

| Input | Action |
| --- | --- |
| Arrows or WASD | Navigate or change values |
| Enter or Space | Select |
| Escape | Pause in gameplay or go back in a menu |
| Backspace or right click | Back |
| Wheel | Move through menu rows or zoom in Edit Skater |
| Left click | Activate a Studio row, tile or supported prompt |
| Q and E or Page Up and Page Down | LB and RB, including map tabs |
| Z and C | LT and RT |
| X and Y | Corresponding face buttons |
| F10 and Tab | Start and Back |
| R, F, G, H and numpad directions | Left and right stick menu controls |
| V and B | Stick clicks |
| Middle click outside Edit Skater | Confirm current selection |

Clicks use the bounds after the UI has animated and scaled. A click on a
different row moves the real selector and waits for that row to be shown
as selected before confirming. A change of page or loss of focus cancels
the pending request. Native movie controls and special editors without
click regions still use the controller navigation keys. Text prompts keep
their typing controls. The keyboard does not drive the skater in gameplay.

### Edit Skater preview

Drag on the clear part of the preview to turn and raise or lower the view.
Use J and L to turn, I and K to move vertically and plus or minus to zoom.
The wheel zooms about the model. The following shortcuts also appear as
clickable controls during desktop use.

| Key | Preview |
| --- | --- |
| F1 | Auto framing, full body, face, torso or shoes |
| F2 | Saved scene, Pete's, Slate, Paper, Sunset or Lagoon |
| F3 | Room lighting, Daylight, Warm, Cool or Softbox |
| Home or middle click | Reset the preview |

The board keeps its own framing. The additional studio backgrounds are
procedural sweeps drawn before the skater. The light controls adjust the
room's irradiance coefficients for the skater only. Leaving the editor
clears all preview overrides and preserves the saved room preference.
The preview retains the fitted shoe mesh where the sock lining has added
vertices that the original shoe morph stream cannot address.

Six silent controlled runs checked the Stack framing and Sunset, the
Chrome gesture list and Lagoon, the District editor and Paper, mouse
navigation into the Rail map, keyboard navigation into the Magazine map
and the last Rail Online tile. The fresh profile also exercised the waist
lining, whose generated vertices are outside the original morph stream.
These checks used scripted input and did not enter a public lobby.

## Further UI experiments

These are proposals. None is enabled by this release.

1. **Practice pin.** Pick a trick in Trick Guide and keep its Flick-It
   diagram on screen after leaving the guide. On landing, briefly show
   the recognized trick and let the player retry without reopening the
   guide. Retain the selected trick ID and stance, then release the guide
   scene and preview skater. Yield to the required trick during S.K.A.T.E.
2. **Line receipt.** Expand a collapsed last-line total into a series of
   tickets showing landed tricks, multipliers and the points banked.
   Collect completed sequence IDs from TricksBackend, avoiding duplicate
   rows during the score animation. Show a landing grade only when the
   active physics model provides one. Keep the receipt out of party and
   online scoreboards.
3. **Recent spots.** Add a filmstrip below the challenge map for the last
   few successful teleports, with a favorite star and the district name.
   Store the destination key and world from the map, never a translated
   label or a raw position. Resolve it against available destinations
   each time so removed imports and locked challenges cannot be selected.
4. **Session contact sheet.** Turn the pause screen into a scrapbook of
   today's best line, most skated district and latest replay. Use session
   deltas so a maxed-out career save cannot fill it with old records.
   Keep the thumbnails ephemeral and render them only on demand.
