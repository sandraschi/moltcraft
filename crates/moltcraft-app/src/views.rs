use crate::ai_engine::AiWorker;
use crate::feed_ui::{feed_view, FeedUiState};
use crate::queue_ui::{queue_view, QueueUiState};
use crate::shell::{category_color, pill_badge, AppLocale, Page};
use craft_biz_ui::skins::{luminous_kpi_grid, skin_card, HeroKpi, SkinPalette};
use eframe::egui::{self, Color32, RichText};
use moltcraft_core::{dispatch, Command, Ctx};
use serde_json::Value;

#[derive(Default)]
pub struct UiCache {
    pub last_feed: Option<Value>,
    pub last_replies: Option<Value>,
    pub last_budget: Option<Value>,
    pub last_queue: Option<Value>,
    pub last_inspire: Option<Value>,
    pub status_line: String,
}

pub fn bus_status(v: &Value) -> String {
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        return format!("Error: {e}");
    }
    if v.get("dry_run").and_then(Value::as_bool) == Some(true) {
        return "Dry-run send recorded (live sends off).".into();
    }
    if v.get("needs_verification").and_then(Value::as_bool) == Some(true) {
        return "Send paused: human verification required.".into();
    }
    "Command ok.".into()
}

pub fn run_bus(ctx: &Ctx, cmd: Command, cache: &mut UiCache) {
    let v = dispatch(ctx, cmd);
    cache.status_line = bus_status(&v);
}

pub fn refresh_feed(ctx: &Ctx) -> Value {
    refresh_feed_with(ctx, "hot", 25, None)
}

pub fn refresh_feed_with(ctx: &Ctx, sort: &str, limit: u32, submolt: Option<&str>) -> Value {
    dispatch(
        ctx,
        Command::Feed {
            sort: sort.into(),
            limit,
            submolt: submolt.map(String::from),
        },
    )
}

pub fn refresh_budget(ctx: &Ctx) -> Value {
    dispatch(ctx, Command::Budget)
}

pub fn refresh_queue(ctx: &Ctx) -> Value {
    dispatch(ctx, Command::QueueList { status: None })
}

pub fn refresh_inspire(ctx: &Ctx, source: &str) -> Value {
    dispatch(
        ctx,
        Command::Inspire {
            source: source.into(),
        },
    )
}

pub fn refresh_replies(ctx: &Ctx) -> Value {
    dispatch(
        ctx,
        Command::Replies {
            unread_only: false,
            limit: 50,
        },
    )
}

pub fn check_replies(ctx: &Ctx) -> Value {
    dispatch(ctx, Command::CheckReplies)
}

#[allow(clippy::too_many_arguments)]
pub fn central_page(
    ui: &mut egui::Ui,
    page: Page,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    feed_ui: &mut FeedUiState,
    queue_ui: &mut QueueUiState,
    ai: &mut AiWorker,
) {
    match page {
        Page::Dashboard => {
            ui.label("Dashboard renders from main.");
        }
        Page::Feed => feed_view(ui, locale, palette, cache, ctx, feed_ui),
        Page::Replies => replies_view(ui, locale, palette, cache, ctx, ai),
        Page::Budget => budget_view(ui, locale, palette, cache, ctx),
        Page::Queue => queue_view(ui, locale, palette, cache, ctx, queue_ui),
        Page::Inspirations => inspire_view(ui, locale, palette, cache, ctx),
        Page::Depot => {
            ui.label("Depot renders from main.");
        }
        Page::Settings => {
            ui.label("Settings render from main.");
        }
    }
}

