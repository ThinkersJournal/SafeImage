// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README list-matching snippet, kept runnable: `cargo run --example list_match`. A test
//! (`tests/readme.rs`) fails if this file and the README snippet drift apart.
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
