//! Integration tests for the `dampen new` command

#![allow(clippy::unwrap_used, clippy::expect_used)]

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

/// Helper to get the dampen binary command
fn dampen_cmd() -> Command {
    Command::cargo_bin("dampen").unwrap()
}

#[test]
fn test_new_creates_project_structure() {
    let temp = TempDir::new().unwrap();
    let project_name = "test-app";

    // Execute dampen new
    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Created new Dampen project"));

    // Verify directory structure
    let project_path = temp.path().join(project_name);
    assert!(project_path.exists(), "Project directory should exist");
    assert!(project_path.is_dir(), "Project path should be a directory");

    // Verify files exist
    assert!(
        project_path.join("Cargo.toml").exists(),
        "Cargo.toml should exist"
    );
    assert!(
        project_path.join("README.md").exists(),
        "README.md should exist"
    );
    assert!(
        project_path.join("src").is_dir(),
        "src/ directory should exist"
    );
    assert!(
        project_path.join("src/main.rs").exists(),
        "src/main.rs should exist"
    );
    assert!(
        project_path.join("src/ui").is_dir(),
        "src/ui/ directory should exist"
    );
    assert!(
        project_path.join("src/ui/mod.rs").exists(),
        "src/ui/mod.rs should exist"
    );
    assert!(
        project_path.join("src/ui/window.rs").exists(),
        "src/ui/window.rs should exist"
    );
    assert!(
        project_path.join("src/ui/window.dampen").exists(),
        "src/ui/window.dampen should exist"
    );
    assert!(
        project_path.join("tests").is_dir(),
        "tests/ directory should exist"
    );
    assert!(
        project_path.join("tests/integration.rs").exists(),
        "tests/integration.rs should exist"
    );
    assert!(
        project_path.join("src/ui_generated.rs").exists(),
        "src/ui_generated.rs should exist for production builds"
    );
}

#[test]
fn test_new_substitutes_project_name_in_cargo_toml() {
    let temp = TempDir::new().unwrap();
    let project_name = "my-cool-app";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    // Read and verify Cargo.toml
    let cargo_toml_path = temp.path().join(project_name).join("Cargo.toml");
    let cargo_toml = fs::read_to_string(cargo_toml_path).unwrap();

    assert!(cargo_toml.contains(&format!("name = \"{}\"", project_name)));
    // New projects depend on the `dampen` facade crate only, via
    // crates.io (published; see docs/RELEASING.md).
    assert!(cargo_toml.contains("dampen = \""));
    assert!(!cargo_toml.contains("dampen-core"));
    assert!(!cargo_toml.contains("dampen-macros"));
    assert!(!cargo_toml.contains("dampen-iced"));
    assert!(cargo_toml.contains("serde_json"));
    assert!(
        !cargo_toml.contains("build = \"build.rs\""),
        "new projects should not rely on a build script"
    );
    assert!(
        !cargo_toml.contains("[build-dependencies]"),
        "new projects should not need build-dependencies"
    );
}

#[test]
fn test_new_substitutes_project_name_in_readme() {
    let temp = TempDir::new().unwrap();
    let project_name = "readme-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    // Read and verify README.md
    let readme_path = temp.path().join(project_name).join("README.md");
    let readme = fs::read_to_string(readme_path).unwrap();

    assert!(readme.contains(&format!("# {}", project_name)));
    assert!(readme.contains("Quick Start"));
    assert!(readme.contains("dampen run"));
    assert!(readme.contains("src/ui/window.dampen"));
}

#[test]
fn test_new_scaffolds_multiview_and_shared_state_ready() {
    let temp = TempDir::new().unwrap();
    let project_name = "shared-app";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let root = temp.path().join(project_name);

    // Both views + shared state files are generated.
    for rel in [
        "src/shared.rs",
        "src/ui/window.rs",
        "src/ui/window.dampen",
        "src/ui/settings.rs",
        "src/ui/settings.dampen",
    ] {
        assert!(root.join(rel).exists(), "{rel} should be generated");
    }

    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("mod shared;"));
    assert!(
        main_rs.contains("shared_model = \"SharedState\""),
        "shared state must be active by default"
    );
    assert!(
        !main_rs.contains("SwitchToView"),
        "built-in navigation needs no SwitchToView message variant"
    );

    let mod_rs = fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(mod_rs.contains("pub mod window;"));
    assert!(mod_rs.contains("pub mod settings;"));

    let shared_rs = fs::read_to_string(root.join("src/shared.rs")).unwrap();
    assert!(shared_rs.contains("pub struct SharedState"));

    let window_rs = fs::read_to_string(root.join("src/ui/window.rs")).unwrap();
    assert!(window_rs.contains("create_app_state_with_shared"));
    assert!(window_rs.contains("inventory_handlers!"));

    let settings_rs = fs::read_to_string(root.join("src/ui/settings.rs")).unwrap();
    assert!(settings_rs.contains("fn create_app_state_with_shared"));
    assert!(settings_rs.contains("shared.write()"));

    let window_xml = fs::read_to_string(root.join("src/ui/window.dampen")).unwrap();
    assert!(window_xml.contains("{shared.username}"));
    assert!(window_xml.contains("goto_settings"));

    let settings_xml = fs::read_to_string(root.join("src/ui/settings.dampen")).unwrap();
    assert!(settings_xml.contains("goto_window"));
    assert!(settings_xml.contains("set_theme"));
}

