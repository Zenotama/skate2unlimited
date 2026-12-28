# PC clothing, replay and outdoor lighting

These are changes to the Unlimited fork. Build the PC client with build-release.bat. The new shaders are embedded in the executable. Existing wardrobe assets remain in skate2_beta_wardrobe.big. The weather front and outdoor shadow path work without an additional archive.

## Clothing

Supported male bottoms now use a common skinning curve in bind space. The fitted vertex height determines pelvis, upper leg, twist, and shin influences. Moving the belt down no longer moves the hip joint down with it. The same shader functions feed the visible garment and its shadow. Fitted and loose denim have separate fold strengths. The short hems travel toward the calf and use a clearance envelope measured against the knee-high sock. This is an approximation of the leg surface, with no iterative cloth simulation.

At minimum waist, the four-column diagnostic navigated to catalog indexes 9, 10 and 22, counting None as zero. Captures cover Denim Pirate, Pirate and plaid shorts. Rotating the first version of the shorts showed the socks protruding at the back. The revised opening cleared both socks at the same angle. The animation check used a hippie jump. Other body shapes, trick poses and clothing combinations still warrant playtesting.

## Broken boards

The recorder stores the local board split position, axle poses and rotations. Playback uses the same time sample as the recorded skater. Shard transforms no longer overwrite the board finish parameters. The colour pass and both cascades use the same cut and piece transforms. The separate board occlusion pass now projects two shorter contact boxes.

New archives begin with SK2PCR05. The reader accepts versions 1 through 4 as intact, since these files have no shard poses. Earlier clients cannot read new archives. The break test harness exercised contact and shock thresholds, separation, reset, interpolated poses, malformed data, round trips of the deck fields and contact box extents for four split positions. The scripted bail did not produce a qualifying impact. Review a fresh qualifying break in the replay UI before claiming end-to-end visual confirmation.

## Lighting Settings (15 December 2026)

Open Mods > Graphics & Lighting > Lighting Settings. Time of Day selects Vanilla (original baked lighting) or Dynamic. Dynamic shows Timescale with 6x, 12x, 24x, 60x and PC Clock. Scaled modes expose Start Hour and retain the current phase on a speed change. PC Clock follows the computer's local time. In skate2-world-clock.txt the first field keeps the old codes (0 Vanilla, 1 local time, 2 legacy Fixed, 3 through 6 accelerated), the second is the start hour and the third remembers the speed while disabled. Fixed upgrades to Dynamic at 6x with its saved hour. Weather is locked to Vanilla in normal play, including when loading older saves with seasonal presets.

Only Vanilla shows the PostFX switch and the detailed controls provided by SkateLighting.big. Dynamic suppresses the legacy pass and pack overrides, including custom sky and sun choices. Returning to Vanilla restores the saved preferences. Scripted cinematic transitions remain available. The [Advanced Graphics controls](unlimited-hdr.md) for sky interpolation, bloom quality and sharpening work in both modes.

The clock drives the sky, sun, moon, world shadow depth map and character shadow cascades. Dynamic uses sky fill and directional lighting in place of baked irradiance for world materials and actor lighting, including vehicles. Geometry without a usable normal takes a face normal. World materials include foliage, buildings, roads, terrain, water, decals and imported scenery. Painted shading in base textures remains. Building glass, reflective materials and vehicle paint preserve cubemap detail while relighting sky-facing reflections by time of day. The probe cannot show moving objects. The shadow depth map covers a local region and fades at its edge. There is no real-time indirect bounce solver.

Dynamic maintains independent budgets of 96 fixed lights, 14 pairs of headlights and four guard lights. A 24 by 24 grid of 16 m cells indexes the 128 sources. Nearby traffic no longer removes streetlights. Fixtures fade towards the 170 m boundary, or the 97th fixture if the local budget fills earlier. Streaming still limits available geometry. The light sources come from glare cards, clustered bulbs and overhead lamp housings on named street and intersection masts. Warm pools reach up to 18 m. Headlamps use two separate 23 m cones. Positions are estimated once per model and LOD from front-facing chassis triangles, lens materials and the diffuse texture, in the reference frame of the wheel bones. Both the visible sources and the cones follow this frame. Housing fits on unusual or modified cars can be approximate. The camera depth test hides the glow behind geometry. Local lights have no individual shadow maps and can spill through walls.

