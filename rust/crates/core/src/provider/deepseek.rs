use super::custom;
use super::http::{HttpClient, HttpRequest};
use super::{as_number, integer_at, parse_body, value_at};
use crate::config::ProviderConfig;
use crate::domain::model::{display_zone, CardVariant, QuotaLoadState, QuotaSnapshot};
use chrono::{DateTime, Days, NaiveDate, TimeZone, Utc};
use serde_json::Value;
mod error;
mod usage;
use self::error::{PlatformError, FALLBACK_SUFFIX};
use self::usage::platform_usage;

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
    snapshot.daily_usage = usage.daily;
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
    pub(super) start: i64,
    pub(super) end: i64,
    pub(super) today_start: i64,
    pub(super) today_end: i64,
    pub(super) start_date: NaiveDate,
    pub(super) today: NaiveDate,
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
        start_date,
        today,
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

#[cfg(test)]
#[path = "deepseek_tests.rs"]
mod tests;
