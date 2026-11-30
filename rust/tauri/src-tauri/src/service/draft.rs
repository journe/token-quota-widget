use crate::dto::ProviderDraftDto;
use token_quota_core::config::ProviderConfig;

pub fn resolve_draft(
    draft: &ProviderDraftDto,
    existing: Option<&ProviderConfig>,
) -> Result<ProviderConfig, String> {
    let api_key = draft
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(str::to_string)
        .or_else(|| {
            existing
                .map(|provider| provider.api_key.clone())
                .filter(|key| !key.trim().is_empty())
        })
        .ok_or_else(|| "请填写 API Key".to_string())?;

    let provider = ProviderConfig {
        id: existing
            .map(|provider| provider.id.clone())
            .unwrap_or_default(),
        name: draft.name.trim().to_string(),
        provider_type: draft.provider_type.trim().to_string(),
        base_url: draft.base_url.trim().to_string(),
        endpoint: draft.endpoint.trim().to_string(),
        api_key,
        enabled: draft.enabled.unwrap_or(true),
        mapping: draft.mapping.clone(),
    };

    if !provider.is_complete_for_type() {
        return Err("请填写全部必填字段".to_string());
    }
    Ok(provider)
}
