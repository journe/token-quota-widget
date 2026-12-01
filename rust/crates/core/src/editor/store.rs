use crate::config::{ConfigError, WidgetConfig};
use std::path::Path;

pub fn save_config(path: &Path, config: &WidgetConfig) -> Result<(), ConfigError> {
    let text = serde_json::to_string_pretty(config)
        .map_err(|error| ConfigError::ParseFailed(error.to_string()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| ConfigError::WriteFailed(error.to_string()))?;
    }
    std::fs::write(path, text).map_err(|error| ConfigError::WriteFailed(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{parse_config, CustomJsonMapping, ProviderConfig, WidgetConfig};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_config_path() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("系统时间有效")
            .as_nanos();
        std::env::temp_dir()
            .join(format!("tqw-test-{}-{unique}", std::process::id()))
            .join("nested")
            .join("config.json")
    }

    #[test]
    fn saves_config_and_creates_parent_directories() {
        let path = temp_config_path();
        let config = WidgetConfig {
            refresh_interval_minutes: 10,
            providers: vec![ProviderConfig {
                id: "provider-main".into(),
                name: "供应商".into(),
                provider_type: "custom-json".into(),
                base_url: "https://api.example.com".into(),
                endpoint: "/quota".into(),
                api_key: "local-only-key".into(),
                mapping: CustomJsonMapping {
                    remaining_path: Some("data.remaining".into()),
                    currency_path: Some("data.currency".into()),
                    ..CustomJsonMapping::default()
                },
                ..ProviderConfig::default()
            }],
        };

        save_config(&path, &config).expect("配置应可保存");
        let loaded = crate::config::load_config(&path).expect("配置应可重新读取");
        assert_eq!(loaded, config);

        let text = std::fs::read_to_string(&path).expect("应可读取文件");
        assert!(text.contains("\"refreshIntervalMinutes\": 10"));
        assert!(text.contains("\"type\": \"custom-json\""));
        assert!(text.contains("\"remainingPath\": \"data.remaining\""));
        assert!(!text.contains("providerType"));

        let parent = path.parent().expect("应有父目录").to_path_buf();
        let _ = std::fs::remove_dir_all(parent.parent().expect("应有根目录"));
    }

    #[test]
    fn overwrites_existing_config_without_losing_provider_fields() {
        let path = temp_config_path();
        let first = parse_config(
            r#"{"refreshIntervalMinutes":5,"providers":[{"id":"a","name":"A","type":"onetoken","baseUrl":"https://a.example.com","endpoint":"/q","apiKey":"k"}]}"#,
        )
        .expect("初始配置有效");
        save_config(&path, &first).expect("首次保存成功");

        let second = WidgetConfig {
            refresh_interval_minutes: 15,
            providers: vec![ProviderConfig {
                id: "b".into(),
                name: "B".into(),
                provider_type: "custom-json".into(),
                base_url: "https://b.example.com".into(),
                endpoint: "/quota".into(),
                api_key: "k2".into(),
                enabled: false,
                mapping: CustomJsonMapping {
                    remaining_path: Some("remaining".into()),
                    ..CustomJsonMapping::default()
                },
                ..ProviderConfig::default()
            }],
        };
        save_config(&path, &second).expect("覆盖保存成功");
        assert_eq!(crate::config::load_config(&path).expect("应可读取"), second);

        let parent = path.parent().expect("应有父目录").to_path_buf();
        let _ = std::fs::remove_dir_all(parent.parent().expect("应有根目录"));
    }
}
