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
