# Studio menus, travel and skater slots

## Menus

The main menu, regular pause list and settings pages start in Studio. Under
**Options → Unlimited Settings → Theme Settings**, switch Menu Style to
Original to return to the native panels. The choice persists. The live
backdrop selection affects the main menu. Waterfront, Skyline and Plaza use
different camera positions and slow sweeps. Changing scenes can pause while
the city assets load. Only one Studio shot is cached alongside the original
front end.

Choose a Lime, Ice, Ember or Mono accent, Clean or Bold type and Round or
Square button prompts. Studio draws its own translucent panels and scrolls
long lists around the selected row. It uses fonts already mounted by the
game. The main screen skips the original picker when Studio is selected.
The native controller still owns navigation. Confirmation dialogs, stick
diagrams, the music player, specialist screens and the skating HUD keep
their original rendering.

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
Travel Camera. Full Flight and Quick Flight take an aerial route. Launch
sends the skater out of the stationary view first and drops them into the
destination after the camera descends. Dust dissolves the skater and reverses
the effect on arrival. These are presentation effects. They leave the
simulation and destination transform in charge of the landing.

Loading Screen selects Night Sky, Contours or Black during the covered
part of animated trips. Off keeps the original transition. A legacy
one-line choice initializes both modes, including Original Fade as Off.
The camera only engages for eligible offline jumps with a live departure
frame. Replay, online and party sessions keep their existing behavior.

## PostFX and audio

Open Display Settings → PostFX in Vanilla. The first row switches the effect
on or off. Turning it off disables the extra pages and bypasses their stored
values. Remastered also bypasses them. Returning to Vanilla with PostFX on
restores the stored values. The additional controls require the lighting pack.

Beta Audio has been removed. Remove the obsolete Beta Audio.big archive
from custom when updating manually. Keep other audio packs and preferences.

## Release checks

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
