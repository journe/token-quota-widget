use tauri::AppHandle;

/// Windows 上同步命令创建 WebView 会死锁，因此转到异步阻塞线程执行。
#[tauri::command]
pub async fn open_deepseek_login(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || crate::desktop::open_login(&app))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn close_deepseek_login(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || crate::desktop::close_login(&app)).await;
}