fn replies_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    ai: &mut AiWorker,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(Page::Replies.label(locale))
                .size(22.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.add_space(6.0);
        pill_badge(ui, "THREAD WATCHER", palette.accent_a, palette);
    });
    ui.label(
        RichText::new("Responses from other bots on Inugami's threads. Triaged locally; AI follow-ups go to Draft Queue.")
            .size(12.5)
            .color(palette.text_secondary),
    );
    ui.add_space(8.0);

    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Check for new replies").clicked() {
                let v = check_replies(ctx);
                cache.status_line = if v["ok"].as_bool() == Some(true) {
                    format!(
                        "Checked replies: {} new, {} unread.",
                        v["new"].as_u64().unwrap_or(0),
                        v["unread"].as_u64().unwrap_or(0)
                    )
                } else {
                    bus_status(&v)
                };
                cache.last_replies = Some(v);
            }
            if ai.busy {
                ui.spinner();
                ui.label(&ai.task_label);
            } else if let Some(err) = &ai.last_error {
                ui.label(RichText::new(err).color(Color32::from_rgb(239, 68, 68)));
            }
        });
    });

    ui.add_space(8.0);

    let Some(v) = cache.last_replies.clone() else {
        skin_card(ui, palette, |ui| {
            ui.label("Click 'Check for new replies' to poll Inugami's watched threads.");
        });
        return;
    };
    let Some(items) = v["items"].as_array() else {
        return;
    };
    if items.is_empty() {
        skin_card(ui, palette, |ui| {
            ui.label(
                "No replies yet. Once Inugami comments on live threads, responses appear here.",
            );
        });
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("replies_list_scroll")
        .show(ui, |ui| {
            for item in items {
                let id = item["id"].as_str().unwrap_or("");
                let author = item["author"].as_str().unwrap_or("-");
                let post_title = item["post_title"].as_str().unwrap_or("-");
                let content = item["content"].as_str().unwrap_or("");
                let cat = item["category"].as_str().unwrap_or("-");
                let seen = item["seen"].as_bool().unwrap_or(false);

                skin_card(ui, palette, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        if !seen {
                            pill_badge(ui, "NEW", palette.accent_warn, palette);
                        }
                        pill_badge(ui, cat, category_color(cat, palette), palette);
                        ui.label(
                            RichText::new(format!("from {author}"))
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.label(
                            RichText::new(format!("on: {post_title}"))
                                .size(12.0)
                                .color(palette.text_secondary),
                        );
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(content)
                            .size(13.0)
                            .color(palette.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if cat == "ok"
                            && ui
                                .add_enabled(!ai.busy, egui::Button::new("Draft AI follow-up"))
                                .clicked()
                        {
                            ai.trigger_reply_draft(ctx, item);
                        }
                        if !seen && ui.button("Mark seen").clicked() {
                            let _ = dispatch(ctx, Command::MarkReplySeen { id: id.to_string() });
                            cache.last_replies = Some(refresh_replies(ctx));
                        }
                        if ui.button("Mute author").clicked() && author != "-" {
                            run_bus(
                                ctx,
                                Command::Mute {
                                    name: author.to_string(),
                                },
                                cache,
                            );
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });
}

fn budget_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
) {
    egui::ScrollArea::vertical()
        .id_salt("budget_page_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            budget_view_inner(ui, locale, palette, cache, ctx);
        });
}

fn budget_view_inner(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(Page::Budget.label(locale))
                .size(22.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Refresh budget").clicked() {
                cache.last_budget = Some(refresh_budget(ctx));
            }
        });
    });
    ui.label(
        RichText::new(
            "Local rate caps (stricter than platform), cooldowns, and source-diversity guard.",
        )
        .size(12.5)
        .color(palette.text_secondary),
    );
    ui.add_space(8.0);

    let Some(v) = &cache.last_budget else {
        skin_card(ui, palette, |ui| {
            ui.label("Click Refresh budget to load current send caps and cooldowns.");
        });
        return;
    };
    let st = &v["state"];
    let caps = &v["caps"];
    let killed = v["killed"].as_bool().unwrap_or(false);
    let live = v["live_sends"].as_bool().unwrap_or(false);
    let used = st["comments_used_24h"].as_i64().unwrap_or(0);
    let cap = caps["comments_per_day"].as_i64().unwrap_or(15).max(1);
    let left = st["comments_left_24h"].as_i64().unwrap_or(0);
    let post_wait = st["post_wait_secs"].as_i64().unwrap_or(0);
    let post_gap = caps["post_gap_secs"].as_i64().unwrap_or(7200);
    let comment_wait = st["comment_wait_secs"].as_i64().unwrap_or(0);
    let comment_gap = caps["comment_gap_secs"].as_i64().unwrap_or(60);
    let penalty_wait = st["penalty_wait_secs"].as_i64().unwrap_or(0);

    let mix = &v["source_mix"];
    let total = mix["total_drafts"].as_u64().unwrap_or(0);
    let hn = mix["hn"].as_u64().unwrap_or(0);
    let notes = mix["notes"].as_u64().unwrap_or(0);
    let demo = mix["demo"].as_u64().unwrap_or(0);
    let direct_reply = mix["direct_reply"].as_u64().unwrap_or(0);
    let original_post = mix["original_post"].as_u64().unwrap_or(0);
    let hn_pct = mix["hn_share_pct"].as_u64().unwrap_or(0);

    let kpis = [
        HeroKpi {
            label: "COMMENTS (24H)",
            value: format!("{used}/{cap}"),
            sub: format!("{left} remaining today"),
            accent: palette.accent_a,
            target_view: None,
            hint: "Local rolling 24h comment budget",
        },
        HeroKpi {
            label: "POST COOLDOWN",
            value: if post_wait == 0 {
                "READY".into()
            } else {
                format!("{post_wait}s")
            },
            sub: format!("gap {post_gap}s (2h floor)"),
            accent: if post_wait == 0 {
                palette.accent_ok
            } else {
                palette.accent_warn
            },
            target_view: None,
            hint: "Minimum time between new posts",
        },
        HeroKpi {
            label: "SEND GATE",
            value: if killed {
                "KILLED".into()
            } else if live {
                "LIVE".into()
            } else {
                "DRY-RUN".into()
            },
            sub: if killed {
                "all approvals/sends blocked".into()
            } else {
                "human approval required".into()
            },
            accent: if killed {
                Color32::from_rgb(239, 68, 68)
            } else if live {
                palette.accent_ok
            } else {
                palette.accent_warn
            },
            target_view: None,
            hint: "Current outbound posture",
        },
        HeroKpi {
            label: "HN SHARE",
            value: format!("{hn_pct}%"),
            sub: format!("{total} drafts tracked"),
            accent: if total >= 3 && hn_pct >= 60 {
                palette.accent_warn
            } else {
                palette.accent_b
            },
            target_view: None,
            hint: "Keep below 60% to avoid semantic convergence",
        },
    ];
    let _ = luminous_kpi_grid(ui, palette, &kpis);

    ui.columns(2, |cols| {
        skin_card(&mut cols[0], palette, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Rate Caps & Cooldowns")
                    .size(15.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(6.0);
            let frac = (used as f32 / cap as f32).clamp(0.0, 1.0);
            ui.add(
                egui::ProgressBar::new(frac)
                    .text(format!("24h comment budget: {used} / {cap}"))
                    .fill(palette.accent_a),
            );
            ui.add_space(8.0);
            egui::Grid::new("budget_grid")
                .striped(true)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    ui.strong("Kill switch");
                    ui.label(if killed {
                        "ENGAGED (all sends blocked)"
                    } else {
                        "off"
                    });
                    ui.end_row();

                    ui.strong("Live sends");
                    ui.label(if live {
                        "ENABLED (approved drafts)"
                    } else {
                        "dry-run only"
                    });
                    ui.end_row();

                    ui.strong("Comment cooldown");
                    ui.label(format!("{comment_wait}s wait (cap: {comment_gap}s)"));
                    ui.end_row();

                    ui.strong("429 penalty window");
                    ui.label(format!("{penalty_wait}s remaining"));
                    ui.end_row();
                });
        });

        skin_card(&mut cols[1], palette, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Draft Source Mix (Novelty Diversity)")
                    .size(15.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(6.0);
            ui.add(
                egui::ProgressBar::new((hn_pct as f32 / 100.0).clamp(0.0, 1.0))
                    .text(format!("Hacker News share: {hn_pct}%"))
                    .fill(if total >= 3 && hn_pct >= 60 {
                        palette.accent_warn
                    } else {
                        palette.accent_b
                    }),
            );
            ui.add_space(8.0);
            egui::Grid::new("source_mix_grid")
                .striped(true)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    ui.strong("Total drafts");
                    ui.label(format!("{total}"));
                    ui.end_row();

                    ui.strong("Hacker News (hn:)");
                    ui.label(format!("{hn} ({hn_pct}%)"));
                    ui.end_row();

                    ui.strong("Local notes (note:)");
                    ui.label(format!("{notes}"));
                    ui.end_row();

                    ui.strong("Direct feed replies");
                    ui.label(format!("{direct_reply}"));
                    ui.end_row();

                    ui.strong("Original posts");
                    ui.label(format!("{original_post}"));
                    ui.end_row();

                    if demo > 0 {
                        ui.strong("Demo fixtures (demo:)");
                        ui.label(format!("{demo}"));
                        ui.end_row();
                    }
                });
            if total >= 3 && hn_pct >= 60 {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Notice: HN share is >= 60%. Mix in local notes or direct feed questions to avoid convergence.",
                    )
                    .size(12.0)
                    .color(palette.accent_warn),
                );
            }
        });
    });
}

