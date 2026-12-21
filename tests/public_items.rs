// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tests for public items that had no test of their own: `Hash256::from_hex` (error paths and
//! round trip), `Hash256::get_bit`, `MatchRequest::from_dihedral`, `Secret::expose`,
//! `Credentials::get`.

use safeimage::hash::{Frame, Hash256, HexError, pdq_dihedral};
use safeimage::matcher::{HashKind, MatchRequest};
use safeimage::report::{Credentials, Secret, SlotKey};

// ---- Hash256::from_hex ----------------------------------------------------------------------

#[test]
fn from_hex_rejects_every_wrong_length_and_reports_the_byte_count() {
    for len in [0usize, 1, 63, 65, 128] {
        let text = "a".repeat(len);
        assert_eq!(
            Hash256::from_hex(&text),
            Err(HexError::Length { actual: len }),
            "length {len}"
        );
    }
    // Length is counted in bytes, not characters: 32 two-byte characters are 64 bytes but not hex.
    let wide = "é".repeat(32);
    assert_eq!(wide.len(), 64);
    assert_eq!(Hash256::from_hex(&wide), Err(HexError::Digit { index: 0 }));
    let short_wide = "é".repeat(31);
    assert_eq!(
        Hash256::from_hex(&short_wide),
        Err(HexError::Length { actual: 62 })
    );
}

#[test]
fn from_hex_names_the_first_bad_digit_at_any_position() {
    for index in [0usize, 3, 4, 31, 32, 60, 63] {
        let mut text = "0".repeat(64).into_bytes();
        text[index] = b'g';
        let text = String::from_utf8(text).unwrap();
        assert_eq!(
            Hash256::from_hex(&text),
            Err(HexError::Digit { index }),
            "bad digit at {index}"
        );
    }
    // With two bad digits the first one is reported.
    let mut text = "0".repeat(64).into_bytes();
    text[10] = b'z';
    text[5] = b' ';
    let text = String::from_utf8(text).unwrap();
    assert_eq!(Hash256::from_hex(&text), Err(HexError::Digit { index: 5 }));
}

#[test]
fn from_hex_takes_either_case_and_round_trips_to_lowercase() {
    let lower = "0123456789abcdeffedcba9876543210a5a5a5a5c3c3c3c3deadbeef00ff00ff";
    let upper = lower.to_ascii_uppercase();
    let a = Hash256::from_hex(lower).unwrap();
    assert_eq!(Hash256::from_hex(&upper).unwrap(), a);
    assert_eq!(a.to_hex(), lower);
    // Word 15 is written first: the leading four digits are the top word.
    assert_eq!(a.words()[15], 0x0123);
    assert_eq!(a.words()[0], 0x00ff);
}

#[test]
fn the_error_messages_name_the_problem() {
    let e = Hash256::from_hex("abc").unwrap_err();
    assert!(e.to_string().contains("64"), "{e}");
    assert!(e.to_string().contains('3'), "{e}");
    let e = Hash256::from_hex(&"x".repeat(64)).unwrap_err();
    assert!(e.to_string().contains("byte 0"), "{e}");
}

// ---- Hash256::get_bit -----------------------------------------------------------------------

#[test]
fn get_bit_reads_bit_k_of_word_k_div_16() {
    for k in 0..256usize {
        let mut w = [0u16; 16];
        w[k >> 4] = 1 << (k & 15);
        let h = Hash256::from_words(w);
        for probe in 0..256usize {
            assert_eq!(h.get_bit(probe), probe == k, "set {k}, probe {probe}");
        }
    }
}

#[test]
fn get_bit_wraps_modulo_256_like_upstream() {
    let mut w = [0u16; 16];
    w[0] = 1; // bit 0
    w[15] = 0x8000; // bit 255
    let h = Hash256::from_words(w);
    assert!(h.get_bit(256) && h.get_bit(512) && h.get_bit(0));
    assert!(h.get_bit(255) && h.get_bit(511));
    assert!(!h.get_bit(1) && !h.get_bit(257));
    assert!(!Hash256::zero().get_bit(12345));
}

// ---- MatchRequest::from_dihedral ------------------------------------------------------------

