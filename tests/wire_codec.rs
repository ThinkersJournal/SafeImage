// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `wire` byte codecs refuse what they must refuse and read what they must read. Each test
//! here pins a mutant from `tests/reference/mutants.py` (`wcodec:`, `wecodec:`) that the
//! round-trip tests did not catch.
#![cfg(feature = "wire")]

use safeimage::evidence::EvidenceEvent;
use safeimage::evidence::{ActorId, ClearApproval, TwoPeople};
use safeimage::matcher::{MatchOutcome, Unavailable};
use safeimage::wire::codec::{
    CodecError, VERSION, decode_hashes, decode_outcomes, encode_outcomes,
};
use safeimage::wire::evidence_codec::{
    decode_approval, decode_event, encode_approval, encode_event,
};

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

#[test]
fn readme_worked_event_bytes() {
    // The two byte strings the README gives for an evidence event.
    assert_eq!(encode_event(&EvidenceEvent::PutSucceeded), [0x01, 0x00]);
    let two = TwoPeople::new(ActorId::new("a").unwrap(), ActorId::new("b").unwrap()).unwrap();
    let e = EvidenceEvent::DecidedWithoutEvidence(two);
    let bytes = [0x01, 0x03, 0x01, 0, 0, 0, 0x61, 0x01, 0, 0, 0, 0x62];
    assert_eq!(encode_event(&e), bytes);
    assert_eq!(decode_event(&bytes), Ok(e));
}

/// The bytes in the README's worked byte table: on each line, the leading two-digit hex tokens.
fn readme_table_bytes() -> Vec<u8> {
    let readme = include_str!("../README.md");
    let start = readme.find("  ```text\n  01 ").expect("README byte table");
    let body = &readme[start + "  ```text\n".len()..];
    let block = &body[..body.find("```").expect("closing fence")];
    let mut out = Vec::new();
    for line in block.lines() {
        for tok in line.split_whitespace() {
            if tok.len() == 2 && tok.bytes().all(|b| b.is_ascii_hexdigit()) {
                out.push(u8::from_str_radix(tok, 16).unwrap());
            } else {
                break;
            }
        }
    }
    out
}

#[test]
fn readme_byte_table_is_what_the_encoder_writes() {
    let two = TwoPeople::new(ActorId::new("a").unwrap(), ActorId::new("b").unwrap()).unwrap();
    let e = EvidenceEvent::DecidedWithoutEvidence(two);
    let table = readme_table_bytes();
    assert_eq!(table.len(), 12, "the table holds 12 bytes");
    assert_eq!(encode_event(&e), table);
    assert_eq!(decode_event(&table), Ok(e));
    // Known-bad control: one flipped byte in the table no longer matches, and does not decode to it.
    let mut bad = table.clone();
    bad[6] ^= 1; // the id byte "a" becomes "`"
    assert_ne!(encode_event(&EvidenceEvent::PutSucceeded), bad);
    assert_ne!(
        decode_event(&bad).ok().map(|x| encode_event(&x)),
        Some(table)
    );
}