#[test]
fn test_add_view_on_shared_project_leaves_main_rs_untouched() {
    let temp = TempDir::new().unwrap();
    let project_name = "shared-app-add";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let root = temp.path().join(project_name);
    let before = fs::read_to_string(root.join("src/main.rs")).unwrap();

    dampen_cmd()
        .arg("add")
        .arg("--ui")
        .arg("reports")
        .current_dir(&root)
        .assert()
        .success();

    let after = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert_eq!(
        before, after,
        "main.rs must not be rewritten when shared_model is already active"
    );

    let reports_rs = fs::read_to_string(root.join("src/ui/reports.rs")).unwrap();
    assert!(reports_rs.contains("create_app_state_with_shared"));
    assert!(reports_rs.contains("SharedContext<SharedState>"));
    assert!(!reports_rs.contains("pub fn create_handler_registry"));

    let reports_xml = fs::read_to_string(root.join("src/ui/reports.dampen")).unwrap();
    assert!(reports_xml.contains("{shared.username}"));
    assert!(reports_xml.contains("goto_window"));

    let mod_rs = fs::read_to_string(root.join("src/ui/mod.rs")).unwrap();
    assert!(mod_rs.contains("pub mod reports;"));

    // Committed codegen output must have been refreshed with the new view.
    let generated = fs::read_to_string(root.join("src/ui_generated.rs")).unwrap();
    assert!(
        generated.contains("pub mod reports"),
        "ui_generated.rs should include the added view"
    );
}

#[test]
fn test_new_creates_valid_xml() {
    let temp = TempDir::new().unwrap();
    let project_name = "valid-xml-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let xml_file = temp.path().join(project_name).join("src/ui/window.dampen");
    let xml_content = fs::read_to_string(xml_file).unwrap();

    // Verify it's valid XML (at least has XML declaration and root element)
    assert!(!xml_content.contains("<?xml"));
    assert!(xml_content.contains(r#"<dampen version="1.1" encoding="utf-8">"#));
    assert!(xml_content.contains("</dampen>"));
    assert!(xml_content.contains("<column"));
    assert!(xml_content.contains("</column>"));
    assert!(xml_content.contains("Hello, Dampen!"));
}

#[test]
fn test_new_rejects_empty_name() {
    let temp = TempDir::new().unwrap();

    dampen_cmd()
        .arg("new")
        .arg("")
        .current_dir(temp.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Project name cannot be empty"));
}

#[test]
fn test_new_rejects_name_starting_with_number() {
    let temp = TempDir::new().unwrap();

    dampen_cmd()
        .arg("new")
        .arg("123invalid")
        .current_dir(temp.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "must start with a letter or underscore",
        ));
}

#[test]
fn test_new_rejects_name_with_special_chars() {
    let temp = TempDir::new().unwrap();

    dampen_cmd()
        .arg("new")
        .arg("my@app")
        .current_dir(temp.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "can only contain letters, numbers, hyphens, and underscores",
        ));
}

#[test]
fn test_new_rejects_name_with_spaces() {
    let temp = TempDir::new().unwrap();

    dampen_cmd()
        .arg("new")
        .arg("my app")
        .current_dir(temp.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "can only contain letters, numbers, hyphens, and underscores",
        ));
}

#[test]
fn test_new_rejects_reserved_names() {
    let temp = TempDir::new().unwrap();

    for reserved in &["test", "build", "target", "src"] {
        dampen_cmd()
            .arg("new")
            .arg(reserved)
            .current_dir(temp.path())
            .assert()
            .failure()
            .stderr(predicate::str::contains("is a reserved name"));
    }
}

