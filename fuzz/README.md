# Fuzz targets

libFuzzer targets for the two places that take untrusted text or bytes: `hex_parse`
(`Hash256::from_hex`) and `wasm_codec` (the WebAssembly boundary's `decode_outcomes` and
`decode_hashes`, included by path because `safeimage-wasm` builds only as a `cdylib`).
This directory is its own workspace: the main crate, CI and the published package never build it.

```text
cargo install cargo-fuzz          # once
cargo +nightly fuzz run hex_parse -- -max_total_time=60
cargo +nightly fuzz run wasm_codec -- -max_total_time=60
```

Needs a nightly toolchain. A crash is saved under `fuzz/artifacts/`; the same input as a test is
the fix's regression test. `fuzz/corpus` and `fuzz/artifacts` are not committed.

On Windows (MSVC) the fuzz binaries need the AddressSanitizer runtime on `PATH`; it ships with Visual
Studio, for example `...\VC\Tools\MSVC\<version>\bin\Hostx64\x64\clang_rt.asan_dynamic-x86_64.dll`.
Without it the target dies at start with `STATUS_DLL_NOT_FOUND` (0xc0000135).

Recorded run (0.3.51 sources, nightly 2026-12, 60 seconds each, empty starting corpus): `hex_parse`
1,280,743 executions and `wasm_codec` 392,730, no crash. A short run proves little; it shows the
targets work.
