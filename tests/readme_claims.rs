// SPDX-License-Identifier: MIT OR Apache-2.0
//! README sentences outside the `wire` section that no other test named: the Rust version, the
//! list of report steps, the strength order of outcomes, and the types of the two hash calls.

use safeimage::hash::{Frame, Hash256, pdq_dihedral};
use safeimage::matcher::{MatchOutcome, Unavailable};
use safeimage::report::Step;

/// `rust-version` from Cargo.toml, as written.
fn manifest_msrv() -> String {
    let manifest = include_str!("../Cargo.toml");
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("rust-version"))
        .expect("rust-version line");
    line.split('"').nth(1).expect("quoted version").to_string()
}

/// True when the README says "The crate needs Rust <v> or newer."
fn readme_says_msrv(readme: &str, v: &str) -> bool {
    readme.contains(&format!("The crate needs Rust {v} or newer."))
}

#[test]
fn readme_rust_version_is_the_manifest_rust_version() {
    let readme = include_str!("../README.md");
    let v = manifest_msrv();
    assert!(readme_says_msrv(readme, &v), "README does not say Rust {v}");
    // Known-bad control: a different version is not accepted, so the check can fail.
    assert!(!readme_says_msrv(readme, "1.0"));
}

/// The name the README gives each step. No wildcard arm: a new `Step` variant stops this compiling.
fn step_name(s: &Step) -> &'static str {
    match s {
        Step::Submit => "Submit",
        Step::Upload { .. } => "Upload",
        Step::Describe { .. } => "Describe",
        Step::Finish => "Finish",
        Step::Retract => "Retract",
        Step::Wait { .. } => "Wait",
        Step::Hold(_) => "Hold",
        Step::Done => "Done",
    }
}

#[test]
fn readme_lists_every_report_step() {
    let readme = include_str!("../README.md");
    let section = &readme[readme.find("## Reports (layer 4)").expect("section")..];
    let section = &section[..section.find("```rust").expect("example")];
    for name in [
        step_name(&Step::Submit),
        step_name(&Step::Finish),
        step_name(&Step::Retract),
        step_name(&Step::Done),
        "Upload",
        "Describe",
        "Wait",
        "Hold",
    ] {
        assert!(
            section.contains(&format!("`{name}`")),
            "README omits `{name}`"
        );
    }
    // Known-bad control: a name that is not a step is not found.
    assert!(!section.contains("`Bogus`"));
}

#[test]
fn outcomes_are_ordered_clean_then_unavailable_then_match() {
    use safeimage::matcher::{Classification, KnownMatch, MatchType};
    let clean = MatchOutcome::Clean(Default::default());
    let unavailable = MatchOutcome::Unavailable(Unavailable::Timeout);
    let hit = MatchOutcome::Match(KnownMatch::new(
        Classification::Csam,
        MatchType::Exact,
        Vec::new(),
    ));
    assert!(clean < unavailable, "a failure must be stronger than clean");
    assert!(unavailable < hit);
    assert!(clean < hit);
    // Known-bad control: the order is not symmetric.
    assert_eq!(unavailable.cmp(&clean), core::cmp::Ordering::Greater);
}

#[test]
fn hash_calls_have_the_types_the_readme_gives() {
    let rgb: Vec<u8> = (0..64 * 64 * 3).map(|i| (i * 7 % 256) as u8).collect();
    let frame = Frame::new(&rgb, 64, 64).expect("frame");
    let eight = pdq_dihedral(&frame);
    assert_eq!(eight.hashes.len(), 8, "an array of eight hashes");
    let q: u8 = eight.quality;
    assert!(q <= 100);
    let d: u32 = eight.hashes[0].hamming_distance(&eight.hashes[0]);
    assert_eq!(d, 0);
    // 64 hex digits, and a hash is 256 bits.
    let hex = eight.hashes[0].to_hex();
    assert_eq!(hex.len(), 64);
    assert_eq!(
        Hash256::from_hex(&hex).as_ref().ok(),
        Some(&eight.hashes[0])
    );
    // Known-bad control: a rotated image differs from the original by some bits.
    assert!(eight.hashes[0].hamming_distance(&eight.hashes[1]) > 0);
}

#[test]
fn readme_names_every_unavailable_variant_in_wire_order() {
    use safeimage::matcher::Unavailable;
    // No wildcard: a new variant stops this compiling until the README is updated.
    fn name(u: Unavailable) -> &'static str {
        match u {
            Unavailable::NotConfigured => "NotConfigured",
            Unavailable::Disabled => "Disabled",
            Unavailable::Timeout => "Timeout",
            Unavailable::ServerError => "ServerError",
            Unavailable::Throttled => "Throttled",
            Unavailable::CredentialsRefused => "CredentialsRefused",
            Unavailable::MalformedResponse => "MalformedResponse",
            Unavailable::TestValueInProduction => "TestValueInProduction",
        }
    }
    let order = [
        Unavailable::NotConfigured,
        Unavailable::Disabled,
        Unavailable::Timeout,
        Unavailable::ServerError,
        Unavailable::Throttled,
        Unavailable::CredentialsRefused,
        Unavailable::MalformedResponse,
        Unavailable::TestValueInProduction,
    ];
    let listed = order
        .iter()
        .map(|u| format!("`{}`", name(*u)))
        .collect::<Vec<_>>()
        .join(", ");
    let readme = include_str!("../README.md");
    assert!(
        readme.contains(&listed),
        "README does not list {listed} in order"
    );
    // Known-bad control: a swapped order is not in the README.
    assert!(!readme.contains("`Disabled`, `NotConfigured`"));
}

#[test]
fn readme_derives_claim_holds() {
    use safeimage::matcher::{CleanBasis, KnownMatch, MatchOutcome, Unavailable};
    use safeimage::report::{ReportState, Step};
    #[cfg(feature = "wire")]
    use safeimage::wire::codec::CodecError;
    fn full<T: std::fmt::Debug + Clone + PartialEq + Eq + PartialOrd + Ord + std::hash::Hash>() {}
    fn small<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
    fn copy<T: Copy>() {}
    fn default<T: Default>() {}
    full::<MatchOutcome>();
    full::<KnownMatch>();
    full::<CleanBasis>();
    full::<Unavailable>();
    copy::<Unavailable>();
    default::<CleanBasis>();
    #[cfg(feature = "wire")]
    {
        small::<CodecError>();
        copy::<CodecError>();
    }
    small::<ReportState>();
    small::<Step>();
    copy::<Step>();
    let readme = include_str!("../README.md");
    assert!(readme.contains("`Unavailable` is also `Copy`, `CleanBasis` is also `Default`"));
    // Known-bad control: a claim the types do not meet is absent.
    assert!(!readme.contains("`CodecError` is `Default`"));
}
