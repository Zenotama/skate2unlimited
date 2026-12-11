# Skate 2 Unlimited source ports

## Skate 2 Beta Wardrobe

The local wardrobe archive contains a combined Create-a-Skater catalog, a signature of the stock catalog, and display metadata keyed by model and material IDs. The native loader uses those same inputs as the v0.3.7 ASI. The editor lists the beta merchandise separately and uses the original editor actions and thumbnail renderer.

The seven piercing placements come from the packed catalog's named models. The source port reads the ASI's reserved colour records at keys -3360 through -3366 for male skaters and -3368 through -3374 for female skaters. The recipe assembler treats those records as model choices and binds all equipped pieces to the Piercings component. The renderer excludes these records when selecting material colours. The existing single-slot choice in an older save still supplies its placement until the player edits it.

Validation used the retail Xbox 360 disc image, the installed wardrobe archive, and scratch copies of a profile. The catalog and save probe exercised all seven locations on both skaters and removed one while checking the other six. A Windows release playtest equipped a left-ear plug and a right-nostril stud, removed and reapplied the stud, and saved. Both records and models appeared in the serialized gameplay recipe. Opening Edit Skater in Skate2New again selected the saved right-nostril stud. Confidence is high for the ported placement and save behavior. These are Unlimited editor features.
