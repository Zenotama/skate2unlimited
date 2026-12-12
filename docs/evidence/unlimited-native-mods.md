# Skate 2 Unlimited source ports

## Skate 2 Beta Wardrobe

The local wardrobe archive contains a combined Create-a-Skater catalog, a signature of the stock catalog, and display metadata keyed by model and material IDs. The native loader uses those same inputs as the v0.3.7 ASI. The editor lists the beta merchandise separately and uses the original editor actions and thumbnail renderer.

The seven piercing placements come from the packed catalog's named models. The source port reads the ASI's reserved colour records at keys -3360 through -3366 for male skaters and -3368 through -3374 for female skaters. The recipe assembler treats those records as model choices and binds all equipped pieces to the Piercings component. The renderer excludes these records when selecting material colours. The existing single-slot choice in an older save still supplies its placement until the player edits it.

Validation used the retail Xbox 360 disc image, the installed wardrobe archive, and scratch copies of a profile. The catalog and save probe exercised all seven locations on both skaters and removed one while checking the other six. A Windows release playtest equipped a left-ear plug and a right-nostril stud, removed and reapplied the stud, and saved. Both records and models appeared in the serialized gameplay recipe. Opening Edit Skater in Skate2New again selected the saved right-nostril stud. Confidence is high for the ported placement and save behavior. These are Unlimited editor features.

## Second group of native ports

Cut Activities and Gap to Meat load the same companion archive records as the installed v0.3.7 mods. Gap to Meat is registered in the career selector and uses the existing Hall of Meat session and results flow. Skate 3 Beta Wardrobe joins the linked Skate 3 catalog and uses the original manifest for its four merchandise pools.

Hair and Hoodie use the ASIs' catalog mappings and existing customization markers. Board Size keeps the existing length-width preference and scales the selected deck, trucks, and wheels in the editor and gameplay palettes. Revert Pop Glitch uses the same scoring and landing state machine with the native simulation and HUD.

Beta Audio keeps the existing two-switch settings file. Its menu and countdown cues enter the game mix as 48 kHz stereo PCM. The world switch is sampled on startup and selects the original seven replacement assets. The optional archives remain local.

The Animations port connects the pro push styles, gesture submenu, trigger rotation, October idle, and off-board transitions. Its native facial animation bank places the 30 standard clips before 59 beta clips and selects the appropriate range at runtime. The extra October pedestrian wardrobe files come from the original Cut Activities companion.

## Skate It

The locally supplied companion contains each map's stream banks, a location Vault, and a JSON list of fourteen names and launch transforms. The source port consumes the same list, registers a Skate It district in Free Skate and a Skate It page under Downloaded in the map, and uses the existing additional-world travel. Simulation and presentation query the imported world alone, using Skate 2's spatial selector. A release build check passed.

## Edit Skater, lighting and October callouts

Custom Graphics uses the original four SKATER.P slot records. The importer fits images inside a transparent 256×128 canvas without enlarging small originals. Animated images use their first frame. The adjustment view writes native decal textures and uses the older mod's save placements. These placements include the four independent slots on supported garments.

Tattoos use the local archive's three design galleries, the original designs, the two logo libraries, and saved graphics. Each tattoo region uses an independent save marker and placement. The legacy tattoo atlas provides the four limb cells and back. The skin texture provides the front torso, face, neck, and hands. Edit Skater temporarily assembles the appropriate shorts and bare torso in a preview record.

SkateLighting uses the companion's sun, ambient, sky textures, fog, bloom, exposure and color grades. Atmospheric and lens overrides are applied using the current world. The separate Skate 1 world owns its own rendering preferences.

Beta Trick Callouts uses the October pack's contest definitions, trigger times and announcer PCM. Challenge script handlers and normal scoring events feed one callout state per career world. The original October layout draws as part of the native HUD.

The Windows release Cargo check passed for this batch. The final Mods list was checked with this batch present.

## Beta Skate Profile, HUD, and San Vanelona

Beta Skate Profile uses the October movie and artwork with the Rust session's statistics, milestones, equipment awards and profile portrait.

HUD exposes independent layout, map, menu and screen-edge preferences. The source port renders themes from their local companions, with the Minimalist layout in the gameplay HUD, main menu and pause screen, and the corresponding Edit Skater panel styling.

San Vanelona mounts an additional world with exclusive simulation and presentation selection. The world switch resets the departing living-world population and retains the local stance on Time Travel. Twenty solo and twenty-six Party Play Own the Spot configurations read their original timers and starts through the mounted companion. Regional population counts and audio keys come from the city's streamed painter data. The pedestrian and traffic rosters use the typed recipe loader, and Skate pedestrian palettes use the original clip data with separate timing for each running pedestrian. The renderer consumes the local height maps, reflection cubemaps, camera profiles, colour cubes and bloom settings.

