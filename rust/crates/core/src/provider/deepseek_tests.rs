use super::*;
use crate::config::CustomJsonMapping;
use crate::domain::model::QuotaLoadState;
use crate::provider::testing::FakeClient;
use chrono::Days;

const API_KEY: &str = "api-key";
const USER_TOKEN: &str = "platform-token";

fn config() -> ProviderConfig {
    ProviderConfig {
        id: "deepseek".into(),
        name: "DeepSeek".into(),
        provider_type: "custom-json".into(),
        base_url: "https://api.deepseek.com".into(),
        endpoint: "/user/balance".into(),
        api_key: API_KEY.into(),
        user_token: USER_TOKEN.into(),
        mapping: CustomJsonMapping {
            remaining_path: Some("balance_infos.0.total_balance".into()),
            currency_path: Some("balance_infos.0.currency".into()),
            ..CustomJsonMapping::default()
        },
        ..ProviderConfig::default()
    }
}

fn timestamps() -> (i64, i64) {
    let zone = display_zone();
    let today = Utc::now().with_timezone(&zone).date_naive();
    let yesterday = today.checked_sub_days(Days::new(1)).expect("应有昨天");
    let moment = |date: chrono::NaiveDate| {
        zone.from_local_datetime(&date.and_hms_opt(12, 0, 0).unwrap())
            .single()
            .unwrap()
            .timestamp()
    };
    (moment(today), moment(yesterday))
}

fn amount_body() -> String {
    let (today, yesterday) = timestamps();
    format!(
        r#"{{"code":0,"data":{{"biz_code":0,"biz_data":{{"series":[{{"model":"deepseek-flash","buckets":[
        {{"time":{today},"usage":{{"PROMPT_CACHE_HIT_TOKEN":"100","PROMPT_CACHE_MISS_TOKEN":50,"RESPONSE_TOKEN":25,"REQUEST":2}}}},
        {{"time":{yesterday},"usage":{{"PROMPT_CACHE_HIT_TOKEN":"1000","PROMPT_CACHE_MISS_TOKEN":500,"RESPONSE_TOKEN":250,"REQUEST":20}}}}
        ]}}]}}}}}}"#
    )
}

fn cost_body() -> String {
    let (today, yesterday) = timestamps();
    format!(
        r#"{{"code":0,"data":{{"biz_code":0,"biz_data":{{"data":[{{"currency":"CNY","series":[{{"model":"deepseek-flash","buckets":[
        {{"time":{today},"cost":"0.12"}},
        {{"time":{yesterday},"cost":"1.50"}}
        ]}}]}}]}}}}}}"#
    )
}

fn balance_body() -> &'static str {
    r#"{"is_available":true,"balance_infos":[{"currency":"CNY","total_balance":"99.50","granted_balance":"0.00","topped_up_balance":"99.50"}]}"#
}

#[test]
fn handles_deepseek_after_base_url_changes() {
    assert!(handles(&config()));
    assert!(handles(&ProviderConfig {
        base_url: "https://proxy.example.com".into(),
        ..config()
    }));
    assert!(!handles(&ProviderConfig {
        base_url: "https://proxy.example.com".into(),
        endpoint: "/v1/quota".into(),
        user_token: String::new(),
        mapping: crate::config::CustomJsonMapping {
            remaining_path: Some("data.remaining".into()),
            ..Default::default()
        },
        ..config()
    }));
}

