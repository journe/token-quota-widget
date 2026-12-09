use super::*;

#[test]
fn merge_only_appends_new_days_and_keeps_history_unchanged() {
    let d7 = day(base_date() - Duration::days(1), 100);
    let today = day(base_date(), 50);
    let mut history = ProviderHistory::new("ds");
    let first = merge_snapshot(&mut history, &snapshot(&[d7.clone()], &today), now());
    assert_eq!(first.days_added, 1);
    let days_before = history.days.clone();
    let mut changed_today = today.clone();
    changed_today.input_tokens += 25;
    changed_today.total_tokens += 25;
    let second = merge_snapshot(
        &mut history,
        &snapshot(&[d7.clone()], &changed_today),
        now(),
    );
    assert_eq!(second.days_added, 0);
    assert_eq!(second.days_unchanged, 1);
    assert_eq!(history.days, days_before);
    assert_eq!(history.live.input_tokens, changed_today.input_tokens);
}

#[test]
fn identical_results_are_not_rewritten() {
    let d7 = day(base_date() - Duration::days(1), 100);
    let today = day(base_date(), 50);
    let mut history = history_with(&[d7.clone()], &today);
    let report = merge_snapshot(&mut history, &snapshot(&[d7], &today), now());
    assert!(!report.changed());
}

#[test]
fn restoring_after_today_is_missing_keeps_history_and_blanks_today() {
    // 昨天成功、今天未成功：今天应置空，此前历史原样展示并给出提示。
    let today = view::today();
    let last = today - Duration::days(1);
    let input = snapshot(
        &[
            day(today - Duration::days(3), 40),
            day(today - Duration::days(2), 30),
        ],
        &day(last, 20),
    );
    let mut history = ProviderHistory::new("ds");
    merge_snapshot(&mut history, &input, now());
    let marked = mark_unavailable(&history, "网络请求失败").unwrap();
    let missing = [today];
    let record = marked.live.detail.clone().unwrap();
    let restored = view::restored_snapshot("ds", &record, &marked, &missing, now());
    assert_eq!(restored.state, QuotaLoadState::Success);
    assert_eq!(restored.daily_usage.len(), 4);
    assert!(restored
        .daily_usage
        .iter()
        .any(|entry| entry.date == last && entry.total_tokens > 0));
    let today_entry = restored
        .daily_usage
        .iter()
        .find(|entry| entry.date == today);
    assert!(today_entry.is_some_and(|entry| entry.total_tokens == 0));
    assert!(restored.today_usage.is_none());
    assert!(restored
        .warning
        .unwrap()
        .contains(&today.format("%Y-%m-%d").to_string()));
}
#[test]
fn failure_marks_snapshot_with_error_and_keeps_history() {
    let today = view::today();
    let days = vec![day(base_date() - Duration::days(1), 30)];
    let history = history_with(&days, &day(base_date(), 20));
    let later = DateTime::from_timestamp(1_796_785_200, 0).unwrap();
    let missing = [today];
    let marked = mark_unavailable(&history, "网络请求失败").unwrap();
    assert_eq!(
        marked.live.detail.as_ref().unwrap().state,
        SnapshotState::Unavailable
    );
    let record = marked.live.detail.clone().unwrap();
    let restored = view::restored_snapshot("ds", &record, &marked, &missing, later);
    assert_eq!(restored.state, QuotaLoadState::Success);
    assert!(!restored.daily_usage.is_empty());
    assert!(restored.warning.unwrap().contains("网络请求失败"));
}

#[test]
fn no_history_returns_none() {
    assert!(NoHistory.restore("x").is_none());
    assert!(NoHistory.mark_failure("x", "失败").is_none());
}

#[test]
fn cpa_ranges_are_kept_for_offline_view() {
    let mut snapshot = snapshot(
        &[day(base_date() - Duration::days(1), 10)],
        &day(base_date(), 5),
    );
    snapshot.card_variant = CardVariant::CpaUsage;
    snapshot.cpa_usage_ranges = vec![CpaUsageRange {
        key: "7d".into(),
        label: "近 7 天".into(),
        input_tokens: 1,
        output_tokens: 1,
        total_tokens: 2,
        requests: 1,
        channels: Vec::new(),
        points: Vec::new(),
    }];
    let record = SnapshotRecord::from_snapshot(&snapshot);
    assert_eq!(record.ranges.len(), 1);
}

#[test]
fn history_roundtrips_json() {
    let today = day(base_date(), 20);
    let history = history_with(&[day(base_date() - Duration::days(1), 10)], &today);
    let mut file = HistoryFile::default();
    file.version = 1;
    file.providers.push(history);
    let text = crate::history::json::to_pretty(&file);
    let parsed: crate::history::json::HistoryFileJson = serde_json::from_str(&text).unwrap();
    let restored = ProviderHistory::from(&parsed.providers[0]);
    assert_eq!(restored.days.len(), 1);
    let record = restored.live.detail.as_ref().unwrap();
    assert_eq!(record.last_date, Some(today.date));
    assert_eq!(restored.live.total_tokens, today.total_tokens);
    let _ = LiveRecord::default();
    let _ = DayUsageRecord::from(&today);
    let _ = CardVariantValue("default".into());
}

