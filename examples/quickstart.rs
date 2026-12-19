// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README quickstart, kept runnable: `cargo run --example quickstart`. A test
//! (`tests/readme.rs`) fails if this file and the README snippet drift apart.
use safeimage::hash::{Frame, QUALITY_FLOOR_DEFAULT, pdq_dihedral};

fn main() {
    let (w, h) = (64u32, 64u32);
    let rgb: Vec<u8> = (0..w * h * 3).map(|i| (i * 7 % 256) as u8).collect();
    let frame = match Frame::new(&rgb, w, h) {
        Ok(frame) => frame,
        // FrameError (non-exhaustive): zero size, too many pixels, or a buffer that is not
        // width x height x 3 bytes. Any of them means "cannot scan", never "clean".
        Err(e) => {
            eprintln!("cannot scan this frame: {e:?}");
            return;
        }
    };
    let eight = pdq_dihedral(&frame); // all eight orientations, one quality
    if eight.quality <= QUALITY_FLOOR_DEFAULT {
        // Unhashable or unreliable: that is "cannot scan", never "clean". Hold the frame
        // (do not call it clean) and send it to your review path; do not match this hash.
        eprintln!("hold: quality {} is at or below the floor", eight.quality);
        return;
    }
    println!("{}", eight.hashes[0].to_hex());
}