#[test]
fn readme_decode_edge_cases() {
    use safeimage::wire::codec::CodecError;
    use safeimage::wire::evidence_codec::decode_event;
    // tag byte missing
    assert_eq!(decode_event(&[1]).unwrap_err(), CodecError::Truncated);
    // first id is not UTF-8
    assert_eq!(
        decode_event(&[1, 3, 1, 0, 0, 0, 0xff, 1, 0, 0, 0, b'b']).unwrap_err(),
        CodecError::Malformed
    );
    // first id is a lone space: whitespace is refused
    assert_eq!(
        decode_event(&[1, 3, 1, 0, 0, 0, b' ', 1, 0, 0, 0, b'b']).unwrap_err(),
        CodecError::Malformed
    );
    // an id whose length runs past the buffer is Truncated, not Malformed
    assert_eq!(
        decode_event(&[1, 3, 200, 0, 0, 0, b'a']).unwrap_err(),
        CodecError::Truncated
    );
    // an id of 129 bytes that is fully present is Malformed
    let mut long = vec![1, 3, 129, 0, 0, 0];
    long.extend(std::iter::repeat_n(b'a', 129));
    long.extend([1, 0, 0, 0, b'b']);
    assert_eq!(decode_event(&long).unwrap_err(), CodecError::Malformed);
    // tags 0 to 2 take no payload; tags above 3 are unknown; 128 bytes is accepted
    assert_eq!(
        decode_event(&[1, 0, 0]).unwrap_err(),
        CodecError::TrailingBytes
    );
    assert_eq!(
        decode_event(&[1, 2, 0]).unwrap_err(),
        CodecError::TrailingBytes
    );
    assert_eq!(decode_event(&[1, 4]).unwrap_err(), CodecError::UnknownTag);
    let mut ok = vec![1, 3, 128, 0, 0, 0];
    ok.extend(std::iter::repeat_n(b'a', 128));
    ok.extend([1, 0, 0, 0, b'b']);
    assert!(decode_event(&ok).is_ok());
    // UTF-8 is checked before the whitespace rule: 0xff is Malformed whichever way it would have been judged
    assert_eq!(
        decode_event(&[1, 3, 2, 0, 0, 0, 0xff, b' ']).unwrap_err(),
        CodecError::Malformed
    );
    // string read order: length prefix, bytes, UTF-8, then the id rules
    assert_eq!(
        decode_event(&[1, 3, 1, 0]).unwrap_err(),
        CodecError::Truncated
    );
    assert_eq!(
        decode_event(&[1, 3, 200, 0, 0, 0, b'a']).unwrap_err(),
        CodecError::Truncated
    );
    // trailing byte after tag 3
    assert_eq!(
        decode_event(&[1, 3, 1, 0, 0, 0, b'a', 1, 0, 0, 0, b'b', 0]).unwrap_err(),
        CodecError::TrailingBytes
    );
    // same person is exact string equality
    assert!(decode_event(&[1, 3, 1, 0, 0, 0, b'a', 1, 0, 0, 0, b'A']).is_ok());
    assert_eq!(
        decode_event(&[1, 3, 1, 0, 0, 0, b'a', 1, 0, 0, 0, b'a']).unwrap_err(),
        CodecError::SamePerson
    );
    // U+2003 (EM SPACE) is Unicode White_Space
    assert_eq!(
        decode_event(&[1, 3, 3, 0, 0, 0, 0xe2, 0x80, 0x83, 1, 0, 0, 0, b'b']).unwrap_err(),
        CodecError::Malformed
    );
    // the first id is checked before the second is read: a bad first id with no second id is Malformed
    assert_eq!(
        decode_event(&[1, 3, 1, 0, 0, 0, b' ']).unwrap_err(),
        CodecError::Malformed
    );
}