fn plain_snapshot(remaining: f64) -> QuotaSnapshot {
    let mut snapshot = QuotaSnapshot::success("plain");
    snapshot.remaining_amount = Some(remaining);
    snapshot
}

#[test]
fn plain_snapshot_records_first_success_of_each_day_only() {
    let first = DateTime::from_timestamp(1_796_781_600, 0).unwrap();
    let second = first + Duration::days(1);
    let mut history = ProviderHistory::new("plain");
    let snapshot = plain_snapshot(10.0);

    assert!(merge_snapshot(&mut history, &snapshot, first).changed());
    assert!(!merge_snapshot(&mut history, &snapshot, first + Duration::hours(1)).changed());
    assert!(merge_snapshot(&mut history, &snapshot, second).changed());
    assert_eq!(
        history.live.plain.as_ref().unwrap().fetched_at,
        Some(second)
    );
}

#[test]
fn yesterday_live_data_is_promoted_into_history_on_next_day() {
    let d = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
    let mut history = ProviderHistory::new("ds");
    let first = snapshot(&[day(d - Duration::days(1), 30)], &day(d, 20));
    merge_snapshot(&mut history, &first, now());

    let second = snapshot(
        &[day(d - Duration::days(1), 30), day(d, 20)],
        &day(d + Duration::days(1), 10),
    );
    merge_snapshot(&mut history, &second, now() + Duration::days(1));

    assert!(history.day(d - Duration::days(1)).is_some());
    assert!(history.day(d).is_some());
    assert_eq!(
        history.live.detail.as_ref().unwrap().last_date,
        Some(d + Duration::days(1))
    );
}

#[test]
fn unavailable_snapshot_keeps_last_success_time() {
    let success_at = DateTime::from_timestamp(1_796_781_600, 0).unwrap();
    let mut snapshot = snapshot(
        &[day(base_date() - Duration::days(1), 30)],
        &day(base_date(), 20),
    );
    snapshot.updated_at = Some(success_at);
    let mut history = ProviderHistory::new("ds");
    merge_snapshot(&mut history, &snapshot, success_at);
    let marked = mark_unavailable(&history, "网络请求失败").unwrap();
    assert_eq!(
        marked.live.detail.as_ref().unwrap().updated_at,
        Some(success_at)
    );
}
#[test]
fn offline_restore_keeps_amounts_for_cpa_and_plain_providers() {
    let mut cpa = snapshot(
        &[day(base_date() - Duration::days(1), 10)],
        &day(base_date(), 5),
    );
    cpa.card_variant = CardVariant::CpaUsage;
    cpa.used_amount = Some(2000.0);
    cpa.today_usage = Some(UsageStatistics {
        input_tokens: Some(5),
        output_tokens: Some(2),
        total_tokens: Some(7),
        ..UsageStatistics::default()
    });
    let mut cpa_history = ProviderHistory::new("ds");
    merge_snapshot(&mut cpa_history, &cpa, now());
    let restored = crate::history::file_store::restore_for_test(&cpa_history, now());
    assert_eq!(restored.used_amount, Some(2000.0));
    assert_eq!(
        restored
            .today_usage
            .as_ref()
            .and_then(|usage| usage.total_tokens),
        Some(7)
    );

    let mut plain = QuotaSnapshot::success("one");
    plain.remaining_amount = Some(371.58);
    plain.used_amount = Some(128.42);
    plain.total_amount = Some(500.0);
    plain.currency = Some("CNY".to_string());
    plain.today_usage = Some(UsageStatistics {
        actual_cost: Some(1.5),
        total_tokens: Some(1280),
        ..UsageStatistics::default()
    });
    plain.total_usage = Some(UsageStatistics {
        actual_cost: Some(20.0),
        total_tokens: Some(2_000_000),
        ..UsageStatistics::default()
    });
    let mut plain_history = ProviderHistory::new("one");
    merge_snapshot(&mut plain_history, &plain, now());
    let restored = crate::history::file_store::restore_for_test(&plain_history, now());
    assert_eq!(restored.used_amount, Some(128.42));
    assert_eq!(restored.remaining_amount, Some(371.58));
    assert_eq!(
        restored
            .today_usage
            .as_ref()
            .and_then(|usage| usage.total_tokens),
        Some(1280)
    );
    assert_eq!(
        restored
            .total_usage
            .as_ref()
            .and_then(|usage| usage.total_tokens),
        Some(2_000_000)
    );
    assert_eq!(crate::domain::display::usage_rows(&restored).len(), 5);
}
