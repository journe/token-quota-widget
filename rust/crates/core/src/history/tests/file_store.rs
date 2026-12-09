use super::*;

#[test]
fn file_store_persists_and_restores_offline() {
    let path = PathBuf::from(std::env::temp_dir()).join(format!(
        "tqw-history-{}-{}-dir",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let store = FileHistoryStore::new(path.clone());
    let input = snapshot(
        &[day(base_date() - Duration::days(1), 100)],
        &day(base_date(), 50),
    );
    let merged = store.merge(&input).unwrap();
    assert!(!merged.daily_usage.is_empty());
    let reopened = FileHistoryStore::new(path.clone());
    let restored = reopened.restore("ds");
    assert!(restored.is_some(), "重启后应能读取历史");
    let _ = std::fs::remove_dir_all(path);
}

#[test]
fn no_history_returns_none() {
    assert!(NoHistory.restore("x").is_none());
    assert!(NoHistory.mark_failure("x", "失败").is_none());
}

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "tqw-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn provider_file(root: &Path, name: &str) -> PathBuf {
    let dir = std::fs::read_dir(root)
        .expect("历史根目录应存在")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| path.is_dir())
        .expect("应有供应商目录");
    dir.join(name)
}

#[test]
fn migrates_legacy_history_file_into_provider_segments() {
    let today = view::today();
    let root = temp_root("migrate").join("history");
    std::fs::create_dir_all(root.parent().unwrap()).unwrap();
    let old = day(today - Duration::days(60), 40);
    let recent = day(today - Duration::days(2), 30);
    let mut history = ProviderHistory::new("ds");
    merge_snapshot(
        &mut history,
        &snapshot(&[old.clone(), recent.clone()], &day(today, 20)),
        now(),
    );
    let mut legacy = HistoryFile::default();
    legacy.version = 1;
    legacy.providers.push(history);
    let legacy_path = root.parent().unwrap().join("history.json");
    std::fs::write(&legacy_path, crate::history::json::to_pretty(&legacy)).unwrap();

    let store = FileHistoryStore::new(root.clone());
    assert!(store.restore("ds").is_some());
    assert_eq!(store.restore_archive("ds").len(), 1);
    assert!(!legacy_path.exists(), "迁移后旧文件应改名保留");
    assert!(root
        .parent()
        .unwrap()
        .join("history.json.migrated")
        .exists());
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
}

#[test]
fn batch_apply_writes_each_provider_once() {
    let root = temp_root("batch");
    let store = FileHistoryStore::new(root.clone());
    let today = view::today();
    let first = snapshot(&[day(today - Duration::days(1), 10)], &day(today, 5));
    let mut second = first.clone();
    second.provider_id = "other".into();
    let merged = store.apply(&[first, second]);
    assert_eq!(merged.len(), 2);
    let dirs = std::fs::read_dir(&root).unwrap().count();
    assert_eq!(dirs, 2);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn archive_keeps_full_history_outside_recent_window() {
    let today = view::today();
    let old = day(today - Duration::days(90), 40);
    let recent = day(today - Duration::days(2), 30);
    let input = snapshot(&[old.clone(), recent.clone()], &day(today, 20));
    let root = temp_root("archive");
    let store = FileHistoryStore::new(root.clone());
    store.merge(&input).unwrap();

    let recent_text = std::fs::read_to_string(provider_file(&root, "recent.json")).unwrap();
    assert!(!recent_text.contains(&old.date.format("%Y-%m-%d").to_string()));
    assert!(recent_text.contains(&recent.date.format("%Y-%m-%d").to_string()));
    let archive = store.restore_archive("ds");
    assert_eq!(archive.len(), 1);
    assert_eq!(archive[0].date, old.date);
    assert_eq!(archive[0].total_tokens, old.total_tokens);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn split_window_promotes_old_days_to_archive() {
    let today = view::today();
    let start = view::window_start(today);
    let mut history = ProviderHistory::new("ds");
    history.days = vec![
        DayUsageRecord::from(&day(start - Duration::days(1), 10)),
        DayUsageRecord::from(&day(start, 20)),
    ];
    let (hot, cold) = crate::history::file_store::split_window(&history, today);
    assert_eq!(cold.len(), 1);
    assert_eq!(cold[0].date, start - Duration::days(1));
    assert_eq!(hot.days.len(), 1);
    assert_eq!(hot.days[0].date, start);
}

#[test]
fn cold_days_are_archived_by_month_file() {
    let today = view::today();
    let old = day(today - Duration::days(90), 40);
    let root = temp_root("archive-month");
    let store = FileHistoryStore::new(root.clone());
    store
        .merge(&snapshot(&[old.clone()], &day(today, 20)))
        .unwrap();
    let month = old.date.format("%Y-%m").to_string();
    let path = provider_file(&root, &format!("archive/{month}.json"));
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(value["days"].as_array().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn archived_days_are_never_written_twice() {
    let today = view::today();
    let old = day(today - Duration::days(90), 40);
    let input = snapshot(&[old.clone()], &day(today, 20));
    let root = temp_root("archive-dedupe");
    let store = FileHistoryStore::new(root.clone());
    store.merge(&input).unwrap();
    store.merge(&input).unwrap();
    let month = old.date.format("%Y-%m").to_string();
    let path = provider_file(&root, &format!("archive/{month}.json"));
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(value["days"].as_array().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn migrates_legacy_ndjson_into_month_files() {
    let today = view::today();
    let old = day(today - Duration::days(90), 40);
    let root = temp_root("legacy-ndjson");
    let dir = root.join("p_ds");
    std::fs::create_dir_all(&dir).unwrap();
    let line = crate::history::json::day_json(&DayUsageRecord::from(&old)).unwrap();
    std::fs::write(dir.join("archive.ndjson"), format!("{line}\n")).unwrap();

    let store = FileHistoryStore::new(root.clone());
    assert_eq!(store.restore_archive("ds").len(), 1);
    assert!(dir.join("archive.ndjson.migrated").exists());
    assert!(!dir.join("archive.ndjson").exists());
    let _ = std::fs::remove_dir_all(root);
}
