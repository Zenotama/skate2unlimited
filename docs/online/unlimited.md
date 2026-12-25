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
- A Windows Unlimited build with an authorized online credential and the 0.3.9 multiplayer target completed one live community sign-in on 25 December 2026. The earlier unconfigured build received a build refusal. The signed-in client returned to the main menu without joining a lobby. Local Freeskate passed with matching builds. Mixed-client joining, lobby codes, content filtering, proposal voting, trick results, remote appearance, disconnects and host migration still need live verification.
