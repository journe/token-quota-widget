use crate::service::{EventSink, ServiceEvent};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

pub struct TauriEventSink {
    app: AppHandle,
}

impl TauriEventSink {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl EventSink for TauriEventSink {
    fn emit(&self, event: ServiceEvent) {
        match event {
            ServiceEvent::RefreshStarted => {
                let _ = self.app.emit("quota://refresh-started", ());
            }
            ServiceEvent::Refreshed(view) => {
                let _ = self.app.emit("quota://refreshed", view);
            }
            ServiceEvent::ConfigChanged(view) => {
                let _ = self.app.emit("quota://config-changed", view);
            }
            ServiceEvent::Notice(message) => {
                let _ = self.app.emit("quota://notice", message);
            }
        }
    }
}

pub type SharedService = Arc<crate::service::QuotaService>;
