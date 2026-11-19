use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WidgetConfig {
    pub refresh_interval_minutes: i64,
    pub providers: Vec<ProviderConfig>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: String,
    pub enabled: bool,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            provider_type: String::new(),
            enabled: true,
        }
    }
}

impl WidgetConfig {
    pub fn provider_names(&self) -> Vec<&str> {
        self.providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| !provider.id.trim().is_empty())
            .filter(|provider| !provider.name.trim().is_empty())
            .filter(|provider| !provider.provider_type.trim().is_empty())
            .map(|provider| provider.name.trim())
            .collect()
    }
}

pub fn parse_config(input: &str) -> Result<WidgetConfig, String> {
    serde_json::from_str(input).map_err(|error| error.to_string())
}

pub fn load_config(path: &Path) -> Option<WidgetConfig> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_config(&text).ok())
}

pub fn default_config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|root| root.join("TokenQuotaWidget").join("config.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_camel_case_config_and_filters_enabled_providers() {
        let config = parse_config(
            r#"{
              "refreshIntervalMinutes": 5,
              "providers": [
                {"id":"one","name":"OneToken","type":"onetoken","enabled":true,"apiKey":"secret"},
                {"id":"off","name":"停用供应商","type":"custom-json","enabled":false}
              ]
            }"#,
        )
        .expect("配置应可解析");

        assert_eq!(config.refresh_interval_minutes, 5);
        assert_eq!(config.provider_names(), vec!["OneToken"]);
    }

    #[test]
    fn rejects_invalid_json_without_leaking_secrets() {
        let error = parse_config("{ not-json }").expect_err("非法 JSON 应失败");
        assert!(!error.contains("secret"));
    }
}
