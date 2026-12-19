# Fuzz targets

libFuzzer targets for the two places that take untrusted text or bytes: `hex_parse`
(`Hash256::from_hex`) and `frame_hash` (`Frame::new` and `pdq_dihedral` on arbitrary dimensions and
bytes). The WebAssembly decoders have no fuzz target: `safeimage-wasm` builds only as a `cdylib`, which
fails to link under the sanitizer, so they rely on the fixed-seed random-input test in `wasm/src/tests.rs`.
This directory is its own workspace: the main crate, CI and the published package never build it.

```text
cargo install cargo-fuzz          # once
cargo +nightly fuzz run hex_parse -- -max_total_time=60
cargo +nightly fuzz run frame_hash -- -max_total_time=60
```

Needs a nightly toolchain. A crash is saved under `fuzz/artifacts/`; the same input as a test is
the fix's regression test. `fuzz/corpus` and `fuzz/artifacts` are not committed.

On Windows (MSVC) the fuzz binaries need the AddressSanitizer runtime on `PATH`; it ships with Visual
Studio, for example `...\VC\Tools\MSVC\<version>\bin\Hostx64\x64\clang_rt.asan_dynamic-x86_64.dll`.
Without it the target dies at start with `STATUS_DLL_NOT_FOUND` (0xc0000135).

Recorded run (0.3.52 sources, nightly 2026-12, 60 seconds each, empty starting corpus): `hex_parse`
1,566,538 executions and `frame_hash` 44,192, no crash. A short run proves little; it shows the targets work.
