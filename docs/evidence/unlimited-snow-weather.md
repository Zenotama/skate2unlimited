# Unlimited snow weather

Snow is a PC weather preset under Weather Settings. It occupies the old Snow
value in the save format. Flurries still loads as Vanilla. The rain volume and
Puddle Physics controls apply only to the rain presets. At Snow, the
Snow Cover selector offers Gradual and Instant. Gradual thickens the snow
and clears leaf clusters over 32 seconds. Instant starts at the settled
state as soon as local coverage data arrives. It shares the skater's save
and has a separate clock from falling snow and ground impressions.
Choosing Gradual during an already settled snowfall takes effect the next
time Snow starts.

The snow pass uses the native scene depth and character stencil, with flakes
drawn in world space. Exposure and ground height come from local columns over
the existing weather geometry. A coverage worker queries only intersecting
BVH leaves when the active horizontal area or the streamed geometry changes.
Snow thickens over time on exposed ground and rooftops, with less coverage on
steep slopes. Lower surfaces beneath a roof remain sheltered.

Snow adds a moving gray cloud deck and cools outdoor surfaces. Foliage is
classified from the authored diffuse names when map materials are prepared.
Leaf-only canopy cards are removed. Mixed leaf-and-wood atlases such as elm,
oak, and willow use an alpha mask to preserve the branch silhouettes.
Evergreens, palms, grass, and shrubs retain their silhouettes with a frost
tint. Unidentified foliage retains its original material. The tree shaders
also draw fences, so the mask only applies to recognized vegetation.

Both physics modes supply one contact sample per wheel. Consecutive valid
samples stamp narrow grooves. An airborne, missing or teleported wheel breaks
the stroke. During a grounded bail, the hips, shoulders, head and feet stamp
broader depressions where the published body points are close to the exposed
surface. The 64-tile compaction atlas stores height and expiry so impressions
stay in world space and gradually fill. The GPU receives dirty rectangles.
Changing maps invalidates the tracks; replay playback emits no new marks.

The Water, FlowingWater and Ocean shaders use static ice in Snow. Switching
directly from rain also retains the last resolved local basin field on that map
and shades the remaining rainwater as ice. The basin edges interpolate
coverage between the rain samples. Selecting Vanilla clears weather state.
Snow and ice change the rendered
surface; skating contacts, collision heights and grip are stock. The projected
snow and basin sheets follow the scene depth. The coverage grid and bounded
track atlas are local presentation state.

Both depth sample paths passed WGSL validation. Focused checks exercised a
wheel crossing a tile boundary, gaps during a jump and teleport, and separate
open and covered ground for bail impressions. The Windows release rendered
Snow during the Waterfront speed-bail diagnostic with the installed mod packs
and a scratch profile. A second Waterfront route switched from Rain to Snow
and captured retained puddles with the interpolated ice margins. A scratch
profile round trip verified the saved Snow value.

The winter build passed both Snow shader sample paths and ran 2,100
simulation ticks on the Waterfront using a scratch save and Skate2New's
custom archives. The texture audit checked stock elm, oak, willow, and
bare-tree atlases.

The black area in the earlier Waterfront bail image was a capture-alpha
artifact. The road had valid RGB in the original BMP but carried zero alpha
through the final blit. Display shaders now emit opaque composited pixels,
and capture readback exports opaque pixels even for views that bypass the
final blit. The scene retains the alpha needed by PostFX, and map culling
uses the same rules as before.

The final Windows release replayed the Waterfront bail in Vanilla, Instant
Snow, and Gradual Snow using a scratch profile and the installed mod packs.
Every captured pixel had opaque alpha in all three. Earlier captures had
nonzero road RGB with zero alpha in the same region. At nine seconds the
Instant profile showed settled coverage, while Gradual was still adding
snow. Both preferences survived a scratch profile round trip.
