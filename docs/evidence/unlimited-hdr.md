# Dynamic lighting on Windows HDR displays

Unlimited presentation enhancement, independent of the original console reference.

## Selecting an output

With Windows HDR enabled, select Dynamic in Unlimited Settings → Lighting Settings.
Outside, the renderer uses a linear scRGB swapchain if the active display has a
PQ signal, reports a usable peak, and the graphics backend advertises
`Rgba16Float` with `ExtendedSrgbLinear`. No system settings are changed.
Vanilla and non-Dynamic passes continue to use the ordinary surface.

Driver support alone cannot select the screen. The Windows display manager reads
the active paths on a worker thread and matches the desktop source dimensions
to the window's monitor. Two matching paths, a failed query, or an unsupported
signal leave SDR active. Moving to a different resolution drops stale results.
A fresh query runs every eight seconds during outdoor Dynamic rendering to
pick up desktop HDR changes.

Optional environment controls, set before launching the game

- `SKATE2_HDR=0` disables automatic HDR output.
- `SKATE2_HDR_WHITE` sets diffuse white in nits. Default 180, limited to 80–400 and at most the peak.
- `SKATE2_HDR_PEAK` overrides the display peak in nits. Values outside 250–10000 disable HDR.
- `SKATE2_TRACE_HDR=1` reports highlight coverage and maximum encoded energy on diagnostic captures.

## Signal path

The scene grade retains the excess above the SDR shoulder in inverse composite
alpha. Opaque HUD pixels suppress the signal, translucent UI attenuates it, and
fading shadows roll it off. The final pass decodes the composited SDR colours,
scales the RGB channels together, bounds the output at the display peak and
writes opaque linear scRGB. Windows maps 1.0 to 80 nits per
[Microsoft's HDR guidance](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range).
The preview runs through the same display pass. Screenshot and media readback
retain the existing opaque SDR image.

Earlier rendering stages retain their native precision and gamut. Highlights
already clipped there cannot be recovered. No panel calibration or HDR video
encoding is implied.

## Validation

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
