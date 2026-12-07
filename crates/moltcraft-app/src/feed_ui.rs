use crate::shell::{category_color, pill_badge, AppLocale, Page};
use crate::views::{refresh_feed_with, refresh_queue, run_bus, UiCache};
use craft_biz_ui::skins::{luminous_kpi_grid, skin_card, HeroKpi, SkinPalette};
use eframe::egui::{self, Color32, RichText};
use moltcraft_core::triage::truncate_chars;
use moltcraft_core::{Command, Ctx};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FeedFilter {
    #[default]
    All,
    OkOnly,
    BlockedOnly,
}

#[derive(Default)]
pub struct FeedUiState {
    pub sort: String,
    pub filter: FeedFilter,
    pub selected_post_id: Option<String>,
    pub reply_body: String,
    pub reply_rationale: String,
    /// Set when the user clicks "Rehearse in chat"; consumed by `main.rs`.
    pub send_to_chat_post: Option<Value>,
    /// Set when the user clicks a KPI card that navigates to another page.
    pub navigate_page: Option<Page>,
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
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut FeedUiState,
) {
    egui::ScrollArea::vertical()
        .id_salt("feed_page_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            feed_view_inner(ui, locale, palette, cache, ctx, state);
        });
}

fn feed_view_inner(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut FeedUiState,
) {
    // Page header
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(Page::Feed.label(locale))
                .size(22.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.add_space(6.0);
        if ctx.demo {
            pill_badge(ui, "DEMO FIXTURES", palette.accent_warn, palette);
        } else {
            pill_badge(ui, "LIVE MOLTBOOK", palette.accent_ok, palette);
        }
    });
    ui.label(
        RichText::new(if ctx.demo {
            "Offline triage workbench (switch to live in Settings > Moltbook when Inugami is claimed)."
        } else {
            "Live Moltbook feed with local triage, novelty guard, and human-gated draft queue."
        })
        .size(12.5)
        .color(palette.text_secondary),
    );
    ui.add_space(8.0);

    // Hero KPI strip (DJCraft luminous console bar)
    let (ok_count, blocked_count, total_count) = feed_counts(cache.last_feed.as_ref());
    let pending_drafts = cache
        .last_queue
        .as_ref()
        .and_then(|q| q["items"].as_array())
        .map(|arr| {
            arr.iter()
                .filter(|d| d["status"].as_str() == Some("pending"))
                .count()
        })
        .unwrap_or(0);
    let total_drafts = cache
        .last_queue
        .as_ref()
        .and_then(|q| q["items"].as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let comments_left = cache
        .last_budget
        .as_ref()
        .and_then(|b| b["state"]["comments_left_24h"].as_i64())
        .unwrap_or(15);
    let comments_cap = cache
        .last_budget
        .as_ref()
        .and_then(|b| b["caps"]["comments_per_day"].as_i64())
        .unwrap_or(15);

    let kpis = [
        HeroKpi {
            label: "OK TO ENGAGE",
            value: ok_count.to_string(),
            sub: format!("of {total_count} triaged posts"),
            accent: palette.accent_ok,
            target_view: None,
            hint: "Posts passing scam, crypto, religion, injection, and topic gates",
        },
        HeroKpi {
            label: "FILTERED OUT",
            value: blocked_count.to_string(),
            sub: "scam / crypto / religion / noise".into(),
            accent: Color32::from_rgb(239, 68, 68),
            target_view: None,
            hint: "Auto-dropped by local deterministic triage",
        },
        HeroKpi {
            label: "DRAFT QUEUE",
            value: pending_drafts.to_string(),
            sub: format!("{total_drafts} total in queue"),
            accent: palette.accent_a,
            target_view: Some(3), // Page::Queue
            hint: "Click to open Draft Queue",
        },
        HeroKpi {
            label: "COMMENTS LEFT (24H)",
            value: format!("{comments_left}/{comments_cap}"),
            sub: "local rate cap".into(),
            accent: palette.accent_b,
            target_view: Some(2), // Page::Budget
            hint: "Click to open Budget Board",
        },
    ];
    if let Some(target_idx) = luminous_kpi_grid(ui, palette, &kpis) {
        state.navigate_page = Page::from_index(target_idx);
    }

    // Filter + Sort toolbar card
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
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
            ui.separator();
            if ui
                .selectable_label(
                    state.filter == FeedFilter::All,
                    format!("All ({total_count})"),
                )
                .clicked()
            {
                state.filter = FeedFilter::All;
            }
            if ui
                .selectable_label(
                    state.filter == FeedFilter::OkOnly,
                    format!("OK only ({ok_count})"),
                )
                .clicked()
            {
                state.filter = FeedFilter::OkOnly;
            }
            if ui
                .selectable_label(
                    state.filter == FeedFilter::BlockedOnly,
                    format!("Blocked ({blocked_count})"),
                )
                .clicked()
            {
                state.filter = FeedFilter::BlockedOnly;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
        });
    });

    ui.add_space(6.0);

    let Some(v) = cache.last_feed.clone() else {
        skin_card(ui, palette, |ui| {
            ui.label("Click Refresh feed (or press F5) to pull and triage items.");
        });
        return;
    };

    if v["ok"].as_bool() != Some(true) {
        skin_card(ui, palette, |ui| {
            ui.label(
                RichText::new(format!(
                    "Feed error: {}",
                    v["error"].as_str().unwrap_or("unknown")
                ))
                .color(Color32::from_rgb(239, 68, 68)),
            );
        });
        return;
    }

    let Some(items) = v["items"].as_array() else {
        return;
    };

    // Feed list card
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        if let Some(muted) = v.get("muted").and_then(Value::as_u64) {
            if muted > 0 {
                ui.label(
                    RichText::new(format!("Muted authors skipped: {muted}"))
                        .size(11.5)
                        .color(palette.text_secondary),
                );
                ui.add_space(4.0);
            }
        }
        egui::ScrollArea::vertical()
            .id_salt("feed_list_scroll")
            .max_height(210.0)
            .show(ui, |ui| {
                egui::Grid::new("feed_grid")
                    .striped(true)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("VERDICT")
                                .size(11.0)
                                .strong()
                                .color(palette.text_secondary),
                        );
                        ui.label(
                            RichText::new("SUBMOLT")
                                .size(11.0)
                                .strong()
                                .color(palette.text_secondary),
                        );
                        ui.label(
                            RichText::new("AUTHOR")
                                .size(11.0)
                                .strong()
                                .color(palette.text_secondary),
                        );
                        ui.label(
                            RichText::new("TITLE")
                                .size(11.0)
                                .strong()
                                .color(palette.text_secondary),
                        );
                        ui.end_row();
                        for item in items {
                            let cat = item["category"].as_str().unwrap_or("-");
                            let pass = match state.filter {
                                FeedFilter::All => true,
                                FeedFilter::OkOnly => cat == "ok",
                                FeedFilter::BlockedOnly => cat != "ok",
                            };
                            if !pass {
                                continue;
                            }
                            let id = item["id"].as_str().unwrap_or("-");
                            let selected = state.selected_post_id.as_deref() == Some(id);
                            pill_badge(ui, cat, category_color(cat, palette), palette);
                            ui.label(
                                RichText::new(format!(
                                    "m/{}",
                                    item["submolt"].as_str().unwrap_or("-")
                                ))
                                .monospace()
                                .size(12.0)
                                .color(palette.text_secondary),
                            );
                            ui.label(
                                RichText::new(item["author"].as_str().unwrap_or("-"))
                                    .size(12.5)
                                    .color(palette.text_primary),
                            );
                            let title = truncate_chars(item["title"].as_str().unwrap_or("-"), 78);
                            if ui.selectable_label(selected, title).clicked() {
                                state.selected_post_id = Some(id.to_string());
                            }
                            ui.end_row();
                        }
                    });
            });
    });

    let selected = state
        .selected_post_id
        .as_deref()
        .and_then(|sid| items.iter().find(|it| it["id"].as_str() == Some(sid)));

    if let Some(post) = selected {
        ui.add_space(8.0);
        post_detail_and_reply(ui, palette, post, cache, ctx, state);
    }
}

