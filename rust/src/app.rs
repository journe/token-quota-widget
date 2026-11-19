use crate::ui;
use std::time::{Duration, Instant};
use token_quota_rust::config::{default_config_path, load_config};
use token_quota_rust::model::AppState;

pub struct QuotaApp {
    state: AppState,
    refresh_started: Option<Instant>,
}

impl QuotaApp {
    pub fn new() -> Self {
        let config_path = default_config_path();
        let path_text = config_path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "未找到 %APPDATA%".to_string());

        let force_demo = std::env::args().any(|arg| arg == "--demo");
        let state = if force_demo {
            AppState::demo(path_text.clone())
        } else {
            config_path
                .as_deref()
                .and_then(load_config)
                .map(|config| AppState::from_config(&config, path_text.clone()))
                .unwrap_or_else(|| AppState::demo(path_text))
        };

        Self {
            state,
            refresh_started: None,
        }
    }
}

impl eframe::App for QuotaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(started_at) = self.refresh_started {
            if started_at.elapsed() >= Duration::from_millis(700) {
                self.state.finish_refresh(started_at);
                self.refresh_started = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        let refresh = ui::show_quota_panel(ctx, &self.state);
        if refresh && self.refresh_started.is_none() {
            self.state.refresh();
            self.refresh_started = Some(Instant::now());
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}
