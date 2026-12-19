//! Integration tests for production build code generation
//!
//! These tests verify that build.rs correctly generates static Rust code
//! from .dampen files.
use std::fs;
use std::path::PathBuf;

#[test]
fn test_build_rs_template_exists() {
    // Verify the build.rs template exists and is valid
    let template_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates/build.rs.template");

    assert!(template_path.exists(), "build.rs template should exist");

    let content = fs::read_to_string(&template_path).expect("Should be able to read template");

    // Verify template has essential components
    assert!(
        content.contains("fn main()"),
        "Template should have main function"
    );
    assert!(content.contains("OUT_DIR"), "Template should use OUT_DIR");
    assert!(
        content.contains(".dampen"),
        "Template should reference .dampen files"
    );
}

#[test]
fn test_build_rs_rerun_on_changes() {
    // Verify that build.rs properly declares rerun-if-changed
    let template_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates/build.rs.template");

    let content = fs::read_to_string(&template_path).expect("Should be able to read template");

    // Should declare rerun triggers
    assert!(
        content.contains("cargo:rerun-if-changed"),
        "Template should declare rerun triggers"
    );
}
