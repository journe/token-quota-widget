use crate::dto::ProviderDraftDto;
use token_quota_core::config::{ProviderConfig, DEEP_SEEK_BASE_URL};
use token_quota_core::provider::deepseek::usable_user_token;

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
        .unwrap_or_default();

    if let Some(token) = draft
        .user_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        if !usable_user_token(token) {
            return Err("平台 User Token 格式不正确，请重新登录获取".to_string());
        }
    }

    let user_token = draft
        .user_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .or_else(|| {
            existing
                .map(|provider| provider.user_token.clone())
                .filter(|token| !token.trim().is_empty() && usable_user_token(token))
        })
        .unwrap_or_default();

    let is_deepseek = is_deepseek_draft(draft, existing);
    if api_key.is_empty() && !(is_deepseek && !user_token.is_empty()) {
        return Err(if is_deepseek {
            "请填写 API Key 或平台 User Token".to_string()
        } else {
            "请填写 API Key".to_string()
        });
    }

    let provider = ProviderConfig {
        id: existing
            .map(|provider| provider.id.clone())
            .unwrap_or_default(),
        name: draft.name.trim().to_string(),
        provider_type: draft.provider_type.trim().to_string(),
        base_url: draft.base_url.trim().to_string(),
        endpoint: draft.endpoint.trim().to_string(),
        api_key,
        user_token,
        enabled: draft.enabled.unwrap_or(true),
        mapping: draft.mapping.clone(),
    };

    if !provider.is_complete_for_type() {
        return Err("请填写全部必填字段".to_string());
    }
    Ok(provider)
}

fn is_deepseek_draft(draft: &ProviderDraftDto, existing: Option<&ProviderConfig>) -> bool {
    if draft.provider_type.trim() != "custom-json" {
        return false;
    }
    let base_url = draft.base_url.trim().trim_end_matches('/');
    if !base_url.is_empty() && base_url.eq_ignore_ascii_case(DEEP_SEEK_BASE_URL) {
        return true;
    }
    existing.is_some_and(ProviderConfig::is_deepseek)
}
