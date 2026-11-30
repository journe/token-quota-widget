use super::QuotaApp;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use token_quota_core::config::{MAX_REFRESH_MINUTES, MIN_REFRESH_MINUTES};

const DEMO_REFRESH_DELAY: Duration = Duration::from_millis(600);

impl QuotaApp {
    pub(super) fn start_refresh(&mut self, ctx: &egui::Context) {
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
        if config.providers.is_empty() {
            return;
        }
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

    pub(super) fn poll_refresh(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(snapshots) => {
                self.state.apply_snapshots(&snapshots);
                self.finish_refresh();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.finish_refresh();
            }
        }
    }

    fn finish_refresh(&mut self) {
        self.state.finish_refresh();
        self.state.clear_notice();
        self.receiver = None;
        self.last_refresh_finished = Instant::now();
    }

    pub(super) fn poll_demo_refresh(&mut self, ctx: &egui::Context) {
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

    pub(super) fn poll_auto_refresh(&mut self, ctx: &egui::Context) {
        if self.state.providers().is_empty() {
            return;
        }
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
}
