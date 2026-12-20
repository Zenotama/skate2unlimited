# Unlimited settings, travel and skater presets

> Historical validation for the settings overhaul. See [Studio menus, travel and skater slots](unlimited-studio.md) for the current controls.

## Which settings apply

Three independent choices live in Unlimited Settings. The Mods screen lists
built-in capabilities even if a switch is off.

| Switch | Enabled | Disabled | Storage under the save root |
| --- | --- | --- | --- |
| Graphics Mod | Remastered time and lighting, Advanced Graphics, Lighting Settings | Vanilla lighting, authored fog and the saved PostFX choice. Both Remastered pages disappear. | Mode and time in `skate2-world-clock.txt` |
| Graphics Improvements | View distance, sun shadow resolution, shadow distance, filtering, color mipmaps and bloom quality in either lighting mode | Original values, including 1024 sun shadows, 1× filtering and the original stream radius | `graphics-improvements.txt`, off until enabled |
| HDR Output in HDR Settings | Automatic display detection, calibration, composite, HUD blend and PFM capture in either lighting mode | SDR with the calibration and HDR-specific rows disabled | `skate2-hdr.txt`, Auto by default |

The 28 quality values retain their original order in `skate2-graphics.txt`.
The renderer starts with its Vanilla defaults, selects Remastered values
only for that mode and applies each independent group according to its
switch. The simulation and background material uploads use the renderer's
chosen profile. Live changes refresh the cached values on the next read.
An existing Remastered clock stays Remastered after upgrade. To reproduce
the fixed Vanilla profile, disable all three switches. The port's display
settings, including MSAA, remain separate. These checks cover feature
isolation within Unlimited, not pixel parity with the original console.

Select Performance, Balanced or Quality using left or right on Quality
Preset. Press A to apply. Moving away cancels the pending choice. Custom
identifies settings that differ from every preset. Performance turns off
screen reflections, local probes, wet reflections, temporal AA, sharpening,
contact shadows, ambient occlusion, fog volumes, aerial perspective and
shafts. All three presets retain linear color, independent Improvements
settings and HDR preferences. See [the lighting notes](unlimited-hdr.md)
for individual settings and when they take effect.

## Edit Skater

Presets has six slots per category and per model. Browse a slot to preview.
Save Current shows the equipped selection and requires a second press before
replacing a file. Load Preset applies only the selected category. Back
discards a preview. Rendering uses a temporary clothing record and local
body and deck dimensions. Previewing does not write those settings.

| Category | Contents |
| --- | --- |
| Body | Proportions, face morphs, face details, hair and facial hair. Tattoos and piercings remain equipped. |
| Outfit | Clothes, accessories, shoes, fit settings and clothing graphics. Legacy FIT1 clothing files still load. |
| Board | Deck, trucks, wheels, finish, graphics, size and tuning for both physics modes. |

The files use `body-`, `outfit-` or `board-` followed by the model and a
one-based slot number. Artwork references point to the skater's local slots.
Replacing a graphic in a slot also changes presets that use it. Missing
artwork and unavailable items stop the load before it replaces the current
record. The presets do not archive GIF originals.

Press RB on an item in a pooled clothing grid to toggle its favorite badge.
X cycles collections, skipping empty pools. Favorites use slot, model and
material identifiers in `favorite-items.txt`. A temporarily absent pack can
therefore return without losing its favorites.

## Location changes and Mods

Travel Camera defaults to Full Flight. Quick Flight runs the same path at
2.5× speed, retaining the hold until the destination is ready. Original Fade
bypasses the flight. These choices in `travel-camera.txt` affect eligible
offline travel. Left and right move six rows in long free-skate location
lists. A separate select opens the confirmation. Invalid transforms use
the existing focus fallback before the terrain query.

Mods lists built-ins and optional content alphabetically. Checked means
available. An unchecked pack shows its requirements in the description.
A file-only check is labeled as such and cannot establish archive integrity.

## Repeatable checks

- Run the `unlimited_settings` and `unlimited_navigation` integration tests
  in skate2-core. The switch test uses a child process and scratch settings.
- With a disposable save, start Vanilla with PostFX on. Set non-default
  shadows, filtering, fog and probes. Repeat with Improvements on and off
  using `SKATE2_DIAGNOSTIC_LIGHTING_SWITCHES=88;235;385;515` and an idle run
  of 725 completions. Compare the Lighting generation records and the HDR
  output before and after each switch. Set `SKATE2_AUDIO_DUMP=NUL` on Windows
  for a silent run.
- In Edit Skater, save each category and switch to a different appearance.
  Compare full and empty slots, back out, and check that the original returns.
  Load explicitly and verify the change survives leaving the submenu.
- Check the same trip to Top of the E in all three camera modes. Verify
  arrival after streaming, including when no flight runs.

## Release checks

- The four navigation and settings integration tests passed against the
  release library. They cover cancel and reopen, page jumps, parent menus
  and independent switches. The full workspace suite was not run.
- In a muted scratch session, saved and loaded all three categories. Then
  changed the saved proportions, removed a cap in the saved outfit and
  enlarged the saved deck. Highlighting each slot showed the change.
  Switching to an empty slot or backing out restored the current skater.
  Slot files and persisted dimension settings were byte-identical before
  and after browsing. A separate cross-save check reported missing or
  unavailable parts. The preset format assumes the same local content.
  The largest preview deck can extend just past the bottom of the frame.
- Verified the RB badge and X filter in Clothing and checked the alphabetical
  Mods list with both present and missing packs.
- Ran four live lighting switches with Improvements and HDR off, then four
  with them on. Vanilla restored PostFX and dropped the Remastered fog and
  probe settings. The first run retained 1024 sun shadows and 1Ã— filtering.
  The second retained 4096 shadows, 16Ã— filtering and HDR across modes.
- At 3840Ã—2160 in HDR with Improvements off, median window FPS after
  warm-up was 182 on Performance and 91 on Quality. These are two short,
  stationary night runs on one machine. They do not measure streaming
  or predict a minimum frame rate.
- Full Flight, Quick Flight and Original Fade reached Top of the E within
  a millimeter of each other at tick 900. Both flights returned control
  to the gameplay camera. Original Fade skipped the flight.
