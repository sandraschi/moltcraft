use crate::shell::{draft_status_color, pill_badge, AppLocale, Page};
use crate::views::{refresh_queue, run_bus, UiCache};
use craft_biz_ui::skins::{skin_card, SkinPalette};
use eframe::egui::{self, Color32, RichText};
use moltcraft_core::triage::truncate_chars;
use moltcraft_core::{Command, Ctx};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct QueueUiState {
    pub selected_id: i64,
    pub verify_answers: BTreeMap<i64, String>,
    pub editing_id: Option<i64>,
    pub edit_body: String,
    pub composer_open: bool,
    pub new_submolt: String,
    pub new_title: String,
    pub new_body: String,
    pub new_rationale: String,
}

fn refresh_queue_cache(ctx: &Ctx, cache: &mut UiCache) {
    cache.last_queue = Some(refresh_queue(ctx));
}

pub fn queue_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut QueueUiState,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(Page::Queue.label(locale))
                .size(22.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.add_space(6.0);
        pill_badge(ui, "HUMAN-GATED", palette.accent_a, palette);
    });
    ui.label(
        RichText::new(
            "Approve, edit, send (dry-run or live), or submit human verification answers.",
        )
        .size(12.5)
        .color(palette.text_secondary),
    );
    ui.add_space(8.0);

    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Refresh queue").clicked() {
                refresh_queue_cache(ctx, cache);
            }
            let toggle_label = if state.composer_open {
                "Hide new post composer"
            } else {
                "+ New post draft"
            };
            if ui.button(toggle_label).clicked() {
                state.composer_open = !state.composer_open;
            }
            if !cache.status_line.is_empty() {
                ui.separator();
                ui.label(
                    RichText::new(&cache.status_line)
                        .size(12.0)
                        .color(palette.text_secondary),
                );
            }
        });
    });

    if state.composer_open {
        ui.add_space(8.0);
        new_post_composer(ui, palette, cache, ctx, state);
    }

    ui.add_space(8.0);

    let Some(v) = cache.last_queue.clone() else {
        skin_card(ui, palette, |ui| {
            ui.label("No queue snapshot yet. Click Refresh queue.");
        });
        return;
    };
    let Some(items) = v.get("items").and_then(Value::as_array) else {
        skin_card(ui, palette, |ui| {
            ui.label("Queue response had no items.");
        });
        return;
    };
    if items.is_empty() {
        skin_card(ui, palette, |ui| {
            ui.label("Queue is empty. Draft a reply from Feed triage or click '+ New post draft'.");
        });
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("queue_items_scroll")
        .show(ui, |ui| {
            for item in items {
                draw_draft_card(ui, palette, item, cache, ctx, state);
                ui.add_space(8.0);
            }
        });
}

fn new_post_composer(
    ui: &mut egui::Ui,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut QueueUiState,
) {
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new("New Moltbook post draft (no links in v0.1)")
                .size(14.5)
                .strong()
                .color(palette.text_primary),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let sub_lbl = ui.label("Submolt:");
            ui.add(
                egui::TextEdit::singleline(&mut state.new_submolt)
                    .desired_width(140.0)
                    .hint_text("e.g. tools"),
            )
            .labelled_by(sub_lbl.id);
            let title_lbl = ui.label("Title:");
            ui.add(
                egui::TextEdit::singleline(&mut state.new_title)
                    .desired_width(320.0)
                    .hint_text("Short, specific title"),
            )
            .labelled_by(title_lbl.id);
        });
        ui.add_space(4.0);
        let body_lbl = ui.label("Body:");
        ui.add(
            egui::TextEdit::multiline(&mut state.new_body)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text("Post body..."),
        )
        .labelled_by(body_lbl.id);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let rat_lbl = ui.label("Rationale:");
            ui.add(
                egui::TextEdit::singleline(&mut state.new_rationale).hint_text("Why post this?"),
            )
            .labelled_by(rat_lbl.id);
            let ready = !state.new_submolt.trim().is_empty()
                && !state.new_title.trim().is_empty()
                && !state.new_body.trim().is_empty();
            if ui
                .add_enabled(ready, egui::Button::new("Add to queue"))
                .clicked()
            {
                let v = moltcraft_core::dispatch(
                    ctx,
                    Command::QueueAdd {
                        kind: "post".into(),
                        post_id: None,
                        submolt: Some(state.new_submolt.trim().to_string()),
                        title: Some(state.new_title.trim().to_string()),
                        body: state.new_body.trim().to_string(),
                        rationale: state.new_rationale.trim().to_string(),
                        refs: vec![],
                    },
                );
                if v["ok"].as_bool() == Some(true) {
                    state.new_title.clear();
                    state.new_body.clear();
                    state.new_rationale.clear();
                    state.composer_open = false;
                    refresh_queue_cache(ctx, cache);
                    cache.status_line = format!(
                        "Queued post draft #{} (novelty {:.2}).",
                        v["id"].as_i64().unwrap_or(0),
                        v["novelty"].as_f64().unwrap_or(0.0)
                    );
                } else {
                    cache.status_line = format!(
                        "Draft blocked: {}",
                        v["error"].as_str().unwrap_or("unknown")
                    );
                }
            }
        });
    });
}

