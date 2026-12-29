# Unlimited cross-city play and editor checks

## What is available

Use Party Play's game filter and location selector. The converted Skate 1
city and the matching original data are separate inputs. Set SKATE1_GAME_ROOT
to the disc or extracted root if the sibling Skate 1 install is unavailable.
The original missions archive supplies the eight S.K.A.T.E. setups. Missing
mission data omits that entry. Existing Spot Battles do not need this archive.

- Skate 1 S.K.A.T.E. includes Oliver Elementary, Community Center, PJ's
  Mansion, Matrix Plaza, The Parkade, Art Gallery, X Games and Skate Plaza.
- Skate 1 Hall of Meat adds Mega Compound and Mini Mega. These are PC
  extensions using the approaches to those spots.
- With the tested Skate 3 data linked, the existing Party Play list has
  32 Spot Battles, nine S.K.A.T.E. setups and 17 Hall of Meat entries.
  Select **1-Up** for a local match on a linked Skate 3 course. The
  base data has ten courses. This test installation lists fifteen with
  optional packs. Without a linked venue the selector skips 1-Up.

### Offline 1-Up

The imported 1up_univ_02 graph has 21 states. Its scripts determine the
order, starting locations, timer, score comparison, penalties and winner.
The [local wrappers](../../crates/skate2-core/src/challenge/script_fixes.rs)
adapt four remapped handlers for Party Play only. Setup 7A545094D978F0CA
counts local seats while running the original setup. Timed setup_run
234F38656C4E55CF restores the active competitor after the other seats
teleport. Countdown 550DC8002D1B26F1 prompts the next player. Results
166A77C529D36AA3 forwards standings and letter counts to the local
Rematch, Exit and Change Event actions. The lowest count wins. The
original menu uses the existing Spot Battle selection artwork for the
extra game. No network session is required.

### How the venues are built

High confidence in the input identities. [The venue table](../../crates/skate2-core/src/skate1_city/party_venues.rs)
pairs mp_skate collections with the matching OL_skate mission in
data/big/missions.big. The library collection actually names the Skate
Plaza attempt in he_p1_skate02. The runtime keeps the original spawn and
waiting locators and reads player sublocations ahead of the general map pin.
The school marker and the first player's start were about 13 metres apart.

[Mission loading](../../crates/skate2-core/src/skate1_city/party_missions.rs)
uses the location and trigger dictionaries in the mission RX2. Read the
big-endian bounding object reference at byte 0 of the 16-byte collision
record. Pair its volume with the instance transform. All eight mounted
setups yielded region data. The session tests each player against the
bounds, then the primitive when present, before publishing enter/exit
events. Mission indices reserve the high bit to separate them from city
indices. The school run entered and left local volume 0x2454203e38706.

Medium confidence in the PC adaptation. The host runs its Plaza Stairs
turn graph or Mega Compound injury graph. The former uses Skate 1
SpotVolumes and the outer ScoringBoundary as the challenge boundary.
The host handles scoring, bail decisions and player changes.

The mounted Skate 2 handlers B2960144C6DE87E6 and B3E8585A65EAEEE3
start scoring after the leader leaves TurnBasedStartVolume. Handler
7ABF334A91E82D3F does the same for the follower. Handler 92365F85E2E03EA1
checks the active leader, lockout and VolumeID before marking the matching
SpotVolumeEntered. Using the outer boundary as the start left judgement
inactive until the timeout at about 300 ticks. The school trace at a
200-tick release crossed the authored volume before that timeout. The PC
bridge adds an independent box extending 1.5 metres horizontally and three
metres vertically from the attempt start. These dimensions are PC choices.
The scoring volumes still come from the disc.
No original cinematics or game archives are included.

## Subway and travel

Enter a Skate 1 station on foot or on the board. Use D-pad Up or Down
to choose a different station, A to travel or B to dismiss the list.
Each press moves one stop. The overlay consumes all four directions
before native and custom gestures. Steering no longer scrolls the list.
Leaving the station resets dismissal. LB recalls the station menu and
LB+B travels to its selected stop. Away from stations the ordinary
Time Travel action remains available where supported.

The nine train_stations records in skater.bin supply three local region
IDs per stop. Each has a separate map pin and arrival transform. The
[station table](../../crates/skate2-core/src/skate1_city.rs) records those
IDs. In addition to career trigger contacts the PC control accepts a
position within 12 metres horizontally and less than four metres vertically
of a pin or arrival. This accommodates Free Skate. The phone control and
the proximity test are PC additions. Automatic entry follows Skate 1's
TrainStationRegion scripts in the supplied vault. B90CDF2E431640CF
handles local entry and 2F8C2648911E5C46 clears the overlay on leaving
the last region. C9AFE1E1749926A6 sets up the station. The PC list
uses those regions and the station names with a new presentation and
arrival guard. It does not play the original menu movie.

The mounted test checked all nine stations, 27 trigger IDs and 144
forward/reverse choices. A live run entered Upper Suburbs from Free Skate,
selected Lower Suburbs and crossed from region 0x2862003e38706 to
0x2862603e38706. The skater settled near (283.52, 169.12, -1550.85).

Travel selects the nearest eligible elevation band when floors overlap.
The short local search checks support and clearance out to 3.2 metres.
A paired-city floor can be farther away. The travel camera can switch
to Dust at obstructed endpoints. This does not test the entire flight
path for obstructions.

## Additional gallery surfaces

Open Board and select Grips for Wheel Artwork and Truck Artwork.
Use the equipped hat's wear options for Hat Artwork. Each selector
cycles through occupied gallery slots and Off. Board and Outfit store
and clear their own choices independently. The projection uses a
2 to 1 canvas fitted to each mesh in its rest pose. Opposite wheels
and trucks share folded coordinates. The hat print targets the front.
Transparency leaves the underlying material visible. Centering can
vary on asymmetric models and third-party meshes.

## Visuals and diagnostics

