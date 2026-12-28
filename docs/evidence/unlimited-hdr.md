# Vanilla and Remastered lighting on Windows HDR displays

Unlimited presentation enhancement, independent of the original console reference.

## Independent switches in Mods

**Graphics & Lighting** opens the **Graphics Mod** switch. It selects Remastered lighting and exposes Advanced Graphics
and Lighting Settings. Switching it off restores Vanilla, locks those
pages and returns control to the player's saved PostFX choice. Remastered
suppresses the Vanilla PostFX stack. The renderer rebuilds at the switch.
Time selects the hour. Static holds it, Dynamic starts there and runs at
the chosen Timescale, and PC Clock follows the computer's time.

**Graphics Improvements** has its own switch, initially off. View Distance,
Shadow Distance, Sun Shadows, Anisotropy, Color Mipmaps and Bloom Quality
work independently in either lighting mode. With Improvements off these
controls return to fixed defaults, even when Graphics Mod is on.

**HDR Settings** has its own HDR Output switch. Auto uses the display's HDR
capability, and Off uses SDR. Calibration, HDR Composite, HUD Blend and
Screenshots follow this switch. Existing calibration files remain valid.

Left and right select a preset. Press A to apply, or move away to cancel.
Presets preserve both independent groups. X on a graphics control resets
its own group in `skate2-graphics.txt`. World Detail, View Distance and
Atmosphere update live. City changes complete with a background build.
Changes to resource formats, shadow maps and reflection sizes take effect
at the next renderer rebuild or launch. Applying a preset rebuilds them.
See [the switch and preset checks](unlimited-overhaul.md).

## Earlier rendering work

The following measurements and menu labels describe earlier builds.
Changing the sampling grid rebuilds the outdoor targets,
and changing the live values invalidates temporal history.

| Control | Default | Choices and scope |
| --- | --- | --- |
| Sun Shadows | 1024 | 512, 1024, 2048 or 4096 pixels per cascade and for the world map |
| Lamp Shadows | 512 | 512, 1024 or 2048 pixels per tile for active shadow-casting streetlights |
| Shadow Distance | 1.5x | Original, 1.5x, 2x or 3x for the city shadow map, outer cascade, caster range and lamp selection |
| Linear Textures | On | Use sRGB decoding before filtering surface colour textures |
| Anisotropy | 16x | 1x, 4x, 8x or 16x for supported surface samplers |
| Color Mipmaps | Generate Missing | Original or Generate Missing for eligible single-level colour textures |
| HDR Composite | FP16 | Standard or FP16 when an HDR display is active |
| HDR Screenshots | Off | Off or PFM alongside normal live screenshots on HDR |
| HDR HUD Blend | Original | Original for authored opacity, Translucent for linear-light UI blending |
| Linear Materials | On | Direct linear albedo and decoded baked-light filtering, or the original gamma-2 response |
| Dithering | On | Subtle screen-stable noise before SDR quantization and in the FP16 HDR scene |
| Ambient Occlusion | GTAO Medium | Off, GTAO Low, GTAO Medium or GTAO High |
| Contact Shadows | Medium | Off, Low, Medium or High |
| Screen Reflections | 720p | Off, 360p, 720p or 1080p |
| Local Probes | 256 | Off, 128, 256 or 512 pixels per cube face |
| Wet Reflections | Medium | Off, Low, Medium or High |
| Linear Skies | On | Off or On for the stock sky textures and Dynamic sky palette |
| Bloom Quality | Enhanced | Original, Enhanced or High |
| Sharpening | Off | Off, Low, Medium or High before the HUD |
| Temporal AA | Off | Off, Balanced or High alongside the separate MSAA setting |
| View Distance | Far | Original, Extended, Far or Ultra for visual streaming, culling and skyline detail |
| Baked Detail (Dynamic) | Normal | Off, Subtle, Normal or Strong modulation of diffuse ambient light |
| Volumetric Fog | Medium | Off, Low, Medium, High or Original for legacy map fog |
| Fog Density | Normal | Thin, Normal, Thick or Heavy for the volumetric layer |
| Sun Shafts | Medium | Off, Low, Medium or High |
| Aerial Perspective | Low | Off, Low, Medium or High |
| Mist Detail | Low | Off, Low, Medium or High variation in air density |
| Lamp Mist (Dynamic) | Medium | Off, Low, Medium or High scattering under shadowed streetlights |

Older files with 8, 9, 13, 16, 19, 23, 24 or 27 fields keep their choices.
The previous 1.5x, 2x and 3x view selections map to Extended, Far and
Ultra. Baked Detail is appended to the file and defaults to Normal.

### Outdoor atmosphere and temporal AA

Both lighting modes share the main outdoor camera pass in `outdoor.rs` and
`outdoor.wgsl`. Fog and shafts march a view ray up to the nearest surface
or 180 metres. Each sample checks the world shadow map for sunlight.
The higher of the two settings sets their shared cost. Low, Medium and
High take 8, 16 and 28 steps at 1/6, 1/4 and 1/3 of each scene dimension.
Quality changes volume sampling. Low, Medium and High use one, two
and three world-space mist bands even if shafts require a finer grid.
Fog Density sets the extinction independently.
A depth-aware filter upsamples the result. Aerial Perspective adds a
separate distance tint beyond 25 metres. Dynamic uses its clock to dim
scattering and suppress direct sunlight at night. The new pass replaces
the old screen-space shafts in the main view.

Beyond the sampled interval, the shader integrates the exponential height
layer analytically with a smooth distance tail approaching 1650 effective
metres beyond the march. A cleared depth sample
uses the whole column. This keeps haze on the horizon across the boundary
between the sky and distant buildings, including imported Skate 1 geometry.
Upward rays exit the layer quickly. The effect fades in from 2 to 12 metres.
Legacy Vanilla PostFX density and distance affect Original only. A saved
zero density there leaves the volumetric pass and aerial perspective intact.
Dynamic uses its own clock. Original restores per-material fog including
the separate Skate 1 horizontal-distance formula. Off suppresses both types
of map fog. Aerial Perspective, Sun Shafts and explicit weather still have
independent controls. Set the first two to Off with Original for the native
fog comparison.

Fog Density changes the optical depth of the near and far layers by
0.23x, 0.82x, 1.65x or 2.6x. Mist Detail varies the near layer with position
in the world. The pattern is fixed so rotating the camera or scrubbing a
replay does not move it. Longer integration steps suppress its finest
detail. Near depth edges the upsampler limits the influence of sky samples.
Where none of the four samples matches, an analytic estimate fills the gap.

Dynamic can scatter warm light in the air below active streetlights. The
renderer intersects the view ray with each selected fixture's local volume
and integrates up to the first opaque surface. Six samples per intersection
(twelve on High) use that fixture's own shadow atlas tile and fade. These
are the same lights that cast pavement shadows, subject to the same budget.
The approximation excludes headlights, transparent occluders and individual
light sources outside the tile budget. Vanilla keeps its own light sources.
Volumetric Fog set to Original or Off disables all three mist controls.

