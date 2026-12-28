# Unlimited piercing placements

## Current Unlimited editor

From Body, open Piercings and choose Ears, Eyebrows, Nose or Mouth.
Left and Right on a location cycle the available shapes and None.
A on an empty location equips the first shape. A on an occupied one
focuses Material. Only the active site expands. Use Down to reach its
controls, then continue past the last control to reach the next site.
Plastic adds a color row. Press A there to open the existing wheel,
A to keep or B to cancel. Size uses the stick or D-pad. Lobe plugs
also expose the Plug and Tunnel control. The NPC shop keeps its own
catalog. The beta wardrobe companion remains required.

The two ear lobes each have Plug, Horseshoe, Stud and Hoop. The second
lobes and helixes offer Horseshoe, Stud and Hoop. The two conches and
traguses use studs. Each outer brow has a horseshoe or hoop, and the
inner brow uses a stud. Each high nostril uses a stud, with a stud or
hoop at the original nostril site. The remaining nose options are the
bridge pair and septum horseshoe. A central upper-lip stud (philtrum)
joins the five existing lip sites. Each retains its own finish and size.

These are PC designs. The new placements reuse the mounted wardrobe's
stud and ear hardware, fitted against the neutral head and tracked
through the existing triangle anchors. Site offsets are estimates.
Anatomy, large plugs and overlapping pieces can still cause clipping.
The metal reflection uses the camera, key, normal and an approximate
sky gradient. Plastic uses the selected tint with a softer highlight.

Existing slot keys and model IDs stay intact. Seven new placements
use keys -3600 through -3606 and -3608 through -3614. The material tag
uses the second base word (1–4), leaving zero for older profiles. RGB
uses the remaining three free words. The first base and highlight words
remain size and tunnel state. Changing only those settings reuses the
skater. Shape changes still assemble the newly selected mesh.

A real-data probe mounted the original game and beta wardrobe, enumerated
54 choices at 26 sites for each gender, tested every finish and checked
size and tunnel fields survived. For each gender it round-tripped all
26 sites together through a scratch profile and removed them individually.
The probe also verified the two sets of save keys were disjoint and
checked the four native lobe hoop IDs against their side's plug anchor.

The male right-ear hoop previously rendered beside the left hoop.
The mounted catalog identifies the left and right models separately.
Each now uses the corresponding lobe anchor, with a winding correction
when the mesh starts on the opposite side. This preserves both original
item IDs. To check, equip a steel hoop on the left and a large gold one
on the right. Rotate the skater through both profiles and verify each
lobe has one hoop. The release capture showed one on each side on
the test head. The max-size plug and tunnel checks also showed
separate reflective steel, silver and gold finishes.

## Two-inch lobe hardware

The editor measures diameter at the wearable sleeve. The visible flares
are wider. The neutral profile has a 4.55 mm sleeve radius and 4.9 mm
outer lip radius. An extension of 1 in the save still means 24.115 mm.
Only the four left and right plug model IDs accept larger extensions.
The slider maps the old units to a 9.1–50.8 mm range. Older Unlimited
receivers clamp the extended values to their previous maximum.

The extra width grows down and away from the jaw. Thickness stops growing
at the old limit. Ear Angle evaluates the attachment once per rigid plug.
The skin stretch requires the stock ear vertex mask. Project the posed
ear onto the plane of the rigid sleeve before clipping the opening.
The interpolated mask keeps the cut off the adjacent scalp and cheek.
Keep a little clearance
around second-lobe, tragus and conch pieces when fitting extreme sizes.

## Editor regression checks

Mount the beta wardrobe, use a scratch skater without a hat and open
Ears. Move to Right Ear and cycle in both directions. None must clear
only this site. Pick Plug and check the slider, Tunnel and all three
metals in profile. The cap uses a rounded shading normal at the outer
edge and at the open bore. Plastic should expose a color swatch value.
Open the wheel and confirm a different color. Reopen it, change the
color, cancel and check the previous color survives.

Move to an empty second lobe. Only its shape selector should remain
on that row. Equip both second lobes and a conch stud, then check the
long labels fit next to the values. Check the independent inner brow,
high nostril, bridge and philtrum controls. Return to the group list.
Repeat with a second skater and check that other sites retain their
selected finishes. These checks target the PC additions.

## Earlier thumbnail implementation

The Skate 2 Beta wardrobe groups piercings under Ears, Eyebrows, Nose and Mouth. Each placement owns its preview, worn state and Remove row. Lip Bottom Middle keeps the original lip model IDs and save keys.

The existing wardrobe archive supplies two LODs and materials for each donor. The mouth uses the three midlip styles and Bridge uses two mirrored left-ear studs. Septum uses the right-ear donor's material and skinning with an open circular barbell mesh, set just inside the underside of the nose with both ends facing down. The saved asset IDs are retained. [Septum placement reference](https://www.piercingbible.com/blog/septum-piercing-questions) · [Facial placement reference](https://www.allure.com/gallery/guide-to-facial-piercings)

The bridge, septum, four side lip positions and both versions of Sammy's brow piercing attach to triangles on the neutral head. Each anchor keeps its barycentric coordinates as the triangle moves, following the head in all three axes. The two bridge studs follow separate points on the nose. The septum also samples two points behind the ends of the barbell, giving the balls clearance on head shapes with less space between the nose and upper lip. Edit Skater updates the retained position buffers and scene assembly applies the same anchors to the saved weights at both jewelry LODs. The jewelry stays rigid and uses the original head skinning. The lip and bridge reflections reverse triangle winding and reflect the direction attributes.

