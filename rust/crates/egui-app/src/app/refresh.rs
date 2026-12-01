use super::QuotaApp;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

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
        self.refresh_timer.mark_finished();
    }

    pub(super) fn poll_demo_refresh(&mut self, ctx: &egui::Context) {
        let Some(started) = self.demo_refresh_started else {
            return;
        };
        if started.elapsed() >= DEMO_REFRESH_DELAY {
            self.state.finish_refresh();
            self.demo_refresh_started = None;
            self.refresh_timer.mark_finished();
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    pub(super) fn poll_auto_refresh(&mut self, ctx: &egui::Context) {
        if self.state.providers().is_empty() {
            return;
        }
        let Some(minutes) = self
            .config
            .as_ref()
            .map(|config| config.refresh_interval_minutes)
        else {
            return;
        };
        if self.receiver.is_none()
            && !self.state.refreshing
            && self.refresh_timer.should_refresh(minutes, true, false)
        {
            self.start_refresh(ctx);
        }
        let remaining = self.refresh_timer.remaining(minutes);
        ctx.request_repaint_after(remaining.min(Duration::from_secs(30)));
    }
}
