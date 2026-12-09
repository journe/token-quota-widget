use super::model::{
    DayUsageRecord, LiveRecord, Metrics, PlainRecord, ProviderHistory, SnapshotRecord,
};
use crate::domain::model::QuotaSnapshot;
use chrono::Utc;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeReport {
    pub days_added: usize,
    pub days_unchanged: usize,
    pub live_changed: bool,
}

impl MergeReport {
    pub fn changed(&self) -> bool {
        self.days_added > 0 || self.live_changed
    }
}

pub fn merge_snapshot(
    history: &mut ProviderHistory,
    snapshot: &QuotaSnapshot,
    now: chrono::DateTime<Utc>,
) -> MergeReport {
    if snapshot.daily_usage.is_empty() {
        return merge_plain(history, snapshot, now);
    }
    merge_detailed(history, snapshot, now)
}

fn merge_plain(
    history: &mut ProviderHistory,
    snapshot: &QuotaSnapshot,
    now: chrono::DateTime<Utc>,
) -> MergeReport {
    let next = SnapshotRecord::from_snapshot(snapshot);
    let mut report = MergeReport::default();
    let previous = history.live.plain.as_ref();
    let same_payload =
        previous.map(|record| comparable(&record.snapshot)) == Some(comparable(&next));
    if same_payload {
        // 数据未变化不重复写盘；但跨天后首次成功查询仍需记录成功日期，
        // 否则离线恢复会误判今天尚未获取。
        let fetched_today = previous
            .and_then(|record| record.fetched_at)
            .map(super::view::date_of)
            == Some(super::view::date_of(now));
        if fetched_today {
            return report;
        }
        if let Some(record) = history.live.plain.as_mut() {
            record.fetched_at = Some(now);
        }
        report.live_changed = true;
        return report;
    }
    history.live.plain = Some(PlainRecord {
        fetched_at: Some(now),
        snapshot: next,
    });
    report.live_changed = true;
    report
}

fn merge_detailed(
    history: &mut ProviderHistory,
    snapshot: &QuotaSnapshot,
    now: chrono::DateTime<Utc>,
) -> MergeReport {
    let mut report = MergeReport::default();
    let mut daily = history
        .days
        .iter()
        .map(|record| (record.date, record.clone()))
        .collect::<BTreeMap<_, _>>();
    let last_date = snapshot
        .daily_usage
        .iter()
        .map(|day| day.date)
        .max()
        .unwrap_or_else(|| now.date_naive());

    // 上一次查询的“当天”在跨天后应沉淀为历史，不能随着 live 覆盖而丢失。
    if let Some(previous_date) = history
        .live
        .detail
        .as_ref()
        .and_then(|record| record.last_date)
    {
        if previous_date < last_date && !daily.contains_key(&previous_date) {
            daily.insert(
                previous_date,
                DayUsageRecord {
                    date: previous_date,
                    input_tokens: history.live.input_tokens,
                    output_tokens: history.live.output_tokens,
                    total_tokens: history.live.total_tokens,
                    cost: history.live.cost,
                },
            );
            report.days_added += 1;
        }
    }

    for day in &snapshot.daily_usage {
        if day.date == last_date {
            continue;
        }
        let record = DayUsageRecord::from(day);
        match daily.get(&record.date) {
            // 已结束日期的历史以首次成功获取为准，接口重复返回时跳过写入。
            Some(_) => report.days_unchanged += 1,
            None => {
                daily.insert(record.date, record);
                report.days_added += 1;
            }
        }
    }

    let live = snapshot
        .daily_usage
        .iter()
        .find(|day| day.date == last_date)
        .map(|day| Metrics {
            input_tokens: day.input_tokens,
            output_tokens: day.output_tokens,
            total_tokens: day.total_tokens,
            cost: day.cost,
        });
    if let Some(live) = &live {
        report.live_changed = current_metrics(&history.live) != *live;
    }
    let detail = SnapshotRecord::from_snapshot(snapshot);
    report.live_changed = report.live_changed
        || history.live.detail.as_ref().map(comparable).as_ref() != Some(&comparable(&detail));
    history.days = daily
        .into_values()
        .filter(|record| record.date < last_date)
        .collect();
    if let Some(live) = live {
        history.live.input_tokens = live.input_tokens;
        history.live.output_tokens = live.output_tokens;
        history.live.total_tokens = live.total_tokens;
        history.live.cost = live.cost;
    }
    history.live.plain = None;
    history.live.detail = Some(detail);
    report
}

/// 查询时间不参与比较，避免相同数据每次都触发重复写入。
fn comparable(record: &SnapshotRecord) -> SnapshotRecord {
    SnapshotRecord {
        updated_at: None,
        ..record.clone()
    }
}

fn current_metrics(live: &LiveRecord) -> Metrics {
    Metrics {
        input_tokens: live.input_tokens,
        output_tokens: live.output_tokens,
        total_tokens: live.total_tokens,
        cost: live.cost,
    }
}

/// 查询失败时，把成功结果之后的空档标记为不可用，并返回合并后的历史。
pub fn mark_unavailable(history: &ProviderHistory, message: &str) -> Option<ProviderHistory> {
    let detail = history.live.detail.as_ref()?;
    let last_date = detail.last_date?;
    let mut next = history.clone();
    let unavailable = SnapshotRecord::unavailable(detail, message, last_date);
    let unchanged = next
        .live
        .detail
        .as_ref()
        .map(|record| (comparable(record), record.state.clone()))
        == Some((comparable(&unavailable), unavailable.state.clone()));
    if unchanged {
        return None;
    }
    next.live.detail = Some(unavailable);
    Some(next)
}
