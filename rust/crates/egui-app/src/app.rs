use crate::ui;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Instant;
use token_quota_core::config::{default_config_path, load_config, ConfigError, WidgetConfig};
use token_quota_core::domain::model::QuotaSnapshot;
use token_quota_core::editor::EditorState;
use token_quota_core::model::AppState;
use token_quota_core::provider::http::UreqClient;
use token_quota_core::provider::repository::QuotaRepository;
use token_quota_core::service::RefreshTimer;

mod actions;
mod folder;
mod refresh;

struct DeleteTarget {
    provider_id: String,
    provider_name: String,
}

pub struct QuotaApp {
    state: AppState,
    config: Option<WidgetConfig>,
    config_path: Option<PathBuf>,
    repository: Option<Arc<QuotaRepository>>,
    receiver: Option<Receiver<Vec<QuotaSnapshot>>>,
    config_dir: Option<PathBuf>,
    refresh_timer: RefreshTimer,
    demo_refresh_started: Option<Instant>,
    editor: Option<EditorState>,
    delete_target: Option<DeleteTarget>,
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
        let repository = Arc::new(QuotaRepository::new(UreqClient::shared()));

        let mut app = if force_demo {
            Self {
                state: AppState::demo(path_text),
                config: None,
                config_path,
                repository: None,
                receiver: None,
                config_dir,
                refresh_timer: RefreshTimer::new(),
                demo_refresh_started: None,
                editor: None,
                delete_target: None,
            }
        } else {
            match config_path.as_deref().map(load_config) {
                Some(Ok(config)) => {
                    let config = config.normalized();
                    Self {
                        state: AppState::from_config(&config, path_text),
                        config: Some(config),
                        config_path,
                        repository: Some(Arc::clone(&repository)),
                        receiver: None,
                        config_dir,
                        refresh_timer: RefreshTimer::new(),
                        demo_refresh_started: None,
                        editor: None,
                        delete_target: None,
                    }
                }
                Some(Err(ConfigError::NotFound(_))) => {
                    let config = WidgetConfig::default();
                    Self {
                        state: AppState::from_config(&config, path_text),
                        config: Some(config),
                        config_path,
                        repository: Some(Arc::clone(&repository)),
                        receiver: None,
                        config_dir,
                        refresh_timer: RefreshTimer::new(),
                        demo_refresh_started: None,
                        editor: None,
                        delete_target: None,
                    }
                }
                Some(Err(error)) => Self {
                    state: AppState::config_error(path_text, error.to_string()),
                    config: None,
                    config_path,
                    repository: None,
                    receiver: None,
                    config_dir,
                    refresh_timer: RefreshTimer::new(),
                    demo_refresh_started: None,
                    editor: None,
                    delete_target: None,
                },
                None => Self {
                    state: AppState::config_error(
                        path_text,
                        "未找到 %APPDATA%，无法定位配置目录".to_string(),
                    ),
                    config: None,
                    config_path: None,
                    repository: None,
                    receiver: None,
                    config_dir: None,
                    refresh_timer: RefreshTimer::new(),
                    demo_refresh_started: None,
                    editor: None,
                    delete_target: None,
                },
            }
        };

        if app.repository.is_some() && !app.state.providers().is_empty() {
            app.start_refresh(ctx);
        }
        app
    }
}

impl eframe::App for QuotaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_refresh(ctx);
        self.poll_demo_refresh(ctx);
        self.poll_auto_refresh(ctx);

        let action = ui::show_quota_panel(ctx, &self.state);
        if action.add_provider {
            self.begin_add();
        }
        if let Some(provider_id) = action.edit_provider {
            self.begin_edit(&provider_id);
        }
        if let Some(provider_id) = action.delete_provider {
            self.request_delete(&provider_id);
        }
        if let Some((from_index, to_index)) = action.reorder_provider {
            self.reorder_provider(from_index, to_index);
        }
        if action.refresh {
            self.start_refresh(ctx);
        }
        if action.open_config_folder {
            self.open_config_folder();
        }
        self.show_dialogs(ctx);
    }
}
