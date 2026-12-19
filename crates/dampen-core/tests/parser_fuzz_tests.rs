//! Parser robustness fuzz tests.
//!
//! The parser is a public entry point: arbitrary input (truncated
//! files, random mutations of valid documents) must always produce
//! `Ok`/`Err`, never a panic. Uses proptest with structured
//! mutations of valid XML so the interesting grammar paths (tags,
//! attributes, expressions, themes) are actually exercised.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use dampen_core::parse;
use proptest::prelude::*;

const SEEDS: &[&str] = &[
    r#"<column spacing="10"><text value="Hello {name}" size="24" /><button label="Add" on_click="add_item" /></column>"#,
    r#"<dampen version="1.1"><row><text_input value="{draft}" on_input="changed" placeholder="Type..." /><checkbox checked="{done}" on_change="toggle:{id}" /></row></dampen>"#,
    r#"<column><for each="item" in="{items}"><if condition="{item.done}"><text value="{item.name}" /></if></for><slider min="0" max="100" value="{level}" /></column>"#,
    r#"<container style="background: #fff" breakpoint="mobile"><text value="{if count > 0 then 'x' else 'y'}" /></container>"#,
];

fn mutate(seed: &str, edits: &[(bool, usize, u8)]) -> String {
    let mut bytes: Vec<u8> = seed.bytes().collect();
    for &(delete, pos, byte) in edits {
        if bytes.is_empty() {
            break;
        }
        let idx = pos % bytes.len();
        if delete {
            bytes.remove(idx);
        } else {
            bytes[idx] = byte;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Mutations of valid documents never panic.
    #[test]
    fn mutated_documents_do_not_panic(
        seed_idx in 0usize..SEEDS.len(),
        edits in prop::collection::vec((any::<bool>(), any::<usize>(), any::<u8>()), 0..24),
    ) {
        let xml = mutate(SEEDS[seed_idx], &edits);
        // Must return (Ok or Err); a panic fails the test.
        let result = parse(&xml);
        if let Ok(doc) = &result {
            // Walk the tree so lazy structural bugs surface too.
            fn walk(node: &dampen_core::WidgetNode) {
                let _ = format!("{:?}", node.kind);
                for child in &node.children {
                    walk(child);
                }
            }
            walk(&doc.root);
        }
    }

    /// Arbitrary byte noise never panics either.
    #[test]
    fn arbitrary_input_does_not_panic(data in prop::collection::vec(any::<u8>(), 0..512)) {
        let xml = String::from_utf8_lossy(&data).into_owned();
        let _ = parse(&xml);
    }

    /// Truncations of valid documents never panic.
    #[test]
    fn truncations_do_not_panic(
        seed_idx in 0usize..SEEDS.len(),
        len in 0usize..512,
    ) {
        let seed = SEEDS[seed_idx];
        let cut = len.min(seed.len());
        // char-boundary safe cut
        let mut end = cut;
        while end > 0 && !seed.is_char_boundary(end) {
            end -= 1;
        }
        let _ = parse(&seed[..end]);
    }
}
