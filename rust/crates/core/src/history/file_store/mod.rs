mod archive;
mod migrate;
mod recent;

use super::merge::{mark_unavailable, merge_snapshot};
use super::model::{DayUsageRecord, ProviderHistory};
use super::store::HistoryStore;
use super::view;
use crate::domain::model::{DailyUsage, QuotaLoadState, QuotaSnapshot};
use chrono::{DateTime, NaiveDate, Utc};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 每个供应商一个目录：`recent.json` 保存最近 30 天，`archive/YYYY-MM.json` 按月保存更早历史。
pub struct FileHistoryStore {
    root: PathBuf,
    recent: Mutex<HashMap<String, ProviderHistory>>,
    write_error: Mutex<Option<String>>,
}

impl FileHistoryStore {
    pub fn default_dir() -> Option<PathBuf> {
        crate::config::config_root().map(|root| root.join("history"))
    }

    pub fn new(root: PathBuf) -> Self {
        let mut error = None;
        if let Err(message) = migrate::run(&root) {
            error = Some(message);
        }
        Self {
            root,
            recent: Mutex::new(HashMap::new()),
            write_error: Mutex::new(error),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn write_error(&self) -> Option<String> {
        self.write_error.lock().ok().and_then(|value| value.clone())
    }

    fn history(&self, provider_id: &str) -> Option<ProviderHistory> {
        let mut cache = self.recent.lock().ok()?;
        if let Some(history) = cache.get(provider_id) {
            return Some(history.clone());
        }
        let history = recent::read(&provider_dir(&self.root, provider_id))?;
        cache.insert(provider_id.to_string(), history.clone());
        Some(history)
    }

    fn save_batch(&self, histories: &[ProviderHistory]) {
        let Ok(mut cache) = self.recent.lock() else {
            return;
        };
        let today = view::today();
        let mut first_error = None;
        for history in histories {
            let dir = provider_dir(&self.root, &history.provider_id);
            let (hot, cold) = split_window(history, today);
            cache.insert(history.provider_id.clone(), hot.clone());
            let result = archive::upsert(&dir, &cold).and_then(|_| recent::write(&dir, &hot));
            if let Err(error) = result {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }

        if let Ok(mut error) = self.write_error.lock() {
            *error = first_error;
        }
    }
}
impl HistoryStore for FileHistoryStore {
    fn restore(&self, provider_id: &str) -> Option<QuotaSnapshot> {
        restore_from(&self.history(provider_id)?, Utc::now())
    }

    fn merge(&self, snapshot: &QuotaSnapshot) -> Option<QuotaSnapshot> {
        self.apply(std::slice::from_ref(snapshot))
            .into_iter()
            .next()
    }

    fn mark_failure(&self, provider_id: &str, message: &str) -> Option<QuotaSnapshot> {
        if self.history(provider_id).is_none() {
            return None;
        }
        let snapshot = QuotaSnapshot::error(provider_id, message);
        self.apply(std::slice::from_ref(&snapshot))
            .into_iter()
            .next()
    }

    fn apply(&self, snapshots: &[QuotaSnapshot]) -> Vec<QuotaSnapshot> {
        let now = Utc::now();
        let mut results = Vec::with_capacity(snapshots.len());
        let mut dirty = Vec::new();
        for snapshot in snapshots {
            let history = self
                .history(&snapshot.provider_id)
                .unwrap_or_else(|| ProviderHistory::new(&snapshot.provider_id));
            match &snapshot.state {
                QuotaLoadState::Error(message) => {
                    if let Some(record) = history.live.detail.clone() {
                        let missing = view::missing_days(view::today(), record.last_date);
                        match mark_unavailable(&history, message) {
                            Some(next) => {
                                let record = next.live.detail.as_ref().expect("刚写入的历史快照");
                                results.push(view::restored_snapshot(
                                    &snapshot.provider_id,
                                    record,
                                    &next,
                                    &missing,
                                    now,
                                ));
                                dirty.push(next);
                            }
                            None => {
                                results.push(view::restored_snapshot(
                                    &snapshot.provider_id,
                                    &record,
                                    &history,
                                    &missing,
                                    now,
                                ));
                            }
                        }
                    } else if history.live.plain.is_some() {
                        let mut restored =
                            restore_from(&history, now).unwrap_or_else(|| snapshot.clone());
                        append_plain_warning(&mut restored, message, &history);
                        results.push(restored);
                    } else {
                        results.push(snapshot.clone());
                    }
                }
                _ => {
                    let mut next = history.clone();
                    let report = merge_snapshot(&mut next, snapshot, now);
                    let merged = if report.changed() {
                        let snapshot = restore_from(&next, now).unwrap_or_else(|| snapshot.clone());
                        dirty.push(next);
                        snapshot
                    } else {
                        restore_from(&history, now).unwrap_or_else(|| snapshot.clone())
                    };
                    results.push(merged);
                }
            }
        }
        if !dirty.is_empty() {
            self.save_batch(&dirty);
        }
        results
    }

    fn restore_archive(&self, provider_id: &str) -> Vec<DailyUsage> {
        archive::read(&provider_dir(&self.root, provider_id))
            .iter()
            .map(DailyUsage::from)
            .collect()
    }
}

/// 文件系统安全的目录名：保留常见字符，其余按 UTF-8 字节转义。
fn provider_dir(root: &Path, provider_id: &str) -> PathBuf {
    let mut name = String::from("p_");
    for byte in provider_id.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
            name.push(*byte as char);
        } else {
            name.push_str(&format!("%{byte:02X}"));
        }
    }
    root.join(name)
}

/// 把窗口外的日期拆到冷历史；今天始终由 live 区表示。
pub(super) fn split_window(
    history: &ProviderHistory,
    today: NaiveDate,
) -> (ProviderHistory, Vec<DayUsageRecord>) {
    let start = view::window_start(today);
    let (cold, hot) = history
        .days
        .iter()
        .cloned()
        .partition(|record| record.date < start);
    let mut recent = history.clone();
    recent.days = hot;
    (recent, cold)
}

fn restore_from(history: &ProviderHistory, now: DateTime<Utc>) -> Option<QuotaSnapshot> {
    let record = history
        .live
        .detail
        .as_ref()
        .or_else(|| history.live.plain.as_ref().map(|plain| &plain.snapshot))?;
    let provider_id = &history.provider_id;
    let last_date = record.last_date.or_else(|| {
        history
            .live
            .plain
            .as_ref()
            .and_then(|plain| plain.fetched_at)
            .map(view::date_of)
    });
    let missing = view::missing_days(view::today(), last_date);
    Some(view::restored_snapshot(
        provider_id,
        record,
        history,
        &missing,
        now,
    ))
}

fn append_plain_warning(snapshot: &mut QuotaSnapshot, message: &str, history: &ProviderHistory) {
    let fetched = history
        .live
        .plain
        .as_ref()
        .and_then(|plain| plain.fetched_at)
        .map(view::text_of)
        .unwrap_or_else(|| "此前".to_string());
    snapshot.warning = Some(format!("{message}；以下为 {fetched} 成功获取的数据"));
}

#[cfg(test)]
pub(crate) fn restore_for_test(history: &ProviderHistory, now: DateTime<Utc>) -> QuotaSnapshot {
    restore_from(history, now).expect("历史应可还原")
}
