use super::http::{HttpClient, HttpRequest};
use super::{
    integer_at, join_url, number_at, object_at, parse_body, text_at, value_at, AUTH_ERROR_API_KEY,
    NETWORK_ERROR, PARSING_ERROR,
};
use crate::config::ProviderConfig;
use crate::domain::model::{QuotaDetail, QuotaSnapshot, QuotaWindow};
use chrono::{DateTime, Utc};
use serde_json::Value;

const TOKENS_LIMIT: &str = "TOKENS_LIMIT";
const CREDIT_LIMIT: &str = "CREDIT_LIMIT";
const TIME_LIMIT: &str = "TIME_LIMIT";
const FIVE_HOUR_UNIT: i64 = 3;
const WEEKLY_UNIT: i64 = 6;
const SUBSCRIPTION_PATH: &str = "/api/biz/subscription/list";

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
    let origin = origin(&config.base_url).ok_or_else(|| NETWORK_ERROR.to_string())?;
    let authorization = authorization(config);
    let quota_root = get_json(client, &join_url(&origin, &config.endpoint), &authorization)?;
    let data = object_at(&quota_root, "data").ok_or_else(|| PARSING_ERROR.to_string())?;
    let limits = value_at(data, "limits")
        .and_then(Value::as_array)
        .ok_or_else(|| PARSING_ERROR.to_string())?;
    let objects = limits
        .iter()
        .filter(|limit| limit.is_object())
        .collect::<Vec<_>>();
    let five_hour =
        find_limit(&objects, FIVE_HOUR_UNIT).ok_or_else(|| PARSING_ERROR.to_string())?;
    let weekly = find_limit(&objects, WEEKLY_UNIT).ok_or_else(|| PARSING_ERROR.to_string())?;
    let mcp = objects
        .iter()
        .find(|limit| text_at(limit, "type").as_deref() == Some(TIME_LIMIT))
        .copied();
    let subscription = get_json(
        client,
        &format!("{origin}{SUBSCRIPTION_PATH}"),
        &authorization,
    )
    .ok();
    let plan_name = subscription
        .as_ref()
        .and_then(|root| text_at(root, "data.0.productName"))
        .or_else(|| text_at(data, "level"));

    let mut snapshot = QuotaSnapshot::success(&config.id);
    snapshot.remaining_amount = Some(100.0 - number_at(weekly, "percentage").unwrap_or(0.0));
    snapshot.total_amount = Some(100.0);
    snapshot.plan_name = plan_name;
    snapshot
        .quota_windows
        .push(to_window(five_hour, "5 小时限额"));
    snapshot.quota_windows.push(to_window(weekly, "周限额"));
    if let Some(mcp) = mcp {
        snapshot.quota_windows.push(to_window(mcp, "MCP 工具额度"));
    }
    Ok(snapshot)
}

fn get_json(client: &dyn HttpClient, url: &str, authorization: &str) -> Result<Value, String> {
    let request = HttpRequest::new(url).header("Authorization", authorization);
    let response = client
        .execute(&request)
        .map_err(|_| NETWORK_ERROR.to_string())?;
    if response.status == 401 || response.status == 403 {
        return Err(AUTH_ERROR_API_KEY.to_string());
    }
    if !(200..300).contains(&response.status) {
        return Err(NETWORK_ERROR.to_string());
    }
    let root = parse_body(&response.body).ok_or_else(|| NETWORK_ERROR.to_string())?;
    let code = integer_at(&root, "code");
    if code == Some(401) || code == Some(1001) {
        return Err(AUTH_ERROR_API_KEY.to_string());
    }
    if code != Some(200) {
        return Err(NETWORK_ERROR.to_string());
    }
    Ok(root)
}

fn find_limit<'a>(limits: &[&'a Value], unit: i64) -> Option<&'a Value> {
    limits.iter().copied().find(|limit| {
        let kind = text_at(limit, "type");
        (kind.as_deref() == Some(TOKENS_LIMIT) || kind.as_deref() == Some(CREDIT_LIMIT))
            && integer_at(limit, "unit") == Some(unit)
    })
}