The source migration covers the installed modules. The Mods menu inventories activated native ports and their companions. Per-feature visual, challenge and runtime parity still requires gameplay. The isolated experimental Skate 1 paper map and Skate 3 menu preview builds remain a separate line of work.

The installed Skate2New release displayed all 18 native mods in its scrollable Mods list on a scratch profile with both game data sets linked. The regular Skate2New directory contains no ASIs. The menu check did not exercise individual gameplay features.

## Comparing the native build with the installed ASIs

The reference was the preserved PC v0.3.7 installation with all 18 ASIs. Both sides used copies of the same career profile, configuration and mod settings. The 17 companion BIG files had matching SHA-256 hashes. Each Windows playtest used a separate scratch save directory.

| Area | Observed behavior |
| --- | --- |
| Party Play | The ASI's Game row filters locations by All, Skate 1, Skate 2, or Skate 3 and also appears in Change Game. The native setup and Change Game now share that filter behavior. The rebuilt setup used the Skate 1 filter to launch The Walrus and Traffic Jam and reached the first player's turn for each. Seven focused Party Play unit tests passed. An asset probe compared all 20 solo spots and 26 Party Play spots. All 46 attempt and map-start locator names, their transforms against the Skate 1 PC port, and the authored timer values matched. The Walrus uses 13 seconds and Party Play Traffic Jam uses 15. Solo Traffic Jam and Claustrophobia both use 20. Full-turn scoring and timeout behavior still need comparison. |
| Challenge Map | Downloaded lists Skate 1, Skate 2, Skate 3 and Skate It when those groups have content. The Skate 1 and Skate 2 submenus follow the ASI grouping. Both builds displayed Play OTS on the Claustrophobia info panel and streamed the Skate 1 city. |
| Time Travel | The same sequence of phone inputs completed three round trips in both builds at Mega Compound, Mini-Mega, and Matrix Plaza. The route used an off-board approach at Mini-Mega and on-board approaches at the other two locations. This run did not measure frame presentation or compare individual landing transforms. |
| Skate It | Both builds entered Oliver Elementary in Free Skate and streamed the same imported school world. |
| Gap to Meat | Both builds selected the same Hall of Meat activity in Party Play and entered the live scene. This check covered launch. |
| Edit Skater | Both builds showed the four Custom Graphics slots and Replace/Delete for an occupied slot, the four Board sliders, and the same ten tattoo regions and seven sources. The Tattoo Categories heading now matches the ASI. Hair showed the same two pools and Hat Hairs row. The ASI's four-pool wardrobe order is restored and the installed candidate opened all seven Skate 2 Beta piercing positions. The native Skate Style screen originally failed while resolving an APT subtitle. The rebuilt menus show the same six Skate Style entries and the five Gestures controls, using the D-pad artwork for the four assignments. These checks did not exercise a new import, saved tattoo placement, matching animation playback, or deck scaling in motion. |
| Beta Skate Profile | The original native release tried to resolve a portrait texture that was uploaded to the renderer but missing from the APT asset catalog. The rebuilt screen displayed the cached portrait beside the October stats without the texture error. The earlier ASI run showed the same wallet balance and moved-object count. |

Two Party Play diagnostics with detailed career tracing hit a stack overflow after streaming San Vanelona. Both locations reached live turns with the diagnostic trace disabled. The locally built Windows GNU executable reserved a 1 MiB main-thread stack, while the MSVC reference reserved 16 MiB. The GNU build now reserves the same 16 MiB. With detailed tracing enabled, the rebuilt executable loaded The Walrus, teleported to its authored challenge locator and reached the first player's start prompt without the overflow. The earlier wardrobe and piercing checks above are separate from these comparisons. Audio behavior, animations, physics changes, October activities and callouts, and complete HUD, lighting, traffic, pedestrian and gate checks remain open.

### Save and turn follow-up

