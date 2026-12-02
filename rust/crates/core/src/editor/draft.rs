use crate::config::{CustomJsonMapping, ProviderConfig, DEEP_SEEK_BASE_URL};
use std::collections::HashSet;

const DEEP_SEEK_ENDPOINT: &str = "/user/balance";
const DEEP_SEEK_REMAINING_PATH: &str = "balance_infos.0.total_balance";
const DEEP_SEEK_CURRENCY_PATH: &str = "balance_infos.0.currency";
const ONE_TOKEN_BASE_URL: &str = "https://proxy.onetoken.uk";
const ONE_TOKEN_ENDPOINT: &str = "/v1/usage";
const ZAI_BASE_URL: &str = "https://open.bigmodel.cn/api/coding/paas/v4";
const ZAI_ENDPOINT: &str = "/api/monitor/usage/quota/limit";
const CPA_BASE_URL: &str = "http://127.0.0.1:8317";
const CPA_ENDPOINT: &str = "/v0/management/plugins/cap-token-usage-tracker/stats";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateDefaults {
    pub base_url: String,
    pub endpoint: String,
    pub mapping: CustomJsonMapping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderTemplate {
    DeepSeek,
    OneToken,
    ZaiCodingPlan,
    CpaTokenUsage,
    Custom,
}

impl ProviderTemplate {
    pub fn defaults(self) -> TemplateDefaults {
        TemplateDefaults {
            base_url: self.base_url().to_string(),
            endpoint: self.endpoint().to_string(),
            mapping: self.default_mapping(),
        }
    }

    pub const ALL: [ProviderTemplate; 5] = [
        ProviderTemplate::DeepSeek,
        ProviderTemplate::OneToken,
        ProviderTemplate::ZaiCodingPlan,
        ProviderTemplate::CpaTokenUsage,
        ProviderTemplate::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::DeepSeek => "DeepSeek",
            Self::OneToken => "OneToken",
            Self::ZaiCodingPlan => "z.ai Coding Plan",
            Self::CpaTokenUsage => "CPA 本地用量",
            Self::Custom => "自定义",
        }
    }

    pub fn provider_type(self) -> &'static str {
        match self {
            Self::OneToken => "onetoken",
            Self::ZaiCodingPlan => "zai-coding-plan",
            Self::CpaTokenUsage => "cpa-token-usage",
            Self::DeepSeek | Self::Custom => "custom-json",
        }
    }

    fn base_url(self) -> &'static str {
        match self {
            Self::DeepSeek => DEEP_SEEK_BASE_URL,
            Self::OneToken => ONE_TOKEN_BASE_URL,
            Self::ZaiCodingPlan => ZAI_BASE_URL,
            Self::CpaTokenUsage => CPA_BASE_URL,
            Self::Custom => "",
        }
    }

    fn endpoint(self) -> &'static str {
        match self {
            Self::DeepSeek => DEEP_SEEK_ENDPOINT,
            Self::OneToken => ONE_TOKEN_ENDPOINT,
            Self::ZaiCodingPlan => ZAI_ENDPOINT,
            Self::CpaTokenUsage => CPA_ENDPOINT,
            Self::Custom => "",
        }
    }

    fn default_mapping(self) -> CustomJsonMapping {
        match self {
            Self::DeepSeek => CustomJsonMapping {
                remaining_path: Some(DEEP_SEEK_REMAINING_PATH.to_string()),
                currency_path: Some(DEEP_SEEK_CURRENCY_PATH.to_string()),
                ..CustomJsonMapping::default()
            },
            _ => CustomJsonMapping::default(),
        }
    }

    fn detect(provider: &ProviderConfig) -> Self {
        if provider.provider_type == "onetoken" && provider.base_url == ONE_TOKEN_BASE_URL {
            Self::OneToken
        } else if provider.provider_type == "zai-coding-plan" && provider.base_url == ZAI_BASE_URL {
            Self::ZaiCodingPlan
        } else if provider.provider_type == "cpa-token-usage" && provider.base_url == CPA_BASE_URL {
            Self::CpaTokenUsage
        } else if provider.base_url == DEEP_SEEK_BASE_URL
            && provider.endpoint == DEEP_SEEK_ENDPOINT
            && provider.mapping.remaining_path.as_deref() == Some(DEEP_SEEK_REMAINING_PATH)
        {
            Self::DeepSeek
        } else {
            Self::Custom
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderDraft {
    pub id: String,
    pub template: ProviderTemplate,
    pub name: String,
    pub base_url: String,
    pub endpoint: String,
    pub api_key: String,
    pub user_token: String,
    pub remaining_path: String,
    mapping: CustomJsonMapping,
}

impl Default for ProviderDraft {
    fn default() -> Self {
        Self {
            id: String::new(),
            template: ProviderTemplate::Custom,
            name: String::new(),
            base_url: String::new(),
            endpoint: String::new(),
            api_key: String::new(),
            user_token: String::new(),
            remaining_path: String::new(),
            mapping: CustomJsonMapping::default(),
        }
    }
}

impl ProviderDraft {
    pub fn from_provider(provider: &ProviderConfig) -> Self {
        Self {
            id: provider.id.clone(),
            template: ProviderTemplate::detect(provider),
            name: provider.name.clone(),
            base_url: provider.base_url.clone(),
            endpoint: provider.endpoint.clone(),
            api_key: provider.api_key.clone(),
            user_token: provider.user_token.clone(),
            remaining_path: provider.mapping.remaining_path.clone().unwrap_or_default(),
            mapping: provider.mapping.clone(),
        }
    }

    pub fn apply_template(&mut self, template: ProviderTemplate) {
        self.template = template;
        if template == ProviderTemplate::Custom {
            return;
        }
        self.base_url = template.base_url().to_string();
        self.endpoint = template.endpoint().to_string();
        if template == ProviderTemplate::DeepSeek {
            self.remaining_path = DEEP_SEEK_REMAINING_PATH.to_string();
        }
    }

    pub fn is_complete(&self) -> bool {
        let has_credential = !self.api_key.trim().is_empty()
            || (self.template == ProviderTemplate::DeepSeek && !self.user_token.trim().is_empty());
        if self.template == ProviderTemplate::Custom {
            !self.name.trim().is_empty()
                && !self.base_url.trim().is_empty()
                && !self.endpoint.trim().is_empty()
                && !self.api_key.trim().is_empty()
                && !self.remaining_path.trim().is_empty()
        } else {
            !self.name.trim().is_empty() && has_credential
        }
    }

    pub fn validation_error(&self) -> Option<&'static str> {
        (!self.is_complete()).then_some("请填写全部必填字段")
    }

    pub fn to_provider(&self) -> ProviderConfig {
        let (base_url, endpoint, mapping) = if self.template == ProviderTemplate::Custom {
            let mut mapping = self.mapping.clone();
            mapping.remaining_path = optional_text(&self.remaining_path);
            (
                self.base_url.trim().to_string(),
                self.endpoint.trim().to_string(),
                mapping,
            )
        } else {
            (
                self.template.base_url().to_string(),
                self.template.endpoint().to_string(),
                self.template.default_mapping(),
            )
        };
        ProviderConfig {
            id: self.id.trim().to_string(),
            name: self.name.trim().to_string(),
            provider_type: self.template.provider_type().to_string(),
            base_url,
            endpoint,
            api_key: self.api_key.trim().to_string(),
            user_token: self.user_token.trim().to_string(),
            enabled: true,
            mapping,
        }
    }
}

pub fn generate_provider_id(
    base_url: &str,
    api_key: &str,
    existing_ids: &HashSet<String>,
) -> String {
    let base = format!("{}-{}", host_slug(base_url), key_suffix(api_key));
    let mut candidate = base.clone();
    let mut sequence = 2;
    while existing_ids.contains(&candidate) {
        candidate = format!("{base}-{sequence}");
        sequence += 1;
    }
    candidate
}

fn host_slug(base_url: &str) -> String {
    let trimmed = base_url.trim();
    let normalized = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let rest = normalized
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(&normalized);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let without_user = authority.rsplit('@').next().unwrap_or(authority);
    let host = without_user.split(':').next().unwrap_or(without_user);
    let host = host
        .strip_prefix("www.")
        .unwrap_or(host)
        .to_ascii_lowercase();
    let cleaned = host
        .chars()
        .map(|character| {
            if character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>();
    let trimmed = cleaned.trim_matches('-');
    let limited = trimmed.chars().take(48).collect::<String>();
    if limited.is_empty() {
        "provider".to_string()
    } else {
        limited
    }
}

fn key_suffix(api_key: &str) -> String {
    let filtered = api_key
        .to_ascii_lowercase()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>();
    let suffix = filtered
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    if suffix.is_empty() {
        "key".to_string()
    } else {
        suffix
    }
}

fn optional_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
