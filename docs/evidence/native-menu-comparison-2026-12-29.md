# Menu and HUD comparisons, December 29

## Follow-up on the Skate 3 package

At 1280 by 720 the reference Game Settings picker occupies a centered
302 by 334 card with six rows. Unlimited previously expanded it to 406
pixels high for eight actions. Show six chapters at a time and retain
the absolute action indices for focus and pointer selection. Longer labels
can still increase the width. Up on the first crossbar action wraps to the
last enabled action in the same category. Left and right change columns.
A Studio HUD preset alone leaves the chosen menu navigation in place.

For larger lobbies, the CE fallback now has room for all 16 skaters and
four viewers. Keep the separate Rust summary and the original small
movie layouts. The result list pages eight skaters at a time. Check both
score and letter views with the last skater selected, including the
four-to-five transition. A mounted fixture cannot verify match handoff,
completion hints or remote labels.

## Reference runs

* Skate 1 PC v1.0.2, converted tree 2, 1280 by 720. With an isolated profile, open the second front-end entry, sign in and select Custom Match, Freeskate, Art Gallery and Create a Private Session. The front directory uses a narrow left column. Inside the session, Back opens a handset with an upper information area and a lower menu. Change Event and Spot Battle expose the event and location lists. Start brings up Online Options with separate prompts below the list. Leave Freeskate Session returns to the handset.
* On the Art Gallery HUD, the freeskate name and player tile end near the lower right safe margin. The badge is a player number. The offline tutorial separately uses a bottom-right goal list and lower center timer.
* Skate 3 Community Edition build 463451, 1280 by 720. In the pause crossbar the first column starts with Challenge Map and Edit Skaters. Only the focused row has a caption. Inspect the Main, online, Learn and Options tabs and open Game Settings. The now-playing trace names the artist, song, album and TRAX fields in the main chyron.

## Bindings and differences

* Use the pause action identifiers both to sort and to navigate Skate 3 columns. Hidden or unavailable columns cannot intercept input. Keep the actual Skate 2 actions. In the progression header, show career cash where available. Unlimited has no team sales progression. The front-end welcome graphic remains separate.
* The Skate 1 picker uses the mounted arrow and menu layers. In-game settings reuse the pause stage, with a three-volume bank and room for the optional ambience switch. The phone uses the existing lid transform. The contextual description replaces the service feed. Session pickers retain the host's selector semantics. There are no fabricated event thumbnails or online records.
* For the song notification, keep the native state machine and bind unsqueezed metadata to the mounted card. Skate 1 uses card depth 2 and stamp depth 11. Skate 3 uses depth 1 with fields 24 through 27. Keep the existing notification animation preference and fall back to the native Skate 2 movie when a binding is unavailable.
* The lobby retains Unlimited client tags and a second column beyond eight players. The game number tile is drawn from the Skate 1 online display list. Competition standings are independent.
* The original Skate 2 Online picker has eight actions. Removing its historical seven-item paper trim restores the space for Name Color. Play and Main Menu share the same letterbox, so changing page must update both the title and the button row. A settings switch can change its own title or a dependent option's type without moving the cursor.

## Validation

* Run the nine pause controller tests, including moving down from Map to Edit Skater and stepping across columns with Replay unavailable.
* With both imports mounted, run `mounted_specialized_layouts` once per package. For the original movie checks, set `SKATE2_DIAGNOSTIC_STOCK_CARDS=1` only in the test process to exercise the stock Edit Skater card. All 42 selected original and shared movie checks passed, including objective text, settings, challenge intros and the editor. Normal editor rendering remains unchanged.
* In the release client, enter Options, open Audio Settings, move down and back out twice. Each package restores Play automatically. Verify the Skate 2 Play and Online button rows, a mod switch round trip, and scoring at screen edges. Inspect the two imported pause menus while the simulation is paused.
* The private online reference was captured in Skate 1. Unlimited used isolated profiles for the local comparisons. These checks do not cover every lobby size or a live cross-client match.

## Follow-up bindings

* In the English Skate 1 archive the typewriter fonts are IndyType and IndyType_Stroke. Prefer an exact NewCourierBlot face if present and fall back to the matching atlas. The original scripts request NewCourierBlot in the letterbox.
* In the online directory, use Sidekick onlinemenu depth 1, the inactive homepage at 39 / 33 and the shading at 79. The first row is at depth 18. The session uses onlinegame depth 1 and its first row at depth 33. Place layers in flat display space before applying the animated lid transform. The row pitches are 30 and 27 stage units respectively. The data comes from the local controller. No website or thumbnail feed is involved.
* During the waits before and after the Skate 1 skater reel, hold a still from the middle of the active span. This is an Unlimited presentation choice. Preserve the active frame cadence and impact cues.
* S3CE's six-entry Game Settings picker at 1280 by 720 occupies approximately x 489 to 791 and y 193 to 527. Use a 36-unit pitch and grow the picker around the centre for extra chapters. Preserve the detailed option, selector and slider controls on value pages. The warm backing and title are an approximation using the mounted panel corners, Futura Heavy and the animated selection glow.

