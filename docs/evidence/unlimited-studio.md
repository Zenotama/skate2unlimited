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
online lists, contacts, music and the local footage browser. The replay
timeline, clip controls, help, challenge map, sign-up, results, Hall of
Meat screens, Trick Guide, photo picker, Slappy's Blog, standard profile,
rewards and Skate 101 prompts also use Studio. Movies still handle controller
events and timing. Magazine covers, the beta profile and some specialized
dialogs retain their own artwork. Studio enters its main scene directly.

### Sidekick and navigation

Hold **LB** in gameplay to see the session bar in either layout. Release it
to hide the bar. It shows the elapsed session time and, once music has
reported a track, its artist and title between two palette-colored notes.
**Theme Settings → Song Order** defaults to **Artist - Song**. Choose
**Song - Artist** to reverse it, including for the current song.
The **FPS Counter** setting adds the presentation rate and game process
memory in MiB. Spike logging continues while the bar is hidden. Changing
songs updates the text without opening the bar.

**Theme Settings → Sidekick Style** is independent of Menu Style. The
default, **Original**, keeps the handset. **Studio** puts the available
LB commands in the upper left and a clock in the upper right.
**Clock Format** switches the Sidekick time between **24-hour** (default)
and **12-hour AM/PM**. It leaves the elapsed session timer unchanged.
Remastered uses game time. Vanilla shows the computer's local time.
Minimized alerts and the actual controller bindings are unchanged.

In Studio, **Theme Settings → Minimap Style** offers three choices.

- **Square** keeps the player centered on a north-up local crop of the
  Challenge Map. The arrow turns with the skater. Worlds without a matching
  overhead texture use the original minimap.
- **Compass** puts a bearing strip above the action. Nearby visible
  activities and other markers fade in across the forward arc up to 260 m
  away, respecting shorter marker ranges. The closest marker wins when
  directions overlap. Selecting Compass reveals **Compass Style**.
  Standard places markers below the ticks. Thin places them next to
  the directions above the ticks, keeping the actual bearings fixed.
- **Original** keeps the game's round minimap.

The existing minimap visibility setting applies to all three. Original
menus retain the original minimap.

With **HUD at Screen Edges** on, the compass touches the top and the
session bar touches the bottom. Quick controls sit at the upper left.
The clock and minimap stack at the upper right. The final placement
uses the screen bounds after UI scaling. Turn it off to keep the inset
layout. World markers and central notifications keep their own positions.

### Challenge Map

Press **Y** to switch between compact and full map views without changing
the selection. The full view zooms to the highlighted spot when available.
Use **Theme Settings → Map Icons** to choose Studio or Original independently
of the controller button artwork. A selected Studio marker uses the menu
accent. Square and Compass use the same activity icon preference.

In New San Vanelona, the game creates an overhead texture locally from the
mounted city presentation and diffuse texture sections. It uses a separate
orthographic pass with a height buffer. It never teleports the skater or
moves the gameplay camera. Each world metre occupies one cell before
filtering. The overview and the close view project markers directly from the
same X/Z coordinates. Missing landscape materials use shaded relief. This
view is static and excludes moving vehicles, weather and transient objects.

The PNG in the save root's `cache` folder is reusable across runs. Its
filename depends on the map recipe version, city stream manifests and
available source archive metadata. A change to lighting, theme or view
does not affect it. If manually editing a tile in place without changing
those identifiers, remove the generated `studio-map-*.png` for that city
to refresh it. The original image is available during initial generation
and when the visual stream cannot be used. Additional worlds with their
own map images keep their existing texture and viewport. The local image
is derived from mounted data and is excluded from the source repository.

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

## Map and Sidekick checks

These PC extensions use the completed minimap frame and the existing
PhoneList maximized state. The audio notification supplies metadata even
when no overlay is visible. The display counter measures presentations
over half a second, and the memory meter samples private commit once per
second on Windows. The timer starts when the interface is initialized.

Focused checks exercised map expansion and selection, UI settings, pin
projection against the texture crop, compass wrap and range filtering,
the phone controller and song notification states. A separate check
verified all 29 symbol masks at four mip levels.

Mounted Windows checks used scratch profiles and muted output. At
Lighthouse Park the career pad held LB on ticks 940–1199 and 1410–1619.
The session bar appeared on each hold and cleared on release in Studio
with HDR and Original in SDR. A second Studio profile with FPS Counter
disabled showed only the song and timer. The gameplay passes covered
Square, Compass and Original. The city PNG loaded from the local cache.
The Own the Spot list kept its selection through Y expansion and return.
The replay diagnostic moved both trim handles and returned to pause. A
diagnostic film win opened the School of Hard Knocks results panel.

The follow-up HUD pass used the mounted Waterfront route. Turning toward
the activity and approaching it showed its bearing beside NE on Thin.
The Studio Sidekick, 12 PM clock, compass and artist-first song bar
reached the screen edges. A separate night pass showed the square map
under the 23:00 clock. Geometry checks covered four aspect ratios and
all ten UI scales, with clock and map stacking after projection. They
do not substitute for display tests on every aspect ratio.

A controller pass chose Studio Sidekick, 12-hour time and song-first
ordering in Theme Settings and returned to Continue Career. A fresh run
using the same scratch settings with Original menus, SDR and inset HUD
showed the Studio controls, 11:00 PM and the chosen song-first order.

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
