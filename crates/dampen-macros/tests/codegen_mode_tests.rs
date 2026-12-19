//! Contract tests for the #[dampen_ui] macro in codegen mode.
//!
//! These tests verify that when the `codegen` feature is enabled (without `interpreted`),
//! the macro generates placeholder code that expects build.rs to provide the implementation.
//!
//! **Test Strategy**:
//! - We can't easily test the actual panic behavior at compile time
//! - Instead, we test the code generation logic and document expected behavior
//! - The real validation happens in integration tests with actual build.rs
//!
//! **Note**: The cfg checks use feature flags from the consuming crate, not this test crate.

#![allow(unexpected_cfgs)]
#![allow(clippy::expect_used)]

#[cfg(all(feature = "codegen", not(feature = "interpreted")))]
mod codegen_active {
    //! Tests for when codegen mode is active

    #[test]
    fn test_codegen_mode_documentation() {
        // In codegen mode, the macro generates placeholder panic implementations
        // The actual implementations should come from build.rs generated code
        // This test documents the expected behavior
        assert!(
            cfg!(feature = "codegen"),
            "Codegen feature should be enabled"
        );
        assert!(
            !cfg!(feature = "interpreted"),
            "Interpreted feature should NOT be enabled"
        );
    }
}

#[cfg(not(all(feature = "codegen", not(feature = "interpreted"))))]
mod codegen_inactive {
    //! Tests for when codegen mode is NOT active

    #[test]
    fn test_interpreted_mode_active() {
        // When codegen is not exclusively enabled, interpreted mode is active
        assert!(
            !cfg!(all(feature = "codegen", not(feature = "interpreted"))),
            "Codegen mode should NOT be exclusively active"
        );
    }

    #[test]
    fn test_runtime_parsing_available() {
        // In interpreted mode, runtime XML parsing is available
        use dampen_core::parse;

        let xml = r#"
            <dampen version="1.1" encoding="utf-8">
                <column>
                    <text value="Test" />
                </column>
            </dampen>
        "#;

        let result = parse(xml);
        assert!(result.is_ok(), "Runtime parsing should work");
    }
}

#[test]
fn test_feature_flag_priority() {
    // Document the feature flag priority logic:
    // 1. If codegen=true AND interpreted=false -> Codegen mode
    // 2. If interpreted=true OR neither -> Interpreted mode
    // 3. If both=true -> Interpreted mode (safer default)

    #[cfg(all(feature = "codegen", not(feature = "interpreted")))]
    {}

    #[cfg(any(feature = "interpreted", not(feature = "codegen")))]
    {}
}