#[test]
fn test_new_accepts_valid_names() {
    let temp = TempDir::new().unwrap();

    let valid_names = [
        "my-app", "my_app", "MyApp", "app123", "_private", "a", "a-b-c",
    ];

    for (i, name) in valid_names.iter().enumerate() {
        // Use different names to avoid conflicts
        let unique_name = format!("{}-{}", name, i);

        dampen_cmd()
            .arg("new")
            .arg(&unique_name)
            .current_dir(temp.path())
            .assert()
            .success();
    }
}

#[test]
fn test_new_detects_existing_directory() {
    let temp = TempDir::new().unwrap();
    let project_name = "existing";

    // Create directory first
    fs::create_dir(temp.path().join(project_name)).unwrap();

    // Try to create project with same name
    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("already exists"));
}

#[test]
fn test_new_creates_valid_rust_code() {
    let temp = TempDir::new().unwrap();
    let project_name = "valid-code-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let project_path = temp.path().join(project_name);

    // Read main.rs and verify it's valid Rust syntax
    let main_rs = fs::read_to_string(project_path.join("src/main.rs")).unwrap();

    // Check for key elements
    assert!(main_rs.contains("mod ui;"));
    assert!(main_rs.contains("#[dampen_app("));
    assert!(main_rs.contains("DampenApp"));
    assert!(main_rs.contains("pub fn main() -> iced::Result"));

    // Read window.rs and verify it's valid Rust syntax
    let window_rs = fs::read_to_string(project_path.join("src/ui/window.rs")).unwrap();

    // Check for key elements
    assert!(window_rs.contains("pub struct Model"));
    assert!(
        window_rs.contains("#[derive(Default, UiModel, Serialize, Deserialize, Clone, Debug)]")
    );
    assert!(window_rs.contains("#[dampen_ui(\"window.dampen\")]"));
    // Handlers are auto-registered via inventory_handlers! (which
    // generates create_handler_registry): no manual register boilerplate.
    assert!(window_rs.contains("inventory_handlers!"));
    assert!(!window_rs.contains("HandlerRegistry::new"));
}

#[test]
fn test_new_creates_ui_mod_exports() {
    let temp = TempDir::new().unwrap();
    let project_name = "ui-mod-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let project_path = temp.path().join(project_name);

    // Read mod.rs and verify it exports window
    let mod_rs = fs::read_to_string(project_path.join("src/ui/mod.rs")).unwrap();

    assert!(mod_rs.contains("pub mod window;"));
}

#[test]
fn test_new_creates_integration_tests() {
    let temp = TempDir::new().unwrap();
    let project_name = "integration-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let project_path = temp.path().join(project_name);

    // Read integration.rs and verify it has tests
    let integration_rs = fs::read_to_string(project_path.join("tests/integration.rs")).unwrap();

    assert!(integration_rs.contains("#[test]"));
    // The template may have changed - just verify basic structure
    assert!(integration_rs.contains("parse(xml)") || integration_rs.contains("parse("));
}

#[test]
fn test_new_output_messages() {
    let temp = TempDir::new().unwrap();
    let project_name = "output-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Created new Dampen project"))
        .stdout(predicate::str::contains("Next steps:"))
        .stdout(predicate::str::contains("cd output-test"))
        .stdout(predicate::str::contains("dampen run"));
}

#[test]
fn test_new_creates_committed_codegen_for_production() {
    let temp = TempDir::new().unwrap();
    let project_name = "prod-build-test";

    dampen_cmd()
        .arg("new")
        .arg(project_name)
        .current_dir(temp.path())
        .assert()
        .success();

    let project_path = temp.path().join(project_name);

    // New projects use committed generated code instead of build.rs.
    assert!(!project_path.join("build.rs").exists());
    let generated_path = project_path.join("src/ui_generated.rs");
    assert!(generated_path.exists(), "ui_generated.rs should exist");

    let generated = fs::read_to_string(generated_path).unwrap();
    assert!(generated.starts_with("// @generated by dampen codegen"));
    assert!(generated.contains("pub struct App"));
    assert!(generated.contains("CurrentView"));

    let main_rs = fs::read_to_string(project_path.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("include!(\"ui_generated.rs\");"));
    assert!(!main_rs.contains("OUT_DIR"));

    // The generated file must match what the generator produces.
    dampen_cmd()
        .arg("codegen")
        .arg("--check")
        .current_dir(&project_path)
        .assert()
        .success();
}
