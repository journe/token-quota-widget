use crate::domain::model::{
    CpaUsageRange, DailyUsage, QuotaSnapshot, QuotaWindow, UsageStatistics,
};
use chrono::{DateTime, NaiveDate, Utc};

/// 固定的历史记录文件结构。快照内的时间字段使用 Unix 时间戳，
/// 日期使用 `YYYY-MM-DD`，避免依赖供应商接口的原始时间格式。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryFile {
    pub version: u32,
    pub providers: Vec<ProviderHistory>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProviderHistory {
    pub provider_id: String,
    pub days: Vec<DayUsageRecord>,
    pub live: LiveRecord,
}

/// 已结束日期的用量是接口给出的可靠历史，写入后不再修改。
#[derive(Clone, Debug, PartialEq)]
pub struct DayUsageRecord {
    pub date: NaiveDate,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cost: Option<f64>,
}

/// 当天数据会随查询不断增长，单独保存并在每次成功查询后覆盖。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveRecord {
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cost: Option<f64>,
    pub plain: Option<PlainRecord>,
    pub detail: Option<SnapshotRecord>,
}

/// 不提供每日明细的供应商只保存最近一次成功结果。
#[derive(Clone, Debug, PartialEq)]
pub struct PlainRecord {
    pub fetched_at: Option<DateTime<Utc>>,
    pub snapshot: SnapshotRecord,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotRecord {
    pub state: SnapshotState,
    pub warning: Option<String>,
    pub remaining_amount: Option<f64>,
    pub used_amount: Option<f64>,
    pub total_amount: Option<f64>,
    pub currency: Option<String>,
    pub today_usage: Option<UsageStatistics>,
    pub total_usage: Option<UsageStatistics>,
    pub quota_windows: Vec<QuotaWindow>,
    pub plan_name: Option<String>,
    pub expires_at: Option<NaiveDate>,
    /// 含每日明细的快照保存查询对应的数据日期。
    pub last_date: Option<NaiveDate>,
    pub updated_at: Option<DateTime<Utc>>,
    pub card_variant: CardVariantValue,
    /// CPA 接口返回的原始区间数据，用于离线展示 7d / 30d / 全部。
    pub ranges: Vec<CpaUsageRange>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapshotState {
    #[default]
    Success,
    Unavailable,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardVariantValue(pub String);

impl SnapshotState {
    pub fn is_unavailable(&self) -> bool {
        matches!(self, Self::Unavailable)
    }
}

impl ProviderHistory {
    pub fn new(provider_id: impl Into<String>) -> Self {
        Self {
            provider_id: provider_id.into(),
            days: Vec::new(),
            live: LiveRecord::default(),
        }
    }

    pub fn day(&self, date: NaiveDate) -> Option<&DayUsageRecord> {
        self.days.iter().find(|record| record.date == date)
    }

    pub fn is_empty(&self) -> bool {
        self.days.is_empty() && self.live == LiveRecord::default()
    }
}

impl SnapshotRecord {
    pub fn from_snapshot(snapshot: &QuotaSnapshot) -> Self {
        Self {
            state: SnapshotState::Success,
            warning: snapshot.warning.clone(),
            remaining_amount: snapshot.remaining_amount,
            used_amount: snapshot.used_amount,
            total_amount: snapshot.total_amount,
            currency: snapshot.currency.clone(),
            today_usage: snapshot.today_usage.clone(),
            total_usage: snapshot.total_usage.clone(),
            quota_windows: snapshot.quota_windows.clone(),
            plan_name: snapshot.plan_name.clone(),
            expires_at: snapshot.expires_at,
            last_date: snapshot.daily_usage.iter().map(|day| day.date).max(),
            updated_at: snapshot.updated_at,
            card_variant: CardVariantValue::from(snapshot),
            ranges: snapshot.cpa_usage_ranges.clone(),
        }
    }

    pub fn unavailable(base: &Self, message: &str, last_date: NaiveDate) -> Self {
        Self {
            state: SnapshotState::Unavailable,
            warning: Some(message.to_string()),
            today_usage: None,
            total_usage: None,
            quota_windows: Vec::new(),
            last_date: Some(last_date),
            // 失败只更新提示，不改变最后成功获取时间。
            updated_at: base.updated_at,
            ..base.clone()
        }
    }

    pub fn clone_success(&self, updated_at: DateTime<Utc>) -> Self {
        Self {
            state: SnapshotState::Success,
            updated_at: Some(updated_at),
            ..self.clone()
        }
    }

    pub fn is_success(&self) -> bool {
        !self.state.is_unavailable()
    }
}

impl CardVariantValue {
    pub fn as_card_variant(&self) -> crate::domain::model::CardVariant {
        match self.0.as_str() {
            "deepseek-platform" => crate::domain::model::CardVariant::DeepSeekPlatform,
            "cpa-usage" => crate::domain::model::CardVariant::CpaUsage,
            "onetoken" => crate::domain::model::CardVariant::OneToken,
            _ => crate::domain::model::CardVariant::Default,
        }
    }
}

impl From<&QuotaSnapshot> for CardVariantValue {
    fn from(snapshot: &QuotaSnapshot) -> Self {
        use crate::domain::model::CardVariant;
        Self(
            match snapshot.card_variant {
                CardVariant::Default => "default",
                CardVariant::DeepSeekPlatform => "deepseek-platform",
                CardVariant::CpaUsage => "cpa-usage",
                CardVariant::OneToken => "onetoken",
            }
            .to_string(),
        )
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Metrics {
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub cost: Option<f64>,
}

impl From<&DailyUsage> for DayUsageRecord {
    fn from(day: &DailyUsage) -> Self {
        Self {
            date: day.date,
            input_tokens: day.input_tokens,
            output_tokens: day.output_tokens,
            total_tokens: day.total_tokens,
            cost: day.cost,
        }
    }
}

impl From<&DayUsageRecord> for DailyUsage {
    fn from(record: &DayUsageRecord) -> Self {
        Self {
            date: record.date,
            input_tokens: record.input_tokens,
            output_tokens: record.output_tokens,
            total_tokens: record.total_tokens,
            cost: record.cost,
        }
    }
}

// —— 序列化辅助 ——

pub fn timestamp(value: DateTime<Utc>) -> i64 {
    value.timestamp()
}

pub fn timestamp_value(value: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(value, 0).unwrap_or_else(|| DateTime::UNIX_EPOCH.into())
}

pub fn date_text(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}

pub fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}