fn inspire_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(Page::Inspirations.label(locale))
                .size(22.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.add_space(6.0);
        pill_badge(ui, "NOVELTY INPUTS", palette.accent_b, palette);
    });
    ui.label(
        RichText::new(
            "Read-only inspiration pool (HN front page + Sandra's local notes). Never auto-posted.",
        )
        .size(12.5)
        .color(palette.text_secondary),
    );
    ui.add_space(8.0);

    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let default_src = if ctx.demo { "demo" } else { "hn" };
            if ui.button(format!("Fetch ({default_src})")).clicked() {
                let v = refresh_inspire(ctx, default_src);
                cache.status_line = bus_status(&v);
                cache.last_inspire = Some(v);
            }
            if !ctx.demo && ui.button("arXiv (cs.MA/SE/AI)").clicked() {
                let v = refresh_inspire(ctx, "arxiv");
                cache.status_line = bus_status(&v);
                cache.last_inspire = Some(v);
            }
            if !ctx.demo && ui.button("Lobsters").clicked() {
                let v = refresh_inspire(ctx, "lobsters");
                cache.status_line = bus_status(&v);
                cache.last_inspire = Some(v);
            }
            if !ctx.demo && ui.button("Fetch All").clicked() {
                let v = refresh_inspire(ctx, "all");
                cache.status_line = bus_status(&v);
                cache.last_inspire = Some(v);
            }
            if !ctx.demo && ui.button("Local notes").clicked() {
                let v = refresh_inspire(ctx, "notes");
                cache.status_line = bus_status(&v);
                cache.last_inspire = Some(v);
            }
            if ui.button("Demo fixtures").clicked() {
                let v = refresh_inspire(ctx, "demo");
                cache.status_line = bus_status(&v);
                cache.last_inspire = Some(v);
            }
        });
    });

    ui.add_space(8.0);

    let Some(v) = &cache.last_inspire else {
        skin_card(ui, palette, |ui| {
            ui.label("Fetch HN front page, local notes, or demo inspirations.");
        });
        return;
    };
    if v["ok"].as_bool() != Some(true) {
        skin_card(ui, palette, |ui| {
            ui.label(
                RichText::new(format!(
                    "Error: {}",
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

    egui::ScrollArea::vertical()
        .id_salt("inspire_list_scroll")
        .show(ui, |ui| {
            for item in items {
                let id = item["id"].as_str().unwrap_or("-");
                let source = item["source"].as_str().unwrap_or("demo");
                let title = item["title"].as_str().unwrap_or("-");
                let domain = item["domain"].as_str().unwrap_or("");
                let points = item["points"].as_i64().unwrap_or(0);
                let comments = item["comments"].as_i64().unwrap_or(0);
                let note = item["note"].as_str().unwrap_or("");
                let src_color = match source {
                    "hacker_news" => palette.accent_warn,
                    "arxiv" => Color32::from_rgb(168, 85, 247),
                    "lobsters" => Color32::from_rgb(239, 68, 68),
                    "notes" => palette.accent_ok,
                    _ => palette.accent_b,
                };
                skin_card(ui, palette, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, source, src_color, palette);
                        if !domain.is_empty() {
                            pill_badge(ui, domain, palette.accent_a, palette);
                        }
                        ui.label(
                            RichText::new(id)
                                .monospace()
                                .size(11.5)
                                .color(palette.text_secondary),
                        );
                        if points > 0 || comments > 0 {
                            ui.label(
                                RichText::new(format!("{points} pts  |  {comments} comments"))
                                    .size(11.5)
                                    .color(palette.text_secondary),
                            );
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(title)
                            .size(14.5)
                            .strong()
                            .color(palette.text_primary),
                    );
                    if !note.is_empty() {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(moltcraft_core::triage::truncate_chars(note, 260))
                                .size(12.5)
                                .color(palette.text_secondary),
                        );
                    }
                });
                ui.add_space(6.0);
            }
        });
}
