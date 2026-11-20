use egui::{Color32, FontData, FontDefinitions, FontFamily, RichText, Stroke};
use std::fs;
use token_quota_rust::model::AppState;

mod card;
mod dialog;
mod theme;

pub use dialog::{show_delete_confirm, show_editor, EditorOutcome};
use theme::*;

#[derive(Default)]
pub struct UiAction {
    pub refresh: bool,
    pub open_config_folder: bool,
    pub add_provider: bool,
    pub edit_provider: Option<String>,
    pub delete_provider: Option<String>,
    pub reorder_provider: Option<(usize, usize)>,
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
            ui.add_space(10.0);

            if let Some(notice) = &state.notice {
                ui.label(RichText::new(notice).size(12.0).color(RED));
                ui.add_space(6.0);
            }

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.cards.is_empty() {
                        empty_state(ui, state);
                    } else {
                        card_list(ui, state, &mut action);
                    }
                });

            ui.add_space(6.0);
            footer(ui, state);
        });

    action
}

fn card_list(ui: &mut egui::Ui, state: &AppState, action: &mut UiAction) {
    for (index, card) in state.cards.iter().enumerate() {
        let id = egui::Id::new(("provider-card", &card.provider_id));
        let response = ui
            .dnd_drag_source(id, index, |ui| {
                card::provider_card(ui, card, index, state.cards.len(), action)
            })
            .response;
        if response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if let Some(payload) = response.dnd_hover_payload::<usize>() {
            if *payload != index {
                ui.painter().rect_stroke(
                    response.rect.expand(2.0),
                    18.0,
                    Stroke::new(2.0_f32, GREEN),
                    egui::StrokeKind::Outside,
                );
            }
        }
        if let Some(from) = response.dnd_release_payload::<usize>() {
            let from = *from;
            if from != index {
                action.reorder_provider = Some((from, index));
            }
        }

        if index + 1 < state.cards.len() {
            ui.add_space(10.0);
        }
    }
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
            if ui
                .add_enabled(
                    !state.refreshing,
                    egui::Button::new(RichText::new(refresh_text).color(TEXT).size(13.0))
                        .fill(SURFACE)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(10)
                        .min_size(egui::vec2(64.0, 32.0)),
                )
                .clicked()
            {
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
            if ui
                .add(
                    egui::Button::new(RichText::new("添加").color(MUTED).size(13.0))
                        .fill(Color32::TRANSPARENT)
                        .corner_radius(10)
                        .min_size(egui::vec2(48.0, 32.0)),
                )
                .clicked()
            {
                action.add_provider = true;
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
            ui.label(
                RichText::new("点击“添加”创建 config.json。")
                    .size(12.0)
                    .color(MUTED),
            );
            ui.add_space(4.0);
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
        ui.label(RichText::new("Rust 0.3 · egui").size(10.0).color(MUTED));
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
