use chrono::{DateTime, FixedOffset, NaiveDate, Utc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    #[default]
    Default,
    DeepSeekPlatform,
    CpaUsage,
    OneToken,
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuotaLoadState {
    Loading,
    Success,
    Error(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuotaDetail {
    pub model_code: String,
    pub usage: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuotaWindow {
    pub label: String,
    pub used_percentage: Option<f64>,
    pub resets_at: Option<DateTime<Utc>>,
    pub used_amount: Option<f64>,
    pub total_amount: Option<f64>,
    pub details: Vec<QuotaDetail>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsageStatistics {
    pub actual_cost: Option<f64>,
    pub cache_creation_tokens: Option<i64>,
    pub cache_read_tokens: Option<i64>,
    pub cost: Option<f64>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub requests: Option<i64>,
    pub total_tokens: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DailyUsage {
    pub date: NaiveDate,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cost: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageChannel {
    pub name: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CpaModelUsage {
    pub model: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CpaUsagePoint {
    pub label: String,
    pub tooltip: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub models: Vec<CpaModelUsage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CpaUsageRange {
    pub key: String,
    pub label: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub requests: i64,
    pub channels: Vec<UsageChannel>,
    pub points: Vec<CpaUsagePoint>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuotaSnapshot {
    pub provider_id: String,
    pub state: QuotaLoadState,
    pub warning: Option<String>,
    pub remaining_amount: Option<f64>,
    pub used_amount: Option<f64>,
    pub total_amount: Option<f64>,
    pub currency: Option<String>,
    pub today_usage: Option<UsageStatistics>,
    pub total_usage: Option<UsageStatistics>,
    pub daily_usage: Vec<DailyUsage>,
    pub channels: Vec<UsageChannel>,
    pub cpa_usage_ranges: Vec<CpaUsageRange>,
    pub plan_name: Option<String>,
    pub quota_windows: Vec<QuotaWindow>,
    pub expires_at: Option<NaiveDate>,
    pub updated_at: Option<DateTime<Utc>>,
    pub card_variant: CardVariant,
}

impl QuotaSnapshot {
    pub fn loading(provider_id: impl Into<String>) -> Self {
        Self {
            provider_id: provider_id.into(),
            state: QuotaLoadState::Loading,
            warning: None,
            remaining_amount: None,
            used_amount: None,
            total_amount: None,
            currency: None,
            today_usage: None,
            total_usage: None,
            daily_usage: Vec::new(),
            channels: Vec::new(),
            cpa_usage_ranges: Vec::new(),
            plan_name: None,
            quota_windows: Vec::new(),
            expires_at: None,
            updated_at: None,
            card_variant: CardVariant::Default,
        }
    }

    pub fn error(provider_id: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            state: QuotaLoadState::Error(message.into()),
            ..Self::loading(provider_id)
        }
    }

    pub fn success(provider_id: impl Into<String>) -> Self {
        Self {
            state: QuotaLoadState::Success,
            updated_at: Some(Utc::now()),
            ..Self::loading(provider_id)
        }
    }
}

pub fn display_zone() -> FixedOffset {
    FixedOffset::east_opt(8 * 3600).expect("固定东八区偏移有效")
}

pub fn parse_local_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loading_and_error_states_carry_provider_id() {
        let loading = QuotaSnapshot::loading("one");
        assert_eq!(loading.state, QuotaLoadState::Loading);
        let error = QuotaSnapshot::error("one", "网络请求失败");
        assert_eq!(error.state, QuotaLoadState::Error("网络请求失败".into()));
        assert_eq!(error.provider_id, "one");
    }

    #[test]
    fn parses_iso_local_date() {
        assert!(parse_local_date("2026-12-31").is_some());
        assert!(parse_local_date("2026/12/31").is_none());
    }
}
