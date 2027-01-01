# Skate 1 minimap and Map Icons

## Disc observations

The English Xbox 360 disc supplies all assets at runtime. The following
observations are exact for that input. See [Studio](unlimited-studio.md)
for the existing movie integration.

- The minimap dictionary in `miscboot.big` has 54 named textures.
  `map_icon_chal_pro` and `mini_icon_trainstation` are 32 by 32.
  `mini_icon_skater` and `mini_icon_arrow` are 16 by 16.
  The two magazine pro challenges have separate names.
- The nine subway exits in `BAM.loc` have matching `_maploc` entries.
  The horizontal separation from `_spawn` ranges from about 51 to 141 m.
- The final intro frame of `hud/hud_minimap` in `screens.big` places
  depth 9 at (1088.3, 144.4) in stage units. Intro and outro span
  nine and ten frames.

## Integration and limits

The previous symbol grouping sent a roaming pro to a magazine event,
skaters to a jam and stations to a generic travel marker at the exit.
The Skate 1 selector preserves explicit disc names and maps the game's
activity names separately. Roaming pro to generic pro is a high-confidence
semantic match. Cross-game activity aliases are approximations. Only
catalogued stations use the train symbol. The travel map, selection and
nearby pins use the authored marker when available. Travel itself still
uses the exit.

On the round Skate 1 radar with Skate 1 icons, use the decoded dimensions
at unit scale, then apply the live icon scale and rotation about the
projected center. This size convention is a hypothesis consistent with
the existing arrow and north marker. The map sheet and pin projections
are inverse inside the rim. The current speed curve, rim, fade and
overhead rendering remain in use. Disc metadata does not establish the
native tile appearance, exact on-screen sizes or runtime zoom timing.

## Checks

Run the core `challenge::map_icons::tests` and PC `studio_pins::tests`,
`classic_radar::tests`, survey and HUD layout tests. To include the three
disc tests, set `SKATE1_GAME_ROOT` to the mounted game root or disc image
and pass `--include-ignored` to those filtered test binaries. The tests
check the dictionary, station positions, movie, marker sizes, fallback
and zoom endpoints. Projection tolerance is 0.001 world units and the
rim and movie tolerance is 0.001 stage units.

For visual verification, compare a station and a passing pro at rest and
at speed in both heading modes. Check pin alignment, clipping and fades,
then switch the map and icons independently to the other presets.
