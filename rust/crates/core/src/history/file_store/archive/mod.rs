//! 冷历史按月归档：每个供应商一个 `archive/YYYY-MM.json`。
//!
//! 滑出 30 天窗口的日期通常只落在一个月份文件里，
//! 因此常规一轮更新最多改写 `recent.json` 与一个月份文件。

mod month;

use super::super::json;
use super::super::model::DayUsageRecord;
use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const DIR: &str = "archive";
const LEGACY_FILE: &str = "archive.ndjson";
const LEGACY_BACKUP: &str = "archive.ndjson.migrated";

/// 把冷记录按月份写入各自的文件；已存在的日期不覆盖。
pub(super) fn upsert(dir: &Path, records: &[DayUsageRecord]) -> Result<(), String> {
    for (month, days) in group(records) {
        month::upsert(dir, &month, &days)?;
    }
    Ok(())
}

/// 读取全部冷历史；只有用户主动查看更早历史时才会调用。
pub(super) fn read(dir: &Path) -> Vec<DayUsageRecord> {
    let Ok(entries) = fs::read_dir(dir.join(DIR)) else {
        return Vec::new();
    };
    let mut files = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().map(|ext| ext == "json").unwrap_or(false))
        .collect::<Vec<_>>();
    files.sort();
    let mut by_date: BTreeMap<NaiveDate, DayUsageRecord> = BTreeMap::new();
    for path in files {
        for record in month::read(&path) {
            by_date.entry(record.date).or_insert(record);
        }
    }
    by_date.into_values().collect()
}

/// 把上一版 NDJSON 冷历史迁入按月份归档，原名保留为备份。
pub(super) fn migrate_legacy(dir: &Path) -> Result<bool, String> {
    let legacy = dir.join(LEGACY_FILE);
    if !legacy.exists() {
        return Ok(false);
    }
    let text = fs::read_to_string(&legacy).map_err(|error| error.to_string())?;
    let records = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str(line).ok())
        .filter_map(json::day_from_json)
        .collect::<Vec<_>>();
    upsert(dir, &records)?;
    let _ = fs::rename(&legacy, dir.join(LEGACY_BACKUP));
    Ok(true)
}

fn group(records: &[DayUsageRecord]) -> BTreeMap<String, Vec<DayUsageRecord>> {
    let mut months: BTreeMap<String, Vec<DayUsageRecord>> = BTreeMap::new();
    for record in records {
        months
            .entry(month_key(record.date))
            .or_default()
            .push(record.clone());
    }
    months
}

fn month_key(date: NaiveDate) -> String {
    format!("{:04}-{:02}", date.year(), date.month())
}
