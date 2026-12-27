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

#[cfg(feature = "wire")]
#[test]
fn readme_wire_example_is_the_example() {
    let readme = include_str!("../README.md");
    let start = readme
        .find("```rust\n  use safeimage::wire::")
        .or_else(|| readme.find("```rust\nuse safeimage::wire::"))
        .expect("README wire block");
    let body = &readme[start + "```rust\n".len()..];
    let block = &body[..body.find("```").expect("closing fence")];
    // The block is nested in a list item, so it is indented two spaces.
    let block = block
        .lines()
        .map(|l| l.strip_prefix("  ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n");
    let example = include_str!("../examples/wire.rs");
    assert_eq!(code_of(&block), code_of(example));
}

#[test]
fn readme_report_example_is_the_example() {
    let readme = include_str!("../README.md");
    let start = readme
        .find("```rust\nuse safeimage::report::")
        .expect("README report block");
    let body = &readme[start + "```rust\n".len()..];
    let block = &body[..body.find("```").expect("closing fence")];
    let example = include_str!("../examples/report_step.rs");
    assert_eq!(code_of(block), code_of(example));
}

#[cfg(feature = "wire")]
#[test]
fn readme_outcome_example_is_the_example() {
    let readme = include_str!("../README.md");
    let start = readme
        .find("```rust\n  use safeimage::matcher::{CleanBasis")
        .expect("README outcome block");
    let body = &readme[start + "```rust\n".len()..];
    let block = &body[..body.find("```").expect("closing fence")];
    // The block is nested in a list item, so it is indented two spaces.
    let block = block
        .lines()
        .map(|l| l.strip_prefix("  ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n");
    let example = include_str!("../examples/outcome.rs");
    assert_eq!(code_of(&block), code_of(example));
    // Known-bad control: a changed block no longer equals the example.
    assert_ne!(
        code_of(&block.replace("Some(5)", "Some(6)")),
        code_of(example)
    );
}

#[test]
fn readme_list_match_example_is_the_example() {
    let readme = include_str!("../README.md");
    let start = readme
        .find("```rust\nuse safeimage::hash::{Hash256, MATCH_DISTANCE_DEFAULT}")
        .expect("README list match block");
    let body = &readme[start + "```rust\n".len()..];
    let block = &body[..body.find("```").expect("closing fence")];
    let example = include_str!("../examples/list_match.rs");
    assert_eq!(code_of(block), code_of(example));
    // Known-bad control: a changed block no longer equals the example.
    assert_ne!(
        code_of(&block.replace("31 or less", "30 or less")),
        code_of(example)
    );
}
