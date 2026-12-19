//! Catalog view: a `data_table` over the product list, with a
//! per-row Select action (template column) that reports the choice
//! in `status_text`. Row-click events are not supported by the
//! data-table widget in either backend; the template button is the
//! supported interaction (see `docs/FEATURE_MATRIX.md`).

use crate::shared::SharedState;
use crate::{CurrentView, Message};
use dampen::{
    AppState, BindingValue, HandlerRegistry, SharedContext, ToBindingValue, UiModel, dampen_ui,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[dampen_ui("catalog.dampen")]
mod _catalog {}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub price: String,
}

impl ToBindingValue for Product {
    fn to_binding_value(&self) -> BindingValue {
        let mut map = HashMap::new();
        map.insert("id".to_string(), BindingValue::Integer(i64::from(self.id)));
        map.insert("name".to_string(), BindingValue::String(self.name.clone()));
        map.insert(
            "price".to_string(),
            BindingValue::String(self.price.clone()),
        );
        BindingValue::Object(map)
    }
}

#[derive(Clone, Debug, Default, UiModel, Serialize, Deserialize)]
pub struct Model {
    pub products: Vec<Product>,
    pub status_text: String,
}

/// Name of the product with `id`, if present.
pub fn product_name(products: &[Product], id: u32) -> Option<&str> {
    products
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.name.as_str())
}

pub fn create_app_state_with_shared(
    shared: SharedContext<SharedState>,
) -> AppState<Model, SharedState> {
    let document = _catalog::document();
    let handlers = create_handler_registry();
    let model = Model {
        products: vec![
            Product {
                id: 1,
                name: "Mechanical keyboard".to_string(),
                price: "$89.00".to_string(),
            },
            Product {
                id: 2,
                name: "USB-C hub".to_string(),
                price: "$45.00".to_string(),
            },
            Product {
                id: 3,
                name: "27\" 4K monitor".to_string(),
                price: "$329.00".to_string(),
            },
            Product {
                id: 4,
                name: "Desk lamp".to_string(),
                price: "$29.00".to_string(),
            },
        ],
        status_text: "Nothing selected.".to_string(),
    };
    AppState::with_shared(document, model, handlers, shared)
}

pub fn create_handler_registry() -> HandlerRegistry {
    use std::any::Any;

    let registry = HandlerRegistry::new();

    registry.register_with_value(
        "select_product",
        |model: &mut dyn Any, value: Box<dyn Any>| {
            if let (Some(m), Ok(id_str)) =
                (model.downcast_mut::<Model>(), value.downcast::<String>())
            {
                let message = id_str
                    .parse::<u32>()
                    .ok()
                    .and_then(|id| product_name(&m.products, id).map(str::to_string));
                m.status_text = match message {
                    Some(name) => format!("Selected: {name}"),
                    None => format!("Unknown product id: {id_str}"),
                };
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

    fn sample() -> Vec<Product> {
        vec![
            Product {
                id: 1,
                name: "Keyboard".to_string(),
                price: "$89.00".to_string(),
            },
            Product {
                id: 2,
                name: "Hub".to_string(),
                price: "$45.00".to_string(),
            },
        ]
    }

    #[test]
    fn product_name_finds_and_misses() {
        let products = sample();
        assert_eq!(product_name(&products, 2), Some("Hub"));
        assert_eq!(product_name(&products, 99), None);
    }
}
