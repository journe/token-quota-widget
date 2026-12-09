//! 单个供应商历史片的 JSON 读写。
//!
//! DTO 定义在 `types`，模型转换在 `convert`。

mod convert;
mod types;

pub use types::{DayJson, HistoryFileJson};

use super::model::{parse_date, DayUsageRecord, HistoryFile, ProviderHistory};
use std::path::Path;

pub fn load(path: &Path) -> Option<HistoryFile> {
    let text = std::fs::read_to_string(path).ok()?;
    let json: HistoryFileJson = serde_json::from_str(&text).ok()?;
    if json.version > super::store::HISTORY_VERSION {
        return None;
    }
    Some(HistoryFile {
        version: super::store::HISTORY_VERSION,
        providers: json.providers.iter().map(ProviderHistory::from).collect(),
    })
}

pub fn to_pretty(file: &HistoryFile) -> String {
    serde_json::to_string_pretty(&HistoryFileJson::from(file))
        .unwrap_or_else(|_| "{\"version\":1,\"providers\":[]}".to_string())
}

pub fn day_json(record: &DayUsageRecord) -> Option<serde_json::Value> {
    serde_json::to_value(DayJson::from(record)).ok()
}

pub fn day_from_json(value: serde_json::Value) -> Option<DayUsageRecord> {
    let json: DayJson = serde_json::from_value(value).ok()?;
    Some(DayUsageRecord {
        date: parse_date(&json.date)?,
        input_tokens: json.input,
        output_tokens: json.output,
        total_tokens: json.total,
        cost: json.cost,
    })
}
