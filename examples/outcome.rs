// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README `wire` outcome example: run with `cargo run --example outcome --features wire`.
use safeimage::matcher::{CleanBasis, MatchOutcome};
use safeimage::wire::codec::{decode_outcome, encode_outcome};

fn main() {
    // "No known match" from list version v1, checked at Unix second 5.
    let outcome = MatchOutcome::Clean(CleanBasis {
        list_version: Some("v1".to_string()),
        checked_at: Some(5),
    });
    let bytes = encode_outcome(&outcome);
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    println!("{}", hex.join(" ")); // 01 00 01 02 00 00 00 76 31 01 05 00 00 00 00 00 00 00
    let back = decode_outcome(&bytes).expect("a message the encoder wrote decodes");
    assert_eq!(back, outcome);
    println!("{back:?}");
}
