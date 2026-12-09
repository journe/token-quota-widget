//! 单个年份-月份冷历史文件的读写。

use crate::history::json;
use crate::history::model::DayUsageRecord;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn upsert(dir: &Path, month: &str, records: &[DayUsageRecord]) -> Result<(), String> {
    let path = dir.join(super::DIR).join(format!("{month}.json"));
    let mut by_date = read(&path)
        .into_iter()
        .map(|record| (record.date, record))
        .collect::<BTreeMap<_, _>>();
    let mut changed = false;
    for record in records {
        if !by_date.contains_key(&record.date) {
            by_date.insert(record.date, record.clone());
            changed = true;
        }
    }
    if changed {
        let days = by_date.into_values().collect::<Vec<_>>();
        write(&path, &days)?;
    }
    Ok(())
}

pub(super) fn read(path: &Path) -> Vec<DayUsageRecord> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    value
        .get("days")
        .and_then(|days| days.as_array())
        .map(|days| {
            days.iter()
                .cloned()
                .filter_map(json::day_from_json)
                .collect()
        })
        .unwrap_or_default()
}

fn write(path: &Path, records: &[DayUsageRecord]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let days = records
        .iter()
        .filter_map(json::day_json)
        .collect::<Vec<_>>();
    let body = serde_json::json!({
        "version": crate::history::store::HISTORY_VERSION,
        "days": days,
    });
    let text = serde_json::to_string_pretty(&body).map_err(|error| error.to_string())?;
    let temp = PathBuf::from(format!("{}.tmp", path.display()));
    fs::write(&temp, text).map_err(|error| error.to_string())?;
    fs::rename(&temp, path).map_err(|error| error.to_string())
}
