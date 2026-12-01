use super::*;
use crate::dto::ProviderDraftDto;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;
use token_quota_core::config::{CustomJsonMapping, ProviderConfig};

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
    let service = QuotaService::with_refresh_fn(path, refresh);
    let sink: Arc<dyn EventSink> = Arc::new(CollectSink::default());

    assert!(service.refresh(Arc::clone(&sink)));
    assert!(!service.refresh(Arc::clone(&sink)));
    release_tx.send(()).expect("应可释放刷新");
    std::thread::sleep(Duration::from_millis(100));
}

#[test]
fn load_uses_given_config_path() {
    let path = temp_path();
    let service = QuotaService::with_refresh_fn(path.clone(), Arc::new(|_| Vec::new()));
    assert_eq!(service.config_path(), path.as_path());
    assert_eq!(service.load().config_path, path.display().to_string());
}
