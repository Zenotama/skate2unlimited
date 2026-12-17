# Animated custom graphics

Use Edit Skater > Custom Graphics > Add New or Replace and pick a GIF. Equip
the slot through the existing logo or grip menus. Reimport GIFs from older
versions once. Those slots only contain a compressed still.

Keep the AnimatedGraphics folder with SKATER.P when copying saves. Each
animated slot has its own local GIF in that folder. The picker validates
the entire stream before saving. An import can be up to 16 MiB, 4096 pixels
per side, 2000 frames and 512 million total canvas pixels. The existing
profile space limit for poster images still applies. Moving the original
download after importing is fine. A missing or mismatched file falls back
to the poster. Replacing a slot with a still or clearing it retires its
previous animation after the new profile commits.

## Implementation and comparison

The local Community Edition reference snapshot uses GifReader and
play_gif in local_cas_video.cpp. Its December 12 and 13 HANDOFF notes
describe painting grip frames, registering saved grips on startup and
holding a still while adjusting placement.

Unlimited previously read frame zero via the Windows imaging picker or
a single portable decode. The Rust implementation uses image's GIF
animation decoder to compose partial frames, transparency and disposal.
It follows CE's looping and delay convention, including 100 ms for delays
under 20 ms. The clock follows real time. Scrubbing a replay does not
seek the GIF to a recorded frame.

An equipped animated texture owns a worker and bounded channels. The
render thread requests updates without waiting and writes completed mip
levels into the existing binding. Each composition retains its placement,
layer order and static art. Animated layers use a fixed canvas so that
transparent margins and moving artwork do not change the placement.
A live adjustment can show a still until the placement is confirmed or
cancelled. The wardrobe cache does not reuse animated targets as static
textures. The profile stores a poster fingerprint and a local file key in
a separate PC leaf. The native profile buffer size has not changed.

Scope covers custom logo slots on garments, hats, board graphics and grip
prints. Gallery thumbnails, tattoo baking and shared artwork stay still.
This does not add video import, audio, online animation distribution or
new game archive dependencies.

## Release checks

A scratch profile imported a 256 by 128 transparent three-frame GIF
through Graphic 1 > Replace. Its red, green and blue frames had different
durations. The companion matched the 2200-byte original and the profile
stored a 12-byte reference. Separate launches without the picker fixture
showed the changing print on the grip during skating and the deck underside
in Edit Skater. The equipment setup for those checks was seeded in the
scratch profile. Deleting the slot through Edit Skater removed its companion
and returned the slot to Add New. The animated slot and other occupied
slots coexisted. The menu poster stayed static.

Focused Rust tests covered unequal delays, alpha disposal and rewind,
rejection of invalid and oversized inputs, still GIFs and unavailable or
incorrect slot files. These checks used the release dependencies.

The jacket fixture had a non-visible decal. A separate menu-driven check
selected the retail stampable short-sleeve T-shirt, Front, Layer 1 and
Graphic 1. Captures showed all three colours cycling after accepting the
placement. Hats, multiplayer, all wardrobe combinations and long sessions
were not verified.
