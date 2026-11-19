use super::model::{display_zone, QuotaLoadState, QuotaSnapshot, QuotaWindow};
use chrono::{DateTime, Utc};

const MINUTES_PER_HOUR: i64 = 60;
const MINUTES_PER_DAY: i64 = 24 * MINUTES_PER_HOUR;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotaWindowDisplayRow {
    pub label: String,
    pub used: String,
    pub resets_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageDisplayRow {
    pub label: String,
    pub today: String,
    pub total: String,
}

pub fn amount(snapshot: &QuotaSnapshot) -> String {
    match &snapshot.state {
        QuotaLoadState::Loading => "加载中…".to_string(),
        QuotaLoadState::Error(message) => message.clone(),
        QuotaLoadState::Success => success_amount(snapshot),
    }
}

pub fn updated_at(snapshot: &QuotaSnapshot) -> String {
    match snapshot.updated_at {
        Some(instant) => time(instant),
        None => "未更新".to_string(),
    }
}

pub fn time(instant: DateTime<Utc>) -> String {
    instant
        .with_timezone(&display_zone())
        .format("%H:%M")
        .to_string()
}

pub fn usage_rows(snapshot: &QuotaSnapshot) -> Vec<UsageDisplayRow> {
    let (Some(today), Some(total)) = (&snapshot.today_usage, &snapshot.total_usage) else {
        return Vec::new();
    };
    let symbol = currency_symbol(snapshot.currency.as_deref());
    vec![
        UsageDisplayRow {
            label: "实际消费".to_string(),
            today: money(today.actual_cost, symbol),
            total: money(total.actual_cost, symbol),
        },
        UsageDisplayRow {
            label: "输入 Tokens".to_string(),
            today: token_count(today.input_tokens),
            total: token_count(total.input_tokens),
        },
        UsageDisplayRow {
            label: "输出 Tokens".to_string(),
            today: token_count(today.output_tokens),
            total: token_count(total.output_tokens),
        },
        UsageDisplayRow {
            label: "请求数".to_string(),
            today: count(today.requests),
            total: count(total.requests),
        },
        UsageDisplayRow {
            label: "总 Tokens".to_string(),
            today: token_count(today.total_tokens),
            total: token_count(total.total_tokens),
        },
    ]
}

pub fn remaining_percentage(window: &QuotaWindow) -> String {
    let Some(used) = window.used_percentage else {
        return "-".to_string();
    };
    let remaining = 100.0 - used.clamp(0.0, 100.0);
    format_percentage(remaining)
}

pub fn reset_countdown(resets_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> String {
    let Some(resets_at) = resets_at else {
        return "-".to_string();
    };
    let minutes = (resets_at - now).num_minutes();
    if minutes <= 0 {
        return "即将重置".to_string();
    }
    let days = minutes / MINUTES_PER_DAY;
    let hours = minutes % MINUTES_PER_DAY / MINUTES_PER_HOUR;
    let remaining_minutes = minutes % MINUTES_PER_HOUR;
    if days > 0 {
        format!("{days} 天 {hours} 小时后")
    } else if hours > 0 {
        format!("{hours} 小时 {remaining_minutes} 分钟后")
    } else {
        format!("{remaining_minutes} 分钟后")
    }
}

pub fn quota_window_rows(snapshot: &QuotaSnapshot) -> Vec<QuotaWindowDisplayRow> {
    snapshot
        .quota_windows
        .iter()
        .map(|window| QuotaWindowDisplayRow {
            label: window.label.clone(),
            used: window
                .used_percentage
                .map(|value| format!("{}%", trim_number(value)))
                .unwrap_or_else(|| "-".to_string()),
            resets_at: window
                .resets_at
                .map(|instant| {
                    instant
                        .with_timezone(&display_zone())
                        .format("%-m月%-d日 %H:%M")
                        .to_string()
                })
                .unwrap_or_else(|| "-".to_string()),
        })
        .collect()
}

pub fn success_amount(snapshot: &QuotaSnapshot) -> String {
    let Some(remaining) = snapshot.remaining_amount else {
        return used_tokens(snapshot);
    };
    let symbol = currency_symbol(snapshot.currency.as_deref());
    let remaining_text = format_amount(symbol, remaining);
    match snapshot.total_amount {
        Some(total) => format!("{remaining_text} / {}", format_amount(symbol, total)),
        None => remaining_text,
    }
}

fn used_tokens(snapshot: &QuotaSnapshot) -> String {
    match snapshot.used_amount {
        Some(value) => format!("已用 {} Tokens", token_count(Some(value as i64))),
        None => "暂无额度数据".to_string(),
    }
}

pub fn format_amount(symbol: &str, amount: f64) -> String {
    format!("{symbol}{}", group_thousands(&format!("{amount:.2}")))
}

fn group_thousands(text: &str) -> String {
    let (sign, body) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    };
    let (integer, fraction) = body.split_once('.').unwrap_or((body, ""));
    let mut grouped = String::new();
    for (index, ch) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    if fraction.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{fraction}")
    }
}

fn money(value: Option<f64>, symbol: &str) -> String {
    value
        .map(|amount| format_amount(symbol, amount))
        .unwrap_or_else(|| "-".to_string())
}

pub fn token_count(value: Option<i64>) -> String {
    let Some(amount) = value else {
        return "-".to_string();
    };
    let absolute = amount.abs();
    if absolute < 1_000 {
        amount.to_string()
    } else if absolute < 1_000_000 {
        compact_token_count(amount, 1_000.0, "K")
    } else if absolute < 1_000_000_000 {
        compact_token_count(amount, 1_000_000.0, "M")
    } else {
        compact_token_count(amount, 1_000_000_000.0, "B")
    }
}

