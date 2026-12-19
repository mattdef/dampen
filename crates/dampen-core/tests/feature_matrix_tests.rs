//! Feature-matrix guard tests (see `docs/FEATURE_MATRIX.md`).
//!
//! These tests are the enforcement half of the dual-mode policy:
//! every built-in widget kind must have a schema, and every widget
//! in the showcase corpus must parse *and* code-generate without
//! panic or error. A new widget kind that is added to the parser
//! but not to `ALL_WIDGET_KINDS`/`get_widget_schema`, or that breaks
//! codegen, fails here instead of silently diverging between modes.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use dampen_core::codegen::view::generate_view;
use dampen_core::schema::get_widget_schema;
use dampen_core::{ALL_WIDGET_KINDS, parse};
use std::path::Path;

#[test]
fn all_builtin_kinds_have_a_schema() {
    // 43 unit variants today; update when a kind is added/removed.
    assert_eq!(ALL_WIDGET_KINDS.len(), 43);

    for kind in ALL_WIDGET_KINDS {
        let schema = get_widget_schema(kind);
        assert!(
            !schema.all_valid().is_empty(),
            "{kind:?} has an empty (permissive/Custom-like) schema; \
             add a real entry to get_widget_schema"
        );
    }
}

#[test]
fn showcase_corpus_parses_and_codegens() {
    let ui_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/widget-showcase/src/ui");
    let mut files: Vec<_> = std::fs::read_dir(&ui_dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", ui_dir.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "dampen"))
        .collect();
    files.sort();
    assert!(
        files.len() >= 20,
        "expected the widget-showcase corpus, found {} files in {}",
        files.len(),
        ui_dir.display()
    );

    let mut failures = Vec::new();
    for path in &files {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let xml = match std::fs::read_to_string(path) {
            Ok(xml) => xml,
            Err(e) => {
                failures.push(format!("{name}: read error: {e}"));
                continue;
            }
        };
        let doc = match parse(&xml) {
            Ok(doc) => doc,
            Err(e) => {
                failures.push(format!("{name}: parse error: {e}"));
                continue;
            }
        };
        if let Err(e) = generate_view(&doc, "Model", "Message") {
            failures.push(format!("{name}: codegen error: {e}"));
        }
    }

    assert!(
        failures.is_empty(),
        "showcase corpus must parse and code-generate (see docs/FEATURE_MATRIX.md):\n{}",
        failures.join("\n")
    );
}
