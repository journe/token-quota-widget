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
fn deepseek_platform_cards_use_a_distinct_variant_and_period_label() {
    let config = parse_config(
        r#"{"providers":[{"id":"ds","name":"DeepSeek","type":"custom-json","apiKey":"k"}]}"#,
    )
    .expect("配置应可解析");
    let mut state = AppState::from_config(&config, "test".into());
    let mut snapshot = QuotaSnapshot::success("ds");
    snapshot.card_variant = crate::domain::model::CardVariant::DeepSeekPlatform;
    state.apply_snapshots(&[snapshot]);
    assert_eq!(
        state.cards[0].variant,
        crate::domain::model::CardVariant::DeepSeekPlatform
    );
    assert_eq!(state.cards[0].usage_total_label, "近 30 天");
}

#[test]
fn onetoken_cards_use_the_dedicated_usage_variant() {
    let config =
        parse_config(r#"{"providers":[{"id":"one","name":"OneToken","type":"onetoken"}]}"#)
            .expect("配置应可解析");
    let mut state = AppState::from_config(&config, "test".into());
    assert_eq!(
        state.cards[0].variant,
        crate::domain::model::CardVariant::OneToken
    );
    let mut snapshot = QuotaSnapshot::success("one");
    snapshot.remaining_amount = Some(12.5);
    state.apply_snapshots(&[snapshot]);
    assert_eq!(
        state.cards[0].variant,
        crate::domain::model::CardVariant::OneToken
    );
    assert_eq!(state.cards[0].usage_total_label, "累计");
}

#[test]
fn fallback_warning_is_exposed_on_the_card() {
    let config = parse_config(
        r#"{"providers":[{"id":"ds","name":"DeepSeek","type":"custom-json","apiKey":"k"}]}"#,
    )
    .expect("配置应可解析");
    let mut state = AppState::from_config(&config, "test".into());
    let mut snapshot = QuotaSnapshot::success("ds");
    snapshot.warning = Some("平台令牌失效，已回退".into());
    state.apply_snapshots(&[snapshot]);
    assert_eq!(state.cards[0].badge, "已回退");
    assert_eq!(
        state.cards[0].warning.as_deref(),
        Some("平台令牌失效，已回退")
    );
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

#[test]
fn set_providers_loading_resets_cards_metadata_and_notice() {
    let config = parse_config(
        r#"{"providers":[
            {"id":"a","name":"A","type":"onetoken"},
            {"id":"b","name":"B","type":"onetoken"}
        ]}"#,
    )
    .expect("配置应可解析");
    let mut state = AppState::from_config(&config, "test".into());
    state.apply_snapshots(&[
        QuotaSnapshot::success("a"),
        QuotaSnapshot::error("b", "失败"),
    ]);
    state.finish_refresh();
    state.set_notice("提示");
    let providers = config
        .providers
        .clone()
        .into_iter()
        .rev()
        .collect::<Vec<_>>();
    state.set_providers_loading(providers);
    assert_eq!(state.providers().len(), 2);
    assert_eq!(state.cards.len(), 2);
    assert_eq!(state.cards[0].provider_id, "b");
    assert!(state
        .cards
        .iter()
        .all(|card| card.status == CardStatus::Loading));
    assert!(state.last_updated.is_none());
    assert!(state.notice.is_none());
}

#[test]
fn reorder_provider_moves_provider_and_keeps_card_state() {
    let config = parse_config(
        r#"{"providers":[
            {"id":"a","name":"A","type":"onetoken"},
            {"id":"b","name":"B","type":"onetoken"},
            {"id":"c","name":"C","type":"onetoken"}
        ]}"#,
    )
    .expect("配置应可解析");
    let mut state = AppState::from_config(&config, "test".into());
    state.apply_snapshots(&[
        QuotaSnapshot::success("a"),
        QuotaSnapshot::error("b", "失败"),
    ]);
    let moved = state.reorder_provider(2, 0);
    assert!(moved);
    let ids = state
        .providers()
        .iter()
        .map(|provider| provider.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, vec!["c", "a", "b"]);
    let card_ids = state
        .cards
        .iter()
        .map(|card| card.provider_id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(card_ids, vec!["c", "a", "b"]);
    assert_eq!(state.cards[0].status, CardStatus::Loading);
    assert_eq!(state.cards[1].status, CardStatus::Success);
    assert_eq!(state.cards[2].status, CardStatus::Error);
}

#[test]
fn reorder_provider_ignores_out_of_range_source() {
    let mut state = AppState::demo("demo".into());
    assert!(!state.reorder_provider(9, 0));
}

#[test]
fn history_restore_fills_cards_without_network() {
    use crate::history::{FileHistoryStore, HistoryStore};

    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("时间有效")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("tqw-model-{}-{unique}-dir", std::process::id()));
    let store = FileHistoryStore::new(path.clone());
    let today = crate::history::today();
    let past = today - chrono::Duration::days(1);
    let entry = |date, input| DailyUsage {
        date,
        input_tokens: input,
        output_tokens: input / 2,
        total_tokens: input + input / 2,
        cost: Some(0.1),
    };
    let mut first = QuotaSnapshot::success("a");
    first.daily_usage = vec![entry(past, 10)];
    store.merge(&first);

    let config = parse_config(
        r#"{"refreshIntervalMinutes":5,"providers":[{"id":"a","name":"A","type":"custom-json"}]}"#,
    )
    .expect("配置应可解析");
    let mut state = AppState::from_config(&config, "test".into());
    state.restore_history(&store);
    // 历史里只有昨天，今天尚未成功：展示昨日数据，并为今天保留零值占位。
    assert_eq!(state.cards[0].status, CardStatus::Success);
    assert_eq!(state.cards[0].badge, "已回退");
    assert_eq!(state.cards[0].daily_usage.len(), 2);
    assert_eq!(state.cards[0].daily_usage[1].date, today);
    assert_eq!(state.cards[0].daily_usage[1].total_tokens, 0);

    let mut second = QuotaSnapshot::success("a");
    second.daily_usage = vec![entry(past, 10), entry(today, 20)];
    store.merge(&second);
    state.restore_history(&store);
    assert_eq!(state.cards[0].status, CardStatus::Success);
    assert_eq!(state.cards[0].badge, "正常");
    assert_eq!(state.cards[0].daily_usage.len(), 2);
    let _ = std::fs::remove_dir_all(path);
}
