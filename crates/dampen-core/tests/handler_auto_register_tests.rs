//! Tests for `#[ui_handler]` auto-registration and `inventory_handlers!`
//! generated `create_handler_registry()`.
//!
//! Covers every canonical handler form:
//! simple, value (`String` / `&str`), shared, value+shared, command,
//! command+shared. Also checks that shared writes bump the
//! `SharedContext` version automatically.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use dampen_core::SharedContext;

/// Shared state type used by the shared handler tests.
pub struct Shared {
    pub name: String,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            name: "Guest".to_string(),
        }
    }
}

impl dampen_core::UiBindable for Shared {
    fn get_field(&self, path: &[&str]) -> Option<dampen_core::BindingValue> {
        match path {
            ["name"] => Some(dampen_core::BindingValue::String(self.name.clone())),
            _ => None,
        }
    }

    fn available_fields() -> Vec<String> {
        vec!["name".to_string()]
    }
}

mod handlers {
    use super::Shared;
    use dampen_core::SharedContext;
    use dampen_macros::{inventory_handlers, ui_handler};

    /// Stand-in for `iced::Task<Message>` in these dependency-light tests:
    /// the macro only requires the return type's last segment to be `Task`.
    pub struct Task<T>(pub T);

    #[derive(Default)]
    pub struct Model {
        pub text: String,
        pub calls: i32,
    }

    #[ui_handler]
    pub fn simple(model: &mut Model) {
        model.calls += 1;
    }

    #[ui_handler]
    pub fn with_string(model: &mut Model, value: String) {
        model.text = value;
    }

    #[ui_handler]
    pub fn with_str(model: &mut Model, value: &str) {
        model.text = value.to_string();
    }

    #[ui_handler]
    pub fn with_shared(model: &mut Model, shared: &SharedContext<Shared>) {
        model.text = shared.read().name.clone();
    }

    #[ui_handler]
    pub fn with_value_shared(model: &mut Model, value: String, shared: &SharedContext<Shared>) {
        shared.write().name = value.clone();
        model.text = value;
    }

    #[ui_handler]
    pub fn with_command(model: &mut Model) -> Task<String> {
        model.calls += 10;
        Task("command".to_string())
    }

    #[ui_handler]
    pub fn with_command_shared(model: &mut Model, shared: &SharedContext<Shared>) -> Task<String> {
        model.calls += 100;
        Task(shared.read().name.clone())
    }

    inventory_handlers! {
        simple,
        with_string,
        with_str,
        with_shared,
        with_value_shared,
        with_command,
        with_command_shared
    }
}

use std::any::Any;

#[test]
fn all_canonical_forms_are_auto_registered() {
    let registry = handlers::create_handler_registry();
    for name in [
        "simple",
        "with_string",
        "with_str",
        "with_shared",
        "with_value_shared",
        "with_command",
        "with_command_shared",
    ] {
        assert!(registry.contains(name), "{name} should be registered");
    }
}

#[test]
fn simple_value_and_str_handlers_run() {
    let registry = handlers::create_handler_registry();
    let mut model = handlers::Model::default();
    let shared = SharedContext::new(Shared::default());

    registry.dispatch("simple", &mut model as &mut dyn Any, None);
    assert_eq!(model.calls, 1);

    registry.dispatch(
        "with_string",
        &mut model as &mut dyn Any,
        Some("hello".to_string()),
    );
    assert_eq!(model.text, "hello");

    registry.dispatch(
        "with_str",
        &mut model as &mut dyn Any,
        Some("world".to_string()),
    );
    assert_eq!(model.text, "world");

    // Shared-agnostic dispatch does not touch shared handlers.
    registry.dispatch_with_shared(
        "with_shared",
        &mut model as &mut dyn Any,
        &shared as &dyn Any,
        None,
    );
    assert_eq!(model.text, "Guest");
}

#[test]
fn shared_value_shared_and_shared_command_forms_run() {
    let registry = handlers::create_handler_registry();
    let mut model = handlers::Model::default();
    let shared = SharedContext::new(Shared::default());
    assert_eq!(shared.version(), 0);

    registry.dispatch_with_shared(
        "with_value_shared",
        &mut model as &mut dyn Any,
        &shared as &dyn Any,
        Some("Alice".to_string()),
    );
    assert_eq!(shared.read().name, "Alice");
    assert_eq!(model.text, "Alice");
    // The shared write guard bumps the version on drop.
    assert_eq!(shared.version(), 1);

    registry.dispatch_with_shared(
        "with_shared",
        &mut model as &mut dyn Any,
        &shared as &dyn Any,
        None,
    );
    assert_eq!(model.text, "Alice");

    let boxed = registry
        .dispatch_with_shared(
            "with_command_shared",
            &mut model as &mut dyn Any,
            &shared as &dyn Any,
            None,
        )
        .expect("command handler must return a boxed task");
    let task = boxed
        .downcast::<handlers::Task<String>>()
        .expect("task downcast");
    assert_eq!(task.0, "Alice");
    assert_eq!(model.calls, 100);
}

#[test]
fn command_handler_returns_boxed_task() {
    let registry = handlers::create_handler_registry();
    let mut model = handlers::Model::default();

    let boxed = registry
        .dispatch_with_command("with_command", &mut model as &mut dyn Any, None)
        .expect("command handler must return a boxed task");
    let task = boxed
        .downcast::<handlers::Task<String>>()
        .expect("task downcast");
    assert_eq!(task.0, "command");
    assert_eq!(model.calls, 10);
}
