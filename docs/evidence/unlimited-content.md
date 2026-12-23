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
  The ten linked 1-Up definitions are online content. There is no new
  local 1-Up ruleset in this release.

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

Choose a station on the map or under Free Skate in Skate 1. At the
station hold LB, cycle destinations with left or right, then press B.
Release LB to cancel. The route excludes the origin. Away from stations
the ordinary Time Travel action remains available where supported.

The nine train_stations records in skater.bin supply three local region
IDs per stop. Each has a separate map pin and arrival transform. The
[station table](../../crates/skate2-core/src/skate1_city.rs) records those
IDs. In addition to career trigger contacts the PC control accepts a
position within 12 metres horizontally and less than four metres vertically
of a pin or arrival. This accommodates Free Skate. The phone control and
the proximity test are PC additions. The original automatic station
overlay has not been ported.

The mounted test checked all nine stations, 27 trigger IDs and 144
forward/reverse choices. A live run entered Upper Suburbs from Free Skate,
selected Lower Suburbs and crossed from region 0x2862003e38706 to
0x2862603e38706. The skater settled near (283.52, 169.12, -1550.85).

Travel selects the nearest eligible elevation band when floors overlap.
The short local search checks support and clearance out to 3.2 metres.
A paired-city floor can be farther away. The travel camera can switch
to Dust at obstructed endpoints. This does not test the entire flight
path for obstructions.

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

### Release results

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