The atmosphere is applied before the material tone curve. Optional temporal
AA accumulates the resulting linear RGB before grading, bloom, lens effects
and the HUD. Each pixel keeps its current material alpha. The eight-phase
projection offset stays below half a pixel per axis. Balanced bounds history
against four neighbours plus the current pixel. High includes diagonal
neighbours and clamps by local variance. Both reject inconsistent depth,
camera cuts, map and lighting changes, long gaps and changes of render size
or MSAA. The two FP16 history targets cost about 32 MiB at 1080p or
127 MiB at 4K. Off avoids both allocations.

The renderer has camera motion but no per-object motion vectors. Character
stencil pixels skip accumulation and store negative history depth. Moving
transparent surfaces can still blur, and characters benefit from MSAA.
Menus without an outdoor view, movies, stereo and picture-in-picture
bypass this pass. The next main view starts fresh.

### Sky, bloom and lens detail

The legacy PostFX switch and the SkateLighting preset pages belong to
Vanilla. Display Settings lists PostFX first and shows a Vanilla-only notice
when Remastered is active. The choice survives
a mode change. A paused map checks the active clock before binding alternate
sky textures. Scripted effects can still require a cinematic pass. That pass
discards cached Vanilla presets and any pending preset LUT blend in Dynamic.
HDR output retains its calibration in either mode.

Linear Skies decodes the native gamma-2 gradient and solar colours per
texel before interpolation in and between mip levels. Longitude wraps,
latitude clamps, and the solar lookup clamps at both ends. The signed
detail texture, solar alpha and authored tint operations retain their native
meaning. Dynamic decodes palette colours before interpolating the horizon,
time of day and cloud lighting. It composites cloud transmittance and
scattered light in linear RGB. Switching Linear Skies off restores the
previous colour interpolation independently of Linear Materials.

Vanilla PostFX normally extracts bloom on a 288 by 160 grid. Original
keeps four taps per cell. Enhanced samples 4 by 4 and High samples 8 by 8,
applying the brightness threshold per tap before averaging. All three use
the original four taps for meter alpha. With Vanilla PostFX off there is
no legacy bloom pass. Dynamic already extracts every scene pixel in a
4 by 4 cell. Its quality control instead increases sampling density across
the same outer glow radius from 5 by 5 to 7 by 7 or 13 by 13. Weights
are normalized and the meter is independent. No extra targets are needed.

Sharpening follows the lens edge filter or supersample resolve. Four
neighbours drive a single RGB gain capped at 12 percent in either direction
and reduced near strong edges. It preserves the highlight channel and
runs before lens grain and flat artwork.

### Reflections in Vanilla and Dynamic

Screen Reflections controls the main outdoor camera's previous-frame
RGBA16F texture. The fixed grids use normalized image coordinates, including
on ultrawide monitors. The 640×360, 1280×720 and 1920×1080 modes cost about
1.8, 7.0 and 15.8 MiB. The trace takes up to 13, 19 or 25 steps, then 3,
4 or 5 refinements. Larger grids gather four extra colour taps when
reducing the scene, rejecting taps across a depth break. Reprojection
uses the previous camera and rejects large moves, sudden turns, bad depth
matches and screen edges. Mode changes, map transitions, time jumps and
MSAA changes invalidate history. The screen pass records no HUD.

Local Probes controls a six-face FP16 capture of nearby resident geometry
and traffic. One face updates per frame, with a full refresh at startup
or after a discontinuity. At 256 and 512 pixels, a second range estimate
corrects local parallax when the samples agree. Vanilla uses the map light
direction and blends towards its original environment. Dynamic retains
the moving sun, sky, moon and lamps. Probe materials approximate the
main view. An offscreen moving object may lag by several frames. A 512
cube uses about 12 MiB plus a 1 MiB depth target. Each disabled source
keeps a one-texel binding and skips its capture.

Wet Reflections adds a thin film outside standing water, using supported
ground heights, reconstructed slope and world-space texture variation.
It also controls reflection tracing in puddles. Low, Medium and High
test up to 8, 12 and 16 points along each reflected ray in the current
pre-weather view. Screen Reflections Off skips these rays too. Missing
hits fall back to the local probe, environment and sky. Wet Reflections
Off retains existing pools, refraction, ripples and sky response. The
film cannot cover missing rain terrain. It fades at 38 metres. Neither
the hydrology simulation nor skating physics uses the graphics settings.

### Ground lighting in Vanilla and Dynamic

The world camera supplies the projection and directional light used by
the map, including the rotating sun or moon. After MSAA resolve, before
weather, tone mapping, bloom and UI, the renderer measures nearby occlusion
and visibility along that light. Indoor maps keep ambient occlusion with
no outdoor directional rays. The wardrobe studio and invalid projections
skip these passes. The old Dynamic-only lens approximation is retired.

GTAO reconstructs a view-space normal from the nearer depth derivatives.
It scans both sides of each slice and integrates the lost cosine-weighted
arc relative to the unoccluded surface. Low, Medium and High use 2, 3 and
5 slices with 3, 4 and 6 samples per side. Contact Shadows traces 5, 9 or
16 steps up to about 31 cm. Both use the closest covered MSAA sample,
reject disconnected depth layers and fade between 25 and 55 metres.

A half-width, half-height RG16F texture stores linear depth and light loss
(about 7.9 MiB at 4K). A depth-weighted 3×3 filter reconstructs coverage
at scene resolution. Multiplicative blending leaves bloom alpha untouched.
With 2x or 4x MSAA, one full-resolution R32F target stores the nearest
visible depth in metres for reuse by the horizon, contact and upsampling
passes (31.6 MiB at 3840×2160). It is overwritten for each view and
recreated with the scene targets on resize. Single-sample rendering still
reads the source depth directly. With both options off the renderer skips
all of these passes and allocations. Only visible geometry
can occlude. Very thin details can disappear at the screen edge or between
samples. The pass approximates indirect and directional visibility on
combined colour, so it can also darken emissions or translucent surfaces.
It has no temporal feedback across cuts, eyes or map changes.

The near cascade retains its footprint. Translation snaps to the configured
texel grid. Dynamic caster edges tighten near contact and soften with blocker
height. The streetlight filter works in tile-local coordinates and clamps
each tap to its own tile. These settings do not add Dynamic lamps to Vanilla
or replace the original shadow geometry for vegetation and fences. Larger
maps cost memory and GPU time. Original uses eight lamp tiles, 1.5x uses
twelve and 2x or 3x uses sixteen. Sixteen 2048 tiles contain about 67.1
million texels before other targets. The fixed city shadow projection
now scales alongside the outer cascade. The outer moving-caster cascade fades
through its final tenth to avoid a hard cutoff, and receivers outside both
cascades return full visibility. The two Skate 1 material fades
at 25 to 35 metres also use the selected range. Spreading the same shadow
resolution over a larger area softens small details.

