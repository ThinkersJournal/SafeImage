// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README `wire` feature example: run with `cargo run --example wire --features wire`.
use safeimage::wire::codec::decode_hashes;

fn main() {
    // An empty message is refused, never a panic.
    assert!(decode_hashes(&[]).is_err());
    println!("ok");
}
