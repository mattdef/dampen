//! Macro-based Shared State Example
//!
//! Demonstrates using the `shared_model` attribute with #[dampen_app]
//! to automatically manage shared state across multiple views.
//!
//! Compare with manual setup to see how much boilerplate is eliminated!
//!
//! **Note:** This example currently only supports interpreted mode (default).
//! Codegen mode is not supported for handlers with SharedContext parameters.

// Allow cfg warnings from dampen_ui macro (internal feature checks)
#![allow(unexpected_cfgs)]
mod shared;

// Ensure codegen and interpreted are mutually exclusive
#[cfg(all(feature = "codegen", feature = "interpreted"))]
compile_error!(
    "Features 'codegen' and 'interpreted' are mutually exclusive. Use --no-default-features with --features codegen for production builds."
);

// ============================================================================
// INTERPRETED MODE (development with hot-reload)
// ============================================================================
#[cfg(feature = "interpreted")]
mod ui;

#[cfg(feature = "interpreted")]
use ::dampen::HandlerMessage;
#[cfg(feature = "interpreted")]
use dampen::dampen_app;

#[cfg(all(feature = "interpreted", debug_assertions))]
use ::dampen::FileEvent;

/// Application messages (interpreted mode)
#[cfg(feature = "interpreted")]
#[derive(Clone, Debug)]
enum Message {
    /// Handler invocation from UI widgets
    Handler(HandlerMessage),
    /// Hot-reload event (development mode only)
    #[cfg(debug_assertions)]
    HotReload(FileEvent),
    /// Dismiss error overlay
    #[cfg(debug_assertions)]
    DismissError,
    /// System theme change
    SystemThemeChanged(String),
    // Window persistence:
    Window(iced::window::Id, iced::window::Event),
}

/// Main application structure with auto-generated view management (interpreted mode)
#[cfg(feature = "interpreted")]
#[dampen_app(
    ui_dir = "src/ui",
    message_type = "Message",
    handler_variant = "Handler",
    hot_reload_variant = "HotReload",
    dismiss_error_variant = "DismissError",
    system_theme_variant = "SystemThemeChanged",
    exclude = ["theme/*"],
    default_view = "window",
    persistence = true,
    app_name = "macro-shared-state",
    shared_model = "SharedState"  // ← The magic happens here!
)]
struct MacroSharedStateApp;

#[cfg(feature = "interpreted")]
pub fn main() -> iced::Result {
    #[cfg(debug_assertions)]
    println!("🔥 Hot-reload enabled! Edit src/ui/*.dampen files to see live updates.");

    #[cfg(not(debug_assertions))]
    println!("🚀 Running in interpreted release mode.");

    iced::application(
        MacroSharedStateApp::init,
        MacroSharedStateApp::update,
        MacroSharedStateApp::view,
    )
    .window_size(iced::Size::new(500.0, 600.0))
    .centered()
    .theme(MacroSharedStateApp::theme)
    .title("Dampen Hello World!")
    .subscription(MacroSharedStateApp::subscription)
    .run()
}

// ============================================================================
// TESTS (headless: drive the generated App::update directly)
// ============================================================================
#[cfg(all(test, feature = "interpreted"))]
mod tests {
    use super::*;

    fn handler(name: &str, value: Option<&str>) -> Message {
        Message::Handler(HandlerMessage::Handler(
            name.to_string(),
            value.map(str::to_string),
        ))
    }

    #[test]
    fn shared_state_flows_from_settings_to_window() {
        let (mut app, _) = MacroSharedStateApp::init();
        assert_eq!(app.shared.read().username, "Guest");
        let before = app.shared.version();

        // Write from the settings view (auto-registered shared handler).
        app.current_view = CurrentView::Settings;
        let _ = app.update(handler("change_username", Some("Alice")));
        assert_eq!(app.shared.read().username, "Alice");
        assert_eq!(app.shared.version(), before + 1);

        // Read from the window view: sees the value written by settings.
        app.current_view = CurrentView::Window;
        let _ = app.update(handler("read_theme", None));
        assert!(
            app.window_state.model.local_message.contains("Alice"),
            "window should read shared username, got: {}",
            app.window_state.model.local_message
        );
    }

    #[test]
    fn theme_and_notifications_persist_across_views() {
        let (mut app, _) = MacroSharedStateApp::init();
        app.current_view = CurrentView::Settings;
        let _ = app.update(handler("change_theme", Some("Dark")));
        let _ = app.update(handler("increment_notifications", None));
        let _ = app.update(handler("increment_notifications", None));

        app.current_view = CurrentView::Window;
        let _ = app.update(handler("read_theme", None));
        assert!(app.window_state.model.local_message.contains("Dark"));
        assert_eq!(app.shared.read().theme, "Dark");
        assert_eq!(app.shared.read().notification_count, 2);
    }

    #[test]
    fn builtin_navigation_switches_views_without_handlers() {
        let (mut app, _) = MacroSharedStateApp::init();
        assert_eq!(app.current_view, CurrentView::Window);

        let _ = app.update(handler("goto_settings", None));
        assert_eq!(app.current_view, CurrentView::Settings);

        let _ = app.update(handler("switch_to_window", None));
        assert_eq!(app.current_view, CurrentView::Window);
    }

    #[test]
    fn views_build() {
        let (mut app, _) = MacroSharedStateApp::init();
        {
            let _element = app.view();
        }
        app.current_view = CurrentView::Settings;
        let _element = app.view();
    }
}

// ============================================================================
// CODEGEN MODE (production builds with pre-generated code)
// ============================================================================
#[cfg(all(feature = "codegen", not(feature = "interpreted")))]
mod ui;

// Include the generated code (contains Message enum, update/view functions, etc.)
#[cfg(all(feature = "codegen", not(feature = "interpreted")))]
include!(concat!(env!("OUT_DIR"), "/ui_generated.rs"));

#[cfg(all(feature = "codegen", not(feature = "interpreted")))]
pub fn main() -> iced::Result {
    println!("🚀 Running in codegen mode (production)");

    iced::application(window::new_model, window::update_model, window::view_model)
        .window_size(iced::Size::new(500.0, 600.0))
        .centered()
        .theme(window::theme)
        .title("Dampen Hello World!")
        .subscription(|_model| window::subscription_model())
        .run()
}
