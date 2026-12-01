use super::*;

fn custom_draft() -> ProviderDraft {
    ProviderDraft {
        name: "新供应商".into(),
        base_url: "https://api.example.com".into(),
        endpoint: "/v1/quota".into(),
        api_key: "local-only-key".into(),
        remaining_path: "data.remaining".into(),
        ..ProviderDraft::default()
    }
}

#[test]
fn complete_custom_draft_maps_to_provider() {
    let draft = custom_draft();
    assert!(draft.is_complete());
    let provider = draft.to_provider();
    assert_eq!(provider.id, "");
    assert_eq!(provider.name, "新供应商");
    assert_eq!(provider.provider_type, "custom-json");
    assert_eq!(provider.base_url, "https://api.example.com");
    assert_eq!(provider.endpoint, "/v1/quota");
    assert_eq!(provider.api_key, "local-only-key");
    assert_eq!(
        provider.mapping.remaining_path.as_deref(),
        Some("data.remaining")
    );
}

#[test]
fn incomplete_custom_draft_is_rejected() {
    let draft = ProviderDraft {
        api_key: String::new(),
        ..custom_draft()
    };
    assert!(!draft.is_complete());
    assert_eq!(draft.validation_error(), Some("请填写全部必填字段"));
}

#[test]
fn existing_provider_prefills_editable_form() {
    let provider = custom_draft().to_provider();
    let draft = ProviderDraft::from_provider(&provider);
    assert_eq!(draft.name, "新供应商");
    assert_eq!(draft.base_url, "https://api.example.com");
    assert_eq!(draft.remaining_path, "data.remaining");
    assert!(draft.is_complete());
}

#[test]
fn deep_seek_template_applies_official_defaults() {
    let mut draft = ProviderDraft {
        name: "DeepSeek".into(),
        api_key: "local-only-key".into(),
        ..ProviderDraft::default()
    };
    draft.apply_template(ProviderTemplate::DeepSeek);
    let provider = draft.to_provider();
    assert_eq!(provider.base_url, DEEP_SEEK_BASE_URL);
    assert_eq!(provider.endpoint, DEEP_SEEK_ENDPOINT);
    assert_eq!(
        provider.mapping.remaining_path.as_deref(),
        Some(DEEP_SEEK_REMAINING_PATH)
    );
    assert_eq!(
        provider.mapping.currency_path.as_deref(),
        Some(DEEP_SEEK_CURRENCY_PATH)
    );
    assert!(draft.is_complete());
}

#[test]
fn template_providers_only_require_name_and_api_key() {
    for template in [
        ProviderTemplate::DeepSeek,
        ProviderTemplate::OneToken,
        ProviderTemplate::ZaiCodingPlan,
        ProviderTemplate::CpaTokenUsage,
    ] {
        let mut draft = ProviderDraft {
            name: "供应商".into(),
            api_key: "local-only-key".into(),
            ..ProviderDraft::default()
        };
        draft.apply_template(template);
        draft.base_url.clear();
        draft.endpoint.clear();
        draft.remaining_path.clear();
        assert!(
            draft.is_complete(),
            "模板 {:?} 应只需要名称和密钥",
            template
        );
    }
}

#[test]
fn template_defaults_match_kotlin_implementation() {
    let mut draft = ProviderDraft::default();
    draft.apply_template(ProviderTemplate::OneToken);
    assert_eq!(draft.to_provider().provider_type, "onetoken");
    assert_eq!(draft.to_provider().base_url, ONE_TOKEN_BASE_URL);
    assert_eq!(draft.to_provider().endpoint, ONE_TOKEN_ENDPOINT);
    draft.apply_template(ProviderTemplate::ZaiCodingPlan);
    assert_eq!(draft.to_provider().provider_type, "zai-coding-plan");
    assert_eq!(draft.to_provider().base_url, ZAI_BASE_URL);
    assert_eq!(draft.to_provider().endpoint, ZAI_ENDPOINT);
    draft.apply_template(ProviderTemplate::CpaTokenUsage);
    assert_eq!(draft.to_provider().provider_type, "cpa-token-usage");
    assert_eq!(draft.to_provider().base_url, CPA_BASE_URL);
    assert_eq!(draft.to_provider().endpoint, CPA_ENDPOINT);
}

#[test]
fn detects_templates_from_existing_providers() {
    let mut provider = ProviderDraft::default().to_provider();
    provider.provider_type = "onetoken".into();
    provider.base_url = ONE_TOKEN_BASE_URL.into();
    assert_eq!(
        ProviderDraft::from_provider(&provider).template,
        ProviderTemplate::OneToken
    );
    provider.provider_type = "cpa-token-usage".into();
    provider.base_url = CPA_BASE_URL.into();
    assert_eq!(
        ProviderDraft::from_provider(&provider).template,
        ProviderTemplate::CpaTokenUsage
    );
}

