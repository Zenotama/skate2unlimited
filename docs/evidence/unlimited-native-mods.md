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
