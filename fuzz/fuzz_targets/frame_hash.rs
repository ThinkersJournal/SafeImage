// SPDX-License-Identifier: MIT OR Apache-2.0
#![no_main]
//! Frame construction and hashing on arbitrary bytes: two bytes pick a small width and height, the
//! rest is the pixel buffer. A frame that builds is hashed; nothing panics, and a frame that does
//! not build is an error value, never a hash.
use libfuzzer_sys::fuzz_target;
use safeimage::hash::{Frame, pdq_dihedral};

fuzz_target!(|data: &[u8]| {
    let [w, h, rgb @ ..] = data else {
        return;
    };
    let (w, h) = (u32::from(*w % 80), u32::from(*h % 80));
    match Frame::new(rgb, w, h) {
        Ok(frame) => {
            let eight = pdq_dihedral(&frame);
            assert!(eight.quality <= 100);
            let _ = eight.hashes[0].to_hex();
        }
        Err(_) => assert!(w == 0 || h == 0 || rgb.len() != (w * h * 3) as usize),
    }
});
