//! Dashboard view: entry list with add/filter/toggle/delete.
//!
//! The pure helpers (`add_entry`, `visible_entries`) are deliberately
//! separated from handler registration so they can be unit-tested
//! without the Iced runtime.

use crate::shared::SharedState;
use crate::{CurrentView, Message};
use dampen::{
    AppState, BindingValue, HandlerRegistry, SharedContext, ToBindingValue, UiModel, dampen_ui,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[dampen_ui("dashboard.dampen")]
mod _dashboard {}

/// One list entry shown in the dashboard.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: u32,
    pub name: String,
    pub done: bool,
}

impl ToBindingValue for Entry {
    fn to_binding_value(&self) -> BindingValue {
        let mut map = HashMap::new();
        map.insert("id".to_string(), BindingValue::String(self.id.to_string()));
        map.insert("name".to_string(), BindingValue::String(self.name.clone()));
        map.insert("done".to_string(), BindingValue::Bool(self.done));
        BindingValue::Object(map)
    }
}

#[derive(Clone, Debug, Default, UiModel, Serialize, Deserialize)]
pub struct Model {
    /// Current text in the "new entry" input.
    pub draft: String,
    /// Current filter text (case-insensitive substring match).
    pub query: String,
    /// Last action result / validation message shown in the UI.
    pub status_text: String,
    /// Entries matching `query` (recomputed by `refresh`).
    pub visible: Vec<Entry>,
    #[ui_skip]
    pub entries: Vec<Entry>,
    #[ui_skip]
    pub next_id: u32,
}

/// Adds an entry with a trimmed `raw_name`.
///
/// Returns `Err(message)` when the name is empty after trimming;
/// the caller shows the message instead of mutating state.
pub fn add_entry(
    entries: &mut Vec<Entry>,
    next_id: &mut u32,
    raw_name: &str,
) -> Result<(), String> {
    let name = raw_name.trim();
    if name.is_empty() {
        return Err("Entry name must not be empty.".to_string());
    }
    let id = *next_id;
    *next_id += 1;
    entries.push(Entry {
        id,
        name: name.to_string(),
        done: false,
    });
    Ok(())
}

/// Entries whose name contains `query` (case-insensitive; empty query = all).
pub fn visible_entries(entries: &[Entry], query: &str) -> Vec<Entry> {
    let needle = query.trim().to_lowercase();
    entries
        .iter()
        .filter(|e| needle.is_empty() || e.name.to_lowercase().contains(&needle))
        .cloned()
        .collect()
}

fn refresh(model: &mut Model) {
    model.visible = visible_entries(&model.entries, &model.query);
}

pub fn create_app_state_with_shared(
    shared: SharedContext<SharedState>,
) -> AppState<Model, SharedState> {
    let document = _dashboard::document();
    let handlers = create_handler_registry();
    let mut model = Model {
        status_text: "Ready.".to_string(),
        entries: vec![
            Entry {
                id: 1,
                name: "Write release notes".to_string(),
                done: false,
            },
            Entry {
                id: 2,
                name: "Review pull requests".to_string(),
                done: true,
            },
        ],
        next_id: 3,
        ..Model::default()
    };
    refresh(&mut model);
    AppState::with_shared(document, model, handlers, shared)
}

pub fn create_handler_registry() -> HandlerRegistry {
    use std::any::Any;

    let registry = HandlerRegistry::new();

    registry.register_with_value(
        "draft_changed",
        |model: &mut dyn Any, value: Box<dyn Any>| {
            if let (Some(m), Ok(value)) =
                (model.downcast_mut::<Model>(), value.downcast::<String>())
            {
                m.draft = *value;
            }
        },
    );

    registry.register_with_value(
        "query_changed",
        |model: &mut dyn Any, value: Box<dyn Any>| {
            if let (Some(m), Ok(value)) =
                (model.downcast_mut::<Model>(), value.downcast::<String>())
            {
                m.query = *value;
                refresh(m);
            }
        },
    );

    registry.register_simple("add_entry", |model: &mut dyn Any| {
        if let Some(m) = model.downcast_mut::<Model>() {
            let draft = m.draft.clone();
            match add_entry(&mut m.entries, &mut m.next_id, &draft) {
                Ok(()) => {
                    m.draft.clear();
                    m.status_text = "Entry added.".to_string();
                }
                Err(msg) => m.status_text = msg,
            }
            refresh(m);
        }
    });

    registry.register_with_value(
        "toggle_entry",
        |model: &mut dyn Any, value: Box<dyn Any>| {
            if let (Some(m), Ok(id_str)) =
                (model.downcast_mut::<Model>(), value.downcast::<String>())
                && let Ok(id) = id_str.parse::<u32>()
                && let Some(entry) = m.entries.iter_mut().find(|e| e.id == id)
            {
                entry.done = !entry.done;
                refresh(m);
            }
        },
    );

    registry.register_with_value(
        "delete_entry",
        |model: &mut dyn Any, value: Box<dyn Any>| {
            if let (Some(m), Ok(id_str)) =
                (model.downcast_mut::<Model>(), value.downcast::<String>())
                && let Ok(id) = id_str.parse::<u32>()
            {
                m.entries.retain(|e| e.id != id);
                m.status_text = "Entry deleted.".to_string();
                refresh(m);
            }
        },
    );

    registry.register_simple("clear_done", |model: &mut dyn Any| {
        if let Some(m) = model.downcast_mut::<Model>() {
            m.entries.retain(|e| !e.done);
            m.status_text = "Completed entries cleared.".to_string();
            refresh(m);
        }
    });

    registry.register_with_command("goto_catalog", |_model: &mut dyn Any| {
        Box::new(iced::Task::done(Message::SwitchToView(
            CurrentView::Catalog,
        )))
    });

    registry.register_with_command("goto_settings", |_model: &mut dyn Any| {
        Box::new(iced::Task::done(Message::SwitchToView(
            CurrentView::Settings,
        )))
    });

    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_entry_trims_and_rejects_empty() {
        let mut entries = Vec::new();
        let mut next_id = 1;
        assert!(add_entry(&mut entries, &mut next_id, "  hello  ").is_ok());
        assert_eq!(entries[0].name, "hello");
        assert_eq!(entries[0].id, 1);
        assert!(add_entry(&mut entries, &mut next_id, "   ").is_err());
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn visible_entries_filters_case_insensitively() {
        let entries = vec![
            Entry {
                id: 1,
                name: "Alpha".to_string(),
                done: false,
            },
            Entry {
                id: 2,
                name: "beta".to_string(),
                done: false,
            },
        ];
        assert_eq!(visible_entries(&entries, "").len(), 2);
        assert_eq!(visible_entries(&entries, "ALP").len(), 1);
        assert_eq!(visible_entries(&entries, "zzz").len(), 0);
    }
}
