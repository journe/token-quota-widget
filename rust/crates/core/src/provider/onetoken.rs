use super::http::{HttpClient, HttpRequest};
use super::{
    integer_at, join_url, number_at, object_at, parse_body, text_at, AUTH_ERROR_API_KEY,
    NETWORK_ERROR, PARSING_ERROR,
};
use crate::config::ProviderConfig;
use crate::domain::model::{
    parse_local_date, CardVariant, DailyUsage, QuotaSnapshot, UsageStatistics,
};
use serde_json::Value;

const CURRENCY: &str = "CNY";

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
    let request = HttpRequest::new(join_url(&config.base_url, &config.endpoint))
        .header("Authorization", format!("Bearer {}", config.api_key))
        .query("days", "30")
        .query("timezone", "Asia/Shanghai");
    let response = client
        .execute(&request)
        .map_err(|_| NETWORK_ERROR.to_string())?;
    if response.status == 401 || response.status == 403 {
        return Err(AUTH_ERROR_API_KEY.to_string());
    }
    if !(200..300).contains(&response.status) {
        return Err(NETWORK_ERROR.to_string());
    }
    let root = parse_body(&response.body).ok_or_else(|| PARSING_ERROR.to_string())?;
    build_snapshot(config, &root)
}

fn build_snapshot(config: &ProviderConfig, root: &Value) -> Result<QuotaSnapshot, String> {
    let quota = root.get("quota");
    let usage = root.get("usage");
    let remaining = quota
        .and_then(|quota| number_at(quota, "remaining"))
        .or_else(|| number_at(root, "remaining"));
    let Some(remaining) = remaining.filter(|value| *value >= 0.0) else {
        return Err(PARSING_ERROR.to_string());
    };
    let mut snapshot = QuotaSnapshot::success(&config.id);
    snapshot.remaining_amount = Some(remaining);
    snapshot.used_amount = quota
        .and_then(|quota| number_at(quota, "used"))
        .or_else(|| usage.and_then(|usage| number_at(usage, "total.actual_cost")));
    snapshot.total_amount = quota.and_then(|quota| number_at(quota, "limit"));
    snapshot.currency = Some(CURRENCY.to_string());
    snapshot.today_usage = usage.and_then(|usage| usage_statistics(usage, "today"));
    snapshot.total_usage = usage.and_then(|usage| usage_statistics(usage, "total"));
    snapshot.daily_usage = daily_usage(root);
    snapshot.card_variant = CardVariant::OneToken;
    Ok(snapshot)
}

fn daily_usage(root: &Value) -> Vec<DailyUsage> {
    let Some(entries) = root.get("daily_usage").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut days = entries
        .iter()
        .filter_map(|entry| {
            let date = text_at(entry, "date").and_then(|value| parse_local_date(&value))?;
            let input_tokens = integer_at(entry, "input_tokens").unwrap_or(0);
            let output_tokens = integer_at(entry, "output_tokens").unwrap_or(0);
            let total_tokens =
                integer_at(entry, "total_tokens").unwrap_or(input_tokens + output_tokens);
            let cost = number_at(entry, "actual_cost").or_else(|| number_at(entry, "cost"));
            Some(DailyUsage {
                date,
                input_tokens,
                output_tokens,
                total_tokens,
                cost,
            })
        })
        .collect::<Vec<_>>();
    days.sort_by_key(|day| day.date);
    days
}

