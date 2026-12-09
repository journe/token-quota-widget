use serde::{Deserialize, Serialize};
use token_quota_core::config::{CustomJsonMapping, ProviderConfig};
use token_quota_core::domain::model::DailyUsage;
use token_quota_core::editor::ProviderTemplate;
use token_quota_core::model::{AppState, CardStatus, ProviderCard};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppViewDto {
    pub cards: Vec<CardDto>,
    pub providers: Vec<ProviderViewDto>,
    pub refreshing: bool,
    pub last_updated: String,
    pub using_demo_data: bool,
    pub config_path: String,
    pub config_error: Option<String>,
    pub notice: Option<String>,
    pub refresh_interval_minutes: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CardDto {
    pub provider_id: String,
    pub name: String,
    pub subtitle: String,
    pub amount: String,
    pub currency: Option<String>,
    pub updated: String,
    pub status: String,
    pub warning: Option<String>,
    pub badge: String,
    pub remaining_percent: Option<f64>,
    pub variant: String,
    pub usage_total_label: String,
    pub quota_window_rows: Vec<QuotaWindowRowDto>,
    pub usage_rows: Vec<UsageRowDto>,
    pub daily_usage: Vec<DailyUsageDto>,
    pub channels: Vec<UsageChannelDto>,
    pub cpa_usage_ranges: Vec<CpaUsageRangeDto>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindowRowDto {
    pub label: String,
    pub used: String,
    pub resets_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DailyUsageDto {
    pub date: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub cost: Option<f64>,
}

impl From<&DailyUsage> for DailyUsageDto {
    fn from(day: &DailyUsage) -> Self {
        Self {
            date: day.date.format("%Y-%m-%d").to_string(),
            input: day.input_tokens,
            output: day.output_tokens,
            total: day.total_tokens,
            cost: day.cost,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UsageChannelDto {
    pub name: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CpaUsageRangeDto {
    pub key: String,
    pub label: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub requests: i64,
    pub channels: Vec<UsageChannelDto>,
    pub points: Vec<CpaUsagePointDto>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CpaModelUsageDto {
    pub model: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CpaUsagePointDto {
    pub label: String,
    pub tooltip: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub models: Vec<CpaModelUsageDto>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UsageRowDto {
    pub label: String,
    pub today: String,
    pub total: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderViewDto {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: String,
    pub base_url: String,
    pub endpoint: String,
    pub enabled: bool,
    pub has_api_key: bool,
    pub has_user_token: bool,
    pub mapping: CustomJsonMapping,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDraftDto {
    pub id: Option<String>,
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: String,
    pub base_url: String,
    pub endpoint: String,
    pub api_key: Option<String>,
    pub user_token: Option<String>,
    pub enabled: Option<bool>,
    pub mapping: CustomJsonMapping,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateDto {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub provider_type: String,
    pub base_url: String,
    pub endpoint: String,
    pub mapping: CustomJsonMapping,
}

impl AppViewDto {
    pub fn from_state(
        state: &AppState,
        refresh_interval_minutes: i64,
        providers: &[ProviderConfig],
    ) -> Self {
        Self {
            cards: state.cards.iter().map(CardDto::from_card).collect(),
            providers: providers.iter().map(ProviderViewDto::from_config).collect(),
            refreshing: state.refreshing,
            last_updated: state.last_updated_text(),
            using_demo_data: state.using_demo_data,
            config_path: state.config_path.clone(),
            config_error: state.config_error.clone(),
            notice: state.notice.clone(),
            refresh_interval_minutes,
        }
    }
}

impl CardDto {
    pub fn from_card(card: &ProviderCard) -> Self {
        Self {
            provider_id: card.provider_id.clone(),
            name: card.name.clone(),
            subtitle: card.subtitle.clone(),
            amount: card.amount.clone(),
            currency: card.currency.clone(),
            updated: card.updated.clone(),
            status: match card.status {
                CardStatus::Success => "success",
                CardStatus::Loading => "loading",
                CardStatus::Error => "error",
            }
            .to_string(),
            warning: card.warning.clone(),
            badge: card.badge.clone(),
            remaining_percent: card.remaining_percent.map(f64::from),
            variant: match card.variant {
                token_quota_core::domain::model::CardVariant::DeepSeekPlatform => {
                    "deepseek-platform".to_string()
                }
                token_quota_core::domain::model::CardVariant::CpaUsage => "cpa-usage".to_string(),
                token_quota_core::domain::model::CardVariant::OneToken => "onetoken".to_string(),
                token_quota_core::domain::model::CardVariant::Default => "default".to_string(),
            },
            usage_total_label: card.usage_total_label.clone(),
            quota_window_rows: card
                .quota_window_rows
                .iter()
                .map(|row| QuotaWindowRowDto {
                    label: row.label.clone(),
                    used: row.used.clone(),
                    resets_at: row.resets_at.clone(),
                })
                .collect(),
            daily_usage: card
                .daily_usage
                .iter()
                .map(|day| DailyUsageDto {
                    date: day.date.format("%Y-%m-%d").to_string(),
                    input: day.input_tokens,
                    output: day.output_tokens,
                    total: day.total_tokens,
                    cost: day.cost,
                })
                .collect(),
            channels: card
                .channels
                .iter()
                .map(|channel| UsageChannelDto {
                    name: channel.name.clone(),
                    input: channel.input_tokens,
                    output: channel.output_tokens,
                    total: channel.total_tokens,
                })
                .collect(),
            cpa_usage_ranges: card
                .cpa_usage_ranges
                .iter()
                .map(|range| CpaUsageRangeDto {
                    key: range.key.clone(),
                    label: range.label.clone(),
                    input: range.input_tokens,
                    output: range.output_tokens,
                    total: range.total_tokens,
                    requests: range.requests,
                    channels: range
                        .channels
                        .iter()
                        .map(|channel| UsageChannelDto {
                            name: channel.name.clone(),
                            input: channel.input_tokens,
                            output: channel.output_tokens,
                            total: channel.total_tokens,
                        })
                        .collect(),
                    points: range
                        .points
                        .iter()
                        .map(|point| CpaUsagePointDto {
                            label: point.label.clone(),
                            tooltip: point.tooltip.clone(),
                            input: point.input_tokens,
                            output: point.output_tokens,
                            total: point.total_tokens,
                            models: point
                                .models
                                .iter()
                                .map(|model| CpaModelUsageDto {
                                    model: model.model.clone(),
                                    input: model.input_tokens,
                                    output: model.output_tokens,
                                    total: model.total_tokens,
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
            usage_rows: card
                .usage_rows
                .iter()
                .map(|row| UsageRowDto {
                    label: row.label.clone(),
                    today: row.today.clone(),
                    total: row.total.clone(),
                })
                .collect(),
        }
    }
}

impl ProviderViewDto {
    pub fn from_config(config: &ProviderConfig) -> Self {
        Self {
            id: config.id.clone(),
            name: config.name.clone(),
            provider_type: config.provider_type.clone(),
            base_url: config.base_url.clone(),
            endpoint: config.endpoint.clone(),
            enabled: config.enabled,
            has_api_key: !config.api_key.trim().is_empty(),
            has_user_token: !config.user_token.trim().is_empty(),
            mapping: config.mapping.clone(),
        }
    }
}

impl TemplateDto {
    pub fn from_template(template: ProviderTemplate) -> Self {
        let defaults = template.defaults();
        Self {
            key: format!("{template:?}"),
            label: template.label().to_string(),
            provider_type: template.provider_type().to_string(),
            base_url: defaults.base_url,
            endpoint: defaults.endpoint,
            mapping: defaults.mapping,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_view_never_serializes_api_key() {
        let provider = ProviderConfig {
            id: "one".into(),
            name: "One".into(),
            provider_type: "onetoken".into(),
            api_key: "super-secret-key".into(),
            user_token: "platform-secret-token".into(),
            ..ProviderConfig::default()
        };
        let json = serde_json::to_string(&ProviderViewDto::from_config(&provider)).unwrap();
        assert!(!json.contains("super-secret-key"));
        assert!(!json.contains("platform-secret-token"));
        assert!(!json.contains("apiKey"));
        assert!(!json.contains("userToken"));
        assert!(json.contains("\"hasApiKey\":true"));
        assert!(json.contains("\"hasUserToken\":true"));
    }

    #[test]
    fn card_status_maps_to_lowercase_string() {
        let state = AppState::demo("C:\\demo".into());
        let view = AppViewDto::from_state(&state, 5, &[]);
        assert_eq!(view.cards[0].status, "success");
        assert_eq!(view.cards[3].status, "error");
        assert_eq!(view.refresh_interval_minutes, 5);
        assert_eq!(view.last_updated, state.last_updated_text());
    }

    #[test]
    fn template_dto_exposes_deepseek_defaults() {
        let template = TemplateDto::from_template(ProviderTemplate::DeepSeek);
        assert_eq!(template.provider_type, "custom-json");
        assert_eq!(template.base_url, "https://api.deepseek.com");
        assert_eq!(template.endpoint, "/user/balance");
        assert_eq!(
            template.mapping.remaining_path.as_deref(),
            Some("balance_infos.0.total_balance")
        );
    }

    #[test]
    fn draft_deserializes_with_optional_fields() {
        let draft: ProviderDraftDto = serde_json::from_str(
            r#"{"name":"One","type":"onetoken","baseUrl":"https://api.example.com","endpoint":"/q","mapping":{}}"#,
        )
        .unwrap();
        assert!(draft.api_key.is_none());
        assert!(draft.user_token.is_none());
        assert!(draft.id.is_none());
        assert!(draft.enabled.is_none());
    }

    #[test]
    fn app_view_includes_provider_fields_without_api_key() {
        let provider = ProviderConfig {
            id: "one".into(),
            name: "One".into(),
            provider_type: "onetoken".into(),
            base_url: "https://api.example.com".into(),
            api_key: "super-secret-key".into(),
            user_token: "platform-secret-token".into(),
            ..ProviderConfig::default()
        };
        let state = AppState::demo("C:\\demo".into());
        let view = AppViewDto::from_state(&state, 5, std::slice::from_ref(&provider));
        assert_eq!(view.providers.len(), 1);
        assert!(view.providers[0].has_api_key);
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains("super-secret-key"));
        assert!(!json.contains("platform-secret-token"));
        assert!(!json.contains("apiKey"));
        assert!(!json.contains("userToken"));
        assert!(json.contains("\"hasApiKey\":true"));
        assert!(json.contains("\"hasUserToken\":true"));
    }
}
