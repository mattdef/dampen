//! Settings view: display name (saved into shared state), theme
//! switching (handled in `main.rs` as the built-in `set_theme`
//! action), and a notification counter in shared state.

use crate::shared::SharedState;
use crate::{CurrentView, Message};
use dampen::{AppState, HandlerRegistry, SharedContext, UiModel, dampen_ui};
use serde::{Deserialize, Serialize};

#[dampen_ui("settings.dampen")]
mod _settings {}

#[derive(Clone, Debug, Default, UiModel, Serialize, Deserialize)]
pub struct Model {
    /// Current text in the display-name input.
    pub display_name: String,
    /// Last save result shown in the UI.
    pub status_text: String,
    /// Bumped whenever shared state changes, to force a re-render.
    #[ui_skip]
    pub refresh_trigger: usize,
}

/// Validates and normalizes a display name.
pub fn validated_name(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.len() < 2 {
        return Err("Display name must be at least 2 characters.".to_string());
    }
    Ok(name.to_string())
}

pub fn create_app_state_with_shared(
    shared: SharedContext<SharedState>,
) -> AppState<Model, SharedState> {
    let document = _settings::document();
    let handlers = create_handler_registry();
    let model = Model {
        status_text: "Not saved yet.".to_string(),
        ..Model::default()
    };
    AppState::with_shared(document, model, handlers, shared)
}

pub fn create_handler_registry() -> HandlerRegistry {
    use std::any::Any;

    let registry = HandlerRegistry::new();

    registry.register_with_value(
        "name_changed",
        |model: &mut dyn Any, value: Box<dyn Any>| {
            if let (Some(m), Ok(value)) =
                (model.downcast_mut::<Model>(), value.downcast::<String>())
            {
                m.display_name = *value;
            }
        },
    );

    registry.register_with_value_and_shared(
        "save_name",
        |model: &mut dyn Any, _value: Box<dyn Any>, shared: &dyn Any| {
            if let (Some(m), Some(s)) = (
                model.downcast_mut::<Model>(),
                shared.downcast_ref::<SharedContext<SharedState>>(),
            ) {
                match validated_name(&m.display_name) {
                    Ok(name) => {
                        s.write().username = name.clone();
                        m.status_text = format!("Saved for {name}.");
                    }
                    Err(msg) => m.status_text = msg,
                }
                m.refresh_trigger += 1;
            }
        },
    );

    registry.register_with_shared(
        "bump_notifications",
        |model: &mut dyn Any, shared: &dyn Any| {
            if let (Some(m), Some(s)) = (
                model.downcast_mut::<Model>(),
                shared.downcast_ref::<SharedContext<SharedState>>(),
            ) {
                s.write().notifications += 1;
                m.refresh_trigger += 1;
            }
        },
    );

    registry.register_with_command("goto_dashboard", |_model: &mut dyn Any| {
        Box::new(iced::Task::done(Message::SwitchToView(
            CurrentView::Dashboard,
        )))
    });

    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validated_name_trims_and_enforces_length() {
        assert_eq!(validated_name("  Ada ").unwrap(), "Ada");
        assert!(validated_name("").is_err());
        assert!(validated_name(" x").is_err());
        assert!(validated_name("ab").is_ok());
    }
}