fn usage_statistics(root: &Value, key: &str) -> Option<UsageStatistics> {
    let statistics = object_at(root, key)?;
    Some(UsageStatistics {
        actual_cost: number_at(statistics, "actual_cost"),
        cache_creation_tokens: integer_at(statistics, "cache_creation_tokens"),
        cache_read_tokens: integer_at(statistics, "cache_read_tokens"),
        cost: number_at(statistics, "cost"),
        input_tokens: integer_at(statistics, "input_tokens"),
        output_tokens: integer_at(statistics, "output_tokens"),
        requests: integer_at(statistics, "requests"),
        total_tokens: integer_at(statistics, "total_tokens"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::http::HttpResponse;
    use crate::provider::testing::FakeClient;
    use crate::provider::{as_integer, as_number};
    use chrono::NaiveDate;
    use serde_json::json;

    fn config() -> ProviderConfig {
        ProviderConfig {
            id: "one".into(),
            name: "OneToken".into(),
            provider_type: "onetoken".into(),
            base_url: "https://api.example.com/".into(),
            endpoint: "/quota".into(),
            api_key: "secret-key".into(),
            ..ProviderConfig::default()
        }
    }

    #[test]
    fn parses_quota_and_usage() {
        let body = json!({
            "quota": {"remaining": 371.58, "used": 128.42, "limit": 500},
            "usage": {
                "today": {"actual_cost": 1.5, "input_tokens": 860, "total_tokens": 1280, "requests": 12},
                "total": {"actual_cost": 20, "input_tokens": 1280000, "total_tokens": 2000000}
            }
        });
        let client = FakeClient::new().route("/quota", 200, body.to_string());
        let snapshot = fetch(&client, &config());
        assert_eq!(
            snapshot.state,
            crate::domain::model::QuotaLoadState::Success
        );
        assert_eq!(snapshot.remaining_amount, Some(371.58));
        assert_eq!(snapshot.total_amount, Some(500.0));
        assert_eq!(snapshot.currency.as_deref(), Some("CNY"));
        assert_eq!(snapshot.card_variant, CardVariant::OneToken);
        assert_eq!(
            snapshot.today_usage.as_ref().unwrap().total_tokens,
            Some(1280)
        );
        let request = &client.requests()[0];
        assert!(request.full_url().contains("days=30"));
        assert!(request.full_url().contains("timezone=Asia%2FShanghai"));
        assert_eq!(
            request.headers[0],
            ("Authorization".into(), "Bearer secret-key".into())
        );
    }

    #[test]
    fn parses_daily_usage_in_date_order_and_marks_onetoken_variant() {
        let body = json!({
            "remaining": 18.25,
            "daily_usage": [
                {
                    "date": "2026-12-09",
                    "input_tokens": "2000",
                    "output_tokens": "300",
                    "total_tokens": "2300",
                    "actual_cost": 0.23
                },
                {
                    "date": "2026-12-08",
                    "input_tokens": 1000,
                    "output_tokens": 200,
                    "cache_read_tokens": 800,
                    "total_tokens": 2000,
                    "actual_cost": 0.12
                }
            ],
            "usage": {"total": {"actual_cost": 0.35}}
        });
        let client = FakeClient::new().route("/quota", 200, body.to_string());
        let snapshot = fetch(&client, &config());
        assert_eq!(snapshot.card_variant, CardVariant::OneToken);
        assert_eq!(snapshot.daily_usage.len(), 2);
        assert_eq!(
            snapshot.daily_usage[0].date,
            NaiveDate::from_ymd_opt(2026, 12, 8).unwrap()
        );
        assert_eq!(snapshot.daily_usage[0].total_tokens, 2000);
        assert_eq!(snapshot.daily_usage[0].cost, Some(0.12));
        assert_eq!(
            snapshot.daily_usage[1].date,
            NaiveDate::from_ymd_opt(2026, 12, 9).unwrap()
        );
        assert_eq!(snapshot.daily_usage[1].input_tokens, 2000);
        assert_eq!(snapshot.daily_usage[1].total_tokens, 2300);
    }

    #[test]
    fn maps_authentication_and_network_errors() {
        let unauthorized = FakeClient::new().route("/quota", 401, "");
        assert_eq!(
            fetch(&unauthorized, &config()).state,
            crate::domain::model::QuotaLoadState::Error(AUTH_ERROR_API_KEY.into())
        );
        let offline = FakeClient::new().error("/quota", "timeout");
        assert_eq!(
            fetch(&offline, &config()).state,
            crate::domain::model::QuotaLoadState::Error(NETWORK_ERROR.into())
        );
    }

    #[test]
    fn rejects_missing_or_negative_remaining() {
        let missing = FakeClient::new().route("/quota", 200, r#"{"quota":{}}"#);
        assert_eq!(
            fetch(&missing, &config()).state,
            crate::domain::model::QuotaLoadState::Error(PARSING_ERROR.into())
        );
        let negative = FakeClient::new().route("/quota", 200, r#"{"remaining":-1}"#);
        assert_eq!(
            fetch(&negative, &config()).state,
            crate::domain::model::QuotaLoadState::Error(PARSING_ERROR.into())
        );
    }

    #[test]
    fn accepts_string_numbers() {
        let client = FakeClient::new().route("/quota", 200, r#"{"remaining":"12.5"}"#);
        assert_eq!(fetch(&client, &config()).remaining_amount, Some(12.5));
        assert_eq!(as_integer(&Value::String("42".into())), Some(42));
        assert_eq!(as_number(&Value::String("1.5".into())), Some(1.5));
        assert_eq!(
            HttpResponse {
                status: 200,
                body: String::new()
            }
            .status,
            200
        );
    }
}
