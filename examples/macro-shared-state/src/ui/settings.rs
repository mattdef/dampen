//! Settings view - modifies shared state

use crate::shared::SharedState;
use ::dampen::{AppState, SharedContext};
use dampen::{UiModel, dampen_ui, inventory_handlers, ui_handler};
use serde::{Deserialize, Serialize};

#[dampen_ui("settings.dampen")]
mod _settings {}

#[derive(Default, UiModel, Serialize, Deserialize, Clone, Debug)]
pub struct Model {}

/// Change the shared theme name.
#[ui_handler]
pub fn change_theme(_model: &mut Model, value: String, shared: &SharedContext<SharedState>) {
    shared.write().theme = value;
}

/// Change the shared username.
#[ui_handler]
pub fn change_username(_model: &mut Model, value: String, shared: &SharedContext<SharedState>) {
    shared.write().username = value;
}

/// Increment the shared notification counter.
#[ui_handler]
pub fn increment_notifications(_model: &mut Model, shared: &SharedContext<SharedState>) {
    shared.write().notification_count += 1;
}

// Auto-registers the shared handlers above (writes bump the shared
// version automatically, views re-render on every Iced update).
inventory_handlers! {
    change_theme,
    change_username,
    increment_notifications
}

/// Create AppState WITH shared context (called by #[dampen_app]).
pub fn create_app_state_with_shared(
    shared: SharedContext<SharedState>,
) -> AppState<Model, SharedState> {
    let document = _settings::document();
    let handlers = create_handler_registry();
    let model = Model::default();
    AppState::with_shared(document, model, handlers, shared)
}

/// Create AppState WITHOUT shared context (backward compatibility).
#[allow(dead_code)] // Not used when shared_model is enabled
pub fn create_app_state() -> AppState<Model> {
    let document = _settings::document();
    let handlers = create_handler_registry();
    AppState::with_handlers(document, handlers)
}
