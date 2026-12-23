//! Project-level UI code generation.
//!
//! This module extracts the logic historically embedded in each application's
//! `build.rs`: it scans `src/ui/` for `.dampen` files, finds the matching `.rs`
//! modules and handlers, parses the optional theme and shared-state modules,
//! and produces a single committed `src/ui_generated.rs` file.
//!
//! Generation is explicit rather than performed by Cargo: callers are the
//! `dampen` CLI and the workspace `xtask` crate. The same code path is used in
//! both places so generated files stay byte-identical.

use crate::codegen::inventory::{self, MultiViewHandler};
use crate::codegen::{
    CodegenError, MultiViewView, PersistenceConfig, generate_application_full,
    generate_application_with_theme_and_subscriptions, generate_multi_view_application,
};
use crate::ir::theme::ThemeDocument;
use crate::parser;
use crate::parser::theme_parser::parse_theme_document;
use std::fs;
use std::path::{Path, PathBuf};

/// Name of the generated file, relative to the application root.
pub const GENERATED_FILE_NAME: &str = "ui_generated.rs";

/// Resolved code generation configuration for a project.
#[derive(Debug, Clone)]
pub struct ProjectCodegenConfig {
    /// Project root directory (contains `Cargo.toml` and `src/`).
    pub root: PathBuf,
    /// UI source directory (`<root>/src/ui`).
    pub ui_dir: PathBuf,
    /// Generated output file (`<root>/src/ui_generated.rs`).
    pub output_file: PathBuf,
    /// Optional application identifier for window-state persistence.
    pub persistence_app_name: Option<String>,
}

/// Result of generating or checking a project's UI code.
#[derive(Debug, Clone)]
pub struct ProjectCodegenReport {
    /// Path of the generated file.
    pub output: PathBuf,
    /// Whether the file was written (or would be written in check mode).
    pub changed: bool,
    /// Non-fatal warnings collected while generating.
    pub warnings: Vec<String>,
    /// Number of `.dampen` views processed.
    pub views: usize,
}

/// Errors that can occur during project-level generation or checking.
#[derive(Debug, thiserror::Error)]
pub enum ProjectCodegenError {
    /// `src/ui/` does not exist.
    #[error("UI directory not found: {0}")]
    UiDirNotFound(PathBuf),

    /// No `.dampen` views were found.
    #[error("No .dampen files found in {0}")]
    NoUiFiles(PathBuf),

    /// A `.dampen` view has no matching `.rs` module.
    #[error("No corresponding .rs file found for {0}")]
    MissingRsFile(PathBuf),

    /// Failed to read a source file.
    #[error("Failed to read {path}: {source}")]
    Read {
        /// File being read.
        path: PathBuf,
        /// Underlying IO error.
        source: std::io::Error,
    },

    /// Failed to write the generated file.
    #[error("Failed to write {path}: {source}")]
    Write {
        /// File being written.
        path: PathBuf,
        /// Underlying IO error.
        source: std::io::Error,
    },

    /// Failed to parse a `.dampen` document.
    #[error("Failed to parse {path}: {message}")]
    Parse {
        /// File being parsed.
        path: PathBuf,
        /// Parser error message.
        message: String,
    },

    /// Failed to parse the theme document.
    #[error("Failed to parse theme {path}: {message}")]
    Theme {
        /// Theme file path.
        path: PathBuf,
        /// Theme parser error message.
        message: String,
    },

    /// Failed to parse project metadata.
    #[error("Failed to parse {path}: {message}")]
    Manifest {
        /// Manifest path.
        path: PathBuf,
        /// TOML parse error message.
        message: String,
    },

    /// Code generation failed.
    #[error("Code generation failed: {0}")]
    Codegen(#[from] CodegenError),

    /// The generated Rust code could not be parsed/formatted.
    #[error("Generated code is not valid Rust: {0}")]
    InvalidGenerated(String),

    /// The committed generated file is missing or out of date.
    #[error(
        "{path} is out of date. Regenerate it with `dampen codegen` (or `cargo xtask codegen`)."
    )]
    Stale {
        /// Stale generated file.
        path: PathBuf,
    },
}

struct RenderedProject {
    config: ProjectCodegenConfig,
    content: String,
    warnings: Vec<String>,
    views: usize,
}

