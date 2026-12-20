// SPDX-License-Identifier: MIT OR Apache-2.0
//! The byte encodings the WebAssembly package uses to move structured values across its boundary.
//!
//! Not part of the library's API and not for hosts: this module exists so that the decoders build
//! as an ordinary library, which lets `fuzz/` call them and the WebAssembly package share one
//! copy. It is compiled only with the `wire` feature, which is off by default, and its contents
//! may change in any release. Hosts use the typed wrapper in `wasm/npm/`.

pub mod codec;
pub mod evidence_codec;
pub mod report_codec;
