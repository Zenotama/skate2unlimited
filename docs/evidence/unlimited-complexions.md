# Unlimited skin and head controls

Edit Skater > Body > Skin has separate controls for skin color and
complexion. Original preserves the stock material. Natural, Smooth,
Sun-kissed and Weathered are new procedural surface treatments.
The catalog contains light and dark pigmentation and normal-map
variants for body build. These controls are PC additions.

A test skater's face used a 512×512 diffuse and a 256×256 normal map.
A skin material on the body used a 256×256 diffuse. The shader uses
cubic reconstruction for close views and evaluates detailed pigment,
pores and small folds at the visible pixel footprint. The same 3D field
continues across face and body UV islands. It changes both surface slope
and specular response, fading details out as the view recedes. This
retains underlying artwork, anatomical features and the animated tattoo
upload path. It cannot recover lost detail from an original photograph
or close geometric gaps in custom meshes. There are no downloaded skin
scans or external texture packs.

Body > Face Modification includes three axes in addition to Ear Angle.
Head Width and Head Depth change the upper head around a neck transition,
leaving the separate eyeballs in place and tapering deformation at the
sockets. Crown Height affects the upper skull. Neutral is 50% on each
axis. The body editor's existing uniform head scale remains independent.
The renderer uses one bind-space transform for head, hair, beard, hat,
glasses and piercing geometry. Percentages are added after localization
on the Edit Skater slider and morph rows, before the menu style is drawn.

In the release editor, compare the same head across the five choices,
then increase the head controls and rotate the skater. The surface
comparison showed the clearest pigment differences in Sun-kissed
and Weathered. Natural and Smooth are deliberately subtle.
Studio reserves the right side of the label column for the numeric
reading so it stays visible while an unusually long label scrolls.
