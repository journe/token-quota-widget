use super::model::{date_text, ProviderHistory, SnapshotRecord, SnapshotState};
use crate::domain::model::{
    display_zone, CardVariant, DailyUsage, QuotaLoadState, QuotaSnapshot, UsageStatistics,
};
use chrono::{Days, NaiveDate, Utc};
use std::collections::BTreeMap;

/// 历史数据在卡片与图表上的展示口径：近 30 天。
pub const HISTORY_WINDOW_DAYS: u64 = 30;

/// 连续缺失超过该天数时，整体标记为中断，避免把空柱误读成“零用量”。
const MAX_MISSING_DAYS: usize = 7;

pub fn today() -> NaiveDate {
    Utc::now().with_timezone(&display_zone()).date_naive()
}

pub fn window_start(today: NaiveDate) -> NaiveDate {
    today
        .checked_sub_days(Days::new(HISTORY_WINDOW_DAYS - 1))
        .unwrap_or(today)
}

pub fn missing_days(today: NaiveDate, last_date: Option<NaiveDate>) -> Vec<NaiveDate> {
    let mut missing = Vec::new();
    let Some(mut date) = last_date.and_then(|date| date.succ_opt()) else {
        return missing;
    };
    while date <= today {
        missing.push(date);
        let Some(next) = date.succ_opt() else {
            break;
        };
        date = next;
    }
    missing
}

/// 把已存数据展开成展示窗口。
///
/// 上一次成功查询的“当天”在跨天后会变成普通历史日；
/// 今天的数据只有在最近一次查询成功时才有效，失败时直接置空。
pub fn daily(
    history: &ProviderHistory,
    start: NaiveDate,
    today: NaiveDate,
) -> Vec<(DailyUsage, bool)> {
    let live = &history.live;
    let record = live.detail.as_ref();
    let live_date = record.and_then(|record| record.last_date);
    let mut days = history
        .days
        .iter()
        .map(|record| (record.date, DailyUsage::from(record)))
        .collect::<BTreeMap<_, _>>();
    if let Some(date) = live_date.filter(|date| *date < today) {
        days.insert(
            date,
            DailyUsage {
                date,
                input_tokens: live.input_tokens,
                output_tokens: live.output_tokens,
                total_tokens: live.total_tokens,
                cost: live.cost,
            },
        );
    }
    let fresh = record.is_some_and(|record| {
        record.state == SnapshotState::Success && record.last_date == Some(today)
    });
    let mut result = Vec::new();
    let mut date = start;
    loop {
        if date == today {
            result.push((
                DailyUsage {
                    date,
                    input_tokens: if fresh { live.input_tokens } else { 0 },
                    output_tokens: if fresh { live.output_tokens } else { 0 },
                    total_tokens: if fresh { live.total_tokens } else { 0 },
                    cost: if fresh { live.cost } else { None },
                },
                true,
            ));
        } else if let Some(day) = days.get(&date) {
            if day.total_tokens > 0 || day.input_tokens > 0 || day.output_tokens > 0 {
                result.push((day.clone(), false));
            }
        }
        if date >= today {
            break;
        }
        let Some(next) = date.succ_opt() else {
            break;
        };
        date = next;
    }
    result
}

