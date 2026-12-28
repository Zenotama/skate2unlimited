# Unlimited board hardware

Edit Skater > Board has independent Riser Pads and Deck Rails controls.
Both default to None. The choices use the skater's board customization
records, separately for each gender. Changing either rebuilds the fitted
deck from the original mesh. No external assets are required.

The risers use 1/8, 1/4 or 1/2 inch thicknesses. They lift the rendered
deck over the fixed truck baseplates. The pads sit at the two truck
centers, about 230 mm each side of the deck center. The slide rails
follow the higher underside near the edges, 67 mm either side of the
centerline. Each has a beveled sliding surface and four metal fasteners.
Both are generated in the deck draw and use its skinning and lighting.
They are cosmetic. Physics, wheel clearance checks, rider animation,
grind contacts and wear accumulation retain existing behavior. The
fit targets the standard single-draw decks. Nonstandard multi-draw
meshes retain their original geometry.

With both accessories enabled on a test deck, the mounted scene
added 480 vertices each at LOD 0 and LOD 2. The index ranges stayed
inside the draws. The editor showed red, black and lime rails with
the deck graphic visible between them.
