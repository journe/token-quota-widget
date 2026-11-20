use super::{ui, DeleteTarget, QuotaApp};
use std::time::Instant;
use token_quota_rust::config::ProviderConfig;
use token_quota_rust::editor::{
    move_provider, remove_provider, save_config, upsert_provider, EditorState,
};

impl QuotaApp {
    pub(super) fn begin_add(&mut self) {
        if self.config.is_none() {
            self.state
                .set_notice("当前无法读写配置文件，不能添加供应商");
            return;
        }
        self.editor = Some(EditorState::add());
    }

    pub(super) fn begin_edit(&mut self, provider_id: &str) {
        let Some(config) = &self.config else {
            self.state
                .set_notice("当前无法读写配置文件，不能修改供应商");
            return;
        };
        if let Some(provider) = config
            .providers
            .iter()
            .find(|provider| provider.id == provider_id)
        {
            self.editor = Some(EditorState::edit(provider));
        }
    }

    pub(super) fn request_delete(&mut self, provider_id: &str) {
        let Some(config) = &self.config else {
            self.state
                .set_notice("当前无法读写配置文件，不能删除供应商");
            return;
        };
        if let Some(provider) = config
            .providers
            .iter()
            .find(|provider| provider.id == provider_id)
        {
            self.delete_target = Some(DeleteTarget {
                provider_id: provider.id.clone(),
                provider_name: provider.name.clone(),
            });
        }
    }

    pub(super) fn save_editor(&mut self, ctx: &egui::Context) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let Some(config) = self.config.clone() else {
            self.set_editor_error("当前无法读写配置文件");
            return;
        };
        let providers = match upsert_provider(
            &config.providers,
            &editor.draft,
            editor.editing_id.as_deref(),
        ) {
            Ok(providers) => providers,
            Err(message) => {
                self.set_editor_error(message);
                return;
            }
        };
        match self.persist_and_reload(ctx, providers) {
            Ok(()) => self.editor = None,
            Err(message) => self.set_editor_error(message),
        }
    }

    fn set_editor_error(&mut self, message: impl Into<String>) {
        if let Some(editor) = self.editor.as_mut() {
            editor.error = Some(message.into());
        }
    }

    pub(super) fn confirm_delete(&mut self, ctx: &egui::Context) {
        let Some(target) = self.delete_target.take() else {
            return;
        };
        let Some(config) = self.config.clone() else {
            self.state.set_notice("当前无法读写配置文件");
            return;
        };
        let providers = remove_provider(&config.providers, &target.provider_id);
        if let Err(message) = self.persist_and_reload(ctx, providers) {
            self.state.set_notice(message);
        }
    }

    fn persist_and_reload(
        &mut self,
        ctx: &egui::Context,
        providers: Vec<ProviderConfig>,
    ) -> Result<(), String> {
        let Some(path) = self.config_path.as_deref() else {
            return Err("无法定位配置文件路径".to_string());
        };
        let mut config = self.config.clone().unwrap_or_default();
        config.providers = providers;
        save_config(path, &config).map_err(|error| error.to_string())?;

        let has_providers = !config.providers.is_empty();
        self.config = Some(config);
        self.receiver = None;
        self.state.refreshing = false;
        self.last_refresh_finished = Instant::now();
        if let Some(config) = &self.config {
            self.state.set_providers_loading(config.providers.clone());
        }
        if has_providers {
            self.start_refresh(ctx);
        }
        Ok(())
    }

    pub(super) fn reorder_provider(&mut self, from_index: usize, to_index: usize) {
        let Some(config) = self.config.clone() else {
            self.state.set_notice("当前无法读写配置文件");
            return;
        };
        let Some(providers) = move_provider(&config.providers, from_index, to_index) else {
            return;
        };
        if providers == config.providers {
            return;
        }
        let Some(path) = self.config_path.as_deref() else {
            self.state.set_notice("无法定位配置文件路径");
            return;
        };
        let mut next = config;
        next.providers = providers;
        if let Err(error) = save_config(path, &next) {
            self.state.set_notice(error.to_string());
            return;
        }
        let bounded = to_index.min(next.providers.len().saturating_sub(1));
        self.config = Some(next);
        self.state.reorder_provider(from_index, bounded);
        self.state.clear_notice();
    }

    pub(super) fn show_dialogs(&mut self, ctx: &egui::Context) {
        let mut editor_outcome = None;
        if let Some(editor) = self.editor.as_mut() {
            editor_outcome = ui::show_editor(ctx, editor);
        }
        match editor_outcome {
            Some(ui::EditorOutcome::Save) => self.save_editor(ctx),
            Some(ui::EditorOutcome::Cancel) => self.editor = None,
            None => {}
        }

        let mut delete_outcome = None;
        if let Some(target) = &self.delete_target {
            delete_outcome = ui::show_delete_confirm(ctx, &target.provider_name);
        }
        match delete_outcome {
            Some(true) => self.confirm_delete(ctx),
            Some(false) => self.delete_target = None,
            None => {}
        }
    }
}
