# Linking Skate 1 in Unlimited

Set up Skate 2 first. Open **Downloadable Content → Link Skate 1 Data** and choose the Xbox 360 Skate 1 ISO or the extracted game's **default.xex**. Leave that source in place. The city streams from it during play. Skate 3 data is optional.

The first link builds a small index next to the save configuration. It no longer converts the city or clothing into BIG archives. Existing disc links can be reused. The Skate 1 wardrobe is disabled, including cached clothes and `custom/skate1_cac.big`. The game leaves those files on disk. Other clothing collections are unchanged.

## Where to play

- Open the Skate 1 tab on the new map, or look under Downloaded on the classic map. The native stream includes 34 destinations on the English disc.
- In online play, choose Skate 1 in the map pool. See the [native data notes](../skate-1-data.md) for the supported activities.
- In Career, choose **Own the Spot** on the Skate 1 tab. The 20 single-player spots use Skate 1’s own targets, locators and volumes with Unlimited’s existing progression and personal-best rules.
- In Party Play, choose **Skate 1** in the map selector. The linked game supplies all 26 Spot Battles and nine games of S.K.A.T.E. Unlimited adds Hall of Meat at Mega Compound and Mini Mega.
- Hold LB and press B where **Time Travel** appears. A background check compares the two cities’ collision geometry, including the corresponding ramps at Mega Compound and Mini Mega. The action stays hidden until the check finishes or where there is no safe landing.
- **Unlimited Settings → Map Settings** controls pedestrian and traffic density, both rosters and gate access. Re-enter the city to apply a gate change. The native Skate 1 roster uses the disc’s population groups with compatible character and vehicle models. Mixed alternates groups by city block.
- Without a linked disc, Unlimited can still use the older standalone `custom/Skate 1 San Vanelona.big`. A linked disc takes precedence, even when the old archive is present.

## Recovery

Press X on the Skate 1 pack to unlink it. The game forgets the link and removes `skate1_index.bin`. If the disc moves, link the new path. Keep old caches for rollback if you still run a build that uses them.

## Validation

For a command-line link use `skate2-pc.exe --import-skate1 "path/to/Skate.iso"`. This opens and prepares the same source as the picker. An invalid disc must leave the previous link intact.

Run `python tools/check_skate1_import.py EXE SKATE2_ISO SKATE1_ISO SKATER.P EMPTY_OUTPUT_PATH` against a clean build directory. The script copies the profile, checks the native index, wrong-disc rejection and relink, then loads Free Skate and requests the school. Inspect the captures for world geometry. The script fails if a Skate 1 conversion cache is generated.

The English disc regression in `unlimited_skate1` takes `SKATE1_DATA` and `SKATE2_GAME_ROOT`.
Run the ignored test alone with a scratch save. It checks the 20 solo graphs against actual
simulation triggers, the two ramps, the native Party Play filter, subway stops, Map Settings,
gate collision cache invalidation, ambience sources and the landing survey. The separate
`skate1_stream` disc test checks every arena, including the population and audio tile counts.

For gameplay validation, use a scratch career and open Junk Jiving from the Skate 1 tab.
The English disc's diagnostic sequence `2300,605062173001478,605066467968774,1750`
for `SKATE2_DIAGNOSTIC_SPOT_SEQUENCE` assumes the spot is running by tick 2300. With a
fresh personal best, the result was **Killed it** and play resumed with a target of 1,751.
This injects scoring events and leaves physical trick execution untested. At Matrix Plaza
the LB + B round trip loaded and unloaded SanVanSkate1, kept the stance and board state
and returned the camera to gameplay both times.