The catalog and skin-geometry probe used the installed Unlimited companion and retail disc data. It exercised entry and back navigation for all four groups, loaded thirteen equipped positions for both skaters from an encoded save, compared the left and right vertex positions at each LOD, and checked that removing one piece preserved the other twelve. An older single-slot lip also resolved as Lip Bottom Middle.

The Windows build was exercised in an isolated copy of the regular Unlimited setup with its 17 companion archives. The game saved all five Mouth placements together with both nostrils, the bridge and the septum on the male skater. It also saved all four Nose placements on the female skater. The bridge studs share the original material and each has its own packed skinning matrices, checked at both LODs.

The morph follow-up exercised Brow, Nose and Mouth sliders with all 18 current companion archives. The saved-appearance probe compared neutral and edited positions at both jewelry LODs on the Skate 2 male head and both female heads. It checked that all vertices of each piece moved rigidly and that the two round ends had a visible gap in the septum mesh.

## Stretched ears

Selecting either beta lobe plug opens Stretched Ear with a size slider and a Plug or Tunnel selector. The sleeve is inset into the lobe and tilted by 0.40 radians to follow the ear. The shader uses the same axis for the tunnel opening and deforms the lobe around the hardware. The diameter runs from about 10 to 26 mm at default head scale, and the lower lobe expands and drops with the jewelry. The left and right settings are stored in their existing piercing records, retaining the original catalog IDs and gender banks. An older plug with no stretch data loads as the smallest solid plug.

The beta plug donors provided the original lobe centers. The jewelry is fitted to the corresponding point on the neutral head and follows face morphs using the same retained anchors as the other piercings. Each piece has two flared lips and a modeled inner wall. Tunnel mode cuts out the center of both metal faces and the intervening ear surface in the character shader. The slider updates shader parameters on the retained skater, so changing size or style requires no new geometry or texture loads. The existing beta wardrobe supplies the materials and thumbnails.

The Windows editor test loaded all 18 companion archives. It exercised the slider and style on both sexes. On the male skater it then kept a 100% left tunnel while saving a 59% right tunnel in the same profile and worn recipe. Side views compared the solid plug and open tunnel at the same size.

## Body Modification follow-up, December 14

The October collection is now below Tattoos in Body Modification. The NPC eyebrow entry remains separate. The closer camera starts on the Piercings list. The retired second-lobe rows are hidden and their saved markers are ignored. Plug stretching uses lower-lobe and depth limits. The septum control scales the jewelry about the top of the arc and leaves the face alone.

In scratch runs with the existing mod archives the root list opened with four categories. The right plug and tunnel were previewed at two sizes and the horseshoe opened a single Size slider. Its range was tested from 0 through 100. Exact jewelry contact still depends on face shape.

## Ear and mouth fitting in Unlimited

Body > Body Shape > Ear Angle rotates the ear around its forward
attachment. The same transform applies to ear jewelry. The lobe opening
is tested in the original frame with a shallow depth cutoff so the side
of the head remains an occluder. Two local subdivision passes split long
edges near each plug before stretching. The retained neutral head and
authored morph deltas receive the same splits. The decoded cache keeps
the original geometry.

For lip and philtrum attachments, use the three skin samples of the
neutral hit triangle. Merge their bone influences by barycentric weight
and use the four strongest for the entire fitting, with the head model's
inverse bind transforms. This keeps each ring rigid as the mouth moves.
An unavailable sample leaves the donor binding in place. The septum's
three choices share a mount and resize about the top of the jewelry.
Ring and Pincher are new generated shapes. Sizes describe visual scale.

The stock multiplayer envelope retains its original per-component limit.
Unlimited reconstructs the extended set from the saved placement markers
on the receiving client with the beta wardrobe mounted. Unknown or
unavailable catalog entries are skipped. No remote meshes are installed.
A saved local replay can carry 26 placements plus an NPC accessory.

A catalog probe round-tripped 56 choices per gender across 26 sites.
A local two-client match restored six and 26 fittings in opposite
directions. The face draw gained 1,483 vertices at LOD 0 and 397 at
LOD 2 on the test head. All six mouth fittings had uniform weights
within each piece, each summing to 255. This checks the binding,
not perfect contact through every facial animation. The editor
preview covered Ring, Pincher, a lower lip fitting and a stretched
tunnel in profile.

## Ear Angle and the stock head

The previous distance mask selected a patch of scalp behind each ear.
For the stock head, the two separate ear islands occupy the lower
corners of the primary UVs. Filter by both UV and rest position. Match
the duplicate positions on the reverse side of the seam before rotating
the rim. The helix pivots farther back than the lobe and bends about
half as far to avoid pulling the top of the ear into a point.
Skinning already reconstructs the fourth weight from XYZ, so
the temporary GPU stream carries the ear flag in the spare byte.
The editor and the live morph upload use the same vertex builder.

A mounted male head had 70 island vertices plus 18 seam duplicates per
ear at LOD 0 and 11 plus 11 at LOD 2. The mask selected 176 and 44
vertices respectively. A regression case includes an adjacent scalp
vertex and both copies of a rim vertex. Third-party heads with different
UVs may need their own mapping.
