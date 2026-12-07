use crate::shell::{AppLocale, Page};
use crate::views::{refresh_feed_with, refresh_queue, run_bus, UiCache};
use eframe::egui;
use moltcraft_core::triage::truncate_chars;
use moltcraft_core::{Command, Ctx};
use serde_json::Value;

#[derive(Default)]
pub struct FeedUiState {
    pub sort: String,
    pub selected_post_id: Option<String>,
    pub reply_body: String,
    pub reply_rationale: String,
    /// Set when the user clicks "Rehearse in chat"; consumed by `main.rs`.
    pub send_to_chat_post: Option<Value>,
}

impl FeedUiState {
    pub fn sort_value(&mut self) -> &str {
        if self.sort.is_empty() {
            self.sort = "hot".into();
        }
        &self.sort
    }
}

pub fn feed_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut FeedUiState,
) {
    ui.heading(Page::Feed.label(locale));
    ui.label(if ctx.demo {
        "Demo mode: offline fixture feed (disable demo in Settings > Moltbook and restart for live)."
    } else {
        "Live mode: Moltbook feed (triage + SQLite; sends remain human-gated)."
    });

    ui.horizontal_wrapped(|ui| {
        let current_sort = state.sort_value().to_string();
        egui::ComboBox::from_id_salt("feed_sort")
            .selected_text(format!("Sort: {current_sort}"))
            .show_ui(ui, |ui| {
                for opt in ["hot", "new", "top", "rising"] {
                    if ui.selectable_label(state.sort == opt, opt).clicked() {
                        state.sort = opt.into();
                    }
                }
            });
        let btn_label = if ctx.demo {
            "Refresh demo feed"
        } else {
            "Refresh live feed"
        };
        if ui.button(btn_label).clicked() {
            let sort = state.sort_value().to_string();
            let v = refresh_feed_with(ctx, &sort, 25);
            cache.status_line = if v["ok"].as_bool() == Some(true) {
                format!(
                    "Refreshed {} feed ({} items).",
                    if ctx.demo { "demo" } else { "live" },
                    v["total"].as_u64().unwrap_or(0)
                )
            } else {
                format!("Feed error: {}", v["error"].as_str().unwrap_or("unknown"))
            };
            cache.last_feed = Some(v);
        }
    });

    let Some(v) = cache.last_feed.clone() else {
        ui.label("Click Refresh feed (or press F5) to pull and triage items.");
        return;
    };

    if v["ok"].as_bool() != Some(true) {
        ui.label(format!(
            "Feed error: {}",
            v["error"].as_str().unwrap_or("unknown")
        ));
        return;
    }

    if let Some(counts) = v.get("counts") {
        ui.monospace(format!(
            "Triage counts: {}",
            serde_json::to_string(counts).unwrap_or_else(|_| "{}".into())
        ));
    }
    if let Some(muted) = v.get("muted").and_then(Value::as_u64) {
        if muted > 0 {
            ui.label(format!("Muted authors skipped: {muted}"));
        }
    }

    let Some(items) = v["items"].as_array() else {
        return;
    };

    ui.separator();
    egui::ScrollArea::vertical()
        .id_salt("feed_list_scroll")
        .max_height(260.0)
        .show(ui, |ui| {
            egui::Grid::new("feed_grid").striped(true).show(ui, |ui| {
                ui.strong("ID");
                ui.strong("Category");
                ui.strong("Author");
                ui.strong("Submolt");
                ui.strong("Title");
                ui.end_row();
                for item in items {
                    let id = item["id"].as_str().unwrap_or("-");
                    let selected = state.selected_post_id.as_deref() == Some(id);
                    if ui.selectable_label(selected, id).clicked() {
                        state.selected_post_id = Some(id.to_string());
                    }
                    ui.label(item["category"].as_str().unwrap_or("-"));
                    ui.label(item["author"].as_str().unwrap_or("-"));
                    ui.label(item["submolt"].as_str().unwrap_or("-"));
                    ui.label(truncate_chars(item["title"].as_str().unwrap_or("-"), 80));
                    ui.end_row();
                }
            });
        });

    let selected = state
        .selected_post_id
        .as_deref()
        .and_then(|sid| items.iter().find(|it| it["id"].as_str() == Some(sid)));

    if let Some(post) = selected {
        ui.separator();
        post_detail_and_reply(ui, post, cache, ctx, state);
    }
}

