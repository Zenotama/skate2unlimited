# Menu and HUD comparisons, December 29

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

No artwork, extracted game files, profiles or captured service data are needed in the source tree.
