use crate::desktop::shell::open_config_folder;
use crate::desktop::window::{show_main, toggle_main};
use crate::service::QuotaService;
use crate::state::TauriEventSink;
use std::sync::Arc;
#[cfg(target_os = "macos")]
use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuEvent};
#[cfg(target_os = "windows")]
use tauri::tray::{MouseButton, MouseButtonState};
use tauri::tray::{TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

const MENU_TOGGLE: &str = "tray.toggle";
const MENU_REFRESH: &str = "tray.refresh";
const MENU_SETTINGS: &str = "tray.settings";
const MENU_OPEN_CONFIG: &str = "tray.open-config";
const MENU_QUIT: &str = "tray.quit";

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text(MENU_TOGGLE, "显示/隐藏")
        .text(MENU_REFRESH, "立即刷新")
        .text(MENU_SETTINGS, "设置")
        .text(MENU_OPEN_CONFIG, "打开配置目录")
        .separator()
        .text(MENU_QUIT, "退出")
        .build()?;

    let builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("Token 额度面板")
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(handle_menu_event)
        .on_tray_icon_event(handle_tray_event);

    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(tray_icon());
    #[cfg(not(target_os = "macos"))]
    let builder = if let Some(icon) = app.default_window_icon() {
        builder.icon(icon.clone())
    } else {
        builder
    };

    builder.build(app)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn tray_icon() -> Image<'static> {
    Image::new_owned(include_bytes!("../../icons/tray.rgba").to_vec(), 44, 44)
}

fn handle_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        MENU_TOGGLE => toggle_main(app),
        MENU_REFRESH => {
            let service = app.state::<Arc<QuotaService>>().inner().clone();
            service.refresh(Arc::new(TauriEventSink::new(app.clone())));
        }
        MENU_SETTINGS => {
            show_main(app);
            let _ = app.emit("app://open-settings", ());
        }
        MENU_OPEN_CONFIG => {
            if let Err(error) = open_config_folder(app) {
                eprintln!("打开配置目录失败: {error}");
            }
        }
        MENU_QUIT => app.exit(0),
        _ => {}
    }
}

fn handle_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    #[cfg(target_os = "windows")]
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        toggle_main(tray.app_handle());
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (tray, event);
}
