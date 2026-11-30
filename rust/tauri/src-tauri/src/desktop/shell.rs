use crate::service::QuotaService;
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

pub fn open_config_folder(app: &AppHandle) -> Result<(), String> {
    let service = app.state::<Arc<QuotaService>>();
    let directory = service
        .config_path()
        .parent()
        .ok_or_else(|| "无法定位配置目录".to_string())?;
    open_folder(directory)
}

pub fn open_folder(path: &Path) -> Result<(), String> {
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
