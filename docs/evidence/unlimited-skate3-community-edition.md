# Skate 3 Community Edition compared with Skate 2 Unlimited

Reviewed 15 December 2026. Use this as a guide to specific experiments. CE's research distinguishes retail findings from additions to its PC game. Keep that distinction when testing an idea in Rust.

## Which builds this compares

- **CE** [v.0.3.1, build 280748](https://github.com/driifty/Skate-3-Community-Edition/releases/tag/v.0.3.1), revision [459d1324](https://github.com/driifty/Skate-3-Community-Edition/tree/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e). Both local executable hashes matched GitHub's release assets. The game hash also matched the local build manifest. Inspected files, settings, release history and source. No CE gameplay, frame rate, server connection or visual comparison was tested.
- **Unlimited** local Rust fork, installed citylanding release `5F637AEFA5EF2FD2FDFE3B72E168B65DA3A5B83DEB8423E53435FE66D41E150B`. Use current settings and source over historical experiment notes. The main README also describes the upstream port, whose online status differs from Unlimited.
- **After the release** the [next two commits](https://github.com/driifty/Skate-3-Community-Edition/compare/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e...426b88fcd37e76c45907345b8c5faaf1dd197dde) introduce [trick packs and an Impossibles converter](https://github.com/driifty/Skate-3-Community-Edition/blob/426b88fcd37e76c45907345b8c5faaf1dd197dde/research/TRICK_MOD.md). Treat those as development work.
- **Local CE settings** Graphics Overhaul, Realistic Mod and Weather were off. Replay Editor was Normal. The Skater XL folder was unset. I found no loose `.sce` packs under `gamedata`. A built-in option, an installed content pack and a feature currently enabled are different things.

## Where to begin

CE is a C++20 and Vulkan implementation of Skate 3 TU3. Read its [README](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/README.md), [project guidelines](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/AGENTS.md), [project memory](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/PROJECT_MEMORY.md) and [recent handoff](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/HANDOFF.md) for context, then follow the relevant research note to the code and test. Its [Skate 2 review](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/SKATE2_REFERENCE.md) examined upstream 0.2.8. Shared assumptions can reflect that common history. For retail behavior verify against the correct game, data revision and local capture. Keep the [Unlimited development workflow](../../AGENTS.md) and implement changes directly in Rust.

## Feature comparison

| Area | What Unlimited does | What CE adds or handles differently |
| --- | --- | --- |
| Skating | [Three choices](../../crates/skate2-core/src/ui/gameplay_modes.rs) including native Skate 2, linked Skate 3 and a [standalone Realistic mode](unlimited-realism.md) with grind assist, rolling, slope and landing changes. | [Realistic Mod](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/MODDING.md#realistic-mod) adjusts Skate 3. F12 exposes presets, gravity, pop, push, friction, spin, board weight, grind capture and landing tolerances. Manual catch uses stick release for kickflips, heelflips and their nollie variants. The 126-entry advanced set includes non-physics parameters. |
| Input | Stick multipliers, dead zones, trigger thresholds, polling, delay, Xbox and PlayStation pads. | [Controller profiles](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/README.md) include keyboard mapping, F8 editing, prompt selection and a broader delay range. CE also has a fly camera with drop-in. |
| Cities | Original city, imported Skate 1 world with [Time Travel](unlimited-native-mods.md), linked Skate 3 locations, selectable population and gate behavior. | [Skate 1](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/SKATE1_WORLD.md) and [Skate 2](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/SKATE2_WORLD.md) read from players' own game data. CE documents porting lighting, LODs, decals and unlock geometry. I found no equivalent to our paired-position LB+B city swap. |
| New maps | Object Dropper, retail world streaming and existing imports. | [Blender maps](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/CUSTOM_MAPS.md), map packs with events, skate.Park and [Skater XL support](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/SKATERXL_MAPS.md). CE reads supported Unity scene bundles into its custom map representation. Map scripts, plug-ins and some visual features are unsupported. |
| Skaters | [Edit Skater](unlimited-studio-city.md), individual trick variants and previews, retail and beta apparel, layered shirts, outfits and face/body controls. | [Body source and item filtering](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/MODDING.md#skate-2-and-skate-1-items-and-the-y-filter-in-edit-skater), including Skate 1's male body, source badges, separate saved looks by gender, stacked jewelry, pro clothing and props. Quick Change edits common setup options without going back through the entire editor. The launcher exports skater cards with cosmetics. |
| Garments | [Independent boxers, waist and cuffs](unlimited-pants-waist-fit.md), belts, sleeve controls, T-shirt hems and [animated body fitting](unlimited-asset-audit.md). | [Garment fitting](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/CREATE_A_SKATER.md) transfers joint weights, considers multiple layers and measures excess width. [Cloth and hair](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/CLOTH_HAIR.md) covers the ROPA simulation and accessory ropes. I found no documented equivalent of our entire waist and cuff workflow. |
| Graphics on gear | [Eight image slots](../../crates/skate2-core/src/custom_graphics.rs), [animated GIFs on gear](unlimited-animated-graphics.md), logo positioning, tattoos and [grip cutouts, matching ply and bolts](unlimited-appearance-finishes.md). | [Cosmetic Kit](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/COSMETIC_KIT.md) for materials and custom geometry. Animated media, drag-and-drop pictures and CE item sharing. Check the [later grip implementation](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/CREATE_A_SKATER.md#L1073-L1103) when evaluating animation support. |
| Lighting | [Moving sun, moon, phone clock, PC sync, time scales, local lighting and fixture shadows](unlimited-wardrobe-city.md). [Adaptive exposure, glare and reflection updates](#dynamic-glare-and-reflection-restart). Weather is held at Vanilla in normal play. | [Graphics Overhaul](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/MODDING.md#graphics-overhauls-menus) adds selectable HDR skies, glow and lamp editing, skin scattering, live reflections, water controls, seasons and rays. [Weather](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/WEATHER.md) depends on the overhaul and changes presentation. I found no matching automatic PC clock cycle in the reviewed CE controls. |
| HUD and audio | Screen-edge setting, studio interface, optional HUD assets, phone prop, gameplay feedback and beta audio. | [HUD](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/MOVABLE_HUD.md) with movable elements and saved layouts, game-era styling, color and font controls, plus Windows media integration. |
| Replay | [Timeline, trim, cameras, keys and effects](../../crates/skate2-core/src/ui/replay_editor.rs), [video/photo export](../MEDIA_EXPORT.md), local Skate.Reel and custom damage playback. | [Replay Studio](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/REPLAY_STUDIO.md) adds mouse editing, independent projects, FX packs and render overrides. [Demos](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/DEMOS.md) can show inputs and validate runs, with build sensitivity. [TAS](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/TAS.md) requires a separate pack. [Personal bests](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/PB_LEADERBOARD.md) tie scores to saved runs. |
| Career and competition | Skate 2 career work in progress, beta/cut challenges, local Party Play, own skater, instant restart and imported events. | CE's release disables story progression and unlocks rewards. Its expanded Party Play includes solo sessions, repeatable rounds, custom challenge packs and Rock Blocks variants. These are separate from CE's ongoing career research. |
| World and damage | Pedestrians, cars and AI skaters, [optional reaction changes](unlimited-realism.md), [board and bail damage](unlimited-hall-of-meat.md), accessory loss and replay support. | Optional living world and [actor replay work](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/LIVING_WORLD_REPLAY.md). CE's [bail research](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/BAILS.md) is a reference for original systems. I found no documented equivalent to Unlimited's full custom damage system. |
| Distribution | Integrated Rust changes and optional local BIG archives. | [Launcher and mods](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/MODDING.md) with profiles, dependency checks, signed plug-ins, controller setup and rollback. A CE package does not load in Unlimited as a BIG archive. |
| Online | Disabled in Unlimited. [Server support](../online/ce-items.md) for relaying CE content already exists. | [CE connects to the Skate 2 PC port's servers](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/ONLINE.md). Shared modes and CE-only features coexist. The Rust [item extension](../../crates/skate2-net/src/ce_items.rs) is opt-in. It does not grant our client the ability to display CE items or join a session. |

## What to use first

1. **Measure garment fit during motion.** CE's [layer handling](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/foreign_cosmetics.cpp#L989-L1126), [width measurement](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/foreign_cosmetics.cpp#L1384-L1465) and [weight transfer](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/foreign_cosmetics.cpp#L1591) address three different problems. A mesh can clear the body at rest and still clip because the two surfaces bend on different bones. CE reports that narrowing an entire loose garment pinched jeans and affected pocket shape. Compare against our [garment shader](../../apps/skate2-pc/src/gpu_renderer/garment_fit.wgsl), [waist settings](../../crates/skate2-core/src/pants_fit.rs) and [body scaling](../../crates/skate2-core/src/body_scale.rs). Keep the pelvis and leg start fixed. Measure skin intersections, seam stretch, minimum clearance and pocket width in crouch, spread-leg, push and landing poses at both waist limits. Include baggy cargos, fitted jeans, shorts, asymmetric thighs and rolled sleeves. Use local joint names and inverse binds before any transfer. Never pull an entire baggy leg inward to fix a knee.
2. **Trace missing Mini Mega geometry.** Compare [CE district processing](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/world_district.cpp#L725-L740) and [state filtering](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/world_district.cpp#L883-L901) with our [gate selection](../../crates/skate2-core/src/skate1_city/gates.rs), [live collision export](../../crates/skate2-core/src/physics/collision/static_ground_export.rs) and [survey landing check](../../crates/skate2-core/src/skate1_city/time_travel.rs). CE reads clustered collision records and excludes selected hidden geometry. Our previous probe hit two archive faces in collection `0a6e5563206ffee0`, bank `s1_Sim_106`, where the live pool had no floor. Trace the owning instance and active collision root through both paths. Compare that result with the nearby working landing before changing filters. A raw archive hit alone cannot establish a playable ramp. CE has not been verified at that coordinate. Keep the [existing landing protection](unlimited-native-mods.md) while investigating.
3. **Test the rendering differences by material.** [CE's Skate 2 lighting investigation](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/SKATE2_WORLD.md#L204-L221) explains how treating packed grayscale planes as a color produces shadows from unrelated surfaces. Our [shadowed_lightmap](../../apps/skate2-pc/src/gpu_renderer/environment_shading.rs#L2347) already returns city lighting in Dynamic and selects the material channel in Vanilla. That specific error was not evident in this path. Do not import CE's provisional exposure constants. Compare the same Old Town wall, Matrix Plaza road and waterfront at noon and midnight. [Live reflections](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/LIVE_REFLECTIONS.md) refresh individual cube faces over multiple frames. Test moving-camera lag and stale daytime highlights. Compare [lamp editing](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/STREET_LAMPS.md) with our [128-light grid](../../apps/skate2-pc/src/gpu_renderer/light_grid.rs) and [eight 512-pixel shadow tiles](../../apps/skate2-pc/src/gpu_renderer/lamp_shadows.rs). Increase placement accuracy before increasing the light budget. Check [skin shading](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/SUBSURFACE_SKIN.md) on ears, fingers and darker skin tones with the same exposure. Keep Weather optional.
4. **Expand Realistic without changing stock modes.** Compare [preset defaults](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/modding/src/realistic_mod.cpp) and [the tuning investigation](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/modding/REALISTIC_MOD.md) with [our Realistic code](../../crates/skate2-core/src/realistic.rs). Separate entry distance, steering assistance, catch timing and landing forgiveness. Record the same inputs for ollie height, coast distance, rail approach and a held kickflip. Measure outcomes per mode before sharing numbers. CE's data belongs to Skate 3 physics. Unlimited's standalone Realistic starts from a different simulation.
5. **Use one custom-map representation.** Compare [the Blender map workflow](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/CUSTOM_MAPS.md) and [Skater XL loader](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/skaterxl_map.cpp). Validate a small authored spot with a spawn, banks, a grind rail, one-sided collision and a local challenge before adding other readers. Rendering, support, grind splines and spawn data need independent checks.
6. **Carry reproducible runs into QA.** CE's [replay projects](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/research/REPLAY_STUDIO.md) and [input tools](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/docs/TAS.md) can inform tests for animation regressions. Save the start transform, build identifier, physics settings, outfit recipe and inputs alongside reference frames. Retain recorded transforms for detached objects in playback so replay does not depend solely on physics resimulation.

### Quick comparison in the local CE build

Enable Realistic Mod for the F12 panel. Compare a held kickflip and a late stick release with default settings. In Graphics Overhaul, keep Weather off and Performance Mode off while checking lamps and reflections. Select Advanced for Replay Editor to compare project and camera tools. F9 records, F10 saves the last run or recent history. Optional tools such as TAS need their own pack. No settings were changed during this review.

## Unlimited implementation and verification, 15 December 2026

The comparison above describes the earlier build. The Unlimited changes below are PC extensions. CE was a design reference. The measurements came from locally mounted Xbox data.

### Menus and profiles

Theme, Map and Lighting now open from Unlimited Settings in the front end and pause menu. Map needs the San Vanelona pack. Physics Settings was already part of the upstream port and remains in its original location when Skate 3 is linked. A retired Realistic selection loads as Skate 2. The Living World extension is dormant. Retail traffic and bystanders remain active. Edit Skater owns transition selection. The separate Beta Off-Board switch is gone. Board wear can still progress during a session.

The [menu regression](../../crates/skate2-core/tests/unlimited_settings.rs) passed against the release library with a scratch save root. It checks eight combinations of menu, linked data and installed map, plus the Lighting return path in both contexts.

### Garments

The [admission pass](../../crates/skate2-core/src/rendering/character_material_admission.rs) collects named upper arm and forearm influences from skin on each side in eight overlapping bins. The [fit shader](../../apps/skate2-pc/src/gpu_renderer/garment_fit.wgsl) samples those weights at the rolled location, blends in 20 percent of the analytical curve, and uses that curve for missing samples. Matrices still come from the receiving garment. The lower-body pivot and trouser width are unchanged.

A retail geometry probe measured all sixteen bins on the bare torso (0000065803e387df). At the left sample 15 mm above the elbow centre the mean forearm weight was 0.651 on bare skin, 0.428 on the closed leather jacket and 0.466 on its open variant. These are bind-space measurements. Editor diagnostics exercised both sleeve controls. Cargo crouch runs with asymmetric thigh scale (108 and 92) at tick 37 and a low-waist Heelflip at tick 77 completed. The crouch camera faded the skater. These captures do not certify seam clearance for every pose.

### Skate 1

The Mini Mega target near [458.72, 113.65, -834.99] crossed two boundaries of ol_spotbattle_urbanres_minimega in s1_Sim_106, collection 0a6e5563206ffee0. The score and trigger volumes (instances 361 and 365) cannot support a landing. After the ordinary support check, [Time Travel](../../crates/skate2-core/src/skate1_city/time_travel.rs) searches up to 16 m down, checks slope, surrounding support and headroom, then tries paired landings. From [1155.936, 98.98, -373.109] the game picked [462.71848, 101.672005, -842.99896]. Both Skate 3 and Skate 2 physics returned to Skate 2 in 900-tick trials with Dynamic active. No collision filters were relaxed. The exact destination remains unsupported.

The optional local custom/skate1_cac.big uses the version 3 Skate1Pack1 manifest. Convert the original Skate 1 createacharacter recipe with tooling/skate1/convert.py, inspect the recipe overlay, run tooling/skate1/select.py, keep male slots 5, 15 and 23 and use the beta tool's build-skate1 command. Preserve the namespaced keys. The test pack contains 152 shoe, 39 bottoms and 1,167 upper-body variants across 733 designs. Select Clothing, choose a category, then cycle Collection with X until Skate 1 appears. Empty collections are skipped. Inspect the displayed label before comparing captures. The retail Skate 1 thumbnail set was unavailable, so some thumbnails show material textures. Imported garments do not inherit every fit option of converted Skate 2 jeans.

### Rendering

Dynamic uses a 640 by 360 pre-HUD colour and depth history paired with the previous camera. Screen-space reflection hits on reflective buildings and water blend into the environment fallback on misses. Water gains wave highlights and local lighting. The pass also adjusts lamp falloff, atmospheric forward scatter and skin transmission. This approach cannot reflect arbitrary off-screen geometry. On RTX 3060 Vulkan with four-sample MSAA, the same waterfront view rendered for 300 ticks in Vanilla and Dynamic at noon and Dynamic at 23 hours. Shader validation and live renders passed. Time Travel exercised history during level changes. The full workspace quality gate, reference motion parity and a complete material and complexion sweep remain unverified.

Local evidence lives in tooling/source-fork-build/appearance-finish. See inspectmini.log, s1-fit/arm-check.log, s1-fit/selection.json, runtime/fit-cityfix-uf*, runtime/fit-outercheck, runtime/fit-checkLEGS, runtime/fit-checkSHOES and runtime/fit-verifyTSHIRTS. Save writes used isolated scratch copies. The installed release and local archive were compared by SHA-256 to the test inputs.

- Executable 1620AABDA85DB6AAB3FF3EA226A5FAC0A7CC91363BC1597B4ABDC26E0A8C933C
- Clothing FC2EDB936481A56D9A2895637D7F290AD3A6B5BA0B72C5F19CEDED4A3F1E9BE0
- Previous executable skate2-pc.pre-unlimitedfit.bak (5F637AEFA5EF2FD2FDFE3B72E168B65DA3A5B83DEB8423E53435FE66D41E150B)

### Additional in-game checks

With the full custom directory mounted, the actual Skate 1 label was visible on Khaki Regular Lo Camo, Adidas Gazelle Go03 and the Fourstar Brown 02 striped top (runtime/fit-tryTSHIRTS-original). The T-shirt test with only four collection changes had landed in Skate 3 Beta and was excluded. Matrix Plaza in the imported city loaded at noon and midnight (runtime/fit-cityfix-ufmx12 and ufmx00). Both runs completed 715 simulation ticks. There were host backlog warnings. The midnight fixture count briefly dropped to zero during streaming and ended at 26, so check lamp continuity and frame pacing in a manual traversal. The two views establish the day and night colour response, without establishing performance parity or every local shadow.

## 2026-12-15  Imported garment seams and streaming handoff

The comparison used Community Edition revision 459d1324ce0cb82b1a3aaede17dcba3e3be05b8e. See research/modding/STREET_LAMPS.md for district retention and distance fade, research/modding/LIVE_REFLECTIONS.md for direction and stale lighting, and the foreign_cosmetics.cpp import notes for multipart clearance and named bones. Unlimited uses its own streamed light list and previous-view depth and colour history. It does not implement CE's cube capture.

The initial Waterfront to Matrix Plaza trace briefly sampled the menu camera near [-2646,130,-103] with no fixtures. The handoff now retains the presented shot during that transition. The sgmx00 control completed 715 ticks with 27 destination lamps, without an empty lamp frame. Fixture history fades missing entries across a short streaming interruption and clears on major relocation or world change. Reflection filtering considers roughness, depth, edge confidence and camera motion. Vehicle paint and glazing receive local highlights. Five focused light tests passed and Naga accepted the combined reflection shader.

The scratch evidence folder is tooling/source-fork-build/appearance-finish relative to the checkout parent. s1-fit/survey.rs decoded 1358 rows, 124 models and 372 LODs from the existing Skate 1 pack. Attribute, triangle range, material, and position checks passed. joinaudit.rs matched all required limbs for ten male skin combinations and detected 11 one-to-one pairs by cut and colourway. The separate Hip and Low IDs are preserved for compatibility. Sheet labels and unmatched colours are retained. The body coverage check uses the front and rear of each opening, measured in metres in the bind pose. Recreate vertices.tsv and skin.tsv with survey.rs and skinprobe.rs before running coverage.py and radius.py. Radial comparisons are against the ten-sample native bare torso at neutral size. They do not establish all morphs or motion through a joint.

The straight waist extends the curved torso at constant width and depth to the lower edge at about 1.025 m. The garment rises 35 mm to meet the high-waist target. The minimum overlap from 48 angular edge intersections on each of 57 cuts and detail levels was 6.79 mm. The intermediate sweatpants mesh needed extra clearance. Its closest sampled vertex on the 1.025 m slice now clears the estimated skin radius by 0.36 mm. No Skate 2 slider or boxer shell is attached to an import.

### Wardrobe coverage

The first-pass Edit Skater runs in runtime/fit-seam* viewed examples from all seven imported categories. The T-shirt retained Style alone on the sampled variant. Regular Blue 03 switched from Hip to Low in the same cell in fit-pairLEGS-original. The grid showed 28 entries for 39 original bottoms. When a saved Low cut is equipped the grid represents the pair with that part. The test harness tintqa.rs exercised ordinary shirt colour and Apply Color across 101 open garments after a customization encode and decode and checked the bare fallback. The colour history reuses the shirt note, leaving previous saves readable. A retired manual tint cannot recover a shirt colour already discarded by an old build. The independent zipper and lining dye rows are no longer added to Wear Styles.

The unmodified and Cropped shirt screenshots are in fit-ride-player-original-teemenu-trimcheck. Diagnostic captures with the trim, sleek and stocktee profiles show movement with stock and linked physics. Earlier motion probes included long fitted pants, cargos, and knee-length shorts with asymmetric thigh proportions. Only the short0 and short1 runs with leg-motionqa in the name used the corrected knee-down backing. The first shorts fixture omitted it. The fit check covers representative poses and clothing, without an exhaustive visual sweep of every combination.

The first cold-start diagnostic for the imported jeans exposed a separate classification bug. The initial implementation populated model IDs when the player opened Edit Skater. It left the default curved torso in a save loaded directly into Free Skate. Validation of the mounted pack now registers the imported model IDs before the player recipe is composed.

The material trace also confirmed that these imported jeans use defaultcharacter. The final branch admits imported pants independently of the Skate 2 cacstamp_cloth check. The riserim release was cold-started with isolated profiles in fit-ride-player-hiprise-asym-stock-flick-Ollie-77-final-motionqa and fit-ride-player-lorise-asym-s3-flick-Heelflip-77-final-motionqa. Both completed 77 ticks. Frames 10 and 14 show continuous coverage in the same views where the first run exposed sky. The editor check in fit-finalLEGS-risetest switched Jeans Regular Hip Blue 03 to Low, rotated the player and returned to the same row. Captures test_s002 through test_s004 show the front and three-quarter fits. This is a two-position selector only where both authored variants exist. The waist target is the retail HIGH_WAIST, without moving the leg origin.

Final release SHA-256 903F280F92632DC065AF2FA3D11C5AED6ADA0FCB9AA91D260681886ECAFAC13F. With the 18 custom archives in the reusable test directory, fit-cityfix-rimfinalmx completed 713 ticks, retained the front-end shot on three updates, and transitioned from 51 Waterfront fixtures to 27 at Matrix Plaza. No zero-fixture update appeared on that route. Build and restore details are in build-riserim.log and streamfit-session-files.txt. The installed executable matched the tested release. The original shared test wardrobe was restored and temporary copies removed. No full-workspace gate or extended traversal across all districts was run.

## 2026-12-16 | Unlimited garment fit and character cut corrections

These are visual overrides for Unlimited. They do not change animation tracks or claim retail parity. The reported cases were low denim bridging the legs, a pinched rear knee at high waist, an invisible front lining and underarms, a hovering necklace, Size affecting the skin more than the boxers, and a neck cut intercepting the jaw.

* The waist slider moves material below the reference seam height. The bilateral influence now uses the original sewn row at high drop, with mirrored twist weights. The rest of the seat continues to use anatomical height. The raised cut retains the retail knee transform. A fragment area ratio blends nearby diffuse detail only on stretched inner panels. No atlas edits or new textures.
* Empty fitted linings and male Skate 1 tops use the selected whole torso. The original shirt note continues to drive a real lining. Only the presence of an actual inner layer suppresses the chest behind rolled sleeves. Small local shoulder, underarm and hem changes preserve loose panels. The colour and depth passes share the fitted vertices.
* Necklace contact uses six horizontal cuts with six mirrored rays per cut, sampled separately on the torso and neck, inner garment and outer layer. The Rostral component includes the upper sternum. Omitting it left zero-radius cells in the first test. The missing-ray blend now excludes those cells. This is an approximation in bind space with existing motion applied afterward.
* The mounted male Size control is zone 0 with limits 0 and 0.5 and default 0.15. Preserve the negative range and fit the positive travel separately. Measure the torso lip on the morphed skin and apply the same contour to the pants and underwear.
* In the source head geometry, the lowest sampled point with |x| below 0.04 and z above 0.07 is at y 1.527 m. The cut is now capped at y 1.505 m and tilted below the jaw. Trigger conditions are unchanged.

Diagnostics under tooling/source-fork-build/appearance-finish use the shared native-test-game with the original ISO, 18 companion archives and isolated saves. The standalone s1-fit/ checks include opentest (81 male open garments with no T-shirt), tailortint (202 lining colour and None checks), and saddle.py using tailorgeom.tsv from the mounted assets. The last compares inner-edge stretch using a simplified symmetric 60 degree spread for six denim and cargo meshes. The 95th percentile fell from 15–20 times rest length to about 3–4 times. This calculation isolates the bilateral weight change and omits twist, full skeletal transforms and perspective. It is not an in-game stretch measurement. The release shaders were checked with Naga in both colour and shadow compositions. The first test build also recorded a forced separation of region 0 in fit-ride-player-burst-stock-tail1.

The tailorfit repeat capture (fit-lastBUTTONSHIRTS-risetest/test_s002.png) covered the shoulder, underarm and belt visible through the first imported button shirt. The open buttonshirtbare captures show the actual chest tattoo and skin with the chain. Stock Ollie and linked Heelflip runs with asymmetric thighs at low and high waist respectively completed 77 ticks each. A small skin overlap at the boxer hem in the minimum Size capture prompted one more change to standalone thigh clearance. The final tailorhem release passed the two Size endpoint editor cases and a 77-tick low cargo Kickflip. See lastcheck.py, streamfit.py, build-tailorhem.log and runtime/*tail3* in the same diagnostics directory. The installed Skate2New executable matched SHA256 60314EAD13364B65799666E60B8E97E4E8A7BDB0BFFD0680BA02903F8F5C5E41. Rollback uses skate2-pc.pre-tailorhem.bak. The original test wardrobe was restored and temporary binaries and archives retired per tailorpass-session-files.txt.

Limits of validation include the exact wide-leg bail from the report, every imported style at each morph and camera angle, the jaw at every facial morph, and the full workspace test suite. No new companion archive is required.

## 2026-12-16   Unlimited cuff rolls and independent deck support

These are PC customizations. The user identified the retail Denim Pirate
as the reference. The mounted English database resolves this to
JEANS_STRAIGHT_LEG_BAGGY_MESH_BLINN10002 (dda123e20d7d7eb8).
Keep the existing unrolled waist and leg curves. Remove the fabric wear
entry, tear shader and extra leg selection. Leave the old save key unused
and keep the subsequent finish identifiers stable.

For ten supported models, keep the left and right packed cuff levels
independent of height. Use the cut contour, interpolated weights and a
separate UV island to return the material over itself at the 210 and
340 mm cuts. Keep the 500 mm cut clean. The fitted color and shadow paths
reserve the turn before redistributing waist travel. A derivative check
over 3,030 model/height/level combinations gave a minimum vertical
derivative of 0.23476. This checks bind-space height order only.
The first live Denim Pirate test (fit-rolllegs) reached zero and showed
independent levels 1 and 2, then 1 and 3. Its edge had noisy shading,
so the final build uses a range for the interpolated island marker.

Use a four-band front opening plus collar and exposed arm allowance on
the native open garment backing. The bare button shirt check preserved
the tattoo in the opening. Jewellery now moves in broad front, rear
and shoulder sections. The createacharacter texture probe decoded 14 male
diffuse maps. Alpha alone would erase parts of the metal. Key dark
nonreflective gaps only on 0000762403e387e6 and 0000762503e387e6.
This is an approximation for the color pass, without alpha-tested chain
shadows.

Deck pieces query the same world line interface as other separated
objects at each new axle position, including the distance fallen that
tick. They integrate through misses and use contact normals for slope,
rebound and drag. This remains an axle support model, without full 3D
convex collisions. The standalone deck test harness passed six tests
including separate ledge heights and subsequent loss of support.

The release batch produced the installed build with stripped SHA-256
284B4B5716E3ECE6C436972E06E78E5E061FB4A14E01290A027CB90C2AF5725F.
In tooling/source-fork-build/appearance-finish, rollhem.py ran serially
with 18 archives in the shared test game, the existing disc image, scratch
saves and the five runtime/fit-*rollhem cases. Both assembled shaders
passed Naga validation. The final Denim Pirate level-zero waist test
showed Ankle and Mid-Calf turned fabric in test_s005 and the clean
Below Knee cut in test_s006. Front and side views covered the long
silver chain over a tee and the open short-sleeve button shirt with
bare backing. The precise arms-up pose, all necklaces and all garment
combinations have not been visually verified.

The stock and s3 piececheck runs held both sticks and triggers from
tick 165. All 880 world queries completed without errors. The Skate 2
axles finished at -59.399002 and -60.17454 m, the latter on a slope.
The Skate 3 axles both settled at -59.399002 m. These are live fork
regressions, without an Xbox parity claim. The executable was installed
with the prior executable in skate2-pc.pre-rollhem2.bak. The shared
test game was restored per rollfix-session-files.txt. Workspace-wide
fmt, tests and Clippy were not run.

## 2026-12-16 – Knee articulation, necklace rollback and replay memory

PC-only changes. No claim of recovered native behavior. In garment_fit.wgsl long pants now take up waist movement with a smooth 0.56 to 0.85 m ramp in bind height. Preserve authored knee weights up to 0.56 m and end calf gathering by 0.404 m. These are fit choices from the supplied comparisons. The derivative stays positive even at 161 mm of drop. The ankle and mid-calf rolls and below-knee cut remain. The necklace shader uses the pre-tailorhem swing and layer logic, with the four front depths sampled from the current garment rows. Removed the later atlas override. This can bring back the previous float. With the real installed archives and scratch saves, kneefit s002/s003 show the same ankle cuffs and knee folds at 100 and 0 in Wear Styles, and ride-player-silver-fitview-stock-rollback s001 shows the original chain shape. The generic Ollie fixture did not verify the intended outfit. The exact skating pose remains unverified.

The Career probe uses the gameplay chord for the bail, watches the visual separation channel and applies controller input on the timeline, then both sticks in Freecam. Freecam holds the selected cursor, so the final bail probe reduces the intervening rewind to land after separation. The 3440x1440 window request was resized by the host to 1080x1920. See tooling/source-fork-build/appearance-finish/runtime/fit-replay-stock-* (run.log and mem.csv). At the start of timeline motion and the start of Freecam after 1800 ticks, external process private MiB on the ordinary control went from 4008 to 4614 (wide). The same route with a single bounded FIFO city GPU worker went from 3867 to 4012 (wide-worker). Both produced 41 city builds. Each job still takes current renderer resources, hands off the result once, and retires the old map off the render thread before processing the next build. Drop closes the channel. The change reduced observed growth, with allocator and driver contributions unproven. The dismemberment route had fewer city swaps. These short runs cannot establish a cause for 48 GB.

The Windows FPS overlay also displays process commit in MiB, via ProcessDiagnosticInfo. One-second sampling stays active when the FPS overlay is hidden. The 8192 MiB threshold is a PC diagnostic choice. Memory_meter retains 60 pre-trigger samples, reports commit, working set, peak commit, FPS, surface size, replay mode/position/frame count, max separated pieces, city and upload totals and periodic GPU allocator counts/bytes. Logs rotate in the save root at 2 MiB plus one previous file. No replay bytes or profile data are copied. A standalone counter check registered a 64 MiB allocation. A synthetic sampling test passed 75 below-threshold samples, exact threshold, a 60-sample prehistory and rotation.

Final build via build-release.bat. With SKATE2_DIAGNOSTIC_MEMORY_MIB=3600 only in scratch replay-stock-burstcase-wide-meter, observed 32 visual part transitions, five parts in all 35 Freecam samples (3836 to 3853 MiB), 11165 editor frames, PASS including trim and resumed simulation. The captured overlay reads MEM below FPS. Installed the executable only in Skate2New, SHA-256 D747E25A3E34736C4CF97672382E460DFEB9384880ACD095F51CD160718C386D, with rollback skate2-pc.pre-memorymeter.bak. Shared scratch assets restored per articulation-session-files.txt. Workspace-wide tests, fmt and Clippy were not run.

## 2026-12-16 – Dynamic clear sky, room lighting and reflection pass

PC-only renderer changes. The reference was CE v0.3.1, commit 459d1324ce0cb82b1a3aaede17dcba3e3be05b8e, research/modding/ATMOSPHERE.md and LIVE_REFLECTIONS.md in the existing ce-reference-280748 snapshot. CE records removal of its UV window experiment due to entire blocks switching on. Its sky rays and live probes informed the comparison. Unlimited retains screen-space reflections with outdoor fallback. No CE binary or game data was added.

- render_inspection and window_panes analyse eligible material masks as they stream in. Project the glass channel onto each axis and find cyclic frame centres. The draw stores a count and phase on each axis in material.zw. The simple Skate 1 glass flag uses the sign. Regular repeats get separate IDs, other eligible glass falls back to a UV module or an authored building floor count. IDs drive warm/cool emission, distance and footprint fading, and a continuous occupancy schedule lowest around 03:00. This is an estimate. Unnamed and proxy materials can stay dark, irregular tiles can still group rooms, and identical UVs can repeat patterns. These are emissive surfaces only.
- The 23:00 baseline cut strips through the Ecko Bank windows. A first compression-only detector grouped 3 x 3 windows. Decoding packed RGB565 and BGRA in addition to BC gives three independent rows and columns on sur_stone_window_10_ad_s. A 03:00 capture then exposed a broad warm glint due to the daytime specular multiplier on the moon. The final directional gain tapers on both sides of the horizon with a small moon highlight.
- Clear-sky screen-space shafts use the camera projection, solar elevation and scene depth and luminance. Contact occlusion now considers slope, depth differences and highlights. Reflection history uses nearest covered depth under MSAA and rejects more samples under camera rotation. Fade live reflections out at 78 m. Partial lamp shadows use blocker separation for softer edges. Keep lamp glow depth tested. No new weather modes or settings.

Validation used build-release.bat, the existing shared native-test-game, the game ISO, scratch save copies, SkateLighting and other compatible archives from Skate2New. See tooling/source-fork-build/appearance-finish/panes-session-files.txt and panes.py. Final release runtime/fit-panes-moon{ave,late,dawn,vanilla} completed 300 ticks each at F_DT_Downtown with Skate 2 physics at 23, 03, 07 and baked respectively. The moonmatrix run entered Matrix Plaza with Skate 3 physics at midnight and completed 716 ticks. Captures include downtown-compare.png and downtown-timing.png. The preceding build also ran the waterfront and DT09_JACK05. Pane spacing and sun projection passed focused extracted Rust tests. Naga checked both MSAA variants of the final and history shaders and lamp glow. The sun was outside the visible area of the inspected dawn shot. No full workspace suite, long streaming run or side-by-side execution of CE. Installed SHA-256 7AD10B9B42FF4ADA229C89627CE3ECBCFCEB3AE7BCA555A31777508177A47C4D as A:/Games/Skate2New/skate2-pc.exe with rollback skate2-pc.pre-panemoon.bak. No companion data changes.

## 2026-12-16 – Travel memory and live outdoor reflections

On Windows the PC client now uses Rust's system allocator. A gameplay memory log showed private commit rising from 7,364 to 20,848 MiB as city builds rose from 12 to 127, even as resident memory fell. Reproduced without Replay Editor. Changing the allocator substantially reduced the retained commit. This isolates an allocator-dependent symptom without proving that every allocation is released or excluding a separate replay issue. Other platforms keep mimalloc.

To repeat, use a scratch SKATE2_SAVE_ROOT and the installed companion archives (the obsolete No Pants mod was excluded). Use the release client with --live-skating --live-controls-demo main-menu-freeskate --live-completions 2180, SKATE2_DIAGNOSTIC_PHYSICS=Skate2, SKATE2_DIAGNOSTIC_MEMORY_MIB=1, SKATE2_DIAGNOSTIC_FREESKATE_SCREEN=3300 and Dynamic at 23. Set SKATE2_DIAGNOSTIC_TRAVEL_TICK to 1480;1700;1920;2140;2360;2580;2800;3020 and SKATE2_DIAGNOSTIC_TRAVEL to four copies of 1155.936,98.98,-373.109,0;261.48,-15.62,452.51,0 joined with semicolons. Compare private commit at matching city builds and upload counts in saves/unlimited-memory.log. The travel hook exercises the streaming path without navigating the menu by hand.

Evidence under tooling/source-fork-build/appearance-finish/runtime/fit-loop-* (local only), MiB private commit

- v3mem at 3440×1440 after six trips reached 6,490. finalmap at the same resolution reached 2,564 at the same 14 city builds, 39,798 mesh and 19,399 texture uploads. The new release ended at 2,579 after eight trips, with peak commit of 2,591.
- At eight trips the original multi run at 1080 pixels wide ended at 7,295. At 3440 pixels wide immediate purging with eager commit disabled ended at 7,244 and the v2 allocator trial ended at 6,271.
- longsys with the system heap before the graphics changes finished 22 trips at 2,717, peak 2,735, with 30 city builds, 127,670 mesh and 60,703 texture uploads. Some gradual growth remains. These short runs do not cover a multi-hour 48 GB session.

Dynamic takes inspiration from CE 459d1324 research/modding/LIVE_REFLECTIONS.md. Unlimited draws one 256-square cube face per frame from streamed opaque meshes with diffuse bindings. Camera and location cuts clear stale faces. Screen-space hits still take priority and missing, very close or distant geometry fades back to the authored environment and procedural sky. This is a camera-centred approximation with simplified sunlight. Moving actors, glass and individual local lights are not captured in the cube. SKATE2_TRACE_CITY_PROBE=1 traces face numbers, resets and draw counts.

The final pass meters 128 samples on the GPU. It adjusts the gain between 0.88 and 1.24 and responds faster to bright scenes. Adaptation operates in display space. Dynamic also weights short-range bounced colour by surface facing, softens shadow footprint edges, changes horizon scattering and extends the window-light fade to 365 metres. Vanilla bypasses the Dynamic grade and captures.

The combined build completed 300 ticks each at F_DT_Downtown with Skate 2 physics at noon, 23 and Vanilla (finalday, finalnight and finalvanilla). The daytime trace recorded all six faces with nonzero draws. The timefinal run with Skate 3 physics travelled from Mini Mega to Skate 1 and back with two landings and 900 completed ticks. It peaked at 2,926 MiB and ended at 2,780. In finalcarv the linked Skate 3 teleport to The Carvatron succeeded at tick 1480, peak 2,740 and final 2,568 MiB. Captures were inspected at 3440×1440. The focused pane spacing test and Naga validation of both final-pass and history depth variants, probe, meter and lamp glow passed. No dedicated tunnel transition, unlimited FPS comparison, full workspace test suite or long replay soak.

Installed executable SHA-256 E412FF98BC45796D745788AC0E844BECAAE06E7C21788E6AAEEE6C76DCC7BD76 with rollback skate2-pc.pre-cityeye.bak. No companion data changes.

## 2026-12-16 Dynamic reflections, windows and adaptation

PC-only extension to Dynamic. Vanilla retains the original material, exposure and reflection branches. The rolling six-face capture now stores linear RGB and radial distance in RGBA16Float. It draws active vehicle palettes with paint and visible LivingWorld pedestrian meshes using the current animated palette. The capture shares the streetlight shadow atlas and local light bins after the street pass. A range-based reprojection rejects hits behind the receiver and large lateral errors. Uncovered directions use the solar sky and ground colours. Vehicle diffuse lighting follows the same city irradiance function as the world.

This is an approximation. The cube still refreshes one face per frame, uses simplified opaque materials and has no recursive reflections. Motion can lag across faces. The new sky fallback removes the old daylight environment cube on these paths. This does not remove lighting painted into individual textures. Window masks still come from detected pane materials. UV derivatives locate room centres for stable variation across repeated buildings, parallax and filtered shades.

The GPU meter uses 512 samples, a centre-weighted geometric mean and a separate bright-area measurement. It adapts in log gain, resets after time skips, and caps gain at about 0.81 to 1.38. Two quarter-resolution RGBA16Float buffers extract and blur highlights before display grading. Glare uses an approximate inverse shoulder on the resolved scene. The main scene and output remain SDR. The build does not enable HDR10, OS colour space changes or weather.

Release verification with scratch saves, custom archives, 3440×1440, Vulkan and 4× MSAA

- The focused dynamic_meter GPU test passed. The shadow target measured 1.376 and the sky target 0.807. Over 50 ms the gain changed to 1.186 toward sky and 0.826 toward shade. A four-pixel highlight did not change shadow gain. Both standalone final-pass and adaptation shaders passed Naga.
- Skate 2 physics at F_DT_Downtown, 375 ticks each at Dynamic noon, 23 and 03 and Vanilla. Inspected all four captures. Zero probe captures in Vanilla. Downtown fixtures fell from 96 at 23 to zero at noon. In a fixed tower crop (625..1150,15..440, stride 2), samples with mean RGB above 97 fell from 1623 at 23 to 1002 at 03. This measures brightness, not room count.
- The Dynamic 22 street route at m_2c_03_goto_find_pool_locator completed 1640 ticks. Of 1558 traced faces, 161 included both vehicle and pedestrian draws. The lamp trace reached six lenses. These are submission counts, not a pixel-level comparison of reflected silhouettes.
- The 1920-tick main-menu-freeskate run with Skate 3 physics reached S1_BAM at Matrix Plaza via Time Travel. The final capture and log show the new location at night with 27 fixtures. The earlier idle-only Waterfront run remained in Skate 2. No return trip, full workspace suite, uncapped performance comparison or long soak for this revision.

Installed executable SHA-256 9BFD5EFC73A51C687DCBEFD8AC99E4474A46D0A23A4287B18D70EB89E803FEEA with rollback skate2-pc.pre-prism.bak. No companion updates.

## Dynamic glare and reflection restart

The highlight filter now combines the tight binomial core with a
wider normalized skirt. It reuses the two quarter-resolution buffers.
The final composite suppresses glare over already bright pixels and
allows more spill into adjacent dark pixels. There is no change to
the display colour space. Gameplay remains SDR and weather stays off.

At startup, after location or time discontinuities, and after a large
camera jump, the local reflection probe previously cleared six faces
and drew just one. It now captures all six before the main draw. A
576-byte staging buffer supplies distinct camera transforms between
passes. The steady-state update is still one face per frame. Resets
cost five extra face draws and moving reflections can still lag.
The city probe still approximates materials and uses the resident
map geometry at the moment of capture.

The standalone Vulkan tests use the production shader. The exposure
meter distinguished shade from open sky, preserved shade gain with a
four-pixel highlight and adapted faster into sun than back into shade.
A second probe used a 127 by 127 scene with a single four-pixel-square
lamp. Light reached four quarter-resolution texels to either side,
the central intensity stayed higher and the far edge stayed black.

On the release build at Waterfront, the Dynamic noon run completed 410
ticks and the 23:00 run completed 340. A diagnostic teleport at frame 145
in the latter moved the skater on foot. The probe trace contained two
full restart sets at noon and three at night, always faces 0 through 5.
Across the 160-tick Vanilla control there were no probe captures. Checked
the final captures. This verifies draw submission and the resulting scene,
not a pixel-perfect comparison of each reflected object or a frame-time
benchmark.
