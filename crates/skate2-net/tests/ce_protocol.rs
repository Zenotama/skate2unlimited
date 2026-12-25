//! Interoperability vectors from S3CE 5d05895e's C++ client_message encoders.
//! These cover the message layer only. An empty hardware list exercises the codec
//! without recording identifiers. It does not represent a valid login.
use skate2_net::protocol::{ClientMessage, PlayNow, PlayNowMode, challenge};
use skate2_net::transport::PROTOCOL_VERSION;

#[test]
fn community_edition_protocol_20() {
    assert_eq!(PROTOCOL_VERSION, 20);
    let version = "skate2-pc/0.1.0/net2";
    let university = 0x0e23_490a_dff9_a71b;
    let messages = [
        (
            "000654657374657214736b617465322d70632f302e312e302f6e65743200",
            ClientMessage::Hello {
                nickname: "Tester".into(),
                game_version: version.into(),
                hardware: vec![],
            },
        ),
        (
            "01020008011ba7f9df0a49230e00001ba7f9df0a49230e14736b617465322d70632f302e312e302f6e657432",
            ClientMessage::PlayNow(PlayNow {
                mode: PlayNowMode::Freeskate,
                ranked: false,
                challenge_type: challenge::ONLINE_FREE_SKATE,
                challenge_key: Some(university),
                private: false,
                create: false,
                fallback_key: university,
                game_version: version.into(),
            }),
        ),
        (
            "17011ba7f9df0a49230e",
            ClientMessage::Content(vec![university]),
        ),
        (
            "1c001100000000ce56000000000000",
            ClientMessage::ChallengeProposal {
                kind: 0,
                id: 17,
                challenge_type: 0,
                challenge_key: 22_222,
            },
        ),
        ("1205636166c3a9", ClientMessage::Chat("café".into())),
        ("1b40e20100", ClientMessage::JoinByCode { code: 123_456 }),
    ];
    for (hex, message) in messages {
        let bytes: Vec<_> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        assert_eq!(ClientMessage::decode(&bytes).unwrap(), message);
        assert_eq!(message.encode(), bytes);
    }
}
