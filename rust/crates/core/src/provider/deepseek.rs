use super::custom;
use super::http::{HttpClient, HttpRequest};
use super::{as_number, integer_at, parse_body, value_at};
use crate::config::ProviderConfig;
use crate::domain::model::{
    display_zone, CardVariant, QuotaLoadState, QuotaSnapshot, UsageStatistics,
};
use chrono::{DateTime, Days, TimeZone, Utc};
use serde_json::Value;
mod error;
use self::error::{PlatformError, FALLBACK_SUFFIX};

const PLATFORM_AMOUNT_URL: &str = "https://platform.deepseek.com/api/v0/usage/by_api_key/amount";
const PLATFORM_COST_URL: &str = "https://platform.deepseek.com/api/v0/usage/by_api_key/cost";
const PLATFORM_PLAN: &str = "DeepSeek 平台用量";
const DISPLAY_TZ_SECONDS: &str = "28800";
const WINDOW_DAYS: u64 = 30;
pub fn handles(config: &ProviderConfig) -> bool {
    config.is_deepseek()
}

pub fn fetch(client: &dyn HttpClient, config: &ProviderConfig) -> QuotaSnapshot {
    match fetch_platform(client, config) {
        Ok(snapshot) => snapshot,
        Err(PlatformError::MissingToken) => custom::fetch(client, config),
        Err(error) => platform_failure(client, config, error),
    }
}

fn platform_failure(
    client: &dyn HttpClient,
    config: &ProviderConfig,
    error: PlatformError,
) -> QuotaSnapshot {
    let message = error.message();
    if config.api_key.trim().is_empty() {
        return QuotaSnapshot::error(&config.id, message);
    }

    let mut snapshot = custom::fetch(client, config);
    match &snapshot.state {
        QuotaLoadState::Success => {
            snapshot.warning = Some(format!("{message}{FALLBACK_SUFFIX}"));
        }
        QuotaLoadState::Error(balance_error) => {
            let balance_error = balance_error.clone();
            snapshot.state =
                QuotaLoadState::Error(format!("{message}；API Key 余额获取失败：{balance_error}"));
        }
        QuotaLoadState::Loading => {}
    }
    snapshot
}

fn fetch_platform(
    client: &dyn HttpClient,
    config: &ProviderConfig,
) -> Result<QuotaSnapshot, PlatformError> {
    if !usable_user_token(&config.user_token) {
        return Err(PlatformError::MissingToken);
    }
    let now = Utc::now();
    let window = usage_window(now)?;
    let amount_body = request_private(client, PLATFORM_AMOUNT_URL, &config.user_token, &window)?;
    let amount_root = parse_body(&amount_body).ok_or(PlatformError::InvalidResponse)?;
    validate_envelope(&amount_root)?;
    let cost_body = request_private(client, PLATFORM_COST_URL, &config.user_token, &window)?;
    let cost_root = parse_body(&cost_body).ok_or(PlatformError::InvalidResponse)?;
    validate_envelope(&cost_root)?;

    let usage = platform_usage(&amount_root, &cost_root, &window)?;
    let mut snapshot = QuotaSnapshot::success(&config.id);
    snapshot.used_amount = Some(usage.period.total_tokens.unwrap_or(0) as f64);
    snapshot.plan_name = Some(PLATFORM_PLAN.to_string());
    snapshot.today_usage = Some(usage.today);
    snapshot.total_usage = Some(usage.period);
    snapshot.card_variant = CardVariant::DeepSeekPlatform;
    snapshot.currency = usage.currency;
    snapshot.updated_at = Some(now);

    if !config.api_key.trim().is_empty() {
        let balance = custom::fetch(client, config);
        if balance.state == QuotaLoadState::Success {
            snapshot.remaining_amount = balance.remaining_amount;
            snapshot.total_amount = balance.total_amount;
            snapshot.expires_at = balance.expires_at;
            if snapshot.currency.is_none() {
                snapshot.currency = balance.currency;
            }
        }
    }
    Ok(snapshot)
}

#[derive(Clone, Copy, Debug)]
struct UsageWindow {
    start: i64,
    end: i64,
    today_start: i64,
    today_end: i64,
}