/// The README's "Match outcomes (layer 2)" bytes: what it says is what the codec reads and writes.
#[test]
fn readme_outcome_layout() {
    use safeimage::matcher::{
        Classification, CleanBasis, Digest, KnownMatch, MatchDetail, MatchType,
    };
    use safeimage::wire::codec::{decode_outcome, encode_outcome};

    let list: Vec<u8> = vec![
        1, 2, 0, 0, 0, // version, two outcomes
        0, 1, 2, 0, 0, 0, b'v', b'1', 1, 5, 0, 0, 0, 0, 0, 0, 0, // clean
        1, 2, // unavailable, timeout
    ];
    let want = vec![
        MatchOutcome::Clean(CleanBasis {
            list_version: Some("v1".into()),
            checked_at: Some(5),
        }),
        MatchOutcome::Unavailable(Unavailable::Timeout),
    ];
    assert_eq!(decode_outcomes(&list), Ok(want.clone()));
    assert_eq!(encode_outcomes(&want), list);

    let one: Vec<u8> = vec![
        1, 2, 2, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, b'm', 1, 0, 0, 0, b'1', 0,
    ];
    let m = MatchOutcome::Match(KnownMatch {
        classification: Classification::Csam,
        match_type: MatchType::Exact,
        details: vec![MatchDetail {
            digests: vec![Digest {
                algorithm: "m".into(),
                value: "1".into(),
            }],
            listed_at: None,
        }],
    });
    assert_eq!(decode_outcome(&one), Ok(m.clone()));
    assert_eq!(encode_outcome(&m), one);

    // Stated rules: reason above 7 reads as 6; unknown outcome tag is unavailable, never clean;
    // unknown classification or match type is UnknownTag; trailing bytes are refused.
    assert_eq!(
        decode_outcome(&[1, 1, 200]),
        Ok(MatchOutcome::Unavailable(Unavailable::MalformedResponse))
    );
    assert_eq!(
        decode_outcome(&[1, 9]),
        Ok(MatchOutcome::Unavailable(Unavailable::MalformedResponse))
    );
    assert_eq!(
        decode_outcome(&[1, 2, 3, 0, 0, 0, 0, 0]),
        Err(CodecError::UnknownTag)
    );
    assert_eq!(
        decode_outcome(&[1, 2, 1, 2, 0, 0, 0, 0]),
        Err(CodecError::UnknownTag)
    );
    assert_eq!(
        decode_outcome(&[1, 1, 2, 0]),
        Err(CodecError::TrailingBytes)
    );
    // The rules the README states for fields: unknown tag has no payload, flags 0 or 1, UTF-8 only
    // (no id rules), first fault wins, counts past the end are Truncated, bad version first.
    assert_eq!(decode_outcome(&[1, 9, 0]), Err(CodecError::TrailingBytes));
    assert_eq!(decode_outcome(&[1, 0, 2]), Err(CodecError::Malformed));
    assert_eq!(
        decode_outcome(&[1, 0, 1, 2, 0, 0, 0, 0xff, 0xff, 0]),
        Err(CodecError::Malformed)
    );
    assert_eq!(
        decode_outcome(&[1, 0, 1, 1, 0, 0, 0, b' ', 0]),
        Ok(MatchOutcome::Clean(CleanBasis {
            list_version: Some(" ".into()),
            checked_at: None
        }))
    );
    assert_eq!(decode_outcome(&[1, 2, 3, 9]), Err(CodecError::UnknownTag));
    assert_eq!(decode_outcome(&[1, 2, 2, 5]), Err(CodecError::UnknownTag));
    assert_eq!(
        decode_outcomes(&[1, 255, 255, 255, 255, 1, 2]),
        Err(CodecError::Truncated)
    );
    assert_eq!(
        decode_outcome(&[1, 2, 1, 1, 255, 255, 255, 255]),
        Err(CodecError::Truncated)
    );
    assert_eq!(decode_outcome(&[2, 1, 2]), Err(CodecError::BadVersion));
}

/// README claims about evidence events that no other test pinned: the version check, the empty
/// buffer, a pair with one id, tag 1 without a payload, and the two-byte encodings of tags 1 and 2.
#[test]
fn readme_event_claims_without_other_tests() {
    assert_eq!(decode_event(&[]).unwrap_err(), CodecError::Truncated);
    assert_eq!(decode_event(&[2, 0]).unwrap_err(), CodecError::BadVersion);
    assert_eq!(decode_event(&[0, 0]).unwrap_err(), CodecError::BadVersion);
    // The version is checked before the tag: version 2 with an unknown tag is BadVersion.
    assert_eq!(decode_event(&[2, 9]).unwrap_err(), CodecError::BadVersion);
    // Tag 3 followed by only one id is Truncated.
    assert_eq!(
        decode_event(&[1, 3, 1, 0, 0, 0, b'a']).unwrap_err(),
        CodecError::Truncated
    );
    assert_eq!(
        decode_event(&[1, 1, 0]).unwrap_err(),
        CodecError::TrailingBytes
    );
    assert_eq!(encode_event(&EvidenceEvent::PutFailed), [0x01, 0x01]);
    assert_eq!(encode_event(&EvidenceEvent::ObjectMissing), [0x01, 0x02]);
    assert_eq!(decode_event(&[1, 1]), Ok(EvidenceEvent::PutFailed));
    assert_eq!(decode_event(&[1, 2]), Ok(EvidenceEvent::ObjectMissing));
}
