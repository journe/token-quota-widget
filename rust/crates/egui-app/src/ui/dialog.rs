use super::theme::*;
use egui::{Align2, Color32, RichText, Stroke};
use token_quota_core::editor::{EditorState, ProviderTemplate};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorOutcome {
    Save,
    Cancel,
}

pub fn show_editor(ctx: &egui::Context, editor: &mut EditorState) -> Option<EditorOutcome> {
    let before = editor.draft.clone();
    let mut open = true;
    let mut outcome = None;

    egui::Window::new(editor.title())
        .id(egui::Id::new("provider-editor"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(380.0)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(14)
                .inner_margin(egui::Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new("配置模板").size(11.0).color(MUTED));
            ui.horizontal_wrapped(|ui| {
                for template in ProviderTemplate::ALL {
                    let selected = editor.draft.template == template;
                    if ui
                        .selectable_label(selected, RichText::new(template.label()).size(12.0))
                        .clicked()
                    {
                        editor.draft.apply_template(template);
                    }
                }
            });
            ui.add_space(4.0);

            form_field(ui, "名称", &mut editor.draft.name, false);
            form_field(ui, "API Key", &mut editor.draft.api_key, true);

            if editor.draft.template == ProviderTemplate::Custom {
                form_field(ui, "Base URL", &mut editor.draft.base_url, false);
                form_field(ui, "接口路径", &mut editor.draft.endpoint, false);
                form_field(
                    ui,
                    "剩余额度字段路径",
                    &mut editor.draft.remaining_path,
                    false,
                );
            }

            if !editor.draft.is_complete() {
                ui.label(RichText::new("请填写全部必填字段").size(11.0).color(AMBER));
            }
            if let Some(error) = &editor.error {
                ui.label(RichText::new(error).size(11.0).color(RED));
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        editor.draft.is_complete(),
                        egui::Button::new(RichText::new("保存").color(TEXT))
                            .fill(SURFACE)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .corner_radius(8),
                    )
                    .clicked()
                {
                    outcome = Some(EditorOutcome::Save);
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("取消").color(MUTED))
                            .fill(Color32::TRANSPARENT),
                    )
                    .clicked()
                {
                    outcome = Some(EditorOutcome::Cancel);
                }
            });
        });

    if editor.draft != before {
        editor.error = None;
    }
    if outcome.is_none() && !open {
        outcome = Some(EditorOutcome::Cancel);
    }
    outcome
}

pub fn show_delete_confirm(ctx: &egui::Context, provider_name: &str) -> Option<bool> {
    let mut open = true;
    let mut outcome = None;
    egui::Window::new("删除供应商")
        .id(egui::Id::new("delete-provider"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(320.0)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(14)
                .inner_margin(egui::Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.set_width(300.0);
            ui.label(
                RichText::new(format!("确定删除“{provider_name}”吗？"))
                    .size(14.0)
                    .color(TEXT),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("删除后会立即写入配置文件。")
                    .size(11.0)
                    .color(MUTED),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("删除").color(RED))
                            .fill(SURFACE)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .corner_radius(8),
                    )
                    .clicked()
                {
                    outcome = Some(true);
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("取消").color(MUTED))
                            .fill(Color32::TRANSPARENT),
                    )
                    .clicked()
                {
                    outcome = Some(false);
                }
            });
        });

    if outcome.is_none() && !open {
        outcome = Some(false);
    }
    outcome
}

fn form_field(ui: &mut egui::Ui, label: &str, value: &mut String, password: bool) {
    ui.label(RichText::new(label).size(11.0).color(MUTED));
    ui.add(
        egui::TextEdit::singleline(value)
            .password(password)
            .desired_width(f32::INFINITY),
    );
    ui.add_space(3.0);
}
