use ::dampen::AppState;
use dampen::{UiModel, dampen_ui, inventory_handlers, ui_handler};
use serde::{Deserialize, Serialize};

#[dampen_ui("color_picker.dampen")]
mod _app {}

#[derive(Default, UiModel, Serialize, Deserialize, Clone, Debug)]
pub struct Model {
    pub color1: String,
    pub color2: String,
    pub color3: String,
    pub color4: String,
    pub show_picker1: bool,
    pub show_picker2: bool,
    pub show_picker3: bool,
    pub show_picker4: bool,
}

#[ui_handler]
pub fn toggle_picker1(model: &mut Model) {
    model.show_picker1 = !model.show_picker1;
}

#[ui_handler]
pub fn toggle_picker2(model: &mut Model) {
    model.show_picker2 = !model.show_picker2;
}

#[ui_handler]
pub fn toggle_picker3(model: &mut Model) {
    model.show_picker3 = !model.show_picker3;
}

#[ui_handler]
pub fn toggle_picker4(model: &mut Model) {
    model.show_picker4 = !model.show_picker4;
}

#[ui_handler]
pub fn handle_color1_selected(model: &mut Model, color: &str) {
    model.color1 = color.to_string();
    model.show_picker1 = false;
}

#[ui_handler]
pub fn handle_color2_selected(model: &mut Model, color: &str) {
    model.color2 = color.to_string();
    model.show_picker2 = false;
}

#[ui_handler]
pub fn handle_color3_selected(model: &mut Model, color: &str) {
    model.color3 = color.to_string();
    model.show_picker3 = false;
}

#[ui_handler]
pub fn handle_color3_change(model: &mut Model, color: &str) {
    model.color3 = color.to_string();
}

#[ui_handler]
pub fn handle_color4_selected(model: &mut Model, color: &str) {
    model.color4 = color.to_string();
    model.show_picker4 = false;
}

#[ui_handler]
pub fn close_picker1(model: &mut Model) {
    model.show_picker1 = false;
}

#[ui_handler]
pub fn close_picker2(model: &mut Model) {
    model.show_picker2 = false;
}

#[ui_handler]
pub fn close_picker3(model: &mut Model) {
    model.show_picker3 = false;
}

inventory_handlers! {
    toggle_picker1,
    toggle_picker2,
    toggle_picker3,
    toggle_picker4,
    handle_color1_selected,
    handle_color2_selected,
    handle_color3_selected,
    handle_color3_change,
    handle_color4_selected,
    close_picker1,
    close_picker2,
    close_picker3
}

pub fn create_app_state() -> AppState<Model> {
    let document = _app::document();
    let handler_registry = create_handler_registry();
    let model = Model {
        color1: "#3498db".to_string(),
        color2: "#e74c3cff".to_string(),
        color3: "#2ecc71".to_string(),
        color4: "#4169e1".to_string(),
        ..Model::default()
    };
    AppState::with_all(document, model, handler_registry)
}
