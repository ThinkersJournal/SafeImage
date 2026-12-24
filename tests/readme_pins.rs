// SPDX-License-Identifier: MIT OR Apache-2.0
//! README claims that no other test asserts (found by reading every README claim against the tests):
//! the wire tag bytes, the quickstart error text, the feature set and the version in the install line.

use safeimage::hash::{Frame, FrameError};

/// "`FrameError` implements `Display`, so `{e}` works": each variant prints a non-empty message that
/// differs from its `Debug` form and from the other variants' messages.
#[test]
fn frame_error_display_is_a_message_for_each_variant() {
    let zero = Frame::new(&[], 0, 4).unwrap_err();
    let short = Frame::new(&[0u8; 47], 4, 4).unwrap_err();
    let long = Frame::new(&[0u8; 49], 4, 4).unwrap_err();
    assert_eq!(zero, FrameError::ZeroDimension);
    let shown = [zero.to_string(), short.to_string(), long.to_string()];
    for (e, s) in [&zero, &short, &long].into_iter().zip(&shown) {
        assert!(!s.is_empty());
        assert_ne!(s, &format!("{e:?}"));
    }
    assert_ne!(shown[0], shown[1]);
    assert_ne!(
        shown[1], shown[2],
        "the two lengths differ, so the messages do"
    );
    assert!(
        shown[1].contains("47") && shown[1].contains("48"),
        "{}",
        shown[1]
    );
    assert!(
        shown[2].contains("49") && shown[2].contains("48"),
        "{}",
        shown[2]
    );
}

/// The install line says `version = "0.3"`; the crate is a 0.3.x release.
#[test]
fn readme_install_version_matches_the_crate() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("safeimage = \"0.3\""));
    assert!(
        env!("CARGO_PKG_VERSION").starts_with("0.3."),
        "README says 0.3; Cargo.toml is {}",
        env!("CARGO_PKG_VERSION")
    );
}

/// "Exactly two features exist": `reference-support` and `wire`, and no default feature.
#[test]
fn exactly_two_features_and_none_by_default() {
    let manifest = include_str!("../Cargo.toml");
    let section = manifest
        .split("\n[features]")
        .nth(1)
        .expect("a [features] table")
        .split("\n[")
        .next()
        .unwrap();
    let mut names: Vec<&str> = section
        .lines()
        .filter(|l| !l.trim_start().starts_with('#') && l.contains('='))
        .map(|l| l.split('=').next().unwrap().trim())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["reference-support", "wire"]);
}

/// The crate is `no_std`: the attribute is at the top of `lib.rs`.
#[test]
fn crate_is_no_std() {
    let lib = include_str!("../src/lib.rs");
    assert!(lib.lines().any(|l| l.trim() == "#![no_std]"));
}

#[cfg(feature = "wire")]
mod wire_tags {
    use safeimage::matcher::{
        Classification, CleanBasis, KnownMatch, MatchOutcome, MatchType, Unavailable,
    };
    use safeimage::wire::codec::{decode_hashes, decode_outcome, encode_outcome};

    /// README: reason bytes `0..=7` in the order of the variants.
    #[test]
    fn every_unavailable_reason_has_its_documented_byte() {
        let all = [
            Unavailable::NotConfigured,
            Unavailable::Disabled,
            Unavailable::Timeout,
            Unavailable::ServerError,
            Unavailable::Throttled,
            Unavailable::CredentialsRefused,
            Unavailable::MalformedResponse,
            Unavailable::TestValueInProduction,
        ];
        for (byte, reason) in all.into_iter().enumerate() {
            let bytes = encode_outcome(&MatchOutcome::Unavailable(reason));
            assert_eq!(bytes, [1, 1, byte as u8], "{reason:?}");
            assert_eq!(
                decode_outcome(&bytes),
                Ok(MatchOutcome::Unavailable(reason))
            );
        }
    }

    fn match_prefix(classification: Classification, match_type: MatchType) -> Vec<u8> {
        encode_outcome(&MatchOutcome::Match(KnownMatch {
            classification,
            match_type,
            details: vec![],
        }))
    }

    /// README: classification `0` other (then a string), `1` harmful or abusive, `2` CSAM; match
    /// type `0` near, `1` exact; tag `2` is a match; an empty detail list is a zero count.
    #[test]
    fn classification_and_match_type_bytes() {
        assert_eq!(
            match_prefix(Classification::Other("x".into()), MatchType::Near),
            [1, 2, 0, 1, 0, 0, 0, b'x', 0, 0, 0, 0, 0]
        );
        assert_eq!(
            match_prefix(Classification::HarmfulAbusive, MatchType::Near),
            [1, 2, 1, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            match_prefix(Classification::Csam, MatchType::Exact),
            [1, 2, 2, 1, 0, 0, 0, 0]
        );
    }

    /// README's worked example: clean, list version `v1`, checked at 5.
    #[test]
    fn readme_clean_example_bytes() {
        let outcome = MatchOutcome::Clean(CleanBasis {
            list_version: Some("v1".to_string()),
            checked_at: Some(5),
        });
        let hex: Vec<String> = encode_outcome(&outcome)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            hex.join(" "),
            "01 00 01 02 00 00 00 76 31 01 05 00 00 00 00 00 00 00"
        );
    }

    /// README's `decode_hashes(&[])` example: an empty message is an error, not a panic.
    #[test]
    fn empty_hash_message_is_refused() {
        assert!(decode_hashes(&[]).is_err());
    }
}
