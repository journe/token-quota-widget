mod apply;
mod draft;
mod reorder;
mod store;

pub use apply::{move_provider, remove_provider, upsert_config, upsert_provider};
pub use draft::{generate_provider_id, ProviderDraft, ProviderTemplate, TemplateDefaults};
pub use reorder::resolve_target_index;
pub use store::save_config;

use crate::config::ProviderConfig;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorState {
    pub draft: ProviderDraft,
    pub editing_id: Option<String>,
    pub error: Option<String>,
}

impl EditorState {
    pub fn add() -> Self {
        Self {
            draft: ProviderDraft::default(),
            editing_id: None,
            error: None,
        }
    }

    pub fn edit(provider: &ProviderConfig) -> Self {
        Self {
            draft: ProviderDraft::from_provider(provider),
            editing_id: Some(provider.id.clone()),
            error: None,
        }
    }

    pub fn is_editing(&self) -> bool {
        self.editing_id.is_some()
    }

    pub fn title(&self) -> &'static str {
        if self.is_editing() {
            "修改供应商配置"
        } else {
            "添加供应商配置"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_state_keeps_provider_id_and_title() {
        let provider = ProviderConfig {
            id: "provider-1".into(),
            name: "供应商".into(),
            provider_type: "onetoken".into(),
            base_url: "https://proxy.onetoken.uk".into(),
            endpoint: "/v1/usage".into(),
            api_key: "key".into(),
            ..ProviderConfig::default()
        };
        let state = EditorState::edit(&provider);
        assert!(state.is_editing());
        assert_eq!(state.editing_id.as_deref(), Some("provider-1"));
        assert_eq!(state.title(), "修改供应商配置");
    }

    #[test]
    fn add_state_has_no_editing_id() {
        let state = EditorState::add();
        assert!(!state.is_editing());
        assert_eq!(state.title(), "添加供应商配置");
    }
}