fn usage_window(now: DateTime<Utc>) -> Result<UsageWindow, PlatformError> {
    let zone = display_zone();
    let today = now.with_timezone(&zone).date_naive();
    let start_date = today
        .checked_sub_days(Days::new(WINDOW_DAYS - 1))
        .ok_or(PlatformError::InvalidResponse)?;
    let end_date = today
        .checked_add_days(Days::new(1))
        .ok_or(PlatformError::InvalidResponse)?;
    let start = zone
        .from_local_datetime(
            &start_date
                .and_hms_opt(0, 0, 0)
                .ok_or(PlatformError::InvalidResponse)?,
        )
        .single()
        .ok_or(PlatformError::InvalidResponse)?;
    let end = zone
        .from_local_datetime(
            &end_date
                .and_hms_opt(0, 0, 0)
                .ok_or(PlatformError::InvalidResponse)?,
        )
        .single()
        .ok_or(PlatformError::InvalidResponse)?;
    let today_start = zone
        .from_local_datetime(
            &today
                .and_hms_opt(0, 0, 0)
                .ok_or(PlatformError::InvalidResponse)?,
        )
        .single()
        .ok_or(PlatformError::InvalidResponse)?;
    Ok(UsageWindow {
        start: start.timestamp(),
        end: end.timestamp(),
        today_start: today_start.timestamp(),
        today_end: end.timestamp(),
    })
}

fn request_private(
    client: &dyn HttpClient,
    url: &str,
    user_token: &str,
    window: &UsageWindow,
) -> Result<String, PlatformError> {
    let request = HttpRequest::new(url)
        .header(
            "Authorization",
            format!("Bearer {}", bearer_token(user_token)),
        )
        .header("Accept", "application/json")
        .header("x-client-platform", "web")
        .query("start", window.start.to_string())
        .query("end", window.end.to_string())
        .query("tz", DISPLAY_TZ_SECONDS);
    let response = client
        .execute(&request)
        .map_err(|_| PlatformError::Network)?;
    if response.status == 401 || response.status == 403 {
        return Err(PlatformError::Auth);
    }
    if !(200..300).contains(&response.status) {
        return Err(PlatformError::Http(response.status));
    }
    Ok(response.body)
}

pub fn usable_user_token(value: &str) -> bool {
    let token = bearer_token(value);
    !token.is_empty()
        && !token.eq_ignore_ascii_case("null")
        && !token.eq_ignore_ascii_case("undefined")
        && !token.starts_with('{')
        && !token.starts_with('[')
}

fn bearer_token(value: &str) -> &str {
    let token = value.trim();
    token
        .strip_prefix("Bearer ")
        .or_else(|| token.strip_prefix("bearer "))
        .unwrap_or(token)
        .trim()
}

fn validate_envelope(root: &Value) -> Result<(), PlatformError> {
    let message = value_at(root, "msg")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    for path in ["code", "data.biz_code"] {
        if let Some(code) = integer_at(root, path) {
            if code != 0 {
                let auth_failure = code == 40003
                    || message.contains("authorization")
                    || message.contains("invalid token");
                return Err(if auth_failure {
                    PlatformError::Auth
                } else {
                    PlatformError::InvalidResponse
                });
            }
        }
    }
    Ok(())
}

struct PlatformUsage {
    today: UsageStatistics,
    period: UsageStatistics,
    currency: Option<String>,
}

fn platform_usage(
    amount_root: &Value,
    cost_root: &Value,
    window: &UsageWindow,
) -> Result<PlatformUsage, PlatformError> {
    let series = value_at(amount_root, "data.biz_data.series")
        .and_then(Value::as_array)
        .ok_or(PlatformError::InvalidResponse)?;
    let mut today = Accumulator::default();
    let mut period = Accumulator::default();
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
            for (kind, value) in usage {
                let Some(amount) = scalar_number(value) else {
                    continue;
                };
                period.add_usage(kind, amount);
                if is_today(time, window) {
                    today.add_usage(kind, amount);
                }
            }
        }
    }

    let mut currency = None;
    if let Some(blocks) = value_at(cost_root, "data.biz_data.data").and_then(Value::as_array) {
        if let Some(block) = preferred_cost_block(blocks) {
            currency = block
                .get("currency")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string);
            if let Some(series) = block.get("series").and_then(Value::as_array) {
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
                    }
                }
            }
        }
    }

    Ok(PlatformUsage {
        today: today.into_statistics(),
        period: period.into_statistics(),
        currency,
    })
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

#[cfg(test)]
#[path = "deepseek_tests.rs"]
mod tests;
