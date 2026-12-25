# README claims table

Status: **rows 1-20 of 63, written by reading, not run.** Each row is a README claim, the test that pins it (by name) or UNTESTED,
and how much of the test I read (`read` = body read, `name` = matched by name only, so weaker).
Source: README.md and tests/*.rs at commit 6f94569. The count of 63 is an earlier agent's unverified read of the README.

| # | Claim | Test by name, or UNTESTED | Body |
|---|---|---|---|
| 1 | Status: published on crates.io as `safeimage` | UNTESTED (external state; a dated read with a control is possible) | - |
| 2 | "All five layers exist and are tested" | files frame.rs reference.rs matcher.rs evidence.rs report.rs classifier.rs exist; "tested" is a loose claim, not one test | name |
| 3 | Layers 1-4 WebAssembly is built in CI into an npm package | UNTESTED by cargo; CI job "npm package (packs the checked module...)" ran green on #65 | - |
| 4 | Install line `safeimage = "0.3"` | readme_install_version_matches_the_crate | read |
| 5 | Frame input is packed RGB8, row by row, top to bottom | wrong_length_is_a_typed_error_not_a_hash (size only); single_hash_and_quality_match_the_reference_exactly (row order, implied by bit-exact fixtures) | name |
| 6 | The crate does no decoding and never reads EXIF | UNTESTED (an absence; no test) | - |
| 7 | `hashes` is an array of eight `Hash256`, `hashes[0]` as given | hash_calls_have_the_types_the_readme_gives; hash_orientation_indices_match_the_readme (index 0) | read |
| 8 | The other seven are rotate 90/180/270, flip X, flip Y, transpose, anti-transpose, in order, each the hash of one transform | hash_orientation_indices_match_the_readme; from_dihedral_carries_all_eight_hashes_in_order | read (first), name (second) |
| 9 | `quality` is a u8 from 0 to 100 | hash_calls_have_the_types_the_readme_gives; no_dimension_in_a_sweep_panics_and_quality_stays_in_range | read (first), name (second) |
| 10 | A hash at or below `QUALITY_FLOOR_DEFAULT` (49) is unreliable | the_default_quality_floor_is_49_and_usable_means_strictly_above | name |
| 11 | The crate needs Rust 1.91 or newer | readme_rust_version_is_the_manifest_rust_version (checks README text equals Cargo.toml rust-version; CI MSRV job checks it builds) | read |
| 12 | A hash is 256 bits, 64 hex digits from `to_hex` | hash_calls_have_the_types_the_readme_gives (len 64, round trip) | read |
| 13 | `hamming_distance` returns differing bits as `u32` | hash_calls_have_the_types_the_readme_gives (typed `let d: u32`); identical_frames_are_distance_zero_and_a_changed_frame_is_not | read (first), name (second) |
| 14 | `MATCH_DISTANCE_DEFAULT` is 31 | the_default_match_distance_is_an_inclusive_hamming_threshold (value 31 not confirmed from the name alone) | name |
| 15 | 31 is "Meta's recommended 'similar' distance" | UNTESTED (provenance, stated; not testable) | - |
| 16 | The crate never applies the distance; matching is the host's own loop | UNTESTED (an absence) | - |
| 17 | `FrameError` implements `Display` | frame_error_display_is_a_message_for_each_variant | read |
| 18 | `{e:?}` works (Debug) | no named test; the README quickstart block is compiled as examples/quickstart.rs (readme_quickstart_is_the_example) and uses `{e:?}` | read |
| 19 | Index table: each `hashes[i]` is the hash of the image after the named transform | hash_orientation_indices_match_the_readme | read |
| 20 | Axes (x right, y down) and "exact": hashes[i] equals hashes[0] of the transformed image (distance 0) | hash_orientation_indices_match_the_readme | read |
