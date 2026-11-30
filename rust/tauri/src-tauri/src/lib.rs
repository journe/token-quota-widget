pub mod auto_refresh;
pub mod commands;
pub mod dto;
pub mod service;
pub mod state;

use crate::service::QuotaService;
use std::path::PathBuf;
use std::sync::Arc;

pub fn run() {
    let config_path = token_quota_core::config::default_config_path()
        .unwrap_or_else(|| PathBuf::from("config.json"));
    let service = Arc::new(QuotaService::new(config_path));

    tauri::Builder::default()
        .manage(Arc::clone(&service))
        .setup(move |app| {
            auto_refresh::spawn_auto_refresh(app.handle().clone(), Arc::clone(&service));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::quota::get_app_view,
            commands::quota::refresh_now,
            commands::config::add_provider,
            commands::config::update_provider,
            commands::config::delete_provider,
            commands::config::reorder_provider,
            commands::config::set_refresh_interval,
            commands::config::open_config_folder,
            commands::app::get_provider_templates,
            commands::app::get_app_info,
        ])
        .run(tauri::generate_context!())
        .expect("Tauri 应用启动失败");
}
