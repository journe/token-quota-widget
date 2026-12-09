//! history.json 的 JSON DTO 定义。

use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub struct HistoryFileJson {
    pub version: u32,
    pub providers: Vec<ProviderJson>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProviderJson {
    pub provider_id: String,
    pub days: Vec<DayJson>,
    pub live: LiveJson,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DayJson {
    pub date: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub cost: Option<f64>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveJson {
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub cost: Option<f64>,
    pub plain: Option<PlainJson>,
    pub detail: Option<SnapshotJson>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlainJson {
    pub fetched_at: Option<i64>,
    pub snapshot: SnapshotJson,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SnapshotJson {
    pub state: String,
    pub warning: Option<String>,
    pub remaining_amount: Option<f64>,
    pub used_amount: Option<f64>,
    pub total_amount: Option<f64>,
    pub currency: Option<String>,
    pub today_usage: Option<StatsJson>,
    pub total_usage: Option<StatsJson>,
    pub quota_windows: Vec<WindowJson>,
    pub plan_name: Option<String>,
    pub expires_at: Option<String>,
    pub last_date: Option<String>,
    pub updated_at: Option<i64>,
    pub card_variant: String,
    pub ranges: Vec<RangeJson>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StatsJson {
    pub actual_cost: Option<f64>,
    pub cache_creation_tokens: Option<i64>,
    pub cache_read_tokens: Option<i64>,
    pub cost: Option<f64>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub requests: Option<i64>,
    pub total_tokens: Option<i64>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WindowJson {
    pub label: String,
    pub used_percentage: Option<f64>,
    pub resets_at: Option<i64>,
    pub used_amount: Option<f64>,
    pub total_amount: Option<f64>,
    pub details: Vec<DetailJson>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DetailJson {
    pub model_code: String,
    pub usage: Option<i64>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DailyJson {
    pub date: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub cost: Option<f64>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChannelJson {
    pub name: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RangeJson {
    pub key: String,
    pub label: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub requests: i64,
    pub channels: Vec<ChannelJson>,
    pub points: Vec<PointJson>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PointJson {
    pub label: String,
    pub tooltip: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
    pub models: Vec<ModelJson>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ModelJson {
    pub model: String,
    pub input: i64,
    pub output: i64,
    pub total: i64,
}
