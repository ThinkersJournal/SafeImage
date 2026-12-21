// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README report example: run with `cargo run --example report_step`.
use safeimage::report::{ReportState, Step, next_step};

fn main() {
    // A report for one file, with the destination's credentials in place. `ReportState` is a plain
    // value you store between calls; the crate keeps no state.
    let state = ReportState::new(1, true);
    let now = 1_700_000_000; // Unix seconds, supplied by you; the crate never reads a clock
    let step = next_step(&state, now);
    println!("{step:?}"); // Submit
    assert!(matches!(step, Step::Submit));

    // With no credentials the report holds, and holding is never the same as done.
    let held = next_step(&ReportState::new(1, false), now);
    println!("{held:?}"); // Hold { reason: AwaitingCredentials }
    assert!(matches!(held, Step::Hold { .. }));
}
