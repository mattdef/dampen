//! Dampen Iced - Iced Backend Implementation

pub mod builder;
pub mod canvas;
pub mod convert;
pub mod style_mapping;
pub mod system_theme;
pub mod theme_adapter;

// Re-export system theme subscription for production use
pub use system_theme::watch_system_theme;

/// Standard message type for handler-based applications
#[derive(Clone, Debug, PartialEq)]
pub enum HandlerMessage {
    /// Simple handler with optional payload
    Handler(String, Option<String>),
    /// No-op message
    None,
}

// Re-export builder
pub use builder::DampenWidgetBuilder;