View Distance scales the minimum culling distance and divides the projected
area threshold by the squared scale. The original occluders and view
frustum remain active. The renderer retains all required presentation and
texture collections first. The PC presentation and texture owners extend
the original selection independently. Extended, Far and Ultra add at most
4/8/14 presentation and 6/10/16 texture collections within 400/600/900 m
search boxes. Each list has a ceiling of 32 or 64 for Skate 3 records.
The search orders extra tiles by horizontal distance on a 100 m focus
grid. Rotating the camera leaves residency unchanged.
Merged worlds retain their original membership. Skate 1 uses its separate
200 m grid with a low ring to 600 or 800 m. Far and Ultra can promote
three or six matching low tiles to original high assets. Stock sky and
distant proxy geometry stay available outside the detailed areas.

The remaining proxy surfaces have no separate glass mask or lightmap.
The extended tiers add filtered facade shading. Dynamic adds night
windows on distant vertical proxy faces at all tiers. Filtered occupied
area approaches the mean at subpixel scales. Diagonal walls blend world
projections. This procedural approximation cannot match each individual
window in the authored building when the streaming level changes.
It cannot restore missing silhouettes, individual street objects or
architectural interiors. Larger visual sets cost memory and can take
longer to arrive after travel. The simulation focus remains unchanged.

The texture table for a PC map build grows to the inventory of proxy,
presentation and high-detail texture registrations when this exceeds the
original 5120 slots. It is discarded with the generation. The reference
constructor retains the stock limit and high/low pairing rules.

### Night visibility

Dynamic blends unresolved glass into an estimate of average room light
instead of discarding the building's lighting when individual windows
become smaller than a pixel. The maximum fade distances at Original and
Ultra are 560 and 1400 m for glass, 1950 and 4100 m for proxy facades,
350 and 1050 m for streetlight lenses and 92 and 276 m for headlights.
These are upper bounds. Visibility also requires geometry or an available
source, an unobstructed view and sufficient atmospheric transmission.

Up to 384 additional streetlight lenses share the depth-tested glow pass.
A lens contributes only the fraction missing from the local fixture list.
The additional sources use 6144 bytes after the mark data in the camera
buffer. They do not add shadow tiles, illuminate nearby ground or extend
the simulation range of traffic. Beyond streamed districts, proxy windows
approximate occupied buildings without inventing streetlamp positions.

### Dynamic lighting and authored detail

Vanilla samples packed intensity and chromaticity in Skate 2, channel
maps in Skate 1 and RGB irradiance in Skate 3. Dynamic previously
discarded these inputs on relit surfaces. Baked Detail derives a bounded
ambient visibility and colour tint from them on supported world materials.
The direct sun, specular response, streetlights and emissions use the
live lighting path. The original bake includes a fixed sun so this is a
heuristic for indirect light and may retain hints of daytime contrast.
Off keeps the previous fully relit response. The fixed sky, static sun,
map fog and PostFX overrides remain Vanilla choices to avoid applying
a second time of day or haze on top of the moving one.

Character and environment surface colours use separate views from masks,
normal maps and lighting data. Linear Materials uses the filtered
albedo directly for the world, decals, characters, vehicles, particles and
water. With Linear Textures off, sRGB decoding follows interpolation.
Packed Skate 2 lightmaps select the channel and square the texels before
interpolating light, including between mip levels. The Dynamic replacement
uses its own irradiance. The crowd atlas now retains FP16 RGB and alpha.
Authored mip chains are retained.
For eligible surfaces with no mipmaps and longest side 16 through 1024,
the GPU builds an sRGB chain on demand and caches it with its source.
Render targets, UI and data masks keep their sampling. Sky gradients use Linear Skies.
Vehicle cubes and particles retain their authored levels. Seasonal colour
classification, imported palette lookups and authored tint masks keep
their original domains. Missing mip generation and linear sampling can
be switched independently.

Advanced Graphics and Gore Settings show a window of up to seven selectors.
The title gives the visible range. Moving the highlight through either end
of the full list wraps with the original controller behaviour.

The default HDR HUD mode composites flat artwork at its original display
opacity below paper white. This keeps faint atlas texels around text and
glowing icons from turning into bright rectangles. The uncovered scene
retains its share of above-white light. Translucent restores linear-light
blending for a lighter appearance on dark UI panels. Both modes clamp
artwork tints and keep opaque UI white at calibrated paper white. SDR
continues to use linear blending.

FP16 uses a separate premultiplied HUD layer (about 63.3 MiB at 3840×2160).
The HDR pass scales the scene by its brightest channel before adding UI at
paper white. Movies, picture-in-picture, legacy FPS digits, export and
frames without a final lens pass retain the compatible path. The optional
`.hdr.pfm` file holds the HDR display signal before panel processing, as
bottom-up little-endian RGB float32 in scRGB units (1.0 = 80 nits). Allow
about 95 MiB per 4K image. Standard screenshots and replay exports stay SDR.

When MSAA is active, environment shaders interpolate surface attributes
inside the covered portion of the triangle. The lens uses nearest covered
depth for occlusion, fog and focus. Cinematic character masking averages
stencil coverage across the samples.

### Top of the E and graphics page validation

The first measurements below used the streaming and atmosphere build
before the extended night pass and texture table change.

- The original BAM location table supplied `dway_location_top_of_the_e`.
  Use the same spawn with an off-board camera facing 0.05 radians at
  frame 55. At frame 175 the position and camera matched across runs
  to within a centimetre. On the first implementation the turn trace
  exposed a reversed forward vector. The corrected release selected +Z
  as the skater looked toward increasing Z.
- RTX 3060, Vulkan, 1440×810, 4× MSAA, noon Dynamic, shafts, aerial
  perspective and fog disabled for the detail comparison. Original loaded
  14 presentation and 2 texture collections. Ultra loaded 28 and 18.
  The furthest selected presentation centre was 859 m in the final view.
  The apartment fronts and roofs changed visibly. The HUD memory readings
  were 2520 and 3658 MiB respectively. The previous 3x build selected 16
  and 10 at this location. These are scene-specific observations.
- Thin and Heavy produced different sky and city visibility in Dynamic and
  Vanilla, including Vanilla with legacy PostFX enabled and its density
  at zero. Baked Detail Off and Normal differed on the foreground stone.
  A 3840×2160 4× MSAA HDR readback at Normal density was finite and
  peaked at 355.625 nits before display processing. A separate night
  capture completed. These checks do not measure the TV panel.
- Frontend navigation reached all seven category labels, changed density
  on the second Atmosphere row and changed HDR HUD Blend on its own
  page. A fresh process loaded the saved blend. Tests used scratch saves.
  The focused harnesses covered page membership, old settings, shader
  validation, heading selection and GPU readback. Live edits increased
  fog monotonically on 1× and 4× targets before returning to Original.
- A separate old-build comparison ran out of memory during simultaneous
  compilation and play. The release runs were serialized after compilation.
  Long sessions, all imported districts, stereo, PiP and the full workspace
  test and lint suites remain unverified.

