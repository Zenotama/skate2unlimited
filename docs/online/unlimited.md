# Unlimited multiplayer

Open **Play → Online** or choose **Online** directly with Vanilla Menus enabled. Selecting it starts sign-in when a nickname is available. Local footage is under **Online → Skate.Reel**. By default the game waits at the main menu.

On sign-in, protocol 20 sends the nickname and stable, game-specific hardware ID digests to the chosen server for moderation. These can link repeated logins from the same machine. See [hardware identifiers](../../crates/skate2-net/src/hardware.rs). Use a trusted server. Check the existing server field in `online-config.json` first. With no override in a local development build the destination is loopback on UDP port 32082.

## Online Preview in Edit Skater

Choose **Edit Skater → Online Preview**. Left and right compare Unlimited,
Rust Port, S3CE with Skate 2 and S3CE without it. Use up and down to
inspect item status, the triggers to turn, and B to return to editing.
Selecting pants, hair, shoes or board parts calls up the wardrobe camera
for that area. A projected shirt print can use the original local model
even when the receiving client uses a different shirt.
This is a local estimate from the equipped record, including unsaved
changes. It neither signs in nor uploads the outfit.

The comparison runs the portable recipe and CE selection code in a
background job. The editor dresses a temporary character with available
models and removes unsupported artwork for the stock view. The body,
lighting, pose and shading still come from the local renderer. The CE
views need linked Skate 3 clothing data for substitutions. Missing models
can fall back to the original. The portable preview omits the network rig,
so a look near the size limit can lose more detail during actual upload.
The in-lobby outfit report still describes the last sent look.

## Start Game In

Under **Options → Unlimited Settings → Start Game In**, choose what happens
after the profile and any release prompts on the next launch.

* **Main Menu** is the default. This leaves online sign-in manual.
* **Offline** takes the usual Continue Career route, including the
  completed save setup when simplified menus are active.
* **Online Hub** signs in to the saved server on launch. This sends the
  same nickname and hardware ID digests as manual sign-in. Set a nickname
  in Online first. Without one, startup opens the nickname prompt instead.
  The client looks for a public All of New San Van city lobby with space
  for a skater. It skips eight-player games and spectator-only openings.
  If there is no skating seat it requests a new public Unlimited-only city
  lobby. A compatible Unlimited server is required.

On an updated server, two automatic hub searches that both see an empty
list get one more check for a compatible public city at creation time.
This keeps simultaneous starts together when a skating slot is available.
An explicit host request still creates a separate lobby. Running rooms
are never merged. Older servers can still split simultaneous starts.

**Hub Spawn** chooses a local starting point among the 17 base-city
freeskate locations. Waterfront keeps the normal start. A different
choice uses that location's spawn for the assigned player slot without
moving anyone else. A missing location falls back to the normal start.

**Reconnect to Hub** defaults to On. A transport timeout or network error
while actively skating in a public city tries a single fresh hub search.
The usual join rules apply, so the new session may have a different host
or game ID. The recovery path does not restore a round, follow a private
session, retry a kick or override a deliberate exit. Spectators also
return to the menu normally.

Press Back (B) during the menu intro to skip automatic entry for this
launch. Returning to the menu after leaving a game also stays there.

To check startup, launch two separate profiles on one empty local
server, with Online Hub saved and no forced matchmaking commands.
The first launch should create a public city session and the second
should join its game ID. Confirm two skating slots, room for 16 skaters
and four spectators. Visit Danny's Megaramp to check the Spot Battle
and Hall of Meat markers. There should be no Freeskate marker at Mega
Compound. With Unlimited gestures equipped, press Back and use the D-pad
to navigate the online menu without triggering a gesture. Repeat with
Offline and verify there is no sign-in, public prompt or public arrow.
Also check Back during intro,
a blank nickname and an unreachable server. Those cases should leave
the user at the menu, nickname prompt and connection notice respectively.
The setting is independent of HUD presets. To reset it outside the game,
write `menu` to `skate2-startup.txt` in the save directory.

## Walk up to a public lobby

In offline free roam or Unlimited city freeskate, look for the Own the Spot
arrow at the first player's online start. Click the right stick within five
metres. Use D-pad left and right to cycle nearby events, including different
modes with the same start. B closes the choices.

While skating in the city, the HUD checks public lobbies about every
ten seconds. The nearest active event within 60 metres shows its distance.
At the arrow, the count follows the selected mode and location. It sums
lobby occupants and open seats across matching rooms. The in-match count
includes everyone in rooms in the challenge phase. The server does not
report who is taking a turn. Counts expire after 22 seconds without a
refresh and a seat can be taken between a refresh and your request.

* A searches for a public, unranked lobby at that exact event. If none can
  take you, the server creates one.
* X hosts a new public, unranked lobby even if another is available.
* Either action leaves city freeskate. In offline play, set a nickname in
  Online before using the shortcut. Approaching an arrow does not sign in.