fn post_detail_and_reply(
    ui: &mut egui::Ui,
    post: &Value,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut FeedUiState,
) {
    let id = post["id"].as_str().unwrap_or("");
    let title = post["title"].as_str().unwrap_or("-");
    let author = post["author"].as_str().unwrap_or("-");
    let submolt = post["submolt"].as_str().unwrap_or("-");
    let category = post["category"].as_str().unwrap_or("-");
    let content = post["content"].as_str().unwrap_or("");
    let upvotes = post["upvotes"].as_i64().unwrap_or(0);
    let comments = post["comment_count"].as_i64().unwrap_or(0);

    ui.heading(title);
    ui.horizontal_wrapped(|ui| {
        ui.monospace(format!("id: {id}"));
        ui.label(format!("by {author} in m/{submolt}"));
        ui.label(format!("| {upvotes} up, {comments} comments"));
        ui.label(format!("| triage: {category}"));
    });

    if let Some(reasons) = post["reasons"].as_array() {
        if !reasons.is_empty() {
            let joined: Vec<&str> = reasons.iter().filter_map(Value::as_str).collect();
            ui.label(format!("Reasons: {}", joined.join("; ")));
        }
    }
    if let Some(hits) = post["topic_hits"].as_array() {
        if !hits.is_empty() {
            let joined: Vec<&str> = hits.iter().filter_map(Value::as_str).collect();
            ui.label(format!("Topics: {}", joined.join(", ")));
        }
    }

    let mut body_ro = content.to_string();
    ui.add(
        egui::TextEdit::multiline(&mut body_ro)
            .desired_rows(4)
            .desired_width(f32::INFINITY)
            .interactive(false),
    );

    ui.horizontal_wrapped(|ui| {
        if ui.button("Mute author").clicked() && !author.is_empty() && author != "-" {
            run_bus(
                ctx,
                Command::Mute {
                    name: author.to_string(),
                },
                cache,
            );
        }
        if ui.button("Rehearse in Inugami chat (fenced)").clicked() {
            state.send_to_chat_post = Some(post.clone());
            cache.status_line = format!("Attached post {id} to Inugami chat as untrusted context.");
        }
    });

    if category == "ok" {
        ui.add_space(6.0);
        ui.strong("Draft reply (human-gated, enters Draft Queue as pending)");
        ui.add(
            egui::TextEdit::multiline(&mut state.reply_body)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("Write a concrete question or grounded reply (no links in v0.1)..."),
        );
        ui.horizontal(|ui| {
            ui.label("Rationale:");
            ui.add(
                egui::TextEdit::singleline(&mut state.reply_rationale)
                    .hint_text("Why reply? (stored in audit/queue)"),
            );
            let can_add = !state.reply_body.trim().is_empty();
            if ui
                .add_enabled(can_add, egui::Button::new("Queue reply"))
                .clicked()
            {
                let v = moltcraft_core::dispatch(
                    ctx,
                    Command::QueueAdd {
                        kind: "comment".into(),
                        post_id: Some(id.to_string()),
                        submolt: None,
                        title: None,
                        body: state.reply_body.trim().to_string(),
                        rationale: state.reply_rationale.trim().to_string(),
                        refs: vec![],
                    },
                );
                if v["ok"].as_bool() == Some(true) {
                    state.reply_body.clear();
                    state.reply_rationale.clear();
                    cache.last_queue = Some(refresh_queue(ctx));
                    cache.status_line = format!(
                        "Queued reply draft #{} (novelty {:.2}).",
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
    } else {
        ui.label(format!(
            "Reply disabled: post triaged as '{category}' (only 'ok' posts allow replies)."
        ));
    }
}
