pub mod cpa;
pub mod custom;
pub mod deepseek;
pub mod http;
pub mod onetoken;
pub mod repository;
#[cfg(test)]
pub mod testing;
pub mod zai;

use crate::config::ProviderConfig;
use crate::domain::model::QuotaSnapshot;
use http::HttpClient;
use serde_json::Value;

pub const AUTH_ERROR_API_KEY: &str = "认证失败，请检查 API Key";
pub const AUTH_ERROR_MANAGEMENT_KEY: &str = "认证失败，请检查管理密钥";
pub const NETWORK_ERROR: &str = "网络请求失败";
pub const PARSING_ERROR: &str = "接口响应无法解析";
pub const CPA_PARSING_ERROR: &str = "CPA 用量响应无法解析";

pub fn fetch_provider(client: &dyn HttpClient, config: &ProviderConfig) -> QuotaSnapshot {
    if !config.user_token.trim().is_empty() && deepseek::handles(config) {
        return deepseek::fetch(client, config);
    }
    match config.provider_type.as_str() {
        "onetoken" => onetoken::fetch(client, config),
        "zai-coding-plan" => zai::fetch(client, config),
        "cpa-token-usage" => cpa::fetch(client, config),
        "custom-json" => custom::fetch(client, config),
        other => QuotaSnapshot::error(&config.id, format!("未知供应商类型：{other}")),
    }
}

pub fn join_url(base_url: &str, endpoint: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    let endpoint = endpoint.trim().trim_start_matches('/');
    if endpoint.is_empty() {
        base.to_string()
    } else {
        format!("{base}/{endpoint}")
    }
}

pub fn parse_body(body: &str) -> Option<Value> {
    serde_json::from_str(body).ok()
}

pub fn value_at<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = root;
    for key in path.split('.') {
        current = match current {
            Value::Object(map) => map.get(key)?,
            Value::Array(items) => items.get(key.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

pub fn as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

pub fn as_integer(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|value| value as i64)),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

pub fn as_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.trim().to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

pub fn number_at(root: &Value, path: &str) -> Option<f64> {
    value_at(root, path).and_then(as_number)
}

pub fn integer_at(root: &Value, path: &str) -> Option<i64> {
    value_at(root, path).and_then(as_integer)
}

pub fn text_at(root: &Value, path: &str) -> Option<String> {
    value_at(root, path).and_then(as_text)
}

pub fn object_at<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let value = value_at(root, path)?;
    value.is_object().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_base_and_endpoint_without_duplicate_slashes() {
        assert_eq!(
            join_url("https://example.com/", "/api/quota"),
            "https://example.com/api/quota"
        );
    }

    #[test]
    fn traverses_nested_paths_and_arrays() {
        let root = parse_body(r#"{"data":{"items":[{"remaining":"12.5"}]}}"#).unwrap();
        assert_eq!(number_at(&root, "data.items.0.remaining"), Some(12.5));
        assert_eq!(text_at(&root, "data.items.0.missing"), None);
    }
}
