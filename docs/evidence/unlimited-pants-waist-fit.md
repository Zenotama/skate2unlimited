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

## 2026-12-16 Upper thigh with a lowered waistband

This is a PC fit adjustment. No animation, bone matrix, body slider or physics input changed. The earlier long-pants travel ramp consumed 159.5 mm in a 290 mm region on the fitted jeans. Around 705 mm it left only 17.5% of the original vertical spacing. Lowering the waist carried the upper-thigh fabric toward the knee even with the hips fixed.

For long pants below their authored height, keep vertical travel zero up to 626 mm. Ease in and out over 67 mm at each end with a linear middle. End the ramp 58 mm below the authored top. The wider two-leg blend still supports the lowered crotch and now fades back to the liner's width by 837 mm. These are fit choices, not recovered game constants. The full-height vertical travel curve, cuff levels, elastic and shorts remain unchanged. On slim jeans only, a separate correction restores up to 16 mm of material over the front hip crease. It uses relative joint motion about the socket and fades away before the belt. A uniform translation produces no lift.

Validation on the native release using scratch saves and Vulkan

- Compared crouches at Waterfront with right stick Y -32767 from frame 160, captured at 298. In the initial fit pass the fitted model a73c86be25b7126d was checked at waist 0, 0.5 and 1 on Skate 2 physics and 0 on Skate 3 physics. At frames 277 and 278 all twelve adjusted-pose trace lines matched between old and new for each pair. They also matched between 0 and 1 on Skate 2. The trace includes hip data, not every skinning matrix.
- In a GPU probe of the shipping denim_travel function, swept 420 through 1020 mm in 1 mm steps across seven distinct long-pants rim heights at minimum waist. Adjacent rows retained at least 39.5% spacing. The fitted 705 mm row ended at 677.56 mm instead of 625.25 mm. Fixed-region travel and belt position errors stayed below 0.001 mm. Character and fitted shadow programs both passed standalone Naga validation.
- The first scratch profile substitutions changed the wrong field and showed invalid materials. Excluded these runs. Use the marker layout in skate2-formats recipe/customizations.rs, key at byte 0, value at 4, model ID at 28. A cuff marker on its own does not load the Leg mesh. Use a saved cuffed outfit so the knee-down component is in the recipe.
- Inspected uncuffed standing and takeoff frames in the first fit pass. After the crease adjustment, checked two saved mid-calf cuffed outfits at 3440 by 1440. The fitted jeans at 85% in frame 177 and Denim Pirate (dda123e20d7d7eb8) at minimum in frame 180 had continuous covered legs. Repeated the deep crouch at both stops under Skate 2 and at minimum under Skate 3. No full clothing catalog sweep or exact reproduction of the user's camera and slider combination.

Release SHA-256 940C028A82C9F69B9542826EC5AF3B466C620B99EFC303CAC63605D648AAEE57. Rollback skate2-pc.pre-risebend.bak. No companion data changes.

## 2026-12-17 Stock body inspection and fabric travel

This PC inspection pass supersedes the generated liner and 626 mm lock
described above. The male None item keeps its existing saved identifier
and thigh-down compatibility. With FITTED_LINER disabled the render copy
omits the placeholder before requesting assets. It keeps the Pants slot
and any real garment, leaves the skin at its native boundaries and adds
no geometry between the waist and thighs. The Underwear picker is hidden.
Saved style choices remain available if the layer returns.

Retail first-LOD indexed vertex maxima in bind-space metres, using
2 * position.y + 0.8 and separating the sewn strip at texture V < 0.097

| Model | Outer rim | Stock strip |
| --- | ---: | ---: |
| Fitted jeans a73c86be25b7126d | 1.01556 | 1.05489 |
| Baggy jeans dda123e20d7d7eb8 | 1.01693 | 1.05489 |
| Low jeans fbd178f2d716711a | 0.98932 | 1.05489 |
| Cargo pants a9d4c98f5c94c86b | 1.01274 | 1.04659 |
| Plaid shorts f3f8a5e0ff4d841d | 1.01382 | 1.05489 |

The Retro Shorts crest at 1.05489 is a poor proxy for denim height.
At full height the waist offset is exactly zero and both vertex and
skinning paths bypass custom waist fitting. Lowering uses the existing
per-model rim calibration and the 0.856 m lower limit. The sewn strip
travels with the garment. A gap can open because there is no generated
surface joining the native body sections.

Long pants carry the fly and inseam down together and take up slack toward
each finished hem. Sliding rows follow the calf offset and transfer to the
shin at their destination height. This is procedural deformation with
unchanged skeleton and simulation. Shorts keep their separate travel curve.
The GPU regression in apps/skate2-pc/tests/garment_travel.rs exercises
the production function across seven long-cut heights, four cuff settings
and 1 mm steps at minimum waist. The lowest spacing was 29.36% with no
inverted rows. The uncuffed 705 mm row on the fitted pair reached 545.5 mm.

Validation on the Windows release with original game data and scratch saves

- Rendered real recipes containing the None alias, fitted jeans, jeans
  with the alias and an empty Pants slot. The render copies kept only
  the real models. All four source recipes remained equal to their inputs.
