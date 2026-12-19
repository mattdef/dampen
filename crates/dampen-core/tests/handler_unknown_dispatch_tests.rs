//! Dispatching to an unregistered handler must be visible (stderr
//! report in `HandlerRegistry`), never a silent no-op, and must not
//! panic. The stderr text itself is covered by code inspection; here
//! we pin the no-panic / `None` return contract.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use dampen_core::handler::{CanvasEvent, CanvasEventKind, HandlerRegistry};

struct DummyModel {
    #[allow(dead_code)]
    count: i32,
}

#[test]
fn dispatch_unknown_handler_does_not_panic() {
    let registry = HandlerRegistry::new();
    let mut model = DummyModel { count: 0 };
    let model_any = &mut model as &mut dyn std::any::Any;

    registry.dispatch("does_not_exist", model_any, None);

    let out = registry.dispatch_with_command("does_not_exist", model_any, None);
    assert!(out.is_none());

    let shared = 0i32;
    let shared_any = &shared as &dyn std::any::Any;
    let out = registry.dispatch_with_shared("does_not_exist", model_any, shared_any, None);
    assert!(out.is_none());

    let event = CanvasEvent {
        kind: CanvasEventKind::Click,
        x: 0.0,
        y: 0.0,
        delta_x: None,
        delta_y: None,
    };
    registry.dispatch_canvas_event("does_not_exist", model_any, event);
}

#[test]
fn dispatch_known_handler_still_runs() {
    let registry = HandlerRegistry::new();
    registry.register_simple("exists", |model: &mut dyn std::any::Any| {
        if let Some(m) = model.downcast_mut::<DummyModel>() {
            m.count += 1;
        }
    });

    let mut model = DummyModel { count: 41 };
    registry.dispatch("exists", &mut model as &mut dyn std::any::Any, None);
    assert_eq!(model.count, 42);
}