### Distant light validation

- The initial expanded set hit `NoFreeSlot` in the presentation texture
  table on the Waterfront travel test. After allocating from the inventory,
  Vanilla reached Skate 1. Dynamic went to Skate 1 at night and returned
  to the Waterfront. Both used Skate 3 physics with Ultra and completed
  900 ticks. The log recorded the paired landing fallback in Skate 1.
  A 790-tick SDR run turned the camera at Top of the E and restored the
  initial view. The selected scenery followed the heading.
- A Vulkan probe placed a single additional lamp at 600 m. The centre
  pixel was lit with clear depth at night, black with nearer opaque depth
  and black in daylight at both 1× and 4× MSAA. Alpha stayed zero.
  Focused tests checked local light handoff, duplicate lenses, distance
  limits, shader validity and high/low texture pairing above 5120 entries.
- The first night comparison still showed dim rooms at Top of the E.
  The final pass separates emission from the proxy diffuse multiplier
  and varies the colour and intensity by occupied block. It still uses
  the common fog and exposure path.
- The revised Top of the E run again selected 28 presentation and 18
  texture collections on Ultra, with the most distant presentation centre
  859 m away. Original and Ultra used 2518 and 3593 MiB on the daytime HUD.
  At night the Ultra lens list filled all 384 slots. Visibility after
  depth testing depends on the camera. The 3840×2160 HDR night capture
  at Normal fog had finite values and a 398.75-nit maximum. The final
  comparison showed warm and cool windows across the skyline. Thin and
  Heavy remained distinct with both lighting modes and the Atmosphere
  menu placed density immediately after Volumetric Fog.

### Mist and shadow validation

The GPU material test uses adjacent blocked and clear shadow tiles. It
checks sunlight suppression of streetlight mist at noon, foreground depth,
a half-weight fixture and the horizontal and upward air integrals. Separate
1x and 4x render probes checked coverage, depth occlusion and tile fades.

At the Waterfront, an off-board camera at yaw zero after teleporting to
(786, -59.70, 940) at tick 55 saw the same sixteen active tiles with
Lamp Mist Off and High at 23:00. The 1440x810 captures at tick 140 used
4x MSAA, High volumetric fog, Heavy density and High detail. The air
under the lamps brightened with a warm tint. Vanilla daylight captures
compared Thin fog without variation to Heavy with High variation. The
menu reached row 27, saved the High lamp setting and restored it after
relaunch. The release checks included HDR, SDR, rain and a kickflip.
Vanilla captured the Skate 1 landing with Heavy fog. A Dynamic night
round trip with Skate 3 physics loaded and unloaded S1_BAM, finished
900 ticks and saved the final HDR frame.

Scripted background windows with a capture request now keep drawing after
a slow present. An offscreen window otherwise cannot rely on focus to
wake it up. A 3840x2160 HDR capture completed after switching from 1x
to 2x, 4x and back to 1x MSAA. Normal window behavior is unchanged.

### Outdoor rendering validation

Focused tests covered migration of the graphics settings, camera continuity,
centred subpixel offsets, shadow projection and lamp selection. GPU probes
checked 1x and 4x depth reads, near geometry, distant surfaces, clear sky,
material alpha and history rejection. Separate collection tests exercised
all four distances, original ordering, duplicate exclusion and budget caps.

At the Waterfront, the same original set of 11 presentation collections
expanded to 15 at 2x and 16 at 3x. In Skate 1 at Big Ass Wall, the
3x trace expanded 22 to 57. Two 3440x1440 Vanilla captures at the same
landing showed the sky and distant scenery with Original fog and with all
outdoor controls on High. The memory counter was about 1 GiB higher in
the latter capture, which also had 3x view and shadow distances. This
comparison does not isolate the cost of any single option.

At the same nighttime Waterfront view with 2x View Distance and otherwise
identical settings, Original Shadow Distance selected two to three street
shadow tiles. The 3x test selected sixteen. The test does not reproduce
each individual plaza occluder or measure the full range of every caster.

Waterfront checks included both lighting modes at 4K with 4x MSAA, as
well as SDR and HDR windowed runs. A 1080p HDR run switched through 1x,
2x, 4x and 1x MSAA with Balanced temporal AA. The 2x kickflip capture
had finite FP16-derived RGB samples and a peak of about 380 nits.
Some offscreen fullscreen tests under concurrent GPU load reached their
tick limit without a final capture. The windowed reruns avoid relying on
a background fullscreen present. The exact cause was not isolated.

A nighttime Dynamic HDR run with Skate 3 physics completed 900 ticks,
entered S1_BAM, returned to the Waterfront and captured the last frame.
Temporal history was invalid on each map switch and valid again after
the return. In the Advanced Graphics menu, scrolling to the last row
and changing View Distance from 1.5x to 2x updated the saved setting.
A new process loaded the updated 24 values and finished a 140-tick run.

### Sky and PostFX validation

Focused checks covered both sky programs, the two sky interpolation modes,
single and multisampled PostFX and final lens shaders, all three glare
kernels, settings migration and the existing material probes. A two-texel
GPU test wrapped the black/white seam to 0.5 in light and clamped the
solar lookup to either end. With a half-white test cell and a 0.5 threshold,
the four-tap extraction returned zero bloom. The denser filters returned
0.375, with the same 0.5 meter value in all three cases.

Vulkan runs at the Waterfront used a scratch profile with PostFX enabled.
Setting the legacy sky and grade to Skate 1, Skate 2 and Skate 3 Beta
with 25%, 100% and 200% sky brightness changed the Vanilla image. In a
740 by 270 sky crop starting at (350, 55) on the 4K SDR diagnostic copy,
the mean absolute RGB differences from the middle setting were 26.51
and 18.32 byte levels in Vanilla, and below 0.001 in Dynamic at noon.
The legacy pass logged the intended overrides in Vanilla and did not run
in Dynamic. These are separate playbacks with small clock differences.

At 3840 by 2160 HDR and 4x MSAA on an RTX 3060, the median GPU overlay
time over the last three profile windows of 245-tick runs was 3.46 ms
at the defaults and 4.18 ms with High bloom and High sharpening in
Vanilla. Dynamic at night measured 3.54 and 4.11 ms respectively. These
are combined stage costs in one view. A 2x MSAA Kickflip capture contained
finite 4K scRGB with a 427-nit peak.

Controller captures confirmed the PostFX row disappeared on a switch
to Dynamic and returned with Vanilla. HDR calibration stayed visible.
The Advanced Graphics page reached row 19 and saved Low sharpening.
The 22 runs also covered ultrawide SDR, 125% render scale, Vanilla rain
and the legacy switch off. The clock was not exercised in PC Clock mode.
Scripted cinematic transitions, stereo, PiP, every district, the full
workspace suite and Clippy were not tested for this change.

### Reflection validation

