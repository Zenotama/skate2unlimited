# Unlimited frontend, web services, and map research

## Skate 3 EAWebKit

The installed 5C8 release at A:\Games\Skate3\recomp has its own EAWebkit.xex and a separate Title Update 3 patch for it. The 1.0.7 notes identify skate.Feed, leaderboards, and team pages as the linked browser use cases. The release points the original web host at its chosen server. The published source snapshot documents that the reconstructed guest implementation and original game files are excluded. This makes the recomp a reference for the pages and controller flow. There is no Rust browser implementation in the snapshot to move into Unlimited. [5C8 release notes](https://github.com/5C8/skate3recomp/blob/main/docs/CHANGELOG.md) · [Source contents](https://github.com/5C8/skate3recomp/blob/main/docs/SOURCE_CONTENTS.md)

Skate 2 already had HTTP-backed community services beside multiplayer. Its port documents the original GetConfig, spotlight and clip queries, gallery uploads, and Create-a-Spot flows. Its local Skate.Reel now has the browsing and playback entry point an Unlimited feed can reuse. Keep a community data client separate from the gameplay transport. Under this design, the existing offline build opens local content without making a connection. A future online-enabled Unlimited build can show a server-owned feed, leaderboards and rotating spot challenges, then add crew pages and sharing. [Skate 2 service audit](../online/services.md) · [Current transport and services](../online/implementation.md)

Use native lists for the first pages so scrolling, controller focus, and the game’s Back button work with the current menus. A hosted story or team page could later use a desktop webview in a separate modal host. Wry offers system webviews on Windows, macOS, and Linux. Its window and event-loop requirements still need an SDL integration spike. A webview should receive access to designated community pages and keep gameplay and local-file access in Rust. This investigation did not change the online policy or contact a game server. [Wry platform documentation](https://github.com/tauri-apps/wry)

## Edit Skater

The appearance transaction already lives in EditSkaterFrontend and EditSkaterSession. The APT movie displays EditSkaterView and should remain a presentation consumer. The update in this pass collects Waist Height, Left Cuff, Right Cuff, Underwear and the belt shortcut where the player selects the pants. The existing standalone Underwear and Accessories paths still work.

For a broader redesign, use the existing part catalog as a single grid and apply source filters for Skate 2, Skate 3, beta and NPC items. Keep a small category list for Body, Clothing, Accessories and Board. Put wear styles, color, graphics and fit in the detail panel for the highlighted item. Keep the cursor on the same owned item when returning from the detail panel. The frontend should still decide which parts are available, whether an item is a preview, and what the player commits to the save. Modals for color, graphic adjustment, shopping and gender changes can keep their existing actions. The first full-page prototype can use Tops or Bottoms alone and compare navigation, preview restoration and purchase flow with the installed editor. [Edit Skater controller](../../crates/skate2-core/src/ui/edit_skater.rs) · [Preview and save owner](../../crates/skate2-core/src/session/edit_skater_session.rs)

## Coordinate-based Challenge Map

The present Challenge Map is a frontend movie with authored art. Its controller picks named challenge, property or location IDs, and the session resolves each ID to a destination transform. The player marker already supplies real X/Z and heading from the retained skater transform. The world-travel owner accepts a transform, moves streaming focus, and sequences the scene transition. These are useful boundaries for a cursor map. [Current map presentation](../../apps/skate2-pc/src/marker_ui/map_movie.rs) · [Current marker and travel interface](../../crates/skate2-core/src/session/selected_session_public_facade.rs)

Generate an orthographic tile atlas from each world's own render terrain using the same X/Z grid as the streamer. Use one scale in metres per pixel across both axes. With north at positive Z, the map-to-world transform is X = minX + horizontal pixels × scale and Z = maxZ − vertical pixels × scale. Use the same inverse to draw the player, challenges and teleport points. Layer points over roads and path outlines and preserve the stock challenge list for retries, property purchases and progression.

The left stick can move a cursor in a dedicated map mode. A confirms the target after the destination tile is available. Project coordinates onto the actual static ground with a downward line query, test clearance, and reject voids, water and inaccessible surfaces. A bridge or rooftop can share X/Z with a road, so keep candidate floor heights and pick a valid surface for the selected layer. Route the final transform through the existing stream-and-travel owner, and keep free placement outside an active mission. Start at the Waterfront with a street, a bridge, and the water edge, then add San Vanelona and linked districts as separate atlases. See the [Studio and city map implementation notes](unlimited-studio-city.md) for the first playable version, including the limits of its single height layer. The original Challenge Map is active again. The survey and tour are shelved.



## Candidate local imports

These are feasibility findings, with no new asset packages or import menu installed.

1. **Skate (2007)** has an existing city consumer in `crates/skate2-core/src/skate1_city.rs`. The loader expects converted S1_BAM streams, world records, and location metadata. The workspace has earlier conversion and selection scripts in `tooling/skate1`. A future installer could build the converted cache from a local copy and retain the current optional companion as a fallback. Verify complete stream references before switching a profile to the cache.
2. **Skate 1 gear** has a version 4 to 7 recipe conversion prototype. In the 3,049 retail rows of `skate1-build-research/edit-skater.tsv`, counting distinct model names and material names by slot gives the following. These counts precede filtering for worn variants, unlocks and missing assets.

| Slot | Rows | Models | Materials |
| --- | ---: | ---: | ---: |
| Deck | 158 | 1 | 158 |
| Wheels | 76 | 1 | 76 |
| Trucks | 27 | 1 | 27 |
| Hats | 99 | 8 | 99 |
| Footwear | 152 | 85 | 152 |
| Belts | 7 | 6 | 7 |

Start with one deck on the standard board. Verify UV orientation, wear, gloss, grip and underside before extending the conversion to additional materials. Hats are a lower-cost first clothing fit than shoes. Independent catalog IDs must survive save/load and gracefully handle an absent source. A second map test can use the October Skate 1 build's small Test_Ph_Grinds world if available. This is separate from the shelved October Tour.

3. **Community maps** have an existing [SKATE01–15 reader](../../vendor/skate3-engine/crates/skate-data/src/skate_map.rs) and [physics validation](../../crates/skate2-core/src/physics/modes/skate3/skate_world.rs). Rendering, map registration, matching grind behavior with both physics modes, and safe return to the city still need integration. Validate a small park with a flat surface, ramp, rail and a spawn first.
4. **Other games** could target the same park format. [THPS scene tools](https://github.com/denetii/io_thps_scene) cover THPS4, THUG and THUG2. [Skater XL Map Tools](https://github.com/billowper/SXL-Map-Tools) describe Unity bundles and grind splines. Each needs a converter for scale, collision, materials and rail direction. [Skater XL graphics templates](https://github.com/MCBTay/XLGraphicBot) could be mapped to the existing graphics system separately. [FIFA console RX2](https://github.com/tokke001/FIFALibrary22) is a texture research candidate only. A shared container does not guarantee a compatible rig or shader.
