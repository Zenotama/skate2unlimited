# Online input, city markers and the linked Skate 1 sky

## Behavior

The online front end continues to simulate gameplay. Its D-pad was removed
by the local gesture filter before the front end saw it. Disable the custom
mask for the hub, a modal popup or an open walk-up picker. Sample the picker
before clearing its per-frame visibility flag. The gesture player still sees
the button state for release tracking.

The city builds public markers only for active, entered skaters in the
full-city lobby. Spectators and offline players have none. The index skips
Freeskate, leaving its destinations in travel and normal matchmaking.

With a linked city and remastered lighting, **Lighting Settings → Skate 1
Skybox** chooses Dynamic (default) or Skate 1. This is local to the sky
pass. The original dome uses its original texture and glow. The dynamic
dome samples the shared solar and cloud program. The fourth view-dot-light
component carries the choice without changing the clock or the other three
components. Vanilla lighting retains the source sky.

## Reproduction

Use a scratch profile for each run. Send game audio to the null device.

* Offline, travel to the Hall of Meat spawn at (1136.2241, 207.0484,
  -1165.9891) and the Mega Compound start at (1124.5449, 207.55707,
  -1170.6874). Expect no public markers or public joins.
* Host All of New San Van on loopback at Mega Compound. With the Unlimited
  gesture set equipped, press Back, Down, Down, Up, then B. Gesture input
  should resume after closing. For a scripted run use
  `SKATE2_DIAGNOSTIC_LIVE_BUTTONS` with semicolon-separated
  `completed-frame:hex-mask` entries. Hold each press for four frames.
* Link Skate 1, start Free Skate at Matrix Plaza and compare both domes
  at static noon. Switch back to Dynamic at 19:00. Check the skater,
  buildings and sky separately.

The development pass found no public events offline and 102 challenge
starts in the city with no Freeskate entry. The linked map displayed
different domes under the same daylight, then a dark dynamic sky at
19:00. The shader check validated all 39 linked effects and the shared
Skate 2 sky in both linear and gamma configurations.

The combined build's loopback test used the Unlimited set. Up triggered
Taunt A before opening the hub. The highlight changed while the hub
was open and there were zero custom gesture starts in that interval.
Left, Down and Right triggered Taunt C, Taunt B and Dance D after closing.
This check exercises the client's input priority, without a public sign-in.
