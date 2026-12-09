//! DTO 与领域模型之间的转换。

use super::types::*;
use crate::domain::model::{
    CpaModelUsage, CpaUsagePoint, CpaUsageRange, DailyUsage, QuotaDetail, QuotaWindow,
    UsageChannel, UsageStatistics,
};
use crate::history::model::{
    date_text, parse_date, timestamp, timestamp_value, CardVariantValue, DayUsageRecord,
    HistoryFile, LiveRecord, PlainRecord, ProviderHistory, SnapshotRecord, SnapshotState,
};
use chrono::NaiveDate;

impl From<&HistoryFile> for HistoryFileJson {
    fn from(file: &HistoryFile) -> Self {
        Self {
            version: file.version,
            providers: file.providers.iter().map(ProviderJson::from).collect(),
        }
    }
}

impl From<&ProviderJson> for ProviderHistory {
    fn from(json: &ProviderJson) -> Self {
        Self {
            provider_id: json.provider_id.clone(),
            days: json.days.iter().filter_map(DayJson::record).collect(),
            live: LiveRecord::from(&json.live),
        }
    }
}

impl DayJson {
    fn record(&self) -> Option<DayUsageRecord> {
        Some(DayUsageRecord {
            date: parse_date(&self.date)?,
            input_tokens: self.input,
            output_tokens: self.output,
            total_tokens: self.total,
            cost: self.cost,
        })
    }
}

impl From<&DayUsageRecord> for DayJson {
    fn from(record: &DayUsageRecord) -> Self {
        Self {
            date: date_text(record.date),
            input: record.input_tokens,
            output: record.output_tokens,
            total: record.total_tokens,
            cost: record.cost,
        }
    }
}

impl From<&ProviderHistory> for ProviderJson {
    fn from(history: &ProviderHistory) -> Self {
        Self {
            provider_id: history.provider_id.clone(),
            days: history.days.iter().map(DayJson::from).collect(),
            live: LiveJson::from(&history.live),
        }
    }
}

impl From<&LiveRecord> for LiveJson {
    fn from(live: &LiveRecord) -> Self {
        Self {
            input: live.input_tokens,
            output: live.output_tokens,
            total: live.total_tokens,
            cost: live.cost,
            plain: live.plain.as_ref().map(PlainJson::from),
            detail: live.detail.as_ref().map(SnapshotJson::from),
        }
    }
}

impl From<&LiveJson> for LiveRecord {
    fn from(json: &LiveJson) -> Self {
        Self {
            input_tokens: json.input,
            output_tokens: json.output,
            total_tokens: json.total,
            cost: json.cost,
            plain: json.plain.as_ref().map(PlainRecord::from),
            detail: json.detail.as_ref().map(SnapshotRecord::from),
        }
    }
}

impl From<&PlainRecord> for PlainJson {
    fn from(record: &PlainRecord) -> Self {
        Self {
            fetched_at: record.fetched_at.map(timestamp),
            snapshot: SnapshotJson::from(&record.snapshot),
        }
    }
}

impl From<&PlainJson> for PlainRecord {
    fn from(json: &PlainJson) -> Self {
        Self {
            fetched_at: json.fetched_at.map(timestamp_value),
            snapshot: SnapshotRecord::from(&json.snapshot),
        }
    }
}

impl From<&SnapshotRecord> for SnapshotJson {
    fn from(record: &SnapshotRecord) -> Self {
        Self {
            state: if record.state.is_unavailable() {
                "unavailable"
            } else {
                "success"
            }
            .to_string(),
            warning: record.warning.clone(),
            remaining_amount: record.remaining_amount,
            used_amount: record.used_amount,
            total_amount: record.total_amount,
            currency: record.currency.clone(),
            today_usage: record.today_usage.as_ref().map(StatsJson::from),
            total_usage: record.total_usage.as_ref().map(StatsJson::from),
            quota_windows: record.quota_windows.iter().map(WindowJson::from).collect(),
            plan_name: record.plan_name.clone(),
            expires_at: record.expires_at.map(date_text),
            last_date: record.last_date.map(date_text),
            updated_at: record.updated_at.map(timestamp),
            card_variant: record.card_variant.0.clone(),
            ranges: record.ranges.iter().map(RangeJson::from).collect(),
        }
    }
}

impl From<&SnapshotJson> for SnapshotRecord {
    fn from(json: &SnapshotJson) -> Self {
        Self {
            state: if json.state == "unavailable" {
                SnapshotState::Unavailable
            } else {
                SnapshotState::Success
            },
            warning: json.warning.clone(),
            remaining_amount: json.remaining_amount,
            used_amount: json.used_amount,
            total_amount: json.total_amount,
            currency: json.currency.clone(),
            today_usage: json.today_usage.as_ref().map(UsageStatistics::from),
            total_usage: json.total_usage.as_ref().map(UsageStatistics::from),
            quota_windows: json.quota_windows.iter().map(QuotaWindow::from).collect(),
            plan_name: json.plan_name.clone(),
            expires_at: json.expires_at.as_deref().and_then(parse_date),
            last_date: json.last_date.as_deref().and_then(parse_date),
            updated_at: json.updated_at.map(timestamp_value),
            card_variant: CardVariantValue(json.card_variant.clone()),
            ranges: json.ranges.iter().map(CpaUsageRange::from).collect(),
        }
    }
}

