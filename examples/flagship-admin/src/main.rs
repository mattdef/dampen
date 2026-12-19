//! Flagship example: a manually wired multi-view Dampen application.
//!
//! Deliberately **without** the `#[dampen_app]` macro: view
//! switching, shared-state wiring, theme loading, the built-in
//! `set_theme` action, and hot reload are all written out here so
//! the example doubles as living documentation of the public API
//! surface an integrator actually needs. Interpreted mode only
//! (multi-view + shared-state handlers are not codegen-supported,
//! see `docs/FEATURE_MATRIX.md`).

// Allow cfg warnings emitted by the `#[dampen_ui]` macro expansion.
#![allow(unexpected_cfgs)]

mod shared;
mod ui;

use shared::SharedState;
use std::any::Any;
use std::path::PathBuf;

use dampen::persistence::{WindowSettingsBuilder, WindowState, load_or_default, save_window_state};
use dampen::{
    AppState, DampenWidgetBuilder, FileEvent, HandlerMessage, HandlerRegistry, SharedContext,
    UiBindable, parse, watch_files,
};
use iced::Element;

/// Application name used for window-state persistence
/// (platform config directory; see `dampen::persistence`).
pub const APP_NAME: &str = "flagship-admin";

#[derive(Clone, Debug, PartialEq)]
pub enum CurrentView {
    Dashboard,
    Catalog,
    Settings,
}

#[derive(Clone, Debug)]
pub enum Message {
    SwitchToView(CurrentView),
    Handler(HandlerMessage),
    HotReload(FileEvent),
    Window(iced::window::Id, iced::window::Event),
}

pub struct App {
    dashboard: AppState<ui::dashboard::Model, SharedState>,
    catalog: AppState<ui::catalog::Model, SharedState>,
    settings: AppState<ui::settings::Model, SharedState>,
    current: CurrentView,
    shared: SharedContext<SharedState>,
    persisted_window_state: WindowState,
}

/// What `App::update` should do after applying a window event.
#[derive(Debug, PartialEq)]
pub enum WindowAction {
    None,
    Maximize,
    CloseAndSave,
}

/// Applies a window event to the persisted state (pure, testable
/// without a real window) and reports what the caller must do.
fn apply_window_event(state: &mut WindowState, event: &iced::window::Event) -> WindowAction {
    match event {
        iced::window::Event::Opened { .. } => {
            if state.maximized {
                WindowAction::Maximize
            } else {
                WindowAction::None
            }
        }
        iced::window::Event::Resized(size) => {
            state.width = size.width as u32;
            state.height = size.height as u32;
            WindowAction::None
        }
        iced::window::Event::Moved(position) => {
            state.x = Some(position.x as i32);
            state.y = Some(position.y as i32);
            WindowAction::None
        }
        iced::window::Event::CloseRequested => WindowAction::CloseAndSave,
        _ => WindowAction::None,
    }
}

fn ui_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/ui")
        .join(relative)
}

