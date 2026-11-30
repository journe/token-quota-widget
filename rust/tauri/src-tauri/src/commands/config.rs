use crate::dto::{AppViewDto, ProviderDraftDto};
use crate::service::QuotaService;
use crate::state::TauriEventSink;
use std::path::Path;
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
    open_folder(directory)
}

fn open_folder(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| error.to_string())?;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .arg(path)
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
