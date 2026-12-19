//! Main window view - displays shared state

use crate::shared::SharedState;
use ::dampen::{AppState, SharedContext};
use dampen::{UiModel, dampen_ui, inventory_handlers, ui_handler};
use serde::{Deserialize, Serialize};

#[dampen_ui("window.dampen")]
mod _window {}

#[derive(Default, UiModel, Serialize, Deserialize, Clone, Debug)]
pub struct Model {
    /// Local message (view-specific)
    pub local_message: String,
}

/// Update the view-local message (simple handler).
#[ui_handler]
pub fn update_local(model: &mut Model) {
    model.local_message = "Local state updated!".to_string();
}

/// Read shared state from this view (shared handler).
#[ui_handler]
pub fn read_theme(model: &mut Model, shared: &SharedContext<SharedState>) {
    let guard = shared.read();
    model.local_message = format!("Current theme: {} (user: {})", guard.theme, guard.username);
}

// Auto-registers every #[ui_handler] function above: this generates
// `create_handler_registry()` (no manual downcasting needed).
inventory_handlers! {
    update_local,
    read_theme
}

/// Create AppState WITH shared context (called by #[dampen_app]).
pub fn create_app_state_with_shared(
    shared: SharedContext<SharedState>,
) -> AppState<Model, SharedState> {
    let document = _window::document();
    let handlers = create_handler_registry();
    let model = Model::default();
    AppState::with_shared(document, model, handlers, shared)
}

/// Create AppState WITHOUT shared context (backward compatibility).
#[allow(dead_code)] // Not used when shared_model is enabled
pub fn create_app_state() -> AppState<Model> {
    let document = _window::document();
    let handlers = create_handler_registry();
    AppState::with_handlers(document, handlers)
}