Surface gloss and specular weight affect the highlights on vehicles, buildings and terrain. The window mask now follows the environment reflection channel on base materials. Procedural window occupancy still approximates lit rooms. Background traffic and foot traffic thin out at night. Forced spawns keep their original limits.

### Shadow and atmosphere study

The reference points were [The Fall of Windy City II](https://www.nexusmods.com/watchdogs/mods/552), [Watch Dogs reflections](https://www.nvidia.com/en-us/geforce/news/watch-dogs-graphics-performance-and-tweaking-guide/) and [CD Projekt Red on Night City illumination](https://www.nvidia.com/en-us/geforce/news/cyberpunk-2077-ray-tracing-overdrive-mode-interview/). The port has its own shader implementations. A blocker search estimates the gap between occluder and receiver in the orthographic city shadow map. Near contact the filter retains a small footprint. Farther away, eight filtered disk samples soften the edge up to a 3.5 texel radius. This applies to the city light projection on world surfaces and vehicles. Character cascade filtering stays separate. Altitude-dependent extinction integrates air density between the eye and each surface with a stable horizontal limit. This approximates atmospheric scattering without a separate volume of local fog.

### Dynamic image quality

Matched noon views showed the ungraded brightness lift (1.22 × 1.15 × 1.10) clipping road paint and a lack of shading in side streets. Dynamic cancels the lift before the final blit. The original Display Brightness, fisheye and HUD still work. The environment material shader compresses linear highlights before storage, preserving RGB ratios. The final pass reuses the PostFX colour matrix builder with independent sun-driven values. It rolls off peaks after spatial resolve. Original display-space LUTs, exposure history, sky presets and bloom settings stay in Vanilla. The swapchain and capture path are still SDR. HDR output needs a higher precision scene and presentation path, monitor colour-space selection, separate HUD reference white and capture conversion.

The sky fill now depends on surface orientation with a ground-facing reflected component. Haze follows distance and solar angle. The final pass reconstructs positions using the per-eye projection, chooses continuous neighbours at silhouettes and samples twelve directions for short-range contact occlusion and colour transfer. This adds depth reads and can miss light from outside the view. It does not trace light through the entire map.

Verification uses isolated saves and the active Skate2New archives. The clock and settings checks cover old saves, all five timescales, local time, and switching with and without SkateLighting. The GPU material test checks road and wall receivers, rejection behind the car and daylight shutoff. Live checks compare the same downtown view with and without local lights, watch traffic at night, and exercise the settings pages from the main menu. These are spot checks, not an exhaustive survey of the city.

### Matched capture notes

The 15 December release was exercised on an RTX 3060 (Vulkan, 3440 × 1440 captures after the initial 1680 × 720 window resize, 4× MSAA) with the 17 active archives. For the last four complete profiling windows of the stationary intersection test, the median of the reported p95 redraw times was 3.84 ms for Vanilla and 6.05 ms for Dynamic at noon. These brief samples include host and draw time. They are short diagnostics at a single intersection. A 6-pixel grid over the lower-left road (8–43.7% of width and 65–98% of height) had 12.6% of samples with a channel at 253/255 or higher before the grading pass and 0% after. Lighting direction differs between the stock scene and dynamic noon.

With local lights enabled at DT09_JACK06 at 22:00, the pavement patch (60–85% of width and 63–87% of height) averaged 105.4 versus 42.6 with them disabled, using Rec. 709 weights on display bytes. Direct GPU tests separately checked a headlight facing a road and a vertical receiver, the space behind the car and the noon cutoff. The world tests do not cover every fixture, car or camera.

### Clear skies and Weather

The Weather row stays at Vanilla in normal play. The cloud layer belongs to Weather and is disabled, including shadow and reflection sampling. Dynamic uses a clear sky with horizon scattering, sunrise, sunset, sun, moon and stars. It ignores the cloud pattern in the original sky textures. Vanilla lighting retains the original textures. The clear renderer binds a single empty texel in place of the cloud volume and skips noise generation and marching.

For future weather work, the diagnostic path can generate a periodic 128 by 32 by 128 RG8 field and march a layer 340 to 495 metres high. Sixteen samples model the sky and four estimate key light transmission. Weather cover controls the blend. The test with zero weather cover changes the sky texture and simulation time at four sun angles and checks that the output stays identical. A separate GPU test exercises moving cloud shadows with cover set to one.

### Dynamic release checks, 15 December 2026

The stripped Windows release with SHA-256 4BB537AA61133A975407E14F24E044ED62897B6B4225D0999AFC38865D364FF9 and the live-test binary matched byte for byte. The test directory used 17 enabled companion archives, scratch saves and the existing game image. Captures used the RTX 3060, 3440 by 1440 and 4x MSAA. The ten focused checks cover the GPU material functions, shadow radius and height integral, cloud seams and motion, the clear sky bypass, fixture grouping, budget isolation, the last light slot, lens response and forward beam reach. No full workspace test or representative frame-time benchmark was performed.

The 22:00 traffic case completed 2,450 ticks. After camera settling, the intersection retained 62 fixtures as cars entered and left. An earlier run there retained 50 before identifying the overhead lamps in the traffic-pole material. The final capture shows the warm pool on the crosswalk and the red car in capture 017 of the earlier cloud-enabled build shows a lit lens. This is a side view and does not establish exact alignment for every car. At the two Matrix Plaza locations, the Skate 1 import used predominantly Default surfaces and detected nearby fixtures that were missing before mast detection. The Skate 2 scene used predominantly Base surfaces and reached the 96 fixture budget. These are different layouts and materials, not a controlled photometric comparison. The imported plaza has much darker building faces. The new path does not reconstruct missing window masks or add local-light ray tracing.

## Verification on 14 December 2026

The staged release used the standard Windows release builder. The reusable test folder carried 17 archives from Skate2New including SkateLighting.big and the wardrobe. All runs used scratch saves. The retired No Pants archive was excluded. No archive edits are required.

The Waterfront captures used the same idle camera. At 08:00 the last profile sample reported 1,228 world shadow islands. At 16:00 it reported 2,002. The visible skater shadow and building shading changed direction. Separate checks covered Vanilla clock, noon, twilight, night, Dynamic, Snow and Rain. The alternate pack test selected sky 2 and world lighting 1.

At m_2c_03_goto_find_pool_locator the fixture diagnostic reported two active lamps at 22:00 and zero at 09:00. A 2,450-tick run at 19:00 with rain and the alternate lighting settings reached two vehicle light sources alongside two fixtures. The profile reached full vehicle opacity. No guard light was present there. These counts confirm source selection. They do not assess the aim of every beam or lighting at every intersection. Use SKATE2_DIAGNOSTIC_CITY_LIGHTS=1 to log count changes.

Naga validation covered the character, fitted shadow, sky, terrain, building, simple, transparent and base environment programs. A two-hour numeric sweep of the weather function reached all five phases with continuous rain and cloud values. In-game tests sampled individual weather and clock combinations.

### Individual streetlight shadows, 15 December 2026

The clear-sky executable installed in Skate2New still matches 4BB537AA61133A975407E14F24E044ED62897B6B4225D0999AFC38865D364FF9. The separate staged Windows release with SHA-256 BADE2F14B9FBBCC2608B359A246E4019EB36896CAF770B2E123CD6BB37AEC7A2 adds local shadows to Dynamic. It needs no new archive.

Each of the eight nearest active street fixtures can render a 512 by 512 downward projection. The perspective depth atlas receives nearby world islands, moving objects and skinned casters, including fitted meshes. The material shader filters nine depth comparisons inside the fixture's tile and attenuates that fixture's illumination. Its lens and the other lights remain independent. The fade ends at the ninth fixture or 48 metres, whichever is closer. Headlights retain their previous lighting. The projection covers the main downward cone. Side spill beyond it remains unshadowed.

The 13 focused checks passed, including a two-source GPU occlusion test, a depth projection check and a budget handoff check. Naga validated the shader variants. The live executable matched the staged hash in the test directory with 17 enabled archives, scratch saves, RTX 3060, 3440 by 1440 and 4x MSAA. All 12 runs exited successfully. Two idle runs requested diagnostic travel that only operates in frontend demos. Movement evidence comes from separate coast-skate runs.

For comparison set SKATE2_DIAGNOSTIC_CITY_LIGHTS=1 and toggle SKATE2_DIAGNOSTIC_LAMP_SHADOWS=off between launches. At 22:00 the DT09_JACK06 view showed separate shadows across the pavement and the m_2c_03_goto_find_pool_locator view showed a short board shadow under a mast. On the moving crosswalk run the active count dropped from eight to four. At noon it was zero. Vanilla also completed. The median dynamic shadow recording CPU time after the first third of the short stationary runs went from 0.025 to 0.348 ms Downtown and from 0.028 to 0.392 ms at the intersection. The runs were capped at 60 fps and lacked GPU timings. The test directory's original wardrobe was restored.
