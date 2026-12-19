// SPDX-License-Identifier: MIT OR Apache-2.0
#![no_main]
//! The WebAssembly boundary's message decoders: arbitrary bytes are an error or a value, never a
//! panic, and a decoded hash list never claims more hashes than the input has room for.
//! The decoder source is included by path because `safeimage-wasm` builds only as a `cdylib`.
use libfuzzer_sys::fuzz_target;

#[path = "../../wasm/src/codec.rs"]
#[allow(dead_code)]
mod codec;

fuzz_target!(|data: &[u8]| {
    let _ = codec::decode_outcomes(data);
    if let Ok(hashes) = codec::decode_hashes(data) {
        assert!(hashes.len() * 32 <= data.len());
    }
});
