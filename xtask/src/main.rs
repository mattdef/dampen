#![allow(clippy::print_stdout, clippy::print_stderr)]

//! Workspace maintenance tasks.
//!
//! Currently supports regenerating (or checking) the committed
//! `src/ui_generated.rs` files for every codegen-capable example.

use clap::{Parser, Subcommand};
use dampen_core::codegen::project::{ProjectCodegenError, check_project, generate_project};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Examples that support codegen and commit `src/ui_generated.rs`.
pub const CODEGEN_EXAMPLES: &[&str] = &[
    "hello-world",
    "counter",
    "styling",
    "theming",
    "todo-app",
    "macro-shared-state",
];

#[derive(Parser)]
#[command(name = "xtask", about = "Dampen workspace maintenance tasks")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate or check committed UI code for all codegen examples
    Codegen {
        /// Verify generated files are up to date without writing
        #[arg(long)]
        check: bool,
    },
}

fn workspace_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask manifest has no parent directory".to_string())
}

fn examples_root() -> Result<PathBuf, String> {
    Ok(workspace_root()?.join("examples"))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Command::Codegen { check } => run_codegen(check),
    }
}

fn run_codegen(check: bool) -> Result<(), String> {
    let examples = examples_root()?;
    let mut stale = Vec::new();
    let mut errors = Vec::new();

    for example in CODEGEN_EXAMPLES {
        let root = examples.join(example);
        if check {
            match check_project(&root) {
                Ok(report) => {
                    print_warnings(&report.warnings);
                    println!("ok  {example} ({} views)", report.views);
                }
                Err(ProjectCodegenError::Stale { path }) => {
                    println!("stale  {example}: {}", path.display());
                    stale.push(path);
                }
                Err(error) => errors.push(format!("{example}: {error}")),
            }
        } else {
            match generate_project(&root) {
                Ok(report) => {
                    print_warnings(&report.warnings);
                    let status = if report.changed {
                        "generated"
                    } else {
                        "unchanged"
                    };
                    println!("{status}  {example} ({} views)", report.views);
                }
                Err(error) => errors.push(format!("{example}: {error}")),
            }
        }
    }

    if !errors.is_empty() {
        return Err(format!("codegen failed:\n  {}", errors.join("\n  ")));
    }
    if !stale.is_empty() {
        return Err(format!(
            "{} generated file(s) out of date; run `cargo xtask codegen`",
            stale.len()
        ));
    }
    Ok(())
}

fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn committed_example_codegen_is_fresh() {
        let examples = examples_root().unwrap();
        for example in CODEGEN_EXAMPLES {
            check_project(&examples.join(example)).unwrap_or_else(|error| {
                panic!("examples/{example} generated code is stale: {error}")
            });
        }
    }
}