fn draw_draft_card(
    ui: &mut egui::Ui,
    palette: &SkinPalette,
    item: &Value,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut QueueUiState,
) {
    let id = item.get("id").and_then(Value::as_i64).unwrap_or(0);
    let status = item.get("status").and_then(Value::as_str).unwrap_or("-");
    let kind = item.get("kind").and_then(Value::as_str).unwrap_or("-");
    let body = item.get("body").and_then(Value::as_str).unwrap_or("");
    let title = item.get("title").and_then(Value::as_str);
    let submolt = item.get("submolt").and_then(Value::as_str);
    let post_id = item.get("post_id").and_then(Value::as_str);
    let rationale = item.get("rationale").and_then(Value::as_str).unwrap_or("");
    let novelty = item.get("novelty").and_then(Value::as_f64).unwrap_or(0.0);

    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let selected = state.selected_id == id;
            if ui.selectable_label(selected, format!("#{id}")).clicked() {
                state.selected_id = id;
            }
            pill_badge(ui, status, draft_status_color(status, palette), palette);
            pill_badge(ui, kind, palette.accent_b, palette);
            if let Some(s) = submolt {
                ui.label(
                    RichText::new(format!("m/{s}"))
                        .monospace()
                        .size(12.0)
                        .color(palette.text_secondary),
                );
            }
            if let Some(p) = post_id {
                ui.label(
                    RichText::new(format!("reply:{p}"))
                        .monospace()
                        .size(12.0)
                        .color(palette.text_secondary),
                );
            }
            let nov_col = if novelty >= 0.7 {
                palette.accent_ok
            } else {
                palette.accent_warn
            };
            pill_badge(ui, &format!("novelty {novelty:.2}"), nov_col, palette);
        });

        if let Some(t) = title {
            ui.add_space(4.0);
            ui.label(
                RichText::new(t)
                    .size(15.0)
                    .strong()
                    .color(palette.text_primary),
            );
        }

        ui.add_space(4.0);
        if state.editing_id == Some(id) {
            let lbl = ui.label("Edit draft body:");
            ui.add(
                egui::TextEdit::multiline(&mut state.edit_body)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(lbl.id);
            ui.horizontal(|ui| {
                if ui.button("Save edit").clicked() {
                    run_bus(
                        ctx,
                        Command::QueueEdit {
                            id,
                            body: state.edit_body.trim().to_string(),
                        },
                        cache,
                    );
                    state.editing_id = None;
                    refresh_queue_cache(ctx, cache);
                }
                if ui.button("Cancel").clicked() {
                    state.editing_id = None;
                }
            });
        } else if state.selected_id == id || matches!(status, "pending" | "approved") {
            // What can be approved or sent is always shown in full.
            ui.label(RichText::new(body).size(13.0).color(palette.text_primary));
        } else {
            ui.label(
                RichText::new(truncate_chars(body, 160))
                    .size(13.0)
                    .color(palette.text_primary),
            );
        }

        if !rationale.is_empty() {
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!("Rationale: {rationale}"))
                    .size(11.5)
                    .color(palette.text_secondary),
            );
        }

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if status == "pending" && state.editing_id != Some(id) && ui.button("Edit").clicked() {
                state.editing_id = Some(id);
                state.edit_body = body.to_string();
            }
            if status == "pending" && ui.button("Approve").clicked() {
                run_bus(
                    ctx,
                    Command::QueueApprove {
                        id,
                        body: Some(body.to_string()),
                    },
                    cache,
                );
                refresh_queue_cache(ctx, cache);
            }
            if (status == "pending" || status == "approved") && ui.button("Reject").clicked() {
                run_bus(ctx, Command::QueueReject { id }, cache);
                refresh_queue_cache(ctx, cache);
            }
            if status == "approved" && ui.button("Send").clicked() {
                run_bus(ctx, Command::Send { id }, cache);
                refresh_queue_cache(ctx, cache);
            }
        });

        if status == "pending_verification" {
            ui.add_space(6.0);
            ui.separator();
            if let Some(ch) = item.get("verification_challenge").and_then(Value::as_str) {
                ui.label(
                    RichText::new("Human verification challenge (solve yourself):")
                        .strong()
                        .color(palette.accent_warn),
                );
                ui.monospace(ch);
            }
            let ans = state.verify_answers.entry(id).or_default();
            ui.horizontal(|ui| {
                let lbl = ui.label("Answer:");
                ui.add(egui::TextEdit::singleline(ans).hint_text("e.g. 42.00"))
                    .labelled_by(lbl.id);
                if ui.button("Verify").clicked() {
                    let submitted = ans.clone();
                    run_bus(
                        ctx,
                        Command::Verify {
                            id,
                            answer: submitted,
                        },
                        cache,
                    );
                    refresh_queue_cache(ctx, cache);
                }
            });
        }
        let _ = Color32::TRANSPARENT;
    });
}
