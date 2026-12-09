use super::super::{integer_at, text_at, value_at};
use crate::domain::model::{display_zone, CpaModelUsage, CpaUsagePoint, DailyUsage};
use chrono::{DateTime, FixedOffset, TimeZone};
use serde_json::Value;
use std::collections::BTreeMap;

struct SeriesEntry {
    timestamp: i64,
    model: String,
    input_tokens: i64,
    output_tokens: i64,
    total_tokens: i64,
}

/// 把全部区间的 model_series 按展示时区聚合为每日用量。
pub(super) fn daily_usage(root: &Value) -> Vec<DailyUsage> {
    let zone = display_zone();
    let mut days: BTreeMap<chrono::NaiveDate, DailyUsage> = BTreeMap::new();
    for entry in collect_entries(root) {
        let Some(value) = DateTime::from_timestamp(entry.timestamp, 0) else {
            continue;
        };
        let date = value.with_timezone(&zone).date_naive();
        let day = days.entry(date).or_insert_with(|| DailyUsage {
            date,
            input_tokens: 0,
            output_tokens: 0,
            total_tokens: 0,
            cost: None,
        });
        day.input_tokens += entry.input_tokens;
        day.output_tokens += entry.output_tokens;
        day.total_tokens += entry.total_tokens;
    }
    days.into_values().collect()
}

pub(super) fn usage_points(root: &Value, range_key: &str) -> Vec<CpaUsagePoint> {
    let zone = display_zone();
    let offset = i64::from(zone.local_minus_utc());
    let entries = collect_entries(root);
    let Some(first) = entries.iter().map(|entry| entry.timestamp).min() else {
        return Vec::new();
    };
    let last = entries
        .iter()
        .map(|entry| entry.timestamp)
        .max()
        .unwrap_or(first);
    let (span_mode, bucket_seconds) = match range_key {
        "7d" => (false, 12 * 3600),
        "30d" => (false, 48 * 3600),
        _ => (true, ((last - first) / 15).max(1)),
    };
    let mut buckets: BTreeMap<i64, CpaUsagePoint> = BTreeMap::new();
    for entry in entries {
        let index = if span_mode {
            (entry.timestamp - first) * 15 / (last - first + 1)
        } else {
            (entry.timestamp + offset) / bucket_seconds
        };
        let start_ts = if span_mode {
            first + index * bucket_seconds
        } else {
            index * bucket_seconds - offset
        };
        let Some(start) = zone.timestamp_opt(start_ts, 0).single() else {
            continue;
        };
        let end = zone
            .timestamp_opt(start_ts + bucket_seconds, 0)
            .single()
            .unwrap_or(start);
        let (label, tooltip) = labels(range_key, &start, &end);
        let point = buckets.entry(start_ts).or_insert_with(|| CpaUsagePoint {
            label,
            tooltip,
            input_tokens: 0,
            output_tokens: 0,
            total_tokens: 0,
            models: Vec::new(),
        });
        add_entry(point, &entry);
    }
    let mut points = buckets.into_values().collect::<Vec<_>>();
    for point in &mut points {
        point.models.sort_by(|left, right| {
            right
                .total_tokens
                .cmp(&left.total_tokens)
                .then_with(|| left.model.cmp(&right.model))
        });
    }
    points
}

fn collect_entries(root: &Value) -> Vec<SeriesEntry> {
    let Some(series) = value_at(root, "model_series").and_then(Value::as_array) else {
        return Vec::new();
    };
    series
        .iter()
        .filter_map(|item| {
            let hour = text_at(item, "hour")
                .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())?;
            let input_tokens = integer_at(item, "input_tokens").unwrap_or(0);
            let output_tokens = integer_at(item, "output_tokens").unwrap_or(0);
            let total_tokens =
                integer_at(item, "total_tokens").unwrap_or(input_tokens + output_tokens);
            if total_tokens <= 0 {
                return None;
            }
            Some(SeriesEntry {
                timestamp: hour.timestamp(),
                model: text_at(item, "model").unwrap_or_else(|| "未知模型".to_string()),
                input_tokens,
                output_tokens,
                total_tokens,
            })
        })
        .collect()
}

fn add_entry(point: &mut CpaUsagePoint, entry: &SeriesEntry) {
    point.input_tokens += entry.input_tokens;
    point.output_tokens += entry.output_tokens;
    point.total_tokens += entry.total_tokens;
    if let Some(existing) = point
        .models
        .iter_mut()
        .find(|model| model.model == entry.model)
    {
        existing.input_tokens += entry.input_tokens;
        existing.output_tokens += entry.output_tokens;
        existing.total_tokens += entry.total_tokens;
        return;
    }
    point.models.push(CpaModelUsage {
        model: entry.model.clone(),
        input_tokens: entry.input_tokens,
        output_tokens: entry.output_tokens,
        total_tokens: entry.total_tokens,
    });
}

fn labels(
    range_key: &str,
    start: &DateTime<FixedOffset>,
    end: &DateTime<FixedOffset>,
) -> (String, String) {
    match range_key {
        "7d" => (
            start.format("%m/%d %H:00").to_string(),
            format!("{}–{}", start.format("%m/%d %H:%M"), end.format("%H:%M")),
        ),
        "30d" => (
            start.format("%m/%d").to_string(),
            format!("{}–{}", start.format("%m/%d"), end.format("%m/%d")),
        ),
        _ => (
            start.format("%m/%d %H:%M").to_string(),
            format!(
                "{}–{}",
                start.format("%m/%d %H:%M"),
                end.format("%m/%d %H:%M")
            ),
        ),
    }
}
