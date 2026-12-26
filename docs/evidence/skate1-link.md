# Linking Skate 1 in Unlimited

Set up Skate 2 first. Open **Downloadable Content → Link Skate 1 Data** and choose the Xbox 360 Skate 1 ISO or the extracted game's **default.xex**. Leave that source in place. The city streams from it during play. Skate 3 data is optional.

The first link builds a small index next to the save configuration. It no longer converts the city or clothing into BIG archives. Existing disc links can be reused. The Skate 1 wardrobe is disabled, including cached clothes and `custom/skate1_cac.big`. The game leaves those files on disk. Other clothing collections are unchanged.

## Where to play

- Open the Skate 1 tab on the new map, or look under Downloaded on the classic map. The native stream includes 34 destinations on the English disc.
- In online play, choose Skate 1 in the map pool. See the [native data notes](../skate-1-data.md) for the supported activities.
- With no disc linked, Unlimited can still use the older standalone `custom/Skate 1 San Vanelona.big`. Its custom challenge and Time Travel tables are separate from the native stream.

## Recovery

Press X on the Skate 1 pack to unlink it. The game forgets the link and removes `skate1_index.bin`. If the disc moves, link the new path. Keep old caches for rollback if you still run a build that uses them.

## Validation

For a command-line link use `skate2-pc.exe --import-skate1 "path/to/Skate.iso"`. This opens and prepares the same source as the picker. An invalid disc must leave the previous link intact.

Run `python tools/check_skate1_import.py EXE SKATE2_ISO SKATE1_ISO SKATER.P EMPTY_OUTPUT_PATH` against a clean build directory. The script copies the profile, checks the native index, wrong-disc rejection and relink, then loads Free Skate and requests the school. Inspect the captures for world geometry. The script fails if a Skate 1 conversion cache is generated.
