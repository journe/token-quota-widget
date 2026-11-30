use super::theme::*;
use super::UiAction;
use egui::{Color32, RichText, Stroke};
use token_quota_core::model::{CardStatus, ProviderCard};

pub fn provider_card(
    ui: &mut egui::Ui,
    card: &ProviderCard,
    index: usize,
    total: usize,
    action: &mut UiAction,
) {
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
                    card_menu(ui, card, index, total, action);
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

fn card_menu(
    ui: &mut egui::Ui,
    card: &ProviderCard,
    index: usize,
    total: usize,
    action: &mut UiAction,
) {
    let menu = ui.menu_button(RichText::new("⋯").size(18.0).color(MUTED), |ui| {
        if ui.button("修改").clicked() {
            action.edit_provider = Some(card.provider_id.clone());
            ui.close_menu();
        }
        if ui
            .add_enabled(index > 0, egui::Button::new("上移"))
            .clicked()
        {
            action.reorder_provider = Some((index, index - 1));
            ui.close_menu();
        }
        if ui
            .add_enabled(index + 1 < total, egui::Button::new("下移"))
            .clicked()
        {
            action.reorder_provider = Some((index, index + 1));
            ui.close_menu();
        }
        if ui.button(RichText::new("删除").color(RED)).clicked() {
            action.delete_provider = Some(card.provider_id.clone());
            ui.close_menu();
        }
    });
    menu.response.on_hover_text("修改或删除供应商");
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
    let usable = (total - 16.0).max(0.0);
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
