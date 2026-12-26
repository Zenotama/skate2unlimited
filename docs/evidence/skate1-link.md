# Linking Skate 1 in Unlimited

Set up Skate 2 first. In **Downloadable Content**, choose **Link Skate 1 Data** and select the Xbox 360 Skate 1 disc image or an XEX at the root of the extracted game. Leave about 6 GB free beside the save configuration and keep the game open. The first conversion takes several minutes. The game shows progress while a worker builds the city and wardrobe.

Look for **Skate 1** on the Challenge Map or under Downloaded on the classic map. In Edit Skater, select a male skater and look in the Skate 1 clothing collection for shoes, bottoms and tops. Restart to refresh startup media or switch an already mounted city. Other optional companion packs, such as Sidekick artwork, have their own installation steps.

The source stays read-only. Keep it available for original missions and optional menu media. Reopening the game reuses the local conversion. The cache and local configuration belong to that player and should stay out of shared builds.

## Relinking and recovery

- To unlink, highlight the **Skate 1 Data** pack and press X. Restart to release active city data. Unlinking keeps the cache.
- To reclaim space, close Unlimited and remove the generated `cache/skate1-v1` folder next to `config.json`. Keep the original games and saves. Select **Link Skate 1 Data** again to rebuild.
- If either game moves or the cache is incomplete, use the link action again. A failed conversion leaves the previous link alone. An interrupted process may leave a `.building-` directory under `cache/skate1-v1`. It is safe to remove that directory with the game closed.
- Older installations can still load `custom/Skate 1 San Vanelona.big` and `custom/skate1_cac.big` when no usable cache is linked. A valid link takes priority. Importing leaves both legacy files in place.

For a command-line import, use `skate2-pc.exe --import-skate1 "path/to/Skate.iso"` with the same working directory as the game. `SKATE2_GAME_ROOT` and `SKATE2_SAVE_ROOT` work as for ordinary launches.

## Conversion details

This PC feature ports the local disc conversion tools into `skate2-core/src/skate1_import`. The original BAM version 2 collection table uses 40-byte rows. The converter indexes exported GUIDs before rewriting references, emits version 3 simulation, presentation and texture banks and generates location records from the authored locators. It converts collision, navigation, population, materials and shadow resources. The paired landing and landmark surveys use near collision in both games. The city also supplies its original spot locators and gate variants.

The wardrobe uses the `big_cac` version 4 recipe, hashed strings and 80-byte part records. Source slots 2, 7 and 12 map to Skate 2 slots 5, 15 and 23. The converter retains the previous model, instance and texture namespaces. It excludes worn shoe duplicates and internal torso meshes. Geometry uses the Skate 2 bind palette. Some thumbnails use the material texture when the source offers no preview.

Both converted archives use named BIG4 entries internally. They are stored as cache files under a key derived from the two game paths, file lengths and modification times. A completion record tracks both sizes. Import checks the city locations and clothing manifest before publishing the pair together. Temporary tiles are released before writing the wardrobe. The executable contains conversion code and no game archives.

## Validation

Run `python tools/check_skate1_import.py EXE SKATE2_ISO SKATE1_ISO SKATER.P EMPTY_OUTPUT_PATH` against a clean release directory. The output path must be new. The check uses its own copy of the skater profile. After inspecting the final frame, remove the generated save directory under that path to release the cache.

The English Xbox 360 disc produced 29 destinations, including nine subway stops. All 1,575 city payloads were byte-identical to the legacy pack, including both travel tables. The imported catalog retained all 1,358 slot, model and material combinations. It resolved all 16,668 asset requests. The recipe and manifest are regenerated and one shorts label differs. Model, texture and thumbnail payloads matched. The legacy version marker is omitted.

An initial Free Skate transfer to the school with only Skate 1 linked exceeded the original streaming capacity at 2,121 collections. The PC extension now applies the existing larger tables when either imported city is present. The same transfer succeeded after that change. The clean import, wrong-disc rejection, cache reuse and Free Skate transfer were tested using the command-line import. The controller diagnostic navigated to the link row and back. The interactive OS picker and extracted XEX path remain unverified.