/// 把历史还原成卡片展示用的快照。
pub fn restored_snapshot(
    provider_id: &str,
    record: &SnapshotRecord,
    history: &ProviderHistory,
    missing: &[NaiveDate],
    now: chrono::DateTime<Utc>,
) -> QuotaSnapshot {
    let today = today();
    let visible = daily(history, window_start(today), today);
    let today_placeholder = visible
        .iter()
        .find(|(_, is_live)| *is_live)
        .map(|(day, _)| day.clone());
    let today_entry = today_placeholder
        .clone()
        .filter(|day| day.total_tokens > 0 || day.input_tokens > 0 || day.output_tokens > 0);
    let past = visible
        .into_iter()
        .filter(|(day, is_live)| !*is_live && day.date < today)
        .map(|(day, _)| day)
        .filter(|day| day.total_tokens > 0 || day.input_tokens > 0 || day.output_tokens > 0)
        .collect::<Vec<_>>();

    let has_daily = !past.is_empty() || today_entry.is_some();
    let cpa = record.card_variant.as_card_variant() == CardVariant::CpaUsage;
    let mut total_usage = if has_daily && !cpa {
        period_stats(&past, today_entry.as_ref())
    } else {
        record.total_usage.clone().unwrap_or_default()
    };
    if has_daily && !cpa {
        total_usage.requests = record.total_usage.as_ref().and_then(|stats| stats.requests);
    }

    let mut snapshot = QuotaSnapshot::success(provider_id);
    snapshot.remaining_amount = record.remaining_amount;
    snapshot.used_amount = if cpa || !has_daily {
        record.used_amount
    } else {
        Some(total_usage.total_tokens.unwrap_or(0) as f64)
    };
    snapshot.total_amount = record.total_amount;
    snapshot.currency = record.currency.clone();
    snapshot.today_usage = if cpa || !has_daily {
        record.today_usage.clone()
    } else {
        today_entry.as_ref().map(|day| today_stats(day, record))
    };
    snapshot.total_usage = Some(total_usage);
    snapshot.channels = record
        .ranges
        .last()
        .map(|range| range.channels.clone())
        .unwrap_or_default();
    snapshot.cpa_usage_ranges = record.ranges.clone();
    snapshot.plan_name = record.plan_name.clone();
    snapshot.quota_windows = record.quota_windows.clone();
    snapshot.expires_at = record.expires_at;
    snapshot.updated_at = record.updated_at.or(Some(now));
    snapshot.card_variant = record.card_variant.as_card_variant();

    // 今天的位置始终保留：缺失时以零值占位，1d 视图才不会把昨天误当今天。
    let has_data = !past.is_empty() || today_entry.is_some() || !record.ranges.is_empty();
    snapshot.daily_usage = if has_data {
        past.into_iter().chain(today_placeholder).collect()
    } else {
        Vec::new()
    };
    let stale = record.state == SnapshotState::Unavailable;
    let interrupted = has_data && missing.len() > MAX_MISSING_DAYS;
    if interrupted {
        snapshot.state = QuotaLoadState::Error(interruption_message(record, missing));
        snapshot.warning = None;
    } else if stale && !has_data {
        snapshot.state = QuotaLoadState::Error(
            record
                .warning
                .clone()
                .unwrap_or_else(|| "本次刷新失败，暂无历史数据".to_string()),
        );
        snapshot.warning = None;
    } else if stale {
        snapshot.state = QuotaLoadState::Success;
        snapshot.warning = Some(match record.warning.as_deref() {
            Some(message) => format!("{message}；{}", unavailable_notice(missing)),
            None => unavailable_notice(missing),
        });
    } else if !missing.is_empty() {
        snapshot.warning = Some(unavailable_notice(missing));
    } else {
        snapshot.warning = record.warning.clone();
    }
    snapshot
}

pub fn date_of(value: chrono::DateTime<Utc>) -> NaiveDate {
    value.with_timezone(&display_zone()).date_naive()
}

pub fn text_of(value: chrono::DateTime<Utc>) -> String {
    date_text(date_of(value))
}

pub fn unavailable_notice(missing: &[NaiveDate]) -> String {
    if missing.is_empty() {
        return "本次刷新失败，已展示上次成功获取的数据".to_string();
    }
    let days = if missing.len() == 1 {
        date_text(missing[0])
    } else {
        format!(
            "{} 至 {}",
            date_text(missing[0]),
            date_text(missing[missing.len() - 1])
        )
    };
    format!("{days} 的数据暂未获取，已展示此前的历史数据")
}

pub fn interruption_message(record: &SnapshotRecord, missing: &[NaiveDate]) -> String {
    let last = record
        .last_date
        .map(date_text)
        .unwrap_or_else(|| "此前".to_string());
    format!(
        "历史数据中断：{} 起连续 {} 天未获取，仅展示到 {}",
        date_text(missing[0]),
        missing.len(),
        last
    )
}

fn period_stats(past: &[DailyUsage], today: Option<&DailyUsage>) -> UsageStatistics {
    let days = past.iter().chain(today).collect::<Vec<_>>();
    let mut cost = None;
    for day in &days {
        if let Some(value) = day.cost {
            cost = Some(cost.unwrap_or(0.0) + value);
        }
    }
    UsageStatistics {
        actual_cost: cost,
        input_tokens: Some(days.iter().map(|day| day.input_tokens).sum()),
        output_tokens: Some(days.iter().map(|day| day.output_tokens).sum()),
        total_tokens: Some(days.iter().map(|day| day.total_tokens).sum()),
        ..UsageStatistics::default()
    }
}

fn today_stats(day: &DailyUsage, record: &SnapshotRecord) -> UsageStatistics {
    let base = record.today_usage.clone().unwrap_or_default();
    UsageStatistics {
        input_tokens: Some(day.input_tokens),
        output_tokens: Some(day.output_tokens),
        total_tokens: Some(day.total_tokens),
        actual_cost: day.cost.or(base.actual_cost),
        ..base
    }
}
