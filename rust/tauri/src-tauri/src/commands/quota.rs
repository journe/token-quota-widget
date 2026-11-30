use crate::dto::AppViewDto;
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