/// Resolve paths and metadata (`[package.metadata.dampen]`) for a project.
pub fn resolve_project_config(root: &Path) -> Result<ProjectCodegenConfig, ProjectCodegenError> {
    let manifest_path = root.join("Cargo.toml");
    let persistence_app_name = if manifest_path.exists() {
        let content =
            fs::read_to_string(&manifest_path).map_err(|source| ProjectCodegenError::Read {
                path: manifest_path.clone(),
                source,
            })?;
        let value = content
            .parse::<toml::Value>()
            .map_err(|e| ProjectCodegenError::Manifest {
                path: manifest_path.clone(),
                message: e.to_string(),
            })?;
        value
            .get("package")
            .and_then(|p| p.get("metadata"))
            .and_then(|m| m.get("dampen"))
            .and_then(|d| d.get("persistence_app_name"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    } else {
        None
    };

    Ok(ProjectCodegenConfig {
        root: root.to_path_buf(),
        ui_dir: root.join("src").join("ui"),
        output_file: root.join("src").join(GENERATED_FILE_NAME),
        persistence_app_name,
    })
}

/// Generate and write `src/ui_generated.rs` for the project at `root`.
///
/// Returns a report describing whether the file changed and any warnings.
/// The file is only rewritten when its normalized content differs.
pub fn generate_project(root: &Path) -> Result<ProjectCodegenReport, ProjectCodegenError> {
    let rendered = render_project(root)?;
    let existing = fs::read(&rendered.config.output_file).ok();
    let up_to_date = existing
        .as_deref()
        .map(|bytes| normalize_newlines(&String::from_utf8_lossy(bytes)) == rendered.content)
        .unwrap_or(false);

    if !up_to_date {
        if let Some(parent) = rendered.config.output_file.parent() {
            fs::create_dir_all(parent).map_err(|source| ProjectCodegenError::Write {
                path: rendered.config.output_file.clone(),
                source,
            })?;
        }
        fs::write(&rendered.config.output_file, rendered.content.as_bytes()).map_err(|source| {
            ProjectCodegenError::Write {
                path: rendered.config.output_file.clone(),
                source,
            }
        })?;
    }

    Ok(ProjectCodegenReport {
        output: rendered.config.output_file,
        changed: !up_to_date,
        warnings: rendered.warnings,
        views: rendered.views,
    })
}

/// Check that `src/ui_generated.rs` is up to date without writing it.
pub fn check_project(root: &Path) -> Result<ProjectCodegenReport, ProjectCodegenError> {
    let rendered = render_project(root)?;
    let existing =
        fs::read(&rendered.config.output_file).map_err(|_| ProjectCodegenError::Stale {
            path: rendered.config.output_file.clone(),
        })?;
    let existing_text = normalize_newlines(&String::from_utf8_lossy(&existing));
    if existing_text != rendered.content {
        return Err(ProjectCodegenError::Stale {
            path: rendered.config.output_file,
        });
    }
    Ok(ProjectCodegenReport {
        output: rendered.config.output_file,
        changed: false,
        warnings: rendered.warnings,
        views: rendered.views,
    })
}

fn render_project(root: &Path) -> Result<RenderedProject, ProjectCodegenError> {
    let config = resolve_project_config(root)?;
    if !config.ui_dir.exists() {
        return Err(ProjectCodegenError::UiDirNotFound(config.ui_dir));
    }

    let theme_path = config.ui_dir.join("theme").join("theme.dampen");
    let theme_document: Option<ThemeDocument> = if theme_path.exists() {
        let content = read_to_string(&theme_path)?;
        let document = parse_theme_document(&content).map_err(|e| ProjectCodegenError::Theme {
            path: theme_path.clone(),
            message: e.to_string(),
        })?;
        Some(document)
    } else {
        None
    };

    let mut dampen_files = find_dampen_files(&config.ui_dir);
    dampen_files.retain(|p| {
        p.file_stem().and_then(|s| s.to_str()) != Some("theme")
            && !p.components().any(|c| c.as_os_str() == "theme")
    });
    dampen_files.sort_by_key(|p| relative_display(root, p));

    if dampen_files.is_empty() {
        return Err(ProjectCodegenError::NoUiFiles(config.ui_dir));
    }

    let shared_path = root.join("src").join("shared.rs");
    let shared_type = if shared_path.exists() {
        inventory::extract_ui_model_type_from_file(&shared_path)
    } else {
        None
    };
    let shared_used = shared_type.is_some()
        && dampen_files.iter().any(|f| {
            fs::read_to_string(f.with_extension("rs"))
                .map(|c| c.contains("SharedContext"))
                .unwrap_or(false)
        });
    let is_multi_view = dampen_files.len() > 1 || shared_used;

    let mut warnings = Vec::new();
    let content = if is_multi_view {
        render_multi_view(
            root,
            &dampen_files,
            theme_document.as_ref(),
            shared_type.as_deref(),
            &mut warnings,
        )?
    } else {
        render_single_view(
            root,
            &config,
            &dampen_files,
            theme_document.as_ref(),
            &mut warnings,
        )?
    };

    Ok(RenderedProject {
        config,
        content,
        warnings,
        views: dampen_files.len(),
    })
}

fn render_multi_view(
    root: &Path,
    dampen_files: &[PathBuf],
    theme_document: Option<&ThemeDocument>,
    shared_type: Option<&str>,
    warnings: &mut Vec<String>,
) -> Result<String, ProjectCodegenError> {
    let mut parsed: Vec<(String, crate::DampenDocument, Vec<MultiViewHandler>)> = Vec::new();
    for dampen_file in dampen_files {
        let rs_file = dampen_file.with_extension("rs");
        if !rs_file.exists() {
            return Err(ProjectCodegenError::MissingRsFile(rs_file));
        }
        let handlers = inventory::extract_multi_view_handlers_from_file(&rs_file);
        let content = read_to_string(dampen_file)?;
        let document = parser::parse(&content).map_err(|e| ProjectCodegenError::Parse {
            path: dampen_file.clone(),
            message: e.to_string(),
        })?;
        let module_name = dampen_file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();
        parsed.push((module_name, document, handlers));
    }

    let views: Vec<MultiViewView<'_>> = parsed
        .iter()
        .map(|(name, document, handlers)| MultiViewView {
            name: name.as_str(),
            document,
            handlers: handlers.as_slice(),
        })
        .collect();
    let default_view = if views.iter().any(|v| v.name == "window") {
        Some("window")
    } else {
        Some(views[0].name)
    };

    let output =
        generate_multi_view_application(&views, shared_type, theme_document, default_view)?;
    warnings.extend(
        output
            .warnings
            .iter()
            .map(|w| format!("{}\n  {}", root.display(), w)),
    );

    let formatted = format_generated_unit(&output.code)?;
    let mut all = String::new();
    all.push_str(header());
    all.push_str(&formatted);
    Ok(ensure_trailing_newline(all))
}

fn render_single_view(
    root: &Path,
    config: &ProjectCodegenConfig,
    dampen_files: &[PathBuf],
    theme_document: Option<&ThemeDocument>,
    warnings: &mut Vec<String>,
) -> Result<String, ProjectCodegenError> {
    let mut all = String::new();
    all.push_str(header());

    for dampen_file in dampen_files {
        let rs_file = dampen_file.with_extension("rs");
        if !rs_file.exists() {
            return Err(ProjectCodegenError::MissingRsFile(rs_file));
        }

        let handlers = inventory::extract_handler_signatures_from_file(&rs_file);
        if handlers.is_empty() {
            warnings.push(format!(
                "No handlers found in {}. Did you forget to add inventory_handlers! macro?",
                relative_display(root, &rs_file)
            ));
        }

        let content = read_to_string(dampen_file)?;
        let document = parser::parse(&content).map_err(|e| ProjectCodegenError::Parse {
            path: dampen_file.clone(),
            message: e.to_string(),
        })?;

        let output = if let Some(app_name) = &config.persistence_app_name {
            let persistence = PersistenceConfig::new(app_name);
            generate_application_full(
                &document,
                "Model",
                "Message",
                &handlers,
                theme_document,
                Some(&persistence),
            )?
        } else {
            generate_application_with_theme_and_subscriptions(
                &document,
                "Model",
                "Message",
                &handlers,
                theme_document,
            )?
        };

        for warning in &output.warnings {
            warnings.push(format!(
                "{}: {}",
                relative_display(root, dampen_file),
                warning
            ));
        }

        let formatted = format_generated_unit(&output.code)?;
        let module_name = dampen_file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        all.push_str(&format!(
            "// Generated from: {}\n",
            relative_display(root, dampen_file)
        ));
        all.push_str(&format!("pub mod {} {{\n", module_name));
        for line in formatted.lines() {
            if line.is_empty() {
                all.push('\n');
            } else {
                all.push_str("    ");
                all.push_str(line);
                all.push('\n');
            }
        }
        all.push_str("}\n\n");
    }

    Ok(ensure_trailing_newline(all))
}

fn header() -> &'static str {
    "// @generated by dampen codegen - DO NOT EDIT.\n\
     // Regenerate with: dampen codegen\n\n"
}

fn format_generated_unit(code: &str) -> Result<String, ProjectCodegenError> {
    let syntax =
        syn::parse_file(code).map_err(|e| ProjectCodegenError::InvalidGenerated(e.to_string()))?;
    let formatted = prettyplease::unparse(&syntax);
    Ok(ensure_trailing_newline(formatted.trim_end().to_string()))
}

fn ensure_trailing_newline(mut s: String) -> String {
    while s.ends_with("\n\n") {
        s.pop();
    }
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s
}

fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n")
}

