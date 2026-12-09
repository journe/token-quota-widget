mod draft;
mod events;
mod refresh;

pub use draft::resolve_draft;
pub use events::{EventSink, ServiceEvent};
pub use refresh::RefreshFn;

use crate::dto::{AppViewDto, ProviderDraftDto, TemplateDto};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use token_quota_core::config::{load_config, ConfigError, WidgetConfig};
use token_quota_core::domain::model::DailyUsage;
use token_quota_core::editor::{
    move_provider, remove_provider, save_config, upsert_config, ProviderTemplate,
};
use token_quota_core::history::{FileHistoryStore, HistoryStore, NoHistory};
use token_quota_core::model::AppState;
use token_quota_core::provider::http::UreqClient;
use token_quota_core::provider::repository::QuotaRepository;
use token_quota_core::service::{validate_refresh_interval, RefreshTimer};

pub struct QuotaService {
    config_path: PathBuf,
    config: Arc<RwLock<WidgetConfig>>,
    state: Arc<RwLock<AppState>>,
    refreshing: Arc<AtomicBool>,
    last_refresh: Arc<Mutex<RefreshTimer>>,
    history: Arc<dyn HistoryStore>,
    refresh: RefreshFn,
}

impl QuotaService {
    pub fn new(config_path: PathBuf) -> Self {
        let history: Arc<dyn HistoryStore> = match FileHistoryStore::default_dir() {
            Some(path) => Arc::new(FileHistoryStore::new(path)),
            None => Arc::new(NoHistory),
        };
        Self::with_history(config_path, history)
    }

    pub fn with_history(config_path: PathBuf, history: Arc<dyn HistoryStore>) -> Self {
        let repository = QuotaRepository::new(UreqClient::shared(), Arc::clone(&history));
        let refresh: RefreshFn = Arc::new(move |config| repository.refresh_all(config));
        Self::with_refresh_fn(config_path, refresh, history)
    }

