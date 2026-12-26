# Unlimited multiplayer

Open **Online** from the main menu. Selecting it starts sign-in when a nickname is available. Local footage is under **Online → Skate.Reel**. Launching the game alone does not start a multiplayer session.

On sign-in, protocol 20 sends the nickname and stable, game-specific hardware ID digests to the chosen server for moderation. These can link repeated logins from the same machine. See [hardware identifiers](../../crates/skate2-net/src/hardware.rs). Use a trusted server. Check the existing server field in `online-config.json` first. With no override in a local development build the destination is loopback on UDP port 32082.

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

Select **Online** in the main menu and enter a nickname if asked. Create a Freeskate lobby. Quit the game and stop the server with Ctrl+C when done.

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

The recipe message uses the shared Skate 2 disc models and textures. The original receivers support at most four models in a component. A missing model can remove a whole component and invalidate the later palette indices. Unlimited filters the outgoing copy, remaps surviving bone palettes, and leaves the saved skater and local replays intact. The extra waistband and generated piercing meshes use different skin palettes even when they share a disc asset path. They stay local. Standalone boxers use their original shorts mesh on the wire.

A successful recipe transfer does not prove visual identity, full DLC coverage, public matchmaking, latency tolerance, voting, larger lobbies, disconnect recovery or host migration.

### Sharing an Unlimited skater with Community Edition

S3CE's [remote look reader](https://github.com/l-S4M-l/Skate-3-Community-Edition/blob/5d05895e3575598c2ee30361011c200c6b675ab0/online/src/remote_look.cpp)
can select an embedded created skater in a Skate 2 recipe. That selection
replaces the whole outfit. Unlimited builds a matching body and wardrobe
from the linked Skate 3 catalog, includes Skate 2 part references and
provides a second set of choices for receivers without Skate 2. Those
substitutes, particularly hair, skin and clothing, can look different.

When an [item-enabled server](ce-items.md) grants the extension,
a compatible outfit with supported customizations carries this extra
profile. A worn animated tattoo has a picture reference, placement and
a bounded BC3 animation atlas. A lowered waistband uses a custom wear
style with reshaped pants geometry and the fitted liner in one mesh.
The receiver binds one pants material to both surfaces and supplies the
skinning. Expect differences in skin placement, resolution, frame timing
and fit. The separate underwear design and belt accessories stay local.
This path does not translate every custom item.

The server requests worn items by hash and may cache and relay them to
other players. Only equip artwork you are willing to share. Set
`SKATE2_NO_CE_ITEMS=1` before launching to disable the CE extension.
The regular Skate 2 recipe still includes Unlimited tattoo previews.
If the extension is unavailable, the local Skate 3 catalog is missing,
or the extra profile cannot be built within the recipe limit, the
ordinary recipe remains usable. Item delivery can finish after joining.
A server granting the extension does not guarantee a particular client
supports the embedded look or every item kind.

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
