//! Client families are compatibility hints, never authentication.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Family {
    Rust = 1,
    Unlimited = 2,
    Community = 4,
}

impl Family {
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Rust => "S2R",
            Self::Unlimited => "S2U",
            Self::Community => "S3CE",
        }
    }

    pub fn from_connect(features: Option<u32>) -> Self {
        match features {
            Some(bits) if bits & FEATURE != 0 => Self::Unlimited,
            Some(_) => Self::Community,
            None => Self::Rust,
        }
    }

    // On a legacy service only the actual look is available after joining.
    pub fn from_look(data: &[u8]) -> Option<Self> {
        if data.starts_with(b"S3\x01") {
            return Some(Self::Community);
        }
        if data.first() != Some(&1) {
            return None;
        }
        let contains = |tag: &[u8]| data.windows(tag.len()).any(|w| w == tag);
        Some(
            if contains(b"ULLOOK1:")
                || contains(b"ULTAT1:")
                || contains(b"ULART1:")
                || contains(b"ULCLIENT")
            {
                Self::Unlimited
            } else if contains(b"S3LOOK1:") {
                Self::Community
            } else {
                Self::Rust
            },
        )
    }
}

pub const FEATURE: u32 = 1 << 24;
/// An extended free skate is never turned into an eight-player challenge.
/// Fixed slots 0..16 skate and 16..20 watch. No change to the score table.
pub const CITY_FEATURE: u32 = 1 << 25;
pub const CITY_KEY: u64 = 0x709b_11f7_05ce_25de;
pub const CITY_SKATERS: u8 = 16;
// PlayNow ignores fallback_key when a challenge key is specified.
// This opt-in tag lets the server coalesce simultaneous automatic
// launches without changing the meaning of a manual Host request.
pub const CITY_AUTO: u64 = u64::from_be_bytes(*b"ULHUB001");
pub const CITY_CAPACITY: u8 = CITY_SKATERS + 4;
pub const AUDIENCES: [(&str, u8); 7] = [
    ("Everyone", 7),
    ("S2R + S2U", 3),
    ("S2U only", 2),
    ("S3CE only", 4),
    ("S2R only", 1),
    ("S2U + S3CE", 6),
    ("S2R + S3CE", 5),
];

pub fn label(family: Family, host: bool, name: &str) -> String {
    let mut s = format!("[{}{}] {name}", family.tag(), if host { "*" } else { "" });
    while s.len() > crate::protocol::MAX_NAME {
        s.pop();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn looks_and_room_filters() {
        assert_eq!(
            Family::from_look(b"\x01ULCLIENT S3LOOK1:"),
            Some(Family::Unlimited)
        );
        assert_eq!(Family::from_look(b"S3\x01"), Some(Family::Community));
        assert_eq!(Family::from_look(&[1]), Some(Family::Rust));
        assert_eq!(Family::from_look(&[]), None);
        assert!(label(Family::Community, true, &"é".repeat(50)).len() <= crate::protocol::MAX_NAME);
        let mut selections = AUDIENCES.map(|(_, mask)| mask);
        selections.sort();
        assert_eq!(selections, [1, 2, 3, 4, 5, 6, 7]);
    }
}
