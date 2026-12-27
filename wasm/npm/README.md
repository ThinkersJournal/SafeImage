# @thinkersjournal/safeimage

The SafeImage WebAssembly module (layers 1 to 4), built in CI from the repository's own sources.
Bytes in, bytes out, no imports. The package carries the module, a typed wrapper over it (no pointers,
no byte layouts for the host to write), the encodings the wrapper uses, and `index.d.ts` with every type.
No dependencies. The entry point is `SafeImage.create(...)`, which returns the object whose methods are
the calls below.

## Quick start

This script runs as written. It is an ES module, so save it with the `.mjs` extension (or set `"type": "module"` in your `package.json`); it needs Node 20 or newer and the package installed:

```js
import { SafeImage, SafeImageError, hashToHex } from "@thinkersjournal/safeimage";
import { wasmUrl } from "@thinkersjournal/safeimage/node"; // Node only: a worker imports the .wasm itself
import { readFile } from "node:fs/promises";

const si = await SafeImage.create(await readFile(wasmUrl)); // wasmUrl is a URL object; or pass a compiled WebAssembly.Module

// 1. Hash one frame. `rgb` is 3 bytes per pixel (R, G, B), row by row from the top, in a Uint8Array of
//    exactly width * height * 3 bytes (black is 0 on all three channels, white 255). Decode a JPEG or PNG to RGB first; the package does no decoding.
const width = 64;
const height = 64;
const rgb = new Uint8Array(width * height * 3).map((_, i) => (i * 7) % 256);
const { hash, quality } = si.pdq(rgb, width, height);
// `hash` is a 32-byte Uint8Array; `quality` is a number from 0 to 100 (higher is better; 49 or below is unreliable, and a flat single-colour frame scores 0).
console.log("hash", hashToHex(hash), "quality", quality); // hashToHex gives the 64 hex digits

// 2. Combine what several providers said about the image. An empty list is Unavailable, never Clean.
const verdict = si.strongest([
  { kind: "Clean", listVersion: null, checkedAt: null },
  { kind: "Unavailable", reason: "Timeout" },
]);
console.log("verdict", verdict); // the strongest outcome: here { kind: "Unavailable", reason: "Timeout" }

// 3. A report is a plain object you store and pass back in; the module keeps no state.
const fileCount = 1; // how many files the report will carry
const now = Math.floor(Date.now() / 1000); // Unix seconds (a number or a bigint)
const report = si.reportNew(fileCount, true); // (number of files, credentials ready)
console.log("step", si.reportNextStep(report, now)); // { kind: "Submit" }

// 4. A refusal is a thrown SafeImageError, and it always means "hold", never "clean".
try {
  si.pdq(new Uint8Array(5), width, height); // 5 bytes is not 64 * 64 * 3
} catch (e) {
  if (!(e instanceof SafeImageError)) throw e;
  console.log("refused", e.code, e.codeName); // refused -3 LENGTH_MISMATCH
}
```

What the calls take and return:

- `si.pdq(rgb, width, height)` returns `{ hash, quality }`: `hash` is a 32-byte `Uint8Array` (use
  `hashToHex(hash)` for the 64 hex digits, `hashFromHex(text)` for the way back, which takes exactly 64 hex digits (either case) and returns a plain `Uint8Array` of 32 bytes; any other text throws a `TypeError`) and `quality` is a
  number from 0 to 100. `si.pdqDihedral(rgb, width, height)` returns `{ hashes, quality }` with eight
  hashes: the image as given, then rotate 90, 180 and 270, flip X, flip Y and the two diagonal flips.
- `si.strongest(outcomes)` takes an array of match outcomes: `{ kind: "Clean", listVersion, checkedAt }` (each of those two is a string or number when you know it and `null` when you do not),
  `{ kind: "Unavailable", reason }` (`reason` is one of `NotConfigured`, `Disabled`, `Timeout`,
  `ServerError`, `Throttled`, `CredentialsRefused`, `MalformedResponse`, `TestValueInProduction`) or
  `{ kind: "Match", classification, matchType, details }` (`classification` is `{ kind: "Other", label }`, `{ kind: "HarmfulAbusive" }` or `{ kind: "Csam" }`; `matchType` is `"Near"` or `"Exact"`; `details` is a list of `{ digests: [{ algorithm, value }], listedAt }`, with `listedAt` a string or `null`). It returns the strongest one: a `Match` outranks everything, an `Unavailable` outranks a `Clean`, and an empty list is `Unavailable` with reason `NotConfigured`.
- `si.reportNew(fileCount, credentialsReady)` returns a report state; `si.reportNextStep(state, now)`
  returns what to do next: `Submit`, `Upload` or `Describe` (with a file number), `Finish`, `Retract`,
  `Wait` (with `until`), `Hold` (with a `reason`: `AwaitingCredentials` or `Failed`) or `Done`. `Upload` sends file `file`'s bytes and `Describe` its metadata (`file` is an index into the report's files); `Finish` marks the report complete and `Retract` withdraws a submitted one; `Hold` means nothing can be done until something outside changes; `Done` means finished or withdrawn. `si.reportApply(state, step, answer, now)` takes the
  destination's answer and returns `{ state, event }`.

Calls are synchronous. Times are Unix seconds: `number | bigint` in, `bigint` out. The package has no call that compares two hashes; compare the 32-byte hashes on the host.

A refusal is a thrown `SafeImageError` with a numeric `code` and a `codeName` (the names are in `CODES`). The ones a first call meets: `ZERO_DIMENSION` (-1, a width or height of 0; pass an empty `Uint8Array` with 0 and 0), `TOO_LARGE` (-2), `LENGTH_MISMATCH` (-3, the buffer is not width * height * 3 bytes), `BAD_VERSION` (-8), `TRUNCATED` (-9), `UNKNOWN_TAG` (-10), `MALFORMED` (-11) and `SAME_PERSON` (-16).
**It always means hold**: a host never treats an error as clean, cleared or deleted. A wrong argument
type or range is a `TypeError` or `RangeError` instead (the caller's bug, not a refusal). Unknown tags
fail closed: an unknown outcome tag decodes to `Unavailable` with reason `MalformedResponse`, never `Clean`; an unknown tag inside a `Match` (its classification or match type), or a report state, step or evidence case throws `UNKNOWN_TAG`.

`encode*` and `decode*` functions are exported for hosts that store or forward the messages, and
`instantiate` returns the raw `si_*` exports and refuses a module whose ABI version differs from the
package's. The byte layout, in short: a message starts with one version byte, `1`; integers are
little-endian; a string is a `u32` byte length then UTF-8; an option is a `0` or `1` byte then the
value when it is `1`; an enum is a tag byte then its payload; a list is a `u32` count then the items.
The full tag tables are in the repository's `docs/WASM-BOUNDARY.md`, which is not part of this package;
`codec.js` in the package is the reference for the host side.

## Checking what you downloaded

`PROVENANCE.json` records the commit, the CI run, the module's SHA-256, its ABI version and the
compiler. The `.wasm` is the file that run checked against the reference fixtures; compare its SHA-256
with `PROVENANCE.json`, and run `npm audit signatures` for the registry's provenance statement.

Licences: `(MIT OR Apache-2.0) AND BSD-3-Clause`; see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
