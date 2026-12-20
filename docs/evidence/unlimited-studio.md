# Studio menus, travel and skater slots

## Menus

Open **Options → Unlimited Settings → Theme Settings** to switch between
Studio and Original. Both styles offer **UI Scale** from 75% to 120%.
Display lists scale together, with enlargement limited by available space.
Full-screen fades and backgrounds keep their coverage. The skating HUD keeps
its own artwork and layout. Its size follows UI Scale.

Studio adds **Menu Anchor**, **Panel Opacity**, **Main Menu Scene**, palette,
type and button icons. Original hides these choices and retains their values.
Opacity affects the panel backing independently of HDR. Round and Square
draw lettered buttons. Original uses the mounted game button textures.
Moving Studio to the right also reframes the Edit Skater room.

Studio covers the main menu, pause and challenge lists, settings including
stick previews, Edit Skater, Free Skate, Party Play, Mods, downloads, Extras,
online lists, contacts, music and the local footage browser. Movies still
handle controller events, timing and confirmations. Specialized views such
as the replay timeline, full-screen photos, classic map, sign-up and results
screens retain their own artwork.

**Random** samples a mounted world, then one of its destinations.
**Skate 2** limits the pool to the base city. **Imported & DLC** uses
installed extras, including Skate 1, linked Skate 3 districts and Skate 2
DLC with usable location data. The picker tries up to four worlds and
falls back to Waterfront. One Studio shot is cached alongside the original
front end. Switching pools can pause while a scene loads. For a repeatable
world choice in diagnostic runs, set `SKATE2_DIAGNOSTIC_STUDIO_WORLD` to a
mounted stream name and use Random. The spawn within that world varies.

## Skater Slots

In **Edit Skater → Skater Slots** use Left and Right on the slot row to
browse six shared slots. A populated slot previews immediately. An empty
or unavailable slot shows the current skater. Back cancels a preview.
Save Current writes the skater you were editing, even during preview.
Load Skater applies the selected snapshot, including the model. Finish the
editor as usual to commit changes to your profile.

Each `skater-slot-N.bin` holds a versioned active customization record,
proportions, board dimensions, skate style and gesture settings. This includes
hair, body, clothes, tattoos, board and graphic placements. The game keeps
its own inventory, inactive closet, progress and profile. Graphic files
are referenced, so replacing artwork changes the appearance of saved skaters.
A missing required asset can prevent a load. Old category preset files stay
on disk and are ignored. RB favorites and the X filter in clothing grids remain.

## Travel Camera

Set **Map Travel** and **Time Travel** separately in Unlimited Settings →
Travel Camera. Full Flight and Quick Flight take an aerial route.
Dust dissolves the skater, hides the held Sidekick and rebuilds the skater
at the destination. Off keeps the original travel transition.

**Loading Screen** offers Blur, Pixelate, Black or None. Pixelate gradually
increases and decreases the block size. None leaves the underlying scene
visible through loading. Legacy Launch choices fall back to Full Flight,
old decorative covers to Blur and Original Fade to Off.

The camera only engages for eligible offline jumps with a live departure
frame. Replay, online and party sessions keep their existing behavior.

## PostFX and audio

Open Display Settings → PostFX in Vanilla. The first row switches the effect
on or off. Turning it off disables the extra pages and bypasses their stored
values. Remastered also bypasses them. Returning to Vanilla with PostFX on
restores the stored values. The additional controls require the lighting pack.

Beta Audio has been removed. Remove the obsolete Beta Audio.big archive
from custom when updating manually. Keep other audio packs and preferences.

## Expanded Studio release checks

Built the native Windows release and ran 18 focused checks. These included
menu navigation, hiding Studio-only settings, loading scale and opacity
under both styles, independent travel settings, camera handoff, graphics
isolation and HDR. The theme tests use isolated save directories.

The release ran against mounted game data with scratch saves and sound
redirected to NUL. Checks included the following.

- Loaded a live Skate 3 Downtown backdrop under a right-aligned HDR page.
  Checked the original button textures, 50% backing and a single panel
  with HDR Output off. A static district needs both the district material
  family and its own loose world assets since it has no active city streamer.
- Saved and previewed a skater with Studio on the right at 120% scale.
  The preview and room move left together. Checked the Original theme
  page at 85% scale and the Free Skate picker with its location image
  after loading the Community Center DLC scene.
- Used Dust and Pixelate for a map jump to Mini Mega followed by LB+B
  Time Travel into Skate 1. The held device disappeared during dissolution.
  Both transitions returned to the live camera. Quick Flight to Top of
  the E exercised Blur and None on separate runs.
- Opened the right-hand pause list and completed a main-menu round trip.
  Switched HDR from Auto to Off using both Original and Translucent HUD
  Blend. The display returned to the SDR surface and the Studio background
  retained its separate opacity.

Earlier development captures covered the base city, a Skate 1 backdrop
and the Mods list. No exhaustive map, multiplayer, specialty dialog,
controller or resolution sweep was performed. Validation was focused
on these changes and did not include the full workspace suite.

Tested executable SHA-256
`3BDF9183C48944D682F86842C6113AE4D37DDC6D344E6D235D67A564C9288E6F`.

## Previous release checks

The Windows release was built with build-release.bat. The navigation and
settings tests were run against the release core. A separate focused probe
ran the camera, travel settings, clock, graphics and HDR tests. The six
controller tests and eleven probe tests passed.

The real-data pass used a scratch profile and the shared native playtest
directory. Each process ran muted with SKATE2_AUDIO_DUMP=NUL. Fourteen
runs completed before a final camera framing adjustment to Skyline.

- Main menu and settings captures covered all three live scenes, alternate
  type and symbols, a switch to Original within Theme Settings, a cold
  Original start, the Travel Camera page and row 15 of Gore Settings.
  The main menu round trip entered gameplay, opened pause and returned.
- With the lighting pack mounted and Vanilla active, opening Display
  Settings and toggling PostFX off greyed all six groups. Selecting Lighting
  left the PostFX page open. The controller test also checks child rows.
- Saved a skater in slot 1. Switched to the Skate 3 female model, browsed
  the male slot, cancelled, re-entered and loaded it. On a separate run,
  changed proportions, deck size and hat in the scratch slot. After browsing
  to an empty slot and back, Back left the profile, slot, board and scale
  files byte-identical to their pre-preview state. Explicit load kept the
  selected appearance.
- Ran Dust and Launch from the Waterfront to Top of the E. Checked captures
  through departure, loading and arrival, including the accessory surface
  pass and the two loading designs. With Skate 3 physics, used Launch to
  reach Mini Mega and LB+B to start Dust into Skate 1. The existing paired
  landing fallback resolved the ground. Both flights returned control.

After narrowing Skyline to keep the towers in front of the unloaded
terrain, the release pass repeated the live menu and settings sweep. A
second trip during the Launch descent selected Dust independently and
restored the gameplay camera on the Skate 1 side. The release pass also
repeated slot save, cross-model preview, Back and explicit load. All four
runs completed. Temporary playtest archives and scratch saves were removed.
The installed executable matched the tested release SHA-256
`83A14FA66A483222670C9BC24207D22AAA8C042730AA87A71B53B6E828981E52`.

This is focused validation. No claim of exhaustive outfit, map, language,
resolution or controller coverage. Audio output was intentionally silent.
