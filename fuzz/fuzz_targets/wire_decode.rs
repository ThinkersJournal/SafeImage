// SPDX-License-Identifier: MIT OR Apache-2.0
#![no_main]
//! The WebAssembly package's byte decoders on arbitrary input: the first byte picks a decoder, the
//! rest is the message. Every decoder returns a value or an error and none panics. A decoded
//! outcome is encoded again and must decode to the same outcome.
use libfuzzer_sys::fuzz_target;
use safeimage::wire::{codec, evidence_codec as ec, report_codec as rc};

fuzz_target!(|data: &[u8]| {
    let [which, bytes @ ..] = data else {
        return;
    };
    match which % 14 {
        0 => {
            if let Ok(o) = codec::decode_outcome(bytes) {
                assert_eq!(codec::decode_outcome(&codec::encode_outcome(&o)), Ok(o));
            }
        }
        1 => drop(codec::decode_outcomes(bytes)),
        2 => drop(codec::decode_hashes(bytes)),
        3 => drop(rc::decode_state(bytes)),
        4 => drop(rc::decode_step(bytes)),
        5 => drop(rc::decode_answer(bytes)),
        6 => drop(ec::decode_two(bytes)),
        7 => drop(ec::decode_event(bytes)),
        8 => drop(ec::decode_approval(bytes)),
        9 => drop(ec::decode_states(bytes)),
        10 => drop(ec::decode_state_found(bytes)),
        11 => drop(ec::decode_clocks(bytes)),
        12 => drop(ec::decode_case(bytes)),
        _ => drop(codec::Reader::new(bytes)),
    }
});
