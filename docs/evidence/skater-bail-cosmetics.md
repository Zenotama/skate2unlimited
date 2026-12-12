# Bail dirt and scuffs

The Rust port already computes damage for seven body areas in `wipeout_character.rs`. `ActorPresentationFrameSource::character_damage` reads the resulting 14 bytes and `skater_presentation_frame.rs` puts them in the frame header at `168..182`. This provides an existing source of impact data for appearance updates.

The retail caller at `0x8234980c..0x82349840` reads the seven signed level and unsigned opacity pairs and converts the opacity with `1 / 255`. `SetDamageIntensity` at `0x823d64c0` maps areas 0–3 to Y, Z, W, X of the first skin row, areas 4–5 to Y, X of the second skin row, and area 6 to Y of the face row. Its tail at `0x823d6904` takes the maximum opacity of valid damage into the character's clothing-dirt amount. The beta symbol at `0x82a49bb0` identifies the routine. The constructor starts the dirt and bruise enables at zero.

The fork now updates those values from the completed skater frame. The shipped final CAS shader source in `data/big/render.big` supplies the alpha-region selection, atlas coordinates and blend. Skin applies scuffs after the tattoo layer. Face uses the face atlas, with its reversed alpha-bin order. Regular cloth uses the retained dirt amount. The separate shift material keeps its authored blend.

The replay recorder stores the accumulated dirt with each frame so rewinding restores the amount visible at that point. Version 1 and 2 replay files still load. They derive dirt from each frame's recorded damage pairs because those files omitted the previous peak.

The installed content loaded the skin, face and clothing decal samplers in a controlled skating run. The high-speed bail produced an area-zero severity-one scuff at 254/255 opacity, followed by 253/255 and 252/255. The clothing-dirt peak remained at 255/255 across those recorded fades. The damage events came from the physics simulation. This run did not produce a face hit.
