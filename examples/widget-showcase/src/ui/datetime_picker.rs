use ::dampen::AppState;
use dampen::{UiModel, dampen_ui, inventory_handlers, ui_handler};
use serde::{Deserialize, Serialize};

#[dampen_ui("datetime_picker.dampen")]
mod _app {}

#[derive(Default, UiModel, Serialize, Deserialize, Clone, Debug)]
pub struct Model {
    pub selected_date: String,
    pub selected_time: String,
    pub show_date_picker: bool,
    pub show_time_picker: bool,
}

#[ui_handler]
pub fn toggle_date_picker(model: &mut Model) {
    model.show_date_picker = !model.show_date_picker;
}

#[ui_handler]
pub fn toggle_time_picker(model: &mut Model) {
    model.show_time_picker = !model.show_time_picker;
}

#[ui_handler]
pub fn handle_date_selected(model: &mut Model, date: &str) {
    model.selected_date = date.to_string();
    model.show_date_picker = false;
}

#[ui_handler]
pub fn handle_time_selected(model: &mut Model, time: &str) {
    model.selected_time = time.to_string();
    model.show_time_picker = false;
}

#[ui_handler]
pub fn close_date_picker(model: &mut Model) {
    model.show_date_picker = false;
}

#[ui_handler]
pub fn close_time_picker(model: &mut Model) {
    model.show_time_picker = false;
}

inventory_handlers! {
    toggle_date_picker,
    toggle_time_picker,
    handle_date_selected,
    handle_time_selected,
    close_date_picker,
    close_time_picker
}

pub fn create_app_state() -> AppState<Model> {
    let document = _app::document();
    let handler_registry = create_handler_registry();
    let model = Model {
        selected_date: "2026-01-25".to_string(),
        selected_time: "12:00:00".to_string(),
        ..Model::default()
    };
    AppState::with_all(document, model, handler_registry)
}
