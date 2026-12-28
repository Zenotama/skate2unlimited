# Worn outfit checks for Community Edition

Use a scratch copy of a skater with a printed short-sleeved top, separate
moving arm tattoos, a lowered waist, patterned underwear and a studded
belt. Keep the same profile across runs. Start each comparison on a
fresh loopback server with custom items enabled. Run CE once with
Skate 2 data and once without it. Clear only the isolated viewer cache
between cold runs. For the repeat join retain the viewer cache and
restart the server. Run a separate stock Rust Port guest.

Check the host trace for missing components and the server log for
checked uploads. On CE wait for the last profile rebuild. Look for
a fitted material and count decoded stills and animations. Check
front, back and side frames in motion. A loaded stamp alone is
insufficient. In the first pass CE reported a shirt picture drawn
on imported geometry but the print was absent on screen. In the
unmounted pass the exact skin material was on wrist-only geometry
and left a gap above each hand. The fixes use the matching printable
shirt and prioritize the arm cut over a skin material name.

## Tattoo coordinates

Read the highest-detail secondary UV streams on the average male
bicep-down arms and thigh-down legs in both local CAC databases.
Match the meshes at nearby bind-space positions, separating the two
sides, excluding unmapped vertices and fitting across the wrap seam.
The original arm U range was approximately 0.043 to 0.973 on **both**
arms. The two CE regions were approximately 0.124 to 0.388 and 0.612
to 0.877 with V from 0.676 to 0.992. The CE leg charts were approximately
0.098 to 0.400 and 0.600 to 0.902 with V from 0.517 to 0.978.

The local brush uses the fitted artwork canvas and a half-span of
0.34 times the saved scale fraction. CE samples local pictures with
unit vertical gain and measures placement in inverse chart widths.
Map CE samples into the local brush before block compression, then
send the chart centre and inverse width once. This is an approximation
of curved, nonuniform UV islands. It does not establish exact pixel
alignment for every body type, seam, tattoo or camera.

## Transfer accounting

Count S3CI payloads separately from the v1 recipe, protocol headers
and unrelated lobby traffic. A cold client should reuse installed
parts, a warm one should reuse its item cache, and a stock client
should not need any CE payloads.

## Custom skateboard

The equipped deck had the same 472 sampled bind positions and UV pairs in
the two local catalogs. Both decoded 512 × 512 diffuse maps had the same
pixel checksum. This is high confidence for this deck only. Reuse the CE
model and export a replacement diffuse when a top-face finish needs one.
Use the measured grip rectangle, exposed ply and rail regions. Preserve
the underside. Artwork on the bottom takes the picture path. Equipment
with different UVs, individual wheel finishes, evolving wear and material
response can still differ. An animation on the baked grip is a still.

In an isolated A/B test changing only the grip print changed only the
deck's checked item ID. Both deck payloads were 131,213 bytes. The grip
used a slot already worn as a tattoo. The two v1 recipes differed in the
finish selector alone, with no second copy of the picture. Verify this
separately from the on-screen test. A different request ID proves the
material changed but does not prove its exact on-screen placement.

## Cross-client observations

In University freeskate with a fresh item cache, CE reported 3,823
mounted Skate 2 parts in one test and explicitly reported no Skate 2
data in the other. Both drew three pictures with zero outstanding.
The two sleeves ran at 11 × 77 ms and 64 × 106 ms. The printed tee,
lowered belt and diamond grip were visible on both. The unmounted
viewer used alternate hair, shoes and contrasting colored wheels.
Shading, fit and the exposed liner still differed between viewers.

| Checked item | Payload in bytes |
|---|---:|
| Fitted pants with belt and liner | 286,040 |
| Deck finish | 131,213 |
| Printed shirt artwork | 262,297 |
| Two animated sleeves | 2 × 1,048,733 |
| Total for a cold CE viewer | 2,777,016 |

On a new server with the five viewer cache entries retained, the CE
client drew all three pictures with no new uploads. The underlying
portable recipe measured 66,630 bytes and the CE description carrying
it measured 69,074 bytes. The two values are alternative representations.
The stock Rust Port rebuilt a complete skater and board at Clocktower
without the animated sleeves, printed artwork or custom waist.
The second Unlimited process had the same optional archives and no
personal save or gallery. Its log confirmed all 11 slots matched. Its
view showed the patterned waistband, studs and arm designs. The stock
and Unlimited guests needed no custom item uploads. These observations
cover the tested outfit and local server, not arbitrary combinations
of imports, public service settings or complete game modes.

