use crate::service::QuotaService;
use crate::state::TauriEventSink;
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;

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
