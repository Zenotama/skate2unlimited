# Unlimited night lighting

The remastered clock now adds a cool diffuse hemisphere at night.
The fill depends on surface orientation and keeps the baked occlusion
detail. Character irradiance receives a matching contribution.
The night grade lifts shadow detail for baked surfaces that skip
dynamic city lighting. It attenuates that adjustment for bright
pixels and warm lamps. The daytime grade, clock and skybox choices
are unchanged. This is an Unlimited lighting design.

## Reproduction

Use the same scratch profile with the remastered clock held at 00:00
and 12:00. Run the idle controls demo at Waterfront and set
`SKATE2_DIAGNOSTIC_SPAWN_LOCATION=F_SVM_CougarMountain` for the darker
route. Compare the same capture time with the previous executable.
The character and final-pass shader validation covered 15 and 5
entry points respectively.

A 3840×2160 release comparison used the second frame sample at 3.1 s
and the same pavement region (1300×420 at 120,1610) in each frame.
Mean 8-bit Y from FFmpeg signalstats increased from 38.13 to 47.70 on
Cougar Mountain at midnight and from 66.32 to 71.55 on Waterfront.
Waterfront at noon measured 174.57 and 174.78. These are single-frame
comparisons with some simulation variation. The scenes showed more
visible ground, fence and skater detail at night. The first pass covered the original city.

## Intensity

The Night Ambient slider in Lighting Settings sets a 0–200% multiplier
in five-point increments. The default is 100%. Only the additional
nighttime fill is scaled. Moonlight, practical lights, sky selection and
time of day stay independent. The existing clock record accepts an
optional trailing ambient offset in slider steps. Adjusting the slider
does not reset a running clock.

At midnight, separate release runs at Matrix Plaza (Skate 1) and
The Carvatron (Skate 3) compared 0% and 200% with dynamic skies.
In the ninth 3840×2160 captures, a 2800×500 lower crop at (500,1620)
measured mean Y of 30.90 and 31.47 at Matrix Plaza, 48.59 and 67.35 at
The Carvatron. Both high captures showed more visible skater detail.
The demo and streaming varied between runs, especially the ground
at Matrix Plaza. These are observations, not calibrated exposure ratios.