    pub fn with_refresh_fn(
        config_path: PathBuf,
        refresh: RefreshFn,
        history: Arc<dyn HistoryStore>,
    ) -> Self {
        let path_text = config_path.display().to_string();
        let (config, mut state) = match load_config(&config_path) {
            Ok(config) => {
                let config = config.normalized();
                let state = AppState::from_config(&config, path_text);
                (config, state)
            }
            Err(ConfigError::NotFound(_)) => {
                let config = WidgetConfig::default();
                let state = AppState::from_config(&config, path_text);
                (config, state)
            }
            Err(error) => {
                let state = AppState::config_error(path_text, error.to_string());
                (WidgetConfig::default(), state)
            }
        };
        state.restore_history(history.as_ref());
        Self {
            config_path,
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(state)),
            refreshing: Arc::new(AtomicBool::new(false)),
            last_refresh: Arc::new(Mutex::new(RefreshTimer::new())),
            history,
            refresh,
        }
    }

    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    pub fn load(&self) -> AppViewDto {
        let config = self.config.read().expect("配置锁未被污染");
        let state = self.state.read().expect("状态锁未被污染");
        AppViewDto::from_state(&state, config.refresh_interval_minutes, &config.providers)
    }

    /// 手动刷新入口。启动时不再自动调用，避免频繁重启反复请求接口。
    pub fn refresh(&self, sink: Arc<dyn EventSink>) -> bool {
        let config = self.config.read().expect("配置锁未被污染").clone();
        if config.providers.is_empty() {
            return false;
        }
        if self
            .refreshing
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return false;
        }

        sink.emit(ServiceEvent::RefreshStarted);
        {
            let mut state = self.state.write().expect("状态锁未被污染");
            state.begin_refresh(self.history.as_ref());
        }
        let refresh = Arc::clone(&self.refresh);
        let state = Arc::clone(&self.state);
        let refreshing = Arc::clone(&self.refreshing);
        let timer = Arc::clone(&self.last_refresh);

        std::thread::spawn(move || {
            // 刷新函数已把成功结果合并进历史、失败结果标记为空档。
            let snapshots = refresh(&config);
            {
                let mut state = state.write().expect("状态锁未被污染");
                state.apply_snapshots(&snapshots);
                state.finish_refresh();
            }
            timer.lock().expect("刷新时间锁未被污染").mark_finished();
            refreshing.store(false, Ordering::SeqCst);
            let view = {
                let state = state.read().expect("状态锁未被污染");
                AppViewDto::from_state(&state, config.refresh_interval_minutes, &config.providers)
            };
            sink.emit(ServiceEvent::Refreshed(view));
        });
        true
    }
    pub fn add_provider(
        &self,
        draft: ProviderDraftDto,
        sink: Arc<dyn EventSink>,
    ) -> Result<AppViewDto, String> {
        self.upsert(draft, None, sink)
    }

    pub fn update_provider(
        &self,
        draft: ProviderDraftDto,
        sink: Arc<dyn EventSink>,
    ) -> Result<AppViewDto, String> {
        let id = draft
            .id
            .clone()
            .ok_or_else(|| "缺少供应商 id".to_string())?;
        self.upsert(draft, Some(id), sink)
    }

    fn upsert(
        &self,
        draft: ProviderDraftDto,
        editing_id: Option<String>,
        sink: Arc<dyn EventSink>,
    ) -> Result<AppViewDto, String> {
        let mut config = self.config.read().expect("配置锁未被污染").clone();
        let existing = editing_id
            .as_deref()
            .and_then(|id| config.providers.iter().find(|provider| provider.id == id));
        let provider = resolve_draft(&draft, existing)?;
        let providers = upsert_config(&config.providers, provider, editing_id.as_deref())
            .map_err(str::to_string)?;
        config.providers = providers;
        config = config.normalized();
        self.persist(&config)?;
        self.reload_state(&config);
        let view = self.load();
        sink.emit(ServiceEvent::ConfigChanged(view.clone()));
        self.refresh(Arc::clone(&sink));
        Ok(view)
    }

    pub fn delete_provider(
        &self,
        id: &str,
        sink: Arc<dyn EventSink>,
    ) -> Result<AppViewDto, String> {
        let mut config = self.config.read().expect("配置锁未被污染").clone();
        config.providers = remove_provider(&config.providers, id);
        config = config.normalized();
        self.persist(&config)?;
        self.reload_state(&config);
        let view = self.load();
        sink.emit(ServiceEvent::ConfigChanged(view.clone()));
        self.refresh(Arc::clone(&sink));
        Ok(view)
    }

    pub fn reorder_provider(
        &self,
        from: usize,
        to: usize,
        sink: Arc<dyn EventSink>,
    ) -> Result<AppViewDto, String> {
        let mut config = self.config.read().expect("配置锁未被污染").clone();
        let Some(providers) = move_provider(&config.providers, from, to) else {
            return Err("排序位置无效".to_string());
        };
        if providers == config.providers {
            return Ok(self.load());
        }
        config.providers = providers;
        self.persist(&config)?;
        {
            let mut state = self.state.write().expect("状态锁未被污染");
            state.reorder_provider(from, to);
        }
        let view = self.load();
        sink.emit(ServiceEvent::ConfigChanged(view.clone()));
        Ok(view)
    }

    pub fn set_refresh_interval(
        &self,
        minutes: i64,
        sink: Arc<dyn EventSink>,
    ) -> Result<AppViewDto, String> {
        validate_refresh_interval(minutes)?;
        let mut config = self.config.read().expect("配置锁未被污染").clone();
        if config.refresh_interval_minutes == minutes {
            return Ok(self.load());
        }
        config.refresh_interval_minutes = minutes;
        self.persist(&config)?;
        let view = self.load();
        sink.emit(ServiceEvent::ConfigChanged(view.clone()));
        Ok(view)
    }

    /// 只在用户主动查看更早历史时读取冷数据。
    pub fn archive_usage(&self, provider_id: &str) -> Vec<DailyUsage> {
        self.history.restore_archive(provider_id)
    }

    /// 自动刷新只在应用启动后的一个刷新间隔之后触发；
    /// 启动本身先展示本地历史，避免频繁重启反复请求接口。
    pub fn should_auto_refresh(&self) -> bool {
        let config = self.config.read().expect("配置锁未被污染");
        let timer = self.last_refresh.lock().expect("刷新时间锁未被污染");
        timer.should_refresh(
            config.refresh_interval_minutes,
            !config.providers.is_empty(),
            self.refreshing.load(Ordering::SeqCst),
        )
    }

    pub fn templates(&self) -> Vec<TemplateDto> {
        ProviderTemplate::ALL
            .iter()
            .map(|template| TemplateDto::from_template(*template))
            .collect()
    }

    fn persist(&self, config: &WidgetConfig) -> Result<(), String> {
        save_config(&self.config_path, config).map_err(|error| error.to_string())?;
        *self.config.write().expect("配置锁未被污染") = config.clone();
        Ok(())
    }

    fn reload_state(&self, config: &WidgetConfig) {
        let mut state = self.state.write().expect("状态锁未被污染");
        state.set_providers_loading(config.providers.clone());
        state.restore_history(self.history.as_ref());
        state.clear_notice();
    }
}

#[cfg(test)]
mod tests;
