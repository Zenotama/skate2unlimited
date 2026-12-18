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

The final lighting pass writes scene RGB and highlight energy to a separate
FP16 attachment at display resolution. Dynamic keeps the intensity before its
SDR shoulder. Vanilla uses a smooth highlight curve over its own baked and
graded scene. Bloom extraction, fine/medium reduction, blur and combine now
use FP16 in both SDR and HDR. The 32×16 CPU exposure readback and cinematic
AO target remain byte-compatible.

The SDR composite keeps ordinary RGB and uses alpha for HUD coverage. The
display shader restores the higher precision scene in uncovered pixels,
attenuates it under translucent UI and preserves opaque text. A differently
sized media export uses the original packed preview signal. The final pass
decodes display colours, adjusts shadow contrast, scales RGB together, limits
the output to the selected peak and writes opaque linear scRGB. Windows maps 1.0 to 80 nits per
[Microsoft's HDR guidance](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range).
The preview runs through the same display pass. Screenshot and media readback
retain the existing opaque SDR image.

Earlier rendering stages retain their native precision and gamut. Highlights
already clipped there cannot be recovered. No panel calibration or HDR video
encoding is implied.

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
