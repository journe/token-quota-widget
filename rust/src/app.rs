use crate::ui;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use token_quota_rust::config::{
    default_config_path, load_config, WidgetConfig, MAX_REFRESH_MINUTES, MIN_REFRESH_MINUTES,
};
use token_quota_rust::domain::model::QuotaSnapshot;
use token_quota_rust::model::AppState;
use token_quota_rust::provider::http::UreqClient;
use token_quota_rust::provider::repository::QuotaRepository;

const DEMO_REFRESH_DELAY: Duration = Duration::from_millis(600);

pub struct QuotaApp {
    state: AppState,
    config: Option<WidgetConfig>,
    repository: Option<Arc<QuotaRepository>>,
    receiver: Option<Receiver<Vec<QuotaSnapshot>>>,
    config_dir: Option<PathBuf>,
    last_refresh_finished: Instant,
    demo_refresh_started: Option<Instant>,
}

impl QuotaApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let config_path = default_config_path();
        let path_text = config_path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "未找到 %APPDATA%".to_string());
        let config_dir = config_path
            .as_ref()
            .and_then(|path| path.parent().map(std::path::Path::to_path_buf));
        let force_demo = std::env::args().any(|arg| arg == "--demo");

        let mut app = if force_demo {
            Self {
                state: AppState::demo(path_text),
                config: None,
                repository: None,
                receiver: None,
                config_dir,
                last_refresh_finished: Instant::now(),
                demo_refresh_started: None,
            }
        } else {
            match config_path.as_deref().map(load_config) {
                Some(Ok(config)) => Self {
                    state: AppState::from_config(&config, path_text),
                    config: Some(config),
                    repository: Some(Arc::new(QuotaRepository::new(UreqClient::shared()))),
                    receiver: None,
                    config_dir,
                    last_refresh_finished: Instant::now(),
                    demo_refresh_started: None,
                },
                Some(Err(error)) => Self {
                    state: AppState::config_error(path_text, error.to_string()),
                    config: None,
                    repository: None,
                    receiver: None,
                    config_dir,
                    last_refresh_finished: Instant::now(),
                    demo_refresh_started: None,
                },
                None => Self {
                    state: AppState::config_error(
                        path_text,
                        "未找到 %APPDATA%，无法定位配置目录".to_string(),
                    ),
                    config: None,
                    repository: None,
                    receiver: None,
                    config_dir,
                    last_refresh_finished: Instant::now(),
                    demo_refresh_started: None,
                },
            }
        };

        if app.repository.is_some() {
            app.start_refresh(ctx);
        }
        app
    }

    fn start_refresh(&mut self, ctx: &egui::Context) {
        if self.state.refreshing {
            return;
        }
        if self.state.using_demo_data {
            self.state.mark_refreshing();
            self.demo_refresh_started = Some(Instant::now());
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let (Some(config), Some(repository)) = (self.config.clone(), self.repository.as_ref())
        else {
            return;
        };
        let (sender, receiver) = mpsc::channel();
        let repository = Arc::clone(repository);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let snapshots = repository.refresh_all(&config);
            let _ = sender.send(snapshots);
            ctx.request_repaint();
        });
        self.state.mark_refreshing();
        self.receiver = Some(receiver);
    }

    fn poll_refresh(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(snapshots) => {
                self.state.apply_snapshots(&snapshots);
                self.finish_refresh();
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            Err(TryRecvError::Disconnected) => {
                self.finish_refresh();
            }
        }
    }

    fn finish_refresh(&mut self) {
        self.state.finish_refresh();
        self.receiver = None;
        self.last_refresh_finished = Instant::now();
    }

    fn poll_demo_refresh(&mut self, ctx: &egui::Context) {
        let Some(started) = self.demo_refresh_started else {
            return;
        };
        if started.elapsed() >= DEMO_REFRESH_DELAY {
            self.state.finish_refresh();
            self.demo_refresh_started = None;
            self.last_refresh_finished = Instant::now();
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn auto_refresh_interval(&self) -> Option<Duration> {
        let config = self.config.as_ref()?;
        let minutes = config
            .refresh_interval_minutes
            .clamp(MIN_REFRESH_MINUTES, MAX_REFRESH_MINUTES);
        Some(Duration::from_secs(minutes as u64 * 60))
    }

    fn poll_auto_refresh(&mut self, ctx: &egui::Context) {
        let Some(interval) = self.auto_refresh_interval() else {
            return;
        };
        let elapsed = self.last_refresh_finished.elapsed();
        if self.receiver.is_none() && !self.state.refreshing && elapsed >= interval {
            self.start_refresh(ctx);
        }
        let remaining = interval.saturating_sub(self.last_refresh_finished.elapsed());
        ctx.request_repaint_after(remaining.min(Duration::from_secs(30)));
    }

    fn open_config_folder(&self) {
        let Some(directory) = self.config_dir.as_ref() else {
            return;
        };
        let _ = std::fs::create_dir_all(directory);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("explorer")
                .arg(directory)
                .creation_flags(0x08000000)
                .spawn();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = std::process::Command::new("xdg-open")
                .arg(directory)
                .spawn();
        }
    }
}

impl eframe::App for QuotaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_refresh(ctx);
        self.poll_demo_refresh(ctx);
        self.poll_auto_refresh(ctx);

        let action = ui::show_quota_panel(ctx, &self.state);
        if action.refresh {
            self.start_refresh(ctx);
        }
        if action.open_config_folder {
            self.open_config_folder();
        }
    }
}
