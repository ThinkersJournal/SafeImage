# Mutation record

`tests/reference/mutants.py` applies one hand-written mutation at a time to one source file, runs
`cargo test --workspace --all-features` (the WebAssembly byte-layout mutants also rebuild the module and
run `wasm/test.mjs`), and restores the file. A mutant is killed when the test run fails. Each mutation
asserts its anchor occurs exactly once, so one that did not apply cannot count as caught.

How it runs: **one mutant at a time (jobs 1), in the worktree's own `target/`** (`CARGO_TARGET_DIR`
unset), through the build slot (`--big`). It is not `cargo-mutants`; nothing runs in parallel and
no target directory is shared. `python tests/reference/mutants.py <prefix>[,<prefix>]` runs only the
mutants whose name starts with a prefix (`dest:`, `codec:`, `rcodec:`, `ecodec:`, `eglue:`, `wasm:`).

## Counts, and which came from before the baseline check

Since 0.3.51 the runner first runs `cargo test` on the unmutated tree and stops if it fails, because a
test run that cannot build fails for every mutant and so makes every mutant look killed. Before that
the runner had no such check. Each earlier count below is only as good as that tree having built; the
evidence that it did is the continuous-integration run on the same commit, not the runner.

| Count | Commit | Runner check | Re-run since the check? |
|---|---|---|---|
| 85 of 85 | 0.3.30 candidate `20b03e1b` | none | no; the 92 of 0.3.47 include these 85 |
| 92 of 92 | `1704c28` (0.3.47) | none; that commit's CI was green (17 of 17) | no |
| 5 of 5 (WebAssembly glue) | 0.3.48 branch | none; the first run killed 3 of 5 and two survivors got tests, so the tree built | no |
| 14 of 14 (`destination.rs`, codec, report codec, evidence codec, evidence glue) | 0.3.51 branch | the first run was **invalid** (a test target did not compile, so all 14 were "killed" for the wrong reason); the second run printed a passing test run before the mutants | not needed: the second run is the recorded one |
| 11 more (`report_codec.rs`, `evidence_codec.rs`, `evidence.rs`), run with the baseline check | 0.3.54 branch | yes | 10 of 11 killed in the first run; the survivor (`eglue: flag value 2 is true`) got a test and was then killed (1 of 1 re-run) |

| **111 of 111**, every mutant in the file at 0.3.53 (`8d10a81`) | 0.3.53 `main`, fresh worktree | yes (baseline `cargo test` passed first) | this is the re-run; it confirms the earlier counts |

The file held 122 mutants at 0.3.54 (111 + the 11 above). 0.3.55 adds 7 for `src/matcher/conformance.rs` (`conf:`), run with the baseline check: 5 of 7 killed at first; the two survivors (the `Unavailable` reason not compared, and an oversized body of exactly the cap) got tests in `tests/matcher.rs` and the re-run killed 7 of 7. That makes 129. It also adds 6 for `src/hash/mod.rs` (`hash:`), run with the baseline check: 4 of 6 killed at first; the two survivors (the default quality floor, and `is_usable` being strictly above the floor) got a test in `tests/public_items.rs` and the re-run killed 6 of 6. That makes 135. 0.3.56 adds 5 for the wire codecs (`wcodec:` and `wecodec:` in `src/wire/`), run with the baseline check on `lane/wire` at `8585c7d`: 5 of 5 killed, after four survived a first run. The first run was invalid for the survivors: the five had been put in the list that the runner checks with the WebAssembly build and `wasm/test.mjs`, not with `cargo test`, so the new tests in `tests/wire_codec.rs` never ran against them; moved to the `cargo test` list, the re-run killed all five. That makes 140. Earlier text in this file said 106 and 117; those were miscounts, and the numbers here come from counting the entries in `tests/reference/mutants.py`. The 111 run covers every mutant that existed before 0.3.54, so the 92 of 92 and the other pre-check counts now stand on a run that proved the tree built. Only the 11 of 0.3.54 were not in that run; they have their own check-gated run above.

## What the mutants cover, and what they do not

Covered: layers 1 to 5 (`src/hash`, `matcher`, `evidence`, `report`, `screening`, `classifier`), the
WebAssembly glue's version export, ABI number, output and cap bounds and status mapping, the byte
reader (`codec.rs`: bounds, flag byte, version, trailing bytes, one unavailable tag), one optional-time
decode each in `report_codec.rs` and `evidence_codec.rs`, and the input cap and transition codes in
`wasm/src/evidence.rs`.

Not covered: the JavaScript wrapper in `wasm/npm/` (its own `npm test`), most of the encode and decode
bodies in `report_codec.rs`, `evidence_codec.rs` and `evidence.rs` beyond the spots above, and the
pointer handling of the `si_report_*` and `si_case_*` exports. Fuzzing (`fuzz/`) covers hex parsing and frame hashing for panics and a plain oracle; the WebAssembly
decoders have only a fixed-seed random-input test.

## `cargo-mutants` on `src/wire/` (commit `6a59758`)

