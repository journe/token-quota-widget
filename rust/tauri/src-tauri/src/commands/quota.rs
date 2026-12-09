use crate::dto::{AppViewDto, DailyUsageDto};
use crate::service::QuotaService;
use crate::state::TauriEventSink;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshStartedDto {
    pub started: bool,
}

#[tauri::command]
pub fn get_app_view(service: State<'_, Arc<QuotaService>>) -> AppViewDto {
    service.load()
}

#[tauri::command]
pub fn refresh_now(app: AppHandle, service: State<'_, Arc<QuotaService>>) -> RefreshStartedDto {
    let started = service.refresh(Arc::new(TauriEventSink::new(app)));
    RefreshStartedDto { started }
}

/// 按需读取最近 30 天之外的冷历史；常规启动与刷新不会加载它。
#[tauri::command]
pub fn load_archive_usage(
    provider_id: String,
    service: State<'_, Arc<QuotaService>>,
) -> Vec<DailyUsageDto> {
    service
        .archive_usage(&provider_id)
        .iter()
        .map(DailyUsageDto::from)
        .collect()
}