fn to_window(limit: &Value, label: &str) -> QuotaWindow {
    QuotaWindow {
        label: label.to_string(),
        used_percentage: number_at(limit, "percentage"),
        resets_at: number_at(limit, "nextResetTime")
            .map(|milliseconds| milliseconds as i64)
            .and_then(DateTime::<Utc>::from_timestamp_millis),
        used_amount: number_at(limit, "currentValue"),
        total_amount: number_at(limit, "usage"),
        details: value_at(limit, "usageDetails")
            .and_then(Value::as_array)
            .map(|details| {
                details
                    .iter()
                    .filter_map(|detail| {
                        Some(QuotaDetail {
                            model_code: text_at(detail, "modelCode")?,
                            usage: integer_at(detail, "usage"),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn origin(base_url: &str) -> Option<String> {
    let (scheme, rest) = base_url.trim().split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?.trim();
    if scheme.is_empty() || authority.is_empty() {
        None
    } else {
        Some(format!("{scheme}://{authority}"))
    }
}

fn authorization(config: &ProviderConfig) -> String {
    let host = origin(&config.base_url)
        .and_then(|origin| {
            origin
                .split_once("://")
                .map(|(_, authority)| authority.to_string())
        })
        .and_then(|authority| authority.split(':').next().map(str::to_string))
        .unwrap_or_default();
    if host.ends_with("bigmodel.cn") {
        config.api_key.clone()
    } else {
        format!("Bearer {}", config.api_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::QuotaLoadState;
    use crate::provider::testing::FakeClient;

    fn config(base_url: &str) -> ProviderConfig {
        ProviderConfig {
            id: "zai".into(),
            name: "z.ai".into(),
            provider_type: "zai-coding-plan".into(),
            base_url: base_url.into(),
            endpoint: "/api/monitor/usage/quota/limit".into(),
            api_key: "secret-key".into(),
            ..ProviderConfig::default()
        }
    }

    fn quota_body() -> String {
        r#"{"code":200,"data":{"level":"Pro","limits":[
            {"type":"TOKENS_LIMIT","unit":3,"percentage":30,"nextResetTime":1790000000000},
            {"type":"CREDIT_LIMIT","unit":6,"percentage":12.5,"nextResetTime":1791000000000},
            {"type":"TIME_LIMIT","percentage":5,"usageDetails":[{"modelCode":"search","usage":42}]}
        ]}}"#
            .to_string()
    }

    #[test]
    fn builds_snapshot_with_limit_windows() {
        let client = FakeClient::new()
            .route("/api/monitor/usage/quota/limit", 200, quota_body())
            .route("/api/biz/subscription/list", 500, "");
        let snapshot = fetch(&client, &config("https://api.example.com"));
        assert_eq!(snapshot.state, QuotaLoadState::Success);
        assert_eq!(snapshot.remaining_amount, Some(87.5));
        assert_eq!(snapshot.plan_name.as_deref(), Some("Pro"));
        assert_eq!(snapshot.quota_windows.len(), 3);
        assert_eq!(snapshot.quota_windows[0].label, "5 小时限额");
        assert_eq!(snapshot.quota_windows[1].used_percentage, Some(12.5));
        assert_eq!(snapshot.quota_windows[2].details[0].usage, Some(42));
    }

    #[test]
    fn maps_http_and_business_code_authentication_errors() {
        let http = FakeClient::new().route("/api/monitor", 401, "");
        assert_eq!(
            fetch(&http, &config("https://api.example.com")).state,
            QuotaLoadState::Error(AUTH_ERROR_API_KEY.into())
        );
        let business = FakeClient::new().route("/api/monitor", 200, r#"{"code":1001}"#);
        assert_eq!(
            fetch(&business, &config("https://api.example.com")).state,
            QuotaLoadState::Error(AUTH_ERROR_API_KEY.into())
        );
    }

    #[test]
    fn missing_weekly_limit_is_parsing_error() {
        let body =
            r#"{"code":200,"data":{"limits":[{"type":"TOKENS_LIMIT","unit":3,"percentage":20}]}}"#;
        let client = FakeClient::new().route("/api/monitor", 200, body);
        assert_eq!(
            fetch(&client, &config("https://api.example.com")).state,
            QuotaLoadState::Error(PARSING_ERROR.into())
        );
    }

    #[test]
    fn uses_product_name_and_bigmodel_authorization() {
        let client = FakeClient::new()
            .route("/api/monitor", 200, quota_body())
            .route(
                "/api/biz/subscription/list",
                200,
                r#"{"code":200,"data":[{"productName":"GLM Coding Pro"}]}"#,
            );
        let snapshot = fetch(&client, &config("https://open.bigmodel.cn"));
        assert_eq!(snapshot.plan_name.as_deref(), Some("GLM Coding Pro"));
        let requests = client.requests();
        assert!(requests.iter().all(|request| {
            request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "secret-key")
        }));
    }
}
