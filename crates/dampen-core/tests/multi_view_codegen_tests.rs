//! Regression tests for multi-view code generation and the rich handler
//! inventory (`MultiViewHandler`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use dampen_core::codegen::inventory::{
    MultiViewHandler, extract_multi_view_handlers_from_file, extract_ui_model_type_from_file,
};
use dampen_core::codegen::{MultiViewView, generate_multi_view_application};
use dampen_core::parse;

fn simple_handler(name: &str) -> MultiViewHandler {
    MultiViewHandler {
        name: name.to_string(),
        value_type: None,
        value_takes_ref: false,
        has_shared: false,
        returns_task: false,
    }
}

fn shared_value_handler(name: &str) -> MultiViewHandler {
    MultiViewHandler {
        name: name.to_string(),
        value_type: Some("String".to_string()),
        value_takes_ref: false,
        has_shared: true,
        returns_task: false,
    }
}

#[test]
fn generates_multiview_app_with_shared_state_and_navigation() {
    let window_doc = parse(
        r#"<dampen version="1.1">
            <column>
                <text value="User: {shared.username}" />
                <button label="Greet" on_click="greet" />
                <button label="Settings" on_click="goto_settings" />
            </column>
        </dampen>"#,
    )
    .unwrap();
    let settings_doc = parse(
        r#"<dampen version="1.1">
            <column>
                <text value="User: {shared.username}" />
                <text_input value="{name}" on_input="rename" />
                <button label="Home" on_click="goto_window" />
                <button label="Dark" on_click="set_theme:'dark'" />
            </column>
        </dampen>"#,
    )
    .unwrap();

    let window_handlers = vec![simple_handler("greet")];
    let settings_handlers = vec![shared_value_handler("rename")];

    let views = vec![
        MultiViewView {
            name: "window",
            document: &window_doc,
            handlers: &window_handlers,
        },
        MultiViewView {
            name: "settings",
            document: &settings_doc,
            handlers: &settings_handlers,
        },
    ];

    let output =
        generate_multi_view_application(&views, Some("SharedState"), None, Some("window")).unwrap();
    let code = output.code;

    // Root app structure
    assert!(code.contains("pub enum CurrentView"));
    assert!(code.contains("pub struct App"));
    assert!(code.contains("pub shared : :: dampen :: SharedContext"));
    assert!(code.contains("SharedState"));
    assert!(code.contains("pub fn init"));
    assert!(code.contains("pub fn update"));
    assert!(code.contains("pub fn view"));
    assert!(code.contains("pub fn theme"));
    assert!(code.contains("pub fn subscription"));

    // Per-view modules
    assert!(code.contains("pub mod window"));
    assert!(code.contains("pub mod settings"));

    // Shared dispatch: handler(model, value, shared) and view read guard
    assert!(code.contains("rename (model , value , shared)"));
    assert!(code.contains("let shared = shared . read ()"));

    // Built-in navigation + set_theme interception at the root
    assert!(code.contains("GotoSettings"));
    assert!(code.contains("GotoWindow"));
    assert!(code.contains("SetTheme"));
    assert!(code.contains("CurrentView :: Settings"));
    assert!(code.contains("CurrentView :: Window"));
}

#[test]
fn unknown_handler_is_an_actionable_error() {
    let doc = parse(
        r#"<dampen version="1.1">
            <column><button label="X" on_click="missing_handler" /></column>
        </dampen>"#,
    )
    .unwrap();
    let views = vec![MultiViewView {
        name: "window",
        document: &doc,
        handlers: &[],
    }];

    let err = generate_multi_view_application(&views, None, None, None)
        .expect_err("unknown handler must be rejected");
    let message = err.to_string();
    assert!(
        message.contains("Unknown handler 'missing_handler'"),
        "{message}"
    );
    assert!(message.contains("inventory_handlers!"), "{message}");
}

#[test]
fn inventory_extracts_shared_and_task_handlers() {
    let dir = std::env::temp_dir();
    let unique = format!(
        "dampen_inventory_test_{}_{}.rs",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let path = dir.join(unique);
    let source = r#"
use dampen::{inventory_handlers, ui_handler};

#[ui_handler]
pub fn simple(model: &mut Model) {}

#[ui_handler]
pub fn with_str(model: &mut Model, value: &str) {}

#[ui_handler]
pub fn with_shared(model: &mut Model, shared: &SharedContext<SharedState>) {}

#[ui_handler]
pub fn with_value_shared(
    model: &mut Model,
    value: String,
    shared: &SharedContext<SharedState>,
) {}

#[ui_handler]
pub fn command(model: &mut Model) -> iced::Task<Message> { todo!() }

inventory_handlers! { simple, with_str, with_shared, with_value_shared, command }
"#;
    std::fs::write(&path, source).unwrap();

    let handlers = extract_multi_view_handlers_from_file(&path);
    let _ = std::fs::remove_file(&path);

    let by_name = |name: &str| {
        handlers
            .iter()
            .find(|h| h.name == name)
            .unwrap_or_else(|| panic!("missing handler {name}"))
            .clone()
    };

    assert_eq!(by_name("simple"), simple_handler("simple"));

    let with_str = by_name("with_str");
    assert_eq!(with_str.value_type.as_deref(), Some("String"));
    assert!(with_str.value_takes_ref);
    assert!(!with_str.has_shared);

    let with_shared = by_name("with_shared");
    assert!(with_shared.value_type.is_none());
    assert!(with_shared.has_shared);

    let both = by_name("with_value_shared");
    assert_eq!(both.value_type.as_deref(), Some("String"));
    assert!(both.has_shared);
    assert!(!both.value_takes_ref);

    let command = by_name("command");
    assert!(command.returns_task);
}

#[test]
fn inventory_detects_shared_state_type() {
    let dir = std::env::temp_dir();
    let unique = format!(
        "dampen_shared_test_{}_{}.rs",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let path = dir.join(unique);
    std::fs::write(
        &path,
        r#"
use dampen::UiModel;

#[derive(Clone, Debug, UiModel)]
pub struct SharedState {
    pub username: String,
}
"#,
    )
    .unwrap();

    let ty = extract_ui_model_type_from_file(&path);
    let _ = std::fs::remove_file(&path);

    assert_eq!(ty.as_deref(), Some("SharedState"));
}
