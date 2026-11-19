use egui::{Color32, FontData, FontDefinitions, FontFamily, RichText, Stroke};
use std::fs;
use token_quota_rust::model::{AppState, CardStatus, ProviderCard};

const BG: Color32 = Color32::from_rgb(15, 19, 24);
const SURFACE: Color32 = Color32::from_rgb(24, 32, 41);
const CARD: Color32 = Color32::from_rgb(28, 38, 49);
const BORDER: Color32 = Color32::from_rgb(50, 62, 76);
const TRACK: Color32 = Color32::from_rgb(44, 54, 66);
const TEXT: Color32 = Color32::from_rgb(238, 242, 246);
const MUTED: Color32 = Color32::from_rgb(145, 157, 171);
const GREEN: Color32 = Color32::from_rgb(92, 219, 149);
const AMBER: Color32 = Color32::from_rgb(255, 196, 92);
const RED: Color32 = Color32::from_rgb(255, 122, 122);

#[derive(Default)]
pub struct UiAction {
    pub refresh: bool,
    pub open_config_folder: bool,
}

pub fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\Deng.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simkai.ttf",
    ];

    let mut fonts = FontDefinitions::default();
    for path in candidates {
        if let Ok(bytes) = fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), FontData::from_owned(bytes).into());
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, "cjk".to_owned());
            }
            ctx.set_fonts(fonts);
            break;
        }
    }
}

pub fn show_quota_panel(ctx: &egui::Context, state: &AppState) -> UiAction {
    let mut action = UiAction::default();
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    ctx.set_style(style);

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(BG)
                .inner_margin(egui::Margin::same(18)),
        )
        .show(ctx, |ui| {
            header(ui, state, &mut action);
            ui.add_space(14.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.cards.is_empty() {
                        empty_state(ui, state);
                    } else {
                        for card in &state.cards {
                            provider_card(ui, card);
                            ui.add_space(10.0);
                        }
                    }
                });

            ui.add_space(6.0);
            footer(ui, state);
        });

    action
}

fn header(ui: &mut egui::Ui, state: &AppState, action: &mut UiAction) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Token 额度面板")
                    .size(23.0)
                    .strong()
                    .color(TEXT),
            );
            ui.label(
                RichText::new(state.last_updated_text())
                    .size(12.0)
                    .color(MUTED),
            );
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let refresh_text = if state.refreshing {
                "刷新中…"
            } else {
                "刷新"
            };
            let refresh = ui.add_enabled(
                !state.refreshing,
                egui::Button::new(RichText::new(refresh_text).color(TEXT).size(13.0))
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(10)
                    .min_size(egui::vec2(64.0, 32.0)),
            );
            if refresh.clicked() {
                action.refresh = true;
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("目录").color(MUTED).size(13.0))
                        .fill(Color32::TRANSPARENT)
                        .corner_radius(10)
                        .min_size(egui::vec2(48.0, 32.0)),
                )
                .clicked()
            {
                action.open_config_folder = true;
            }
        });
    });

    if state.using_demo_data {
        ui.add_space(4.0);
        ui.label(
            RichText::new("演示数据 · 用于比较 Rust/egui 的体积和视觉密度")
                .size(11.0)
                .color(AMBER),
        );
    }
}

fn provider_card(ui: &mut egui::Ui, card: &ProviderCard) {
    let (status_color, badge_bg) = match card.status {
        CardStatus::Success => (GREEN, Color32::from_rgba_premultiplied(92, 219, 149, 32)),
        CardStatus::Loading => (AMBER, Color32::from_rgba_premultiplied(255, 196, 92, 32)),
        CardStatus::Error => (RED, Color32::from_rgba_premultiplied(255, 122, 122, 32)),
    };

    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(16)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                status_dot(ui, status_color);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&card.name).size(16.0).strong().color(TEXT));
                    ui.label(RichText::new(&card.subtitle).size(11.0).color(MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    badge(ui, &card.badge, status_color, badge_bg);
                });
            });

            ui.add_space(10.0);
            ui.label(RichText::new(&card.amount).size(26.0).strong().color(
                if card.status == CardStatus::Error {
                    RED
                } else {
                    TEXT
                },
            ));
            ui.label(RichText::new(&card.updated).size(11.0).color(MUTED));

            if let Some(percent) = card.remaining_percent {
                ui.add_space(10.0);
                progress_line(ui, status_color, percent);
            }
            if !card.quota_window_rows.is_empty() {
                ui.add_space(10.0);
                quota_table(ui, card);
            }
            if !card.usage_rows.is_empty() {
                ui.add_space(8.0);
                usage_table(ui, card);
            }
        });
}

