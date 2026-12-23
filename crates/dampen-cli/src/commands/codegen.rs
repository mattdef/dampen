#![allow(clippy::print_stderr, clippy::print_stdout)]

//! Codegen command - generates committed UI code from `.dampen` files.
//!
//! This command runs the shared project generator from `dampen-core` and
//! writes (or checks) `src/ui_generated.rs`. It is also used internally by
//! `dampen new`, `dampen add` and the release build commands.

use dampen_core::codegen::project::{ProjectCodegenReport, check_project, generate_project};
use std::path::{Path, PathBuf};

/// Arguments for the codegen command
#[derive(clap::Args)]
pub struct CodegenArgs {
    /// Verify generated code is up to date without writing
    #[arg(long)]
    check: bool,

    /// Package to generate code for (if workspace has multiple packages)
    #[arg(short, long)]
    package: Option<String>,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

/// Execute the codegen command
pub fn execute(args: &CodegenArgs) -> Result<(), String> {
    let root = resolve_project_root(args.package.as_deref())?;
    let report = if args.check {
        check_project(&root).map_err(|e| e.to_string())?
    } else {
        generate_project(&root).map_err(|e| e.to_string())?
    };
    print_warnings(&report.warnings);
    if args.verbose || !args.check {
        let status = if args.check || !report.changed {
            "up to date"
        } else {
            "generated"
        };
        eprintln!("{}: {}", report.output.display(), status);
    }
    Ok(())
}

/// Resolve the project root for a command, optionally selecting a workspace package.
pub fn resolve_project_root(package: Option<&str>) -> Result<PathBuf, String> {
    if let Some(package_name) = package {
        for prefix in ["examples", "crates", "."] {
            let candidate = Path::new(prefix).join(package_name);
            if candidate.join("Cargo.toml").exists() {
                return Ok(candidate);
            }
        }
        return Err(format!(
            "Package '{}' not found (looked in examples/, crates/ and current directory)",
            package_name
        ));
    }

    let cwd =
        std::env::current_dir().map_err(|e| format!("Failed to get current directory: {e}"))?;
    if !cwd.join("Cargo.toml").exists() {
        return Err("Cargo.toml not found. Are you in a Rust project directory?".to_string());
    }
    Ok(cwd)
}

/// Print generator warnings to stderr.
pub fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
}

/// Generate committed UI code for `root`. Returns `true` if the file changed.
pub fn generate_project_for_root(root: &Path) -> Result<ProjectCodegenReport, String> {
    let report = generate_project(root).map_err(|e| e.to_string())?;
    print_warnings(&report.warnings);
    Ok(report)
}

/// Whether the legacy `build.rs` path should be used instead of the CLI generator.
///
/// Old projects that still have a `build.rs` and no committed generated file keep
/// their existing build-script behavior.
pub fn uses_legacy_build_script(root: &Path) -> bool {
    root.join("build.rs").exists() && !root.join("src").join("ui_generated.rs").exists()
}

/// Regenerate code for a project before a release-mode build, preserving older
/// `build.rs`-based projects.
pub fn ensure_generated_for_release(root: &Path, verbose: bool) -> Result<(), String> {
    if uses_legacy_build_script(root) {
        if verbose {
            eprintln!("Legacy build.rs detected; skipping CLI codegen");
        }
        return Ok(());
    }
    let report = generate_project_for_root(root)?;
    if verbose {
        let status = if report.changed {
            "generated"
        } else {
            "up to date"
        };
        eprintln!("UI code: {} ({})", report.output.display(), status);
    }
    Ok(())
}