fn read_to_string(path: &Path) -> Result<String, ProjectCodegenError> {
    fs::read_to_string(path).map_err(|source| ProjectCodegenError::Read {
        path: path.to_path_buf(),
        source,
    })
}

fn relative_display(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn find_dampen_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(find_dampen_files(&path));
            } else if path.extension().and_then(|s| s.to_str()) == Some("dampen") {
                files.push(path);
            }
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_project() -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("dampen-project-test-{}-{}", std::process::id(), id));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src/ui")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn generates_single_view_project() {
        let root = temp_project();
        fs::write(
            root.join("src/ui/window.dampen"),
            r#"
<dampen version="1.1" encoding="utf-8">
  <column padding="10">
    <text value="Hello {model.name}" />
    <button label="Click" on_click="greet" />
  </column>
</dampen>
"#,
        )
        .unwrap();
        fs::write(
            root.join("src/ui/window.rs"),
            r#"
use dampen::UiModel;

#[derive(UiModel, Default)]
pub struct Model {
    #[ui_bind]
    pub name: String,
}

pub fn greet(model: &mut Model) {
    model.name = "World".to_string();
}

inventory_handlers!(greet);
"#,
        )
        .unwrap();

        let report = generate_project(&root).unwrap();
        assert!(report.changed);
        assert_eq!(report.views, 1);
        let content = fs::read_to_string(root.join("src/ui_generated.rs")).unwrap();
        assert!(content.starts_with("// @generated by dampen codegen"));
        assert!(content.contains("pub mod window {"));
        assert!(!content.contains('\r'));
        assert!(content.contains("Generated from: src/ui/window.dampen"));

        let second = generate_project(&root).unwrap();
        assert!(!second.changed);

        check_project(&root).unwrap();

        fs::write(
            root.join("src/ui/window.dampen"),
            r#"<dampen version="1.1" encoding="utf-8"><text value="Changed" /></dampen>"#,
        )
        .unwrap();
        let err = check_project(&root).unwrap_err();
        assert!(matches!(err, ProjectCodegenError::Stale { .. }));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn generates_multi_view_with_shared_state() {
        let root = temp_project();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[package.metadata.dampen]\npersistence_app_name = \"fixture-app\"\n",
        )
        .unwrap();
        fs::write(
            root.join("src/shared.rs"),
            r#"
use dampen::UiModel;

#[derive(UiModel, Default)]
pub struct SharedState {
    #[ui_bind]
    pub name: String,
}
"#,
        )
        .unwrap();
        for name in ["window", "settings"] {
            let xml = if name == "window" {
                r#"<dampen version="1.1" encoding="utf-8"><column><text value="{shared.name}" /><button label="Go" on_click="goto_settings" /></column></dampen>"#
            } else {
                r#"<dampen version="1.1" encoding="utf-8"><column><button label="Back" on_click="goto_window" /></column></dampen>"#
            };
            fs::write(root.join(format!("src/ui/{name}.dampen")), xml).unwrap();
            fs::write(
                root.join(format!("src/ui/{name}.rs")),
                r#"
use dampen::UiModel;

#[derive(UiModel, Default)]
pub struct Model {
    #[ui_bind]
    pub local_message: String,
}

fn create_app_state_with_shared(shared: SharedContext<SharedState>) -> AppState<Model> {
    AppState::with_shared(Model::default(), shared)
}

inventory_handlers!();
"#,
            )
            .unwrap();
        }

        let report = generate_project(&root).unwrap();
        assert_eq!(report.views, 2);
        let content = fs::read_to_string(root.join("src/ui_generated.rs")).unwrap();
        assert!(content.contains("pub struct App"));
        assert!(content.contains("CurrentView"));
        check_project(&root).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reads_persistence_metadata() {
        let root = temp_project();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[package.metadata.dampen]\npersistence_app_name = \"my-app\"\n",
        )
        .unwrap();
        let config = resolve_project_config(&root).unwrap();
        assert_eq!(config.persistence_app_name.as_deref(), Some("my-app"));
        assert_eq!(config.output_file, root.join("src/ui_generated.rs"));
        let _ = fs::remove_dir_all(&root);
    }
}
