use super::merge::{mark_unavailable, merge_snapshot};
use super::model::{
    CardVariantValue, DayUsageRecord, HistoryFile, LiveRecord, ProviderHistory, SnapshotRecord,
    SnapshotState,
};
use super::view;
use super::{FileHistoryStore, HistoryStore, NoHistory};
use crate::domain::model::{
    CardVariant, CpaUsageRange, DailyUsage, QuotaLoadState, QuotaSnapshot, UsageStatistics,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use std::path::{Path, PathBuf};

fn day(date: NaiveDate, input: i64) -> DailyUsage {
    DailyUsage {
        date,
        input_tokens: input,
        output_tokens: input / 2,
        total_tokens: input + input / 2,
        cost: Some(0.1),
    }
}

fn base_date() -> NaiveDate {
    view::today()
}

fn history_with(days: &[DailyUsage], today: &DailyUsage) -> ProviderHistory {
    let snapshot = snapshot(days, today);
    let mut history = ProviderHistory::new("ds");
    merge_snapshot(&mut history, &snapshot, now());
    history
}

fn snapshot(days: &[DailyUsage], today: &DailyUsage) -> QuotaSnapshot {
    let mut all = days.to_vec();
    all.push(today.clone());
    let mut stats = UsageStatistics {
        input_tokens: Some(0),
        output_tokens: Some(0),
        total_tokens: Some(0),
        actual_cost: Some(0.0),
        ..UsageStatistics::default()
    };
    for entry in &all {
        stats.input_tokens = Some(stats.input_tokens.unwrap_or(0) + entry.input_tokens);
        stats.output_tokens = Some(stats.output_tokens.unwrap_or(0) + entry.output_tokens);
        stats.total_tokens = Some(stats.total_tokens.unwrap_or(0) + entry.total_tokens);
        stats.actual_cost = Some(stats.actual_cost.unwrap_or(0.0) + entry.cost.unwrap_or(0.0));
    }
    let mut snapshot = QuotaSnapshot::success("ds");
    snapshot.total_usage = Some(stats);
    snapshot.today_usage = Some(UsageStatistics {
        input_tokens: Some(today.input_tokens),
        output_tokens: Some(today.output_tokens),
        total_tokens: Some(today.total_tokens),
        actual_cost: today.cost,
        ..UsageStatistics::default()
    });
    snapshot.daily_usage = all;
    snapshot.card_variant = CardVariant::DeepSeekPlatform;
    snapshot
}

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_796_781_600, 0).unwrap()
}

#[test]
fn onetoken_variant_roundtrips_through_history() {
    let mut snapshot = QuotaSnapshot::success("one");
    snapshot.card_variant = CardVariant::OneToken;
    let value = CardVariantValue::from(&snapshot);
    assert_eq!(value.0, "onetoken");
    assert_eq!(value.as_card_variant(), CardVariant::OneToken);
}

mod file_store;
mod merge_view;