fn status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(9)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(fg));
        });
}

fn progress_line(ui: &mut egui::Ui, color: Color32, percent: f32) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 2.0, TRACK);
    let filled = egui::Rect::from_min_size(
        rect.min,
        egui::vec2(rect.width() * percent.clamp(0.0, 1.0), rect.height()),
    );
    ui.painter().rect_filled(filled, 2.0, color);
}

fn quota_table(ui: &mut egui::Ui, card: &ProviderCard) {
    let widths = column_widths(ui.available_width(), [0.44, 0.24, 0.32]);
    table_row(ui, widths, ["额度周期", "已用", "重置时间"], MUTED);
    for row in &card.quota_window_rows {
        table_row(ui, widths, [&row.label, &row.used, &row.resets_at], TEXT);
    }
}

fn usage_table(ui: &mut egui::Ui, card: &ProviderCard) {
    let widths = column_widths(ui.available_width(), [0.4, 0.3, 0.3]);
    table_row(ui, widths, ["指标", "今日", "累计"], MUTED);
    for row in &card.usage_rows {
        table_row(ui, widths, [&row.label, &row.today, &row.total], TEXT);
    }
}

fn column_widths(total: f32, ratios: [f32; 3]) -> [f32; 3] {
    let spacing = 16.0;
    let usable = (total - spacing).max(0.0);
    [usable * ratios[0], usable * ratios[1], usable * ratios[2]]
}

fn table_row(ui: &mut egui::Ui, widths: [f32; 3], cells: [&str; 3], color: Color32) {
    ui.horizontal(|ui| {
        cell(ui, widths[0], cells[0], color, false);
        cell(ui, widths[1], cells[1], color, true);
        cell(ui, widths[2], cells[2], color, true);
    });
}

fn cell(ui: &mut egui::Ui, width: f32, text: &str, color: Color32, right: bool) {
    let layout = if right {
        egui::Layout::right_to_left(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    ui.allocate_ui_with_layout(egui::vec2(width, 15.0), layout, |ui| {
        ui.label(RichText::new(text).size(11.0).color(color));
    });
}

fn empty_state(ui: &mut egui::Ui, state: &AppState) {
    egui::Frame::new()
        .fill(SURFACE)
        .corner_radius(14)
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let title = if state.config_error.is_some() {
                "配置读取失败"
            } else {
                "还没有供应商配置"
            };
            ui.label(RichText::new(title).size(16.0).strong().color(TEXT));
            ui.add_space(6.0);
            if let Some(message) = &state.config_error {
                ui.label(RichText::new(message).size(12.0).color(RED));
                ui.add_space(4.0);
            }
            ui.label(RichText::new("配置文件路径").size(11.0).color(MUTED));
            ui.label(
                RichText::new(short_path(&state.config_path))
                    .size(11.0)
                    .color(TEXT),
            );
        });
}

fn footer(ui: &mut egui::Ui, state: &AppState) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Rust 0.2 · egui").size(10.0).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(short_path(&state.config_path))
                    .size(10.0)
                    .color(MUTED),
            );
        });
    });
}

fn short_path(path: &str) -> String {
    if path.chars().count() <= 46 {
        path.to_string()
    } else {
        let tail = path.chars().rev().take(42).collect::<String>();
        format!("…{}", tail.chars().rev().collect::<String>())
    }
}
