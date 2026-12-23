# Studio menus, travel and skater slots

## Menus

Open **Options → Unlimited Settings → Theme Settings** to switch between
Studio and Original. Both styles offer **UI Scale** from 75% to 120%.
Display lists scale together, with enlargement limited by available space.
Full-screen fades and backgrounds keep their coverage. Studio scales the score, objectives,
navigation, phone and session bar separately before edge docking.
Original keeps the movie artwork.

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
Music Player opens on Ambient, Playlist or Custom. Windows Media in
Custom uses the system's selected media session. Turning it off restores
the in-game source. With the Studio Sidekick, hold LB and press X for
music. Left and Right request previous and next, Down toggles playback
and Up toggles the cover close-up. X goes back and releasing LB exits.
Playback commands depend on the media app's support. The handset fits
the thumbnail inside the screen with black margins. A note appears if
no thumbnail is provided, including for game tracks without artwork.
The Windows session reader keeps its thumbnail in memory only.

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
The Studio clock shows only the time. On the square map it sits inside
the top edge. **Map Location** shows the nearest named travel point at
the bottom. This approximates the location between landmarks. Original
keeps the separate district notification.
The arrow uses motion when moving and skater heading at low speed. The final placement
uses the screen bounds after UI scaling. Turn it off to keep the inset
layout. World markers and central notifications keep their own positions.

### Gameplay and controls

**Theme Settings** offers nine positions plus the default for each of
eleven HUD elements. The square map and its clock move together. The clock
position applies when it appears separately. Panels at the same anchor
stack inwards from the top or bottom.

Studio animates the trick name and score from live scoring frames. The
stance sits vertically at the left and the multiplier has its own box.
The line total and timer have separate space. Challenge captions use the
live movie text, with the target ratio on one line. The Revert Pop cue
follows the theme. Hall of Meat defaults to a score at bottom left and
a monitor at bottom right. A fatal bail flattens the trace over 0.9 seconds.

**Unlimited Settings → Camera Settings** controls off-board auto-centering,
camera-only right stick, Sidekick Zoom, and an idle view with a delay.
First person and Scenic both end on movement or control input. The orbit
and input overrides are local to single-player gameplay. The Sidekick pose
uses the local skater and checks the palette identity. No remote animation
events are transmitted. A button press flexes the thumb during the pose.

Sidekick Zoom engages only at rest. Cover view overrides that preference
until you close it or release LB. Persistent Limb Loss has been removed.
Old preferences cannot carry injuries or control restrictions into a respawn.

**Theme Settings** adds sentence case for list labels, Keycap and Minimal
buttons, Condensed and Wide type, and four accent palettes. Long focused
rows scroll after a pause. Blog entries request a saved career photo when
available.

### Challenge Map

Press **Y** to switch between compact and full map views without changing
the selection. Compact mode keeps the paused world visible around the
framed map and suppresses the original dimmer. Only the full view draws a
solid backdrop. It zooms to the highlighted spot when available.
Use **Theme Settings → Map Icons** to choose Studio, Original, San Van, Port Carverton or Outline independently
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
to refresh it. The challenge map uses the same 4096 × 4096 sheet as the
square map. Each imported world has its own cache entry. The highlighted
game or destination changes the preview before travel. When loading a
sheet for the first time, allow several seconds for local generation.
North stays up. The needle shows the skater's heading on the current
map and the ruler changes with zoom. Skate 1 uses a larger extent for
the remote parks. San Van and Port Carverton are original icon treatments
using the shared symbol atlas. Neither game archive is redistributed.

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

### Randomizing the equipped skater

Press **RB** on Body, Clothing or Board in Edit Skater to roll the
whole category. Enter one of those menus and highlight a row to roll
only that row. The footer shows Randomize where it is available.

- Body covers Skin through Piercings. Gender stays selected.
- Clothing covers Hats through Accessories. A whole outfit gets one
  top selected from all the compatible shirt, hoodie, jacket and
  sweater entries because they share one equipment slot.
- Board covers Decks through Board Width, including tuning and dimensions.

Opening a row ends the randomize shortcut. RB still handles favorites
in the item browser. Eligible installed parts follow the editor's
availability and unlock rules, including linked and modded items. An
empty pool leaves that item alone. Rolls do not purchase items or
overwrite slots. Skater Slots is the last item on the main page.

## Studio game assets and sound

In Theme Settings choose Skate 1 or Skate 3 separately for Menu Font,
Button Icons, Map Icons, Minimap Style, Trick HUD Style and Menu Sounds.
Trick Accent can follow the palette or change with the multiplier.
Menu Sounds also offers the regular Skate 2 effects and Silent for core
navigation, buttons and tabs. Audio Settings has a separate Mute Reda
toggle. His cameraman cues still run for mission timing. Other speakers
and audio baked into movies are unaffected.

The PC port reads the original console archives locally at launch.
Set `SKATE1_GAME_ROOT` or `SKATE3_DATA` to an image or extracted root,
or use the linked Skate 3 installation. The loader also looks for
`Skate1/Skate_1_English.iso` and `Skate3/Skate_3.iso` next to the
game folders. It never writes to those archives. No game data is
included with the executable.

These layouts fit Trade Bold and Futura Heavy, original prompts, icons,
HUD art and selected menu samples to Studio's controls and live map.
The first game's pause samples use the existing menu mixer. The cues
are mapped by action and do not replay the original UI scripts.
Unavailable graphics use Studio or native fallbacks, and missing audio
banks leave the usual effects in place.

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

### Party Play map sources

Setup and Change Game show **Map Source** when any mode has imported
locations, including a Skate 3 link without the optional Skate 1 pack.
Left and right switch among All and the titles with locations for the
selected mode. Confirm the source before selecting the location. The
Skate 1 import currently supplies Spot Battle locations. Linked Skate 3
data can supply Spot Battle, S.K.A.T.E. and Hall of Meat. A location without
a dedicated preview uses the thumbnail supplied by the game.

### Imported radar and Studio gameplay checks

Built the native Windows release and ran the navigation and Unlimited
settings suites against the release library, including the camera page
round trip, Studio-only map location switch, and default-off limb option.
Focused harnesses covered the projected map crop at offset coordinates,
the compass, screen edge docking, clock and session metadata, the two
grip tests and input filtering. A scratch preferences run exercised both
idle views, cancellation, no recentering and the second respawn. The
symbol check verified coverage in all 32 cells at four mip levels.

The local texture probe read the installed content streams for Skate 1,
the three linked Skate 3 districts, Community Center, School, Parkade,
Rob's Fantasy Plaza and Maloof Money Cup. All 20 Skate 1 menu destinations
and 36 Skate 3 spots mapped to painted areas. Four DLC locations had
standalone spawn tables. Maloof provided presentation geometry but no
standalone locator table in the tested mounts. These checks measure
coverage, not street-by-street visual accuracy.

The muted Windows gameplay pass used scratch saves, the production
controller route, scripted pad input, and
the normal presentation restore clock. In a neutral-input run at the
10-second setting, the on-board camera switched to first person. On foot,
Scenic orbited the skater and a bumper press restored the follow camera.
A view override must reach both the visual snapshot and the interpolated
presentation submission. Overriding the snapshot alone left the camera
unchanged on screen. The idle timer measures travel from a resting point
so balance animation does not keep resetting it.

Captures showed Parkade travel with the square map, the clock and district
inside its frame, a close Sidekick view, the right-hand compact map over
the paused world, the full map, Party Play's location photo, and both
Playlist and Edit Playlist in the Music Player. Manual follow-up still
includes a full throwdown spectator turn, saved blog images and the fatal
bail monitor.