## Low waist and leg coverage

A full-length jeans export can look correct on the host while the remote
viewer has skin patches through the waistband and calf. The male leg
geometry in the test outfit reached about 0.926 m in bind space with
Skate 2 mounted and 0.923 m without it. The dropped waistband sat at
0.856 m. Switching to the knee cut fixed the upper intersection but
still exposed the calf. Check the whole leg in both mount states.

Use the covered ankle or socked leg cut for fitted long trousers. Keep
the original cut for shorts. In the replacement pants, bake the neutral
clearance between the underwear, denim, belt and studs from the local
garment shader. The clearance test samples 48 directions at several
waist heights. CE applies its own skinning after download, so the
neutral fit is an approximation. A still image cannot verify motion
of a cuff during tricks or arbitrary body shapes.

The repeat loopback comparison used CE's spectator camera with 3,823
mounted Skate 2 parts and with no Skate 2 data. The same side view at
frame 405 showed exposed skin through the hip in both baseline runs
and through the lower leg on the unmounted viewer. The new export
covered both regions. The belt and checked waistband were visible.
Frames 270, 630 and 765 also showed coverage in that stance. Both
viewers received the five items above at the same byte counts, with
zero pictures outstanding. Unmounted CE now chooses a dark low-top
and less saturated wheel for this combination. Its shoe design, hair
and wheel colour still differ from the mounted view.

## Cuff and body checks

Several long cuts already supported independent left and right cuff
levels but lacked the local leg response. Apply reduced sway and lift
to fitted cuts, and intermediate lift to cargo hems. The same pose
sampler runs for remote Unlimited skaters. Test a single bent shin,
rewind and a teleport, then compare a slim cuff, cargo and loose denim.

The CE replacement is a static fitted mesh. Compute denim travel from
each folded edge before transferring the item. For a raised cuff ask
for a knee-down donor matching the sock, skin and build. Ordinary
uncuffed denim keeps the covered cut. CE transfers weights from the
base garment and animates the result with its own skeleton. This does
not run Unlimited's dynamic fabric solver on CE. For arm and leg
substitutions, score skin tone and build before generic material name
ties. Choose hair by the equipped cut even across body catalogs.

The comparison uses a copy of the same saved look for each launch.
For the asymmetric case, set the equipped pair to left unrolled and
right below knee in both the editor record and the gameplay recipe.
Check that the live garment trace reports levels 0 and 3. Matching
only the editor record can leave the live skater at levels 0 and 0.

On the CE University start, the knee-down leg selected for a raised
right cuff also exposed a patch of calf through the unrolled left leg.
Apply a radial minimum to denim around both shins for the knee-down
case. The radius and falloff are Unlimited fit tuning based on the
standing skating pose. They are not recovered CE parameters.

In the local University comparison with a low waist, the mid-shin patch
was gone on both CE runs after the clearance change. The unmounted view
used a different shoe but a much closer wavy hair cut. Both CE runs
reported three pictures drawn and zero outstanding after transfer.
The two views used separate empty item caches. This checks the tested
pose and outfit, not every stance or leg shape.

## Client badge regression

A guest with no save wore the tutorial character from the marquee
catalog. Initially both clients drew complete skaters, but the Unlimited
host classified the guest as Rust Port. This character had no CAC block.
With the temporary network identity, the 31,641-byte tutorial description
became 31,717 bytes. The second Unlimited process and host both reported
S2U. In a separate check the Rust Port guest built the marked tutorial
skater with a hoodie, jeans and board on screen. The same guest identified
by the Unlimited host as S2R still uses the ordinary 31,641-byte recipe.

## Whole torso, equipment and carried boards

The comparison uses unmodified S3CE V.0.5.3, a mounted Skate 2 disc,
a loopback server and separate scratch profiles. Test the actual save
first. To test motion independently, equip a moving graphic on the chest
and one on an exposed leg. If preparing a fixture programmatically, update
both the closet customizations and the active recipe in the CAC record.
A motion preview in the v1 trace can also come from another printed
surface. Check the outgoing CE stamp lines and the receiver's animation
trace, then compare successive frames after the last puppet rebuild.

