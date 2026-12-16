# Skate 3 skaters and NPC accessories

The existing Skate 3 link opens the retail marquee archive and the linked DLC archives. Freeskate uses the playable marquee recipes that resolve their own geometry and textures. A shared skater keeps the original menu name and uses the native X-button icon to switch appearances. Danny Way's switch also cycles to his vert appearance when Hawaiian Dream is linked. The imported appearance uses the normal Skate 2 Freeskate game mode.

The Skate.Create Upgrade Pack contains Slappy and Fabio. The linked Vault labels the `z_kook_1` recipe `ID_COMMON_DLC_FABIO_MARQUEE`. Hawaiian Dream supplies `danny_way_vert`. The San Van Party Pack contains the Art Gallery, and its linked archive contains no character recipes. Retail and DLC looks load directly from the existing import.

The Skate 3 NPC pool has been removed from Edit Skater. Legacy saves retain lookup support. The previous pool aliased the original retail mesh and texture entries into the player catalog. The cigarette is Dan Drehobl's `cigarette_prop` model `bc36024e704b62be`. Deerman of Darkwoods' ski mask is the separately skinned `balaclarva` hair model `bfcba03d31ca7ca4`. The mask uses the Hat slot and hides the skater's hair while it is worn. The cigarette uses its own mouth slot, so it can be equipped with an eyebrow piercing. The pool also includes rings, wrist gear, a pendant and a backpack. These items are available when their source assets are linked.

Imported skaters use their linked facial presentation and named poses in selection and gameplay. The Andale reader accepts the short zero alignment padding used by those poses. Imported character materials can use a separate specular map. Opaque albedo no longer implies a full-strength highlight.

Scrolling through the linked roster exposed a mesh with a 150-bone palette. The PC renderer now allocates space for the 256 bone indices representable in the original unsigned-byte vertex attribute. Each update uploads the active pose rows and the trailing material and shadow constants. The larger buffer leaves the weights and animation inputs intact.

The earlier Windows build passed Freeskate runs for Terry Kennedy's Skate 3 appearance, Danny Way's DLC vert appearance, and Fabio. An Edit Skater run equipped the ski mask and cigarette together and verified both entries in the saved outfit. The tests used scratch saves and all 18 companion archives from Skate2New. The imported item grid uses the fallback thumbnail when the retail archive has no individual icon for the accessory.

## Linked face and material checks

A sweep of the linked retail miscload archive parsed all 105 checked face files, including the 103-record presentation database. The older reader rejected all 105. The added exception accepts only uniform zero padding shorter than the 16-byte alignment. Andrew Reynolds, Jake Brown and Skate Ambassador were checked through character selection and Freeskate using scratch saves.

Jake Brown's Skate 2 skin diffuse maps contain squared alpha means of 0.0367 for the face and 0.0105 for the body. The corresponding Skate 3 materials reference the same 16-pixel default gray specular map, asset `00001e6403e38818`. That specific placeholder uses the measured means with a transition at the neck. Real specular maps retain their own detail. The two games also ship different normal textures, so matching the mean highlight response does not make the two models pixel-identical.
