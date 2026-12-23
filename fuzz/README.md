# Fuzz targets

libFuzzer targets for the two places that take untrusted text or bytes: `hex_parse`
(`Hash256::from_hex`) and `frame_hash` (`Frame::new` and `pdq_dihedral` on arbitrary dimensions and
bytes). `wire_decode` (the WebAssembly package's byte decoders, which live in `src/wire/` behind the `wire` feature since 0.3.56; the package itself is a `cdylib`, which does not link under the sanitizer, so the decoders are fuzzed through the main crate). The fixed-seed random-input test in `wasm/src/tests.rs` stays.
This directory is its own workspace: the main crate, CI and the published package never build it.

```text
cargo install cargo-fuzz          # once
cargo +nightly fuzz run hex_parse -- -max_total_time=60
cargo +nightly fuzz run frame_hash -- -max_total_time=60
cargo +nightly fuzz run wire_decode -- -max_total_time=300
```

Needs a nightly toolchain. A crash is saved under `fuzz/artifacts/`; the same input as a test is
the fix's regression test. `fuzz/corpus` and `fuzz/artifacts` are not committed.

On Windows (MSVC) the fuzz binaries need the AddressSanitizer runtime on `PATH`; it ships with Visual
Studio, for example `...\VC\Tools\MSVC\<version>\bin\Hostx64\x64\clang_rt.asan_dynamic-x86_64.dll`.
Without it the target dies at start with `STATUS_DLL_NOT_FOUND` (0xc0000135).

Recorded run (0.3.52 sources, nightly 2026-12, 60 seconds each, empty starting corpus): `hex_parse`
1,566,538 executions and `frame_hash` 44,192, no crash. A short run proves little; it shows the targets work.

Recorded run (0.3.56 sources, nightly 2026-12, through the build slot, empty starting corpus): `wire_decode` 2,591,758 executions in 301 seconds, no crash. A crash in a published version is reported to the PM privately before any fix is written.
