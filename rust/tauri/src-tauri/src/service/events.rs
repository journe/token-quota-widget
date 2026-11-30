use crate::dto::AppViewDto;

#[derive(Clone, Debug, PartialEq)]
pub enum ServiceEvent {
    RefreshStarted,
    Refreshed(AppViewDto),
    ConfigChanged(AppViewDto),
    Notice(String),
}

pub trait EventSink: Send + Sync {
    fn emit(&self, event: ServiceEvent);
}
