# Vanilla and Dynamic lighting on Windows HDR displays

Unlimited presentation enhancement, independent of the original console reference.

## Selecting an output

Enable HDR on the Windows display, then open **Unlimited Settings → Lighting
Settings → HDR Calibration**. The same calibration applies to Vanilla and
Dynamic, independent of time of day or PostFX. Use left and right to change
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
use FP16 in both SDR and HDR. Only the 32x16 CPU exposure readback target
in the bloom chain keeps its packed RGBA8 layout.

The SDR composite keeps ordinary RGB and uses alpha for HUD coverage. The
display shader restores the higher precision scene in uncovered pixels,
attenuates it under translucent UI and preserves opaque text. A differently
sized media export uses the original packed preview signal. The final pass
decodes display colours, adjusts shadow contrast, scales RGB together, limits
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
reads resolved light before weather, with feedback limited to 4 per channel.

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
meters linear luminance and applies its exposure, glare, contact light, sun
shafts and daylight grade before the final transfer. Vanilla retains its
baked lighting. Neither path applies lens effects to the screen HUD.

The lens uses the original gamma-2 transfer at output. Startup frames with
no lens pass, the in-world video feed and the corner camera each encode at
their own output boundary. The flat UI still samples and tints native artwork
in its authored space. The fragment decodes this colour to linear sRGB and
the GPU blends it over the decoded destination using straight alpha. APT
panels, fades, replay watermarks and the FPS overlay use the same blend.
Opaque movie and camera blits still write their display bytes directly.

The HDR display pass restores the uncovered scene's rounding error in
linear light. It computes the extra highlight and shadow contribution from
the scene colour and weights it by the uncovered fraction. This keeps a
translucent icon's hue independent of the light behind it. UI coverage and
the SDR capture image remain byte precision. The normal path reuses the
existing allocations. On SDR adapters without mutable surface views a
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
