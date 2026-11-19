use egui::{Color32, FontData, FontDefinitions, FontFamily, RichText, Stroke};
use std::fs;
use token_quota_rust::model::{AppState, CardStatus, ProviderCard};

const BG: Color32 = Color32::from_rgb(15, 19, 24);
const SURFACE: Color32 = Color32::from_rgb(24, 32, 41);
const CARD: Color32 = Color32::from_rgb(28, 38, 49);
const BORDER: Color32 = Color32::from_rgb(50, 62, 76);
const TEXT: Color32 = Color32::from_rgb(238, 242, 246);
const MUTED: Color32 = Color32::from_rgb(145, 157, 171);
const GREEN: Color32 = Color32::from_rgb(92, 219, 149);
const AMBER: Color32 = Color32::from_rgb(255, 196, 92);
const RED: Color32 = Color32::from_rgb(255, 122, 122);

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

pub fn show_quota_panel(ctx: &egui::Context, state: &AppState) -> bool {
    let mut refresh = false;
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
            header(ui, state, &mut refresh);
            ui.add_space(14.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.cards.is_empty() {
                        empty_state(ui, &state.config_path);
                    } else {
                        for card in &state.cards {
                            provider_card(ui, card, state.refreshing);
                            ui.add_space(10.0);
                        }
                    }
                });

            ui.add_space(6.0);
            footer(ui, state);
        });

    refresh
}

fn header(ui: &mut egui::Ui, state: &AppState, refresh: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Token 额度面板")
                    .size(23.0)
                    .strong()
                    .color(TEXT),
            );
            ui.label(RichText::new(update_line(state)).size(12.0).color(MUTED));
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let refresh_text = if state.refreshing {
                "刷新中…"
            } else {
                "刷新"
            };
            if ui
                .add(
                    egui::Button::new(RichText::new(refresh_text).color(TEXT).size(13.0))
                        .fill(SURFACE)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(10)
                        .min_size(egui::vec2(62.0, 32.0)),
                )
                .clicked()
            {
                *refresh = true;
            }
            ui.add(
                egui::Button::new(RichText::new("配置").color(MUTED).size(13.0))
                    .fill(Color32::TRANSPARENT)
                    .corner_radius(10)
                    .min_size(egui::vec2(48.0, 32.0)),
            );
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

fn update_line(state: &AppState) -> String {
    if state.refreshing {
        return "正在刷新额度…".to_string();
    }
    match state.updated_ago {
        Some(duration) if duration.as_secs() == 0 => "刚刚更新".to_string(),
        Some(duration) => format!("{} 秒前更新", duration.as_secs()),
        None => "尚未刷新".to_string(),
    }
}

fn provider_card(ui: &mut egui::Ui, card: &ProviderCard, refreshing: bool) {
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

            ui.add_space(12.0);
            ui.label(
                RichText::new(if refreshing {
                    "正在刷新…"
                } else {
                    &card.amount
                })
                .size(28.0)
                .strong()
                .color(if card.status == CardStatus::Error {
                    RED
                } else {
                    TEXT
                }),
            );
            ui.add_space(2.0);
            ui.label(RichText::new(&card.detail).size(12.0).color(MUTED));

            if card.status == CardStatus::Success {
                ui.add_space(12.0);
                progress_line(ui, status_color);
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

fn progress_line(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 2.0, Color32::from_rgb(44, 54, 66));
    let filled =
        egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * 0.72, rect.height()));
    ui.painter().rect_filled(filled, 2.0, color);
}

fn empty_state(ui: &mut egui::Ui, config_path: &str) {
    egui::Frame::new()
        .fill(SURFACE)
        .corner_radius(14)
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("还没有供应商配置")
                    .size(16.0)
                    .strong()
                    .color(TEXT),
            );
            ui.add_space(6.0);
            ui.label(RichText::new("配置文件路径").size(11.0).color(MUTED));
            ui.label(
                RichText::new(short_path(config_path))
                    .size(11.0)
                    .color(TEXT),
            );
        });
}

fn footer(ui: &mut egui::Ui, state: &AppState) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Rust 0.1 · egui 原型")
                .size(10.0)
                .color(MUTED),
        );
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