The chat feed confirms creation or entry after the server accepts you.
This uses the normal PlayNow request and existing version, content and
admission checks. The marker list follows the mounted online challenges
for the current world. Whole-map freeskates have no single spot, and the
base game's unfinished 1-Ups stay out just as in Custom Match.

## Local hub validation

With two profiles on a loopback server, check the server game ID and
the client spawn trace separately. In the release check, Waterfront and
Mega Compound joined one hub. A separate one-player Waterfront freeskate
was shown in the hub with seven seats open. Restarting the server during
active skating produced a timeout, a single new login and the preferred
Mega Compound spawn again. With reconnect disabled the timeout did not
trigger a second login. The matchmaking test also sends two automatic
requests without a list refresh between them and then an explicit host
request. Only the explicit request should create a second game.

## Building with independent credentials

The game and dedicated server both use [the shared build script](../../apps/build_secret.rs). With no multiplayer key they generate local identities. Start a private server from the same executable in that case.

For a server you are authorized to use, set `SKATE2_ONLINE_KEY_FILE` to the absolute path of its private 64-hex-digit credential before running the release build. Keep that file outside the checkout. Cargo watches both the path and file contents. A missing or malformed configured file fails the build. The multiplayer target is Rust Port 0.3.9, matching the reviewed CE target. Review protocol and gameplay compatibility before changing that target. Unlimited's package version can advance independently.

Only Unlimited's own update key belongs in `release-secret.txt` or `SKATE2_RELEASE_SECRET`. The build rejects identical keys. An online-only build has no updater verification key. The server address remains an independent setting. Treat the built executable and its build cache as sensitive because they contain a derived multiplayer credential.

To check the separation, run `python tools/test_online_build.py <compiled-build-script>` on the Cargo build script executable under `target/release/build/skate2-pc-*/`. The check uses disposable keys and a temporary output directory. It does not connect to a server.

## Private test on one PC

Start the dedicated server in one PowerShell window. This binds only to loopback and turns off custom item transfers.

```powershell
.\skate2-pc.exe --server 127.0.0.1:32082 --item-cache-mb 0
```

Start the game normally, or run this in a second PowerShell window in the game folder.

```powershell
.\skate2-pc.exe
```

Select **Play → Online** and enter a nickname if asked. Create a Freeskate lobby. Quit the game and stop the server with Ctrl+C when done.

Use the same executable for server and client. Independent development builds can have different build identities, even when built from the same commit. To connect to another private host with the same build, set the server field to its host and port, preserving the rest of the file. The game reads this file from the game working directory or from `SKATE2_SAVE_ROOT` when set. The server uses the directory containing its server-config.json for moderation data. It checks beside the executable first and then the working directory. Keep the moderation panel private.

## Troubleshooting

- **No local server answered** means the game targeted this PC. A blank `server` field uses this build's default. For an external server, use the host and port its operator provides.
- **No reply** means the server never answered the connection attempt. Verify the address and UDP connectivity.
- **Different network protocol** means the server explicitly rejected the network version.
- **Server does not accept this build** means the server refused the build during authentication. The server's response cannot trigger an Unlimited update. Contact its operator about supported builds.
- **Server full** means sign-in can be tried again when a slot opens.

For a single offline launch with a direct Skate.Reel shortcut, run the following in PowerShell. This keeps the override out of your saved settings.

```powershell
cmd.exe /d /c 'set "SKATE2_UNLIMITED_ONLINE=0" && skate2-pc.exe'
```

## Interoperability baseline

