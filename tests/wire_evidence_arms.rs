// SPDX-License-Identifier: MIT OR Apache-2.0
//! The evidence case kind, review and destruction-basis arms, the clear approval arms and the
//! first arms of the match outcome: each has its documented tag byte and decodes back to itself.
//! Written for the `cargo-mutants` misses in `src/wire/evidence_codec.rs` and `codec.rs`
//! at 953006b (docs/MUTATION.md).
#![cfg(feature = "wire")]

use safeimage::evidence::{CaseKind, ClearApproval, DestructionBasis, ReviewOutcome};
use safeimage::matcher::{Classification, MatchOutcome, MatchType};
use safeimage::wire::codec::{CodecError, decode_outcome};
use safeimage::wire::evidence_codec::{decode_approval, decode_case, encode_approval, encode_case};

fn s(t: &str) -> Vec<u8> {
    let mut v = (t.len() as u32).to_le_bytes().to_vec();
    v.extend_from_slice(t.as_bytes());
    v
}

fn u64b(n: u64) -> Vec<u8> {
    n.to_le_bytes().to_vec()
}

/// version byte, kind, created_at, then `rest`.
fn case(kind: u8, rest: &[u8]) -> Vec<u8> {
    let mut v = vec![1u8, kind];
    v.extend(u64b(7));
    v.extend_from_slice(rest);
    v
}

/// review none, no files, no hold, no destruction.
const EMPTY_TAIL: [u8; 1 + 4 + 1 + 1] = [0, 0, 0, 0, 0, 0, 0];

#[test]
fn every_case_kind_has_its_tag_byte_and_round_trips() {
    let kinds = [
        (CaseKind::KnownHash, 0u8),
        (CaseKind::Classifier, 1),
        (CaseKind::RemovalRequest, 2),
        (CaseKind::ModeratorSighting, 3),
    ];
    for (k, tag) in kinds {
        let bytes = case(tag, &EMPTY_TAIL);
        let c = decode_case(&bytes).expect("decodes");
        assert_eq!(c.kind, k, "tag {tag} decodes to {k:?}");
        assert_eq!(c.created_at, 7);
        assert_eq!(encode_case(&c), bytes, "{k:?} encodes to tag {tag}");
    }
    assert_eq!(
        decode_case(&case(4, &EMPTY_TAIL)),
        Err(CodecError::UnknownTag)
    );
}

#[test]
fn review_outcomes_have_their_tag_bytes() {
    for (tag, want) in [
        (0u8, ReviewOutcome::Confirmed),
        (1, ReviewOutcome::FalsePositive),
    ] {
        let mut rest = vec![1, tag];
        rest.extend(u64b(9));
        rest.extend([0, 0, 0, 0, 0, 0]);
        let bytes = case(0, &rest);
        let c = decode_case(&bytes).expect("decodes");
        assert_eq!(c.review, Some((want, 9)));
        assert_eq!(encode_case(&c), bytes);
    }
    let mut rest = vec![1, 2];
    rest.extend(u64b(9));
    rest.extend([0, 0, 0, 0, 0, 0]);
    assert_eq!(decode_case(&case(0, &rest)), Err(CodecError::UnknownTag));
}

#[test]
fn destruction_bases_have_their_tag_bytes() {
    // review none, no files, no hold, destruction present
    let head = [0u8, 0, 0, 0, 0, 0, 1];

    let mut le = head.to_vec();
    le.push(0);
    le.extend(s("req-1"));
    le.extend(u64b(11));
    le.push(1);
    le.extend(s("alice"));
    le.extend(s("bob"));
    let bytes = case(1, &le);
    let c = decode_case(&bytes).expect("decodes");
    let d = c.destruction.as_ref().expect("destruction");
    assert_eq!(
        d.basis,
        DestructionBasis::LawEnforcementRequest {
            request_ref: "req-1".into()
        }
    );
    assert_eq!(d.at, 11);
    assert_eq!(d.by.as_ref().map(|t| t.first().as_str()), Some("alice"));
    assert_eq!(encode_case(&c), bytes);

    let mut ex = head.to_vec();
    ex.push(1);
    ex.extend(u64b(12));
    ex.push(0);
    let bytes = case(1, &ex);
    let c = decode_case(&bytes).expect("decodes");
    let d = c.destruction.as_ref().expect("destruction");
    assert_eq!(d.basis, DestructionBasis::ClearedAndExpired);
    assert_eq!((d.at, d.by.is_none()), (12, true));
    assert_eq!(encode_case(&c), bytes);

    let mut bad = head.to_vec();
    bad.push(2);
    bad.extend(u64b(12));
    bad.push(0);
    assert_eq!(decode_case(&case(1, &bad)), Err(CodecError::UnknownTag));
}

#[test]
fn clear_approval_has_tags_0_one_and_1_two() {
    let mut one = vec![1u8, 0];
    one.extend(s("alice"));
    let a = decode_approval(&one).expect("decodes");
    assert!(matches!(&a, ClearApproval::One(x) if x.as_str() == "alice"));
    assert_eq!(encode_approval(&a), one);

    let mut two = vec![1u8, 1];
    two.extend(s("alice"));
    two.extend(s("bob"));
    let a = decode_approval(&two).expect("decodes");
    assert!(matches!(&a, ClearApproval::Two(t) if t.second().as_str() == "bob"));
    assert_eq!(encode_approval(&a), two);

    assert_eq!(decode_approval(&[1, 2]), Err(CodecError::UnknownTag));
}

#[test]
fn match_outcome_classification_0_is_other_and_match_type_0_is_near() {
    // version, OUT_MATCH, classification 0 + text, match type 0, no details
    let mut b = vec![1u8, 2, 0];
    b.extend(s("spam"));
    b.extend([0, 0, 0, 0, 0]);
    match decode_outcome(&b).expect("decodes") {
        MatchOutcome::Match(m) => {
            assert_eq!(m.classification, Classification::Other("spam".into()));
            assert_eq!(m.match_type, MatchType::Near);
            assert!(m.details.is_empty());
        }
        other => panic!("expected a match, got {other:?}"),
    }
}
