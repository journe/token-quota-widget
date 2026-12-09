use crate::service::QuotaService;
use crate::state::TauriEventSink;
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;

/// 启动后只做周期检查，不立即请求接口。
pub fn spawn_auto_refresh(app: AppHandle, service: Arc<QuotaService>) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(30)).await;
            if service.should_auto_refresh() {
                service.refresh(Arc::new(TauriEventSink::new(app.clone())));
            }
        }
    });
}
