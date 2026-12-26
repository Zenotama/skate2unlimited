//! The PC port's online play: a dedicated server in the role of EA's "RB" game servers, and
//! the game's client of it. Players exchange replay frames instead of the original's
//! lockstep pad input; the lobby, matchmaking and challenge flow follow `Sk8::Net`'s
//! messages. See `docs/online/`.

/// Show Online on a normal launch. An explicit offline launch keeps the local
/// Skate.Reel shortcut and disables all client sign-in paths.
pub fn online_play_enabled() -> bool {
    static ENABLED: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("SKATE2_UNLIMITED_ONLINE").is_none_or(|value| value == "1"));
    *ENABLED
}

pub const ONLINE_PLAY_DISABLED: &str = "Online play disabled for this launch.";

pub mod ce_items;
pub mod clients;
pub mod client;
pub mod codec;
pub mod crypto;
pub mod frames;
pub mod hardware;
mod json;
pub mod moderation;
pub mod panel;
pub mod protocol;
pub mod range;
pub mod server;
pub mod stats;
pub mod tournament;
pub mod transport;
pub mod words;

#[cfg(test)]
mod tests;
