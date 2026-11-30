use super::http::{HttpClient, HttpRequest};
use super::{integer_at, join_url, object_at, parse_body, text_at};
use super::{AUTH_ERROR_MANAGEMENT_KEY, CPA_PARSING_ERROR, NETWORK_ERROR};
use crate::config::ProviderConfig;
use crate::domain::model::{display_zone, QuotaSnapshot, UsageStatistics};
use chrono::{DateTime, SecondsFormat, TimeZone, Utc};
use serde_json::Value;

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
    let zone = display_zone();
    let local_now = now.with_timezone(&zone);
    let start = local_now
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|naive| zone.from_local_datetime(&naive).single())
        .ok_or_else(|| NETWORK_ERROR.to_string())?;
    let start_text = start
        .with_timezone(&Utc)
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let end_text = now.to_rfc3339_opts(SecondsFormat::Secs, true);

    let today = request_stats(
        client,
        config,
        "custom",
        Some((start_text.as_str(), end_text.as_str())),
    )?;
    let total = request_stats(client, config, "retention", None)?;
    let today_summary =
        object_at(&today, "summary").ok_or_else(|| CPA_PARSING_ERROR.to_string())?;
    let total_summary =
        object_at(&total, "summary").ok_or_else(|| CPA_PARSING_ERROR.to_string())?;
    let total_usage = usage_statistics(total_summary);

    let mut snapshot = QuotaSnapshot::success(&config.id);
    snapshot.used_amount = total_usage.total_tokens.map(|value| value as f64);
    snapshot.plan_name = Some(LOCAL_USAGE_PLAN.to_string());
    snapshot.today_usage = Some(usage_statistics(today_summary));
    snapshot.total_usage = Some(total_usage);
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
    window: Option<(&str, &str)>,
) -> Result<Value, String> {
    let mut request = HttpRequest::new(join_url(&config.base_url, &config.endpoint))
        .header(MANAGEMENT_KEY_HEADER, config.api_key.clone())
        .query("range", range);
    if let Some((start, end)) = window {
        request = request.query("start", start).query("end", end);
    }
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

    fn today_body() -> String {
        r#"{"summary":{"input_tokens":100,"output_tokens":50,"total_tokens":200,"requests":2}}"#
            .to_string()
    }

    fn total_body() -> String {
        r#"{"generated_at":"2026-11-20T06:00:00Z","summary":{"input_tokens":1000,"output_tokens":500,"total_tokens":2000,"requests":20}}"#.to_string()
    }

    #[test]
    fn aggregates_today_and_total_usage() {
        let client = FakeClient::new()
            .route("range=custom", 200, today_body())
            .route("range=retention", 200, total_body());
        let snapshot = fetch(&client, &config());
        assert_eq!(snapshot.state, QuotaLoadState::Success);
        assert_eq!(snapshot.used_amount, Some(2000.0));
        assert_eq!(snapshot.plan_name.as_deref(), Some("本地 Token 用量"));
        assert_eq!(
            snapshot.today_usage.as_ref().unwrap().total_tokens,
            Some(200)
        );
        assert_eq!(
            snapshot.updated_at,
            DateTime::parse_from_rfc3339("2026-11-20T06:00:00Z")
                .ok()
                .map(|value| value.with_timezone(&Utc))
        );
        let requests = client.requests();
        assert!(requests
            .iter()
            .all(|request| request.headers[0].0 == MANAGEMENT_KEY_HEADER));
        assert!(requests
            .iter()
            .any(|request| request.full_url().contains("range=custom")));
        assert!(requests
            .iter()
            .any(|request| request.full_url().contains("start=")));
    }

    #[test]
    fn maps_authentication_failure_to_management_key_message() {
        let client = FakeClient::new().route("range=custom", 401, "");
        assert_eq!(
            fetch(&client, &config()).state,
            QuotaLoadState::Error(AUTH_ERROR_MANAGEMENT_KEY.into())
        );
    }

    #[test]
    fn missing_summary_is_cpa_parsing_error() {
        let client = FakeClient::new().route("range=custom", 200, "{}").route(
            "range=retention",
            200,
            total_body(),
        );
        assert_eq!(
            fetch(&client, &config()).state,
            QuotaLoadState::Error(CPA_PARSING_ERROR.into())
        );
    }
}
