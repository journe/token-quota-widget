use crate::config::WidgetConfig;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardStatus {
    Success,
    Loading,
    Error,
}

#[derive(Clone, Debug)]
pub struct ProviderCard {
    pub name: String,
    pub subtitle: String,
    pub amount: String,
    pub detail: String,
    pub status: CardStatus,
    pub badge: String,
}

#[derive(Clone, Debug)]
pub struct AppState {
    pub cards: Vec<ProviderCard>,
    pub refreshing: bool,
    pub updated_ago: Option<Duration>,
    pub using_demo_data: bool,
    pub config_path: String,
}

impl AppState {
    pub fn demo(config_path: String) -> Self {
        Self {
            cards: vec![
                ProviderCard {
                    name: "OneToken".into(),
                    subtitle: "中转站 · 余额".into(),
                    amount: "¥ 371.58".into(),
                    detail: "已用 ¥128.42 / 总额 ¥500.00".into(),
                    status: CardStatus::Success,
                    badge: "正常".into(),
                },
                ProviderCard {
                    name: "z.ai Coding Plan".into(),
                    subtitle: "套餐额度 · Pro".into(),
                    amount: "87.5%".into(),
                    detail: "本月剩余 · 24 天后重置".into(),
                    status: CardStatus::Success,
                    badge: "正常".into(),
                },
                ProviderCard {
                    name: "CPA 本机用量".into(),
                    subtitle: "本机 Token 统计".into(),
                    amount: "1.28M".into(),
                    detail: "今日 86.4K · 累计 1.28M Tokens".into(),
                    status: CardStatus::Success,
                    badge: "正常".into(),
                },
                ProviderCard {
                    name: "自建中转站".into(),
                    subtitle: "自定义 JSON 接口".into(),
                    amount: "查询失败".into(),
                    detail: "HTTP 401 Unauthorized · 请检查 API Key".into(),
                    status: CardStatus::Error,
                    badge: "异常".into(),
                },
            ],
            refreshing: false,
            updated_ago: Some(Duration::ZERO),
            using_demo_data: true,
            config_path,
        }
    }

    pub fn from_config(config: &WidgetConfig, config_path: String) -> Self {
        let cards = config
            .provider_names()
            .into_iter()
            .map(|name| ProviderCard {
                name: name.to_string(),
                subtitle: "等待接入额度适配器".into(),
                amount: "等待查询".into(),
                detail: "Rust 原型阶段：配置已读取，尚未发起网络请求".into(),
                status: CardStatus::Loading,
                badge: "加载中".into(),
            })
            .collect::<Vec<_>>();

        Self {
            cards,
            refreshing: false,
            updated_ago: None,
            using_demo_data: false,
            config_path,
        }
    }

    pub fn refresh(&mut self) {
        self.refreshing = true;
    }

    pub fn finish_refresh(&mut self, started_at: Instant) {
        self.refreshing = false;
        self.updated_ago = Some(started_at.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{parse_config, WidgetConfig};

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
        assert!(state.using_demo_data);
    }

    #[test]
    fn config_state_uses_enabled_provider_names() {
        let config: WidgetConfig = parse_config(
            r#"{"providers":[{"id":"one","name":"OneToken","type":"onetoken","enabled":true}]}"#,
        )
        .expect("配置应可解析");

        let state = AppState::from_config(&config, "test".into());
        assert_eq!(state.cards.len(), 1);
        assert_eq!(state.cards[0].name, "OneToken");
        assert!(!state.using_demo_data);
    }
}
