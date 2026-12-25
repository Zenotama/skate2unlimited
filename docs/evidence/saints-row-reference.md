# Saints Row 1 and 2 reference survey

## Best first experiments

1. Fit a static accessory such as a cap to Skate 2's head in bind space. Store the fit relative to a single joint and check the stock head shapes, hair and distance models. This exercises axis conversion, scale, normals, UVs and material channels before tackling cloth.
2. Prototype sneakers next. The local Saints Row retail misc bank contains cshoe_sneakers.cmesh_xbox2, a matching body reference, baggy pants and a T-shirt. The customization_items.xtbl table provides item descriptions and links. Use the source skeleton to separate left and right feet, fit the heel and sole against the host feet, then transfer weights. Test board contact, pushing, walking and bails. Pants and shirts also need body morphs, seam matching and occlusion under other layers.
3. Study medium-height passenger entry and exit as distinct actions. Choose a side and seat height, align the approach to the sill, lock one hand to the handle during the pull and settle the pelvis at the seat. Retain independent contact markers for the feet, seat and door. Check opposite sides and all board stances.

## What the files establish

The local Saints Row asset tools handle Xbox 360 character meshes and paired geometry as well as the packed rigs. The animation reader branches on platform byte order and version. The original game's v8 tracks and the sequel's v10 tracks need their own decoders. Neither uses the Andale clip or skin palette format.

The inspected Saints Row 2 main rig declares 127 bones (51 common and 76 virtual) and 23 tags. In the PC animation bank AUTO_EntrL_Med and AUTO_EntrR_Med each have 52 channels, a 127-bone target and end tick 80. Their recorded translation triples are (0.68, 0.65, 1.01) and (-0.68, 0.65, 1.01), rounded. The corresponding AUTO_ExtL_Med and AUTO_ExtR_Med have 52 channels but specify 125 bones and end at 70 and 68. An exit has its own root path. Reversing entry would miss it. The [community animation guide](https://www.saintsrowmods.com/forum/threads/animations-a-comprehensive-guide.21843/) is a useful companion for interpreting event triggers and IK.

## Optional Stilwater conversion

Use the two local Blender add-ons as Python libraries. Run the converter with Python 3.10 or newer. It reads the Xbox 360 retail SR1 character archive, the SR2 PC mesh archive and its neighboring pegs.vpp_pc and textures.vpp_pc, the extracted SR2 animations, and the SR2 packed main rig. Keep these inputs and the converted files local.

```text
python -B tools/import_stilwater.py --sr1 <cmesh_stream.vpp_xbox2> --sr2 <meshes.vpp_pc> --anims <extracted-anims-folder> --rig <sr2_main_rig.rig_pc> --mesh-tools <io_scene_sr2_static_mesh-folder> --anim-tools <sr2animrig-folder> --output <staging-folder>/Stilwater.bin
```

Install the matching **Stilwater.bin** and **Stilwater.tex** together in the executable's custom directory and restart. For a scratch test, set SKATE2_STILWATER to the absolute .bin path. The loader resolves the adjacent .tex from that path. With no .bin installed, Edit Skater omits these rows and the taxi uses the built-in passenger pose.

* In Body → Hair, cycle Stilwater to choose a hair mesh. With multiple native hair pools, open the Skate 2 pool first. Hair Length adjusts the original extension morph where available and scales free ends otherwise. The percentage is a relative editor control. Hat Hair previews the flattened fit. Wearing a hat also switches to that fit. The retail customization_items tables provide the pairs, with close substitutes for SR2 Messy and Punk.
* Body → Facial Hair has its own Stilwater selection. Off restores the underlying native selection. Hair and facial hair follow the head rigidly and use the existing hair tint. These are local presentation attachments. The converter uses a fitted reference head, the first detail level, and resampled diffuse and opacity channels. It does not transfer hair physics, every face morph, or the original lighting model.
* In Skate Style → Gestures, turn on Stilwater and change the four direction rows to assign SR2 compliments and taunts. The assignments live in the appearance record. Switch Stilwater off to return to the previous native gesture bank. The upper-body overlay follows the local gameplay pad and keeps the skating lower body.
* Taxi travel automatically selects a left or right medium vehicle entry or exit clip. The converter samples the named SR2 tracking chains in the main rig and removes heading. The client retargets directions onto the current Skate 2 pose, preserving limb lengths. Skate 2 controls the walk, seat translation, vehicle, door and streaming transition. This is an adaptation without a full finger or handle constraint.

For a local validation run, set SKATE2_STILWATER and run the Stilwater and taxi pose tests. Check both directions of a taxi trip, changing normal and flattened hair while turning the skater, a beard with a visible jawline, and both types of gesture. Without local assets the optional clip tests skip playback.
