# Who must adopt SafeImage

Portfolio rule (CireSnave): every project that accepts user-submitted images uses SafeImage.
Census on 2026-12-17 at `origin/main` 0.3.42, read from each project's `main` with `git grep`
(82 repositories listed; the plausible ones read, the rest dismissed on keyword evidence only, so a
project that stores images in an unusual way, such as a raw base64 field, could be missed).

| Project | Accepts user images | Uses SafeImage | Owner lane (cluster) |
|---|---|---|---|
| ThinkersJournal-Community | Yes: uploads are re-encoded to WebP and stored in R2 (`apps/api/src/media/images.ts`) | No; its roadmap row R6 waits on the npm package being published | `thinkersjournal-community` (pm-web) |
| HumboldtUnifiedKidTracker | Not yet: only a roster file import today; its adoption plan says child photos ship only with SafeImage | No | `humboldt` (pm-web) |

Every other project checked accepts no user images (avatars there are URLs taken from OAuth, or the
site is static). When one gains an upload surface it adopts SafeImage first: a Rust host depends on
the crates.io version, a TypeScript host on the npm package (`docs/NPM-PACKAGE.md`).

## README trial against the registry (2026-12-17)

A fresh reader, given only the published README of `safeimage` 0.3.43 (from crates.io, via `cargo add`),
copied the Quickstart and got a working program on the first attempt: one `cargo run`, no errors or
warnings, hash `bbebec00fbafec00bb6bec00bfaeec00ff9fec003fe9ec002365ec005745ec00` for the README's
synthetic 64 x 64 frame. Gaps the reader named: the hash length (256 bits, 64 hex digits) is not stated,
the `Frame::new` error type is not named, and the example leaves the "unreliable quality" branch to the
host. An earlier README-only reading (before the pixel-layout and quality notes) is why those notes exist.
