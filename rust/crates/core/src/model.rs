use crate::config::ProviderConfig;
use crate::domain::display;
use crate::domain::model::{
    CardVariant, CpaUsageRange, DailyUsage, QuotaLoadState, QuotaSnapshot, QuotaWindow,
    UsageChannel, UsageStatistics,
};
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStatus {
    Success,
    Loading,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotaWindowRow {
    pub label: String,
    pub used: String,
    pub resets_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageRow {
    pub label: String,
    pub today: String,
    pub total: String,
}

#[derive(Clone, Debug)]
pub struct ProviderCard {
    pub provider_id: String,
    pub name: String,
    pub subtitle: String,
    pub amount: String,
    pub updated: String,
    pub status: CardStatus,
    pub badge: String,
    pub warning: Option<String>,
    pub remaining_percent: Option<f32>,
    pub variant: CardVariant,
    pub usage_total_label: String,
    pub quota_window_rows: Vec<QuotaWindowRow>,
    pub usage_rows: Vec<UsageRow>,
    pub currency: Option<String>,
    pub daily_usage: Vec<DailyUsage>,
    pub channels: Vec<UsageChannel>,
    pub cpa_usage_ranges: Vec<CpaUsageRange>,
}

impl ProviderCard {
    fn from_snapshot(provider: &ProviderConfig, snapshot: &QuotaSnapshot) -> Self {
        let status = match snapshot.state {
            QuotaLoadState::Success => CardStatus::Success,
            QuotaLoadState::Loading => CardStatus::Loading,
            QuotaLoadState::Error(_) => CardStatus::Error,
        };
        Self {
            provider_id: provider.id.clone(),
            name: provider.name.trim().to_string(),
            subtitle: snapshot
                .plan_name
                .clone()
                .filter(|plan| !plan.trim().is_empty())
                .unwrap_or_else(|| type_label(&provider.provider_type).to_string()),
            amount: display::amount(snapshot),
            updated: format!("更新 {}", display::updated_at(snapshot)),
            status,
            warning: snapshot.warning.clone(),
            badge: if snapshot.warning.is_some() {
                "已回退".to_string()
            } else {
                match status {
                    CardStatus::Success => "正常",
                    CardStatus::Loading => "加载中",
                    CardStatus::Error => "异常",
                }
                .to_string()
            },
            remaining_percent: remaining_percent(snapshot),
            variant: card_variant(provider, snapshot),
            usage_total_label: if snapshot.card_variant == CardVariant::DeepSeekPlatform {
                "近 30 天"
            } else {
                "累计"
            }
            .to_string(),
            quota_window_rows: display::quota_window_rows(snapshot)
                .into_iter()
                .map(|row| QuotaWindowRow {
                    label: row.label,
                    used: row.used,
                    resets_at: row.resets_at,
                })
                .collect(),
            daily_usage: snapshot.daily_usage.clone(),
            channels: snapshot.channels.clone(),
            cpa_usage_ranges: snapshot.cpa_usage_ranges.clone(),
            currency: snapshot.currency.clone(),
            usage_rows: display::usage_rows(snapshot)
                .into_iter()
                .map(|row| UsageRow {
                    label: row.label,
                    today: row.today,
                    total: row.total,
                })
                .collect(),
        }
    }
}

pub struct AppState {
    providers: Vec<ProviderConfig>,
    pub cards: Vec<ProviderCard>,
    pub refreshing: bool,
    pub last_updated: Option<DateTime<Utc>>,
    pub using_demo_data: bool,
    pub config_path: String,
    pub config_error: Option<String>,
    pub notice: Option<String>,
}

impl AppState {
    pub fn demo(config_path: String) -> Self {
        let providers = demo_providers();
        let snapshots = demo_snapshots();
        let cards = providers
            .iter()
            .zip(snapshots.iter())
            .map(|(provider, snapshot)| ProviderCard::from_snapshot(provider, snapshot))
            .collect();
        Self {
            providers,
            cards,
            refreshing: false,
            last_updated: Some(Utc::now()),
            using_demo_data: true,
            config_path,
            config_error: None,
            notice: None,
        }
    }

    pub fn from_config(config: &crate::config::WidgetConfig, config_path: String) -> Self {
        let providers = config.normalized().providers;
        let cards = providers
            .iter()
            .map(|provider| {
                ProviderCard::from_snapshot(provider, &QuotaSnapshot::loading(&provider.id))
            })
            .collect();
        Self {
            providers,
            cards,
            refreshing: false,
            last_updated: None,
            using_demo_data: false,
            config_path,
            config_error: None,
            notice: None,
        }
    }

    pub fn config_error(config_path: String, message: String) -> Self {
        Self {
            providers: Vec::new(),
            cards: Vec::new(),
            refreshing: false,
            last_updated: None,
            using_demo_data: false,
            config_path,
            config_error: Some(message),
            notice: None,
        }
    }

    pub fn apply_snapshots(&mut self, snapshots: &[QuotaSnapshot]) {
        let by_id = snapshots
            .iter()
            .map(|snapshot| (snapshot.provider_id.as_str(), snapshot))
            .collect::<HashMap<_, _>>();
        self.cards = self
            .providers
            .iter()
            .map(|provider| {
                let snapshot = by_id
                    .get(provider.id.as_str())
                    .map(|snapshot| (*snapshot).clone())
                    .unwrap_or_else(|| QuotaSnapshot::loading(&provider.id));
                ProviderCard::from_snapshot(provider, &snapshot)
            })
            .collect();
    }

    pub fn mark_refreshing(&mut self) {
        self.refreshing = true;
    }

    pub fn finish_refresh(&mut self) {
        self.refreshing = false;
        self.last_updated = Some(Utc::now());
    }

    pub fn providers(&self) -> &[ProviderConfig] {
        &self.providers
    }

    pub fn provider(&self, provider_id: &str) -> Option<&ProviderConfig> {
        self.providers
            .iter()
            .find(|provider| provider.id == provider_id)
    }

    /// 用本地历史填充卡片；没有历史时保持加载态。
    /// 历史数据带缺失日期时，卡片显示“已回退”并在 warning 中提示缺失范围。
    pub fn restore_history(&mut self, history: &dyn crate::history::HistoryStore) {
        self.cards = self
            .providers
            .iter()
            .map(|provider| {
                let Some(snapshot) = history.restore(&provider.id) else {
                    return ProviderCard::from_snapshot(
                        provider,
                        &QuotaSnapshot::loading(&provider.id),
                    );
                };
                ProviderCard::from_snapshot(provider, &snapshot)
            })
            .collect();
    }

    /// 刷新开始时优先展示已有历史，避免整屏回到“加载中”。
    pub fn begin_refresh(&mut self, history: &dyn crate::history::HistoryStore) {
        self.refreshing = true;
        self.restore_history(history);
    }

    pub fn set_providers_loading(&mut self, providers: Vec<ProviderConfig>) {
        self.cards = providers
            .iter()
            .map(|provider| {
                ProviderCard::from_snapshot(provider, &QuotaSnapshot::loading(&provider.id))
            })
            .collect();
        self.providers = providers;
        self.last_updated = None;
        self.notice = None;
    }

    pub fn reorder_provider(&mut self, from_index: usize, to_index: usize) -> bool {
        if from_index >= self.providers.len() {
            return false;
        }
        let bounded = to_index.min(self.providers.len().saturating_sub(1));
        if from_index == bounded {
            return true;
        }
        let provider = self.providers.remove(from_index);
        self.providers.insert(bounded, provider);
        let order = self
            .providers
            .iter()
            .map(|provider| provider.id.as_str())
            .collect::<Vec<_>>();
        self.cards.sort_by_key(|card| {
            order
                .iter()
                .position(|id| *id == card.provider_id)
                .unwrap_or(usize::MAX)
        });
        true
    }

    pub fn set_notice(&mut self, message: impl Into<String>) {
        self.notice = Some(message.into());
    }

    pub fn clear_notice(&mut self) {
        self.notice = None;
    }

    pub fn last_updated_text(&self) -> String {
        match self.last_updated {
            Some(instant) => format!("上次更新 {}", display::time(instant)),
            None => "上次 --:--".to_string(),
        }
    }
}

fn card_variant(provider: &ProviderConfig, snapshot: &QuotaSnapshot) -> CardVariant {
    if provider.provider_type == "onetoken" && snapshot.card_variant == CardVariant::Default {
        CardVariant::OneToken
    } else {
        snapshot.card_variant
    }
}

fn remaining_percent(snapshot: &QuotaSnapshot) -> Option<f32> {
    if snapshot.state != QuotaLoadState::Success {
        return None;
    }
    if let (Some(remaining), Some(total)) = (snapshot.remaining_amount, snapshot.total_amount) {
        if total > 0.0 {
            return Some((remaining / total).clamp(0.0, 1.0) as f32);
        }
    }
    snapshot
        .quota_windows
        .iter()
        .find(|window| window.label == "周限额")
        .and_then(|window| window.used_percentage)
        .map(|used| ((100.0 - used.clamp(0.0, 100.0)) / 100.0) as f32)
}

fn type_label(provider_type: &str) -> &'static str {
    match provider_type {
        "onetoken" => "中转站余额",
        "zai-coding-plan" => "套餐额度",
        "cpa-token-usage" => "本机 Token 统计",
        "custom-json" => "自定义 JSON 接口",
        _ => "额度",
    }
}

fn demo_providers() -> Vec<ProviderConfig> {
    [
        ("one", "OneToken", "onetoken"),
        ("zai", "z.ai Coding Plan", "zai-coding-plan"),
        ("cpa", "CPA 本机用量", "cpa-token-usage"),
        ("custom", "自建中转站", "custom-json"),
    ]
    .into_iter()
    .map(|(id, name, provider_type)| ProviderConfig {
        id: id.to_string(),
        name: name.to_string(),
        provider_type: provider_type.to_string(),
        ..ProviderConfig::default()
    })
    .collect()
}

fn demo_snapshots() -> Vec<QuotaSnapshot> {
    let now = Utc::now();
    let mut one = QuotaSnapshot::success("one");
    one.remaining_amount = Some(371.58);
    one.used_amount = Some(128.42);
    one.total_amount = Some(500.0);
    one.currency = Some("CNY".to_string());
    one.updated_at = Some(now);
    one.today_usage = Some(usage(Some(1.5), 86_400, 12, 96_000));
    one.total_usage = Some(usage(Some(20.0), 1_280_000, 4_800, 2_000_000));

    let mut zai = QuotaSnapshot::success("zai");
    zai.remaining_amount = Some(87.5);
    zai.total_amount = Some(100.0);
    zai.plan_name = Some("GLM Coding Pro".to_string());
    zai.updated_at = Some(now);
    zai.quota_windows = vec![
        window("5 小时限额", 30.0, now + Duration::hours(2)),
        window("周限额", 12.5, now + Duration::days(4)),
        window("MCP 工具额度", 5.0, now + Duration::days(1)),
    ];

    let mut cpa = QuotaSnapshot::success("cpa");
    cpa.used_amount = Some(1_280_000.0);
    cpa.plan_name = Some("本地 Token 用量".to_string());
    cpa.updated_at = Some(now);
    cpa.today_usage = Some(usage(None, 86_400, 320, 92_000));
    cpa.total_usage = Some(usage(None, 1_280_000, 4_800, 2_000_000));

    let custom = QuotaSnapshot::error("custom", "认证失败，请检查 API Key");
    vec![one, zai, cpa, custom]
}

fn usage(
    actual_cost: Option<f64>,
    input_tokens: i64,
    requests: i64,
    total_tokens: i64,
) -> UsageStatistics {
    UsageStatistics {
        actual_cost,
        input_tokens: Some(input_tokens),
        output_tokens: Some(input_tokens / 2),
        requests: Some(requests),
        total_tokens: Some(total_tokens),
        ..UsageStatistics::default()
    }
}

fn window(label: &str, used: f64, resets_at: DateTime<Utc>) -> QuotaWindow {
    QuotaWindow {
        label: label.to_string(),
        used_percentage: Some(used),
        resets_at: Some(resets_at),
        used_amount: None,
        total_amount: None,
        details: Vec::new(),
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
