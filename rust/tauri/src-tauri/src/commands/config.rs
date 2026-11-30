use crate::dto::{AppViewDto, ProviderDraftDto};
use crate::service::QuotaService;
use crate::state::TauriEventSink;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn add_provider(
    app: AppHandle,
    service: State<'_, Arc<QuotaService>>,
    draft: ProviderDraftDto,
) -> Result<AppViewDto, String> {
    service.add_provider(draft, Arc::new(TauriEventSink::new(app)))
}

#[tauri::command]
pub fn update_provider(
    app: AppHandle,
    service: State<'_, Arc<QuotaService>>,
    draft: ProviderDraftDto,
) -> Result<AppViewDto, String> {
    service.update_provider(draft, Arc::new(TauriEventSink::new(app)))
}

#[tauri::command]
pub fn delete_provider(
    app: AppHandle,
    service: State<'_, Arc<QuotaService>>,
    id: String,
) -> Result<AppViewDto, String> {
    service.delete_provider(&id, Arc::new(TauriEventSink::new(app)))
}

#[tauri::command]
pub fn reorder_provider(
    app: AppHandle,
    service: State<'_, Arc<QuotaService>>,
    from: usize,
    to: usize,
) -> Result<AppViewDto, String> {
    service.reorder_provider(from, to, Arc::new(TauriEventSink::new(app)))
}

#[tauri::command]
pub fn set_refresh_interval(
    app: AppHandle,
    service: State<'_, Arc<QuotaService>>,
    minutes: i64,
) -> Result<AppViewDto, String> {
    service.set_refresh_interval(minutes, Arc::new(TauriEventSink::new(app)))
}

#[tauri::command]
pub fn open_config_folder(service: State<'_, Arc<QuotaService>>) -> Result<(), String> {
    let directory = service
        .config_path()
        .parent()
        .ok_or_else(|| "无法定位配置目录".to_string())?;
    crate::desktop::open_folder(directory)
}