- In Edit Skater, selected Bottoms > None from a fitted pair. The marker
  survived a save and reload. Front, side, rear and outdoor views show
  the gap. Checked fitted jeans at both stops and a cuffed baggy pair
  in a hippy jump. Captured crouches in Skate 2 and Skate 3 physics.
  All twelve Skate 2 adjusted-pose records at ticks 277 and 278 matched
  the previous release. This checks the traced pose, not every joint.
- Both shader programs validated and the GPU travel test passed. No
  full catalog sweep, workspace test or Clippy run. No new companion data.

Installed stripped executable SHA-256
5B13EE1E4588CBA8E253F1BEA722D390B0733452DC192FAF086BB5408C6A380E.

## 2026-12-17 Straight Leg Dark Denim waist reference

Unlimited customization, separate from retail behavior. Bottoms > None
again displays the boxer layer. The brief stock inspection above records
the previous build. No migration of the saved None marker or styles is
needed.

The English part labels identify Straight Leg Dark Denim as model
`fbd178f2d716711a` with material `555703e387e5`. Remer and Easy Raw share
`e47da4384aa71459`. Army Cargo uses `a9d4c98f5c94c86b`. Baggy Blues
appears on both `a9be32856faaa8cb` and `dda123e20d7d7eb8`.

Read the mounted straight-leg LOD 0 once and keep its three exposed
waist loops. Their UV V values cluster around 0.010, 0.055 and 0.081.
Exclude the 0.096 return inside the jeans. The front of the strip runs
from about (Y 1.031, Z 0.117) to (Y 0.987, Z 0.124) in metres.
Resample around the circumference for both detail levels. Follow the
curved edge with the elastic and overlap the torso by about 3 mm.
The lower seat, saddle and two openings at Y 0.731 are new geometry
guided by the supplied outline. No game mesh is distributed.

The former high-stop bypass kept the front of the tight jeans inside
the longer band. At full height, ease the upper fly, strap and hardware
forward together by up to 14 mm on high cuts. The stock height, knees
and leg transforms stay unchanged. Imported flat-cut waistlines retain
their existing torso extension.

Validation with the original data and scratch saves

- Checked winding, shared saddle, normal lengths, normalized weights and
  curved elastic for both resolutions. Checked actual donor rows for
  monotonic height. Mounted 24 recipes across two sizes, including None,
  an empty slot and ten retail cuts. Source recipes remained unchanged.
- Both WGSL programs validated. The seven-cut GPU travel regression passed.
- First release pass checked all five named items, both Baggy Blues cuts,
  standalone boxers at both Size stops, a beltless middle setting, a
  cuffed jump, and selecting None followed by a save and reload.
  Crouch traces at ticks 277 and 278 matched the stock inspection build
  in all 12 records per mode in Skate 2 and Skate 3 physics.
- This is sampled coverage. Inner thigh prints stretch across the saddle.
  No full catalog, workspace or Clippy run. No new companion data.

After the buckle adjustment the release passed seven further runs with
the same scratch setup. Checked high fitted jeans, Army Cargo, high
Baggy Blues, standalone boxers, lowered jeans, a high-waist crouch
and a low-waist Skate 3 crouch. The buckle was clear in the editor.

Installed stripped executable SHA-256
F2942F6EB87C59B9BFF53E510AD21BC3AC072B82871755C53BB8D5A45FF1C09F.

## 2026-12-17 Continuous waist and seat fit

Unlimited customization. Straight Leg Dark Denim with Gingham reproduced
the narrowing above the strap in the previous build. The visible boxer
was being constrained to an older contour as far as 29 mm above the belt.
The first downward step also switched from native trousers to a different
seat profile and a different set of skin weights.

Both layers now use the same radial clearance calculation from the
measured torso edge. Keep the curved elastic. Ease out once over the
upper band, then continue to the seat without a reverse taper. The
fold into the pants starts 22 mm inside them. Below the waist, retain
the original cut outside the 92 mm fit zone. Blend into the sliding leg
weights over 48 mm of travel. Use a flatter mapping across the fly so
the fabric pattern does not form a V between the legs. The dimensions
are artistic choices for the PC customization.

The garment_travel GPU test samples the production functions in 1 mm
steps at front, side and back with two rim sizes. It checks for inward
turns, clearance at the strap, sudden changes in radius and deformation
outside the fit zone. Both GPU tests and both assembled WGSL programs
passed. The numeric tests cover the radial profile in bind space.
Inspect poses in the renderer as well.

Used scratch outfits and a matched front, side and rear camera. Compared
the previous release with Straight Leg Dark Denim at full and 90 percent
height and with Bottoms > None. The first pass also checked Army Cargo,
tight jeans, a beltless middle setting and maximum Size under jeans.
After refining the lowest belt overlap, repeated the two high settings,
minimum height, standalone at two sizes, crouches in both physics modes
and a hippy jump. All 36 sampled pose records at ticks 277 and 278 in
the three motion runs matched the previous boxer test. The inward pinch
was gone in these views. Patterns can still stretch in deep bends.
No full catalog sweep, workspace tests or Clippy run. No companion files.

Verified installed stripped executable SHA-256
C90B7A8D7C68497AAD253C5E8C27FA76D0EF5DE69C850A0FFFB451FAC6FBC8CD.
