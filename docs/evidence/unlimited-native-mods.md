# Skate 2 Unlimited source ports

## Skate 2 Beta Wardrobe

The local wardrobe archive contains a combined Create-a-Skater catalog, a signature of the stock catalog, and display metadata keyed by model and material IDs. The native loader uses those same inputs as the v0.3.7 ASI. The editor lists the beta merchandise separately and uses the original editor actions and thumbnail renderer.

The seven piercing placements come from the packed catalog's named models. The source port reads the ASI's reserved colour records at keys -3360 through -3366 for male skaters and -3368 through -3374 for female skaters. The recipe assembler treats those records as model choices and binds all equipped pieces to the Piercings component. The renderer excludes these records when selecting material colours. The existing single-slot choice in an older save still supplies its placement until the player edits it.

Validation used the retail Xbox 360 disc image, the installed wardrobe archive, and scratch copies of a profile. The catalog and save probe exercised all seven locations on both skaters and removed one while checking the other six. A Windows release playtest equipped a left-ear plug and a right-nostril stud, removed and reapplied the stud, and saved. Both records and models appeared in the serialized gameplay recipe. Opening Edit Skater in Skate2New again selected the saved right-nostril stud. Confidence is high for the ported placement and save behavior. These are Unlimited editor features.

## Second group of native ports

Cut Activities and Gap to Meat load the same companion archive records as the installed v0.3.7 mods. Gap to Meat is registered in the career selector and uses the existing Hall of Meat session and results flow. Skate 3 Beta Wardrobe joins the linked Skate 3 catalog and uses the original manifest for its four merchandise pools.

Hair and Hoodie use the ASIs' catalog mappings and existing customization markers. Board Size keeps the existing length-width preference and scales the selected deck, trucks, and wheels in the editor and gameplay palettes. Revert Pop Glitch uses the same scoring and landing state machine with the native simulation and HUD.

Beta Audio keeps the existing two-switch settings file. Its menu and countdown cues enter the game mix as 48 kHz stereo PCM. The world switch is sampled on startup and selects the original seven replacement assets. The optional archives remain local.

The Animations work connects the pro push styles, gesture submenu, trigger rotation, October idle, and off-board transitions. The face bank has a restart-based selector while the live facial preview and full pedestrian overlays are still being carried over. This port is absent from the Mods list pending that work.

## Skate It

The locally supplied companion contains each map's stream banks, a location Vault, and a JSON list of fourteen names and launch transforms. The source port consumes the same list, registers a Skate It district in Free Skate and a Skate It page under Downloaded in the map, and uses the existing additional-world travel. Simulation and presentation query the imported world alone, using Skate 2's spatial selector. A release build check passed.
