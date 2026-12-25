// SPDX-License-Identifier: MIT OR Apache-2.0
//! README claims that docs/CLAIMS.md listed as UNTESTED and that a test can pin. Text checks are
//! labelled: they catch the named drift, they do not prove a property of the whole crate.

use std::fs;
use std::path::{Path, PathBuf};

/// True if `readme` still says the crate itself never applies `MATCH_DISTANCE_DEFAULT`. It does:
/// `ListMatcher::new` uses it as its threshold (pinned by
/// `list_matcher_matches_exact_near_and_cleans_with_the_list_version` in tests/matcher.rs).
fn says_the_crate_never_applies_the_distance(readme: &str) -> bool {
    readme.contains("never applies it,") || readme.contains("the crate itself never applies")
}

#[test]
fn readme_does_not_say_the_crate_never_applies_the_match_distance() {
    let readme = include_str!("../README.md");
    assert!(
        !says_the_crate_never_applies_the_distance(readme),
        "ListMatcher::new applies MATCH_DISTANCE_DEFAULT; the README must not say otherwise"
    );
    assert!(
        readme.contains("`ListMatcher::new`"),
        "the README should name where the distance is applied"
    );
    // Known-bad control: the old sentence is recognised.
    assert!(says_the_crate_never_applies_the_distance(
        "and the crate itself never applies it, so matching is your own loop"
    ));
    // The source side of the same claim: ListMatcher::new passes the constant on.
    let list = include_str!("../src/matcher/list.rs");
    assert!(list.contains("Self::with_threshold(source, MATCH_DISTANCE_DEFAULT)"));
}

/// Every `.rs` file under `dir`, found by a plain directory read (only `src/`, which holds no
/// other lane's files).
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("read src dir") {
        let p = e.expect("dir entry").path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The offending tokens in one source text: anything that reads a clock, touches a file, a network,
/// an environment variable or a process, or names an image-metadata format.
fn io_tokens_in(src: &str) -> Vec<&'static str> {
    const TOKENS: [&str; 12] = [
        "std::",
        "extern crate std",
        "SystemTime",
        "Instant::now",
        "TcpStream",
        "UdpSocket",
        "std::fs",
        "std::env",
        "std::process",
        "exif",
        "Exif",
        "EXIF",
    ];
    TOKENS
        .iter()
        .copied()
        .filter(|t| {
            src.lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .any(|l| l.contains(t))
        })
        .collect()
}

/// README: "the crate does no decoding", "never reads EXIF", "reads no clock", "sans-I/O", and
/// evidence functions that are pure. A text check over `src/` plus the dependency list: the only
/// runtime dependency is `libm`, and no non-comment line of `src/` names the std I/O or clock
/// items or an EXIF reader. It does not prove purity; it pins that nothing is imported that
/// could do I/O.
#[test]
fn src_imports_no_io_clock_or_exif_and_the_only_dependency_is_libm() {
    let manifest = include_str!("../Cargo.toml");
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("a [dependencies] table")
        .lines()
        .skip(1)
        .take_while(|l| !l.trim_start().starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|l| l.split('=').next().unwrap().trim().to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        deps,
        ["libm"],
        "a new dependency needs the README claims rechecked"
    );

    let mut files = Vec::new();
    rs_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 20, "found only {} source files", files.len());
    // Positive control: this checker does find a planted offender.
    assert_eq!(
        io_tokens_in("let t = std::time::SystemTime::now();"),
        ["std::", "SystemTime"]
    );
    for f in &files {
        // `src/wire` is gated behind the `wire` feature and is the byte codecs only.
        let src = fs::read_to_string(f).expect("read source file");
        let found = io_tokens_in(&src);
        assert!(found.is_empty(), "{}: {:?}", f.display(), found);
    }
}
