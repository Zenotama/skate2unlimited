# Unlimited piercing placements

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