fn compact_token_count(value: i64, divisor: f64, unit: &str) -> String {
    let text = format!("{:.1}", value as f64 / divisor);
    format!("{}{unit}", text.strip_suffix(".0").unwrap_or(&text))
}

fn count(value: Option<i64>) -> String {
    value
        .map(|amount| group_thousands(&amount.to_string()))
        .unwrap_or_else(|| "-".to_string())
}

fn format_percentage(value: f64) -> String {
    format!("{}%", trim_number(value))
}

fn trim_number(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn currency_symbol(currency: Option<&str>) -> &'static str {
    match currency.map(str::to_ascii_uppercase).as_deref() {
        Some("USD") => "$",
        Some("CNY") | Some("RMB") => "¥",
        Some("EUR") => "€",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{QuotaWindow, UsageStatistics};
    use chrono::{Duration, TimeZone};

    fn snapshot() -> QuotaSnapshot {
        QuotaSnapshot {
            provider_id: "one".into(),
            state: QuotaLoadState::Success,
            remaining_amount: Some(1234.5),
            used_amount: Some(765.5),
            total_amount: Some(2000.0),
            currency: Some("CNY".into()),
            ..QuotaSnapshot::loading("one")
        }
    }

    #[test]
    fn renders_loading_error_and_money_amounts() {
        let mut loading = QuotaSnapshot::loading("one");
        assert_eq!(amount(&loading), "加载中…");
        loading.state = QuotaLoadState::Error("认证失败，请检查 API Key".into());
        assert_eq!(amount(&loading), "认证失败，请检查 API Key");
        assert_eq!(amount(&snapshot()), "¥1,234.50 / ¥2,000.00");
    }

    #[test]
    fn falls_back_to_used_tokens_without_remaining_amount() {
        let snapshot = QuotaSnapshot {
            state: QuotaLoadState::Success,
            used_amount: Some(1_280_000.0),
            ..QuotaSnapshot::loading("cpa")
        };
        assert_eq!(amount(&snapshot), "已用 1.3M Tokens");
        let empty = QuotaSnapshot {
            state: QuotaLoadState::Success,
            ..QuotaSnapshot::loading("cpa")
        };
        assert_eq!(amount(&empty), "暂无额度数据");
    }

    #[test]
    fn formats_usage_rows_only_when_both_periods_exist() {
        let mut value = snapshot();
        assert!(usage_rows(&value).is_empty());
        value.today_usage = Some(UsageStatistics {
            actual_cost: Some(1.5),
            input_tokens: Some(860),
            requests: Some(12),
            total_tokens: Some(1_280),
            ..UsageStatistics::default()
        });
        value.total_usage = Some(UsageStatistics {
            actual_cost: Some(20.0),
            input_tokens: Some(1_280_000),
            requests: Some(4_800),
            total_tokens: Some(2_000_000),
            ..UsageStatistics::default()
        });
        let rows = usage_rows(&value);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].today, "¥1.50");
        assert_eq!(rows[1].today, "860");
        assert_eq!(rows[1].total, "1.3M");
        assert_eq!(rows[3].total, "4,800");
    }

    #[test]
    fn renders_remaining_percentage_and_reset_countdown() {
        let window = QuotaWindow {
            label: "周限额".into(),
            used_percentage: Some(12.5),
            resets_at: None,
            used_amount: None,
            total_amount: None,
            details: Vec::new(),
        };
        assert_eq!(remaining_percentage(&window), "87.5%");
        let now = Utc.with_ymd_and_hms(2026, 11, 20, 8, 0, 0).unwrap();
        assert_eq!(
            reset_countdown(Some(now + Duration::minutes(90)), now),
            "1 小时 30 分钟后"
        );
        assert_eq!(reset_countdown(None, now), "-");
        assert_eq!(reset_countdown(Some(now), now), "即将重置");
    }

    #[test]
    fn renders_quota_window_rows_in_shanghai_time() {
        let resets_at = Utc.with_ymd_and_hms(2026, 11, 25, 15, 59, 0).unwrap();
        let snapshot = QuotaSnapshot {
            quota_windows: vec![QuotaWindow {
                label: "5 小时限额".into(),
                used_percentage: Some(30.0),
                resets_at: Some(resets_at),
                used_amount: None,
                total_amount: None,
                details: Vec::new(),
            }],
            ..QuotaSnapshot::loading("zai")
        };
        let rows = quota_window_rows(&snapshot);
        assert_eq!(rows[0].used, "30%");
        assert_eq!(rows[0].resets_at, "11月25日 23:59");
    }

    #[test]
    fn compacts_token_counts_like_kotlin() {
        assert_eq!(token_count(Some(999)), "999");
        assert_eq!(token_count(Some(1_000)), "1K");
        assert_eq!(token_count(Some(1_280)), "1.3K");
        assert_eq!(token_count(Some(1_000_000)), "1M");
        assert_eq!(token_count(None), "-");
    }

    #[test]
    fn updated_at_is_rendered_in_shanghai_time() {
        let snapshot = QuotaSnapshot {
            updated_at: Some(Utc.with_ymd_and_hms(2026, 11, 20, 6, 5, 0).unwrap()),
            ..QuotaSnapshot::loading("one")
        };
        assert_eq!(updated_at(&snapshot), "14:05");
    }
}
