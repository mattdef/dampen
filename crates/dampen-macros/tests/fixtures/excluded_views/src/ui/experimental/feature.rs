use dampen_macros::UiModel;

#[derive(UiModel, Default)]
pub struct FeatureModel {
    pub feature_name: String,
}

// Convention stubs consumed by #[dampen_app] validation in macro tests.
pub fn create_app_state() {}
pub fn create_handler_registry() {}
