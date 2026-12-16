# Adjustable waist height and underwear

The retail camo pants use `cargo_pants_male` (`a9d4c98f5c94c86b`). The October wardrobe uses `cargo_pants_baggy_riding_low_male` (`9193faeb2596688f`). Their diffuse maps contain matching camo fabric and different underwear strips. The retail strip is black with white figures, and the October strip is plaid. The highest denim vertices in LOD 0 are at about 1.012 m and 0.985 m in bind space. The original sewn bands reach about 1.055 m.

## Shared boxer layer

Bottoms → None and the Underwear preview select the same boxer model that the renderer adds behind fitted male Skate 2 and beta garments. The render recipe appends the liner after the garment, leaving the saved outfit, cuff selection, belt generation and exposed leg selection keyed to the outer item. The catalog entry uses the existing exposed-leg selection and material slots. The renderer builds both detail levels from closed rings with a shared saddle, fitted waistband and separate leg hems. The new garment has its own skin weights and no source shorts vertices, triangles or morph stream. The two fabric swatches come from local game data. If the beta swatch is absent, Blue Plaid uses retail plaid. The fabric shader adds Hearts, Pinstripes, Polka Dots and Gingham after the original styles, preserving saved indices.

The boxer fabric uses the same bind-space tailoring on its own and under pants. The elastic has two woven stripes and a front tab. The body adds gathering, stitched side and back seams, a two-button fly and twin lines around each hem. Distance filtering fades the finest thread detail.

The male layer retains the old standalone item ID. Unsupported visibility markers read as Original. Original uses the same black and white retail swatch on its own and under clothing. The retired archive is ignored and the reserved replay fields remain readable. No new archive is required.

Thirteen jeans, cargo and long shorts meshes have a separate underwear island below texture V 0.097. Cargo shorts also have that island, but the distant mesh has triangles crossing its lower edge. Only faces with all three corners on the island are suppressed. Garments without a separate band keep their own cut. Linked Skate 3 bottoms and both female bodies stay on their original paths.

The waist spans 0.820 to 1.033 metres in bind space. Missing height and newly selected bottoms start at the high stop. The save stores a normalized slider value, so a skater saved at minimum uses the new minimum. The elastic ends at 1.012 m. The 21 mm above it lets the sloped waistband fully cover the fabric at the high stop. A shared cross-section follows the fixed pelvis height. Only the outer layer moves with the waist slider. The liner uses the same coordinates for its fabric repeat in both views. Fabric concealed well below the waistband is culled to prevent hems cutting through the knees or thigh area.

The visible and depth-only character passes share the fit and coverage functions in `apps/skate2-pc/src/gpu_renderer/garment_fit.wgsl`. Both passes use the same live settings buffer. The shadow pass binds only that buffer so it does not try to sample the shadow atlas while rendering into it. Mesh-local hip and spine palette indices let the skin, elastic and denim follow the same blend at their overlapping edges. Below the rim, the garment returns to its normal leg weights.

## Fit checks

The topology test checks both mesh resolutions. Every interior edge has opposing windings. The remaining edges form the 1.012 m elastic rim and two 0.731 m leg openings. The thigh skin blends into the inside of the hem and stops rendering above 0.747 m. Fabric coordinates wrap around each thigh below the seat.

Isolated Edit Skater runs with the Skate2New companion set checked the standalone garment in rotation and exercised retail fitted jeans and October baggy cargo pants at high, middle and low positions. A separate run saved Hearts, reloaded the profile, equipped the fitted jeans and lowered the waistband to reveal the print. These captures cover an idle pose on the test skater. Body scale extremes, skating poses and all other cuts have not been visually checked in this pass.

## Historical checks

The scripted Edit Skater runs loaded all 18 companion archives from Skate2New. They selected both camo models, exercised their live height controls, and saved the retail pair at waist height and the beta pair at the lowest height. Switching the beta pair from its original plaid to the retail pattern and back to plaid through Underwear preserved the worn pants and the selected height. The final executable reran the underwear change and verified both reserved entries in the saved profile and worn recipe.


## Independent rolled hems

The retail and October camo cargos, baggy straight-leg jeans, and baggy low-rise jeans have separate left and right cuff settings in Wear Styles. The editor saves the two levels per pants model and gender. The three cuts are 0.21 m, 0.34 m, and 0.50 m above the bind-space ground. A mesh probe confirmed that both leg contours are present at all three cuts and that no cut intersects a triangle crossing the centerline in either LOD of the six models.

The cuff ring follows the new hem cross-section and uses the garment's material and skin weights. The skin and sock pieces use the same knee-down fit as `long_shorts_baggy_male` (`9a9cdfc0d5517af8`). The scene clips those pieces to the rolled leg after projecting tattoos and keeps a small overlap above the cuff. The pants material still applies the independent waist and underwear settings above the cuff. The asset inputs are available on the existing mounts and require no additional archive.

Wear Styles suspends both cuff selectors when the highest roll would travel below the 25 mm overlap allowance. The test uses the model’s authored waist and the same height falloff as the shader. The two saved levels remain intact. The editor, outfit assembly and gameplay read the effective pair, so crossing the threshold also switches the leg and sock meshes. A sweep of the ten supported models with all 16 cuff pairs at one-percent steps down and back up restored every pair. The first available whole percentage varies from 63 to 77.

Three Edit Skater runs loaded all 18 companion archives from Skate2New. The retail and October camo pairs kept asymmetric cuff levels with tube socks, and a third run kept one leg bare and the other unrolled. All three returned to skating, and the saved profiles and gameplay recipes retained the same cuff levels and matching native leg and sock parts.

## 2026-12-16 — Cuff lining and shirt seam

The old rolled band covered the outside of a cut but left a line of sight between the inner edge and the leg. Each perimeter segment now continues inward with three double-sided strips and a reversed fabric UV strip, ending inside the overlap with the underlying leg. Level 3 keeps the clean outside edge.

On plaid OuterTorso a91ec5e3b9cf11fa, the shadow diagnostic showed no cascade transition across the rear line. The ambient pass and side silhouette showed a shelf. Bind-space measurements found two centre-back edges at 1.248 m, 6 mm apart in depth, plus a return at 1.257 m. Interpolate the folded row and its tangent frame between unaffected rows and retain the texture coordinates. Apply to the identified model and matching yokes. Clamp the self-shadow filter inside each cascade and ignore invalid projections. Fade very short-range contact taps on small details.

In the shared Windows Vulkan test directory, compare runtime/fit-loop-shirtvan with fit-loop-shirtnew and fit-loop-shirtambient with fit-loop-ambientnew at 185 completions, Waterfront, Dynamic 23:00. The shelf and heavy band disappear. A fine fabric seam remains. Character, fitted caster and final-pass WGSL validated separately.

The fit-loop-cuffjump capture (hippy-spin at completion 313, Skate 2 physics, 15:00) shows the dark lining of both mid-calf cuffs against the sky with no through-hole in this pose. The complete pants and shirt catalog was not surveyed.