impl From<&UsageStatistics> for StatsJson {
    fn from(stats: &UsageStatistics) -> Self {
        Self {
            actual_cost: stats.actual_cost,
            cache_creation_tokens: stats.cache_creation_tokens,
            cache_read_tokens: stats.cache_read_tokens,
            cost: stats.cost,
            input_tokens: stats.input_tokens,
            output_tokens: stats.output_tokens,
            requests: stats.requests,
            total_tokens: stats.total_tokens,
        }
    }
}

impl From<&StatsJson> for UsageStatistics {
    fn from(json: &StatsJson) -> Self {
        Self {
            actual_cost: json.actual_cost,
            cache_creation_tokens: json.cache_creation_tokens,
            cache_read_tokens: json.cache_read_tokens,
            cost: json.cost,
            input_tokens: json.input_tokens,
            output_tokens: json.output_tokens,
            requests: json.requests,
            total_tokens: json.total_tokens,
        }
    }
}

impl From<&QuotaWindow> for WindowJson {
    fn from(window: &QuotaWindow) -> Self {
        Self {
            label: window.label.clone(),
            used_percentage: window.used_percentage,
            resets_at: window.resets_at.map(timestamp),
            used_amount: window.used_amount,
            total_amount: window.total_amount,
            details: window.details.iter().map(DetailJson::from).collect(),
        }
    }
}

impl From<&WindowJson> for QuotaWindow {
    fn from(json: &WindowJson) -> Self {
        Self {
            label: json.label.clone(),
            used_percentage: json.used_percentage,
            resets_at: json.resets_at.map(timestamp_value),
            used_amount: json.used_amount,
            total_amount: json.total_amount,
            details: json.details.iter().map(QuotaDetail::from).collect(),
        }
    }
}

impl From<&QuotaDetail> for DetailJson {
    fn from(detail: &QuotaDetail) -> Self {
        Self {
            model_code: detail.model_code.clone(),
            usage: detail.usage,
        }
    }
}

impl From<&DetailJson> for QuotaDetail {
    fn from(json: &DetailJson) -> Self {
        Self {
            model_code: json.model_code.clone(),
            usage: json.usage,
        }
    }
}

impl From<&DailyUsage> for DailyJson {
    fn from(day: &DailyUsage) -> Self {
        Self {
            date: date_text(day.date),
            input: day.input_tokens,
            output: day.output_tokens,
            total: day.total_tokens,
            cost: day.cost,
        }
    }
}

impl From<&DailyJson> for DailyUsage {
    fn from(json: &DailyJson) -> Self {
        Self {
            date: parse_date(&json.date).unwrap_or_else(|| default_date()),
            input_tokens: json.input,
            output_tokens: json.output,
            total_tokens: json.total,
            cost: json.cost,
        }
    }
}

fn default_date() -> NaiveDate {
    NaiveDate::default()
}

pub fn channels_json(channels: &[UsageChannel]) -> Vec<ChannelJson> {
    channels.iter().map(ChannelJson::from).collect()
}

impl From<&UsageChannel> for ChannelJson {
    fn from(channel: &UsageChannel) -> Self {
        Self {
            name: channel.name.clone(),
            input: channel.input_tokens,
            output: channel.output_tokens,
            total: channel.total_tokens,
        }
    }
}

impl From<&ChannelJson> for UsageChannel {
    fn from(json: &ChannelJson) -> Self {
        Self {
            name: json.name.clone(),
            input_tokens: json.input,
            output_tokens: json.output,
            total_tokens: json.total,
        }
    }
}

impl From<&CpaUsageRange> for RangeJson {
    fn from(range: &CpaUsageRange) -> Self {
        Self {
            key: range.key.clone(),
            label: range.label.clone(),
            input: range.input_tokens,
            output: range.output_tokens,
            total: range.total_tokens,
            requests: range.requests,
            channels: channels_json(&range.channels),
            points: range.points.iter().map(PointJson::from).collect(),
        }
    }
}

impl From<&RangeJson> for CpaUsageRange {
    fn from(json: &RangeJson) -> Self {
        Self {
            key: json.key.clone(),
            label: json.label.clone(),
            input_tokens: json.input,
            output_tokens: json.output,
            total_tokens: json.total,
            requests: json.requests,
            channels: json.channels.iter().map(UsageChannel::from).collect(),
            points: json.points.iter().map(CpaUsagePoint::from).collect(),
        }
    }
}

impl From<&CpaUsagePoint> for PointJson {
    fn from(point: &CpaUsagePoint) -> Self {
        Self {
            label: point.label.clone(),
            tooltip: point.tooltip.clone(),
            input: point.input_tokens,
            output: point.output_tokens,
            total: point.total_tokens,
            models: point.models.iter().map(ModelJson::from).collect(),
        }
    }
}

impl From<&PointJson> for CpaUsagePoint {
    fn from(json: &PointJson) -> Self {
        Self {
            label: json.label.clone(),
            tooltip: json.tooltip.clone(),
            input_tokens: json.input,
            output_tokens: json.output,
            total_tokens: json.total,
            models: json.models.iter().map(CpaModelUsage::from).collect(),
        }
    }
}

impl From<&CpaModelUsage> for ModelJson {
    fn from(model: &CpaModelUsage) -> Self {
        Self {
            model: model.model.clone(),
            input: model.input_tokens,
            output: model.output_tokens,
            total: model.total_tokens,
        }
    }
}

impl From<&ModelJson> for CpaModelUsage {
    fn from(json: &ModelJson) -> Self {
        Self {
            model: json.model.clone(),
            input_tokens: json.input,
            output_tokens: json.output,
            total_tokens: json.total,
        }
    }
}
