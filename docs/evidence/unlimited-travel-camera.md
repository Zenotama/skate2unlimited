# Unlimited location camera

This is a PC presentation feature. Offline location selection and Time Travel
request an overhead camera move when the window has a retained gameplay
frame. Normal front-end startup, party and network play, challenge retries
and headless travel keep the original presentation protocol.

The client holds dispatch during departure. The original camera rises for
0.85 seconds, pitches down and pans along the horizontal line to the requested
world coordinates. Altitude uses the higher endpoint plus 88 to 283 metres.
The pan takes 1.32 seconds plus any wait for streaming. At its midpoint
a radial blur and opaque mist conceal the map change. The native fade still
receives presentation acknowledgements. The renderer hides its overlay and
the normal HUD during flight.

After the session publishes the new skater, the lens continues the pan and
descends over 0.85 seconds into the current gameplay shot. Projection rows
rotate with the camera basis, preserving the native lens and depth planes.
There is no new gameplay camera owner, teleport implementation or save key.
Cross-city coordinates belong to their respective maps. The mist hides the
handoff between them. The camera has no route-specific collision avoidance.

## Checks

The camera test checks the exact endpoints, full cover under a delayed load,
overhead projection and midpoint position. To exercise the real stream path,
use the main-menu-gameplay controls demo with SKATE2_DIAGNOSTIC_TRAVEL_TICK
set to 1180 and SKATE2_DIAGNOSTIC_TRAVEL set to 971.1687,185.5844,-894.0562,0.05.
SKATE2_TRACE_DRAWN_SKATER logs the flight phase, hips, opacity and rendered
camera. Check departure, cover, publication and return in order. Use a scratch
save and the usual game data.

Both lighting modes completed 900 ticks on the Waterfront to Top of the E
route. Captures showed the lift, pan, opaque midpoint, descent and restored
HUD. In a separate Skate 3 physics run, travel to 1155.936,98.98,-373.109
at tick 1180 followed by LB+B at gameplay ticks 627 and 782 completed all
three flights across Skate 2, Skate 1 and back. A second request during an
existing descent can reuse the covered midpoint instead of a fresh takeoff.
