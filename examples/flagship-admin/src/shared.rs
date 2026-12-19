//! Application-wide shared state, wired manually in `main.rs`
//! (no `#[dampen_app]` macro magic): one `SharedContext` instance is
//! created in `App::init` and cloned into both views.

use dampen::UiModel;

#[derive(Clone, Debug, UiModel)]
pub struct SharedState {
    pub username: String,
    pub theme_name: String,
    pub notifications: i64,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            username: "Guest".to_string(),
            theme_name: "light".to_string(),
            notifications: 0,
        }
    }
}
