use super::*;
use crate::dto::ProviderDraftDto;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;
use token_quota_core::config::{CustomJsonMapping, ProviderConfig};
use token_quota_core::history::NoHistory;

#[derive(Default)]
struct CollectSink(Mutex<Vec<ServiceEvent>>);

impl EventSink for CollectSink {
    fn emit(&self, event: ServiceEvent) {
        self.0.lock().expect("事件锁未被污染").push(event);
    }
}

fn temp_path() -> PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("系统时间有效")
        .as_nanos();
    std::env::temp_dir()
        .join(format!("tqw-service-{}-{unique}", std::process::id()))
        .join("config.json")
}

fn draft(api_key: Option<&str>) -> ProviderDraftDto {
    ProviderDraftDto {
        id: Some("one".into()),
        name: "One".into(),
        provider_type: "onetoken".into(),
        base_url: "https://api.example.com".into(),
        endpoint: "/q".into(),
        api_key: api_key.map(str::to_string),
        user_token: None,
        enabled: Some(true),
        mapping: CustomJsonMapping::default(),
    }
}

fn existing_provider() -> ProviderConfig {
    ProviderConfig {
        id: "one".into(),
        name: "One".into(),
        provider_type: "onetoken".into(),
        base_url: "https://api.example.com".into(),
        endpoint: "/q".into(),
        api_key: "old-secret".into(),
        user_token: "old-platform-token".into(),
        enabled: true,
        mapping: CustomJsonMapping::default(),
    }
}

#[test]
fn empty_key_keeps_existing_secret() {
    let provider =
        resolve_draft(&draft(Some("")), Some(&existing_provider())).expect("应可保留旧密钥");
    assert_eq!(provider.api_key, "old-secret");
}

#[test]
fn empty_key_rejects_new_provider() {
    assert_eq!(
        resolve_draft(&draft(None), None).unwrap_err(),
        "请填写 API Key"
    );
}

#[test]
fn empty_user_token_keeps_existing_platform_token() {
    let provider =
        resolve_draft(&draft(Some("new-key")), Some(&existing_provider())).expect("应可保存");
    assert_eq!(provider.api_key, "new-key");
    assert_eq!(provider.user_token, "old-platform-token");
}

#[test]
fn user_token_is_optional_for_new_provider() {
    let provider = resolve_draft(&draft(Some("new-key")), None).expect("应可保存");
    assert!(provider.user_token.is_empty());
}

#[test]
fn invalid_existing_user_token_is_dropped_when_saving() {
    let mut existing = existing_provider();
    existing.user_token = r#"{"value":null,"__version":"0"}"#.into();
    let provider = resolve_draft(&draft(Some("new-key")), Some(&existing)).expect("应可保存");
    assert!(provider.user_token.is_empty());
}

#[test]
fn invalid_filled_user_token_is_rejected() {
    let mut input = draft(Some("new-key"));
    input.user_token = Some(r#"{"value":null,"__version":"0"}"#.into());
    assert_eq!(
        resolve_draft(&input, None).unwrap_err(),
        "平台 User Token 格式不正确，请重新登录获取"
    );
}

#[test]
fn filled_user_token_replaces_existing_platform_token() {
    let mut input = draft(Some("new-key"));
    input.user_token = Some("  new-platform-token  ".into());
    let provider = resolve_draft(&input, Some(&existing_provider())).expect("应可保存");
    assert_eq!(provider.user_token, "new-platform-token");
}

fn deepseek_draft(api_key: Option<&str>, user_token: Option<&str>) -> ProviderDraftDto {
    ProviderDraftDto {
        id: None,
        name: "DeepSeek".into(),
        provider_type: "custom-json".into(),
        base_url: "https://api.deepseek.com".into(),
        endpoint: "/user/balance".into(),
        api_key: api_key.map(str::to_string),
        user_token: user_token.map(str::to_string),
        enabled: Some(true),
        mapping: CustomJsonMapping {
            remaining_path: Some("balance_infos.0.total_balance".into()),
            ..CustomJsonMapping::default()
        },
    }
}

#[test]
fn deepseek_accepts_token_only_draft() {
    let provider = resolve_draft(&deepseek_draft(None, Some("platform-token")), None)
        .expect("Token-only 应可保存");
    assert!(provider.api_key.is_empty());
    assert_eq!(provider.user_token, "platform-token");
}

#[test]
fn deepseek_requires_api_key_or_user_token() {
    assert_eq!(
        resolve_draft(&deepseek_draft(None, None), None).unwrap_err(),
        "请填写 API Key 或平台 User Token"
    );
}

#[test]
fn deepseek_token_only_edit_allows_changed_base_url() {
    let existing = resolve_draft(&deepseek_draft(None, Some("platform-token")), None)
        .expect("Token-only DeepSeek 应可创建");
    let mut input = deepseek_draft(None, None);
    input.base_url = "https://proxy.example.com".into();

    let provider = resolve_draft(&input, Some(&existing)).expect("修改 Base URL 后应可保存");

    assert_eq!(provider.base_url, "https://proxy.example.com");
    assert_eq!(provider.user_token, "platform-token");
}

#[test]
fn validate_interval_rejects_out_of_range() {
    assert_eq!(
        validate_refresh_interval(0).unwrap_err(),
        "刷新间隔需在 1–60 分钟之间"
    );
    assert_eq!(
        validate_refresh_interval(61).unwrap_err(),
        "刷新间隔需在 1–60 分钟之间"
    );
    assert!(validate_refresh_interval(1).is_ok());
    assert!(validate_refresh_interval(60).is_ok());
}

#[test]
fn refresh_is_not_reentrant() {
    let path = temp_path();
    std::fs::create_dir_all(path.parent().expect("应有父目录")).expect("应可创建目录");
    std::fs::write(
        &path,
        r#"{"refreshIntervalMinutes":5,"providers":[{"id":"one","name":"One","type":"onetoken","baseUrl":"https://api.example.com","endpoint":"/q","apiKey":"key","enabled":true}]}"#,
    )
    .expect("应可写入临时配置");

    let (release_tx, release_rx) = mpsc::channel::<()>();
    let release_rx = Arc::new(Mutex::new(release_rx));
    let refresh: RefreshFn = Arc::new(move |_| {
        let _ = release_rx.lock().expect("释放锁未被污染").recv();
        Vec::new()
    });
    let service = QuotaService::with_refresh_fn(path, refresh, Arc::new(NoHistory));
    let sink: Arc<dyn EventSink> = Arc::new(CollectSink::default());

    assert!(service.refresh(Arc::clone(&sink)));
    assert!(!service.refresh(Arc::clone(&sink)));
    release_tx.send(()).expect("应可释放刷新");
    std::thread::sleep(Duration::from_millis(100));
}

#[test]
fn load_uses_given_config_path() {
    let path = temp_path();
    let service =
        QuotaService::with_refresh_fn(path.clone(), Arc::new(|_| Vec::new()), Arc::new(NoHistory));
    assert_eq!(service.config_path(), path.as_path());
    assert_eq!(service.load().config_path, path.display().to_string());
}