On the final build the compact picker and map shared their top and bottom
edges and the prompt strip spanned both outside edges. Captures covered a
right picker at 100% and a left picker at 85% as well as expanding the map.
The Party Play selector regression failed against the old library and passed
with the new library in all three modes, including Change Game. With linked
Skate 3 data and the Skate 1 pack absent, live setup reached Skate 2 Spot
Battle, Skate 3 Campus SKATE and Skate 3 Meat Chute. The photo changes
after the native half-second request delay. Cycling continuously can leave
the last loaded photo visible until the selection settles.


## Map, HUD and media validation

The v3 map cache retains the 4096-pixel bake. The first visit to each
sheet can take several seconds. No generated city texture ships with the
executable. Map probes found painted pixels within four texels of every
menu destination tested in San Vanelona (20), University (10), Downtown
(14) and Industrial (12). This checks the projection at travel points,
not the accuracy of every building or district boundary.

The settings controller test covers returning to the previous playlist
and locking out in-game sources during Custom playback. The phone input
test checks that cover commands consume the marker shortcut and release
cleanly. Other checks cover both handset texture sizes, HUD anchors,
challenge ratios and the full waveform transition.

Muted Windows runs covered the imported city picker, the full map zoom,
a kickflip, an Own the Spot target, a quit confirmation and the Studio
Sidekick. Traveling via Downloaded returned to gameplay with the correct
local map and label at Oliver Elementary in Skate 1 and The Carvatron
in Skate 3. A read-only Windows session supplied a title and thumbnail.
Up displayed the thumbnail on the phone with normal zoom disabled.
Playback commands were not sent to the live media app. The waveform
test sampled 55 frames through the transition without inducing a fatal
bail during gameplay.

## Stable windows and game-of-S.K.A.T.E. presentation

Studio is a PC presentation option. Off in Dynamic Windows uses a fixed
width per panel family. Always largest and Always smallest select the
family's bounds. Custom set size exposes Window Width for a percentage
of that family's standard width, limited by its available space. Fit
content opts back into measuring captions. Height still depends on the
number of rows. UI Scale scales the whole presentation. Gameplay HUD Scale applies
a second multiplier to individually docked gameplay groups. The menu
anchor index preserves the old left and right choices on disk.

Theme previews use independent batches so a long compass or track cannot
resize the settings menu. The preview uses the session map where loaded,
example values for transient information like a running line, and a
nine-cell diagram for placement. The original minimap preview runs a
separate instance of the movie. Stack keeps the trick above the points.
Ticket puts points first. Rail shows the remaining line in segments.
Name only omits points and Off suppresses the Studio trick panel.

The retail HUD movies and the PC layout code provide the following
evidence for grouping. Confidence is high for the named controls. Studio
spacing, sizes and animation are PC design choices.

- Skate 1, `data/fe/screens.big`, `trickdisplay.apt` and its constants
  keep `mcSwitch`, four trick animation clips, line score and line bar
  inside the trick display.
- Skate 2, `trickdisplay2.apt` and its constants separate the score modes
  and multiplier from the trick animation clips. The trick name and line
  timer have separate outro callbacks in `ScoreMovie`.
- Skate 3, `data/big/fedata.big`, has a switch tag and line score holder
  in `trickdisplay2`. The `hudabd` movie has separate set and copy states
  and five name fields. The leaderboard supplies player rows and backers.
