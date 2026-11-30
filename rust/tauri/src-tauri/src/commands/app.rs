use crate::dto::TemplateDto;
use crate::service::QuotaService;
use serde::Serialize;
use std::sync::Arc;
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub version: String,
    pub config_path: String,
}

#[tauri::command]
pub fn get_provider_templates(service: State<'_, Arc<QuotaService>>) -> Vec<TemplateDto> {
    service.templates()
}

#[tauri::command]
pub fn get_app_info(service: State<'_, Arc<QuotaService>>) -> AppInfoDto {
    AppInfoDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        config_path: service.config_path().display().to_string(),
    }
}
