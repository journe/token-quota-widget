use super::http::{HttpClient, HttpRequest};
use super::{
    join_url, number_at, parse_body, text_at, AUTH_ERROR_API_KEY, NETWORK_ERROR, PARSING_ERROR,
};
use crate::config::ProviderConfig;
use crate::domain::model::{parse_local_date, QuotaSnapshot};
use serde_json::Value;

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
        .header("Authorization", format!("Bearer {}", config.api_key));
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
    let mapping = &config.mapping;
    let remaining = mapping
        .remaining_path
        .as_deref()
        .and_then(|path| number_at(root, path))
        .ok_or_else(|| PARSING_ERROR.to_string())?;
    let mut snapshot = QuotaSnapshot::success(&config.id);
    snapshot.remaining_amount = Some(remaining);
    snapshot.used_amount = mapping
        .used_path
        .as_deref()
        .and_then(|path| number_at(root, path));
    snapshot.total_amount = mapping
        .total_path
        .as_deref()
        .and_then(|path| number_at(root, path));
    snapshot.currency = mapping
        .currency_path
        .as_deref()
        .and_then(|path| text_at(root, path));
    snapshot.expires_at = mapping
        .expires_at_path
        .as_deref()
        .and_then(|path| text_at(root, path))
        .and_then(|value| parse_local_date(&value));
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::QuotaLoadState;
    use crate::provider::testing::FakeClient;

    fn config() -> ProviderConfig {
        ProviderConfig {
            id: "custom".into(),
            name: "自建".into(),
            provider_type: "custom-json".into(),
            base_url: "https://custom.example.com".into(),
            endpoint: "/v1/quota".into(),
            api_key: "secret-key".into(),
            mapping: crate::config::CustomJsonMapping {
                remaining_path: Some("data.accounts.0.remaining".into()),
                used_path: Some("data.accounts.0.used".into()),
                total_path: Some("data.accounts.0.total".into()),
                currency_path: Some("data.currency".into()),
                expires_at_path: Some("data.expiresAt".into()),
            },
            ..ProviderConfig::default()
        }
    }

    #[test]
    fn parses_nested_mapping_paths() {
        let body = r#"{"data":{"currency":"USD","expiresAt":"2026-12-31","accounts":[{"remaining":12.5,"used":7.5,"total":20}]}}"#;
        let client = FakeClient::new().route("/v1/quota", 200, body);
        let snapshot = fetch(&client, &config());
        assert_eq!(snapshot.state, QuotaLoadState::Success);
        assert_eq!(snapshot.remaining_amount, Some(12.5));
        assert_eq!(snapshot.used_amount, Some(7.5));
        assert_eq!(snapshot.total_amount, Some(20.0));
        assert_eq!(snapshot.currency.as_deref(), Some("USD"));
        assert_eq!(
            snapshot.expires_at,
            crate::domain::model::parse_local_date("2026-12-31")
        );
    }

    #[test]
    fn missing_remaining_path_is_parsing_error() {
        let client = FakeClient::new().route("/v1/quota", 200, r#"{"data":{}}"#);
        assert_eq!(
            fetch(&client, &config()).state,
            QuotaLoadState::Error(PARSING_ERROR.into())
        );
    }

    #[test]
    fn maps_authentication_failure() {
        let client = FakeClient::new().route("/v1/quota", 403, "");
        assert_eq!(
            fetch(&client, &config()).state,
            QuotaLoadState::Error(AUTH_ERROR_API_KEY.into())
        );
    }

    #[test]
    fn invalid_expiry_is_ignored() {
        let body = r#"{"data":{"expiresAt":"31/12/2026","accounts":[{"remaining":1}]}}"#;
        let client = FakeClient::new().route("/v1/quota", 200, body);
        assert_eq!(fetch(&client, &config()).expires_at, None);
    }
}
