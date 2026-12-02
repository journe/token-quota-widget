use super::error::PlatformError;
use super::{as_number, value_at, UsageWindow};
use crate::domain::model::{display_zone, DailyUsage, UsageStatistics};
use chrono::{NaiveDate, TimeZone};
use serde_json::Value;
use std::collections::BTreeMap;
pub(super) struct PlatformUsage {
    pub(super) today: UsageStatistics,
    pub(super) period: UsageStatistics,
    pub(super) currency: Option<String>,
    pub(super) daily: Vec<DailyUsage>,
}

#[derive(Default)]
struct DayUsage {
    input_tokens: i64,
    output_tokens: i64,
    total_tokens: i64,
    cost: Option<f64>,
}

pub(super) fn platform_usage(
    amount_root: &Value,
    cost_root: &Value,
    window: &UsageWindow,
) -> Result<PlatformUsage, PlatformError> {
    let series = value_at(amount_root, "data.biz_data.series")
        .and_then(Value::as_array)
        .ok_or(PlatformError::InvalidResponse)?;
    let mut today = Accumulator::default();
    let mut period = Accumulator::default();
    let mut daily = BTreeMap::<NaiveDate, DayUsage>::new();
    for entry in series {
        let Some(buckets) = entry.get("buckets").and_then(Value::as_array) else {
            continue;
        };
        for bucket in buckets {
            let Some(time) = bucket
                .get("time")
                .and_then(as_number)
                .map(|value| value as i64)
            else {
                continue;
            };
            let Some(usage) = bucket.get("usage").and_then(Value::as_object) else {
                continue;
            };
            let Some(date) = bucket_date(time, window) else {
                continue;
            };
            let mut bucket_usage = Accumulator::default();
            for (kind, value) in usage {
                let Some(amount) = scalar_number(value) else {
                    continue;
                };
                period.add_usage(kind, amount);
                bucket_usage.add_usage(kind, amount);
                if is_today(time, window) {
                    today.add_usage(kind, amount);
                }
            }
            let stats = bucket_usage.into_statistics();
            let day = daily.entry(date).or_default();
            day.input_tokens += stats.input_tokens.unwrap_or(0);
            day.output_tokens += stats.output_tokens.unwrap_or(0);
            day.total_tokens += stats.total_tokens.unwrap_or(0);
        }
    }

    let mut currency = None;
    let mut has_cost = false;
    if let Some(blocks) = value_at(cost_root, "data.biz_data.data").and_then(Value::as_array) {
        if let Some(block) = preferred_cost_block(blocks) {
            currency = block
                .get("currency")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string);
            if let Some(series) = block.get("series").and_then(Value::as_array) {
                has_cost = true;
                for entry in series {
                    let Some(buckets) = entry.get("buckets").and_then(Value::as_array) else {
                        continue;
                    };
                    for bucket in buckets {
                        let Some(time) = bucket
                            .get("time")
                            .and_then(as_number)
                            .map(|value| value as i64)
                        else {
                            continue;
                        };
                        let Some(cost) = bucket.get("cost").and_then(scalar_number) else {
                            continue;
                        };
                        period.add_cost(cost);
                        if is_today(time, window) {
                            today.add_cost(cost);
                        }
                        let Some(date) = bucket_date(time, window) else {
                            continue;
                        };
                        let day = daily.entry(date).or_default();
                        day.cost = Some(day.cost.unwrap_or(0.0) + cost);
                    }
                }
            }
        }
    }

    let mut daily_usage = Vec::new();
    let mut date = window.start_date;
    while date <= window.today {
        let entry = daily.remove(&date).unwrap_or_default();
        daily_usage.push(DailyUsage {
            date,
            input_tokens: entry.input_tokens,
            output_tokens: entry.output_tokens,
            total_tokens: entry.total_tokens,
            cost: if has_cost {
                Some(entry.cost.unwrap_or(0.0))
            } else {
                None
            },
        });
        let Some(next) = date.succ_opt() else {
            break;
        };
        date = next;
    }

    Ok(PlatformUsage {
        today: today.into_statistics(),
        period: period.into_statistics(),
        currency,
        daily: daily_usage,
    })
}

fn bucket_date(time: i64, window: &UsageWindow) -> Option<NaiveDate> {
    if time < window.start || time >= window.end {
        return None;
    }
    display_zone()
        .timestamp_opt(time, 0)
        .single()
        .map(|instant| instant.date_naive())
}

fn preferred_cost_block(blocks: &[Value]) -> Option<&Value> {
    let has_spend = |block: &&Value| {
        block
            .get("series")
            .and_then(Value::as_array)
            .is_some_and(|series| {
                series.iter().any(|entry| {
                    entry
                        .get("buckets")
                        .and_then(Value::as_array)
                        .is_some_and(|buckets| {
                            buckets.iter().any(|bucket| {
                                bucket.get("cost").and_then(scalar_number).unwrap_or(0.0) > 0.0
                            })
                        })
                })
            })
    };
    blocks
        .iter()
        .find(|block| {
            block.get("currency").and_then(Value::as_str) == Some("CNY") && has_spend(block)
        })
        .or_else(|| {
            blocks.iter().find(|block| {
                block.get("currency").and_then(Value::as_str) == Some("USD") && has_spend(block)
            })
        })
        .or_else(|| blocks.iter().find(has_spend))
        .or_else(|| blocks.first())
}

fn is_today(time: i64, window: &UsageWindow) -> bool {
    time >= window.today_start && time < window.today_end
}

fn scalar_number(value: &Value) -> Option<f64> {
    as_number(value).or_else(|| value.get("value").and_then(as_number))
}

#[derive(Default)]
struct Accumulator {
    input_tokens: i64,
    output_tokens: i64,
    cache_read_tokens: i64,
    requests: i64,
    total_tokens: i64,
    cost: Option<f64>,
}

impl Accumulator {
    fn add_usage(&mut self, kind: &str, value: f64) {
        let value = value as i64;
        let kind = kind.to_ascii_uppercase();
        match kind.as_str() {
            "REQUEST" => self.requests += value,
            "PROMPT_CACHE_HIT_TOKEN" => {
                self.cache_read_tokens += value;
                self.input_tokens += value;
                self.total_tokens += value;
            }
            "PROMPT_CACHE_MISS_TOKEN" => {
                self.input_tokens += value;
                self.total_tokens += value;
            }
            "RESPONSE_TOKEN" => {
                self.output_tokens += value;
                self.total_tokens += value;
            }
            other if other.contains("TOKEN") => {
                if other.contains("PROMPT") || other.contains("INPUT") {
                    self.input_tokens += value;
                } else if other.contains("RESPONSE")
                    || other.contains("OUTPUT")
                    || other.contains("COMPLETION")
                {
                    self.output_tokens += value;
                }
                self.total_tokens += value;
            }
            _ => {}
        }
    }

    fn add_cost(&mut self, cost: f64) {
        self.cost = Some(self.cost.unwrap_or(0.0) + cost);
    }

    fn into_statistics(self) -> UsageStatistics {
        UsageStatistics {
            actual_cost: self.cost,
            cache_read_tokens: Some(self.cache_read_tokens),
            input_tokens: Some(self.input_tokens),
            output_tokens: Some(self.output_tokens),
            requests: Some(self.requests),
            total_tokens: Some(self.total_tokens),
            ..UsageStatistics::default()
        }
    }
}