- [Community Edition HUD layout](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/hud_layout.cpp)
  groups the trick display and binds the target, leaderboard and trick
  history to different movies. Its visible bounds skip transparent
  vertices. Studio reserves the stance column even while transparent so
  the projected score stays put as Fakie or Switch toggles.
  The [CE history host](https://github.com/driifty/Skate-3-Community-Edition/blob/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e/assets/src/hud_abd.cpp)
  sends separate updates for the list, set trick and copy trick. This
  supports treating a set/copy prompt separately from the history.

In Studio the paired objective and standings panels use one width. Each
side of the objective divider has its own centered text area. The first
turn shows the current zero until there is a target. When a manual scores
without a name event, Studio reads the held ground scorable's localized
label. This leaves the retail event queue, trick recognition and scores
unchanged. The original Skate 2 movies remain the authority for trick
attempts, standings and time. In S.K.A.T.E.
the already-done list and set/copy prompt share the trick position. Player
names and penalty letters use the objective position. The round timer
has its own position. Adjacent widgets sharing a slot stack in draw order.

Studio menu motion and speed affect presentation only. The home camera
uses the settled projection during submenu handoffs. Studio omits the
original dimmer during the map outro. Game Transition can keep the
original white, use the travel renderer's blur, pixelation or black
cover, or skip the cover with None. It retains the original event timing.
Actual travel takes precedence and the online black handoff stays intact.

A round cover uses the same compositing effects as travel but has its
own render state. Setting the travel flag during a round also hid the
interactive results, so the game appeared stuck despite accepting X.
Results now draw over the world effect and yield to Change Game while
that menu is open.

Sidekick body and display surround use independent UV axes measured
against the donor atlas. This is a visual calibration, with medium
confidence. The separate album-art surface retains its existing placement.

### Windows checks

For the Party Play and Edit Skater changes, 24 focused core tests passed
with the original disc image, including male and female category isolation,
shop receipts, manual scoring and Party Play navigation. A separate
14-test harness covered projected docking, target formatting and related
UI controls. The stance test toggles the tag at all three horizontal
anchors and compares the projected score position.

In a muted Windows run with a scratch profile, direct flat-ground inputs
showed Manual at 26 points and Nose Manual at 37. In Skater Slots,
selecting Body twice and then Outfit and Board left the empty slot intact.
The Fun Track Spot Battle at 1440 by 810 showed both cards spanning
x=1130 through x=1417 at 80% scale, with a single zero below Score.
The two-player Spot Battle at Danny's Megaramp ended 1,107 to 0.
Rematch, Exit and Change Event remained visible over Blur. X opened
Change Game and the map source switched to Skate 3.

The release core passed eight settings tests, including a fresh process
per saved anchor. Twelve focused geometry and controls checks covered
window limits and docking. A muted controller sweep at 1440 by 810 held
the settings panel at x=61 through x=602 while switching Clean, Bold and
Condensed with Window Width at 110% and UI Scale at 100%. Captures cover
the live blur preview, minimap selection, original phone preview, a raised
Sidekick, a kickflip and two-player Party Play at Dueling Snakes.
The scripted player did not land a qualifying set trick. The top timer,
left prompt, turn highlight and empty letter slots were visible. A full
history and earned letters still need a successful match.
In a separate 125-image sweep from the challenge map to pause and back
to skating, five fixed points in the sky retained their blue color across
the two handoffs. Captures were spaced about 75 milliseconds apart.

### Catalog shortcuts, imported themes and speech checks

An Edit Skater controller sweep on a scratch profile exercised RB
on all 32 targets (3 categories, 8 Body rows, 11 Clothing rows and
10 Board rows). It opened Skin to check that Randomize disappeared,
then returned through Board Width to the editor root. The test
included the beta wardrobe, tattoos and linked collections. It checks
routing and sample changes, not every compatible asset combination.
The real-data editor tests check both genders and unchanged receipts.

The media probe read 230 textures including the two font atlases.
The menu mixer test exercises all twelve cues and checks malformed
input without an audio device. The cameraman reminder test plays
mission event 4004 with normal gain, the mute enabled and a zero-gain
control. The muted peak matched the control (0.00012015 versus
0.87446 unmuted) and each run sent the ended event at block 798.
These tests require the original data roots described above.

## Skate 1 and Skate 3 HUD layouts

The two themes use their own stage geometry in gameplay and in Theme Settings.
They read the same Skate 2 trick events, score, line fraction, minimap heading,
world coordinates and visibility flags as the rest of Unlimited. The user's
position and scale still apply to each group.

- Skate 1 `screens.big`, `hudcomponents/trickdisplay` places mcLinebar at
  (193, -111.5). The nested strip begins at (103, 586.5), with a 249-pixel
  mask. The badges are separate clips. The authored name transitions at
  frames 20, 32 and 44 move older names above the current name.
  `hud/hud_minimap` supplies an external district label. The local port's
  `fe_minimap.cpp` uses a 128-unit tile scaled by 1.0562, a five-pixel feather,
  a north marker 46 pixels from the centre and eased speed zoom from
  2.8 to 7.5 m/s. Unlimited samples its own district sheet through the
  inverse heading and applies the forward transform to pins.
- Skate 3 `fedynamic.big`, `hud2/trickdisplay2` has a multiplier pivot at
  (164, 604), the stance at (163.9, 604), a score at (230, 562) and a
  separate line holder at (232, 614). The name clips use a 0.8 parent
  scale. The timer masks off quadrants clockwise. `hud2/hudminimap` puts
  a 128 by 128 radar at (1063, 46) with rotating north and stationary
  glass. This style can display without the city atlas.
- The APT and GEO controls were inspected in the mounted game data. The
  code translates the layouts into PC batches and uses mounted fonts and
  images when available. No source game files are packaged. The standalone fallback approximates
  timing, glow, ink, and transitions when the local movies are unavailable. The PC clock and optional
  location label sit outside the radar. Native Skate 2 remains selectable.

Focused validation used a 1920 by 1080 capture with each theme on the
Waterfront. The daylight sequence pushed, popped an Ollie and entered a
Manual, then repeated into a Nose Manual. Both displays retained the prior
Ollie above the current trick. Night runs began a Manual directly. The
Skate 1 map kept its pin layer while the street sheet was being prepared.
The Skate 3 radar showed its compass, player arrow and pins without tiles.
A fifth run opened Theme Settings at Lighthouse Perch and switched both
selectors from Skate 1 to Skate 3. The trick preview showed the changing
timer, Switch marker and 1.5 multiplier, and the map preview changed
shape and content while paused.

A separate local Rust probe exercised both layouts with the mounted fonts
and textures, three stance states, three multiplier tiers and six remaining
line fractions. It checked badge selection, timer visibility and finite
geometry for 108 combinations. The heading, zoom limits and docking tests
passed. This sampled the PC rendering paths without running the original
console scripts or comparing per-frame captures on console hardware.

## Mounted trick animation playback

The PC addition reads the APT, CONST and GEO alongside each trick atlas
listed above. The optional loader checks the stage and required symbol
labels. It compiles the display lists once with the existing APT Timeline,
including inherited properties of moved objects, removal and replacement.
Skate 1 supplied 1,159 frames across its symbols and Skate 3 supplied 1,702.
Both specify a 16 ms frame period. The game reads these files locally.

Skate 2 remains the scoring authority. The bindings advance on simulation
time and select named spans without executing external actions. The three
name slots use symbol 5 in each movie. Older names shrink and move when
a new name arrives. Score corrections leave the slots in place. The
preview supplies its own sequence, multiplier changes and landing facts.
The fixed stage bounds keep animated overhang out of the dock calculation.

- Skate 1 uses root intro, sketchy, bail and outro, ink 9, strip 62,
  badges 50/55/61, stance 75, line score 69 and score 78. The line fraction
  clips the tiled fill in local space. Pulse and the x3 fill loop separately.
- Skate 3 uses score holder 18, score 17 and the three rotating layers of
  16. Its 501-frame timer 49 uses the end label for its playable limit.
  Tier changes drive the background 77 and glow 66. The score and line use
  the mounted glow atlas. The PC renderer pairs Futura Heavy foreground
  with the larger Shadow coverage at a common baseline on bright surfaces.

The bindings translate trigger timing, including the Skate 1 delay before
names fly out. Text sizing, glyph substitution, clipping and PC blending
can differ from the consoles. Clean depends on the existing Skate 3 grading
facts. The preview can demonstrate both grades independently of gameplay.
Native Skate 2 and the other Studio layouts retain their own drawing paths.

The local renderer probe exercised 108 combinations of multiplier, meter
fraction and stance. For each style it also sampled 500 meter positions
and 130 frames each of intro and exit for both ordinary and bail cases.
All emitted triangles had finite coordinates. The first history slot fell
from 1.75 to 1.0 scale in Skate 1 and 1.45 to 1.0 in Skate 3, ending at
178/255 opacity in both. Six frames into the Skate 3 landing labels, Clean
had a seven-unit spread. Sketchy slopes matched -0.019, 0.013 and -0.005
within 0.001. These checks compare selected transforms with the mounted
data. Console script scheduling and pixel parity remain unverified.

Three 1080p scratch-save runs loaded both timelines. The Waterfront runs
linked an Ollie into a Manual, then repeated with a Nose Manual. The menu
run switched themes and showed the filmstrip, timer, multiplier change,
history fade and Clean layers. The Skate 1 Switch label sits close to the
first history line in the three-name preview. A separate probe disabled
both motion slots and repeated the 108 layout cases on the fallback path.

## Studio game presets and module skins

The PC addition **HUD Preset** appears after UI Scale in Theme Settings.
Skate 1, Skate 2, Skate 3 and Studio write individual preferences for the
trick display, accent, map, icons, font, sound bank, Sidekick, objectives
and standings, timer, phone, Hall of Meat, session bar, clock, events and
helper. The UI derives Custom when these choices no longer match a preset.
Existing per-module settings, visibility, anchor overrides and scale still
work. The clock and phone skins use the Studio Sidekick path. Choosing one
of those skins enables that path. The Skate 2 preset selects the original
button, map, pin and sound choices and the Clean Helvetica Presto face.

### Mounted data and bindings

The optional local sources are the same as for the two trick movies.
No new archives or loose textures are distributed. The existing Timeline
reads the APT and CONST display lists, and GEO supplies triangle positions
and UV transforms. The PC implementation selects named tracks itself.

* Skate 1 uses `hud/hud_minimap` at 16 ms per frame. The intro and outro
  spans have 9 and 10 frames. Depth 9 fades the map, depth 11 moves and
  fades the district name, and depth 1 carries symbol 10. Its smag, thrash
  and both states contain the magazine indicators. Skate 2 supplies visible
  magazine pins and their pinch-point flags as a proxy for GetHUDFilmState.
  Symbols 4 and 9 pulse for 40 frames, reaching 1.5 times their hold size.
* Skate 3 uses `hud2/hudminimap` at 16 ms per frame. The hudintro and
  hudoutro spans have 10 and 9 frames. Background 2, compass 10 and glass
  7 use the original geometry. Depths 1, 6, 11 and 13 control opacity.
  Heading, player position, available challenges and pins remain live.
* In Skate 1 trickdisplay, UpdateMultiplier hides inactive badges.
  Only one of 61, 55 or 50 plays on. The score field uses the movie's
  four sequence colours. The mask approaches its target by one fifth of
  the difference per 60 Hz update, with tier floors at 27, 50 and 75
  percent. The x3 bar repeats after its lead-in. This maps Skate 2's
  line meter onto the filmstrip, without a separate Skate 1 momentum meter.
* Skate 3 trickdisplay2 keeps the authored x1, x1.5, x2 and x3 spans of
  fill 41, top 48, glow 66 and background 77. UpdateLineDisplay converts
  remaining seconds to frames at 60 Hz, subtracts 30 and clamps at 500.
* Skate 2 trick style renders the live ScoreMovie inside the Studio dock.
  Timer symbol 56 places unused pieces outside the original viewport.
  Those placements are excluded before repositioning the meter. Preview
  playback uses a separate movie so it cannot change live scores or audio.
* The button crop measures alpha in the decoded DXT5 base level. The
  normal Studio slots now fit the visible art. Skate 1 button_item uses
  numbered shapes, including a D-pad base and separate directional art.
  Skate 2 and 3 use named Xbox button textures.
* The first split panels adapted the original fonts and local artwork to the live
  Studio data and anchors. These include Skate 1's inkbottomright,
  leaderboard, timerhud and medicalbill, and Skate 3's leaderboardhud,
  hudobjective2, hudphonelist and homscoring. The six Skate 3 SKATE
  lettering states use frames from the mounted atlas. Non-Studio timer
  styles default to bottom center, corresponding to the source timer
  symbols at stage y 633. The PC session bar and helper have no console
  equivalent. Styling them here leaves their logic unchanged.

### Validation

Two preference tests covered cycling, persistence, mixed state and
preservation of scale and placement. Local data checks loaded both radar
and trick movies. A renderer probe covered 108 trick combinations with
exclusive badge assertions and 496 radar samples across four headings,
including exit fades and both magazine pulses. Console timing, exact pixel
matching and every challenge type remain unverified.

Seven Windows release runs with scratch saves exited successfully. The
1920x1080 captures covered three gameplay HUDs, two Theme Settings runs
and two Spot Battles. Preview checks included the three 18-button sets,
the transition to Custom, x2 and x3, and the native meter without its
offstage pieces. Both Spot Battles showed a separate countdown below the
skater and aligned score and standings at bottom right. These checks
cover the start of play, not a full match. Confidence is high for the
sampled movie tracks and medium for the PC bindings and panel adaptations.

## Challenge movies and panel palettes

HUD Preset is the first group of style choices under Theme Settings.
Changing a preset still preserves scale, positions, visibility and the
Reda switch. Studio now selects Bold, also the default without a saved
font. An existing saved font wins until a preset or font change.

**Panel Palette** changes the finish of modules whose layout is Studio
or Broadcast. For example, choose Studio for the session bar and Skate 3
for Panel Palette to get the single horizontal glass strip. Choose Skate 3
for the session bar itself to separate music from the row of metric tiles.
The dark backing sits inside the rounded glass on both versions, including
the clock. The pulse has no decorative underline. The Hall of Meat style
preview shows the score and the independent pulse together.

* **Broadcast** uses the alternate layout for eight modules. It pairs the
  Ticket meter and compass with separate objectives, ranks, a timer badge,
  a phone grid, a dotted pulse, metric tiles, a time flag, a numbered
  event feed and a segmented helper.
* **Sideline** uses Rail, Bold, a Skate 1 palette and countdown, and
  Studio layouts for the other split panels.
* Selecting a game for a specific panel chooses its own layout independent
  of Panel Palette. Skate 2 routes to the live display lists described below.

### Local evidence

The optional resources are read from the player's mounted Skate 1
`data/fe/screens.big` and Skate 3 `data/big/fedynamic.big`. The PC renderer
reads placement depths, colour transforms, text rectangles, alignment,
GEO vertices and bitmap matrices. It advances child clips using the
movie's frame duration and clamps a one-shot label before its successor.
Anchors can use a fixed stage rectangle so the dock does not undo motion.
Skate 2 remains responsible for state, input and visibility. A missing
clip restores the prior draw list and uses the fallback layout.

| Module | Skate 1 | Skate 3 |
| --- | --- | --- |
| Goals | `hudcomponents/objectivehud` uses introInitiate, title, score and result slots | `hud2/hudobjective2` uses introCycle, the sized backing and normal objective rows |
| Standings | `hudcomponents/onlinehud` uses player count, intro, position, colour and score. `skatehud` uses intro2 through intro4, name states, arrow and letterS through letterE | `hud2/leaderboardhud` uses intro, the nine-slice frame, focus arrow, rank, score or letter state 0 through 5 |
| Trick history | `hudcomponents/skatetrick` uses the count labels and small text | `hud2/hudabd` uses the low list, count labels, target and attempt |
| Timer | `hudcomponents/timerhud` uses intro, ink, normal and flash | `hud2/hudtimer` uses hudintro, normal and flash |
| Central announcements | `hudcomponents/centralhud` uses the mcMessageText scale intro | `hud2/hudcentral` uses the mcMessageText opacity intro |
| Events | `hud/hud_online_eventlog` | `hud2/hud_online_eventlog2` |
| Phone | `hudcomponents/actionoverlay` supplies the marker sheet and LB paper labels | `hud2/hudphonelist` supplies the maximized rail and two to six label slots |
| Bail score | PC ink and numerical readout. The medical bill's injury choices are a different interaction | `hud2/homscoring` uses intro, startanim and the score badge |

Confidence is high for the sampled placements and medium for the PC
bindings. These are selected tracks. There is no imported script runtime.
The host starts overlays on display, skips the full-screen letter sequence
to play the in-row landing and handles dismissal. Character widths, live
text fitting, history masks, optional team slots, timing between messages
and longer instructions can differ. The session, clock, pulse and helper
are PC designs. No original assets are embedded or committed.

### Menu sound selection

Skate 3's `skater.vlt` class `0x5831CB95F3E90598` gives a name in word 0,
gain in word 1 and a menu splice reference in word 2. The mounted bank
has 202 individual splices followed by clusters. `FindSplice` at
`0x82a7c138` in the Skate 2 audio system resolves these references.
The PC binding looks up the 18 core names at runtime. In the sampled
bank, 202 through 205 are directions, 206 and 207 are accept and cancel,
208 and 263 are X and Y, and 210 is tab. Fade 211 and popup 215 are
intentionally silent sample-zero entries with zero volume. Confidence is
high for these mappings. The Skate 1 pause archive provides samples
without the equivalent named table. The seven choices are an auditioned
hypothesis for navigation, tab, A, B, X, Y and popup.

### Validation

The mounted-data probe checked the objective, leaderboard and bail-score
paths through the full introductory labels. A second probe exercised two
through eight players, Skate 1 letter boards with two through four players,
Skate 3 letter boards, both timer states, announcements, history, phone,
events and score displays. The preference probe restarted between each
of six presets and checked Custom, scale and positions. The audio tests
checked missing data and rendered both banks through the mixer, including
the two silent entries.

Five 1920x1080 Windows runs on the final executable used scratch saves.
Alphabet Yard showed three players with Skate 1 letter rows and two
with Skate 3 rows. A Spot Battle at Danny's Megaramp showed the Skate 3
objective, standings and independent timer. Both theme menus displayed
the phone, clock, session tiles, event log and Hall of Meat previews.
An earlier pass also covered the Skate 1 Spot Battle and the combination
of Studio layout with the Skate 3 palette. These checks covered opening
turns. Full matches, console frame traces and the full workspace test
suite remain unverified. A scratch profile used default hair for an
unavailable part. The test did not alter the installed wardrobe or saves.

## Independent Skate 2 HUD movies in Studio

The original screen controllers continue to receive game updates regardless
of menu layout. The renderer chooses a display list at draw time. Changing a
style does not restart a challenge, construct another live controller or
advance the audio and random queues.

| Selection | Data and draw path |
| --- | --- |
| Skate 2 challenge | Keep the native projection of ObjectiveHUD, TutorialInstructionHUD, LeaderboardHUD (template 0x82fdb848), voting and DPOHUD (0x82fdb888). Keep the original central messages, countdown, throwdown and already-done list on their respective stages. |
| Skate 2 timer | Draw TimerHUD (0x82fdb7d8) with its normal, big and flash tracks. The transparent reference rectangle is centered on the settled timer so docking does not counteract the pulse. |
| Skate 2 tricks, radar and events | Use the live trickdisplay2 matrix, existing original minimap selection and original online event log. |
| Skate 2 Hall of Meat | Keep homscoring mScore, mMetric controls and challenge/normal art. Stage-space mBonus stickers remain independent of score docking. The PC heartbeat is a separate module. |
| Skate 2 phone | Clone the current hudphonelist display list for drawing. Retain mcQuickMenu and mQuickOpen. Extend symbol 75 with its text and button children at depths 14 and 28 for Music and context commands. |
| New PC uses of existing controls | Session diagnostics share the album field of main/chyron. The wall clock uses the two hudtimer labels. The revert cue uses the modified line of hudcentral. These controls have private timelines. |

Session Layout is saved independently of the six preset columns. Single Bar
retains one horizontal strip for track and diagnostics. By style uses the
selected module's layout. The Skate 1 song card uses main/chyron intro,
depths 2 and 11 and the artist, song and album fields. Its clock uses
outlined type. Neither uses the trick corner. The phone uses the two-row
actionoverlay with its spine, then the separate main_mc LB paper for
additional actions. Directional prompts share the button_item geometry
coordinate system before alpha cropping. Helper meters are PC geometry
with continuous progress and fading edges.

### Party Play bindings

Spot Battle updates DPO separately from the sorted standings. Its first
two fields are the current turn and best formatted values. In Studio the
imported game styles read these fields by path before collection can
deduplicate two equal strings or combine them with unrelated instructions.
The Skate 2 native path preserves the game's own initial zero over zero.
The imported styles show just the current score while the best is zero.

* Skate 1 uses objectivehud introInitiate, mcTextScore and mcTextTitle,
  with onlinehud player-count and intro tracks for ranked standings.
  S.K.A.T.E. uses skatehud with the title transform and letter slots.
* Skate 3 uses hud2/dpo intro and mPrimary, mTitle and mParams, with
  individually aligned numeric fields. The leaderboard retains the named
  contest variant, row backers, tintBox, turn arrow, ranks, scores or
  letters. Both imported boards bind colors by player before sorting by
  rank. The table still follows the host game's turn and score updates.

Confidence is high for the sampled display lists and Skate 2 controller
routing, medium for the imported bindings. The imported screens use
selected movie tracks and host data. The full donor scripts, per-tick
reference traces, optional team and secondary DPO states, typography and
outro timing have not been matched. Single Bar, clock, extra commands,
helper meters and pulse are PC adaptations. Donor assets load locally.

## Full front-end packages

Theme Settings exposes four Menu Style choices. Studio keeps its individual
module controls and editable HUD Preset. Original (Skate 2) retains the
existing original renderer and the persisted key `original`. Skate 1 and
Skate 3 select the corresponding style column in a read-only view of the
saved settings. They use fixed default docks, one global UI scale and the
matching phone, sound, map, type and icon families. Only the small set of
shared controls is exposed, including Session Layout and Map Location.
The switch itself writes just the menu choice. Changing a shared preference
also affects Studio. Selecting a Studio preset never changes Menu Style.

The local Skate 1 screens bank has an options picker at (525.1, 211.6)
on a 1280 by 720 stage. Its menu moves from x 545.1 to 505.1 on frames
21 through 43. Those are distinct states. The package samples the opening
paper scale and alpha at depth 9, frames 2 through 11, and uses a centered single column,
with room beside the list for previews and secondary sheets. The focus
arrow uses controls/menupicker, sprite 21 arrow1, the reversed quad from
shape 12 and the three-unit idle oscillation in sprite 14. The background
uses the options paper from shape 19.

In Skate 3 fedynamic, main/core_menu sprite 165 spaces the first six rows
51 units apart. Sprite 164 places icon and text in separate columns.
Sprite 160 labels the action glyphs. The package uses those glyphs for
recognized actions and a text fallback for other rows. Sprite 164 places
the plate, glow and glyph at depths 1, 3 and 5. Its first 20 frames cover
focus and blur. The primary list samples the visible portion of mColumnAnim at depth 74, from y -50,
alpha zero at frame 12 to y zero, alpha one at frame 31. Both movies
advance every 16 ms. Positions are adapted to fit the host menu tree.
The shared dialogs, editor, map and secondary sheets use package accents
and surfaces while retaining their own content and controls. This is a
presentation adapter. The original main-menu scenes, navigation scripts,
all submenus and transitions have not been ported from the other games.
No donor data is distributed.

### Checks and limitations

* A scratch preference test cycled Menu Style, reopened the profile in
  another process with Skate 3 selected and switched back to Studio. The
  original mixed settings files remained byte-identical. A second run
  checked the independent Single Bar setting through all six HUD presets.
* The mounted package test checks both menu timelines, the icon layers,
  key texture IDs, entrance alpha and final transforms. The challenge test
  walks each sampled intro and resolves the bound score and player fields.
* With the three local games mounted, the scripted frontend cycled all
  four packages from Theme Settings and returned to Continue Career. The
  first test script stopped inside Settings and failed the frontend exit
  assertion. Sending Back through the menu stack fixed the test.
* Live checks covered the Skate 1 phone and music page, Single Bar, both
  imported Spot Battle scoreboards and a mixed Alphabet Yard game with
  the Skate 2 challenge, Skate 1 radar and Skate 3 countdown. A separate
  run exercised the original module previews. Captures used a scratch
  save with companion mods and audio redirected to the diagnostic sink.
* The playtests cover initial turns. They don't establish end-of-match
  recovery, every possible module combination, or frame parity. The
  focused Windows checks exclude the full workspace test and lint suites.

## Party Play match checks and package movies

### Mounted evidence

* The Skate 1 `screens/hudcomponents/skatehud` stage holds the large
  letter sequence on depth 113. Its clock starts on a new penalty on a
  specific row. The static letters, flying letter and masked strike use
  the player's own clip and counter. Changing leaders, opening the pause
  menu and rebuilding a leaderboard should not award letters.
* In Skate 3, `hud2/dpo` supplies the objective and `leaderboardhud`
  supplies the rank and player rows. The title uses the measured shadow
  face. The local party state supplies the scores and turn, including
  when a different player's turn is highlighted.
* Skate 1's `mainmenu` comes in via `from_mainintro`. The party card
  follows the rotation and translation of depth 27 of `partyplay`
  (`from_menu`, settled at 225,208). The paper in
  `partyplaypresscontinue` selects the current player. In Skate 3,
  `core_menu` supplies the animated breadcrumb. The two packages use
  their own `sk8popup` frames for dialogs and `endchallengeoptions`
  timelines for the standings. The latter bind the host's live table
  and actions. The first game's title and table follow `mcMiddleInfo`.
* This is a binding to the user's mounted APT, geometry, font and texture
  data. The donor ActionScript and the external results widgets do not
  run. The third game uses a popup for the local pass-the-controller
  prompt and leaderboard glass for its table. A missing required clip falls back
  to the host renderer. Host settings, navigation and specialized editors
  still use Unlimited's controls. No frame-by-frame equivalence is claimed.

* In the mounted Skate 1 results RX2 all 37 texture names are empty.
  In dictionary order the tile sizes match the lexical order of APT IDs.
  Shape 49's offsets 0, 256, 384 and 448 correspond to widths 256,
  128, 64 and 32. Check the entire dimension sequence before using
  this mapping. Named banks retain the ordinary lookup.
* The original timed match could stall with a downed player and manual
  recovery enabled. The local Party Play game now supplies the existing
  turn recovery cap only while the game is active. Network rounds retain
  priority, and the override clears outside the local match.

### Reproduction

Run `tools/test-party-matches.ps1` in PowerShell 7.4 or later on Windows.
Supply `-Executable`, `-Config`, a disposable input profile via
`-SourceSave` and optional `-Companions` as a list of existing BIG paths.
Use the regular game-root variables plus `SKATE1_GAME_ROOT` and
`SKATE3_DATA`. The harness uses the existing native test directory and
private per-case save copies. It never replaces a file in the stage.
The diagnostic drives two players through the same controller. It feeds
pad samples at fixed simulation ticks and allows the original challenge
graphs to determine success, scores, letters and results. The 366-tick
flatground release is calibrated to Campus and this test profile.

Use `-Styles skate1,skate3` to repeat just the two imported styles.
Use `tools/check-party-matches.ps1 -Directory <run>` to recheck the
twelve logs. A timeout can produce a normal process exit and a completion
line. The checker also requires the player sequence, scoring events,
standings and return to an actionable screen. Inspect captures separately.
Keep the audio sink and scratch save settings for repeatable tests.

### Development retention

After the full check passes, the runner registers its numbered captures in
`tooling/source-fork-build/.validated-runs`. For other successful checks
use `tools/development-cleanup.ps1 -ValidatedRun <folder-name>` with
optional `-TestBuild <disposable-exe-name>` for a test-only binary in the
build directory. Running without arguments previews eligible files.
Registration records names, SHA-256 and write times. After registration
by the match runner and on successful Windows release builds, maintenance
keeps the newest two checks and everything from the last seven days.
It ignores unregistered files, links, renamed or changed files, named
comparisons, saves, input archives, the shared stage and installation.
Old registered test builds are written as `test.exe` in a ZIP named with
their hash and verified by reading the member before retiring the loose
copy. The hook skips work if the stage is in use. A cleanup failure does
not change the compiler's exit status.

### Validation and limits

* The two-player sweep completed 12 matches across Original Skate 2,
  Studio, Skate 1 and Skate 3. For each style Spot Battle and Hall of
  Meat completed six alternating turns at Danny's Megaramp. Campus
  S.K.A.T.E. accepted five different sets and counted five missed copies
  over ten turns. All 88 turns used pad inputs. No test injected points,
  letters or completion events.
* The checker verified the next turn after rematches in Original and
  Skate 1, the main menu after Exit in Studio and another turn after the
  Change Game sequence in Skate 3. A separate six-match repeat covered
  the imported styles after the results tile and table fixes. Following
  an ink alignment fix specific to Skate 1, all three of its modes ran
  again. The final executable was tested on those three matches.
* Fifteen focused client tests passed, including mounted frame traversal,
  2–8 row clearance throughout the results intro, the original end
  screens, and menu bindings. Twenty-one core checks passed, including
  recovery, Party Play setup and mounted challenge operations. A scratch
  cleanup fixture verified the age window, protected runs and names,
  changed-file checks, busy lock, repeat execution and ZIP readback.
* Coverage excludes a frame-synchronized comparison against console video,
  three and four local players, other venues, online play and the complete
  workspace test and lint suites. The accelerated diagnostic controls
  do not benchmark normal play speed. The rendered result controls use
  Unlimited's action list, including a numerical score column.

## Specialized menus in the Skate 1 and Skate 3 packages

The PC menu selection gates these layouts. Choosing individual HUD styles
in Studio keeps Studio's menu flow. The native Skate 2 path is unchanged.
No additional archive is distributed. The importer reads the mounted
Skate 1 `data/fe/screens.big` and Skate 3 `data/big/fedynamic.big` under
the same conditions as the existing package assets.

* **High confidence** for the sampled display lists. The PC client reads
  APT/CONST labels and placements, GEO shapes and RX2 dictionaries for
  15 Skate 1 and 17 Skate 3 screen and control movies. The map list sits
  at depth 32 of `mapscreen/from_other` and depth 17 of
  `challengemap/intro`. The map itself travels with depth 1 or 3.
  The guide uses `tricktutorial/from_game` and `trickguide/intro`.
  Skate 1's `sidekick/from_game` at depth 11 contains its own moving
  lid. Song and artist fields come from `musicmenu` and `playlistedit`.
  Skate 3 uses `musicplayertest`, including the on/off and speaker
  sprites, and the separate panel and tabs controls.
* **Medium confidence** for anonymous Skate 1 dictionaries. The map,
  unlock and sponsor banks have 118, 79 and 84 images respectively.
  The importer pairs the entries with the lexically ordered bitmap IDs
  only when both counts match the expected bank. The mapping has not
  been verified individually for every image.
* **PC adaptations** include registration inside the Sidekick display,
  the portrait editor housing, four-column thumbnail navigation, expanded
  controls, line wrapping, the surveyed map and content from Skate 2.
  A live batch is transformed from the final pose into the current pose
  of its parent, preserving the host's UVs and selection. The entrance
  stops at the label boundary. This does not execute foreign scripts or
  reproduce every exit, nested clip, mask or selection transition.
  Shared layouts cover pages without a direct counterpart, including
  Unlimited settings and online extensions. Missing movies can fall
  back to the existing package presentation.
* To check mounted data, run `mounted_specialized_menu_movies` with both
  external games configured. Run `mounted_specialized_layouts` twice in
  separate processes with the Skate 2 data and a scratch save directory,
  setting `skate2-menu-menus.txt` to `skate1` and then `skate3`. These
  ignored tests check the loaded tracks and representative bindings.
  Finite textured vertices do not establish console frame parity.

### Release checks

The two mounted profiles each exercised 22 layout cases. Thirty focused
client tests passed, including the original map, signup, tutorial, photo
and results paths. Live checks used a 960×540 window, seven companion
archives, a scratch profile and the existing test wardrobe. Both packages
showed their own Free Skate and Edit Skater layouts. Both map runs selected
a location and returned to visible gameplay. A second pass checked the
nine-row Body page and the Skate 3 map's separate prompt area.

For the music check use the `main-menu-freeskate` controls demo with
`SKATE2_DIAGNOSTIC_MUSIC_PLAYER=package` and
`SKATE2_DIAGNOSTIC_MUSIC_PLAYER_END=3600`. Use a scratch save with custom
music disabled. The demo waits for the source screen, selects Playlist and
requests the edit list without switching any song on or off. Both live
runs reached the edit list on the final build. The other live runs preceded
the source-selector refinement. The playlist footer retains the generic
Change prompt alongside the page-specific action hints. These checks
exclude remote sessions, a full career, the complete workspace suite and
frame-synchronized console comparisons.

## Package menu motion and navigation

Select the complete Skate 1 or Skate 3 menu package. These bindings read
the local movies from the mounts described above. No donor textures or
scripts ship with the executable.

* Skate 1 `mainmenu` places the live action list on `mMenuPicker` at depth
  54. The city, fence and stairs retain depths 27, 42 and 50. The destination
  selects the forward and return labels for Free Skate, Party Play, Extras
  and the Sidekick. The host Options branch shares the Extras route.
  `pause_options` carries the ink backdrop, snapshots and separate title. The
  640 by 480 `menupicker` control supplies the squash, arrow kick and idle loop.
  Free Skate uses `mcMenu` at depth 19 and both image holders. The world
  controls sample the forward and reverse labels of sprite 90. Security
  occupies an additional row. The right page holds the live preview,
  skater and location options.
* Skate 3 `core_menu` uses the title at 43, category movies at 50 through
  66, and column at 74. Sprites 79 and 164 provide the paired selected
  and unselected animations. Left and right or the bumpers switch main
  categories. Up and down step through all actions in category order.
  The debug category stays hidden. The pause crossbar retains the host
  action IDs and groups them as described below.
  The shared `menu_part_glow` animates the selection light. The fills
  stretch independently of the caps. The store and Mods share the DLC
  list and description placement. Local Party Play uses the Free Skate
  panel because the host game setup does not have a matching donor screen.
* The UI tracks the movies drawn in each frame separately from gameplay
  state. Closing a page releases input immediately. Its retained draw
  batches follow the exit label at the movie's frame rate. An interrupted
  exit is discarded when that screen reopens. Changes of package or
  viewport clear the retained layers. A change to an option value alone
  does not restart a page. The player samples the root placement and
  opacity of the last rendered children during exit. It does not execute
  embedded code or advance nested child timelines after removal.
* Layouts still use localized host strings, live values and host routing.
  PC-only actions, footer bindings, paired views, and menus without a
  matching movie can use fitted presentations. The underlying host
  camera and input gates remain in effect. The checks below do not establish
  frame-by-frame equivalence.

### Checks for this revision

`mounted_specialized_layouts` now steps a deterministic clock through
navigation, interrupted exit and expiry on both mounts and exercises all
seven Free Skate positions. `core_menu_reaches_every_action_and_reverses`
checks the main navigation order in both directions. The live return
check uses `main-menu-freeskate` with `SKATE2_DIAGNOSTIC_FREESKATE_BACK=1`
and the screen-only cutoff unset. Both packages logged a visible main
menu with selection 0 after Back. The host creates a fresh picker on
return from Free Skate, Online and Party Play.

Release validation covered the two mounted layout runs, 30 focused
client tests, and the isolated navigation test. The final build ran
map teleport and the Free Skate return for each package with the
companion mods and scratch saves. Party Play Back and music playlist
editing were checked in both packages before the final pause contrast
and icon adjustment. No complete career or workspace-wide run was made.

## Comparing the two front ends with the mounted menus

### First game

The main screen was missing a layer. The main script at 0x822 creates
`gBackground` at depth 12, then at 0x82b loads `screens/main/FE_root`.
The main menu's `EnableBackground` call at 0xd20ac is separate from the
moving city, fence and stairway. Read this control for the front page,
options and extras. Leave the pause ink over live gameplay.

The instance scripts in `mainmenu` (0xd2d78), `pause_options` (0x1b1f4),
`main_options` (0x3709c) and `extrasmenu` (0x2d278) define these bindings.

| Page | Rows | Arrow | TradeBld colors, normal / selected |
| --- | ---: | --- | --- |
| Main | 8 | arrow1 | #78864A / #36420D |
| Pause | 8 | arrow2 | #C3BCA6 / #FFF991 |
| Options and extras | 10 | arrow1 | #78864A / #36420D |

The four colors come from ScreenManager at 0x27f4–0x2832. The picker
targets 50% at 0x4c13 and 80% at 0x7622. The PC renderer uses those
proportions with fitted pitch and a contrast edge. It interpolates over
ten movie frames using the authored speed as a duration approximation.
Its scrolling window keeps the extra PC actions reachable.

### Third game

The recovered TU3 category and item descriptors (0x8302751C and
0x83027558) and the retail menu table tests distinguish the Career and
Free Play lists. The Career accessors at 0x825E8368 and 0x825E8380
read different tables for the categories and the rows. In the mounted
`core_menu` script the loop at 0xc4ff hides unused categories. The
`UpdateColumn` function at 0xc5dc queries the current option, sets the
category title, triggers its bounce and binds only that category's rows.

Use the order Single Player, Multiplayer, Create, Learn, Options. Omit
columns without enabled destinations. Map, Profile and Blog map to the
offline column, Replay and Edit Skater to Create, Trick Guide to Learn
and Game Settings and Quit to Options. Live challenge actions use the
same host eligibility rules as before. Left/right and trigger presses
change columns on pause. Up/down continue into the adjacent populated
column when the current one is exhausted. This wrap is a PC choice.
The nine startup actions still belong to Unlimited. Unsupported online
services and extra donor destinations aren't offered.

Character 163 imports `controls/menu_part_text_hilite` on the 640 by
480 control stage. Bind sprite 45 at the live row's depth 9. Its script
sets the glow length from the measured title at 0x74d1, shows the three
lights for selected rows at 0x7730 and specifies the on, off and disabled
colors at 0x7924–0x793a. The text uses the mounted Futura faces with the
two flicker timelines. Composite both glow passes behind the title
and add a contrasting edge because the PC glyph atlas has filled centers.
In the first comparison the inner layer washed out Challenge Map over
bright sky before the dimmer finished. If this control is missing, keep
the fitted row text.

### Navigation and rendering checks

The isolated pause controller suite passes eight tests. A separate
Skate 3 scratch-profile run exercised all nine StartHub variants with
Replay available and unavailable. It walked every enabled row forward
and back and compared left and right navigation with the populated
columns. The mounted layout test binds both first-game arrows, the
front background, the imported third-game title, the 300-frame outer
flicker track and the supported pause columns.

Live diagnostics use the existing Free Skate Back test, map teleport
and the music package path through the playlist editor. They check
routing, not reference-game frame alignment. Unverified areas include
the original games' camera scenes and controller repeat rates, the
first game's letterbox and skater cutouts and the third game's nested
subcolumns. No full career or workspace-wide sweep was run.

Both packages reached playlist editing, returned to gameplay from map
travel and reopened the main menu after Free Skate. The final contrast
pass repeated Skate 3 map travel, the Skate 1 Free Skate return and
the crossbar-to-settings path. Periodic captures at 0.12 seconds from
44 seconds in the music diagnostic showed Single Player, Create, Learn
and Options with separate lists before the settings page appeared.
Both mounted layout cases and the 30 focused client checks passed.

## Front-end motion and nested controls

The evidence here comes from the local games' APT actions, display lists,
GEO and RX2 tables. Offsets below are action offsets in the named movies.
The runtime interprets none of the foreign script. All artwork is read
from the mounted data. The PC controller continues to own the selections.

### Skate 1

* High confidence in the opening's frame order. In
  `screens/main/mainmenu_intro`, frame 2 enables the background.
  Frame 241 reports IntroComplete at 0x31c08. Use the 33 ms frames from
  `from_other` to the callback and then `to_mainmenu`. The unnamed RX2
  contains 158 entries, paired with the 158 distinct nonzero GEO texture
  IDs in filename order. Skip the opening on navigation. Hand off to the
  16 ms `mainmenu` street, including the rear layers at depths 1 through 20.
* `mainmenu` sets the title and two button hints at 0xd1b50–0xd1ba2.
  The letterbox uses its own intro and outro on the child at depth 1.
  Carry text with the two paper strips at depths 4 and 1. The shared movie
  stays alive on Free Skate, Extras and Options. The PC labels use ink
  over the light paper. Their typesetting is an adaptation. Sidekick
  registration at 0x129c8–0x129d4 enables the backdrop and turns off
  the letterbox.
* Update at 0xd1c08 and 0xd1c38 waits 60 ticks before the active label
  and 120 ticks after completion. GetNextSkater at 0xd1d54 cycles five
  clips. The branch at 0xd1c55 puts the third and fourth behind the
  steps. Landing actions on frames 140, 150, 144, 144 and 136 respectively
  start the five-frame twitch in the city, fence and steps. The regular
  loop returns at frame 300. The PC B shortcut advances the visual reel
  only. Its mapping to the original Change Skater prompt and using a movie
  tick for each Update are medium confidence.

### Skate 3

* `screens/main/core_menu` runs intro through frame 5 before
  SetCategory and gotoAndPlay at 0xc5cc–0xc5d5. The welcome animation
  belongs to mProgressionPanel at depth 1, the negative-tier branch
  near 0xc120. Unlimited has no team sales progression. The camera
  behind this stage is still the host scene. No console 3D spline has
  been identified in these screen controls.
* `screens/options/options` enables the dimmer at 0x15d0. CreateOptions
  (0x1047–0x13fb) attaches items under mContent and advances by the
  previous item's GetHeight. The 640 by 480 highlight_option,
  highlight_selector and highlight_slider movies give heights 36, 58
  and 72 at 0x1158, 0x18be and 0x11db. The slider uses ten bars.
  Rebuild rows in place on drill-down. Selecting control types from
  the host link and percent fields, scrolling extra rows and fitting
  the text are PC adaptations.
* `screens/main/freeskate_options` disables centering at 0x924. Its
  content size is 260 by 204 (0x10a6, 0x10ae). Place traffic,
  pedestrians and AI skaters at mContent depths 67, 33 and 1.
  The adjacent preview and host-only choices have no direct equivalent.
  The crossbar's mSubColumn instead queries GetNumSubOptions and
  GetSubOptionName at 0xc94f and 0xc97c. Dedicated options screens do not
  establish that an action has suboptions. This pass leaves that routing
  unchanged.
* Medium confidence in sequencing. ScreenTransitionManager distinguishes
  waiting for an outro from playing an intro. On direct front-screen
  changes the player holds the incoming track for the duration of the
  departing label, computed from its own frame period. Shared chrome,
  dialogs and same-stage content changes do not use this delay. The
  renderer retains outgoing batches until the next section has taken
  its snapshot. There is no global input delay.

### Validation scope

Both scratch package profiles passed `mounted_specialized_layouts`.
The fixture advances a deterministic clock through the first game's
opening, street and skater change, checks all seven Free Skate choices
and renders mixed third-game options. The focused group passed 31 checks.
The larger Original-profile marker UI run passed 79 of 81 checks.
The Edit Skater filter label and objective literal assertions failed.
The latter expects a blank where the existing imported challenge
localizer explicitly returns literal text. The original settings sound
test passes with the Original profile and fails with Studio selected.
A separate settled-controller probe exercised cancel at the root and
inside the DLC screen in all four menu profiles. It checked that the
request count changed only at the first game's root and the selected
row was preserved. The probe excluded camera construction and the
local reel constructor. The mounted fixture separately checked the
request's visual effect. These checks do not establish frame-for-frame
console parity.

Four silent Windows release runs used scratch profiles and saves.
Free Skate returned to MainMenu in both packages and both music
routes reached the playlist editor (visible, Edit at diagnostic 3300).
Captured frames cover the street opening, the world controls with
eight illuminated Traffic bars at eight, and the Settings to Music
transition including the rotating Sidekick.

## Skate 3 front-end camera and nested Skate.Reel

### Camera evidence

High confidence in the mounted track identities and sampling. The disc
scene directory in miscboot, data/scene/scene_000.bin, has thirteen
front-end records. Each has a big-endian scene hash at +0, type 1 at
+4, and name at +40. The same hashes identify first takes in context
0x80000006 of scene.big's data/scene/ice_000.bin. Read them with the
Skate 3 element schema including the insertions at 102 and 106.
The existing world-camera sampler handles the SPACE controls, lens
and orientation. Use the same time for the user channels and projection.

| Disc scene | Key | Duration in seconds (rounded) |
| --- | --- | --- |
| From Boot To PressStart | da792ba5 | 1.889 |
| From PressStart To MainMenu | 30a969ab | 3 |
| From Game To MainMenu | 3dcbc1ca | 1 |
| From MainMenu To FreeSkate | 3ad9cfca | 2 |
| From FreeSkate To MainMenu | ad533c2a | 1.525 |
| From MainMenu To PartyPlay | 25aa8f76 | 2 |
| From PartyPlay To MainMenu | 8c14ddd6 | 2 |
| From MainMenu To Extras | 2b361307 | 2.005 |
| From Extras To Mainmenu | f0a38de7 | 1.678 |

The comparison probe evaluated the camera matrix and lens at 121
evenly spaced samples per take including both endpoints. The maximum
absolute difference from Skate 2's matching world-camera samples was
zero for all nine. The common MainMenu endpoint is near
(-2656.08, 107.14, -37.08) in world coordinates. Keep the matching
front-end set, lights and particles loaded for these paths. An arbitrary
district spawn would leave the camera outside its scenery. All four
remaining records (FreeSkate to Game, Game to PressStart, MainMenu
to Game and PartyPlay to Game) require player space and were stationary
across the probe. The 58 context 0x80000007 flythrough groups match
challenge, park, billboard and test names in the directory. There is
no verified crossbar route to those shots.

Medium confidence in the PC bindings. The disc contains the tracks.
A matching live console call sequence has not been established. The
crossbar remains responsive while the independent camera clock samples
the linked data. Boot leads directly into Enter. Return is for a new
front end from gameplay. A route finishes at a common endpoint and
carries overshoot into the next take, using the latest requested screen
if input changed during playback. The Extras shots follow Extras.
Opening the local media browser keeps the camera at home. Pause retains
the skating view. If linked cameras are unavailable, the previous
Studio scene remains the fallback.

### Nested navigation

High confidence in the disc descriptors. At 0x82fcb7a8 the item records
are 20 bytes, with name, label, icon, signed sub-option type and help.
Item 9 SkateReel has type 3. At 0x82fcbbd8 the four label pointers
are 0x822034c0, 0x822034e4, 0x82203504 and 0x8220352c, in order.
The Career Create row at 0x82201b08 includes item 9 after ReplayEditor.
Options at 0x82201b48 contains GameSettings, MusicPlayer, Extras and
SignIn. Items 4, 27, 28 and 34 use type -1. Keep their own screens.
The Unlimited front hub combines supported actions, places Party Play
under Multiplayer and omits empty columns. Other sub-option owners
(park editing, contacts, host controls, help tools, online team and
party invitations) have no corresponding host crossbar action here.

The core_menu movie creates its secondary picker under mColumnAnim
at depth 73. InitializeSubOption at 0xc923–0xcadc clears the picker,
adds the returned labels in order, sets the current index, enables
wrapping, updates, positions the picker and hides parent text and
help. At 0xce11 and 0xce18 the constants are 30 for line spacing
and 50 for horizontal offset. Clamp the parent row Y minus half
the list height minus six to the top of mColumn. Bind the mounted
picker's text slots to the highlight movie. The PC version keeps
the two community labels dimmed and wraps between the two working
local browsers. Back restores the current media type even after an
X toggle, then returns to the parent icon. Other menu packages keep
their direct local browser.

### Reproduction

Retain the shake context in file order when reducing the camera set.
Some tracks reference it by index. Without those dependencies the
sampler rejects the set and the fallback scene masks the problem.
The mounted regression checks all 1,089 world-camera and playback
samples. The routing test changes destination twice during a move
and checks that the fractional time survives both joins.

With the third package and linked game selected, run the live controls
demo `main-menu-freeskate` with `SKATE2_DIAGNOSTIC_CROSSBAR=1` and
`SKATE2_DIAGNOSTIC_FREESKATE_BACK=1`. Expect ICE true, folder 0,
folder 1, local photos, folder 1, folder 0, local replays, folder 0
and finally row 1 without a folder. Use `SKATE2_TRACE_FRONTEND_CAMERA=1`
to compare camera positions on separate Free Skate and Party Play
round trips. The album test opens browsers only and leaves media alone.

The release checks reached both local browsers and returned to the
expected selections. Free Skate and Party Play reached their respective
disc endpoints and returned to the common home position with their
rows selected. A separate pause test reached Music Player and Playlist
Edit. Extras and return from gameplay were sampled in the route harness
only. These checks establish host behavior, not a console timing match.

## Music and marker input

With LB held, press X to open Music, hold Down, press X to return, and
keep Down held. The old build set a marker on return. Releasing Down
and pressing it again set a second marker. The fixed build recorded zero
and then one successful placement. Test ticks were LB 30-189, X 55-59
and 105-109, Down 80-137 and optionally 150-162. The input filter keeps
each music direction consumed through the handoff until it is released.
Other directions work independently. Releasing LB clears the latch.
