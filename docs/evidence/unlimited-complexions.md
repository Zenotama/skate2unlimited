# Unlimited skin and head controls

Edit Skater > Body > Skin keeps the original Skin Color control.
Original uses the stock surface. Natural, Smooth, Sun-kissed and
Weathered share a PC-only 4096 × 4096 linear RGBA8 diffuse and height
atlas. This is a generated material. It does not require a texture pack
or include scans. The device's maximum 2D texture size caps the bake.

## Surface and layering

The stock test head had a 512 × 512 diffuse and a 256 × 256 normal
map. A body draw used a 256 × 256 diffuse. The compute pass generates
64 MiB of skin once per character pipeline, shared between players.
The repeatable fields model pigmentation, vascular color variation,
freckles and pores with height differences around the rims. Two angled
projections in the skater's unposed coordinates cross the UV boundaries.
The shader reduces fine detail according to projected pixel size.

The head includes the upper chest and the back of the neck. In the
mounted test mesh its lowest point was 1.379 m, with the shoulder edge
around 1.44 m. Both draws sample the same unmarked face texture for
the complexion reference, using forehead, cheek and upper chest samples
near (0.500, 0.207), (0.639, 0.395) and (0.500, 0.915). In the overlap band they use the
same pigment, normal strength and gloss settings. Native anatomical
shading and facial landmarks remain outside the band. The selected
color multiplier is applied once before the existing tattoo, animated
decal and injury passes. Their UVs and save records are unchanged.
The material cannot close holes or reconcile vertex normals in
incompatible third-party meshes.

## Controls

Body > Body Shape groups Head Width, Crown Height, Head Depth and
Ear Angle beside Head Size. Focus on those four controls to inspect
the head close up. Undo restores their entry values and Restore Defaults
clears the custom markers for the current gender. The three skull axes
default to 50%, the ear bend to 0%. Face Modification retains its six
original submenus. The editor adds percentage readings after localization.

## Checks

The shader validator covered the bake and all 15 character entry points.
A probe against the release library checked Body Shape order and the
six Face Modification rows. The ear mask checks are described in
[the piercing notes](unlimited-piercing-placements.md).

The release editor reported a 4096 × 4096 RGBA8 bake. Male captures
covered all five finishes, a catalog chest tattoo at three Skin Color
settings, and changing frames of a custom chest graphic across finishes.
The ear was checked from the side and rear at both slider limits and
after Undo. A clothed female editor run exercised color, complexion
and the head sliders. It did not expose the full shoulder join.
