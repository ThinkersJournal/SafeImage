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

/// README: what each of the eight orientation hashes is, in image terms (x right, y down). Each
/// `hashes[i]` equals `hashes[0]` of the transformed image, exactly (distance 0).
#[test]
fn hash_orientation_indices_match_the_readme() {
    use safeimage::hash::pdq_dihedral;

    const N: usize = 64;
    // An asymmetric smooth image: three blobs and a ramp, so no transform maps it to itself.
    fn pixel(x: usize, y: usize) -> [u8; 3] {
        let (fx, fy) = (x as f32, y as f32);
        let blob = |cx: f32, cy: f32, s: f32| (-((fx - cx).powi(2) + (fy - cy).powi(2)) / s).exp();
        let l = (30.0
            + 120.0 * blob(14.0, 12.0, 90.0)
            + 60.0 * blob(44.0, 50.0, 40.0)
            + 200.0 * blob(52.0, 10.0, 20.0)
            + fx * 0.8)
            .min(255.0) as u8;
        [l, (l as u16 * 3 / 4) as u8, 255 - l]
    }
    // The image moved so that its pixel (x, y) lands at `to(x, y)`.
    fn moved(to: impl Fn(usize, usize) -> (usize, usize)) -> Vec<u8> {
        let mut out = vec![0u8; N * N * 3];
        for y in 0..N {
            for x in 0..N {
                let (nx, ny) = to(x, y);
                out[(ny * N + nx) * 3..][..3].copy_from_slice(&pixel(x, y));
            }
        }
        out
    }
    fn hash0(rgb: &[u8]) -> safeimage::hash::Hash256 {
        pdq_dihedral(&Frame::new(rgb, N as u32, N as u32).unwrap()).hashes[0]
    }

    let original = moved(|x, y| (x, y));
    let eight = pdq_dihedral(&Frame::new(&original, N as u32, N as u32).unwrap());
    // The claim is about the eight hashes, not their quality: this image scores low (24 in the probe)
    // and its hashes are still exact transforms of each other.
    let expected = [
        original.clone(),
        moved(|x, y| (y, N - 1 - x)), // 1: turned 90 degrees counterclockwise
        moved(|x, y| (N - 1 - x, N - 1 - y)), // 2: turned 180 degrees
        moved(|x, y| (N - 1 - y, x)), // 3: turned 90 degrees clockwise
        moved(|x, y| (x, N - 1 - y)), // 4: mirrored top to bottom
        moved(|x, y| (N - 1 - x, y)), // 5: mirrored left to right
        moved(|x, y| (y, x)),         // 6: transposed
        moved(|x, y| (N - 1 - y, N - 1 - x)), // 7: anti-transposed
    ];
    for (i, image) in expected.iter().enumerate() {
        assert_eq!(
            hash0(image).hamming_distance(&eight.hashes[i]),
            0,
            "orientation index {i}"
        );
    }
}

/// README: "Error and informational enums are `#[non_exhaustive]`: keep a fallback arm". The
/// compile-time proof for one enum is the `compile_fail,E0004` doctest on `FrameError` in `lib.rs`;
/// this reads the source for the rest of the error and informational enums, so removing the
/// attribute from any of them turns this test red. (A text check, not a compile check: it cannot see
/// an enum added later, which is why the list is explicit. FrameError is compile-proven, the other 13
/// are text-checked. False passes it cannot see: an attribute under a `#[cfg(...)]` line that makes it
/// conditional; a declaration inside a block comment or string that starts a line with `pub enum`;
/// and an enum that is not re-exported, so not reachable from another crate.)
#[test]
fn error_and_informational_enums_are_non_exhaustive() {
    let sources: [(&str, &str, &[&str]); 7] = [
        (
            "src/hash/frame.rs",
            include_str!("../src/hash/frame.rs"),
            &["FrameError"],
        ),
        (
            "src/hash/hash256.rs",
            include_str!("../src/hash/hash256.rs"),
            &["HexError"],
        ),
        (
            "src/classifier/mod.rs",
            include_str!("../src/classifier/mod.rs"),
            &["SignalError", "ClassifierError"],
        ),
        (
            "src/evidence/case.rs",
            include_str!("../src/evidence/case.rs"),
            &["CaseError", "Ineligible", "ReleaseRefusal"],
        ),
        (
            "src/matcher/protocol.rs",
            include_str!("../src/matcher/protocol.rs"),
            &["RequestError", "ProtocolError"],
        ),
        (
            "src/report/destination.rs",
            include_str!("../src/report/destination.rs"),
            &["IdError", "BuildError"],
        ),
        (
            "src/report/state.rs",
            include_str!("../src/report/state.rs"),
            &["FinishNote", "Event", "RetractError"],
        ),
    ];
    let mut checked = 0;
    for (file, text, names) in sources {
        let lines: Vec<&str> = text.lines().collect();
        for name in names {
            let decl = format!("pub enum {name} ");
            let at = lines
                .iter()
                .position(|l| l.starts_with(&decl) || l.trim_end() == format!("pub enum {name} {{"))
                .unwrap_or_else(|| panic!("{file}: no `pub enum {name}`"));
            // The attributes and doc comments directly above the declaration.
            let mut i = at;
            let mut found = false;
            while i > 0 {
                i -= 1;
                let l = lines[i].trim_start();
                if l.starts_with("#[") || l.starts_with("///") {
                    found |= l.starts_with("#[non_exhaustive]");
                } else {
                    break;
                }
            }
            assert!(found, "{file}: `{name}` is not #[non_exhaustive]");
            checked += 1;
        }
    }
    assert_eq!(checked, 14);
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
