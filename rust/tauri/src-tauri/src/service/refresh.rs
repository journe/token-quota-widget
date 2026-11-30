use std::sync::Arc;
use token_quota_core::config::WidgetConfig;
use token_quota_core::domain::model::QuotaSnapshot;

pub type RefreshFn = Arc<dyn Fn(&WidgetConfig) -> Vec<QuotaSnapshot> + Send + Sync>;
