// SPDX-License-Identifier: MIT OR Apache-2.0
//! `Reader::u64` and `Reader::flag` read the bytes they are given and consume exactly what they
//! read. Written for the three `cargo-mutants` timeouts in `src/wire/codec.rs` at 953006b
//! (`Reader::u64` returning `Ok(0)` or `Ok(1)`, `Reader::flag` returning `Ok(false)`).
#![cfg(feature = "wire")]

use safeimage::wire::codec::{CodecError, Reader, Writer};

#[test]
fn u64_reads_eight_little_endian_bytes_and_consumes_them() {
    let mut w = Writer::new();
    w.u64(0x0102_0304_0506_0708);
    w.u64(u64::MAX);
    let bytes = w.finish();
    let mut r = Reader::new(&bytes).expect("version");
    assert_eq!(r.u64(), Ok(0x0102_0304_0506_0708));
    assert_eq!(r.u64(), Ok(u64::MAX));
    assert_eq!(r.end(), Ok(()));
    assert_eq!(r.u64(), Err(CodecError::Truncated));
}

#[test]
fn flag_reads_zero_and_one_and_refuses_the_rest() {
    let bytes = [1u8, 1, 0, 2];
    let mut r = Reader::new(&bytes).expect("version");
    assert_eq!(r.flag(), Ok(true));
    assert_eq!(r.flag(), Ok(false));
    assert_eq!(r.flag(), Err(CodecError::Malformed));
    assert_eq!(r.end(), Ok(()));
    assert_eq!(r.flag(), Err(CodecError::Truncated));
}
