// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README quickstart is `examples/quickstart.rs`: both must hold the same code, so the
//! snippet a reader copies is the one CI compiles and runs.

fn code_of(src: &str) -> String {
    // Drop licence/doc header lines and blank lines, normalise line endings.
    src.lines()
        .map(str::trim_end)
        .filter(|l| !l.starts_with("//") && !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn readme_quickstart_is_the_example() {
    let readme = include_str!("../README.md");
    let start = readme
        .find("```rust\nuse safeimage::hash::")
        .expect("README rust block");
    let body = &readme[start + "```rust\n".len()..];
    let block = &body[..body.find("```").expect("closing fence")];
    let example = include_str!("../examples/quickstart.rs");
    assert_eq!(code_of(block), code_of(example));
}
