# Wardrobe and style changes

Open a compatible jacket, button shirt or zip hoodie in Wear Styles. While that style is on, browse T-Shirts to preview and choose the inner material. None uses the skin torso underneath. To replace the outer layer with a standalone tee, remove the outer garment first. Shirt Tint adjusts the inner cloth independently. This transfers diffuse artwork onto the fitted lining. Shirt cuts, custom graphic layers and shirt-specific colour filters do not transfer.

The zipper and independent sleeve positions use bind-space garment deformation on compatible styles. Choose an open style to see the changes. A matching arm model supplies the skin behind rolled cloth. The positions are approximations, and fit varies with each garment and pose.

Body Mods > Face Details adds upper eye shadow, moustache, goatee and sideburn controls. These use procedural shading on the existing face. The underlying facial hair models are unchanged.

The explicit tee selection uses keys -3322 and -3323. The previous Original choice maps to None. Tint uses -3540 and -3541, board wear uses -3542 and -3543, and garment and facial details use -3550 through -3563. Outfit saves include the garment controls. No companion archive is required.

## Native preview verification

A scratch copy of the active profile with 17 archives was used in the reusable native test directory. Track Jacket Style 3 was checked open, half zipped and fully zipped, with independently rolled sleeves, with None selected and with a graphic tee. The zipper may leave a small opening near the bottom. Hands, sleeve fit and clearance on other models require further playtesting. The editor preview was checked at maximum strength for all four face details. The Old School deck was checked with Diamond, Lightning, Chevron and Sunburst grip. Outfit slot preview, save, wear and board wear selection were also exercised.

## Previous build notes

# Independent undershirts

Open Clothing and pick an outer garment with a fitted lining. Wear Styles exposes Undershirt and Shirt Tint if the selected garment or one of its alternatives supports a lining. Use Style to open the garment first. Closed alternatives hide the shirt.

- Last Tee follows the last T-shirt worn on its own. This is the default for existing profiles.
- Original leaves the inner material supplied by the garment alone. Use Shirt Tint Off for its original colors.
- A named tee pins its diffuse texture. Select another outer item without losing the pinned choice.
- Shirt Tint has four strength levels and a color picker. The shader targets the inner cloth material. The outer garment uses its original color controls.

This PC extension uses the game's fitted inner geometry. It does not stack full shirt meshes or transfer custom stamps, long sleeves or the original shirt's color filter. A given shirt image may crop differently depending on the inner garment's texture coordinates. The choices are filtered for available, owned tees with a diffuse channel and deduplicated by texture. The current listing draws from the available game catalogs. A missing localized part name falls back to T-Shirt.

The last-shirt note and explicit choice have separate reserved color keys. The pinned choice uses -3322 and -3323, and tint uses -3540 and -3541, for male and female records respectively. Outfit storage includes these notes along with the garment choices. Existing automatic selection remains available after switching back. No extra archive is required.

## Verification

The standalone round-trip check verified that a pinned ID survives serialization, Original is distinct from Last Tee, and clearing the male override preserves the female override. The native release was exercised on a scratch save with 17 custom archives. The male Track Jacket (Style 3) displayed different tee graphics, accepted a separate shirt tint and re-equipped the saved outfit. The outfit file contained keys -3320, -3322 and -3540. The hoodie's selector was also exercised. This is not a visual verification of all hoodie, jacket and button shirt combinations or either female model. The original waist, cuff and accessory code remains in place.
