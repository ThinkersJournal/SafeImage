# README claims table

Status: **all 63 rows written by reading, not run.** Each row is a README claim, the test that pins it (by name) or UNTESTED,
and how much of the test I read (`read` = body read, `name` = matched by name only, so weaker).
Source: README.md and tests/*.rs at commit 6f94569 (the README's wire section is grouped into rows 55-63, so a row can hold several sentences).
The target of 63 rows came from an earlier agent's unverified count; this table is my own grouping, not a recount.
Rows whose column 3 starts with UNTESTED: 8 after the new tests (rows 1, 3, 15, 39, 41, 42, 46, 47); the new tests are committed, not yet run: see the ticket.

| # | Claim | Test by name, or UNTESTED | Body |
|---|---|---|---|
| 1 | Status: published on crates.io as `safeimage` | UNTESTED (external state; a dated read with a control is possible) | - |
| 2 | "All five layers exist and are tested" | files frame.rs reference.rs matcher.rs evidence.rs report.rs classifier.rs exist; "tested" is a loose claim, not one test | name |
| 3 | Layers 1-4 WebAssembly is built in CI into an npm package | UNTESTED by cargo; CI job "npm package (packs the checked module...)" ran green on #65 | - |
| 4 | Install line `safeimage = "0.3"` | readme_install_version_matches_the_crate | read |
| 5 | Frame input is packed RGB8, row by row, top to bottom | wrong_length_is_a_typed_error_not_a_hash (size only); single_hash_and_quality_match_the_reference_exactly (row order, implied by bit-exact fixtures) | name |
| 6 | The crate does no decoding and never reads EXIF | src_imports_no_io_clock_or_exif_and_the_only_dependency_is_libm (new, tests/claims_pins.rs: only dependency is libm; no non-comment line of src names exif or std I/O; a text check, not proof; the no-decoding half rests on the dependency list) | read (new; green and red-first at dbf0ee2, ticket kb3) |
| 7 | `hashes` is an array of eight `Hash256`, `hashes[0]` as given | hash_calls_have_the_types_the_readme_gives; hash_orientation_indices_match_the_readme (index 0) | read |
| 8 | The other seven are rotate 90/180/270, flip X, flip Y, transpose, anti-transpose, in order, each the hash of one transform | hash_orientation_indices_match_the_readme; from_dihedral_carries_all_eight_hashes_in_order | read (first), name (second) |
| 9 | `quality` is a u8 from 0 to 100 | hash_calls_have_the_types_the_readme_gives; no_dimension_in_a_sweep_panics_and_quality_stays_in_range | read (first), name (second) |
| 10 | A hash at or below `QUALITY_FLOOR_DEFAULT` (49) is unreliable | the_default_quality_floor_is_49_and_usable_means_strictly_above | name |
| 11 | The crate needs Rust 1.91 or newer | readme_rust_version_is_the_manifest_rust_version (checks README text equals Cargo.toml rust-version; CI MSRV job checks it builds) | read |
| 12 | A hash is 256 bits, 64 hex digits from `to_hex` | hash_calls_have_the_types_the_readme_gives (len 64, round trip) | read |
| 13 | `hamming_distance` returns differing bits as `u32` | hash_calls_have_the_types_the_readme_gives (typed `let d: u32`); identical_frames_are_distance_zero_and_a_changed_frame_is_not | read (first), name (second) |
| 14 | `MATCH_DISTANCE_DEFAULT` is 31 | the_default_match_distance_is_an_inclusive_hamming_threshold (value 31 not confirmed from the name alone) | name |
| 15 | 31 is "Meta's recommended 'similar' distance" | UNTESTED (provenance, stated; not testable) | - |
| 16 | `ListMatcher::new` applies `MATCH_DISTANCE_DEFAULT` (inclusive 31) as its threshold; `hamming_distance` itself applies none, and a host may write its own loop | readme_does_not_say_the_crate_never_applies_the_match_distance (README names `ListMatcher::new`; source passes the constant on); list_matcher_matches_exact_near_and_cleans_with_the_list_version (31 matches, 32 clean) | read (first), name (second) |
| 17 | `FrameError` implements `Display` | frame_error_display_is_a_message_for_each_variant | read |
| 18 | `{e:?}` works (Debug) | no named test; the README quickstart block is compiled as examples/quickstart.rs (readme_quickstart_is_the_example) and uses `{e:?}` | read |
| 19 | Index table: each `hashes[i]` is the hash of the image after the named transform | hash_orientation_indices_match_the_readme | read |
| 20 | Axes (x right, y down) and "exact": hashes[i] equals hashes[0] of the transformed image (distance 0) | hash_orientation_indices_match_the_readme | read |
| 21 | `ReportState::new(file_count, credentials_ready)` makes a report | readme_report_example_is_the_example (the README block equals examples/report_step.rs, which calls it; compiled by cargo test) | read |
| 22 | `next_step(&state, now)` returns a `Step`: Submit, Upload/Describe (file number), Finish, Retract, Wait (time), Hold (reason), Done | readme_lists_every_report_step (names only, via an exhaustive match on `Step`) | read |
| 23 | `apply(...)` takes the destination's answer and returns the new state | happy_path_runs_submit_then_each_file_then_finish | name |
| 24 | The crate sends nothing, reads no clock; `now` is Unix seconds you pass | src_imports_no_io_clock_or_exif_and_the_only_dependency_is_libm (new): no std, clock, file, network or env token in src and one dependency, libm; excludes importing a clock, does not prove the absence of one | read (new; green and red-first at dbf0ee2, ticket kb3) |
| 25 | A `Hold` means stop and ask a person, never "done" | missing_required_credentials_hold_the_report_until_supplied; no_destinations_is_a_distinct_state_from_ready | name |
| 26 | Example: `ReportState::new(1, true)` gives `Submit` | examples/report_step.rs asserts it; compiled by cargo test, RUN only by the CI step "runs the example" (I did not read that CI step) | read (example) |
| 27 | Example: no credentials gives `Hold(AwaitingCredentials)` | same example, same limit as row 26 | read (example) |
| 28 | Hashing: PDQ of a decoded frame, one hash or all eight orientations | single_hash_and_quality_match_the_reference_exactly; all_eight_dihedral_hashes_match_the_reference_exactly | name |
| 29 | Hashing is pure, `no_std` plus `alloc` | crate_is_no_std (checks `#![no_std]` text); CI job "Builds for wasm32 (no_std core)" | read |
| 30 | Hashing is bit-exact against the reference implementation on its fixtures | single_hash_and_quality_match_the_reference_exactly; all_eight_dihedral_hashes_match_the_reference_exactly; dct_stage_matches_the_reference_bit_for_bit | name |
| 31 | Matching: a matcher interface over known-hash lists and hash-match providers | list_matcher_matches_exact_near_and_cleans_with_the_list_version; a_fail_closed_profile_passes_the_suite | name |
| 32 | Credentials are supplied by the operator, not held by the crate | request_spec_carries_no_credentials_field; credentials_get_returns_the_value_for_its_key_only | name |
| 33 | The answer is ordered `Clean < Unavailable < Match` | outcomes_are_ordered_clean_then_unavailable_then_match; a_match_outranks_every_failure_and_every_clean_answer | read (first), name (second) |
| 34 | A failure can never read as clean | a_failure_is_never_weaker_than_a_clean_answer; only_clean_is_clean; an_empty_set_of_answers_is_not_clean | name |
| 35 | Evidence: states, the preservation clock and the two-person rules, as plain records | the_period_is_366_days_in_seconds; two_people_must_be_different_and_ids_must_be_real; the_table_has_exactly_the_documented_transitions_and_no_other | name |
| 36 | Evidence is "pure functions" with no storage assumed | same new test (no std I/O imports in src); purity itself is not tested | read (new; green and red-first at dbf0ee2, ticket kb3) |
| 37 | Nothing in the crate can delete | nothing_in_the_crate_can_delete_anything (a text or API check; I did not read how) | name |
| 38 | Reports: a generic mechanism for destinations an operator is registered with, using credentials the operator holds | missing_required_credentials_hold_the_report_until_supplied; no_destinations_is_a_distinct_state_from_ready | name |
| 39 | Destination specifics are profiles kept outside this repository | UNTESTED by cargo; the CI job "No credentials or provider names in the tree" scans for names (a different claim: names absent) | - |
| 40 | Classifier seam: model screening never mixed with known-hash matching | no_conversion_exists_between_signals_and_outcomes; match_outcome_outranks_the_classifier_flag | name |
| 41 | Not a hash list: no list, token or key is in the repository | UNTESTED by cargo; CI job "No credentials or provider names in the tree" scans (a scan, not a test) | - |
| 42 | Not legal advice | UNTESTED (a statement, not testable) | - |
| 43 | Not an image decoder: takes a decoded frame with explicit dimensions | wrong_length_is_a_typed_error_not_a_hash; zero_dimensions_are_refused | name |
| 44 | Sans-I/O: the host performs every exchange | src_imports_no_io_clock_or_exif_and_the_only_dependency_is_libm (new): no std, clock, file, network or env token in src and one dependency, libm; excludes importing a clock, does not prove the absence of one | read (new; green and red-first at dbf0ee2, ticket kb3) |
| 45 | An unconfigured build reports `NoDestinationsConfigured` and cannot match or file | no_destinations_is_a_distinct_state_from_ready; an_empty_mock_is_not_configured_never_clean | name |
| 46 | "No known match" is not clearance | UNTESTED (a statement; only_clean_is_clean pins the type, not the meaning) | - |
| 47 | Pre-1.0: a breaking change raises the second number | UNTESTED (policy) | - |
| 48 | Safety-relevant enums are exhaustive on purpose (MatchOutcome, Unavailable, DestinationAnswer, Status, Step, EvidenceState, Screening, ScreenHold) | every_fail_closed_enum_is_matched_without_a_wildcard (which enums it covers I did not read) | name |
| 49 | Error and informational enums are `#[non_exhaustive]` | error_and_informational_enums_are_non_exhaustive (14 enums; FrameError compile-proven by a compile_fail doctest in src/lib.rs, the other 13 text-checked, with the false passes listed in its doc) | read |
| 50 | MSRV is the `rust-version` in Cargo.toml | readme_rust_version_is_the_manifest_rust_version (README equals manifest); CI job "MSRV" | read |
| 51 | Features: none needed; exactly two exist, `reference-support` and `wire` | exactly_two_features_and_none_by_default | read |
| 52 | `wire` compiles the codecs in as `safeimage::wire`; without it a use fails with E0433 | WireModuleAbsentWithoutTheFeature (new, a compile_fail,E0433 doctest in src/lib.rs, built only when the feature is off; runs with featureless cargo test --doc) | read (new; green and red-first at dbf0ee2, ticket kb3) |
| 53 | The WebAssembly module exports 34 `si_*` functions plus `memory` (35) and imports nothing | wasm/test.mjs: asserts imports == [] and the exact sorted set of 35 export names (memory + 34 si_*); run by CI step `node wasm/test.mjs ...` on the built module. Corrects my earlier UNTESTED: I had not looked in wasm/ | read (the assertion), not run by me |
| 54 | ABI 5 is what `si_abi_version()` returns | abi_version_is_the_documented_number in wasm/src/tests.rs (asserts si_abi_version() == 5; wasm is a workspace member so cargo test --workspace runs it). Corrects my earlier UNTESTED | read |
| 55 | Byte layout: version byte 1, little-endian ints, string, option, enum, list | readme_byte_table_is_what_the_encoder_writes; hash_words_are_little_endian_pairs | name |
| 56 | A decoder returns `Err(CodecError)`, never panics; the check order, `01 01 00` TrailingBytes, `01 03` + one id Truncated, `01` alone Truncated | readme_decode_edge_cases; decoders_never_panic_on_arbitrary_bytes | name |
| 57 | Id rules: empty, all-whitespace (Unicode White_Space), over 128 UTF-8 bytes, bad UTF-8 Malformed; length past the end Truncated | whitespace_in_ids_is_the_unicode_white_space_property; id_limit_counts_bytes_and_empty_is_refused (both on this branch's history) | read |
| 58 | Event tags 0/1/2 carry no payload, tag 3 two different ids; `01 00`, `01 01`, `01 02`; worked example bytes | readme_worked_event_bytes; readme_event_claims_without_other_tests | name |
| 59 | `EvidenceEvent` variants, `ActorId::new` -> Option, `TwoPeople::new` -> Result<_, SamePerson> | readme_event_claims_without_other_tests (the README sentence about the API shapes) | name |
| 60 | Outcome layout: tag 0 clean, tag 1 reason byte (7 reasons, above 7 reads as 6), tag 2 match (classification, match type, details), other tag = unavailable malformed | readme_outcome_layout; every_unavailable_reason_has_its_documented_byte; classification_and_match_type_bytes | read (last two), name (first) |
| 61 | Worked examples: two-outcome list bytes, the single CSAM exact match bytes, and the Rust outcome program | readme_clean_example_bytes (read); readme_outcome_layout; readme_outcome_example_is_the_example (the program equals examples/outcome.rs) | read (first and third), name (second) |
| 62 | Derives: Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash on the outcome types; Copy/Default as stated; CodecError, ReportState, Step | readme_derives_claim_holds | read |
| 63 | Grouped trailing sentences: `decode_hashes(&[])` is an Err; `no_std`; wasm/ is a CI artifact not a crate; npm printed 0.0.0 on 2026-12-20; the CI "How it is checked" list; licence line | empty_hash_message_is_refused (the decode_hashes claim, read) and crate_is_no_std (read); the rest UNTESTED here (the npm line is a dated external read; CI list and licence are CI jobs, SPDX job exists) | mixed |
