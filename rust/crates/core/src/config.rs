use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub const MIN_REFRESH_MINUTES: i64 = 1;
pub const MAX_REFRESH_MINUTES: i64 = 60;
pub const DEEP_SEEK_BASE_URL: &str = "https://api.deepseek.com";
const DEEP_SEEK_ENDPOINT: &str = "/user/balance";
const DEEP_SEEK_REMAINING_PATH: &str = "balance_infos.0.total_balance";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct WidgetConfig {
    pub refresh_interval_minutes: i64,
    pub providers: Vec<ProviderConfig>,
}

impl Default for WidgetConfig {
    fn default() -> Self {
        Self {
            refresh_interval_minutes: 5,
            providers: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: String,
    pub base_url: String,
    pub endpoint: String,
    pub api_key: String,
    pub user_token: String,
    pub enabled: bool,
    pub mapping: CustomJsonMapping,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            provider_type: String::new(),
            base_url: String::new(),
            endpoint: String::new(),
            api_key: String::new(),
            user_token: String::new(),
            enabled: true,
            mapping: CustomJsonMapping::default(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomJsonMapping {
    pub remaining_path: Option<String>,
    pub used_path: Option<String>,
    pub total_path: Option<String>,
    pub currency_path: Option<String>,
    pub expires_at_path: Option<String>,
}

impl ProviderConfig {
    pub fn has_required_fields(&self) -> bool {
        !self.id.trim().is_empty()
            && !self.name.trim().is_empty()
            && !self.provider_type.trim().is_empty()
    }

    pub fn is_deepseek(&self) -> bool {
        if self.provider_type != "custom-json" {
            return false;
        }
        let normalized_base = self.base_url.trim().trim_end_matches('/');
        let is_official_base = normalized_base.eq_ignore_ascii_case(DEEP_SEEK_BASE_URL);
        let is_balance_template = self.endpoint.trim().trim_end_matches('/') == DEEP_SEEK_ENDPOINT
            && self.mapping.remaining_path.as_deref() == Some(DEEP_SEEK_REMAINING_PATH);
        is_official_base || is_balance_template || !self.user_token.trim().is_empty()
    }

    pub fn is_complete_for_type(&self) -> bool {
        if self.name.trim().is_empty() {
            return false;
        }
        let has_api_key = !self.api_key.trim().is_empty();
        let has_user_token = self.is_deepseek() && !self.user_token.trim().is_empty();
        if !has_api_key && !has_user_token {
            return false;
        }
        match self.provider_type.as_str() {
            "custom-json" => {
                if self.is_deepseek() && !has_api_key && has_user_token {
                    true
                } else {
                    !self.base_url.trim().is_empty()
                        && !self.endpoint.trim().is_empty()
                        && self
                            .mapping
                            .remaining_path
                            .as_deref()
                            .is_some_and(|path| !path.trim().is_empty())
                }
            }
            "zai-coding-plan" | "onetoken" | "cpa-token-usage" => {
                !self.base_url.trim().is_empty() && !self.endpoint.trim().is_empty()
            }
            _ => false,
        }
    }
}

impl WidgetConfig {
    pub fn normalized(&self) -> Self {
        let duplicates = self.duplicate_provider_ids();
        let providers = self
            .providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| provider.has_required_fields())
            .filter(|provider| !duplicates.contains(&provider.id))
            .cloned()
            .collect();
        Self {
            refresh_interval_minutes: self
                .refresh_interval_minutes
                .clamp(MIN_REFRESH_MINUTES, MAX_REFRESH_MINUTES),
            providers,
        }
    }

    pub fn validate(&self) -> Vec<String> {
        let mut issues = Vec::new();
        if self.refresh_interval_minutes < MIN_REFRESH_MINUTES {
            issues.push(format!("刷新间隔不能小于 {MIN_REFRESH_MINUTES} 分钟"));
        }
        if self.refresh_interval_minutes > MAX_REFRESH_MINUTES {
            issues.push(format!("刷新间隔不能大于 {MAX_REFRESH_MINUTES} 分钟"));
        }
        for provider in self
            .providers
            .iter()
            .filter(|provider| !provider.has_required_fields())
        {
            let fallback = if provider.id.trim().is_empty() {
                "未命名"
            } else {
                provider.id.trim()
            };
            let name = if provider.name.trim().is_empty() {
                fallback
            } else {
                provider.name.trim()
            };
            issues.push(format!("供应商配置不完整：{name}"));
        }
        let mut duplicates = self
            .duplicate_provider_ids()
            .into_iter()
            .collect::<Vec<_>>();
        duplicates.sort();
        for id in duplicates {
            issues.push(format!("供应商 id 重复：{id}"));
        }
        issues
    }

    pub fn provider_names(&self) -> Vec<&str> {
        self.providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| provider.has_required_fields())
            .map(|provider| provider.name.trim())
            .collect()
    }

    fn duplicate_provider_ids(&self) -> HashSet<String> {
        let mut seen = HashSet::new();
        let mut duplicates = HashSet::new();
        for provider in &self.providers {
            if provider.id.trim().is_empty() {
                continue;
            }
            if !seen.insert(provider.id.clone()) {
                duplicates.insert(provider.id.clone());
            }
        }
        duplicates
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    NotFound(PathBuf),
    ReadFailed(String),
    WriteFailed(String),
    ParseFailed(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(path) => write!(formatter, "未找到配置文件：{}", path.display()),
            Self::ReadFailed(message) => write!(formatter, "读取配置文件失败：{message}"),
            Self::WriteFailed(message) => write!(formatter, "写入配置文件失败：{message}"),
            Self::ParseFailed(message) => write!(formatter, "配置文件格式错误：{message}"),
        }
    }
}

pub fn parse_config(input: &str) -> Result<WidgetConfig, String> {
    serde_json::from_str(input).map_err(|error| error.to_string())
}

pub fn load_config(path: &Path) -> Result<WidgetConfig, ConfigError> {
    if !path.exists() {
        return Err(ConfigError::NotFound(path.to_path_buf()));
    }
    let text = std::fs::read_to_string(path)
        .map_err(|error| ConfigError::ReadFailed(error.to_string()))?;
    parse_config(&text).map_err(ConfigError::ParseFailed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Unix,
}

pub fn default_config_path() -> Option<PathBuf> {
    default_config_path_from(current_platform(), |key| std::env::var_os(key))
}

pub fn default_config_path_from(
    platform: Platform,
    env: impl Fn(&str) -> Option<OsString>,
) -> Option<PathBuf> {
    if let Some(path) = env("TOKENQUOTA_CONFIG") {
        return Some(PathBuf::from(path));
    }
    config_root_from(platform, env).map(|root| root.join("config.json"))
}

pub fn config_root() -> Option<PathBuf> {
    config_root_from(current_platform(), |key| std::env::var_os(key))
}

pub fn config_root_from(
    platform: Platform,
    env: impl Fn(&str) -> Option<OsString>,
) -> Option<PathBuf> {
    match platform {
        Platform::Windows => env("APPDATA")
            .map(PathBuf::from)
            .map(|root| root.join("TokenQuotaWidget")),
        Platform::MacOs => env("HOME")
            .map(PathBuf::from)
            .map(|home| home.join("Library/Application Support/TokenQuotaWidget")),
        Platform::Unix => env("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .map(|root| root.join("token-quota-widget"))
            .or_else(|| {
                env("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".config/token-quota-widget"))
            }),
    }
}

fn current_platform() -> Platform {
    #[cfg(target_os = "windows")]
    {
        Platform::Windows
    }
    #[cfg(target_os = "macos")]
    {
        Platform::MacOs
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Platform::Unix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_CONFIG: &str = r#"{
      "refreshIntervalMinutes": 5,
      "providers": [
        {"id":"one","name":"OneToken","type":"onetoken","baseUrl":"https://api.example.com","endpoint":"/quota","apiKey":"secret","enabled":true},
        {"id":"off","name":"停用供应商","type":"custom-json","enabled":false},
        {"id":"custom","name":"自建","type":"custom-json","baseUrl":"https://c.example.com","endpoint":"/q","apiKey":"k","enabled":true,"mapping":{"remainingPath":"data.remaining","usedPath":"data.used","totalPath":"data.total","currencyPath":"data.currency","expiresAtPath":"data.expiresAt"}}
      ]
    }"#;

    #[test]
    fn parses_camel_case_config_and_filters_disabled_providers() {
        let config = parse_config(FULL_CONFIG).expect("配置应可解析");
        assert_eq!(config.refresh_interval_minutes, 5);
        assert_eq!(config.providers.len(), 3);
        let normalized = config.normalized();
        assert_eq!(normalized.providers.len(), 2);
        assert_eq!(normalized.providers[1].provider_type, "custom-json");
        assert_eq!(
            normalized.providers[1].mapping.remaining_path.as_deref(),
            Some("data.remaining")
        );
    }

    #[test]
    fn applies_default_values_for_missing_fields() {
        let config = parse_config("{}").expect("空对象应使用默认值");
        assert_eq!(config.refresh_interval_minutes, 5);
        assert!(config.providers.is_empty());
        let provider = ProviderConfig::default();
        assert!(provider.enabled);
        assert_eq!(provider.mapping.remaining_path, None);
    }

    #[test]
    fn parses_optional_deepseek_user_token() {
        let config = parse_config(
            r#"{"providers":[{"id":"ds","name":"DeepSeek","type":"custom-json","baseUrl":"https://api.deepseek.com","endpoint":"/user/balance","apiKey":"k","userToken":"platform-secret"}]}"#,
        )
        .expect("配置应可解析");
        assert_eq!(config.providers[0].user_token, "platform-secret");

        let legacy = parse_config(
            r#"{"providers":[{"id":"ds","name":"DeepSeek","type":"custom-json","apiKey":"k"}]}"#,
        )
        .expect("旧配置应兼容");
        assert!(legacy.providers[0].user_token.is_empty());
    }

    #[test]
    fn deepseek_accepts_api_key_or_user_token() {
        let config = parse_config(
            r#"{"providers":[
                {"id":"key","name":"Key","type":"custom-json","baseUrl":"https://api.deepseek.com","endpoint":"/user/balance","apiKey":"k","mapping":{"remainingPath":"balance_infos.0.total_balance"}},
                {"id":"token","name":"Token","type":"custom-json","baseUrl":"https://api.deepseek.com","userToken":"platform-secret"},
                {"id":"none","name":"None","type":"custom-json","baseUrl":"https://api.deepseek.com","endpoint":"/user/balance","mapping":{"remainingPath":"balance_infos.0.total_balance"}}
            ]}"#,
        )
        .expect("配置应可解析");
        assert!(config.providers[0].is_complete_for_type());
        assert!(config.providers[1].is_complete_for_type());
        assert!(!config.providers[2].is_complete_for_type());
    }

    #[test]
    fn rejects_invalid_json_without_leaking_secrets() {
        let error = parse_config("{ not-json secret }").expect_err("非法 JSON 应失败");
        assert!(!error.contains("secret"));
        assert!(!error.contains("apiKey"));
    }

    #[test]
    fn clamps_refresh_interval_and_filters_duplicate_ids() {
        let config = parse_config(
            r#"{"refreshIntervalMinutes":0,"providers":[
                {"id":"dup","name":"A","type":"onetoken"},
                {"id":"dup","name":"B","type":"onetoken"},
                {"id":"ok","name":"C","type":"onetoken"}
            ]}"#,
        )
        .expect("配置应可解析");

        let normalized = config.normalized();
        assert_eq!(normalized.refresh_interval_minutes, 1);
        assert_eq!(normalized.providers.len(), 1);
        assert_eq!(normalized.providers[0].id, "ok");
    }

    #[test]
    fn validates_interval_incomplete_provider_and_duplicate_ids() {
        let config = WidgetConfig {
            refresh_interval_minutes: 61,
            providers: vec![
                ProviderConfig {
                    id: "dup".into(),
                    name: "A".into(),
                    provider_type: "onetoken".into(),
                    ..ProviderConfig::default()
                },
                ProviderConfig {
                    id: "dup".into(),
                    name: "B".into(),
                    provider_type: "onetoken".into(),
                    ..ProviderConfig::default()
                },
                ProviderConfig {
                    id: "bad".into(),
                    name: "".into(),
                    provider_type: "".into(),
                    ..ProviderConfig::default()
                },
            ],
        };
        let issues = config.validate();
        assert!(issues.iter().any(|issue| issue.contains("不能大于 60")));
        assert!(issues
            .iter()
            .any(|issue| issue.contains("供应商 id 重复：dup")));
        assert!(issues
            .iter()
            .any(|issue| issue.contains("供应商配置不完整")));
    }

    #[test]
    fn filters_providers_without_required_fields() {
        let config = parse_config(
            r#"{"providers":[{"id":"","name":"X","type":"onetoken"},{"id":"y","name":" ","type":"onetoken"}]}"#,
        )
        .expect("配置应可解析");
        assert!(config.normalized().providers.is_empty());
    }
    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<std::ffi::OsString> {
        let map = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), std::ffi::OsString::from(value)))
            .collect::<std::collections::HashMap<_, _>>();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn config_root_uses_appdata_on_windows() {
        let root = config_root_from(
            Platform::Windows,
            env(&[("APPDATA", r"C:\Users\me\AppData\Roaming")]),
        )
        .expect("应可解析 Windows 配置根目录");
        assert_eq!(
            root,
            PathBuf::from(r"C:\Users\me\AppData\Roaming\TokenQuotaWidget")
        );
    }

    #[test]
    fn config_root_uses_application_support_on_macos() {
        let root = config_root_from(Platform::MacOs, env(&[("HOME", "/Users/me")]))
            .expect("应可解析 macOS 配置根目录");
        assert_eq!(
            root,
            PathBuf::from("/Users/me/Library/Application Support/TokenQuotaWidget")
        );
    }

    #[test]
    fn config_root_uses_xdg_on_unix() {
        let root = config_root_from(
            Platform::Unix,
            env(&[("XDG_CONFIG_HOME", "/home/me/.config")]),
        )
        .expect("应可解析 XDG 配置根目录");
        assert_eq!(root, PathBuf::from("/home/me/.config/token-quota-widget"));
    }

    #[test]
    fn config_root_falls_back_to_home_config_on_unix() {
        let root = config_root_from(Platform::Unix, env(&[("HOME", "/home/me")]))
            .expect("应可回退到 HOME/.config");
        assert_eq!(root, PathBuf::from("/home/me/.config/token-quota-widget"));
    }

    #[test]
    fn config_path_env_override_wins() {
        let path = default_config_path_from(
            Platform::Windows,
            env(&[
                ("TOKENQUOTA_CONFIG", r"C:\temp\c.json"),
                ("APPDATA", r"C:\Users\me\AppData\Roaming"),
            ]),
        )
        .expect("应使用环境变量覆盖路径");
        assert_eq!(path, PathBuf::from(r"C:\temp\c.json"));
    }
}