#[test]
fn aggregates_today_and_last_30_days_from_platform_series() {
    let client = FakeClient::new()
        .route("by_api_key/amount", 200, amount_body())
        .route("by_api_key/cost", 200, cost_body())
        .route("/user/balance", 200, balance_body());
    let snapshot = fetch(&client, &config());

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::DeepSeekPlatform);
    assert_eq!(snapshot.plan_name.as_deref(), Some("DeepSeek 平台用量"));
    assert_eq!(snapshot.remaining_amount, Some(99.5));
    assert_eq!(snapshot.currency.as_deref(), Some("CNY"));

    let today = snapshot.today_usage.as_ref().unwrap();
    assert_eq!(today.input_tokens, Some(150));
    assert_eq!(today.output_tokens, Some(25));
    assert_eq!(today.total_tokens, Some(175));
    assert_eq!(today.requests, Some(2));
    assert_eq!(today.actual_cost, Some(0.12));

    let period = snapshot.total_usage.as_ref().unwrap();
    assert_eq!(period.input_tokens, Some(1650));
    assert_eq!(period.output_tokens, Some(275));
    assert_eq!(period.total_tokens, Some(1925));
    assert_eq!(period.requests, Some(22));
    assert_eq!(period.actual_cost, Some(1.62));
    assert_eq!(snapshot.used_amount, Some(1925.0));

    let daily = &snapshot.daily_usage;
    assert_eq!(daily.len(), 30);
    let today_entry = daily.last().expect("应有今日数据");
    assert_eq!(today_entry.input_tokens, 150);
    assert_eq!(today_entry.output_tokens, 25);
    assert_eq!(today_entry.total_tokens, 175);
    assert_eq!(today_entry.cost, Some(0.12));
    let yesterday_entry = &daily[daily.len() - 2];
    assert_eq!(yesterday_entry.input_tokens, 1500);
    assert_eq!(yesterday_entry.output_tokens, 250);
    assert_eq!(yesterday_entry.total_tokens, 1750);
    assert_eq!(yesterday_entry.cost, Some(1.50));
    assert_eq!(daily[0].total_tokens, 0);
    assert_eq!(daily[0].cost, Some(0.0));

    let requests = client.requests();
    let platform: Vec<_> = requests
        .iter()
        .filter(|request| request.url.contains("platform.deepseek.com"))
        .collect();
    assert_eq!(platform.len(), 2);
    assert!(platform.iter().all(|request| {
        request
            .headers
            .iter()
            .any(|(name, value)| name == "Authorization" && value == "Bearer platform-token")
    }));
    assert!(platform
        .iter()
        .all(|request| request.full_url().contains("tz=28800")));
    assert!(requests.iter().any(|request| {
        request.url.contains("api.deepseek.com")
            && request
                .headers
                .iter()
                .any(|(name, value)| name == "Authorization" && value == "Bearer api-key")
    }));
}

#[test]
fn strips_a_pasted_bearer_prefix_from_the_platform_token() {
    let client = FakeClient::new()
        .route("by_api_key/amount", 200, amount_body())
        .route("by_api_key/cost", 200, cost_body())
        .route("/user/balance", 200, balance_body());
    let mut provider = config();
    provider.user_token = "Bearer platform-token".into();
    let _ = fetch(&client, &provider);
    let request = client
        .requests()
        .into_iter()
        .find(|request| request.url.contains("by_api_key/amount"))
        .expect("应请求平台用量");
    assert!(request
        .headers
        .iter()
        .any(|(name, value)| name == "Authorization" && value == "Bearer platform-token"));
}

#[test]
fn falls_back_to_balance_when_platform_token_is_rejected() {
    let client = FakeClient::new().route("by_api_key/amount", 401, "").route(
        "/user/balance",
        200,
        balance_body(),
    );
    let snapshot = fetch(&client, &config());

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::Default);
    assert_eq!(snapshot.remaining_amount, Some(99.5));
    assert_eq!(
        snapshot.warning.as_deref(),
        Some("DeepSeek 平台令牌认证失败，请重新登录获取，已回退到 API Key 余额数据")
    );
    assert!(client
        .requests()
        .iter()
        .any(|request| request.url.contains("/user/balance")));
}

#[test]
fn falls_back_to_balance_when_platform_payload_is_unexpected() {
    let client = FakeClient::new()
        .route("by_api_key/amount", 200, "{}")
        .route("by_api_key/cost", 200, "{}")
        .route("/user/balance", 200, balance_body());
    let snapshot = fetch(&client, &config());

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::Default);
    assert_eq!(snapshot.remaining_amount, Some(99.5));
    assert_eq!(
        snapshot.warning.as_deref(),
        Some("DeepSeek 平台用量响应格式异常，已回退到 API Key 余额数据")
    );
}

