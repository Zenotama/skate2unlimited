//! Shared build inputs for the game and the dedicated server. The updater trusts only
//! Unlimited's signing key. Multiplayer uses an independently supplied key file, or a
//! fresh local identity for an unconfigured build.

use sha2::{Digest, Sha256};

#[path = "../crates/skate2-update/src/release_key.rs"]
mod release_key;

/// The upstream multiplayer release supported by this protocol implementation.
/// Independent of the Unlimited package version, like CE's online release target.
const ONLINE_RELEASE: &str = "0.3.9";

fn online_key() -> Option<String> {
    let path = std::path::PathBuf::from(std::env::var_os("SKATE2_ONLINE_KEY_FILE")?);
    assert!(path.is_absolute(), "SKATE2_ONLINE_KEY_FILE must be an absolute file path");
    let name = path.to_str().expect("online key path must be UTF-8");
    assert!(!name.contains(['\r', '\n']), "invalid online key path");
    println!("cargo:rerun-if-changed={name}");
    let contents = std::fs::read_to_string(path).expect("cannot read SKATE2_ONLINE_KEY_FILE");
    Some(release_key::parse(&contents).expect("online key file must contain 64 hexadecimal digits"))
}

pub fn emit(inputs: &[&str]) {
    println!("cargo:rerun-if-env-changed=SKATE2_ONLINE_KEY_FILE");
    println!("cargo:rerun-if-env-changed=SKATE2_RELEASE_SECRET");
    for path in inputs {
        println!("cargo:rerun-if-changed={path}");
    }
    let online = online_key();
    if let Some(raw) = std::env::var_os("SKATE2_RELEASE_SECRET") {
        let key = raw.to_str().and_then(release_key::parse).expect("Unlimited update key must contain 64 hexadecimal digits");
        assert!(online.as_ref() != Some(&key), "use separate keys for multiplayer and Unlimited updates");
        let update = ed25519_dalek::SigningKey::from_bytes(&release_key::update_signing_seed(&key)).verifying_key();
        println!("cargo:rustc-env=SKATE2_UPDATE_PUBLIC_KEY={}", hex(update.as_bytes()));
    }
    // Keep key material out of Cargo's stdout and rustc environment.
    let secret = online.as_deref().map_or_else(random, release);
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
    std::fs::write(out.join("online-build.bin"), secret).expect("write multiplayer identity");
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut hex, byte| {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// Use the existing release derivation with the multiplayer compatibility version.
fn release(key: &str) -> [u8; 32] {
    let digest = Sha256::new().chain_update(b"skate2 release build\0").chain_update(key).chain_update(b"\0").chain_update(ONLINE_RELEASE).finalize();
    let mut secret = [0_u8; 32];
    secret.copy_from_slice(&digest);
    secret
}

fn random() -> [u8; 32] {
    let mut secret = [0_u8; 32];
    getrandom::fill(&mut secret).expect("the system's random source");
    secret
}