- See [Restore Defaults and animated previews](unlimited-studio.md#starting-a-fresh-skater).
  The mounted editor tests covered both genders, equipped parts, inventory
  and receipts. The animation test compared the full-resolution gallery
  pixels at 0, 80 and 290 ms, including transparency.
- The Skate 3 package samples adjacent transforms and opacity for matching
  timeline children. Nine mounted camera routes passed 121 samples each.
  Live crossbar navigation visited local photos, backed up, visited replays
  and returned to row 1 with no folder open. Both browsers keep the home
  camera. A separate Free Skate check reached the linked endpoint near
  (-2653.10, 130.10, -74.03), returned to MainMenu near (-2656.08, 107.14,
  -37.08) and restored selection 2. Player-space takes remain unverified.
- Windows music checks application, album and track number as well as
  artist and title. Transport requests refresh the cover. Recheck an
  unchanged identity after 12 seconds, or two seconds with no art.
  A failed read releases the session manager. Live switching between
  media apps with indistinguishable metadata still needs a separate test.
- Rain now sorts the draw instances directly. A deterministic CPU probe
  compared all 4,118,608 ordered drops over 2,000 frames with changing
  intensity, camera and time steps in an empty world. It found no change
  in the ordered values. This is a correctness comparison.
- SKATE2_FRAME_PROFILE adds per-window p99 redraw time, commit, resident
  memory and peak commit. Short rainy runs at 1152 by 648 used noon SDR
  and 23:00 FP16 HDR. Both travelled from the Skate 2 approach near
  (1155.94, 98.98, -373.11) to the paired landing near (462.72, 101.67,
  -843.00) in Skate 1 when the exact floor was absent. Both restored the
  gameplay camera. Median window p99 was 7.20 and 7.22 ms respectively,
  including windows with stalls over 3.6 seconds. Peak commit was 3,323
  and 3,348 MiB. This run includes loading and does not establish a
  sustained frame rate or memory trend. A separate SDR check pressed LB+B
  again after arrival and returned to Skate 2 near (1164.69, 86.67, -371.32)
  with the gameplay camera restored. The supported fallback changes the
  return coordinates.

## Reproducing the match checks

[Run the Party Play script](../../tools/test-party-matches.ps1) with the
mounted roots, a scratch profile source and the converted city among its
companions. Supply the executable and configuration as usual. The following
switches select independent checks. The default suite still runs all three
games at its previous locations.

| Additional arguments | Test |
| --- | --- |
| -Modes oneup -Styles studio -PlayerCount 2 | Library 1-Up, elimination, results and exit |
| -CrossCity -Modes skate -Styles studio -PlayerCount 2 | Art Gallery, five sets and five misses, then exit |
| -CrossCity -Modes spot -Styles studio -PlayerCount 3 | Library Exit, three rounds with a scored trick, then exit |
| -CrossCity -Modes hom -Styles original -PlayerCount 4 | Mega Compound, three rounds and a rematch |

Use [the checker](../../tools/check-party-matches.ps1) with the same options
when reviewing retained logs. A controlled-run timeout alone cannot pass.
For Spot Battle the smoke test now varies the flick timing on successive
turns. The previous 300-tick flick scored a kickflip in the trick HUD well
before the Library Exit markers and all three players finished with zero.
The checker rejects that run.

These are local shared-pad matches using synthetic controller input through
the game. The integration tests separately exercise individual pad ownership
in setup, restart and venue switching. Physical controller disconnects and
successful human follower copies remain untested.

### Previous release results

Built with build-release.bat. The combined executable SHA-256 is
`B0F60BEBBD84587DE4EF80111894C13BBEEED81359F75D9FFBE3C0274EB78D43`. The
focused suite passed 48 core checks, seven mounted checks, 14 integration
tests, three animated graphic tests and 29 weather, lighting and shader
checks. The full workspace gate was not run. The compiler still emits
warnings. Earlier test builds covered subway, return travel, HDR and
camera checks above and a 20-turn four-player Campus game through Change
Game. The final revision changed the S.K.A.T.E. start trigger and scripted
Spot Battle inputs.

- Art Gallery scored all five sets at a 230-tick release. The five misses
  produced a 0 to 5 letter count after ten turns. The game returned to
  the main menu. The prior run with the same input missed the scoring
  window.
- Library Exit accepted an in-zone kickflip. The final scoreboard showed
  100, 0 and 0 after nine turns. The results background stayed white in
  the capture. The score rows and quit prompt were readable and the game
  returned to the main menu.
- Mega Compound completed 12 turns. In seat order the scores were 17,696,
  9,917, 8,969 and 9,483, with ranks 1, 2, 4 and 3. The next countdown
  belonged to player one after the rematch.
- A second Skate 1 test used Oliver Elementary, a 200-tick release and
  the Skate 1 package. All five sets and misses reached results, followed
  by player one in the rematch. The other six S.K.A.T.E. venues and Mini
  Mega have data checks only.

## Extended release checks

The following checks used synthetic controller input, silent audio, scratch
profiles, the converted Skate 1 city and the installed companion set. Each
match had to load the intended mission, reach results and return to the
main menu. S.K.A.T.E. also required five leader successes and five failed
copies. The first five rows used the preceding release. Skate Plaza and
The Parkade used development builds. No script granted any trick or letter.

| Skate 1 venue | Mode | Turns | Player 1 and 2 | First-player flick ticks |
| --- | --- | ---: | --- | --- |
| Matrix Plaza | S.K.A.T.E. | 10 | 0 and 5 | 208 |
| Community Center | S.K.A.T.E. | 10 | 0 and 5 | 278 |
| X Games | S.K.A.T.E. | 10 | 0 and 5 | 217 |
| Mini Mega | Hall of Meat | 6 | 12,544 and 8,319 | Bail at 540 and 430 |
| PJ's Mansion | S.K.A.T.E. | 10 | 0 and 5 | 233,233,233,233,215 |
| Skate Plaza | S.K.A.T.E. | 20 | 0 and 5 | 301,301,294,301,294,312,300,296,298,295 |
| The Parkade | S.K.A.T.E. | 52 | 0 and 5 | See below |

For The Parkade, allow at least 67,000 ticks and set
`SKATE2_DIAGNOSTIC_PARTY_FLAT` to
`378,373,373,373,382,373,373,373,382,373,382,374,373,373,373,373,373,382,374,382,373,382,373,373,377,377,377,377`.
The approach speed varied across runs. Early flicks could miss the scoring
volume, late ones could roll off the ledge before the pop. The above
schedules describe successful runs, not deterministic guarantees.

A development build entered Upper Suburbs, opened the station menu with
LB released, moved down one entry and accepted with A. The trace recorded
(0, 1), then (0, 2). The arrival near (283.51, 169.12, -1550.85) showed
Lower Suburbs with the list dismissed. The overlay follows the authored
triggers with PC text and prompts. No original game data was bundled.

### Results presentation

The first attempt reset the party fade when the script opened the local
results. A replay could still end on an all-white frame, even with the
challenge cover and the outgoing Spot Owned movie hidden. The renderer
now samples a single graded, HUD-free gameplay frame during a turn and
keeps it for local results. It uses one GPU texture at the scene size,
sampled at most once every 650 ms. Resizing clears it. A match with no
usable frame falls back to the current scene. The game continues handling
replay events and prompts. This intentionally produces a still backdrop.

### Validation

Built with build-release.bat. The targeted suite passed 69 core checks,
three additional mounted checks and 14 integration tests. The mounted
checks covered all station exits and the existing disconnect handlers.
Gallery tests round-tripped the four simultaneous choices for both
skater genders, checked the outfit and board groups and tested a folded
wheel projection. Two research probes and the full workspace gate were
not part of the release checks. Compiler warnings remain.

The first working backdrop build passed Library Exit with three players,
nine turns and 100, 0, 0 points. Library 1-Up ran for seven turns. The
second seat started, the first won and the final letter counts were
0 and 3. Both results screens showed the game behind the score rows
and both exited to the main menu. The Party Play checker independently
accepted the Library 1-Up log.

Aletown 1-Up used the linked 1up_dwtn_03 mission with three seats.
Player 3 took the first turn. All ten prompts led to completed runs and
the game returned to the main menu with ranks 1, 2, 3 and penalties
0, 3, 3. The three-player check and the Library runs used development
builds. They do not cover all fifteen linked course definitions.

## Celebration graphics and gameplay transitions

The original NIS manager still receives Create, SetState and Destroy.
Its native clips issue the sound events. The replacement only draws
the graphics. Select Owned Banner or Killed Banner in Theme Settings.
The two full packages apply their own selections.

- Skate 1's screens/challenge/ownthespot and the separate English
  languages/ownthespot/ownthespot_english movie have matching tracks.
  The four 92-frame corner sequences start at one-based frames
  2, 94, 186 and 278. The first holds at 50 and exits at 81.
  The mounted screens archive has no matching Killed It movie.
  The Skate 1 preset retains Skate 2's Killed It.
- The Skate 3 challenge movies ownthespot and killedit have 211
  and 212 root frames. Their Start and Finish labels span 3 to 202
  and 2 to 200 respectively. The separate NIS owned movie contains a
  player field and is not the spot award. The port uses the challenge
  geometry, textures, transforms and timed text fields with a local
  font and English labels. The Owned mask is omitted. Glow and blends
  can differ. Missing movies use the native Skate 2 presentation.
- Game Transition now covers challenge changes, NIS bloom and the
  marker return. The original white challenge path still uses post FX
  when available and the screen cover otherwise. TV Static uses
  RespawnNoise in the final pass, including its scrolling texture.
  Marker timing comes from PlayerUI. Online boundary warnings retain
  priority. The setting is independent of HUD package selection.
  Travel, menu dimming and Hall of Meat impact grading remain separate.

### Release checks for celebrations and transitions

Fourteen focused PC tests passed. They covered the native spot banners,
Skate 1 and Skate 3 mounted movies, the original noise shader, shared
transition modes, NIS and challenge post effects, score presentation and
gallery animation. The settings integration fixture stored TV Static
across a restart with Studio and Original selected.

Silent Free Skate runs with SKATE2_DIAGNOSTIC_BANNERS=1 sent scripted
presentation commands to the live manager. Frames 339 and 389 showed
the Skate 1 corner or Skate 3 crown. Frame 619 showed the Skate 3 skull.
These checks isolate presentation and do not exercise campaign scoring.
The marker-return demo at tick 428 showed scrolling snow with TV Static
and a pixelated scene with Pixelate.

The same marker return also showed the expected White, Black, Blur
and None treatments. Library 1-Up with TV Static enabled completed
seven turns, scored 0 and 3, displayed results over a gameplay frame
and exited to the main menu. The match checker passed. The editor
showed the revised print above the brim of the tested cap. Both trucks
were visible in the earlier board check. Wheel faces were edge-on, so
the wheel check covers the projection math and saved selections only.

Release SHA-256 `2F04C146A1EF8ED99E2F26C490725C1AFE083847E9643324A631A3CAFD3D3D28`.

## Regional map and city transit

> Historical release notes. The All tab, ferries and regional transit
> menu are retired. See [current linked city behaviour](#linked-city-navigation-and-presentation-unlimited)
> for the active challenge list, city tabs and Skate 1 subway.

**Theme Settings → New Map** adds game tabs to the Studio Challenge Map.
It defaults to Off, which keeps each package's existing map. When enabled,
all four packages use the saved Studio presentation for this screen.
The HUD, minimap and other menus retain their own settings.

LB and RB change tabs from any list or destination panel. Switching
games opens that game's root and clears the previous selection. The
browser starts on the current game and skips unavailable games.

| Tab | Contents |
| --- | --- |
| Skate 1 | Own the Spot and Locations |
| Skate 2 | The regular Stuff categories, including nested location types, Property, Hall of Meat and local Skate 2 DLC when available |
| Skate 3 | Own the Spot, Film, Photo, Own the Lot, Gaps, and Locations grouped by district and installed park |
| All | Combined map with a circular cursor |

The game tabs share Studio's picker, full-resolution overhead preview,
icon renderer, compass, scale and prompt strip. The career controller
still filters categories by progress. It handles the info screen, service
dismissal, purchases, retries and the Hall of Meat panel. Free Skate
uses its own locations and omits challenges.

| Control | Game tab | All |
| --- | --- | --- |
| D-pad | Move through the list | Cycle pins, including overlaps |
| A | Open a category, inspect a destination or confirm | Select the highlighted pin |
| X | Switch available and completed lists at the Skate 2 root when offered | Filter activities and teleports |
| Y | Toggle compact and full map | Fit all maps |
| Left stick | Navigate menus | Pan |
| LT / RT | | Zoom out / in |
| Right stick click | | Recenter on the player |
| B | Back one level | Return to the preceding tab |

The All tab is schematic. Each city or district uses its own overhead
projection. The distance between cities has no physical meaning.
Amber marks activities, coral marks replays and mint marks travel.
A press in open water has no destination. The charts build from
installed streams as needed, one linked sheet at a time.

[Region](../../crates/skate2-core/src/ui/region.rs) uses the existing
FELocation catalog, converted Skate 1 locators and linked Skate 3 spots.
The combined map adds active and completed career entries with known
spawn points. Multiplayer missions stay in their own modes.

### Transit stops

**Theme Settings → City Transit** defaults to On. Approaching a stop
within nine metres horizontally and 3.5 metres vertically opens the list
during ordinary local skating. Choose with the D-pad, press A to travel
or B to dismiss until departure. The arrival guard suppresses a prompt
at the destination. The existing Skate 1 subway uses its original regions
and remains independent of this switch.

| Line | Stops |
| --- | --- |
| New San Vanelona shuttle | Waterfront, Matrix Plaza, San Van Dam |
| Ferry | Waterfront ↔ Loading Docks |
| Port Carverton shuttle | Loading Docks, Campus Entrance, Plaza of Solitude |

The stop identities are mounted Skate 2 FELocation keys and Skate 3
spot keys. The cross-city pair is F_WF_Waterfront, 0xb8498233e89e527e
and Industrial's Loading Docks, 0x4a2ffcbaa99e4efd. They map to separate
streams near (786, −59, 883) and (−458, 1, −99). The routes, proximity
radii, schematic crossing and names for the services are PC additions.
The existing flight, terrain and scene handoff do the actual travel.
No new vehicle, cutscene or game archive is required.

### Earlier directory and transit checks (before game tabs)

Windows release SHA-256 `E1E0D3C1A6045CB5427B08D91CBBC9716FECB0478F4DFF1BBADFB2F344CFF4E3`.

The mounted career save produced 49 Skate 1 entries, 176 Skate 2
entries and 41 Skate 3 entries, 266 in All. Counts depend on progression,
linked games and installed packs. Skate 3 supplied teleports only.
With all games linked, the directory exposed 16 map sheets. Texture keys
are normalized before lookup to match the GPU registry. The tab sweep
loaded each distinct cached sheet once before travel.

To reproduce with a scratch career save, enable New Map and open the
pause map from Skate 2. Press RB twice to reach All, A for the circular
cursor, then D-pad down twice to cycle Junk Jiving and The Right Grind.
B returns to the directory at the same item. RB switches to Skate 1.
Enter View Map and select Junk Jiving to load the converted city.
In the Skate 1 package, LB from Skate 2 followed by two X presses
isolated the 20 activities and 29 teleports in turn. In the Skate 3
package, RB then Down and A loaded The Carvatron in University.
The test client supports `SKATE2_DIAGNOSTIC_ATLAS` with a comma-separated
list of capture ticks during `main-menu-gameplay`. It opens the pause
map via controller input before `SKATE2_DIAGNOSTIC_PRESSES` takes over.

In Original, the cursor launched Rock the Gap. With New Map Off, Studio
retained the normal Stuff menu and single-city Challenge Map. Free Skate
runs at the two ferry terminals triggered the menu without LB. Selecting
the ferry transferred the skater to the opposite port without immediately
presenting a return trip. Both directions were exercised before the
texture-key and header fix.

The focused suite passed 210 core checks plus four external-data checks
(Skate 1 stations, retail Skate 2 HUD timelines, Skate 3 camera tracks),
14 Party Play, navigation and settings integration checks and a linked
district route test. The flat Downloaded category test checks both
Skate 2 categories, the district slots and the two Skate 1 groups.
It previously counted an additional category removed with Skate It.

Final release playtests repeated all four map styles, the legacy map,
the Waterfront to Matrix Plaza shuttle and the Loading Docks to Waterfront
ferry with silent audio and scratch saves. All seven runs exited normally.
The installed executable matched the release digest above.

### Studio map tabs release checks

Windows release SHA-256 `DEC44A114371E8BFD6D7FBFE1481B24252E978D6D037BCEF56A6630E98956AF3`.

232 focused checks passed, including 213 core tests, four checks against
game data and 15 integration and route tests. The regression cases cover
game-specific categories, passing list controls through to the regular
controllers, bumper edges, the All cursor and Free Skate filtering.

Six silent runs used scratch saves and the existing companion archives.
For captures set `SKATE2_DIAGNOSTIC_ATLAS` to comma-separated frontend
ticks, then use `SKATE2_DIAGNOSTIC_PRESSES` after the pause picker opens
the map. In `main-menu-gameplay` capture from tick 1540, or from 2950 in
`main-menu-freeskate` with a starting location selected.

- Studio opened Locations and Landmarks, toggled full map, then switched
  to Skate 1 and launched Junk Jiving from Own the Spot.
- The Skate 3 package previewed University and Downtown and teleported
  to The Carvatron in University.
- The Skate 1 package opened Locations, cycled pins on All, returned
  with B and switched to Skate 2.
- Original toggled the completed list and launched Rock the Gap.
- With New Map off, Studio still showed the existing Downloaded group.
- Free Skate started at the Library. The Skate 2 Locations list opened
  into types, then LB switched to Skate 1. Oliver Elementary showed a
  Teleport confirmation. Back and RB returned to Skate 2.

### Skate 3 solo challenges on the New Map

Link Skate 3 and any owned packs in the existing content settings. In
Career, open the New Map and use LB or RB to reach Skate 3. Select a
category, select an event and confirm. The district preview follows
the event, including when moving between installed parks. Locations
still leads to the travel lists. The All map also accepts event pins.

| Category | Disc | Additional linked DLC | Total tested |
| --- | ---: | ---: | ---: |
| Own the Spot | 16 | 8 | 24 |
| Film | 19 | 6 | 25 |
| Photo | 22 | 8 | 30 |
| Own the Lot - Gaps | 33 | 13 | 46 |

The pack test covered San Van Party Pack, After Dark, Danny Way,
Maloof NYC, Black Box and Skate.Create. The first four supply two spots
each. Black Box adds four gap events. Counts reflect the mounted banks
and available host objective functions. No game data is bundled.

[The adapter](../../crates/skate2-core/src/skate3/solo.rs) reads
`data/db/challengebanks/main.vlt`, the mounted pack banks and
`data/db/challenge_local_data/<name>.vlt`. Global types 9, 7, 38
and the named gap subset of 42 identify the four groups. The global
references 0xbe84e2494e2fc3aa and 0x3677267f3aecf0c8 point to the
Own and Kill records. The separate PointRequirement fields give
600/1000 at Library Exit and 650/1000 at Bump Riser. Using local
defaults here would give incorrect targets. The gap records have
their objectives directly on the global record.

Each entry requires a title, a mounted district, a locator and its
own local bank. Solo records get separate keys to preserve the
multiplayer records. Skate 3 TU3 uses 64-bit trigger IDs (0x82925428,
0x82dd7818). The adapter maps quoted IDs through the same function
as collision dispatch before the host's floating-point comparison
(0x82e21b78). The host evaluates the imported objective Lua
(0x82d4a9f0) and its EnteredVolume binding (0x82d4ace8) after the
normal map start sequence (0x8274f800).

GenerateHullName (0x82e0ec30) falls back to the activity name. Where
the Vault omits an explicit hull, supply the original name so the
loader requests e.g. `photo_univ_06` in place of a save key. The Art
Gallery has gap trigger IDs in the district simulation tiles themselves
(e.g. 3202084649601668036 in `csim_150_-150_high.xsf`).

The offline objective VM reads begun trick keys from the scoring
output (BeganTrickGroup, 0x82d47370), half spins from the current
air, successful air completion and the finished sequence score.
The Secret Tunnel and Dan Drehobl's Photo compare earlier objective
states to Flow.eObjectiveStatus.Complete. These bindings implement
the observed Lua calls with host data. Exact frame parity with TU3
is unverified.

This is an offline adaptation. Skate 2 supplies the spot and film
state machines, including the host attempt and results UI. Film and
Photo use the Own objectives. Gaps can also run as standalone attempts. See the Own the
Lot section below for playlist support. Original photo production,
cutscenes, career progression and scripts requiring missing services
are outside this adapter. Original Kill thresholds are imported for spots.

The ignored `linked_solo_challenges` test takes SKATE2_GAME_ROOT,
SKATE3_DATA and optionally a platform path list in SKATE3_SOLO_PACKS.
It selected each event through the map, confirmed the preview and travel
action and stepped the loading state with simulated asset callbacks.
It launched 90 events with the disc and 125 with the linked packs,
compiled 179 and 255 objective scripts respectively and verified
spot completion using injected source boundary and volume IDs with
a simulated 5,000-point sequence. This checks objective processing
independently of the streamed geometry or an actual player's line.

#### Spot run-ups and replay policy

High confidence for the mounted locator data. The Skate 3 catalog keeps
GlobalData.Location for the district and pin. For Own the Spot it also
resolves LocalData.StartLocation in the mission's Sim collection map and
payload. The matching location descriptor supplies its first sublocation
when present, otherwise its own transform. A global start name resolves
against the district locators. Missing start data falls back to the
existing challenge teleport. Map travel and the retry marker use that
same position and facing. On the tested disc and packs, 22 of 24 spots
had mission-local starts. Two Industrial spots named global locators.
For example, ots_univ_03 starts near (15.61, 156.41, -727.65) and has
its pin near (33, -622) in the horizontal plane.

Unlimited adds **Owned / Killed Replay** in Theme Settings, off by
default across menu packages. Solo highlights use the alternate
definition at +0x50 for Killed It and +0x10 for Owned in
AddHighlightUsingDefinition (0x82cd7828). PlayHighlightReel
(0x82cd7ef8) can now send the result to the HUD and take the existing
empty-reel completion path without entering replay. This also covers a
missing recording. The HUD uses the existing award movies and styles.
Its PC timing follows the banner preview at 60 ticks per second, with
Owned exiting at 180 and closing at 226 and Killed It closing at 240.
Party Play, online play and other challenge types keep their own paths.

With replay on, the main map keeps its original ICE shot. In additional
worlds the shot follows the recorded camera, field of view, near clip
and stream focus and skips the donor breadcrumb teleport. The linked mission's donor scene
still provides the timeline. Both Aletown Alley and Arbor Ledge requested
the Skate 2 Art Structure takes in the original challenge trace.

For regression checks run `linked_solo_challenges` twice in separate
processes with scratch save roots. Leave `skate2-spot-replay.txt` absent
for the first and write `on` for the second. The test alternates just
over the Own and Kill requirements, checks the selected presentation,
autosave and return to the running state. For a live diagnostic run with
a scratch save, `SKATE2_DIAGNOSTIC_SPOT_SEQUENCE` accepts the demo tick,
boundary ID, spot volume ID and score separated by commas. The test log
prints those trigger IDs. This checks the mission response to injected
events. Controller-only wins require separate verification.

Release check for `6CE39AF61573B289096670D240D384296D2DABC06B4FCBCF63F1414E07E0F2D2`.
With the linked packs, 24 spots passed both policy branches with
simulated scores. In silent live runs, Aletown Alley entered near
(-123.64, 458.84) and showed Killed It above continuous skating.
Bump Riser entered near (253.02, -145.54) and showed Owned over
the recorded approach with the full rider and board in view.
Both traces returned to challenge_running and requested AutoSave.
The opt-in shot was checked with the Skate 3 package and the default
popup with Studio. Other maps were not individually capture-tested.

#### Solo release checks

Release executable SHA-256
`46CCEEA9CCA432820F47965ABE805D317A434D15DF22F18BCE3ECE663EF50016`.

Six silent runs with scratch saves used the actual tab, selection,
confirmation and travel path. Bridging the Gap, Bump Riser, The Art
of Rail, Bank to the Future, Grind Sanity Shot and The Secret Tunnel
all reached `challenge_running` with the expected district, title
and objective HUD. The logs had no script errors. The first Photo
requested the original University mission. The runs covered Studio
and the Skate 1 and Skate 3 menu packages. The two regression
selections passed 209 and 114 tests respectively (overlap possible).
Six additional original-data career checks and 15 settings, navigation,
transit and Party Play checks passed. These runs do not establish
end-to-end human completion of every goal.

### Own the Lot in Career

Open the New Map, switch to Skate 3, then choose Own the Lot. Pick a
lot and a stage. Successful stages count once, in any order. Return
to the lot list for the next stage. The separate gap shortcuts still
work and share progress with their parent if the bank lists them.
Linked progress is saved per save root in `skate3-lots.txt`, separate
from Skate 2 progression. The file contains one stable linked challenge
key per win. Unmounting a pack leaves its completion history intact.

| Mounted source | Lots | Stages |
| --- | ---: | ---: |
| University, Downtown, Industrial | 10 | 85 |
| Black Box | 1 | 8 |
| San Van Party Pack | 1 | 8 |
| Danny Way's Hawaiian Dream | 2 | 11 |
| Maloof Money Cup 2010 NYC | 2 | 12 |
| Total tested | 16 | 124 |

After Dark and Skate.Create contributed no playable lots. The older
Maloof record `otl_mmcp_01` lacks a mounted district here, and
`otl_dwgh_01` lacks a matching map locator. Only fully resolved
playlists appear. Isolated gap shortcuts and orphaned or unused
survival records don't determine membership.

[Lot import](../../crates/skate2-core/src/skate3/lots.rs) reads the
ordered RefSpec array 0xabe749c80e8adbce from the type 52 global
record. Each child uses its own local Vault, locator, timer, boundary,
indicators, mission hulls and objective scripts. The parent references
the TU3 freeskate graph 0xf17b6509256ee58b. The child graphs include
freeskate_ol_accumulation (0x7ebfd3a1198e2c1a) and freeskate_ol_gap_tag
(0x3225ba51764ba0e4). The former's run_challenge handler distinguishes
completed sequence score and grind distance. Its setup reads
FreeskateRequiredPoints. The linked adapter uses the local type
0xa74fec89c254dc43 and target 0xe2210cb6d497fefb, runs the source gate
on landed sequences, and displays percent so 40,000-point targets
fit the host's signed 16-bit fraction field. Tag summary objectives
use their fractional count, including Chan Center's six of twelve.
Hidden individual goals still evaluate. TU3's 3flips group supplies
its eight trick references from the linked DB.

The Skate 2 prototype mission inventory and May and retail strings
show Free Skate Activities. No equivalent lot parent was identified.
This is a PC solo adaptation using the offline Skate 2 challenge
graph for starts, retries, and results. It does not port team play,
Skate 3 career rewards, cinematics or the original automatic lobby
flow. Four unavailable trick goals use explicitly relabeled host
alternatives. Super Ultra Megapark uses a tweaked grab with three
seconds of air, Quarry uses a late flip over the original gap, Maloof
NY uses a slide and Dream Track uses a late flip. Stock physics and
the disabled Plus option are unchanged.

### Own the Lot verification

Release SHA-256
`1FD418D235818B3A16C708698F4DF68679DEC62FBBAD69729C256BC624EE98A1`.

* 209 focused tests and 15 integration checks passed. The external
  `linked_solo_challenges` test opened 146 events and compiled 473
  predicates with just the disc, and 207 events and 696 predicates
  with the linked packs. These totals include the other solo categories.
* With `SKATE3_TEST_LOT_RESULTS=1` and an empty scratch
  `SKATE2_SAVE_ROOT`, all 85 disc stages and all 124 stages in the
  combined run reached win results, accepted Continue, exited the
  activity and recorded one key each. This checks routing with a
  completion helper. Separately, simulated sequence scores tested
  Quarry at 249 and 250 and Black Box at 3,250 and 6,500.
* In the silent native build, controller inputs navigated the map and
  started Quarry's Where is Stairbank? A short attempt scored 81 and
  stayed active. Alternating flip directions with spins and landing
  into manuals reached 267, won, and saved 1/8. The source script
  checks sequence points without a dedicated stair volume. The
  successful input started with a push at gameplay frame 620,
  then seven 96-frame cycles from 648 with 22 frames of crouch,
  five of diagonal flick and half-stick manuals from frame 40
  through the end of each cycle except the last.

* With San Van Party Pack mounted, Marraffa's Tricky Triangles
  failed to award a win on an approach that crossed only the second
  volume. Steering right (0.71 for 30 frames starting at 736)
  crossed both 0x2c701706003d143a and 0x2c701706003d143c in order.
  The HUD showed Challenge Complete and Marraffa's Skatepark 1/8.
  Use 13-frame pushes every 38 frames from 630 and 8-frame pushes
  every 42 from 670. From frame 748, crouch for 26 and flick up
  for five every 136 frames. Release push before the results screen.
  A repeat ending the pushes by gameplay frame 1023 accepted
  Continue and wrote the win to disk.
* Maloof Manual Madness registered the first volume. Attempts bailed
  at the raised pad or bounced back without reaching the second
  volume. This covered failure and retry UI, with no skating win
  confirmed there. Black Box Park could list its stages but showed
  "Map unavailable" in the preview. No playthrough of every stage
  or whole-lot controller clear is claimed.

## Linked city navigation and presentation (Unlimited)

* The live career imports only the Skate 3 Own the Spot category. The
  conversion fixtures for film, photo, lot gaps and multi-stage lots remain
  available to the corpus test. This change does not erase completion keys.
  New Map cycles the installed game tabs. Only the original San Vanelona
  station triggers and their phone shortcut open a transit selector.
* Challenge Markers selects the world ribbon pack independently of menu,
  HUD and map icon styles. Stock uses the two Skate 2 VI resources. For
  Skate 3 the player-supplied miscload and miscboot archives provide the
  additional spline definitions and 64-pixel ribbons. The purple variation
  substitutes the purple foreground and background pair for the default
  orange path. Other explicit event colours retain their director IDs.
  Skate 1's visual treatments use a different format. Its brushstroke
  and ribbon alpha are adapted onto Skate 2 strips. This does not import
  the Skate 1 treatment controller. Missing donor files fall back to stock.
  Off skips drawing the VI pass without removing triggers or radar icons.
* The radar supplements MapIconManager with linked spot locations and
  save status in the active stream. Use local skater frames for moving AI
  markers and station exits for Skate 1 travel pins. A pro marker indicates
  an existing non-human skater. It does not spawn a pro or assign an identity.
  At linked map flight arrival, probe the board centre and truck positions
  against resident terrain before dispatching the marker. The 0.15 m
  allowance follows AdjustSpawnPosition (0x825f1b98). The axle span and
  bounded probe are PC heuristics, not a terrain mesh repair.
* Local Hours under remastered lighting varies ambient arrival limits by
  city, hour and weather. These profiles are PC designs. Standard retains
  the existing cycle. Both respect the original painted groups, sliders,
  forced spawns and challenge reservations.
* Studio Move Objects reads SignUpHUD's five flags. The RB title and
  directional rows share the phone HUD drawing path. Idle look uses the
  unfiltered stick and existing inversion settings, suppresses the physics
  stick while active and exits on movement or a jump. Scene ownership,
  wipeout and teleport resets still take precedence.
* Six new grip masks follow the existing IDs. Wear uses the existing
  contact-driven wear value, ply colour, grip and rail islands, with
  procedural scrape patches and wheel-contact arcs. The CAS material still
  applies the original damage atlas. Wheelbite is a visual approximation.
* A recovery stain records at most three strong direct contacts per bail.
  The high bit of a non-head replay injury byte denotes a cosmetic stain,
  with six bits of impact variation and one for intensity. Decode before
  passing the level to the mesh. The shader receives variation in the
  fractional part of the otherwise integer region code. The physics and
  challenge damage levels remain separate. Existing replay bytes retain
  their meaning. Older builds cannot interpret the new cosmetic encoding.


### Linked settings and pedestrians

* Camera Settings contains Skate 1 Follow Camera and Camera Effects.
  Display contains Skate 1 Adaptive Exposure, with Brightness still last.
  Audio contains Skate 1 Positional Ambience. Map Settings retains both
  densities, the rosters and Gate Access. The original keys are unchanged.
* In the Skate 1 city pack, pedestriansDB.abin has zero joint translation
  for the neutral pedestrian_rig_tpose. The walking clips carry deltas.
  Restore the local rest for each joint from pedestrian_binds.json by
  multiplying the parent's inverse bind by the joint's absolute bind.
  Apply the animated offset there, accumulate down the hierarchy, and
  multiply the absolute result by the inverse bind once for skinning.
  Retain stock world movement, speech, gesture layers and the host remap.
  Two upper-body recipes share leg joints with the other loaded models.
  Missing rig data disables the imported controller.
* To check the installed asset, set SKATE1_CITY_PACK to the linked city
  archive and run the ignored linked_pedestrian_clips_retain_skeleton_height
  test. The current pack covers 21 bind tables and 15 clips. This verifies
  joint heights through 16,044 model-frame pairs.

### Tattoo surfaces

* Rostral includes the upper sternum. Project that portion and the exposed
  torso in the same bind coordinates used by surface_vertex. Use the actual
  rebound mesh material and diffuse texture for the live editor patches.
  A tattoo can overscan the region up to the saved scale limit of 500.
  Stock limbs keep the second UV channel. Unmapped fragments skip the
  atlas and cell sampling is inset by the pixel footprint.
* Prefer a matching full-size profile slot over the sharing thumbnail.
  A different player's shared logo still uses its embedded poster. The
  existing local GIF worker repaints both layers in aligned texture
  patches after placement. During adjustment the editor uses a still
  preview, then restores animation on exit. A hidden or unsupported
  surface no longer requests a character rebuild every stick tick.

### Live menus and travel

* Unpaused Menus in Mods > Menus & Startup defaults to Off. An offline
  StartHub uses the same simulation continuation and input focus split
  as the network-resumed front end. Only the hub's FRONTEND pause is
  omitted. Changing the preference under Options reconciles that state on
  the same frame. A browsing map consumes controller input before the
  parent menu. Physics, traffic and challenge timers continue. Loading,
  career results, replay, editing and online sync retain their own gates.
* Underground and Taxi are new presentation sequences under Travel
  Camera for both destination and time travel. Both wait under cover
  for the existing stream handoff. The player's rendered palette moves
  independently of their simulation position. See the travel presentation
  notes below for the current rendering paths and their limits.
* SKATE2_DIAGNOSTIC_TRAVEL_SHOTS requests frames across each new
  sequence. SKATE2_DIAGNOSTIC_ATLAS logs simulation completions at
  sampled menu ticks for paused and live comparisons.
* Skater Flight uses the same native streaming gate without a screen
  cover. Its camera rotates the arm with the projection and follows the
  hips on a world-space arc. The rider leaves the deck, trucks and wheels
  behind, then recovers into the normal on-foot teleport pose on arrival.
  The 148-joint SkaterPresentationDB hierarchy supplies the shoulder, elbow,
  hip and knee pivots. Render-time rotations carry their child joints, twist
  helpers and simulated clothing with them. The limbs, body roll, clouds and
  slipstream continue moving while the flight waits at altitude. This is
  a procedural loose-limbed pose. It does not run a physics bail, change
  the stored animation or score an airborne trick.

* Orbit pitches up from the native view into an overhead shot, then
  renders a lit sphere behind the climb. The shared streaming barrier
  holds the globe at mid-rotation. Returning to the game reverses the
  scale change with the destination's actual camera. The rotation is
  cinematic. City coordinates in Skate do not encode geographic longitude.
  The sky, atmospheric rim, glint and cloud field are procedural.

### Satellite texture credit

Earth imagery courtesy of **NASA Earth Observatory**. The embedded
`apps/skate2-pc/assets/blue-marble-200408.jpg` is the August 2004
[Blue Marble Next Generation with Topography](https://science.nasa.gov/earth/earth-observatory/blue-marble-next-generation/base-topography/)
by Reto Stöckli.
[Source JPEG](https://assets.science.nasa.gov/content/dam/science/esd/eo/images/bmng/bmng-topography/august/world.topo.200408.3x21600x10800.jpg)
SHA-256 `b60fc9d1d87337a3ee1ef48bad5c85b076ed4f7ed0045a7f33505784d3af6fd9`.
The 21600 × 10800 image was resampled with Lanczos to an 8192 × 4096
4:4:4 JPEG for the GPU. The final pass uploads it on first Orbit use,
respecting the device texture limit. No external texture pack is needed.

### Validation and remaining limits

* Silent Windows release probes used scratch progress, the original
  Skate 2 data and linked game data. Select Skate 3 in New Map, then
  Locations, University District and The Carvatron. Captures for Orbit,
  Skater Flight and Underground showed both ends of the trip. The first
  flight probe revealed that the renderer culled the airborne skater at the
  simulation position. Translating the bounds with the pose kept the
  subject visible through takeoff, cruise and landing in the repeat run.
  The final taxi probe picked a new heading at the curved wall on departure
  and returned to the native camera in DIST_University. On cramped maps
  there is no guarantee of an unobstructed lane.
* During the Taxi test, map ticks 1150 to 1540 advanced gameplay from
  434 to 824 completions. With Unpaused Menus off the corresponding
  samples held at 344. These are local map and StartHub checks. Results
  during a running challenge and multiplayer were not exercised.
* Separate probes entered Aletown Alley and Bump Riser, observed
  spawn clearance and injected score events for Killed and Owned. These
  were not full skating wins. The prop probe at Matrix Plaza showed
  Move Objects with a separate RB header and three directional prompts.
  A live Face drag reached TattooAdjust with 1,154,691 Rostral samples
  on a 2048-square texture, without rebuilding on the repeated inputs.
  Check other body types, large sleeve seams, GIF playback, persistent
  bail stains and deck wear visually in extended play.

### Taxi and Underground material pass

These two effects are Unlimited additions. Neither sequence is a recovered
retail camera. They leave the travel destination, collision, traffic census
and player physics unchanged.

* **Taxi** uses the mounted vehicle recipe for `taxi_sedan_01` at LOD 0.
  It goes through the same material resolver, skinned palette, glass,
  reflection, lighting and shadow passes as scene vehicles. VehicleAnimation
  uses the original VehiclesDB pose and wheel order. A probe against the
  retail disc with an identity root placed both axles at 0.312866 m high,
  with wheel centres at X ±0.846 and Z +1.778 / −1.417 m. This is high
  confidence evidence for the wheel footprint. Paint constants, route
  scoring and timing are presentation choices. The rig has root, chassis
  and wheel bones only. A [camera cut](unlimited-taxi-and-scenic.md)
  implies boarding. The cab is already leaving when the destination
  appears. A tight spot may have no clear path,
  and moving traffic is outside those tests. A missing recipe is logged
  without breaking the streaming gate.
* **Underground** uses a world-space fracture mask in the environment
  shaders. The cut surface keeps the current material's diffuse sampling,
  lighting and shadows. The distance along the view ray to the far edge
  determines falloff into the shaft. Suppress pavement gloss inside the
  opening. This is shaded relief, with the existing road depth occluding
  the sinking body. It does not excavate the mesh. The mask is limited
  to upward-facing or gently sloping terrain near the player and does
  not cover independent props.
* The global buffer places two travel vectors after the stain records and
  before the distant lamp array. Keep LampView aligned. A zero radius
  leaves ordinary surfaces alone. A negative value marks the soft contact
  shadow under the chassis. A positive value is the opening radius in metres.

### Travel validation on the route to The Carvatron

* Start in the native city and use the Studio challenge map to select
  The Carvatron in the University district. Run each camera separately
  with travel frame captures and the mounted companion packs. Inspect
  both sides of the handoff and check that the map closes and control
  returns. The taxi run used live menus.
* The departure cab cleared the curved wall. The tunnel opened through
  blue concrete at departure and through the track apron on arrival.
  The Flight captures showed the skater alone above the city, with
  different arm and leg angles across the sky and the board in hand
  on the ground. These checks cover one route. Narrow alleys, other
  clothing combinations and steep takeoff spots need wider playtesting.
* Targeted tests cover camera recovery, motion during a held stream,
  limb lengths and unchanged board joints. The local lane and portal
  sweep also checked 30, 60 and 144 Hz on three grades.
