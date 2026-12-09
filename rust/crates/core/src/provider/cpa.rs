mod series;
use super::http::{HttpClient, HttpRequest};
use super::{integer_at, join_url, object_at, parse_body, text_at, value_at};
use super::{AUTH_ERROR_MANAGEMENT_KEY, CPA_PARSING_ERROR, NETWORK_ERROR};
use crate::config::ProviderConfig;
use crate::domain::model::{
    display_zone, CardVariant, CpaUsageRange, DailyUsage, QuotaSnapshot, UsageChannel,
    UsageStatistics,
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use series::usage_points;
use std::collections::BTreeMap;

const MANAGEMENT_KEY_HEADER: &str = "X-Management-Key";
const GENERATED_AT: &str = "generated_at";
const LOCAL_USAGE_PLAN: &str = "本地 Token 用量";

pub fn fetch(client: &dyn HttpClient, config: &ProviderConfig) -> QuotaSnapshot {
    match fetch_snapshot(client, config) {
        Ok(snapshot) => snapshot,
        Err(message) => QuotaSnapshot::error(&config.id, message),
    }
}

fn fetch_snapshot(
    client: &dyn HttpClient,
    config: &ProviderConfig,
) -> Result<QuotaSnapshot, String> {
    let now = Utc::now();

    let week = request_stats(client, config, "7d")?;
    let month = request_stats(client, config, "30d")?;
    let total = request_stats(client, config, "retention")?;
    let total_summary =
        object_at(&total, "summary").ok_or_else(|| CPA_PARSING_ERROR.to_string())?;
    let total_usage = usage_statistics(total_summary);

    let mut snapshot = QuotaSnapshot::success(&config.id);
    snapshot.used_amount = total_usage.total_tokens.map(|value| value as f64);
    snapshot.plan_name = Some(LOCAL_USAGE_PLAN.to_string());
    snapshot.total_usage = Some(total_usage);
    snapshot.channels = channel_usage(&total);
    snapshot.cpa_usage_ranges = vec![
        usage_range("7d", "近 7 天", &week),
        usage_range("30d", "近 30 天", &month),
        usage_range("all", "全部", &total),
    ];
    snapshot.card_variant = CardVariant::CpaUsage;
    let mut daily = series::daily_usage(&total);
    let today = now.with_timezone(&display_zone()).date_naive();
    if !daily.iter().any(|item| item.date == today) {
        daily.push(DailyUsage {
            date: today,
            input_tokens: 0,
            output_tokens: 0,
            total_tokens: 0,
            cost: None,
        });
    }
    snapshot.daily_usage = daily;
    snapshot.updated_at = text_at(&total, GENERATED_AT)
        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
        .map(|value| value.with_timezone(&Utc))
        .or(Some(now));
    Ok(snapshot)
}

fn request_stats(
    client: &dyn HttpClient,
    config: &ProviderConfig,
    range: &str,
) -> Result<Value, String> {
    let request = HttpRequest::new(join_url(&config.base_url, &config.endpoint))
        .header(MANAGEMENT_KEY_HEADER, config.api_key.clone())
        .query("range", range);
    let response = client
        .execute(&request)
        .map_err(|_| NETWORK_ERROR.to_string())?;
    if response.status == 401 || response.status == 403 {
        return Err(AUTH_ERROR_MANAGEMENT_KEY.to_string());
    }
    if !(200..300).contains(&response.status) {
        return Err(NETWORK_ERROR.to_string());
    }
    parse_body(&response.body).ok_or_else(|| NETWORK_ERROR.to_string())
}

fn usage_range(key: &str, label: &str, root: &Value) -> CpaUsageRange {
    let summary = object_at(root, "summary");
    let input_tokens = summary
        .and_then(|value| integer_at(value, "input_tokens"))
        .unwrap_or(0);
    let output_tokens = summary
        .and_then(|value| integer_at(value, "output_tokens"))
        .unwrap_or(0);
    let total_tokens = summary
        .and_then(|value| integer_at(value, "total_tokens"))
        .unwrap_or(input_tokens + output_tokens);
    CpaUsageRange {
        key: key.to_string(),
        label: label.to_string(),
        input_tokens,
        output_tokens,
        total_tokens,
        requests: summary
            .and_then(|value| integer_at(value, "requests"))
            .unwrap_or(0),
        channels: channel_usage(root),
        points: usage_points(root, key),
    }
}

fn channel_usage(root: &Value) -> Vec<UsageChannel> {
    let mut channels = BTreeMap::new();
    if let Some(groups) = value_at(root, "groups").and_then(Value::as_array) {
        for group in groups {
            let name = text_at(group, "source")
                .or_else(|| text_at(group, "provider"))
                .unwrap_or_else(|| "未知渠道".to_string());
            let input_tokens = integer_at(group, "input_tokens").unwrap_or(0);
            let output_tokens = integer_at(group, "output_tokens").unwrap_or(0);
            let total_tokens =
                integer_at(group, "total_tokens").unwrap_or(input_tokens + output_tokens);
            if total_tokens <= 0 {
                continue;
            }
            let channel = channels
                .entry(name.clone())
                .or_insert_with(|| UsageChannel {
                    name,
                    input_tokens: 0,
                    output_tokens: 0,
                    total_tokens: 0,
                });
            channel.input_tokens += input_tokens;
            channel.output_tokens += output_tokens;
            channel.total_tokens += total_tokens;
        }
    }
    if channels.is_empty() {
        if let Some(summary) = object_at(root, "summary") {
            let input_tokens = integer_at(summary, "input_tokens").unwrap_or(0);
            let output_tokens = integer_at(summary, "output_tokens").unwrap_or(0);
            let total_tokens =
                integer_at(summary, "total_tokens").unwrap_or(input_tokens + output_tokens);
            if total_tokens > 0 {
                channels.insert(
                    "全部渠道".to_string(),
                    UsageChannel {
                        name: "全部渠道".to_string(),
                        input_tokens,
                        output_tokens,
                        total_tokens,
                    },
                );
            }
        }
    }
    let mut channels = channels.into_values().collect::<Vec<_>>();
    channels.sort_by(|left, right| {
        right
            .total_tokens
            .cmp(&left.total_tokens)
            .then_with(|| left.name.cmp(&right.name))
    });
    channels
}

fn usage_statistics(root: &Value) -> UsageStatistics {
    UsageStatistics {
        cache_creation_tokens: integer_at(root, "cache_creation_tokens"),
        cache_read_tokens: integer_at(root, "cache_read_tokens"),
        input_tokens: integer_at(root, "input_tokens"),
        output_tokens: integer_at(root, "output_tokens"),
        requests: integer_at(root, "requests"),
        total_tokens: integer_at(root, "total_tokens"),
        ..UsageStatistics::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::QuotaLoadState;
    use crate::provider::testing::FakeClient;

    fn config() -> ProviderConfig {
        ProviderConfig {
            id: "cpa".into(),
            name: "CPA".into(),
            provider_type: "cpa-token-usage".into(),
            base_url: "http://127.0.0.1:8317".into(),
            endpoint: "/v0/management/usage".into(),
            api_key: "management-key".into(),
            ..ProviderConfig::default()
        }
    }

    fn total_body() -> String {
        r#"{"generated_at":"2026-11-20T06:00:00Z","summary":{"input_tokens":1000,"output_tokens":500,"total_tokens":2000,"requests":20},"groups":[{"source":"https://api.deepseek.com","input_tokens":700,"output_tokens":300,"total_tokens":1000},{"source":"https://api.deepseek.com","input_tokens":100,"output_tokens":50,"total_tokens":150},{"source":"https://open.bigmodel.cn","input_tokens":500,"output_tokens":350,"total_tokens":850}],"model_series":[{"hour":"2026-11-20T05:00:00Z","model":"deepseek-v4.1-flash","input_tokens":800,"output_tokens":400,"total_tokens":1200},{"hour":"2026-11-20T06:00:00Z","model":"glm-5.3","input_tokens":200,"output_tokens":600,"total_tokens":800}]}"#.to_string()
    }

    fn week_body() -> String {
        r#"{"summary":{"input_tokens":500,"output_tokens":200,"total_tokens":700,"requests":7},"groups":[{"source":"https://api.deepseek.com","input_tokens":500,"output_tokens":200,"total_tokens":700}],"model_series":[{"hour":"2026-11-19T23:00:00Z","model":"deepseek-v4.1-flash","input_tokens":300,"output_tokens":100,"total_tokens":400},{"hour":"2026-11-20T00:00:00Z","model":"deepseek-v4.1-flash","input_tokens":150,"output_tokens":50,"total_tokens":200},{"hour":"2026-11-20T00:00:00Z","model":"glm-5.3","input_tokens":70,"output_tokens":30,"total_tokens":100}]}"#.to_string()
    }

    fn month_body() -> String {
        r#"{"summary":{"input_tokens":800,"output_tokens":400,"total_tokens":1200,"requests":12},"groups":[{"source":"https://api.deepseek.com","input_tokens":800,"output_tokens":400,"total_tokens":1200}],"model_series":[{"hour":"2026-11-20T01:00:00Z","model":"deepseek-v4.1-flash","input_tokens":500,"output_tokens":200,"total_tokens":700},{"hour":"2026-11-20T02:00:00Z","model":"glm-5.3","input_tokens":300,"output_tokens":200,"total_tokens":500}]}"#.to_string()
    }

    #[test]
    fn aggregates_week_month_and_total_usage() {
        let client = FakeClient::new()
            .route("range=7d", 200, week_body())
            .route("range=30d", 200, month_body())
            .route("range=retention", 200, total_body());
        let snapshot = fetch(&client, &config());
        assert_eq!(snapshot.state, QuotaLoadState::Success);
        assert_eq!(snapshot.used_amount, Some(2000.0));
        assert_eq!(snapshot.plan_name.as_deref(), Some("本地 Token 用量"));
        assert_eq!(snapshot.card_variant, CardVariant::CpaUsage);
        assert_eq!(snapshot.channels.len(), 2);
        assert_eq!(snapshot.channels[0].name, "https://api.deepseek.com");
        assert_eq!(snapshot.channels[0].input_tokens, 800);
        assert_eq!(snapshot.channels[0].output_tokens, 350);
        assert_eq!(snapshot.channels[0].total_tokens, 1150);
        assert_eq!(snapshot.channels[1].name, "https://open.bigmodel.cn");
        assert_eq!(snapshot.channels[1].total_tokens, 850);
        assert_eq!(snapshot.cpa_usage_ranges.len(), 3);
        assert_eq!(snapshot.cpa_usage_ranges[0].key, "7d");
        assert_eq!(snapshot.cpa_usage_ranges[0].label, "近 7 天");
        assert_eq!(snapshot.cpa_usage_ranges[0].total_tokens, 700);
        assert_eq!(snapshot.cpa_usage_ranges[1].key, "30d");
        assert_eq!(snapshot.cpa_usage_ranges[1].total_tokens, 1200);
        assert_eq!(snapshot.cpa_usage_ranges[2].key, "all");
        assert_eq!(snapshot.cpa_usage_ranges[2].label, "全部");
        assert_eq!(snapshot.cpa_usage_ranges[2].total_tokens, 2000);
        assert_eq!(snapshot.cpa_usage_ranges[0].points.len(), 1);
        assert_eq!(snapshot.cpa_usage_ranges[0].points[0].label, "11/20 00:00");
        assert_eq!(
            snapshot.cpa_usage_ranges[0].points[0].tooltip,
            "11/20 00:00–12:00"
        );
        assert_eq!(snapshot.cpa_usage_ranges[0].points[0].total_tokens, 700);
        assert_eq!(snapshot.cpa_usage_ranges[0].points[0].models.len(), 2);
        assert_eq!(
            snapshot.cpa_usage_ranges[0].points[0].models[0].model,
            "deepseek-v4.1-flash"
        );
        assert_eq!(
            snapshot.cpa_usage_ranges[0].points[0].models[0].total_tokens,
            600
        );
        assert_eq!(snapshot.cpa_usage_ranges[1].points.len(), 1);
        assert_eq!(snapshot.cpa_usage_ranges[1].points[0].total_tokens, 1200);
        assert_eq!(snapshot.cpa_usage_ranges[2].points.len(), 2);
        assert_eq!(
            snapshot.cpa_usage_ranges[2].points[0].models[0].model,
            "deepseek-v4.1-flash"
        );
        assert_eq!(
            snapshot.cpa_usage_ranges[2].points[0].models[0].total_tokens,
            1200
        );
        assert_eq!(
            snapshot.updated_at,
            DateTime::parse_from_rfc3339("2026-11-20T06:00:00Z")
                .ok()
                .map(|value| value.with_timezone(&Utc))
        );
        let aggregated = snapshot
            .daily_usage
            .iter()
            .find(|day| day.date == chrono::NaiveDate::from_ymd_opt(2026, 11, 20).unwrap())
            .expect("应聚合出 11-20 的每日用量");
        assert_eq!(aggregated.input_tokens, 1000);
        assert_eq!(aggregated.output_tokens, 1000);
        assert_eq!(aggregated.total_tokens, 2000);
        assert!(snapshot.daily_usage.iter().any(|day| {
            day.date == Utc::now().with_timezone(&display_zone()).date_naive()
                && day.total_tokens == 0
        }));

        let requests = client.requests();
        assert!(requests
            .iter()
            .any(|request| request.full_url().contains("range=7d")));
        assert!(requests
            .iter()
            .any(|request| request.full_url().contains("range=30d")));
        assert!(requests
            .iter()
            .any(|request| request.full_url().contains("range=retention")));
        assert!(requests
            .iter()
            .all(|request| request.headers[0].0 == MANAGEMENT_KEY_HEADER));
    }

    #[test]
    fn maps_authentication_failure_to_management_key_message() {
        let client = FakeClient::new().route("range=7d", 401, "");
        assert_eq!(
            fetch(&client, &config()).state,
            QuotaLoadState::Error(AUTH_ERROR_MANAGEMENT_KEY.into())
        );
    }

    #[test]
    fn missing_summary_is_cpa_parsing_error() {
        let client = FakeClient::new()
            .route("range=7d", 200, week_body())
            .route("range=30d", 200, month_body())
            .route("range=retention", 200, "{}");
        assert_eq!(
            fetch(&client, &config()).state,
            QuotaLoadState::Error(CPA_PARSING_ERROR.into())
        );
    }

    fn total_body_without_groups() -> String {
        r#"{"generated_at":"2026-11-20T06:00:00Z","summary":{"input_tokens":1000,"output_tokens":500,"total_tokens":2000,"requests":20},"model_series":[{"hour":"2026-11-20T05:00:00Z","model":"deepseek-v4.1-flash","input_tokens":800,"output_tokens":400,"total_tokens":1200},{"hour":"2026-11-20T06:00:00Z","model":"glm-5.3","input_tokens":200,"output_tokens":600,"total_tokens":800}]}"#.to_string()
    }

    #[test]
    fn falls_back_to_all_channels_without_groups() {
        let client = FakeClient::new()
            .route("range=7d", 200, total_body_without_groups())
            .route("range=30d", 200, total_body_without_groups())
            .route("range=retention", 200, total_body_without_groups());
        let snapshot = fetch(&client, &config());
        assert_eq!(snapshot.channels.len(), 1);
        assert_eq!(snapshot.channels[0].name, "全部渠道");
        assert_eq!(snapshot.channels[0].input_tokens, 1000);
        assert_eq!(snapshot.channels[0].output_tokens, 500);
        assert_eq!(snapshot.channels[0].total_tokens, 2000);
        assert_eq!(snapshot.cpa_usage_ranges.len(), 3);
        assert_eq!(snapshot.cpa_usage_ranges[0].key, "7d");
        assert_eq!(snapshot.cpa_usage_ranges[2].key, "all");
        assert_eq!(snapshot.cpa_usage_ranges[2].channels[0].name, "全部渠道");
    }
}