impl App {
    pub fn init() -> Self {
        let shared = SharedContext::new(SharedState::default());
        let mut dashboard = ui::dashboard::create_app_state_with_shared(shared.clone());
        let mut catalog = ui::catalog::create_app_state_with_shared(shared.clone());
        let mut settings = ui::settings::create_app_state_with_shared(shared.clone());

        let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        if let Ok(Some(theme_context)) = dampen::load_theme_context(&project_dir) {
            dashboard.set_theme_context(theme_context.clone());
            catalog.set_theme_context(theme_context.clone());
            settings.set_theme_context(theme_context);
        }

        Self {
            dashboard,
            catalog,
            settings,
            current: CurrentView::Dashboard,
            shared,
            persisted_window_state: load_or_default(APP_NAME, 900, 650),
        }
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SwitchToView(view) => {
                self.current = view;
                iced::Task::none()
            }
            Message::Handler(handler_message) => self.dispatch(handler_message),
            Message::Window(id, event) => {
                match apply_window_event(&mut self.persisted_window_state, &event) {
                    WindowAction::Maximize => iced::window::maximize(id, true),
                    WindowAction::CloseAndSave => {
                        let _ = save_window_state(APP_NAME, &self.persisted_window_state);
                        iced::window::close(id)
                    }
                    WindowAction::None => iced::Task::none(),
                }
            }
            Message::HotReload(_) => {
                self.reload();
                iced::Task::none()
            }
        }
    }

    fn dispatch(&mut self, message: HandlerMessage) -> iced::Task<Message> {
        let HandlerMessage::Handler(name, value) = message else {
            return iced::Task::none();
        };

        // Built-in theme action (same contract `#[dampen_app]`
        // generates): `set_theme:'dark'` switches every view's
        // theme context and records the choice in shared state.
        if name == "set_theme" {
            let theme_name = value.unwrap_or_default();
            for context in [
                &mut self.dashboard.theme_context,
                &mut self.catalog.theme_context,
                &mut self.settings.theme_context,
            ]
            .into_iter()
            .flatten()
            {
                let _ = context.set_theme(&theme_name);
            }
            self.shared.write().theme_name = theme_name;
            return iced::Task::none();
        }

        match self.current {
            CurrentView::Dashboard => dispatch_on(
                &mut self.dashboard.model,
                &self.dashboard.handler_registry,
                &self.shared,
                &name,
                value,
            ),
            CurrentView::Catalog => dispatch_on(
                &mut self.catalog.model,
                &self.catalog.handler_registry,
                &self.shared,
                &name,
                value,
            ),
            CurrentView::Settings => dispatch_on(
                &mut self.settings.model,
                &self.settings.handler_registry,
                &self.shared,
                &name,
                value,
            ),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        match self.current {
            CurrentView::Dashboard => DampenWidgetBuilder::from_app_state(&self.dashboard)
                .build()
                .map(Message::Handler),
            CurrentView::Catalog => DampenWidgetBuilder::from_app_state(&self.catalog)
                .build()
                .map(Message::Handler),
            CurrentView::Settings => DampenWidgetBuilder::from_app_state(&self.settings)
                .build()
                .map(Message::Handler),
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch([
            watch_files(
                vec![
                    ui_path("dashboard.dampen"),
                    ui_path("catalog.dampen"),
                    ui_path("settings.dampen"),
                    ui_path("theme/theme.dampen"),
                ],
                100,
            )
            .map(Message::HotReload),
            iced::window::events().map(|(id, event)| Message::Window(id, event)),
        ])
    }

    /// Re-reads the `.dampen` files and swaps them in.
    ///
    /// `AppState::hot_reload` only replaces the document, so both
    /// local models and shared state survive a reload. A file that
    /// fails to parse keeps the previous UI instead of crashing.
    fn reload(&mut self) {
        reload_from(&mut self.dashboard, &ui_path("dashboard.dampen"));
        reload_from(&mut self.catalog, &ui_path("catalog.dampen"));
        reload_from(&mut self.settings, &ui_path("settings.dampen"));
    }
}

#[allow(clippy::print_stderr)]
fn reload_from<M: UiBindable, S: UiBindable + Send + Sync + 'static>(
    state: &mut AppState<M, S>,
    path: &std::path::Path,
) {
    match std::fs::read_to_string(path) {
        Ok(xml) => match parse(&xml) {
            Ok(document) => state.hot_reload(document),
            Err(error) => eprintln!(
                "[flagship-admin] keeping previous UI, {} failed to parse: {error}",
                path.display()
            ),
        },
        Err(error) => eprintln!(
            "[flagship-admin] keeping previous UI, cannot read {}: {error}",
            path.display()
        ),
    }
}