A focused GPU test substituted a red wall at four metres for the history
fetches. All three trace budgets found the wall in both modes, rejected
a four-metre camera jump and fell back with the one-texel Off binding.
Focused settings checks covered eight-, nine- and thirteen-field migration,
cycling, invalid values and persistence. The environment, rain and depth
resolve shaders passed Naga checks, including single and multisample depth.

Matched 245-tick Vulkan Waterfront rain runs on an RTX 3060 used 3840×2160
HDR, 4x MSAA, 720p history and 256 probes. With only Wet Reflections
changed from Off to Medium, median GPU post/overlay time across the last
three windows increased from 4.08 to 5.85 ms in Vanilla noon and from
4.69 to 6.40 ms in Dynamic at 23:00. These numbers include other effects
in the same stage and vary by view and GPU clock. Dry tests covered all
three history sizes and cube resolutions, separate sources and both off.
The Off trace logged no cube draws. The legacy settings file selected
720p, 256 and Medium without changing the nine earlier graphics choices
or the four material and shadow controls.

The controller reached Wet Reflections on row 16, changed it to High
and the next launch loaded High. Additional checks covered live MSAA
switching, ultrawide SDR at 125% scale, PostFX disabled, a 2x MSAA
Kickflip with finite 4K HDR output, and two Mini-Mega round trips through
S1_BAM using Skate 3 physics. Both lighting modes loaded and released
the map. The Dynamic trip included rain. These tests did not cover
stereo, PiP, every district, the full workspace suite or Clippy.

### MSAA depth reuse validation

Matched 305-tick Waterfront runs compared the previous release (b9ca182)
with a single nearest-depth resolve per view. Values are median GPU
milliseconds over the last three post/overlay windows on the RTX 3060
at 3840×2160 HDR with Vulkan. Each preset sets both effects to that level.

| Lighting | MSAA | Quality | Previous | Depth reuse |
| --- | ---: | --- | ---: | ---: |
| Vanilla noon | 4x | Low | 3.14 | 1.98 |
| Vanilla noon | 4x | Medium | 4.44 | 3.07 |
| Vanilla noon | 4x | High | 8.06 | 3.13 |
| Dynamic 23:00 | 4x | Medium | 5.34 | 2.99 |
| Dynamic 23:00 | 4x | High | 10.47 | 3.96 |
| Dynamic 23:00 | 2x | Medium | 3.30 | 2.93 |
| Dynamic 23:00 | 1x | Medium | 2.75 | 2.73 |

These short 60 FPS capped runs include other post effects and capture.
GPU clocks can vary. The timings measure one stage of a frame. In the
820×570 crop around the board at (1970,1380), normalized mean absolute
RGB differences stayed below 0.14% across all seven pairs. Independent
runs include small camera and animation differences.

Additional checks covered live 1x/2x/4x/1x switching, both effects off,
PostFX off in both modes, 3440×1440 SDR with 125% scale and a 2x HDR
Kickflip. Two 900-tick Mini-Mega round trips loaded and released S1_BAM
using Skate 3 physics at 4x HDR in Vanilla and Dynamic. Both used the
existing paired landing fallback. Captures show the return to Skate 2.
These checks do not cover stereo, PiP or every imported district.

### Linear material and GTAO validation

The GPU step test puts a 10 cm foreground step in front of a uniform
receiver. With only sample 3 of 4 covering the step, the nearest-depth
resolve matched the single-sample reference for all three measurements.
Medium GTAO alone retained 0.796 of the light near the edge.
Directional contact alone retained 0.782 on the shadow side and 1.0
after reversing the light. A first version shaded flat ground very
slightly with rounded taps. Rejecting coplanar taps restored 1.0 on
both open planes, and all sampled alpha values remained 0.25.

Focused checks covered the two HUD modes with 0.5 linear red at 180-nit
paper white (90 nits), material albedo, mip filtering, FP16 exposure below
a byte step, grading and bloom, lighting and graphics settings migration.
Naga checked the environment, character, particle, reflection, weather,
lens, HDR and depth variants. The extracted neutral LUT fixture remained
unavailable. The entire workspace test suite and Clippy were not run.

The Waterfront at 3840×2160, Vulkan RTX 3060 and 4x MSAA was used for
short matched runs with the effects disabled and enabled. Median GPU
times for the last three sampled post/overlay windows in milliseconds
were as follows. These windows include other effects and the capture
frame. They are indicative of cost at this view only.

| Lighting | Off | Low | Medium | High |
| --- | ---: | ---: | ---: | ---: |
| Vanilla noon | 0.96 | 3.14 | 4.44 | 8.88 |
| Dynamic 23:00 | 1.51 | unmeasured | 5.49 | unmeasured |

All values in the 4K HDR PFM captures were finite. With 180-nit white
and a reported peak of 774.869 nits, Vanilla noon reached 774.375 and
Dynamic night reached 500.3125 nits before TV processing. The prior
Waterfront canopy crop still had zero bright specks at 4x.
Additional runs covered Vanilla rain with the compatibility compositor,
3440×1440 SDR at 125% render scale, and a 2x MSAA Dynamic Kickflip with
Translucent HUD. The controller reached Contact Shadows at row 13 and
High persisted on restart. Both lighting modes also ran with PostFX
disabled. A Dynamic run changed
MSAA from 1x to 2x to 4x and back to 1x. The scratch skater used fallback
hair. Imported districts, stereo and PiP were not visually checked.

### Advanced Graphics validation

At the Waterfront night start on an RTX 3060 with Vulkan, the 3840×2160
companion capture had a row of bright specks along the distant canopy.
In the fixed crop x=2200..2369, y=985..1119 (top left origin), the number
of pixels with all three channels above 85 fell from 40 to 0 at 2x MSAA
and from 36 to 0 at 4x. No screen-space speck removal was applied.

Release runs covered Vanilla and Dynamic, rain, night, SDR, HDR, PostFX
off, 125% scaling, shadow quality extremes and both HUD modes. All four
4K PFM captures contained finite values. During a Kickflip the trick
label region peaked at 180 nits in both modes at 180-nit paper white,
while each full frame exceeded 490 nits. The exact challenge banner and
glowing icon were not reproduced. These checks measure the game signal,
not the display's own tone mapping.

Controller checks reached Auto-Respawn at row 15 and HDR HUD Blend at row
9. Restart checks retained 2048 sun shadows and Translucent HUD blending.
Focused Rust tests and shader validation were used in addition to the
game runs. The full workspace suite was not run.

## Selecting an output

Enable HDR on the Windows display, select Remastered and open **Unlimited
Settings → Advanced Graphics → HDR & Capture → HDR Calibration**. The same
calibration applies to Vanilla and Remastered, independent of time or PostFX. Use left and right to change
a row and X to reset the page. Changes apply immediately and persist in
`skate2-hdr.txt` under the save root.

| Control | Default | Adjustment |
| --- | --- | --- |
| HDR Output | Auto | Shows the active signal. Off forces SDR. |
| Paper White | 180 nits | 80–350 nits in steps of 10. Sets diffuse white and white HUD text. |
| Peak Brightness | Auto | Uses the reported peak or a manual 250–4000 nits in steps of 25. |
| Highlights | 100% | 0–150% scales scene highlight energy. |
| Shadow Detail | 0 | −10 to +10 changes near-black contrast while keeping zero black. |

