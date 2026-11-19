use crate::config::ProviderConfig;
use crate::domain::display;
use crate::domain::model::{QuotaLoadState, QuotaSnapshot, QuotaWindow, UsageStatistics};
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
    pub remaining_percent: Option<f32>,
    pub quota_window_rows: Vec<QuotaWindowRow>,
    pub usage_rows: Vec<UsageRow>,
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
            badge: match status {
                CardStatus::Success => "正常",
                CardStatus::Loading => "加载中",
                CardStatus::Error => "异常",
            }
            .to_string(),
            remaining_percent: remaining_percent(snapshot),
            quota_window_rows: display::quota_window_rows(snapshot)
                .into_iter()
                .map(|row| QuotaWindowRow {
                    label: row.label,
                    used: row.used,
                    resets_at: row.resets_at,
                })
                .collect(),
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

    pub fn last_updated_text(&self) -> String {
        match self.last_updated {
            Some(instant) => format!("上次更新 {}", display::time(instant)),
            None => "上次 --:--".to_string(),
        }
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
mod tests {
    use super::*;
    use crate::config::parse_config;

    #[test]
    fn demo_state_contains_success_loading_and_error_states() {
        let state = AppState::demo("demo".into());
        assert_eq!(state.cards.len(), 4);
        assert!(state
            .cards
            .iter()
            .any(|card| card.status == CardStatus::Success));
        assert!(state
            .cards
            .iter()
            .any(|card| card.status == CardStatus::Error));
        assert!(state.cards[2].amount.contains("已用"));
        assert!(state.using_demo_data);
    }

    #[test]
    fn config_state_uses_normalized_providers_and_loading_cards() {
        let config = parse_config(
            r#"{"providers":[
                {"id":"one","name":"OneToken","type":"onetoken","enabled":true},
                {"id":"off","name":"停用","type":"onetoken","enabled":false}
            ]}"#,
        )
        .expect("配置应可解析");
        let state = AppState::from_config(&config, "test".into());
        assert_eq!(state.cards.len(), 1);
        assert_eq!(state.cards[0].name, "OneToken");
        assert_eq!(state.cards[0].status, CardStatus::Loading);
        assert!(!state.using_demo_data);
    }

    #[test]
    fn apply_snapshots_keeps_order_and_isolates_errors() {
        let config = parse_config(
            r#"{"providers":[
                {"id":"a","name":"A","type":"onetoken"},
                {"id":"b","name":"B","type":"custom-json"}
            ]}"#,
        )
        .expect("配置应可解析");
        let mut state = AppState::from_config(&config, "test".into());
        state.apply_snapshots(&[
            QuotaSnapshot::error("b", "网络请求失败"),
            QuotaSnapshot::success("a"),
        ]);
        assert_eq!(state.cards.len(), 2);
        assert_eq!(state.cards[0].provider_id, "a");
        assert_eq!(state.cards[1].status, CardStatus::Error);
        assert_eq!(state.cards[1].amount, "网络请求失败");
    }

    #[test]
    fn computes_remaining_progress_for_amounts_and_weekly_window() {
        let state = AppState::demo("demo".into());
        assert!((state.cards[0].remaining_percent.unwrap() - 0.74316).abs() < 0.001);
        assert!((state.cards[1].remaining_percent.unwrap() - 0.875).abs() < 0.001);
        assert_eq!(state.cards[3].remaining_percent, None);
    }

    #[test]
    fn config_error_state_keeps_message_for_empty_screen() {
        let state = AppState::config_error("test".into(), "配置文件格式错误".into());
        assert!(state.cards.is_empty());
        assert_eq!(state.config_error.as_deref(), Some("配置文件格式错误"));
    }
}
