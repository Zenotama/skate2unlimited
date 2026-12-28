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
visible ground, fence and skater detail at night. Imported maps were
not individually evaluated.
