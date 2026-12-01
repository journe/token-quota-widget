use crate::config::{MAX_REFRESH_MINUTES, MIN_REFRESH_MINUTES};
use std::time::{Duration, Instant};

pub fn validate_refresh_interval(minutes: i64) -> Result<(), String> {
    if !(MIN_REFRESH_MINUTES..=MAX_REFRESH_MINUTES).contains(&minutes) {
        return Err("刷新间隔需在 1–60 分钟之间".to_string());
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct RefreshTimer {
    last_finished: Instant,
}

impl Default for RefreshTimer {
    fn default() -> Self {
        Self::new()
    }
}

impl RefreshTimer {
    pub fn new() -> Self {
        Self {
            last_finished: Instant::now(),
        }
    }

    pub fn mark_finished(&mut self) {
        self.last_finished = Instant::now();
    }

    pub fn interval(&self, minutes: i64) -> Duration {
        let minutes = minutes.clamp(MIN_REFRESH_MINUTES, MAX_REFRESH_MINUTES);
        Duration::from_secs(minutes as u64 * 60)
    }

    pub fn should_refresh(&self, minutes: i64, has_providers: bool, refreshing: bool) -> bool {
        has_providers && !refreshing && self.last_finished.elapsed() >= self.interval(minutes)
    }

    pub fn remaining(&self, minutes: i64) -> Duration {
        self.interval(minutes)
            .saturating_sub(self.last_finished.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_refresh_interval_bounds() {
        assert!(validate_refresh_interval(1).is_ok());
        assert!(validate_refresh_interval(60).is_ok());
        assert_eq!(
            validate_refresh_interval(0).unwrap_err(),
            "刷新间隔需在 1–60 分钟之间"
        );
        assert_eq!(
            validate_refresh_interval(61).unwrap_err(),
            "刷新间隔需在 1–60 分钟之间"
        );
    }

    #[test]
    fn timer_clamps_interval_to_supported_bounds() {
        let timer = RefreshTimer::new();
        assert_eq!(timer.interval(0), Duration::from_secs(60));
        assert_eq!(timer.interval(61), Duration::from_secs(3600));
    }

    #[test]
    fn timer_blocks_when_refreshing_or_without_providers() {
        let timer = RefreshTimer::new();
        assert!(!timer.should_refresh(5, false, false));
        assert!(!timer.should_refresh(5, true, true));
        assert!(!timer.should_refresh(5, true, false));
    }
}