The HDR-only chart shows near-black steps, a paper-white patch and bright
steps up to the target peak, top to bottom. Set white to a comfortable level.
If the bright steps merge, lower the peak until you can distinguish them.
Adjust shadow detail using the dark row and judge highlights against the scene.
The chart is drawn after capture and does not appear in saved pictures.

The renderer requests linear scRGB on a PQ desktop with a usable peak and
`Rgba16Float` / `ExtendedSrgbLinear` surface support. Unsupported outputs keep
the ordinary surface. No system settings are changed.

Driver support alone cannot select the screen. The Windows display manager reads
the active paths on a worker thread and matches the desktop source dimensions
to the window's monitor. Two matching paths, a failed query, or an unsupported
signal leave SDR active. Moving to a different resolution drops stale results.
A fresh query runs every eight seconds during gameplay to
pick up desktop HDR changes.

Optional environment controls, set before launching the game

- `SKATE2_HDR=0` disables automatic HDR output.
- `SKATE2_HDR_WHITE` overrides the default paper white when the slider is at 180.
- `SKATE2_HDR_PEAK` overrides automatic peak detection in nits. Values outside 250–10000 disable HDR.
- `SKATE2_TRACE_HDR=1` logs applied values, precision and HUD coverage on diagnostic captures.
- Set `SKATE2_DIAGNOSTIC_INDIRECT_HUD=1` to exercise the SDR fallback for
  adapters without mutable swapchain views.

## Signal path

The main world and character draws, particles, in-world markers, light glows,
weather, MSAA colour and resolve, and the inputs and outputs of grading now
use RGBA16Float. This also covers the cinematic and stereo intermediate and
the corner camera. Pipeline sample counts are checked against the scene and
depth formats. Startup and other frames without final-blit assets resolve directly
to the display composite. Flat UI, movies, screenshots
and the in-world video feed still have byte targets.

Dynamic keeps the existing material response through a linear peak of 4.
Above that, compression eases gradually to retain more separation between
strong highlights. The same multiplier applies to all three channels.
The normal Vanilla grade retains the pre-LUT peak as a smooth 1 to 2
signal in FP16 alpha. The HDR resolve filters it with the scene colour and
uses it only on bright graded pixels. The ungraded path ignores material
alpha. This keeps the authored RGB cube and its SDR output independent of
the highlight signal.

The final lighting pass writes scene RGB and highlight energy to a separate
FP16 attachment at display resolution. Dynamic keeps the intensity before its
SDR shoulder. Vanilla uses a smooth highlight curve over its own baked and
graded scene. Bloom extraction, fine/medium reduction, blur and combine now
use FP16 in both SDR and HDR. The 32×16 exposure target now reads FP16
alpha within the same 256-byte row pitch. Nonfinite samples reject the
reading. Exposure weights, adaptation rate and normalized range stay fixed.