#[test]
fn token_only_provider_uses_platform_without_balance_request() {
    let client = FakeClient::new()
        .route("by_api_key/amount", 200, amount_body())
        .route("by_api_key/cost", 200, cost_body());
    let mut provider = config();
    provider.api_key.clear();
    let snapshot = crate::provider::fetch_provider(&client, &provider);

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::DeepSeekPlatform);
    assert_eq!(snapshot.remaining_amount, None);
    assert!(client
        .requests()
        .iter()
        .all(|request| request.url.contains("platform.deepseek.com")));
}

#[test]
fn token_only_provider_reports_auth_failure_without_fallback() {
    let client = FakeClient::new().route("by_api_key/amount", 401, "");
    let mut provider = config();
    provider.api_key.clear();
    let snapshot = crate::provider::fetch_provider(&client, &provider);

    assert_eq!(
        snapshot.state,
        QuotaLoadState::Error("DeepSeek 平台令牌认证失败，请重新登录获取".into())
    );
    assert!(snapshot.warning.is_none());
    assert!(client
        .requests()
        .iter()
        .all(|request| request.url.contains("platform.deepseek.com")));
}

#[test]
fn token_only_provider_reports_http_failure() {
    let client = FakeClient::new().route("by_api_key/amount", 500, "");
    let mut provider = config();
    provider.api_key.clear();
    let snapshot = fetch(&client, &provider);

    assert_eq!(
        snapshot.state,
        QuotaLoadState::Error("DeepSeek 平台用量接口返回 HTTP 500".into())
    );
}

#[test]
fn token_only_provider_reports_network_failure() {
    let client = FakeClient::new().error("by_api_key/amount", "timeout");
    let mut provider = config();
    provider.api_key.clear();
    let snapshot = fetch(&client, &provider);

    assert_eq!(
        snapshot.state,
        QuotaLoadState::Error("无法连接 DeepSeek 平台用量接口，请检查网络".into())
    );
}

#[test]
fn token_only_provider_reports_invalid_envelope() {
    let client = FakeClient::new().route(
        "by_api_key/amount",
        200,
        r#"{"code":40003,"msg":"Authorization Failed (invalid token)","data":null}"#,
    );
    let mut provider = config();
    provider.api_key.clear();
    let snapshot = fetch(&client, &provider);

    assert_eq!(
        snapshot.state,
        QuotaLoadState::Error("DeepSeek 平台令牌认证失败，请重新登录获取".into())
    );
}

#[test]
fn api_key_fallback_warns_when_platform_returns_http_error() {
    let client = FakeClient::new().route("by_api_key/amount", 500, "").route(
        "/user/balance",
        200,
        balance_body(),
    );
    let snapshot = fetch(&client, &config());

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::Default);
    assert_eq!(
        snapshot.warning.as_deref(),
        Some("DeepSeek 平台用量接口返回 HTTP 500，已回退到 API Key 余额数据")
    );
}

#[test]
fn platform_usage_survives_balance_failure() {
    let client = FakeClient::new()
        .route("by_api_key/amount", 200, amount_body())
        .route("by_api_key/cost", 200, cost_body())
        .route("/user/balance", 500, "");
    let snapshot = fetch(&client, &config());

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::DeepSeekPlatform);
    assert_eq!(snapshot.remaining_amount, None);
}

#[test]
fn provider_without_user_token_uses_only_balance() {
    let client = FakeClient::new().route("/user/balance", 200, balance_body());
    let mut provider = config();
    provider.user_token.clear();
    let snapshot = crate::provider::fetch_provider(&client, &provider);

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::Default);
    assert!(client
        .requests()
        .iter()
        .all(|request| request.url.contains("api.deepseek.com")));
}

#[test]
fn storage_wrapper_token_falls_back_to_balance_without_platform_requests() {
    let client = FakeClient::new().route("/user/balance", 200, balance_body());
    let mut provider = config();
    provider.user_token = r#"{"value":null,"__version":"0"}"#.into();
    let snapshot = crate::provider::fetch_provider(&client, &provider);

    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.card_variant, CardVariant::Default);
    assert!(client
        .requests()
        .iter()
        .all(|request| request.url.contains("api.deepseek.com")));
}
