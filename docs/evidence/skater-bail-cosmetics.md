# Bail dirt and scuffs

The Rust port already computes damage for seven body areas in `wipeout_character.rs`. `ActorPresentationFrameSource::character_damage` reads the resulting 14 bytes and `skater_presentation_frame.rs` puts them in the frame header at `168..182`. This provides an existing source of impact data for appearance updates.

The CAS renderer binds a second decal texture. For ordinary cloth, `character_cas.rs` samples it and takes its blend amount from `custom[4].y`. `selected_character_material.rs::cas_custom` always supplies zero in that lane. The shift path uses its authored texture at full strength. The skin and face branches have no bruise blend. The native `SkaterPresEntity` constructor starts dirt and bruise enables at zero (`0x827e5740`, documented in `edit-skater-room-2026-10-01.md`).

Restoring the effect requires a gameplay path from the completed presentation frame to the cosmetic state and material constants, plus the original skin and face blends. The game’s surface triggers, accumulation, reset rules, and blend constants remain to be recovered. No existing switch enables the complete retail effect.