## Multiplayer checks

Run two release clients against a local server, each with a separate profile, a different menu package and the HUD at screen edges. Use the same installed game data for both. Capture the screen from both sides, compare every challenge graph state and tick through completion, then compare the server results on both clients. A visible trick value alone does not count as a banked spot score.

* A row highlight and an explicit turn flag are independent in the underlying leaderboard. Use the turn flag for the arrow. The native online Spot Battle script can highlight both the local player and the first skater without setting a flag. In this one case use the camera handoff recorded in the online challenge to identify the skater. Limit that change to the display snapshot for the native Spot Battle graph. Leave explicit flags and lobby host indicators alone.
* For the mounted movie regression check, compare the same two rows with no turn and then each skater in turn, leaving one name highlighted. Sample the settled movie because the arrow starts out transparent. The two active states must have equal geometry and both must add geometry over the idle state.
* Clocktower SKATE paired Skate 3 with Skate 1, then Studio with Original. Both matches finished with zero versus five penalties and 64 synchronized state changes each. Check the two-trick copy prompt, the flick diagrams, missed tricks and penalty letters. The shared Unlimited results table displays the penalty count. Original displays letters.

* The Kink paired Original with Studio and Skate 3 with Skate 1 after the handoff fix. In both matches each client recorded the same 35 transitions as its peer. On the first turn the Studio guest saw only the host row filled, then just the guest row on the next turn. Both imported layouts moved a single pointer between rows. Both runs ended 0–0. These tests cover in-progress trick values, handoffs and results, but do not verify a nonzero banked spot score.

* Pavilion of Peril paired Skate 1 with Original (1,060 versus 186), then Studio with Skate 3 (200 versus 1,839). Both Hall of Meat games recorded 35 matching state changes. Inspect the damage counter during each local turn and the standings after the turn.
* The menu captures, 44 mounted UI checks and two Clocktower games preceded the Spot Battle snapshot fix. The final build ran both Spot Battles and both Hall of Meat games. The handoff test also passed in isolation against the release library. These are two-client Unlimited checks using scripted input, with no public matchmaking.

No artwork, extracted game files, profiles or captured service data are needed in the source tree.

## Online results and Sidekick follow-up

* Skate 1 separates the keyboard shortcuts from the moving display. Sidekick depth 18 carries the rail at depth 1. Hold the open pose and select the music, network, media or contacts symbol independently of the paper list. The online game and event/location selector screens use different depths for their highlight. The browser binds the local room occupancy and the same mounted location image as the original browser. The service feed and Xbox friends status have no local equivalents.
* The Skate 1 HUD leaderboard exports two entrances. Use the half sheet for up to four players and the full sheet for five through eight. The header, graph paper and row attachments are separate timelines. The placeholders run from bottom to top in the display list. Register the selected line on the correct row after sorting by place.
* Skate 3 uses the online end-challenge timeline with external panel and table controls. Resolve the window, table and subheading placements at depths 1, 88 and 90 inside the intro. Stretch the border strips between the original caps. Bind the letter symbol to penalties 0 through 5. The title, text sizing and footer adapt to the actions and result fields supplied by Unlimited. There is no online award or team progression service.
* The optional bindings read local mounts. Missing required tracks use the existing results path. Original Skate 2 still owns its own results. The Studio fallback also spells penalties as letters. No change to server scoring, challenge timing, or the wire format.

### Verification on the results build

* The mounted layout tests exercised four animation times, both score and penalty tables, and 2, 4, 5 and 8 rows. Both package tests and 42 Original UI checks passed. The phone capture shows the current nickname, selected Skate.Reel note and network icon. Shortcut art does not introduce new trigger navigation. The live browser occupancy and photo path still need a populated-browser comparison.
* Two local Unlimited clients, game imports mounted, screen edges on. Run Spot Battle at f_1a_36_ots_wf08_stairset_ol with Skate 1 hosting and Skate 3 joining. The controller sequences 180:201:46:d-u/d-u/d-ur and 290:325:42:d-u/d-u/d-ur banked 238 and 405. Both clients logged the same 35 graph entries and returned to lobby. Scores vary across repetitions. The earlier Kink tie is not the scoring check.
* Reverse hosts for skate_univ_01. The two clients agreed on all 64 graph entries and zero versus five penalties. Check two simultaneous flick diagrams, the letters at completion, and the lobby return. A final copy hint can remain underneath the completion message. A faint overhead label can persist through the dimmer. Spectator and voting panels still use shared bindings. Original platform services, public matchmaking and matches with more than two connected clients were not tested here.
