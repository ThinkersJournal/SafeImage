# Design note: making the WebAssembly decoders fuzzable

Status: option 1 was approved by the PM (2026-12-20) and is implemented in 0.3.56 as `src/wire/` behind the `wire` feature; `fuzz/fuzz_targets/wire_decode.rs` fuzzes the decoders. Measured at implementation: the WebAssembly module has the same 36 exports and no imports; its size went from 64,885 to 65,012 bytes (the cause was not isolated; the strings in it only reordered), so it is not byte-identical. Written at 0.3.55 (2026-12-20); the text below is the note as ruled on.

## The gap

`fuzz/` fuzzes `Hash256::from_hex` and frame hashing. It cannot fuzz the byte decoders in
`wasm/src/codec.rs`, `report_codec.rs` and `evidence_codec.rs` (about 980 lines), because the `wasm`
package is `crate-type = ["cdylib"]` and the sanitizer build of a cdylib fails to link
(`LNK2001 ... main`, tried in #59 with `["cdylib", "rlib"]`). Including the files by `#[path]` is
refused by the portfolio check (SUP-004). Today they are covered by mutants and a seeded
random-byte test, which finds panics on a fixed seed but does not explore.

## Proposal

Move the three decoder files, and their tests, into the main crate as a module, for example
`safeimage::wire`, marked `#[doc(hidden)]`, or behind a Cargo feature `wire` that the wasm package
turns on. The `wasm` package then calls `safeimage::wire::...` where it calls `crate::codec::...`
now. A fuzz target in `fuzz/` calls the same functions, with no cdylib in the way.

## Questions the PM asked, answered from the code

- **What moves:** `codec.rs` (360 lines: `Reader`, `Writer`, outcome and hash coding),
  `report_codec.rs` (277), `evidence_codec.rs` (344), and the tests that call them. Nothing in
  `abi.rs` or `evidence.rs` (the exported `si_*` functions) moves.
- **Does the ABI stay unchanged:** yes. The exports, their numbers and the byte layouts stay as they
  are; the existing wasm tests and `wasm/npm/test.mjs` run unchanged and are the pin. ABI stays 5.
- **Build and size impact:** the three files already use only `safeimage` types and `alloc`, and the
  main crate is `no_std` with `alloc`, so they build there as they are. With a feature the
  default build of the main crate does not change at all; without one it grows by about 980 lines
  and the library's public surface grows by the module. The module's size in the `.wasm` is the same
  as now, since the same code is linked (to be measured before merge: size of
  `safeimage_wasm.wasm` before and after).
- **The test that pins it:** (1) the existing wasm tests unchanged and green; (2) the golden byte
  vectors for each codec stay in `wasm/src/tests*.rs` and pass through the moved code; (3) a CI step
  that runs the new fuzz target for a short fixed time, or at least builds it.
- **Public API cost:** a public module is a semver promise. `#[doc(hidden)]` with a feature gate
  says "not for hosts" but does not remove the promise for anyone who uses it; the feature gate is the
  safer of the two, and a breaking change to a hidden module is still a minor-version event pre-1.0.

## Options for the ruling

1. **Move behind a `wire` feature** (recommended): the main crate gains a feature the wasm package
   enables; fuzz enables it too. Default users see no change.
2. **Leave as is**: keep the seeded random test and the mutants; accept that the decoders are not
   explored by a fuzzer. Cost: nothing. Risk: a decoder panic found later by a host. Mitigation today:
   `panic = "abort"` makes it a trap, never undefined behaviour.
3. **Split a small `safeimage-wire` crate**: cleanest boundary, but a new crate means a new publish
   and one more version to keep in step (one version for the project).

Recommendation: option 1, taken as its own PR after the ruling.
