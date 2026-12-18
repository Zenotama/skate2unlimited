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

## Signal path

The main world and character draws, particles, in-world markers, light glows,
weather, MSAA colour and resolve, and the inputs and outputs of grading now
use RGBA16Float. This also covers the cinematic and stereo intermediate and
the corner camera. Pipeline sample counts are checked against the scene and
depth formats. Startup and other frames without final-blit assets use a plain
copy shader to convert to the display composite. Flat UI, movies, screenshots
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

### Linear scene compositing in Unlimited

Vanilla and Dynamic now share a linear RGB scene target on SDR and HDR.
The original material effects typically finish with a square root after
lighting, fog and their own tone curve. The PC renderer delays that RGB
operation until after transparency, additive lights, particles and MSAA
resolve. Inputs authored as display colours, such as the sky tint and
particle textures, enter the scene using the matching square. Coverage,
bloom alpha and other data channels retain their own transfer functions.

The reflection history reads the resolved scene before encoding. Its taps
are averaged in linear light, with a per-channel limit of 4 on feedback.
The Skate 1 path mixes fog in linear light and adds glass lighting terms
separately. The corner camera encodes after filtering its own scene.

One fullscreen pass restores gamma-2 for weather, native grading and lens
processing. The scene and grade buffers swap roles depending on whether
PostFX is active, so there is no additional full-size allocation. Startup
without grading writes directly to the SDR composite. The HUD still uses
its original blending and HDR calibration stays at the display boundary.

This is linear blending of material outputs. The original tone curves
still run per surface before blending. Source textures, baked lighting,
the colour cube, selected bloom clamps and SDR video encoding retain
their native conventions. Clipping in the original assets remains.

At 3840x2160, replacing a full-size RGBA8 target costs about 31.6 MiB per
sample before driver compression and alignment. Three single-sample scene
targets plus 4x MSAA therefore add roughly 221 MiB at 100% render scale.
Higher render scales multiply that cost by the square of the scale.

## Linear compositing validation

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
