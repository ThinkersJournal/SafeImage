// SPDX-License-Identifier: MIT OR Apache-2.0
#![no_main]
//! Hash text parsing: never panics; accepts exactly 64 ASCII hex digits; what it accepts prints
//! back as the same text in lowercase.
use libfuzzer_sys::fuzz_target;
use safeimage::hash::Hash256;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else {
        return;
    };
    let plain_ok = text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit());
    match Hash256::from_hex(text) {
        Ok(h) => {
            assert!(plain_ok, "accepted {text:?}");
            assert_eq!(h.to_hex(), text.to_ascii_lowercase());
        }
        Err(_) => assert!(!plain_ok, "rejected {text:?}"),
    }
});