The SDR composite keeps ordinary RGB and uses alpha for HUD coverage. The
display shader restores the higher precision scene in uncovered pixels,
attenuates it under translucent UI and preserves opaque text. A differently
sized media export uses the original packed preview signal. The display pass
decodes any compatibility input, adjusts shadow contrast, scales RGB together, limits
the output to the selected peak and writes opaque linear scRGB. Windows maps 1.0 to 80 nits per
[Microsoft's HDR guidance](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range).
The preview runs through the same display pass. Screenshot and media readback
retain the existing opaque SDR image.

## Linear material, weather and grade path in Unlimited

This PC enhancement applies on SDR and HDR. The world and character
shaders defer the RGB part of PS_Fog_Bloom_Tone until after transparent
layers, additive lights, particles, MSAA resolve and weather composition.
Fog and exposure still use material inputs. The native coverage and bloom
alpha equations remain independent of the RGB curve. Reflection history
reads resolved light before weather, with feedback limited to 12 per channel.

The shared scene resolve applies the original piecewise Vanilla response
or the Dynamic peak-based shoulder. This now includes the skater in the
same curve as the environment. Display-authored skies and imported graded
surfaces use an inverse response to preserve their intended palette.
The Dynamic inverse stops at 3.5 to stay below the asymptote of 4. The
weather shaders mix rain, water reflections, fog, snow and ice into the
exposed scene. Authored swatches use the gamma-2 decode, while the cloud
panoramas already have sRGB texture views. Weather selection is unchanged.

With PostFX, the resolved scene remains linear through bloom extraction,
reduction, blur, depth-of-field filtering, addition and the near/far grade
matrices. The native scene gain is squared. Bloom RGB has a safety bound
of 16 at extraction, reduction and combine. Meter alpha stays normalized.
The optional city lens keeps its authored luminance convention for exposure.
The 32-cubed LUT retains its original gamma-2 input coordinates and channel
order. Its RGB texels are squared before the six-second transition and
uploaded in FP16, so trilinear interpolation operates on light. The extra
LUT storage is 128 KiB each on CPU and GPU.

### Final lens and HUD

Both the ordinary grade and the cinematic and stereo paths pass FP16 linear
RGB to the lens. Without PostFX the resolve sends the same signal directly.
The warp, edge filter and four-tap supersampling average light. Contrast
detection and highlight roll-off retain perceptual thresholds. Vignetting,
rain desaturation, brightness, fades and noise operate on light. Dynamic
meters linear luminance and applies its exposure, glare, sun
shafts and daylight grade before the final transfer. Vanilla retains its
baked lighting. Neither path applies lens effects to the screen HUD.

On the FP16 HDR gameplay path, the lens now passes linear RGB directly to
the display shader. Only the SDR copy and compatibility path take the
gamma-2 transfer. The HDR shoulder still uses retained highlight energy.
Dithering uses the same screen position each frame and runs before the HUD.
Calibration patches and black levels remain independent of the noise. Startup frames with
no lens pass, the in-world video feed and the corner camera each encode at
their own output boundary. The flat UI still samples and tints native artwork
in its authored space. With linear HUD blending the fragment decodes this colour to linear sRGB and
the GPU blends it over the decoded destination using straight alpha. APT
panels, fades, replay watermarks and the FPS overlay use the same blend.
Opaque movie and camera blits still write their display bytes directly.

The Standard HDR display pass restores the uncovered scene's rounding error in
linear light. It computes the extra highlight and shadow contribution from
the scene colour and weights it by the uncovered fraction. This keeps a
translucent icon's hue independent of the light behind it. On this path UI coverage and
the SDR capture image remain byte precision. On SDR adapters without mutable surface views a
single cached full-size 8-bit intermediate is presented with a fitted blit.

At 3840x2160, replacing a full-size RGBA8 target costs about 31.6 MiB per
sample before driver compression and alignment. Three single-sample scene
targets plus 4x MSAA therefore add roughly 221 MiB at 100% render scale.
Higher render scales multiply that cost by the square of the scale.

### Linear lens and HUD validation

- Naga accepted the standard and multisample lens variants, adaptation,
  display, HUD, monitor feed, weather, grade and 21 environment variants.
  Nineteen focused tests passed. The optional original neutral cube test
  remained skipped because the extracted fixture was unavailable.
- A separate GPU probe sampled a 2x2 FP16 black/white edge at its centre
  using the production lens functions. Both bilinear and four-tap resolves
  returned byte 180, matching sqrt(0.5) at display output. Full rain
  attenuation yielded 162.
- The HUD fragment blended half-opacity RGB (1, 0.5, 0) over a peak blue
  background. With 180-nit paper white and 775-nit peak the scRGB readback
  measured (89.38, 19.26, 389.06) nits. Opaque white remained at 180.
- RTX 3060 Vulkan with original game data, companion mods and scratch saves.
  Forced indirect and direct SDR Waterfront captures at 3840x2160 differed
  by 0.14% normalized mean absolute error. Compared with the prior release,
  Vanilla noon differed by 0.24%, Dynamic noon with 200/700 calibration by
  1.43% and Dynamic 23:00 by 2.41%. These SDR captures include animation
  and HUD differences. Dynamic skies were darker at night.
- Fourteen 215-tick gameplay runs and one menu run completed. Coverage
  included both lighting modes, 4K HDR and SDR, ultrawide SDR, rain, snow,
  PostFX off, resolution scaling and live 1x/2x/4x/1x MSAA changes. The
  calibration menu detected 775 nits. Changing paper white to 190 persisted
  through a restart and applied to Dynamic on the same display.
- Physical panel luminance, other GPU models, stereo gameplay, full replay
  export and the full workspace test and Clippy suites remain unverified.

### Previous validation of the combined path

- Nineteen focused tests passed. The blend probe at 1x reads 0.375
  linear red after blending half-transparent red over blue and applying
  the Vanilla curve. Applying that curve first would have given 0.25.
  Tests also exercise partial sample coverage at 4x, both shoulders,
  palette inversion, reflections, streetlights, shadows and HDR calibration.
- GPU readback preserved 3.5 red through bloom extraction and about 1.69
  after two Gaussian axes, medium and fine weights and 0.65 glare. The
  meter stayed normalized. Both cinematic and normal grades matched the
  neutral LUT calculation. A black-to-white cube transition stored 0.5
  linear light halfway through. The optional extracted cube was unavailable.
- Naga checked 21 environment variants plus single and multisample rain,
  snow, PostFX and final lens shaders, the corner camera and the crowd.
- The initial Windows build completed sixteen runs with companion archives
  and scratch saves on RTX 3060 Vulkan. This included 4K HDR Vanilla and
  Dynamic, no PostFX, custom calibration, a live 1x/2x/4x/1x switch, a
  190-nit menu save and reload, HDR disabled, and a 3440x1440 SDR monitor
  with normal and 125% render scales. The scratch skater used fallback hair.
- Compared with the prior scene release, the clear-weather SDR capture
  differences averaged 0.12% for Vanilla, 0.15% for Dynamic night and 0.28%
  for Dynamic using the custom 200/700 profile. Separate runs include HUD
  variation. Diagnostic rain rendered brighter clouds and coastal fog
  obscured more distant geometry. Snow was too dark in that first build.
  The corrected shader evaluates its original powder ramp using display
  brightness and converts the result back to scene light before coverage.
- The corrected release passed eight additional 215-tick runs. 4K scRGB
  covered snow in each lighting mode, Dynamic rain, Vanilla noon, Dynamic
  night and rain without PostFX. The ultrawide ran Dynamic and 125% Vanilla
  in SDR. Dynamic snow's mean absolute RGB difference vs the prior release
  dropped from 9.00% to 1.66%. Vanilla snow differed by 2.63%. The clear
  noon and night captures each differed by about 0.10%. Weather overrides
  were restricted to the test processes.
- Physical display luminance, imported districts, live stereo, turn-wait
  PiP and video exports remain unverified. The full workspace and Clippy
  suites were not run.

## Previous linear compositing validation (before deferred tone mapping)

- The GPU regression blends half-transparent red over blue at 1x and
  covers two of four samples at 4x. Red and blue read back as 180/180
  and 128/221 (one code value tolerance). The FP16 target retains green
  at 1.5, with alpha 0.5 at 1x and 0.25 at 4x.
- Nine focused tests passed across scene composition, PostFX, deck AO,
  calibration and scRGB. Naga checked 21 composed environment variants
  and five standalone world effects. The optional extracted neutral LUT
  test and full workspace suite were skipped.
- Eleven RTX 3060 Vulkan runs used scratch saves and companion mods.
  Vanilla with and without PostFX and Dynamic day and night selected
  3840x2160 scRGB. Live MSAA switching, forced 1x, manual calibration,
  HDR disabled on the TV, Dynamic on 3440x1440 SDR, Vanilla at 125%
  scale there, and the HDR menu save and reload completed. The scratch
  character used fallback hair with the test subset of assets.
- Against the previous FP16 build, mean absolute RGB differences in the
  SDR capture copies were 0.16% for Vanilla, 0.17% with PostFX off, 0.10%
  for Dynamic night, 0.23% for Dynamic at 200/700 nits and 0.42% on the
  ultrawide. Separate runs include HUD and animation variation. These
  comparisons cannot measure the physical TV or isolate GPU pass cost.
  Imported districts, PiP and stereo still need in-game comparisons.

## FP16 scene validation

- Focused GPU tests checked that the scene retains 1.25 and 0.401 before
  grading, and that pre-LUT energy survives a saturated red channel. The
  SDR copy still clamps at white. Normal and cinematic grades passed with
  the PC glare multiplier (0.65) and the full fade multiplier (1.0). The
  prior test assumed full glare during normal play, and failed identically
  on the previous release. The revised test covers both cases.
- Deck AO, exposure math, cube layout, calibration bounds, HDR readback and
  Naga validation of both depth variants passed. The optional original
  neutral-cube file test was skipped. The full workspace suite was not run.
- RTX 3060 Vulkan with scratch saves and companion mods. The 4K HDR path
  completed Vanilla with and without PostFX, Dynamic day and night, a
  custom calibration, a forced single-sample launch, and a live 1x to 2x
  to 4x to 1x MSAA sequence. HDR off on the TV, Dynamic on a 3440x1440 SDR
  display and Vanilla there at 125% scale retained BGRA8 presentation.
  The calibration menu saved 190 nits and the next Dynamic launch loaded it.
  All eleven runs completed. The scratch skater fell back to default hair
  with this subset of mods on both the prior and current builds.
- Against the prior calibration release, normalized mean absolute RGB
  differences in the SDR captures were 0.18% for Vanilla, 0.16% without
  PostFX, 0.14% for Dynamic night and 0.30% for Dynamic on the ultrawide.
  These separate runs include animation and HUD differences. The captures
  precede HDR output and cannot measure TV luminance.

## Calibration and precision validation

- The release completed nine offscreen Vulkan runs on an RTX 3060 with
  companion mods and scratch saves. The 3840x2160 TV reported 774.869 nits.
  In the front end, the Vanilla page activated the chart and saved a change
  from 180 to 190 nits. A fresh Dynamic session read back 190 nits.
- Eight gameplay runs completed 215 ticks each. Reload, Vanilla with PostFX
  on and off, Dynamic at night and both manual profiles selected FP16 scRGB.
  Manual Vanilla used 210/650 nits, 75% highlights and +3 shadows. Dynamic
  used 200/700 nits, 110% and -3. Turning HDR off on the TV and running
  on the 3440x1440 SDR desktop both selected BGRA8.
- Focused checks covered navigation, bounds, reset and persistence. Both
  shader depth variants passed Naga validation. GPU readback distinguished
  FP16 gray 0.5 from 128/255, preserved 180-nit UI white at a 775-nit peak,
  and checked the manual cap, shadow lift, zero highlight gain and chart.
  These checks measure the signal before the TV processes it.

## Initial Dynamic-only validation (before calibration)

- Production shader GPU test with a 775 nit peak. Black measured 0, sRGB gray
  128 measured 38.85, UI white 180, half coverage 476.25, maximum white 775
  in the linear FP16 readback. The coloured highlight retained its channel ratios.
  Both depth variants passed Naga validation and both Dynamic meter tests passed.
- RTX 3060 Vulkan, offscreen Waterfront runs with companion mods and scratch
  saves. The 3840×2160 PQ desktop reported 774.869 nits. Dynamic noon and
  23:00 selected FP16 scRGB for 215 ticks each. In the captured frames,
  4,684,405 and 21,120 pixels respectively carried nonzero excess energy
  before final display conversion. These counts include weak highlights.
- The 3440×1440 SDR desktop, Vanilla on the TV, and Dynamic with HDR disabled
  each used BGRA8 for 215 ticks. The noon SDR capture and HDR-path SDR capture
  differed by 0.064% normalized mean absolute error in separate runs.
- The diagnostic window size uses logical units. With 300% desktop scaling,
  asking for 3840×2160 logical pixels exceeded the GPU surface limit. The
  corrected 1280×720 logical launch completed 700 ticks at 3840×2160 physical
  pixels, with stable HDR selection across a display refresh query.
- Physical panel luminance, alternate GPUs, monitor hot-plug during play and
  replay video export remain unverified. The broader workspace test and
  Clippy suites were not run.

### Remastered controls and skyline checks

At Top of the E with 4x MSAA, use yaw 0.05 and -0.40 at
971.1687,185.5844,-894.0562. The second angle puts the skyline behind
the local skater. Compare frames after the spawn fade. The local skater
takes the opaque pass for the upper ten percent of a ghost fade outside
replays. Normal spawn and stronger intentional transparency remain visible.
The 3840 by 2160 captures showed dim window groups and an opaque skater.
A multi-angle run returned to the starting heading over 790 ticks.

The front-end exercise wrapped 23:00 to midnight, changed Static to
Dynamic, changed 6x to 12x and returned to Static. It persisted 4 0 4 static.
Changing availability rebuilds the selector clips, including the Timescale
subtitle. The HDR path reached paper white and changed 180 to 190 in the
scratch save. Advanced Graphics remained locked on the Vanilla menu.

### Switching graphics profiles during play

Lighting now selects the renderer profile before the next client frame.
Vanilla uses the same fixed settings on startup and after a switch. It
retains the display menu, automatic HDR detection and the saved Vanilla
PostFX preference. Remastered uses the saved Advanced Graphics and HDR
calibration values. Its normal gameplay pass ignores Vanilla PostFX. A
scripted cinematic can still request its own effects. Changing lighting
reloads the resource settings that otherwise apply on restart.

The renderer keeps the device and gameplay session. It replaces the shadow
targets, reflection history, samplers, dependent material and camera bindings,
shader pipelines, temporal history and final pass. An upload job carries the
profile of its renderer. Old city draws cannot be submitted against new
targets. Retained scenes refresh their caches on the next map build.

For a repeatable switch test use a scratch save root and the live idle demo
with SKATE2_DIAGNOSTIC_LIGHTING_SWITCHES set to 88;235;385;515. Run once
from each lighting mode with SKATE2_DIAGNOSTIC_POSTFX_ON set, and again
with SKATE2_DIAGNOSTIC_POSTFX_OFF instead. Compare the lighting generation
messages and the saved settings after the run.

The native Waterfront runs completed 725 ticks each, starting from either
profile and including a PostFX-off run. A fourth test switched on frames
68, 70, 75, 80, 125 and 235. Across these 18 changes the game stayed in
HDR, alternating between default display levels and a 210/650-nit custom
profile. Vanilla returned to 1024/512 shadows, 1x filtering, no local
probe and authored fog. Remastered returned to 4096/2048 shadows, 16x
filtering, a 512 probe and high fog. The graphics and calibration files
were unchanged. A mode change can pause for about a second while the
renderer waits for the city loader and replaces incompatible bindings.
Ordinary streaming continues to poll asynchronously.

The front-end Lighting row completed a round trip. Four more switches
spanned a Waterfront to Top of the E camera flight, including departure
and arrival. The flight handed control back to the gameplay camera.
A separate 2x MSAA run completed all 760 ticks and saved the HDR capture.

### Advanced Graphics performance

Dynamic shadow filtering uses padded light-space caster bounds for both
passes. Clear the atlas once per frame so empty cascades leave no shadow.
Unknown bounds, a broken board and displaced injury geometry retain the
full filter footprint. Contact shadows stop when further samples cannot
improve the hit. Lamp fog skips unlit or fully occluded contributions.

Compared the previous installed release (47f54aa) and this release with
the compiler idle on the same RTX 3060. Each idle run used 760 ticks,
uncapped presentation, HDR at 3840x2160, 4x MSAA, 4096/2048 shadows,
16x filtering, a 512 probe and high temporal AA and volume quality.
At Top of the E teleport to the coordinates above at tick 55, yaw 0.05.
Average the ten one-second mean windows after the first three and before
the final capture window in SKATE2_FRAME_PROFILE with SKATE2_GPU_PROFILE.

| Scene | Previous FPS | New FPS | Previous dynamic GPU ms | New dynamic GPU ms |
| --- | ---: | ---: | ---: | ---: |
| Top of the E, noon | 64.0 | 68.7 | 1.45 | 0.50 |
| Top of the E, 23:00 | 62.9 | 66.5 | 1.79 | 1.03 |
| Waterfront, noon | 73.6 | 79.4 | 1.44 | 0.52 |
| Waterfront, 23:00 | 71.7 | 76.5 | 1.74 | 0.98 |

These are short fixed-view comparisons on one GPU. The isolated graphics
and shader checks passed, including filter bounds, profile isolation and
the temporal edge readback. The full workspace suite was not run.
