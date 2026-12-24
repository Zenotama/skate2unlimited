# Saints Row 1 and 2 reference survey

## Best first experiments

1. Fit a static accessory such as a cap to Skate 2's head in bind space. Store the fit relative to a single joint and check the stock head shapes, hair and distance models. This exercises axis conversion, scale, normals, UVs and material channels before tackling cloth.
2. Prototype sneakers next. The local Saints Row retail misc bank contains cshoe_sneakers.cmesh_xbox2, a matching body reference, baggy pants and a T-shirt. The customization_items.xtbl table provides item descriptions and links. Use the source skeleton to separate left and right feet, fit the heel and sole against the host feet, then transfer weights. Test board contact, pushing, walking and bails. Pants and shirts also need body morphs, seam matching and occlusion under other layers.
3. Study medium-height passenger entry and exit as distinct actions. Choose a side and seat height, align the approach to the sill, lock one hand to the handle during the pull and settle the pelvis at the seat. Retain independent contact markers for the feet, seat and door. Check opposite sides and all board stances.

## What the files establish

The local Saints Row asset tools handle Xbox 360 character meshes and paired geometry as well as the packed rigs. The animation reader branches on platform byte order and version. The original game's v8 tracks and the sequel's v10 tracks need their own decoders. Neither uses the Andale clip or skin palette format.

The inspected Saints Row 2 main rig declares 127 bones (51 common and 76 virtual) and 23 tags. In the PC animation bank AUTO_EntrL_Med and AUTO_EntrR_Med each have 52 channels, a 127-bone target and end tick 80. Their recorded translation triples are (0.68, 0.65, 1.01) and (-0.68, 0.65, 1.01), rounded. The corresponding AUTO_ExtL_Med and AUTO_ExtR_Med have 52 channels but specify 125 bones and end at 70 and 68. An exit has its own root path. Reversing entry would miss it. The [community animation guide](https://www.saintsrowmods.com/forum/threads/animations-a-comprehensive-guide.21843/) is a useful companion for interpreting event triggers and IK.

For a future local converter, resolve each clip's joint remap before matching semantic chains to Skate 2's 148-joint render pose. Convert relative bind rotations, lengths, root axes and units. Reconstruct helper twists and fingers on the host. Keep the motion presentation-only during map travel. Do not feed a cinematic translation back into gameplay or overwrite the spawn.

This survey uses local file headers, asset names and the local import tools. No Saints Row assets, converter code or playback dependency are in the release.
