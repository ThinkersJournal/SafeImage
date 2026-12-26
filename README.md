# SafeImage

Known-image matching, evidence handling and report building for platforms that
accept image uploads.

**Status: pre-1.0, published on crates.io as `safeimage`.** All five layers exist and are tested.
The WebAssembly module (layers 1 to 4) is built in CI into an npm package (`docs/NPM-PACKAGE.md`).
The boundary and the reasoning are in [`docs/DESIGN.md`](docs/DESIGN.md).

## Quickstart

```toml
[dependencies]
safeimage = "0.3"
```

Hash one decoded frame: packed RGB8 bytes (`R, G, B` per pixel, row by row, top to bottom) plus the width and height you decoded; the crate does no decoding, so to hash a JPEG or PNG first decode it to RGB8 with the image library of your choice and pass those bytes with its width and height to `Frame::new` (drop any alpha channel; the crate never reads EXIF, so apply a photo's rotation yourself if you want the upright image). `hashes` is an array of eight `Hash256`; `hashes[0]` is the image as given, and the other seven are, in order, rotate 90, 180 and 270, flip X, flip Y, transpose and anti-transpose (the table below gives each index as an image transform). `quality` is a `u8` from 0 to 100, higher is better, and a hash at or below the floor (`QUALITY_FLOOR_DEFAULT`, 49) is unreliable. The crate needs Rust 1.91 or newer. A hash is 256 bits (64 hex digits from `to_hex`). To compare two hashes, call `Hash256::hamming_distance`, which returns the number of differing bits as a `u32`; `MATCH_DISTANCE_DEFAULT` (31) is Meta's recommended "similar" distance, and `hamming_distance` never applies it by itself. `ListMatcher::new` (in `safeimage::matcher`) uses it as the match threshold over a list you supply, or you write your own loop over `hamming_distance` and choose the threshold. `FrameError` implements `Display`, so `{e}` works as well as `{e:?}`. Each index is the hash of the image after one transform:

| Index | Name | `hashes[i]` is the hash of the image after this transform |
|---|---|---|
| 0 | as given | no transform |
| 1 | rotate 90 | turned 90 degrees counterclockwise |
| 2 | rotate 180 | turned 180 degrees |
| 3 | rotate 270 | turned 90 degrees clockwise (270 counterclockwise) |
| 4 | flip X | mirrored top to bottom |
| 5 | flip Y | mirrored left to right |
| 6 | transpose | pixel (x, y) moves to (y, x) |
| 7 | anti-transpose | pixel (x, y) of an N by N image moves to (N-1-y, N-1-x) |

Axes: x runs to the right and y runs down, so (0, 0) is the top-left pixel. "Is the hash of" is exact: `hashes[i]` equals `hashes[0]` of the transformed image (Hamming distance 0). The test `hash_orientation_indices_match_the_readme` checks this on a fixed image it builds with a closed-form formula (three Gaussian blobs and a ramp, no random numbers, so every run sees the same bytes).

The whole path for one frame:

```rust
use safeimage::hash::{Frame, QUALITY_FLOOR_DEFAULT, pdq_dihedral};

fn main() {
    let (w, h) = (64u32, 64u32);
    let rgb: Vec<u8> = (0..w * h * 3).map(|i| (i * 7 % 256) as u8).collect();
    let frame = match Frame::new(&rgb, w, h) {
        Ok(frame) => frame,
        // FrameError (non-exhaustive): zero size, too many pixels, or a buffer that is not
        // width x height x 3 bytes. Any of them means "cannot scan", never "clean".
        Err(e) => {
            eprintln!("cannot scan this frame: {e:?}");
            return;
        }
    };
    let eight = pdq_dihedral(&frame); // all eight orientations, one quality
    if eight.quality <= QUALITY_FLOOR_DEFAULT {
        // Unhashable or unreliable: that is "cannot scan", never "clean". Hold the frame
        // (do not call it clean) and send it to your review path; do not match this hash.
        eprintln!("hold: quality {} is at or below the floor", eight.quality);
        return;
    }
    println!("{}", eight.hashes[0].to_hex());
}
```

To match against a list you hold (`cargo run --example list_match`): `MATCH_DISTANCE_DEFAULT` is in `safeimage::hash`, `Hash256::from_hex` reads a stored hash, and `ListMatcher::new` takes any `ListSource` you write.

```rust
use safeimage::hash::{Hash256, MATCH_DISTANCE_DEFAULT};
use safeimage::matcher::{
    Classification, ListEntry, ListMatcher, ListSource, MatchDetail, MatchOutcome, MatchRequest,
    Matcher,
};

// Your list: the crate holds none. Implement `ListSource` over what you have synced.
struct MyList(Vec<ListEntry>);

impl ListSource for MyList {
    fn version(&self) -> Option<String> {
        Some("2026-12-27".to_string())
    }
    fn entries(&self) -> Option<&[ListEntry]> {
        Some(&self.0)
    }
}

fn main() {
    // A stored hash, 64 hex digits (`to_hex` writes them, `from_hex` reads them).
    let listed = Hash256::from_hex(&"ab".repeat(32)).expect("64 hex digits");
    let list = MyList(vec![ListEntry {
        hash: listed,
        classification: Classification::HarmfulAbusive,
        detail: MatchDetail::new(Vec::new(), None),
    }]);
    // `new` uses MATCH_DISTANCE_DEFAULT (31) as the threshold: a distance of 31 or less matches.
    let matcher = ListMatcher::new(list);
    assert_eq!(MATCH_DISTANCE_DEFAULT, 31);
    let request = MatchRequest::pdq(vec![listed]).expect("one hash");
    match matcher.lookup(&request) {
        MatchOutcome::Match(m) => println!("match: {:?}", m.match_type),
        // `Clean` is "no known match", never clearance; `Unavailable` is "cannot scan".
        other => println!("{other:?}"),
    }
}
```

The full path (provider, evidence case, report) is `cargo run --example end_to_end`;
the wiring guide for a host is [`docs/INTEGRATION.md`](docs/INTEGRATION.md).
API docs: <https://docs.rs/safeimage>.

## Reports (layer 4)

A report is a plain value, `safeimage::report::ReportState`, that you store between calls. `ReportState::new(file_count,
credentials_ready)` makes one, and `next_step(&state, now)` says what to do next as a `Step`: `Submit`, `Upload` or
`Describe` (with a file number), `Finish`, `Retract`, `Wait` (with a time), `Hold` (with a reason) or `Done`. After
you carry a step out, `apply(...)` takes the destination's answer and returns the new state. The crate sends nothing and
reads no clock: you pass `now` in Unix seconds. A `Hold` means stop and ask a person, never "done". The whole
path with a provider and an evidence case is `cargo run --example end_to_end`.

```rust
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
    println!("{held:?}"); // Hold(AwaitingCredentials)
    assert!(matches!(held, Step::Hold { .. }));
}
```

## What it is for

A platform that stores user images owes its users, and the law, a way to keep
child sexual abuse material (CSAM) off the service and to report it when found.
That work is the same across platforms and easy to get subtly wrong, so it
belongs in one reviewed crate rather than being rebuilt inside each application:

1. **Hashing** (`hash`): perceptual hashing (PDQ) of a decoded frame, one hash
   or all eight orientations. Pure, `no_std` plus `alloc`, bit-exact against
   the reference implementation on its fixtures.
2. **Matching** (`matcher`): a matcher interface over known-hash lists and
   hash-match providers, with credentials supplied by the operator. The answer
   is ordered `Clean < Unavailable < Match`, so a failure can never read as clean.
3. **Evidence and review** (`evidence`): evidence states, the preservation
   clock and the two-person rules, as plain records and pure functions. No
   storage is assumed and nothing can delete.
4. **Reports** (`report`): the generic mechanism for filing reports to the
   destinations an operator is registered with, using credentials the operator
   holds with each. Destination specifics are profiles kept outside this
   repository.
5. **Classifier seam** (`classifier`, `screening`): a separate path for
   model-based screening, never mixed with known-hash matching, and the
   pre-model screen that decides whether an image may reach a model.

See it all together: `cargo run --example end_to_end`.

## What it is not

- Not a hash list. No list, token or key is, or will ever be, in this repository.
- Not legal advice. The design records the readings the project has taken and
  marks each one; the operator owns the legal position.
- Not an image decoder. It takes a decoded frame with explicit dimensions.
- Not tied to any application, database, object store, runtime or network:
  the crate is sans-I/O, and the host performs every exchange.
- Not a provider or destination client. Those are *profiles*, kept outside
  this repository; an unconfigured build reports `NoDestinationsConfigured`
  and cannot match or file anything.
- Not a statement that an image is acceptable. "No known match" is not
  clearance.

## Stability

- **Pre-1.0: a breaking change raises the second number** (0.3.x to 0.4.0),
  and every pushed change carries a new version.
- **Safety-relevant enums are exhaustive on purpose** (`MatchOutcome`,
  `Unavailable`, `DestinationAnswer`, `Status`, `Step`, `EvidenceState`,
  `Screening`, `ScreenHold` and the like). Your `match` is compiler-checked,
  and adding a variant is a breaking change.
- **Error and informational enums are `#[non_exhaustive]`**: keep a fallback
  arm, which should fail closed.
- **MSRV** is the `rust-version` in `Cargo.toml` and is raised when a
  dependency needs it; that is noted in the changelog.
- **Features:** none are needed for normal use. The two that exist are not API: `reference-support`
  (this repository's own fixture tests) and `wire` (below).
- **`wire` feature (not API, not for hosts):** `features = ["wire"]` compiles the WebAssembly
  package's byte codecs into this crate as `safeimage::wire`, so a fuzzer or a test can call them.
  Its contents may change in any release. Hosts use the typed wrapper in
  [`wasm/npm/`](wasm/npm/) (in this repository; not yet released on npm, see below). Without the
  feature `safeimage::wire` does not exist and a use of it fails with `E0433` (cannot find `wire` in
  `safeimage`).
  The WebAssembly module built from `wasm/` exports 34 `si_*` functions plus its `memory` (35
  exports) and imports nothing. "ABI 5" is the number its `si_abi_version()` export returns, the
  module's interface version. Since 0.3.56 the codecs live in this crate instead of in `wasm/`; the
  exports and ABI 5 are the same as before, and only the module's byte layout (its size and the
  order of its contents) differs.

  The byte layout, in short (the full rules are in
  [`docs/WASM-BOUNDARY.md`](docs/WASM-BOUNDARY.md) section 3):

  - A message starts with one version byte, `1`. Integers are little-endian. A string is a `u32`
    byte length then UTF-8. An option is a `0` or `1` byte then the value when it is `1`. An enum
    is a tag byte then its payload. A list is a `u32` count then the items.
  - A decoder returns `Err(safeimage::wire::codec::CodecError)` and never panics. The checks run in
    this order: the first byte (an empty buffer is `Truncated`, a version other than `1` is
    `BadVersion`), then the tag (`UnknownTag`), then the payload as it is read (`Truncated`, or
    `Malformed` for an id that is empty, all whitespace or over 128 bytes, or `SamePerson` when
    the two ids of a pair are equal), then trailing bytes (`TrailingBytes`). So `01 01 00` is
    `TrailingBytes`, `01 03` followed by only one id is `Truncated`, and `01` alone is `Truncated`
    (the tag byte is missing). Each id is checked as it is read, first then second, and only then
    are the two compared. "Whitespace" is the Unicode `White_Space` property, which is what Rust's `char::is_whitespace` tests (U+0085 and U+00A0 count; U+200B, U+FEFF and U+180E do not); the 128 is a count of UTF-8
    bytes; an id whose bytes are not valid UTF-8 is `Malformed`; an id whose length runs past the
    end of the buffer is `Truncated`, not `Malformed`. Tags 0, 1 and 2 carry no payload (an extra
    byte after them is `TrailingBytes`), any tag above 3 is `UnknownTag`, an id of exactly 128 bytes
    is accepted, and each string is read in this order: its 4-byte length (fewer than 4 bytes left is
    `Truncated`), then that many bytes (a length past the end is `Truncated`, even for an id that
    would also be over 128), then UTF-8, then the empty, all-whitespace and over-128 checks.
    Trailing bytes are refused after tag 3 too,
    and two ids are the same person only if they are the same string exactly (`a` and `A` differ).
  - For an evidence event, `safeimage::wire::evidence_codec::encode_event(&EvidenceEvent) -> Vec<u8>`
    and `decode_event(&[u8]) -> Result<EvidenceEvent, CodecError>` write and read a tag byte after
    the version byte: `0` put succeeded, `1` put failed and `2` object missing (no payload, so
    each is two bytes: `01 00`, `01 01`, `01 02`), and `3` decided without evidence, followed by
    two different actor ids, each a string.
  - The event type is `safeimage::evidence::EvidenceEvent` with variants `PutSucceeded`, `PutFailed`,
    `ObjectMissing` and `DecidedWithoutEvidence(TwoPeople)`. `ActorId::new(&str)` returns
    `Option<ActorId>` (`None` for a blank or over-long id) and `TwoPeople::new(first, second)` takes
    two `ActorId` values and returns `Result<TwoPeople, SamePerson>` (all in `safeimage::evidence`),
    so the event is built as `EvidenceEvent::DecidedWithoutEvidence(TwoPeople::new(a, b)?)` in a
    function that returns a `Result`.

  Worked example, "decided without evidence" by `a` and `b`:

  ```text
  01              version
  03              tag: decided without evidence
  01 00 00 00 61  first id: length 1 (u32), then "a" (0x61)
  01 00 00 00 62  second id: length 1 (u32), then "b" (0x62)
  ```

  **Match outcomes (layer 2).** `safeimage::wire::codec::encode_outcome(&MatchOutcome) -> Vec<u8>`
  and `decode_outcome(&[u8]) -> Result<MatchOutcome, CodecError>` write and read one outcome after
  the version byte; `encode_outcomes` and `decode_outcomes` do the same for a list (the version
  byte, a `u32` count, then that many outcomes with no version byte between them). An outcome is a
  tag byte then its payload, using the same string, option and list rules as above:

  - Tag `0`, clean: an option string (the list version) then an option `u64` (`checked_at`, seconds
    since the Unix epoch).
  - Tag `1`, unavailable: one reason byte: `0` not configured, `1` disabled, `2` timeout,
    `3` server error, `4` throttled, `5` credentials refused, `6` malformed response,
    `7` test value in production. In Rust these are the unit variants of `safeimage::matcher::Unavailable`, in that order: `NotConfigured`, `Disabled`, `Timeout`, `ServerError`, `Throttled`, `CredentialsRefused`, `MalformedResponse`, `TestValueInProduction`. A reason byte above `7` reads as `6`; it is not an error.
  - Tag `2`, match: a classification (`0` other, then a string; `1` harmful or abusive; `2` CSAM),
    a match type byte (`0` near, `1` exact), then a list of details. A detail is a list of digests
    (each digest is two strings, algorithm then value) then an option string (`listed_at`). A
    classification or match type byte not listed here is `UnknownTag`.
  - Any other outcome tag reads as unavailable, malformed response, never as clean (a decoder
    returns that outcome, not an error), and it has no payload: bytes after it are `TrailingBytes`. Trailing bytes after the last outcome are `TrailingBytes`.
  - Every message the encoders write starts with the version byte `01`, and the decoders check it first. Fields are read in order, and the first fault ends the read: an unknown classification or match type byte is `UnknownTag` even if the message is also cut short later. An option flag other than `0` or `1` is `Malformed`. A string in an outcome (the list version, an `Other` classification, a digest algorithm or value, `listed_at`) must be valid UTF-8 (otherwise `Malformed`); the empty, whitespace and 128-byte id rules do not apply to them, and a string of any length that fits in the buffer is accepted. A list or detail count larger than the bytes left is `Truncated` once the items run out.

  Worked example, a list of two outcomes, clean (list version `v1`, checked at `5`) then
  unavailable (timeout):

  ```text
  01                       version
  02 00 00 00              two outcomes
  00                       outcome 1: clean
  01 02 00 00 00 76 31     list version present: length 2, "v1"
  01 05 00 00 00 00 00 00 00   checked_at present: u64 5
  01 02                    outcome 2: unavailable, reason 2 (timeout)
  ```

  And one match, as a single message (`encode_outcome`): a CSAM classification, exact, one detail
  with one digest `m` = `1` and no `listed_at`:
  `01 02 02 01 01 00 00 00 01 00 00 00 01 00 00 00 6d 01 00 00 00 31 00`.

  Building an outcome in Rust and sending it through the codec (a runnable program, `cargo run --example outcome --features wire`): `MatchOutcome::Clean` holds a `CleanBasis` (in `safeimage::matcher`, with the fields `list_version: Option<String>` and `checked_at: Option<u64>`), and the other two variants are `Unavailable(Unavailable)` (for example `MatchOutcome::Unavailable(Unavailable::Timeout)`, with `use safeimage::matcher::Unavailable`) and `Match(KnownMatch)`. These types derive `Debug`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`, so you can print, compare, sort and use them as map keys; `Unavailable` is also `Copy`, `CleanBasis` is also `Default`, and `CodecError` is `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`. `ReportState` is `Debug`, `Clone`, `PartialEq` and `Eq`; `Step` is those and `Copy`.

  ```rust
  use safeimage::matcher::{CleanBasis, MatchOutcome};
  use safeimage::wire::codec::{decode_outcome, encode_outcome};

  fn main() {
      // "No known match" from list version v1, checked at Unix second 5.
      let outcome = MatchOutcome::Clean(CleanBasis {
          list_version: Some("v1".to_string()),
          checked_at: Some(5),
      });
      let bytes = encode_outcome(&outcome);
      let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
      println!("{}", hex.join(" ")); // 01 00 01 02 00 00 00 76 31 01 05 00 00 00 00 00 00 00
      let back = decode_outcome(&bytes).expect("a message the encoder wrote decodes");
      assert_eq!(back, outcome);
      println!("{back:?}");
  }
  ```

  ```toml
  safeimage = { version = "0.3", features = ["wire"] }
  ```

  ```rust
  use safeimage::wire::codec::decode_hashes;

  fn main() {
      // An empty message is refused, never a panic.
      assert!(decode_hashes(&[]).is_err());
      println!("ok");
  }
  ```
- **`no_std`:** the whole crate is `#![no_std]` and uses `alloc`; it needs no operating system.
- **WebAssembly:** `wasm/` builds a raw module with no imports for hosts that
  cannot run Rust. It is a CI artifact, not a published crate. The npm package
  `@thinkersjournal/safeimage` is not yet a release: on 2026-12-20,
  `npm view @thinkersjournal/safeimage version` printed `0.0.0` (last modified 2026-10-22).
- **Read [Known limits](docs/DESIGN.md#11-known-limits-read-before-relying-on-this-crate)
  before relying on redaction or on the two-person checks.**

## How it is checked

Behaviours are pinned by tests. Hand-written mutations (`tests/reference/mutants.py`) and
`cargo-mutants` runs are recorded in `docs/MUTATION.md`, each with the commit it ran at and what it
does not cover; they are run by hand, not by CI, so a new mutation run is a new record, not a
check on every push. The hashing is compared bit for bit with
the unmodified upstream reference, which CI rebuilds from the pinned upstream
files on its own runner. CI also builds for `wasm32`, runs the example, scans
the tree for credentials and for any provider or destination name, and runs
`cargo deny`.

## Licence

Code: **MIT OR Apache-2.0**, at your option ([`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE)). The files under `src/hash/` derived from
Meta's PDQ reference keep its BSD-style licence
([`src/hash/LICENSE`](src/hash/LICENSE)), so the manifest declares
`(MIT OR Apache-2.0) AND BSD-3-Clause`. Third-party credit and licence notices
are in [`NOTICE`](NOTICE).