- In the ASI build and the native candidate, replacing Graphic 1 with the same 64×64 PNG wrote identical 256×128 DDS bytes. In the native candidate, deleting the slot and importing a JPEG in two subsequent launches persisted both operations. Graphics 2–4 retained their original bytes throughout. Oversize imports now use the ASI's integer canvas fit and premultiplied-alpha resizing. Pixel-level equivalence with the ASI's Windows scaler at reduced sizes remains open.
- The native editor saved two edited tattoo regions while retaining the other four existing tattoos. After a restart, selecting an arm with a saved Skate 2 Base design brought up that category. Selecting the next design and rotating it saved a changed stamp for that arm while preserving the other arm and all four additional regions. The save was inspected directly because the editor diagnostic can report an intro failure after the confirmation has already closed the editor.
- Both builds saved Board Length and Width at the same next step, changing the preference from `length-width 1 1` to `length-width 2 2`. Both builds saved the Beta Audio menu and world switches as off after operating them independently in Audio Settings. Physical deck behavior and the audible sound replacements were outside these checks.
- Both builds advanced through the three timed rounds of The Walrus with two players. The native capture showed Challenge Complete and a score of 320 to 0. The ASI capture was already in a camera transition at the same diagnostic cutoff. A longer run on each build used Change Game from the results screen, selected S.K.A.T.E., and entered a live turn at the school in both builds. Equal scores across the two builds remain unverified. From the solo Challenge Map, both builds opened Play OTS for Traffic Jam, loaded its terrain and challenge volume, and entered the live challenge state with the same setup sequence. The trace did not establish the scoring window's timeout in motion.

- The paused Options list now places Map Settings immediately after Theme Settings, matching the ASI menu path and row order. The same pad inputs changed Pedestrian Density from Use Game Setting to Off, returned to the Map Settings row, opened Theme Settings, and switched the HUD Layout from Skate 2 to Compact. Both changes persisted in the scratch profiles for both builds.
- A synchronized 48 kHz stereo mix capture matched the archived October menu-down cue in both builds. In the strongest 2,048-sample window, correlation was 0.997 with the ASI and 0.996 in the source build. The cue began at the same sample in the paired runs. The native run with Beta Audio off had no comparable match (0.401 maximum, at four percent estimated cue gain). The ASI startup trace also loaded all seven world replacements. Countdown playback and in-world listening remain open.
### Spot Battle, Downtown traffic and radar

- The Walrus detailed traces opened all six turn prompts in the same player and round order. Each of those turns started a timer and both runs could change to S.K.A.T.E. from the results. The score captures showed 218 to 0 in the ASI run and 178 to 0 in the native run. The underlying physics score collector reported 218.62907 and 178.52771 for the corresponding sequences, before the leaderboard applied integer scoring. The scoring and timer source is unchanged from v0.3.7. The difference in the generated skating sequences remains open.
- The paired audio captures contained the archived October challenge countdown and timer-end cues. The 2,048-sample window matches were at least 0.997 for the challenge countdown and 0.999 for timer end in both builds. These are mix-capture comparisons with Beta Audio enabled.
- With High density and Mixed rosters in Downtown, the ASI build rendered the Skate 1 Honda Fit while the previous source build stopped at the missing `s1_honda_fit_car_vehicle` pose. The source renderer now uses the same prefix removal and four aliases as the ASI's CityVehiclePose hook, installed at v0.3.7 RVA 0x6c21ef. The local asset audit found a pose for all 15 vehicle models in the roster. The rebuilt game completed the paired route with the Honda Fit, a minivan taxi, a sedan and Skate 2 traffic in its render trace. Both builds loaded the closed gates geometry and collision banks. This route did not ride through an individual gate.
- The native Skate 1 radar now reads the same 20-frame HUD movie and painted district data as the ASI. It uses the ASI's speed curve, clipped 128-metre tiles, compass and arrow art, and map fade, including the square-map mode. The Downtown mixed-roster run exercised the round radar without a render error. The earlier `skate1-radar` preference name also resolves to the Skate 1 layout.
- The Downloaded category lookup previously excluded the grouped Skate 3 list after it had been populated. With the list lookup fixed, both builds display Skate 1, Skate 2, Skate 3 and Skate It in the same order. Choosing the first Skate 3 location showed The Carvatron and streamed the University District in both builds.
- A pushed solo Traffic Jam route took the skater out of bounds in both builds. Both displayed the leave-area warning and started the countdown between controlled simulation frames 840 and 900. Both entered the challenge's complete state between frames 1440 and 1500. This measured the out-of-bounds countdown, separate from the authored 20-second attempt limit.
- The native actor reload now reapplies the saved pro push style, including on the retained Party Play skater. Setting the style from Jerry Hsu to Mike Carroll in Edit Skater persisted the same preference in both builds. The native trace showed Mike Carroll applied on returning to gameplay. The editor test's final intro assertion can still fail after a successful save and exit. A separate created-skater Walrus run traced the saved Jerry Hsu style on Player 1 before the live turn.
- The later native Walrus scoreboard showed 218 to 0, matching the first ASI capture. The repeated ASI run showed 220 to 0 with the same inputs. The scoreboard reflects the live trick scores, which vary across runs. This comparison does not establish deterministic per-tick skating parity.
- Both builds mounted the MondoCorp progression overlay and reported the unlocked door state on the already-completed profile. Solo Gap to Meat accepted signup, loaded the same authored hull, ran the same flythrough and reached the Hall of Meat countdown. This covered the offline start path.
