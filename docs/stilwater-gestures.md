# Optional Stilwater gestures

The Unlimited gesture set can load four user-supplied actions from
`custom/gestures` beside the executable. Edit Skater shows each valid clip
in the direction picker. With all four loaded, choose **Gestures → Gesture
Set → Unlimited** and **Gesture Preset → Stilwater**.

| Direction | Menu name | Local file |
| --- | --- | --- |
| Up | SR1 Taunt A | `gml1_bs_sd_taunt_a.s2g` |
| Down | SR1 Taunt B | `gml1_bs_sd_taunt_b.s2g` |
| Left | SR1 Taunt C | `gml1_bs_sd_taunt_c.s2g` |
| Right | SR1 Dance D | `pml1_bs_sd_dance_d.s2g` |

The names identify the source clips. IDs 20–23 are stable if an individual
file is absent. Unavailable saved actions use the first Unlimited action
until restored. Restart after changing files. Older clients only recognize
IDs 0–19, so switch to a built-in preset before rolling back the executable.
This feature leaves the four legacy direction files alone.

## Bake a local copy

Run Blender with the existing packed-rig importer and an empty output folder.

```text
blender --background --factory-startup --python-exit-code 1 --python tools/import_stilwater_gestures.py -- <preload.vpp_xbox2> <output-folder> <folder-containing-sr2_anim_blender_io.py>
```

Copy the four outputs into `custom/gestures`. The importer reads Xbox 360
VPP v3 offsets. Sequential file sizes alone produced misaligned clips and
rigs in the supplied loose extraction. It pairs GML1 with the taunts and
PML1 with the dance, using game-local matrices and a 120-tock/s timing
assumption to bake 60 samples/s. It samples shoulder and forearm twist and
splits the distal finger rotation. The exporter uses the toe direction
to detect reversed depth on the packed rig, reflects both vectors and
rotations, and aligns the palms using finger pivots. The middle, ring and
little fingers follow the second finger chain together.

The runtime keeps the Skate skeleton's bone lengths, board, hips and leg
motion. These are upper-body adaptations, so Dance D lacks the source
footwork. Edit Skater loops each action with a pause. Gameplay runs it once
and publishes the pose on the ordinary online animation path. The game
does not distribute a reusable animation file to other players.