* The male whole torso in the Skate 2 catalog has a zero secondary UV
  on the front. Select its matching native CE cut for upper artwork.
  On the matching male CE mesh, a fit from secondary UV to Unlimited's
  chest chart gives approximately (2.176u - 0.033, 2.235v + 0.076).
  Apply the same brush to stills and animation frames. This is a
  measured approximation. Other builds and body shapes can differ.
  CE plays the last moving stamp per part. Earlier layers are stills.
* The base recipe may omit marquee Equipment. Consult the local scene
  for Mike's backpack. CE's assets/src/marquee_repeats.hpp excludes both
  Skate 2 copies. An absent foreign selection invalidates all mounted
  selections of that game. Use the retained mike_prop Accessory mesh
  with the CE marquee marker and its LOD0 material in both lists.
* Skate 2 male shorts name their openings "knee down" or "thigh down".
  The corresponding Skate 3 models use "knee" and "thigh". Failure to
  match slot 15 discards the whole CE profile, including unrelated ink.
  Match the opening in attribute 22 and the leg mesh in attribute 23.
  Against the two disc catalogues, all 14 shorts entries and 96 leg
  entries of both genders resolved to the matching opening.
  Unlimited layers a full leg under some knee-length shorts. In CE that
  thigh can break through the hips, even without a custom belt. Read
  the opening from the pants before resolving the visible leg.
* The skater presentation hierarchy roots the board separately at 25.
  When off-board physics reports a held deck, measure both hands (12
  and 16) before applying an Unlimited clip. Translate the deck by the
  closer hand's displacement in the submitted pose. Preserve deck
  rotation and the original distance from wrist to board centre.
  This is a visual adjustment only. Riding, dropped boards and bails
  continue to use the underlying physics pose. Check a gesture with both
  hands raised and verify that returning to idle releases the adjustment.

### Release check with CE build 373976

A cold mounted join checked three items (513,782 bytes). A fresh server
and the same CE cache reused all three on rejoin. Both the mounted view
and the fallback without Skate 2 showed the backpack and chest stamp.
The fallback changed shoes. A separate profile displayed moving chest
and leg stamps (11 and 64 frames). Long jeans can hide the latter.
The knee mesh cleared the hips with and without a belt. A small patch of
liner still shows through the front of belted baggy riding-low shorts.

Across the four off-board clips, the transmitted wrist-to-board-centre
distance stayed between 0.1942 and 0.1978 metres after settling. A riding
control kept the board at the feet. The correction follows the grip point
and does not articulate the fingers around the deck.

### Checking stock CE with no clothing packs

The local clothing database includes DLC and beta models. In a clean CE
lobby the remote builder reported missing Hair and OuterTorso, even with
Skate 2 mounted. Loading the pictures still succeeded, leaving the torso
stamp with no surface. Retain the number of disc entries in each slot
before appending packs. Limit both CE selection lists to retail candidates
for imported clothes, while preserving native Skate 2 references on the
mounted path. This deliberately chooses a substitute even if a particular
peer has the same additional pack. The two lists distinguish a Skate 2
mount, not ownership of individual DLC. Do not change the local recipe.

With the beta catalogue appended, all 26 beta tops resolved to disc
entries with the same arm opening. Check the actual puppet log too.
A completed download alone does not prove that CE could draw a part.

Both fitted lobe pieces travel as one optional head-weighted CE item.
A mixed pair added 960 vertices and a pair of tunnels added 1,024.
A plug has end caps. A tunnel has an inner wall instead of caps.
These pieces use the worn diameter and colour. CE applies its own head
weights and material response. It does not stretch or cut the stock
earlobe or apply Unlimited's ear angle. The other piercing sites are
not included in this item. Check both lists in the outfit preview.

A local stock CE client with zero clothing packs and an empty item
cache joined twice, once with Skate 2 mounted and once without it.
The worn look contained two tunnels, fitted pants, a deck, a 64-frame
shirt picture and an 11-frame arm picture. Both clients resolved all
five items. The final puppet had 12,719 vertices mounted and 12,527
unmounted, both with nine textures. Neither reported a missing part.
The side view confirmed the torso, hair and changing arm picture.
The shirt picture loaded but the camera did not show its front.
The fallback changed hat and shoes. The downloaded hardware does
not by itself guarantee that hair or the stock lobe leaves it visible.
