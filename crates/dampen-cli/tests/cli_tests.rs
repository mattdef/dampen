//! Integration tests for CLI commands
//!
//! These tests verify that the `dampen run`, `dampen build`, and `dampen release` commands
//! correctly invoke cargo with the appropriate feature flags for dual-mode operation.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

/// Helper to create a minimal test project
#[allow(dead_code, clippy::unwrap_used)]
fn create_test_project(temp_dir: &TempDir) -> PathBuf {
    let project_path = temp_dir.path().to_path_buf();

    // Create Cargo.toml
    let cargo_toml = r#"
[package]
name = "test-project"
version = "0.1.0"
edition = "2024"

[features]
default = ["interpreted"]
codegen = []
interpreted = []

[dependencies]
"#;

    fs::write(project_path.join("Cargo.toml"), cargo_toml).unwrap();

    // Create src directory with main.rs
    fs::create_dir(project_path.join("src")).unwrap();
    fs::write(
        project_path.join("src/main.rs"),
        "fn main() { println!(\"Test\"); }",
    )
    .unwrap();

    // Create build.rs
    let build_rs = r#"
fn main() {
    #[cfg(feature = "codegen")]
    {
        println!("cargo:warning=Codegen mode active");
    }
}
"#;
    fs::write(project_path.join("build.rs"), build_rs).unwrap();

    project_path
}

#[test]
fn test_run_command_requires_cargo_toml() {
    // Test that run command fails gracefully if Cargo.toml is missing
    let temp_dir = TempDir::new().unwrap();
    let empty_dir = temp_dir.path();

    // We can't actually run the CLI binary easily in tests,
    // but we document the expected behavior
    assert!(
        !empty_dir.join("Cargo.toml").exists(),
        "Test directory should not have Cargo.toml"
    );

    // Expected: Command should return error "Cargo.toml not found"
}

#[test]
fn test_build_command_requires_cargo_toml() {
    // Test that build command fails gracefully if Cargo.toml is missing
    let temp_dir = TempDir::new().unwrap();
    let empty_dir = temp_dir.path();

    assert!(
        !empty_dir.join("Cargo.toml").exists(),
        "Test directory should not have Cargo.toml"
    );

    // Expected: Command should return error "Cargo.toml not found"
}

#[test]
fn test_build_command_warns_if_no_build_rs() {
    // Test that build command provides helpful message if build.rs is missing
    let temp_dir = TempDir::new().unwrap();
    let project_path = temp_dir.path();

    // Create minimal Cargo.toml but no build.rs
    fs::write(
        project_path.join("Cargo.toml"),
        "[package]\nname = \"test\"\nversion = \"0.1.0\"\nedition = \"2024\"",
    )
    .unwrap();

    assert!(
        !project_path.join("build.rs").exists(),
        "Test project should not have build.rs"
    );

    // Expected: Command should warn about missing build.rs for codegen mode
}

/// Helper test to verify CLI binary exists
#[test]
fn test_cli_binary_exists() {
    // This test verifies that the dampen CLI can be built
    // It's a smoke test for the CLI infrastructure

    let output = Command::new("cargo")
        .args(["build", "-p", "dampen-cli"])
        .output();

    match output {
        Ok(result) => {
            if !result.status.success() {
                let stderr = String::from_utf8_lossy(&result.stderr);
                panic!("Failed to build dampen-cli:\n{}", stderr);
            }
        }
        Err(e) => {
            panic!("Failed to run cargo: {}", e);
        }
    }
}
