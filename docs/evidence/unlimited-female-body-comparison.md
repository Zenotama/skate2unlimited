# Female skater body comparison

This is a read-only comparison of Skate 2 retail, Skate 3 retail, and the
December 2009 Skate 3 beta. The retail assets came from the linked Xbox 360
disc images. The local `Skate3/Beta/game` Create-a-Skater archive matches the
December wardrobe audit's SHA-256. The comparison uses the original base
catalogs, before the port joins clothing or any downloadable content.

## Base geometry

The female body is assembled from parts. The head (`Rostral`), eyes (`Organ`),
skin-revealing torso and arms, and legs are separate. The top and bottoms
specify the style of compatible arm and leg parts.

| Selected level-zero mesh | Skate 2 retail vertices / triangles | Skate 3 beta | Skate 3 retail |
| --- | ---: | ---: | ---: |
| Head and neck, `female_thin_head` | 1,439 / 2,472 | 1,453 / 2,454 | 1,432 / 2,454 |
| Full torso and arms, `arms_female_wholetorso_female` | 2,883 / 4,642 | 3,296 / 4,792 | 3,371 / 4,792 |
| Exposed arm, `arms_female_bicept` | 2,039 / 3,303 | 2,062 / 3,352 | 2,062 / 3,352 |
| Thigh-down legs, `female_leg_thighdown` | 714 / 1,272 | 714 / 1,272 | 676 / 1,200 |
| Eyes, `eyes_female` | 218 / 396 | 170 / 308 | 170 / 308 |

Counts are decoded vertices and submitted triangle-list counts at LOD 0.
Shared vertex locations can have separate indices for material seams, normals
or UVs, so vertex counts alone do not measure a change in shape. Raw,
unmorphed head-and-neck width is 13.44 cm in Skate 2 and 9.96 cm in both
Skate 3 builds. Height across that same component is about 18.3 cm in all
three. The Skate 3 thigh-down leg part is approximately 1.4 cm wider in its
authored bind pose. These are part bounds, not a measure of a standing
skater's height or of a player's selected presets.

The 20 sampled Skate 3 beta and retail part models retained the same model
and level-zero arena IDs. Seven had matching decoded position and index
streams, including the eyes. The other 13 changed those streams, including
the head, full torso, bicep arm and thigh-down legs. The eye container
payload also changed, despite matching base geometry.

The shipped female Edit Skater animation hierarchy is 148 entries in Skate 2
and 131 in Skate 3 retail. Skate 3 adds deformation helpers for both shoulders
and both upper legs. The beta sampled meshes already name all four helpers.
The beta's full editor animation hierarchy was unavailable in the audited
animation bank path. The retail hierarchy was extracted by isolating its
hierarchy record from the newer clip formats.

## Changeable features

| Feature | Skate 2 retail | Skate 3 beta and retail |
| --- | --- | --- |
| Body shape | One `fat` target on each sampled exposed body part. Female Vault default 0.15, range 0 to 0.5. | `fat` and `thin` targets on the sampled exposed body parts. Both default to 0 and have a 0 to 0.5 authored range. The presence of two targets does not establish two separate UI sliders. |
| Face shape | Three base-face targets and 17 local brow, nose, mouth, chin, jaw and eye targets. The female range table varies by feature. | Both body targets and the same 20 named base-face/local targets are present on the mesh. The explicit morph settings use 19 indices: two body settings and 17 local face settings. The female local settings share a 0 to 0.5 range and default 0.25. The three base-face targets still exist in the mesh and have no separate row in that Vault class. |
| Skin, eyes and brows | 80 female head material rows, covering combinations such as skin tone, hair caps and eyebrow styles. Five eye materials. | 36 head material rows and five eye materials in each build. The head and eye model IDs differ from Skate 2. Material-row counts include combinations and are not counts of menu options. |
| Lower-body fit | Nine named female leg meshes in the base part catalog. | Ten, with an additional tight-leg fit. The game has different skin and clothing seams even where asset names match. |

The native morph range tables for the beta and retail match for these 19
settings. The body targets are not the same mechanism as Unlimited's existing
Height (94–106%), Width, Depth and Head Size (90–110%). Those settings operate
on the skinned pose after the mesh's native shape settings have been applied.

## Edit Skater implementation

**Edit Skater → Body Modification → Female Model** is available when the
profile is editing a female skater and the linked Skate 3 retail data exposes the
female head, eyes and morph table. The initial Skate 3 outfit reads
`data/cacrecipes/SavedRecipeFallbackFemale.bin` from the linked ISO's
`miscload.big`. Its SHA-256 is
`d8f0227f5b93c688ce7093a6694bffb2455c8ff643d7f6fe61f6a2317281c8f5`
in the audited copy. The version-6 payload supplies the parts, original hair
and skin tints, and all 19 neutral morph settings. The existing garment
assembler selects the exposed limbs from the active clothing fit.

The native CAC record keeps the active female outfit. The
`SK82_PC::OtherFemaleOutfit` leaf holds the alternate outfit, using the native
17,060-byte outfit representation. It includes facial parts, skin and hair
colors, morph values and clothing. Unlimited's Height, Body Width, Body Depth
and Head Size have a third row in `skate2-body-scale.txt`. Old two-row files
give the Skate 3 model the default proportions on first use.

The extractor identified 19 named Skate 3 morph settings, including Slimness.
The live renderer maps each target to its setting by name and tracks the
authored index even on meshes with fewer targets. The three base-face targets
without a named setting retain their base shape. The Skate 2 simulation and
animation rig still drive the skater, with the importer's existing helper
bindings. Matching every garment seam, tattoo placement and material on both
bodies is outside the tested cases.

The Windows release smoke run used a scratch profile and the 17 companion
archives from the Skate2New installation. It edited Size and Nose Length on
the Skate 2 model, Slimness and Nose Length on the Skate 3 model, and gave them
heights of 102% and 99%, respectively. A save readback found both morph sets,
the expected retail head and eyes, and both height rows. Reopening the editor
and switching back restored the Skate 2 morphs and 102% height while preserving
the Skate 3 edits in the alternate outfit. The saved Skate 3 character loaded
through the main menu's Free Skate option and pushed off at Matrix Plaza.

Evidence owners include `CacPartDb`, `own_presentation_arena`,
`OptimizedRenderMeshData`, `AttributeVaultMetadata`, and the existing
Skate 3 clothing, limbs and skin evidence. The local corpus probe is in
`tooling/source-fork-build/female-body-comparison` outside the source fork.

## Retail face materials

The high-LOD female head uses two material instances. The port matches the
retail head material `2c7f381700170217` and the secondary instance
`2c7f3817000208dd`. Its diffuse texture `2c7f3818001701dc` is opaque DXT1.
The old shader path read its alpha as a full-strength specular mask across
the whole face. Skate 3 ships a separate 512×512 mask, `0000206b03e38818`.
The port now samples its red channel using the head's base UVs. The decoded
mask ranges from 0 to 115 out of 255 in the audited texture.

The previous close-up came from a scratch profile with a nose-length edit.
Neutral before/after captures use the same Edit Skater scene and default
morph settings. A save readback matched the disc's seven appearance parts,
their LOD and material selections, the face textures, 19 neutral morph
values, and the hair, head and arm colors. The 17 local companion archives
were mounted. The saved neutral skater also loaded and pushed off at Matrix
Plaza through Free Skate. Existing faces keep their saved customization values and use
the updated material. Editor lighting and pose still come from Skate 2,
so this comparison establishes asset and preset parity, with a visual check
in Skate 2. The installed Skate 3 executable could not be steered with the
desktop helper during this audit.
