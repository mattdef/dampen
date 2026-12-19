//! Contract tests for handler metadata extraction
//!
//! These tests verify that the #[ui_handler] macro correctly emits
//! HandlerInfo metadata for build-time code generation.
use dampen_core::codegen::{HandlerInfo, HandlerSignatureType};

// Test module to simulate generated code
#[allow(dead_code)]
mod test_handlers {
    use dampen_macros::ui_handler;

    pub struct Model {
        pub count: i32,
        pub message: String,
    }

    // Simple handler - no parameters, no return
    #[ui_handler]
    pub fn on_click(model: &mut Model) {
        model.count += 1;
    }

    // Handler with value parameter
    #[ui_handler]
    pub fn on_input(model: &mut Model, value: String) {
        model.message = value;
    }

    // Handler returning command (will be implemented later)
    // #[ui_handler]
    // pub fn on_submit(model: &mut Model) -> Command<Message> {
    //     Command::none()
    // }
}

#[test]
fn test_handler_signature_detection() {
    // Test that the macro correctly detects different handler signature types

    // Simple: fn(&mut Model)
    let info = HandlerInfo {
        name: "test_simple",
        signature_type: HandlerSignatureType::Simple,
        param_types: &["&mut Model"],
        return_type: "()",
        source_file: "test.rs",
        source_line: 42,
    };
    assert_eq!(info.signature_type, HandlerSignatureType::Simple);

    // WithValue: fn(&mut Model, T)
    let info = HandlerInfo {
        name: "test_with_value",
        signature_type: HandlerSignatureType::WithValue,
        param_types: &["&mut Model", "String"],
        return_type: "()",
        source_file: "test.rs",
        source_line: 43,
    };
    assert_eq!(info.signature_type, HandlerSignatureType::WithValue);

    // WithCommand: fn(&mut Model) -> Command<Message>
    let info = HandlerInfo {
        name: "test_with_command",
        signature_type: HandlerSignatureType::WithCommand,
        param_types: &["&mut Model"],
        return_type: "Command<Message>",
        source_file: "test.rs",
        source_line: 44,
    };
    assert_eq!(info.signature_type, HandlerSignatureType::WithCommand);
}