/// Routes a handler invocation through the shared-aware dispatch
/// (handles simple, value, command, and shared variants alike) and
/// unwraps any command task the handler produced.
fn dispatch_on<M: UiBindable + 'static>(
    model: &mut M,
    registry: &HandlerRegistry,
    shared: &SharedContext<SharedState>,
    name: &str,
    value: Option<String>,
) -> iced::Task<Message> {
    match registry.dispatch_with_shared(name, model as &mut dyn Any, shared as &dyn Any, value) {
        Some(boxed) => match boxed.downcast::<iced::Task<Message>>() {
            Ok(task) => *task,
            Err(_) => iced::Task::none(),
        },
        None => iced::Task::none(),
    }
}

pub fn main() -> iced::Result {
    iced::application(App::init, App::update, App::view)
        .title("Dampen Flagship Admin")
        .window(
            WindowSettingsBuilder::new(APP_NAME)
                .default_size(900, 650)
                .build(),
        )
        .subscription(App::subscription)
        .run()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn handler(name: &str, value: Option<&str>) -> Message {
        Message::Handler(HandlerMessage::Handler(
            name.to_string(),
            value.map(str::to_string),
        ))
    }

    #[test]
    fn navigation_switches_views() {
        let mut app = App::init();
        assert_eq!(app.current, CurrentView::Dashboard);

        // The goto handlers produce a Task<Message::SwitchToView(..)>
        // for the Iced runtime to execute. Headless, we verify the
        // two halves separately: the handler yields a task, and
        // delivering SwitchToView to update() switches the view.
        let boxed = app
            .dashboard
            .handler_registry
            .dispatch_with_command(
                "goto_settings",
                &mut app.dashboard.model as &mut dyn Any,
                None,
            )
            .expect("goto_settings must produce a command task");
        assert!(boxed.downcast::<iced::Task<Message>>().is_ok());

        let _ = app.update(Message::SwitchToView(CurrentView::Settings));
        assert_eq!(app.current, CurrentView::Settings);

        let _ = app.update(Message::SwitchToView(CurrentView::Dashboard));
        assert_eq!(app.current, CurrentView::Dashboard);
    }

    #[test]
    fn add_entry_flow_updates_model_and_clears_draft() {
        let mut app = App::init();
        let before = app.dashboard.model.entries.len();

        let _ = app.update(handler("draft_changed", Some("  New entry ")));
        let _ = app.update(handler("add_entry", None));

        assert_eq!(app.dashboard.model.entries.len(), before + 1);
        assert_eq!(
            app.dashboard.model.entries.last().unwrap().name,
            "New entry"
        );
        assert!(app.dashboard.model.draft.is_empty());
    }

    #[test]
    fn empty_entry_is_rejected_with_status() {
        let mut app = App::init();
        let before = app.dashboard.model.entries.len();

        let _ = app.update(handler("draft_changed", Some("   ")));
        let _ = app.update(handler("add_entry", None));

        assert_eq!(app.dashboard.model.entries.len(), before);
        assert!(
            app.dashboard
                .model
                .status_text
                .contains("must not be empty")
        );
    }

    #[test]
    fn save_name_writes_shared_state_visible_from_dashboard_model() {
        let mut app = App::init();

        let _ = app.update(Message::SwitchToView(CurrentView::Settings));
        let before = app.shared.version();
        let _ = app.update(handler("name_changed", Some("  Ada  ")));
        let _ = app.update(handler("save_name", None));

        assert_eq!(app.shared.read().username, "Ada");
        assert!(app.settings.model.status_text.contains("Saved for Ada"));
        assert_eq!(app.shared.version(), before + 1);
    }

    #[test]
    fn shared_writes_bump_version_exposed_as_binding() {
        let mut app = App::init();
        let before = app.shared.version();

        let _ = app.update(Message::SwitchToView(CurrentView::Settings));
        let _ = app.update(handler("bump_notifications", None));
        let _ = app.update(handler("bump_notifications", None));

        assert_eq!(app.shared.version(), before + 2);
        // The synthetic `{shared.version}` binding observes the same counter.
        use dampen::UiBindable;
        assert_eq!(
            app.shared.get_field(&["version"]),
            Some(dampen::BindingValue::Integer((before + 2) as i64))
        );
    }

    #[test]
    fn set_theme_switches_both_views_and_shared_state() {
        let mut app = App::init();

        let _ = app.update(handler("set_theme", Some("dark")));

        assert_eq!(
            app.dashboard.theme_context.as_ref().unwrap().active_name(),
            "dark"
        );
        assert_eq!(
            app.settings.theme_context.as_ref().unwrap().active_name(),
            "dark"
        );
        assert_eq!(app.shared.read().theme_name, "dark");
    }

    #[test]
    fn both_views_build() {
        let mut app = App::init();
        for view in [
            CurrentView::Dashboard,
            CurrentView::Catalog,
            CurrentView::Settings,
        ] {
            let _ = app.update(Message::SwitchToView(view));
            let _element = app.view();
        }
    }

    #[test]
    fn catalog_select_product_updates_status() {
        let mut app = App::init();
        let _ = app.update(Message::SwitchToView(CurrentView::Catalog));

        let _ = app.update(handler("select_product", Some("2")));
        assert!(
            app.catalog.model.status_text.contains("USB-C hub"),
            "unexpected status: {}",
            app.catalog.model.status_text
        );

        let _ = app.update(handler("select_product", Some("999")));
        assert!(app.catalog.model.status_text.contains("Unknown product id"));
    }

    #[test]
    fn goto_catalog_handler_produces_switch_task() {
        let mut app = App::init();
        let boxed = app
            .dashboard
            .handler_registry
            .dispatch_with_command(
                "goto_catalog",
                &mut app.dashboard.model as &mut dyn Any,
                None,
            )
            .expect("goto_catalog must produce a command task");
        assert!(boxed.downcast::<iced::Task<Message>>().is_ok());
    }

    #[test]
    fn window_events_update_persisted_state() {
        let mut state = WindowState::with_defaults(900, 650);

        let action = apply_window_event(
            &mut state,
            &iced::window::Event::Resized(iced::Size::new(800.0, 600.0)),
        );
        assert_eq!(action, WindowAction::None);
        assert_eq!((state.width, state.height), (800, 600));

        let action = apply_window_event(
            &mut state,
            &iced::window::Event::Moved(iced::Point::new(10.0, 20.0)),
        );
        assert_eq!(action, WindowAction::None);
        assert_eq!((state.x, state.y), (Some(10), Some(20)));

        assert_eq!(
            apply_window_event(&mut state, &iced::window::Event::CloseRequested),
            WindowAction::CloseAndSave
        );
        assert_eq!(
            apply_window_event(
                &mut state,
                &iced::window::Event::Opened {
                    position: None,
                    size: iced::Size::new(800.0, 600.0),
                },
            ),
            WindowAction::None
        );

        state.maximized = true;
        assert_eq!(
            apply_window_event(
                &mut state,
                &iced::window::Event::Opened {
                    position: None,
                    size: iced::Size::new(800.0, 600.0),
                },
            ),
            WindowAction::Maximize
        );
    }

    #[test]
    fn init_loads_persisted_window_state() {
        let app = App::init();
        assert!(app.persisted_window_state.width > 0);
        assert!(app.persisted_window_state.height > 0);
        assert!(app.persisted_window_state.validate().is_ok());
    }

    #[test]
    fn hot_reload_preserves_local_and_shared_state() {
        let mut app = App::init();
        let _ = app.update(handler("draft_changed", Some("Persisted")));
        let _ = app.update(handler("add_entry", None));
        let before = app.dashboard.model.entries.len();

        app.reload();

        assert_eq!(app.dashboard.model.entries.len(), before);
        assert_eq!(app.shared.read().username, "Guest");
    }
}
