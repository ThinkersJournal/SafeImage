// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `wire` byte codecs refuse what they must refuse and read what they must read. Each test
//! here pins a mutant from `tests/reference/mutants.py` (`wcodec:`, `wecodec:`) that the
//! round-trip tests did not catch.
#![cfg(feature = "wire")]

use safeimage::evidence::{ActorId, ClearApproval, TwoPeople};
use safeimage::matcher::{MatchOutcome, Unavailable};
use safeimage::wire::codec::{
    CodecError, VERSION, decode_hashes, decode_outcomes, encode_outcomes,
};
use safeimage::wire::evidence_codec::{decode_approval, encode_approval};

fn hash_message(bytes: &[u8; 32]) -> Vec<u8> {
    let mut m = vec![VERSION];
    m.extend_from_slice(&1u32.to_le_bytes());
    m.extend_from_slice(bytes);
    m
}

#[test]
fn hash_words_are_little_endian_pairs() {
    let mut b = [0u8; 32];
    for (i, x) in b.iter_mut().enumerate() {
        *x = i as u8 + 1; // all distinct, so a swapped pair changes the hash
    }
    let got = decode_hashes(&hash_message(&b)).expect("decodes");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].to_bytes(), b);
    // First word is bytes 0 and 1, low byte first: 0x0201.
    assert_eq!(got[0].to_bytes()[0], 1);
    assert_eq!(got[0].to_bytes()[1], 2);
}

#[test]
fn hash_list_refuses_trailing_bytes() {
    let mut m = hash_message(&[7u8; 32]);
    assert!(decode_hashes(&m).is_ok());
    m.push(0);
    assert_eq!(decode_hashes(&m), Err(CodecError::TrailingBytes));
}

#[test]
fn outcome_list_refuses_trailing_bytes() {
    let list = vec![MatchOutcome::Unavailable(Unavailable::Timeout)];
    let mut m = encode_outcomes(&list);
    assert_eq!(decode_outcomes(&m), Ok(list));
    m.push(0);
    assert_eq!(decode_outcomes(&m), Err(CodecError::TrailingBytes));
}

#[test]
fn approval_tag_two_is_unknown() {
    let a = ActorId::new("a").unwrap();
    let b = ActorId::new("b").unwrap();
    let two = ClearApproval::Two(TwoPeople::new(a, b).unwrap());
    let mut m = encode_approval(&two);
    assert_eq!(decode_approval(&m), Ok(two));
    assert_eq!(m[1], 1, "tag byte follows the version byte");
    m[1] = 2;
    assert_eq!(decode_approval(&m), Err(CodecError::UnknownTag));
}