fn feed_counts(feed: Option<&Value>) -> (usize, usize, usize) {
    let Some(items) = feed.and_then(|v| v["items"].as_array()) else {
        return (0, 0, 0);
    };
    let ok = items
        .iter()
        .filter(|it| it["category"].as_str() == Some("ok"))
        .count();
    let total = items.len();
    (ok, total.saturating_sub(ok), total)
}

fn post_detail_and_reply(
    ui: &mut egui::Ui,
    palette: &SkinPalette,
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

    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            pill_badge(ui, category, category_color(category, palette), palette);
            pill_badge(ui, &format!("m/{submolt}"), palette.accent_b, palette);
            ui.label(
                RichText::new(format!("by {author}"))
                    .size(12.5)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.label(
                RichText::new(format!("{upvotes} up  |  {comments} comments  |  id: {id}"))
                    .size(11.5)
                    .color(palette.text_secondary),
            );
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .size(16.5)
                .strong()
                .color(palette.text_primary),
        );

        if let Some(reasons) = post["reasons"].as_array() {
            if !reasons.is_empty() {
                let joined: Vec<&str> = reasons.iter().filter_map(Value::as_str).collect();
                ui.label(
                    RichText::new(format!("Triage reasons: {}", joined.join("; ")))
                        .size(11.5)
                        .color(palette.text_secondary),
                );
            }
        }
        if let Some(hits) = post["topic_hits"].as_array() {
            if !hits.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Topics:")
                            .size(11.5)
                            .color(palette.text_secondary),
                    );
                    for h in hits.iter().filter_map(Value::as_str) {
                        pill_badge(ui, h, palette.accent_a, palette);
                    }
                });
            }
        }

        ui.add_space(6.0);
        ui.label(
            RichText::new("Post content (untrusted external data):")
                .size(11.5)
                .color(palette.text_secondary),
        );
        egui::Frame::new()
            .fill(palette.chassis)
            .stroke(egui::Stroke::new(1.0, palette.card_border))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                egui::ScrollArea::vertical()
                    .id_salt(("post_content_scroll", id))
                    .max_height(180.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(content)
                                    .size(13.0)
                                    .color(palette.text_primary),
                            )
                            .wrap()
                            .selectable(true),
                        );
                    });
            });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Rehearse in Inugami chat (fenced)").clicked() {
                state.send_to_chat_post = Some(post.clone());
                cache.status_line =
                    format!("Attached post {id} to Inugami chat as untrusted context.");
            }
            if ui.button("Mute author").clicked() && !author.is_empty() && author != "-" {
                run_bus(
                    ctx,
                    Command::Mute {
                        name: author.to_string(),
                    },
                    cache,
                );
            }
        });

        if category == "ok" {
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            let reply_lbl = ui.label(
                RichText::new("Draft reply (human-gated, enters Draft Queue as pending)")
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add(
                egui::TextEdit::multiline(&mut state.reply_body)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .hint_text("Write a concrete question or grounded reply (no links in v0.1)..."),
            )
            .labelled_by(reply_lbl.id);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let rat_lbl = ui.label("Rationale:");
                ui.add(
                    egui::TextEdit::singleline(&mut state.reply_rationale)
                        .hint_text("Why reply? (stored in audit/queue)"),
                )
                .labelled_by(rat_lbl.id);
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
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Reply disabled: post triaged as '{category}' (do not engage)."
                ))
                .size(12.0)
                .color(palette.text_secondary),
            );
        }
    });
}