#[test]
fn preserves_extra_custom_mapping_when_editing() {
    let provider = ProviderConfig {
        id: "custom".into(),
        name: "自定义".into(),
        provider_type: "custom-json".into(),
        base_url: "https://api.example.com".into(),
        endpoint: "/quota".into(),
        api_key: "key".into(),
        mapping: CustomJsonMapping {
            remaining_path: Some("data.remaining".into()),
            used_path: Some("data.used".into()),
            total_path: Some("data.total".into()),
            currency_path: Some("data.currency".into()),
            expires_at_path: Some("data.expires".into()),
        },
        ..ProviderConfig::default()
    };
    let draft = ProviderDraft::from_provider(&provider);
    let mapped = draft.to_provider();
    assert_eq!(mapped.mapping.used_path.as_deref(), Some("data.used"));
    assert_eq!(mapped.mapping.total_path.as_deref(), Some("data.total"));
    assert_eq!(
        mapped.mapping.currency_path.as_deref(),
        Some("data.currency")
    );
    assert_eq!(
        mapped.mapping.expires_at_path.as_deref(),
        Some("data.expires")
    );
}

#[test]
fn generates_stable_provider_ids_and_deduplicates() {
    let mut existing = HashSet::new();
    let id = generate_provider_id("https://www.api.example.com/v1", "key-AB12", &existing);
    assert_eq!(id, "api-example-com-ab12");
    existing.insert(id);
    let next = generate_provider_id("https://www.api.example.com/v1", "key-AB12", &existing);
    assert_eq!(next, "api-example-com-ab12-2");
}

#[test]
fn draft_round_trips_user_token_without_making_it_required() {
    let mut draft = ProviderDraft {
        name: "DeepSeek".into(),
        api_key: "local-only-key".into(),
        user_token: "platform-token".into(),
        ..ProviderDraft::default()
    };
    draft.apply_template(ProviderTemplate::DeepSeek);
    assert!(draft.is_complete());
    let provider = draft.to_provider();
    assert_eq!(provider.user_token, "platform-token");
    assert_eq!(
        ProviderDraft::from_provider(&provider).user_token,
        "platform-token"
    );

    draft.user_token.clear();
    assert!(draft.is_complete());
    assert!(draft.to_provider().user_token.is_empty());
}

#[test]
fn deep_seek_accepts_user_token_without_api_key() {
    let mut draft = ProviderDraft {
        name: "DeepSeek".into(),
        user_token: "platform-token".into(),
        ..ProviderDraft::default()
    };
    draft.apply_template(ProviderTemplate::DeepSeek);
    assert!(draft.is_complete());
    let provider = draft.to_provider();
    assert!(provider.api_key.is_empty());
    assert_eq!(provider.user_token, "platform-token");
    assert!(provider.is_complete_for_type());
}

#[test]
fn deep_seek_requires_at_least_one_credential() {
    let mut draft = ProviderDraft {
        name: "DeepSeek".into(),
        ..ProviderDraft::default()
    };
    draft.apply_template(ProviderTemplate::DeepSeek);
    assert!(!draft.is_complete());
}

#[test]
fn template_labels_are_stable() {
    assert_eq!(ProviderTemplate::DeepSeek.label(), "DeepSeek");
    assert_eq!(ProviderTemplate::OneToken.label(), "onetoken");
    assert_eq!(ProviderTemplate::CpaTokenUsage.label(), "CPA 本地用量");
    assert_eq!(ProviderTemplate::Custom.label(), "自定义");
}

#[test]
fn template_defaults_match_provider_presets() {
    let deepseek = ProviderTemplate::DeepSeek.defaults();
    assert_eq!(deepseek.base_url, DEEP_SEEK_BASE_URL);
    assert_eq!(deepseek.endpoint, DEEP_SEEK_ENDPOINT);
    assert_eq!(
        deepseek.mapping.remaining_path.as_deref(),
        Some(DEEP_SEEK_REMAINING_PATH)
    );
    assert_eq!(
        deepseek.mapping.currency_path.as_deref(),
        Some(DEEP_SEEK_CURRENCY_PATH)
    );

    let cpa = ProviderTemplate::CpaTokenUsage.defaults();
    assert_eq!(cpa.base_url, CPA_BASE_URL);
    assert_eq!(cpa.endpoint, CPA_ENDPOINT);

    let custom = ProviderTemplate::Custom.defaults();
    assert!(custom.base_url.is_empty());
    assert!(custom.endpoint.is_empty());
}