Compared on 25 December 2026. The Rust Port fork point was 0.3.7. The last recorded CE comparison was [v.0.3.1](https://github.com/l-S4M-l/Skate-3-Community-Edition/tree/459d1324ce0cb82b1a3aaede17dcba3e3be05b8e). [V.0.5.2](https://github.com/l-S4M-l/Skate-3-Community-Edition/releases/tag/V.0.5.2) was the latest CE release. The [11 later commits](https://github.com/l-S4M-l/Skate-3-Community-Edition/compare/2a1ab56...5d05895) left the message encoder and transport version unchanged.

- [Rust Port changes since the fork](https://github.com/skate6743/skate2-rust-port/compare/a397ddc...7eeceef) cover 0.3.8 and 0.3.9. Unlimited selectively integrates the networking changes. Its own release identity and updater remain independent.
- [Community Edition transport](https://github.com/l-S4M-l/Skate-3-Community-Edition/blob/5d05895e3575598c2ee30361011c200c6b675ab0/online/include/skate3/online/transport.hpp) uses protocol 20. [The CE build configuration](https://github.com/l-S4M-l/Skate-3-Community-Edition/blob/5d05895e3575598c2ee30361011c200c6b675ab0/online/CMakeLists.txt) targets Rust Port 0.3.9 and matchmaking string `skate2-pc/0.1.0/net2`.
- [Byte-vector test](../../crates/skate2-net/tests/ce_protocol.rs) uses the outputs of CE's C++ message encoders for sign-in framing, a University whole-map request, the content list, a challenge proposal, UTF-8 chat and a join code. Run `cargo test -p skate2-net` to include the server and mixed-client simulations.
- Shared content includes whole-map Freeskate keys, Skate 3 Spot Battle manual and revert rules, Hall of Meat battles and lobby challenge proposals. Linked data determines which games can be advertised. Unlimited's separate Skate 1 city integration has no verified shared online catalog yet. CE tournament hosting support is server-side only.
- A Windows Unlimited build with an authorized online credential and the 0.3.9 multiplayer target completed one live community sign-in on 25 December 2026. The earlier unconfigured build received a build refusal. The signed-in client returned to the main menu without joining a lobby. Local Freeskate passed with matching builds.

## Two-player cross-client checks

Unlimited played each peer on an isolated Unlimited server on loopback. Each run used a fresh lobby, the retail data and a scratch save. The peers were the unmodified Windows releases of [Rust Port 0.3.9](https://github.com/skate6743/skate2-rust-port/releases/tag/v0.3.9) and [Community Edition 0.5.2](https://github.com/l-S4M-l/Skate-3-Community-Edition/releases/tag/V.0.5.2). CE had the Skate 2 data linked and its shared challenges enabled. Older clients with incompatible protocol versions still need matching releases.

| Mode | Example challenge | Rust Port | CE |
| --- | --- | --- | --- |
| Spot Battle | `ots_univ_01_ol` | Both hosts | Both hosts |
| Best Trick | `ol_bt_01_dt_atthemovies` | Both hosts | No shared challenge |
| Jam | `ol_jam_01_pj_jamslappy` | Both hosts | No shared challenge |
| 1-Up | `1up_univ_02` | Both hosts | Both hosts |
| S.K.A.T.E. | `skate_univ_01` | Both hosts | Both hosts |
| Death Race | `race_univ_01` | Both hosts | Both hosts |
| Hall of Meat | `hom_univ_01` | Both hosts | Both hosts |
| Free Skate | Whole map | Both hosts | Both hosts |

“Both hosts” means one run with Unlimited creating the game and one with the peer creating it. The clients used diagnostic pad sequences, scripted bails and race gate traversal. Keep input active after a bail so the skater can recover. The checks cover complete matches at representative locations. Free Skate has no results screen, so it requires ongoing remote playback on both clients. There was no SLAP challenge in the loaded catalog.

On 25 December 2026 the Windows release passed 24 scored pairings with 832 matched state changes and four Free Skate pairings. Both CE Spot Battle directions included a 10–0 finish after timing the flick to the scoring area. The additional `hom_univ_01_sp` run also finished. The totals count one verified run per pairing and exclude aborted attempts. For S.K.A.T.E. vary the flicks between players and turns so the repeat-trick rule cannot exhaust a short script.

### Three-client lobby checks

On 25 December 2026 a loopback Unlimited server ran the three Windows clients together. Each row was a fresh Hall of Meat lobby on Pavilion of Peril (`hom_univ_01`). The clients used scripted controls and judging inputs. Each run matched all 38 graph transitions across the three clients, the Rust vote traces and the final rankings and scores.

| Join order, host first | Ticks to completion | Host after disconnect |
| --- | ---: | --- |
| Unlimited, Rust Port, CE | 6,456 | Rust Port |
| Rust Port, CE, Unlimited | 5,663 | CE |
| CE, Unlimited, Rust Port | 5,864 | Unlimited |

After each scoreboard, disconnect the first player without quitting through the menus. Wait for both survivors to confirm the second player as host. Rejoin the first player, then disconnect and rejoin the third. Check that both returning clients see two remote skaters in the same game. CE can omit a custom hair mesh sent by the unmodified Rust Port. A fresh Rust Port skater passed the appearance check.

Additional scenarios exercised the following paths.

- Unlimited transferred hosting to the Rust Port. CE proposed Campus Cruiser (`race_univ_01`). Unlimited accepted, reaching the two-of-three majority. The Rust Port started the race and all three clients completed it. In a separate lobby both Rust clients declined and the mode stayed on Hall of Meat.
- Unlimited disconnected during judging and returned to the pre-game lobby with CE hosting. The two finishers agreed on 32 transitions and both ranked scores. CE also logged a zero-rank placeholder for the original player. After the round, CE proposed Campus Cruiser, the returning Unlimited client accepted and all three played the race in the same lobby. All 15 transitions and the results matched.
- The server's embedded [name table](../../crates/skate2-net/data/challenge_names.json) now includes the 113 distinct keys and English titles from the linked base game's `Skate3Data::online_spots` across all network types. This lets the server name proposals and public games without a game installation. Unlisted keys still display as `Unknown`.

These runs cover the local server's protocol and client behavior. They do not measure internet latency, live service policy or NAT traversal.

### Recheck a match

Use a single private server log and the client traces from a fresh two- or three-player game. Enable `SKATE2_TRACE_ONLINE=1` and `SKATE2_TRACE_CAREER=1` for Rust clients and `--online-trace` for CE. Keep raw logs private because they include identifiers.

```text
python tools/check_online_round.py --require-looks ots_univ_01_ol server.log unlimited.log peer.log
python tools/check_online_round.py --require-looks freeskate server.log unlimited.log peer.log
python tools/check_online_round.py hom_univ_01 server.log unlimited.log rust.log ce.log --rejoins unlimited-return.log ce-return.log
python tools/test_check_online_round.py
```

The checker compares the first finished match up to its scoreboard, including each transition tick, all player identities, rankings, scores and the vote stream between Rust clients. It normalizes CE's zero-based ticks. A premature departure or a failed skinning update fails the check. `--require-looks` also checks for rejected or default appearances. For the three-player sequence above, supply the returning original host and third guest logs in that order with `--rejoins`. A deliberate mid-round departure needs a separate comparison of the surviving clients and is excluded from this full-round check.

### What peers see

The recipe message uses the shared Skate 2 disc models and textures. The original receivers support at most four models in a component. A missing model can remove a whole component and invalidate the later palette indices. Unlimited filters the outgoing copy, remaps surviving bone palettes, and leaves the saved skater and local replays intact. The extra waistband and generated piercing meshes use different skin palettes even when they share a disc asset path. They stay out of the stock recipe. Standalone boxers use their original shorts mesh on the wire.

A successful recipe transfer does not prove visual identity, full DLC coverage, public matchmaking, latency tolerance, voting, larger lobbies, disconnect recovery or host migration.

### Sharing an Unlimited skater with Community Edition

S3CE's [remote look reader](https://github.com/l-S4M-l/Skate-3-Community-Edition/blob/4e5777d0534031278fde08a9823b986f9c6618eb/online/src/remote_look.cpp)
can select an embedded created skater in a Skate 2 recipe. That selection
replaces the whole outfit. Unlimited builds a matching body and wardrobe
from the linked Skate 3 catalog, includes Skate 2 part references and
provides a second set of choices for receivers without Skate 2. Those
substitutes, particularly hair, skin and clothing, can look different.

The shared recipe resolves Unlimited's extra decal geometry back to its
stock arenas before checking installed assets. This keeps a printable
T-shirt from being replaced with a default hoodie. Unlimited peers can
still recover the original version when the full detail fits.

When an [item-enabled server](ce-items.md) grants the extension, CE
chooses a list of installed parts according to its mounts. A printable
Skate 3 shirt takes priority where the imported shirt loses the print.
The alternatives match sleeve openings and skin coverage together.
For unmatched shoes and wheels the lookup uses mean diffuse RGB distance
with a preference for the same model, brand and wear state. Only the
material IDs are stored.

The exporter flattens worn shirt layers, hat and deck artwork into
separate stills where an eligible projected decal exists. Supported
local tattoos can use stills or animation pages. Tattooed limbs use
native CE body parts so the two arms have separate UV regions. The
exporter applies the saved placement to each frame before mapping it
to those regions. See [the outfit checks](../evidence/ce-outfit.md). Sparse final pages
are avoided when the complete loop can still run at 9 fps. Fitted
pants use one textured mesh with separate UV regions for denim,
underwear, belt and hardware. CE supplies the rig and weights.
Opaque stills use BC1 and transparent stills use BC3. The receiver
requests every uncached entry regardless of its mounts, so both
lists share the same custom content.

Expect differences in lighting, face shape, picture alignment, fabric
details and fit. Clothing prints are static even when the source moves.
The exporter does not transport arbitrary mod archives, every piercing
or all local shader effects. The standard Rust Port uses the portable
base recipe and does not render CE attachments.

The server requests worn items by hash and may cache and relay them to
other players. Only equip artwork you are willing to share. Set
`SKATE2_NO_CE_ITEMS=1` before launching to disable the CE extension.
The regular Skate 2 recipe still includes Unlimited tattoo previews.
If the extension is unavailable, the local Skate 3 catalog is missing,
or the extra profile cannot be built within the recipe limit, the
ordinary recipe remains usable. Item delivery can finish after joining.
A server granting the extension does not guarantee a particular client
supports the embedded look or every item kind.

### Seeing Community Edition cosmetics in Unlimited

A CE peer can send a portable Skate 2 character with an embedded S3LOOK1 outfit.
When the server grants item sharing, Unlimited requests the equipped pack materials
from that peer's manifest. While the files arrive the ordinary outfit can appear.
The remote skater is rebuilt in the background using locally available base models
and verified S3CI content. This restores optional slots such as a cap even
when CE omits the entire component from the portable version.

Unlimited can replace a local item's render geometry with the primary CE
mesh. Joint names map to the local model's bone palette. Unweighted meshes
and vertices with missing joints follow the nearest vertex on the base
garment. The receiver converts metre coordinates to packed character space,
builds a tangent frame from the UVs and normals, and removes cloth bindings
that referenced the old vertex order. Native cloth simulation does not run
on the replacement.

For packs containing auxiliary maps, the character and CAS shaders use the
normal direction, roughness, metalness, ambient occlusion and emissive maps
under Unlimited lighting. The two additional textures use the existing
character samplers. They store the tangent normal in AG, roughness in R and
metalness in B on one texture, with emission in RGB and occlusion in A on
the other. OpenGL normals invert the green component. Color-only packs keep
their ordinary shading path. The decoded texture budget is 16 million texels
per character before mipmaps.

For best results link the Skate 3 data in Unlimited. Missing models may still
fall back to standard parts, which can fit a print differently. The receiver
requires a compatible catalog model for the slot. Secondary body cut meshes,
independent props without a catalog base, and CE rope dynamics are outside
this path. Downloads do not install packs in Edit Skater. A profile without
the portable character, a server without item
sharing or a client with `SKATE2_NO_CE_ITEMS=1` cannot use this path.

To check both join orders, equip a CE skater with three distinct asymmetric
color patterns on a cap, shoes and deck. Use a local relay with item sharing.
Compare captures in Unlimited after the second character build. With
`SKATE2_TRACE_ONLINE=1`, check the requested material count, the restored
models and each slot's applied texture count. Repeat with item sharing off
to check the portable fallback.

On December 29, 2026 a loopback comparison with the stock CE executable
used 256-square striped test images on a fitted cap, skate shoes and deck.
The old receiver substituted all three parts. The new receiver restored all
11 components without substitution and rendered the pink cap, turquoise shoes
and yellow board both in Unlimited-hosted freeskate and when joining a
CE-hosted Clocktower S.K.A.T.E. lobby. The three checked payloads totaled
98,496 bytes before transport overhead. Both games had the other disc linked.

A second loopback check used a 343-vertex replacement hat with a flared brim,
custom shoes and a deck. With and without Skate 2 mounted in CE, Unlimited
received the same three items and showed all 11 components. Disabling
auxiliary maps removed the green emissive region while preserving the mesh.
A separate pass with the hat weighted to the head also rendered. These checks
used generated test assets and a linked Skate 3 disc in Unlimited.

### Checking CE picture compatibility offline

Run `cargo run --release -p skate2-core --example ce_picture -- input.gif output.s3ci`
with a new destination, then set `SKATE2_TEST_CE_PICTURE` to its absolute path and run
`cargo test --release -p skate2-net --lib moving_picture_reaches -- --ignored`.
The example writes an S3CI v1 moving picture, using a generated reference
`local-png:<printed name>` and revision `1`. It samples the loop onto 128-pixel
tiles on up to six BC3 pages. The test checks byte-for-byte delivery through
the server and that a peer without item support receives no item messages.
This is an in-memory interoperability test. It sends nothing to a live lobby.
Keep the generated picture out of source control.

On 26 December 2026, two Campus S.K.A.T.E. loopback tests alternated
hosting between Unlimited and CE v0.5.2 with a 64 MiB server item cache.
With the receiver cache empty the server checked three uploads. CE built
a created skater, reported two pictures drawn with zero left out, played
both pictures (81 and 11 frames), and equipped a 4,235-vertex pants mesh
including its liner. These counts describe the test outfit. For another
outfit, compare the sender's item count with the receiver's final look
after transfer. Check the waistband from behind while pushing. An earlier
mesh without the liner left a visible gap even though CE accepted the file.

In a separate two-Unlimited run the receiver had no AnimatedGraphics
directory. It restored 11 slots and played four- and five-frame previews.
These checks exercise joining and several turns on a private server.
They do not verify the public server's cache configuration, exact skin UV
alignment, or completion of a full match.

### Campus S.K.A.T.E.

In an already linked lobby, observe both clients during the start barrier.
The lobby view should remain until the overview. A real area change still
uses the loading cover. With online tracing on, check `cover false` at the
initial streamer wait and `online stream ready` after the readiness checks.
During a copy turn compare the set and attempted stick diagrams with the
original HUD. Themed layouts use the same two gesture clips, including
stance mirroring. Voting and spectator prompts use the original movies.

## Client compatibility and room access

Unlimited puts Lobby Browser and Join By Code first. Freeskate and
Unranked → Custom Match offer Join, Create Private and Create Public.
The separate Allowed Clients row applies to new rooms only. Everyone
is the default. It also offers each of S2U (Unlimited), S2R (Rust Port)
and S3CE (Community Edition), and each pair. The creator can host a
room for a different client. The guest rule belongs to the room and
survives host migration. Changing location does not change the rule.

On a supporting server the browser labels the current host with an
asterisk, even if that player no longer occupies slot zero. The studio
list shows phase and players. Native cards keep the Y roster popup.
In a room the skater's appearance identifies their likely client as it
arrives. A question mark means the client is unknown. These are
compatibility hints. Tutorial and pro skaters can have no customization
block. In that case Unlimited sends an empty block with an identity stamp
on the wire and removes the block when receiving it. The original save
and offline replay are unchanged. A legacy build can send a plain Rust
Port recipe.
The badges do not verify identity, exact build number or installed maps.

The server and client negotiate bit 24 of the existing optional extension.
On a negotiated connection the client sends reliable request 0x70 with
a guest mask immediately before explicit creation. Bits 0, 1 and 2
denote S2R, S2U and S3CE. The server consumes it once, filters listings
and searches, and checks admission including lobby codes. The standard
wire format for a listed room stays intact. Only participating browsers
get decorated names. Disabling the extension also disables client filters.
An older server still allows Everyone and ordinary private codes. If the
server cannot enforce a restricted choice, Unlimited refuses that creation.
A disallowed direct join or code is treated as no match before the
server leaves the current room. A private room stays unlisted even for
eligible clients. Its code does not override the audience.
There is no automatic kick on these servers. The old kick action can
exclude everyone sharing the same network address.

### What peers can render

| Feature | Another Unlimited client | S3CE with item support | Stock Rust Port |
|---|---|---|---|
| Worn base pieces | Original selection when installed, otherwise portable components | Mounted pieces or CE substitutes | Portable Skate 2 components |
| Waist, belt and boxer layer | Waist, independent cuff rolls and materials from recipe. Fabric and chain motion from received pose | Single fitted textured pants item when supported | Stock pants fit |
| Worn tattoos | Placement, poster and bounded motion preview when space permits | Reprojected still or animation, subject to body and UV differences | No Unlimited tattoo decoder |
| Shirt graphic | Shared preview with matching materials | Flattened artwork on a printable equivalent | No CE item renderer |
| Deck and hardware | Selection, finish settings and shared print previews | Installed mesh, baked grip finish on supported decks, projected deck art and equivalent hardware | Stock deck and hardware available to that build |
| [Gestures](../evidence/gesture-authoring.md) and falls | Sampled body pose | Sampled pose on CE rig | Sampled body pose |
| Sidekick | Handset, opening, closing and tapping on FX1 builds | No handset | No handset |
| Wipeout effects | Visible injuries, detached gear and body parts, spray and recent ground marks on FX1 builds, subject to preferences | Ordinary wipeout pose | Ordinary wipeout pose |
| Broken deck | Split, wear at break and both moving pieces on FX1 builds | Intact deck | Intact deck |
| Body proportions and progressive deck wear | X2 presentation | CE defaults for these adjustments | Rust Port defaults |
| Time and weather | Host sky on X2 | Local | Local |
| City travel | X2 destination effects | Local | Local |
| Menus, theme, camera settings and local music | Each viewer's own settings | CE settings | Rust Port settings |

### Effects compatibility

The FX1 marker in the online identity stamp advertises the presentation
decoder. Both players need it. There is no effects upload when the sender
has no participating peers. A remote who has not advertised support never
drives these draws. Going idle clears the extra record. A player leaving
the room also removes their capability. The normal network pose and the
custom board recipe stay independent of the effects.

Every third simulation tick the sender takes a self-contained snapshot.
The phone carries only held and tap state. The receiver animates the hand
and the prop locally. Album covers, menu contents, swivel audio, zoom,
input bindings and button identities stay on the originating computer.
The other channels use a nearby world origin and fixed-point transforms
at 1/256 metre resolution. Up to 12 spray elements and eight recent
ground marks per skater are shared. Local marks keep priority when the
scene is full. Both ends apply their own gore settings. These effects
cannot change another player's physics, damage, score or respawn. Local
replay capture does not archive remote effects.

The optional record uses spare capacity in the frame's integer list.
The first 37 audio words stay intact and the final two flag words repeat
at the end. An updated server removes UFX1 from both current and baseline
frames for S2R and S3CE. An older relay might forward the unused data
in a mixed room. It cannot provide client filtering. Installing a new
game executable does not update a separately operated server.

### Shared appearance, arrivals and weather

Updated clients append `:X2` to their FX1 identity stamp. A sender uses the
extension only when all its known FX1 recipients support it. An older
Unlimited participant therefore keeps the room on legacy effects. The
server's portable projection for S2R and S3CE is unchanged.

* The skater's ten proportions are the saved hundredths of a percent,
  bounded by the same limits as Edit Skater. The receiver derives a rig
  from the local bone names and received parents and inverse bind pose.
  Both tick and interpolated draws use those values. A stock fit clears
  the extra scale data. Movement, collision and scoring do not use it.
* Intact deck wear is quantized to 16 bits. At break the existing shard
  record takes over. Each viewer's material and wear preset still apply.
* City map travel produces a short arrival at the destination. The camera
  stays with its owner. Taxi uses the existing route and clearance probes.
  If there is no suitable lane the arrival falls back to dust. Underground
  uses the ground opening. Skater Flight uses descending streaks. Orbit,
  Full Flight, Quick Flight and Dust use the grain burst. Off skips the cue.
  The renderer supports one travel ground effect and one taxi at a time.
* The current host supplies the lighting hour (or vanilla lighting), the
  weather selection and the progress of dynamic fronts and passing storms.
  Guests use these for presentation while the host's sample is available.
  Their own graphics settings, precipitation volume, local snow history,
  physics and saved preferences stay local. Host migration selects the next
  host's own settings. No environmental data is written to a guest's save.

The optional prefix adds a four-byte header. Custom proportions add 20
bytes, the host sky adds eight, and an arrival adds 16 or 24. These sizes
are before frame compression. Non-finite coordinates, invalid body scales
and unknown weather selections are rejected. Travel draws are limited to
a 64 m window on each axis.

#### Checking X2 locally

Run two clients against a loopback city server with separate scratch saves
and `SKATE2_TRACE_ONLINE=1`. Use opposite body adjustments. After both
skaters load, check the received values against the other save on each
client. On the host, `SKATE2_DIAGNOSTIC_PEER_FX=1` alternates the legacy
break fixture with an intact wear ramp for the final 90 ticks of each
300-tick cycle. This fixture only runs on loopback.

* Set different static hours and use Rain and Coastal Fog on opposite
  clients. With `SKATE2_DIAGNOSTIC_ONLINE_MAKE_HOST=1020`, check for the
  incoming host's own sky on the previous host after the handoff.
* Travel within view of the other player at Waterfront. Check the arrival
  on the observer and confirm the effect ends. Test Underground, Taxi
  and Skater Flight separately.
* Replace the guest with a pre-X2 FX1 build. The sender must stay on FX1
  and the guest should still see phone, break and injury updates.

### Online Hall of Meat

While an online Hall of Meat round owns the match, Fatal Bails and Broken
Limb Physics are off. Auto-Respawn and Hall of Meat Scoring are on. The
same five-second wipeout limit as local Hall of Meat prevents an unsettled
ragdoll from holding the turn indefinitely. Gameplay ignores a hidden HUD
preference for that match. Pauses, cutscenes and results keep their own
visibility rules. Visual gore, the screen treatment and the minimap remain
personal choices. The match overrides never write to the profile and end
with the round, including on disconnect. They do not apply in lobby skate.

### Check a lobby before joining

In **Online > Lobby Browser**, press **Y** for details. The games listed
under Mounted are on your PC. A ready room has a matching challenge in
your catalog. That check cannot guarantee every file is intact. Filters
indicates server support for restricting clients, independent of the
room's current policy. The star marks the host. A plus on an S2U tag
means the server received that player's effects capability. An unmarked
player may still be uploading or using a server without that indicator.

The updated Unlimited server lists compatible rooms first, then public
rooms with unavailable challenges. Pressing **A** on an unavailable room
opens details without leaving the current session. Check the game's link
and any required packs in DLC. Unknown keys can also mean another build.
Quick Match still excludes missing maps. Existing servers may omit these
rooms or return a generic refusal by code. Updating a client cannot change
those servers.

### Compare an outfit

Open the online hub with **Back**, choose **Player List**, select a
player, then **My outfit on their client**. Use up/down for items,
left/right for Unlimited, Rust Port and both CE mount scenarios, and
**B** to return. The initial view follows the detected client. Unknown
clients start on Unlimited. CE starts with Skate 2 mounted because the
peer does not broadcast that setting.

The reference is the local wearable mesh with its source diffuse or a
still of the shared graphic. The expected result uses the last outgoing
recipe and generated CE profile. A fitted download is a custom garment.
A CE substitute is a different model. A baked print is a flattened
graphic, even if the local original moves. Animated means the export
included a motion preview. This is a local comparison, not an
acknowledgement from another PC. It cannot verify item downloads, exact
shading, disabled effects, installed DLC or a server's profile support.

For a loopback check, set `SKATE2_DIAGNOSTIC_ONLINE_HUB_OUTFIT=40` on
one client in a two-player free skate with a custom skater. After both
players load, the controller visits the first peer, switches views,
browses items and returns. Enable `SKATE2_TRACE_ONLINE=1` to log the
selected rows.

### Unlimited city freeskate

Use an updated Unlimited server and matching clients. Create a freeskate
at **All of New San Van**. Select **Create Public** or **Create Private**
and set **Allowed Clients** to **S2U only**. The lobby browser
shows the skating count out of 16 and a separate TV count out of four.
A normal eight-seat listing means the extended city rules are inactive.
The public service is deployed separately.

* Open **Pause > Challenge Map** to pick a Skate 2 city location. Travel
  belongs to the local skater. Other players stay in the same city.
  The map excludes outside worlds, DLC areas and career missions.
* Once 16 people are skating, use **Watch** in Lobby Browser. Spectators
  can cycle cameras with **LB + B**. **Pause > Join
  Freeskate** becomes available when a skating slot opens. The first
  successful claim takes the vacancy. Watching does not reserve a place.
* For larger groups, the corner HUD keeps the local entry and a count
  of skaters and spectators. Use the online hub's Player List for all names.
* The city stays in free skate. To play scored matches or activities,
  create a regular room. Existing match sizes and voting stay unchanged.

The server checks the S2U audience and city capability before admission.
Only the New San Van whole-world key on an explicit S2U-only freeskate
creation opens the larger room. Slots 0 through 15 skate. Slots 16
through 19 can receive frames but cannot send skating frames to peers
or inherit the host role. A successful claim reassigns the existing
user to an open slot in one server update. Last-skater departure ends
the room. Quick Match only admits skaters.

### Name colors and map arrows

Use **Play > Online > Name Color** before joining a room. The wheel uses the
Edit Skater controls. Move the left stick or tap the D-pad, then use the
triggers for brightness. A saves, B discards and X restores automatic colors.
The preference lives in `online-name-color.txt` under the save root. Missing
or invalid values select the automatic palette.

Unlimited reads the optional six-digit RGB suffix on the outfit identity
stamp when a look arrives. There is no color traffic on pose ticks. Older
clients can still use their own palette. The native first eight colors are
unchanged and slots nine through sixteen have distinct defaults. Colors
are cosmetic and can coincide. Read the name to distinguish players.

The overhead name, minimap arrow and Challenge Map arrow use the same color.
Arrows follow the remote presentation sample, including its heading. The
minimap clamps distant players to its rim. Nearby arrows separate slightly
when they overlap. City spectators have no marker.

### Full-city performance

In city freeskate the sender can bundle two three-tick intervals while the
root is stable, the board is still and the state flags agree. The extra
delay for a stationary pose is at most three simulation ticks. Teleports
flush immediately. Active challenges use their existing cadence. The relay
reuses a delta only for matching acknowledgement state and the same effects
format on the same incoming run. This optimization needs a rebuilt server.

The renderer caches up to twelve painted frames within a 12 MiB budget per
animated target for small source loops. This includes mip data and source
pixels. Misses still paint normally. No cache crosses an outfit or an
animation plan. Remote tattoos use a 512-pixel skin target and 1024-pixel
atlas minimum, retaining any higher resolution native inputs. This reduces
extra upscaling for small transmitted graphics. Local art stays full size.

#### Local stress check

One 3840x2160 Unlimited renderer, a loopback dedicated server and fifteen
protocol clients at Waterfront. Each guest replayed staggered samples from
a captured skater with a custom board, clothing and two animated tattoos.
The recording included diagnostic phone, injury and broken-deck states.
The workload measures concurrent presentation and relay, not sixteen PCs
or the cost of an internet match.

| Stationary group | Earlier build | Updated |
| --- | ---: | ---: |
| Median FPS | 4.33 | 117.16 |
| Median working set (MiB) | 4120 | 2623 |
| Guest upload (KiB/s) | 4.26 | 3.00 |
| Guest download (KiB/s) | 40.30 | 19.96 |

Medians use complete frame-profile windows after 18 seconds. Traffic is
mean UDP payload at the replay clients from replay second ten onward.
Initial outfit transfers are excluded. Arrival timing, packet loss,
animation complexity and camera framing can all change these figures.

A separate moving run used two wardrobe profiles, with animated ink on ten
of the fifteen guests. The driver added staggered position changes to
captured samples at the full 20 runs per second. It measured 125.48 median
FPS and 4.77 KiB/s up and 34.29 KiB/s down per guest. No stationary
bundles were used in that run. Both tests used synthetic motion and effects,
so they do not predict bandwidth during independent trick sequences.

### Other differences and next steps

Chat, proposals and the stock challenge state use separate messages.
CE tournament brackets and commentator controls have no Unlimited
client screen. A server with tournament code does not add that UI.

The challenge catalog still depends on each installed game and DLC.
An accepted lobby invitation cannot install missing maps. A working
skater preview does not imply that the matching challenge, its camera,
or its menu exists on that client. The host controls the round and
challenge state. Each client draws the HUD and runs local presentation.

Recommended next steps, in order

1. Test handshake and item caching through host changes, late joins,
   packet loss and reconnects on the intended multiplayer service.
2. Add remote effects to saved replays and interpolate fast-moving pieces
   between snapshots. Track per-player bandwidth in crowded rooms.
3. Add CE bracket and spectator controls where the server supports them.
