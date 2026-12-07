use crate::shell::{AppLocale, Page};
use crate::views::{refresh_queue, run_bus, UiCache};
use eframe::egui;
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
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut QueueUiState,
) {
    ui.heading(Page::Queue.label(locale));
    ui.label(&cache.status_line);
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
        ui.label("Approve, edit, send (dry-run or live), or submit verification answers.");
    });

    if state.composer_open {
        ui.separator();
        new_post_composer(ui, cache, ctx, state);
    }

    let Some(v) = cache.last_queue.clone() else {
        ui.label("No queue snapshot yet.");
        return;
    };
    let Some(items) = v.get("items").and_then(Value::as_array) else {
        ui.label("Queue response had no items.");
        return;
    };
    if items.is_empty() {
        ui.label("Queue is empty. Draft a reply from Feed triage or click '+ New post draft'.");
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("queue_items_scroll")
        .show(ui, |ui| {
            for item in items {
                draw_draft_row(ui, item, cache, ctx, state);
            }
        });
}

fn new_post_composer(
    ui: &mut egui::Ui,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut QueueUiState,
) {
    ui.strong("New Moltbook post draft (no links in v0.1)");
    ui.horizontal(|ui| {
        ui.label("Submolt:");
        ui.add(
            egui::TextEdit::singleline(&mut state.new_submolt)
                .desired_width(140.0)
                .hint_text("e.g. tools"),
        );
        ui.label("Title:");
        ui.add(
            egui::TextEdit::singleline(&mut state.new_title)
                .desired_width(320.0)
                .hint_text("Short, specific title"),
        );
    });
    ui.add(
        egui::TextEdit::multiline(&mut state.new_body)
            .desired_rows(4)
            .desired_width(f32::INFINITY)
            .hint_text("Post body..."),
    );
    ui.horizontal(|ui| {
        ui.label("Rationale:");
        ui.add(
            egui::TextEdit::singleline(&mut state.new_rationale)
                .hint_text("Why post this?"),
        );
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
}

fn draw_draft_row(
    ui: &mut egui::Ui,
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
    let novelty = item.get("novelty").and_then(Value::as_f64).unwrap_or(0.0);

    ui.separator();
    ui.horizontal_wrapped(|ui| {
        let selected = state.selected_id == id;
        if ui.selectable_label(selected, format!("#{id}")).clicked() {
            state.selected_id = id;
        }
        ui.strong(status);
        ui.label(kind);
        if let Some(s) = submolt {
            ui.monospace(format!("m/{s}"));
        }
        if let Some(p) = post_id {
            ui.monospace(format!("reply:{p}"));
        }
        ui.label(format!("novelty:{novelty:.2}"));
    });
    if let Some(t) = title {
        ui.strong(t);
    }

    if state.editing_id == Some(id) {
        ui.add(
            egui::TextEdit::multiline(&mut state.edit_body)
                .desired_rows(4)
                .desired_width(f32::INFINITY),
        );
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
    } else if state.selected_id == id {
        ui.label(body);
    } else {
        ui.label(truncate_chars(body, 120));
    }

    ui.horizontal_wrapped(|ui| {
        if status == "pending" && state.editing_id != Some(id) && ui.button("Edit").clicked() {
            state.editing_id = Some(id);
            state.edit_body = body.to_string();
        }
        if status == "pending" && ui.button("Approve").clicked() {
            run_bus(ctx, Command::QueueApprove { id }, cache);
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
        if let Some(ch) = item
            .get("verification_challenge")
            .and_then(Value::as_str)
        {
            ui.label("Challenge (solve yourself):");
            ui.monospace(ch);
        }
        let ans = state.verify_answers.entry(id).or_default();
        ui.horizontal(|ui| {
            ui.text_edit_singleline(ans);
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
}