#[test]
fn from_dihedral_carries_all_eight_hashes_in_order() {
    let rgb: Vec<u8> = (0..64u32 * 64 * 3).map(|i| (i * 7 % 256) as u8).collect();
    let frame = Frame::new(&rgb, 64, 64).unwrap();
    let eight = pdq_dihedral(&frame);
    let req = MatchRequest::from_dihedral(&eight);
    assert_eq!(req.kind(), HashKind::Pdq);
    assert_eq!(req.hashes().len(), 8);
    assert_eq!(req.hashes(), &eight.hashes[..]);
}

// ---- Secret::expose and Credentials::get ----------------------------------------------------

#[test]
fn expose_returns_the_value_it_was_given_and_debug_hides_it() {
    let s = Secret::new("tok-123");
    assert_eq!(s.expose(), "tok-123");
    assert_eq!(Secret::new(String::from("")).expose(), "");
    assert!(!format!("{s:?}").contains("tok-123"));
}

#[test]
fn credentials_get_returns_the_value_for_its_key_only() {
    let a = SlotKey::new("api-key").unwrap();
    let b = SlotKey::new("other").unwrap();
    let missing = SlotKey::new("absent").unwrap();
    let creds = Credentials::new()
        .with(a.clone(), Secret::new("one"))
        .with(b.clone(), Secret::new("two"));
    assert_eq!(creds.get(&a).map(Secret::expose), Some("one"));
    assert_eq!(creds.get(&b).map(Secret::expose), Some("two"));
    assert!(creds.get(&missing).is_none());
}

#[test]
fn credentials_get_treats_blank_as_absent_and_later_value_replaces() {
    let k = SlotKey::new("api-key").unwrap();
    for blank in ["", " ", "\t\n  "] {
        let creds = Credentials::new().with(k.clone(), Secret::new(blank));
        assert!(creds.get(&k).is_none(), "blank {blank:?}");
        assert!(!creds.has(&k));
    }
    let creds = Credentials::new()
        .with(k.clone(), Secret::new("first"))
        .with(k.clone(), Secret::new("second"));
    assert_eq!(creds.get(&k).map(Secret::expose), Some("second"));
    // Replacing with a blank value removes the usable credential.
    let creds = creds.with(k.clone(), Secret::new(" "));
    assert!(creds.get(&k).is_none());
}

// ---- randomised hash parsing (no extra dependency: a fixed-seed xorshift) ----------------------

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn from_hex_never_panics_and_agrees_with_a_plain_check_on_random_text() {
    let alphabet = b"0123456789abcdefABCDEFgxz -_\xc3\xa9";
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..20_000 {
        let len = [0usize, 63, 64, 64, 64, 65][(xorshift(&mut s) % 6) as usize];
        let mut bytes = Vec::with_capacity(len);
        for _ in 0..len {
            // Mostly hex digits so that valid 64-digit strings actually occur.
            let b = if xorshift(&mut s).is_multiple_of(8) {
                alphabet[(xorshift(&mut s) % alphabet.len() as u64) as usize]
            } else {
                b"0123456789abcdef"[(xorshift(&mut s) % 16) as usize]
            };
            bytes.push(b);
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        let plain_ok = text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit());
        match Hash256::from_hex(&text) {
            Ok(h) => {
                assert!(plain_ok, "accepted {text:?}");
                assert_eq!(h.to_hex(), text.to_ascii_lowercase());
            }
            Err(_) => assert!(!plain_ok, "rejected {text:?}"),
        }
    }
}

#[test]
fn a_built_report_debug_prints_the_size_only() {
    use safeimage::report::BuiltReport;
    let r = BuiltReport {
        bytes: b"personal data".to_vec(),
        content_type: "text/plain".into(),
    };
    assert_eq!(format!("{r:?}"), "BuiltReport { bytes: 13 }");
}

#[test]
fn the_default_quality_floor_is_49_and_usable_means_strictly_above() {
    use safeimage::hash::{Hash256, Pdq, QUALITY_FLOOR_DEFAULT};
    assert_eq!(QUALITY_FLOOR_DEFAULT, 49);
    let at = |quality| Pdq {
        hash: Hash256::zero(),
        quality,
    };
    assert!(!at(QUALITY_FLOOR_DEFAULT).is_usable(QUALITY_FLOOR_DEFAULT));
    assert!(at(QUALITY_FLOOR_DEFAULT + 1).is_usable(QUALITY_FLOOR_DEFAULT));
    assert!(!at(0).is_usable(0));
}