`cargo mutants --all-features -f 'src/wire/*.rs' --jobs 1` (cargo-mutants 27.1.0, through the build slot,
its own target directory), run once on commit `6a59758` (the head of #65: `main` `e2c3caf` plus the
whitespace sentence, its test and the runner relabel). The unmutated baseline passed first
(`ok Unmutated baseline in 8s build + 13s test`); the tree was clean and the commit the same at start and end.
`--list` gave 186 mutants (control: a count above zero, taken before the run).

| Result | Count |
|---|---|
| caught (a test failed) | 62 |
| missed (every test passed) | 70 |
| unviable (the mutant did not compile) | 51 |
| timeout | 3 (`codec.rs:132` `Reader::u64` returning `Ok(0)` and `Ok(1)`; `codec.rs:149` `Reader::flag` returning `Ok(false)`) |
| total | 186 (62 + 70 + 51 + 3) |

Unviable mutants are not catches, and a timeout is not a catch either. The hand runner's 21 of 21 caught (0 unviable)
at the same commit covers 21 hand-chosen mutants; the two numbers answer different questions and are not
combined.

Where the 70 missed mutants are (by function, from `missed.txt`): `codec.rs` (`unavailable_from_tag` arms 0, 1, 3, 4, 5, 7;
`get_outcome` arm 0, twice), `evidence_codec.rs` (`state_tag`, `state_from_tag` arms 0 to 4, `kind_tag`,
`kind_from_tag` arms 0 to 3, `decode_approval` arm 0, two `encode_case` destruction-basis arms, four `decode_case` arms),
`report_codec.rs` (`status_tag`, `status_from_tag` arms 0 to 6, `put_opt_str`, `get_opt_str` three replacements,
`put_state_body`, `get_state_body` arms 0 to 2, `put_event` and six of its arms, `decode_step` arms 0 to 7 and
two nested arms, `decode_answer` arms 1 to 6).

What the run does not say: it ran at `6a59758`, which does not contain the byte-pinning tests of
`tests/readme_pins.rs` or `tests/claims_pins.rs` (they are on `lane/claims`). Whether those tests catch some of
the 70 is not measured; it needs a new run at a commit that contains them, and that run is a new record.
Equivalent mutants are not separated from the missed ones.

## JavaScript side (`wasm/npm/`)

`tests/reference/js_mutants.py <wasm>` applies 15 hand-written mutants, one at a time, to a throwaway copy of
`wasm/npm/` (applied by hand, not by a mutation tool) and runs `wasm/npm/test.mjs` on each; a mutant is killed
when the test exits non-zero, and each anchor must occur exactly once. The first run killed 9 of 15 (the unmutated
copy passed first). The six survivors were the ABI check in the loader (`if (false)`), the zero padding in
`hashToHex`, the length check in `hashFromHex`, and the guards in `toU64` (negative, unsafe integer) and `toU32`
(maximum). Pins for all six were added to `test.mjs`, and the re-run killed 15 of 15. The JavaScript is about
1,300 lines, so 15 mutants is a sample, not coverage.

### JavaScript, tool-made (`tests/reference/js_all.py <wasm>`)

The script enumerates every site in `codec.js`, `loader.js` and `safeimage.js` where a comparison operator can be
flipped, an integer literal moved by one, an `await ` dropped, or a `return <expr>;` emptied, and runs `test.mjs`
on each in a throwaway copy (baseline first; a 60 s timeout counts as caught). It makes 577 mutants. Four passes,
each after pins were added for the previous pass's survivors:

| pass | caught | missed |
|---|---|---|
| 1 | 448 | 129 |
| 2 | 530 | 47 |
| 3 | 559 | 18 |
| 4 (final) | 566 | 11 |

Pass 3 followed the first spy pins; pass 4 followed the last ones (preserveUntil and four case calls, and the failed-allocation tests).

What the pins are: the error-code table against the Rust constants (both directions); tag and flag bounds; the
128-byte actor id limit; the flag arguments and key choice of the case calls; the top of the u64 range; empty
input is `TRUNCATED`; and a spy between the wrapper and the module's exports that pins every buffer size, that
calls with no output allocate nothing, that every allocation is freed with its own pointer and size, that a failed
second allocation frees only the first (through both `#run` and `#code`), and the arguments a flag hides.

The 11 that remain were each attempted and judged equivalent by reading the source. None is a test gap we chose
not to pin:

- **Loop bound with no observable difference (2, `safeimage.js:68`):** `<=` or 17 makes one extra pass in
  `hashFromHex` that writes one index past the end of a 32-byte typed array; JavaScript ignores an out-of-range
  typed-array write, so no output differs.
- **Dead store (1, `codec.js:154`):** `this.at = 0` is overwritten with 1 three lines later, before any read.
- **Dead code (1, `codec.js:202`):** `Reader.raw` is never called.
- **Guard whose other side is unused (6):** `outCap > 0` as `> 1` (`safeimage.js:105`): no call has an output
  capacity of exactly 1. Five variants at line 109 (`rc > 0` or `outCap > 0` as `>=` or against 1): both sides give an
  empty array, so nothing differs.
- **Unreachable value (1, `safeimage.js:384`):** the `-1` for an unknown hold target is replaced by `-2`; both are
  below zero and throw `TypeError` on the next line.

These are judgements from reading, not proofs. Equivalent mutants cannot be killed by any test.
