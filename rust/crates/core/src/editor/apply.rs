use super::draft::{generate_provider_id, ProviderDraft};
use crate::config::ProviderConfig;
use std::collections::HashSet;

pub fn upsert_provider(
    providers: &[ProviderConfig],
    draft: &ProviderDraft,
    editing_id: Option<&str>,
) -> Result<Vec<ProviderConfig>, &'static str> {
    if !draft.is_complete() {
        return Err("请填写全部必填字段");
    }
    upsert_config(providers, draft.to_provider(), editing_id)
}

pub fn upsert_config(
    providers: &[ProviderConfig],
    mut provider: ProviderConfig,
    editing_id: Option<&str>,
) -> Result<Vec<ProviderConfig>, &'static str> {
    let mut next = providers.to_vec();
    if let Some(editing_id) = editing_id {
        let Some(index) = next.iter().position(|existing| existing.id == editing_id) else {
            return Err("供应商不存在，可能已被删除");
        };
        provider.id = editing_id.to_string();
        next[index] = provider;
        return Ok(next);
    }

    let existing_ids = next
        .iter()
        .map(|existing| existing.id.clone())
        .collect::<HashSet<_>>();
    if provider.id.trim().is_empty() {
        provider.id = generate_provider_id(&provider.base_url, &provider.api_key, &existing_ids);
    }
    if existing_ids.contains(&provider.id) {
        return Err("供应商 id 已存在，请修改名称或 API Key");
    }
    next.push(provider);
    Ok(next)
}

pub fn remove_provider(providers: &[ProviderConfig], provider_id: &str) -> Vec<ProviderConfig> {
    providers
        .iter()
        .filter(|provider| provider.id != provider_id)
        .cloned()
        .collect()
}

pub fn move_provider(
    providers: &[ProviderConfig],
    from_index: usize,
    to_index: usize,
) -> Option<Vec<ProviderConfig>> {
    if from_index >= providers.len() {
        return None;
    }
    let bounded = to_index.min(providers.len().saturating_sub(1));
    if from_index == bounded {
        return Some(providers.to_vec());
    }
    let mut next = providers.to_vec();
    let provider = next.remove(from_index);
    next.insert(bounded, provider);
    Some(next)
}

#[cfg(test)]
#[path = "apply_tests.rs"]
mod tests;
