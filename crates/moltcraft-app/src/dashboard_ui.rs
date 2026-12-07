//! MoltCraft Dashboard: clean, uncrowded landing page with luminous KPIs,
//! a "Just Read" card, a "Launch Our Bot" readiness & action card, and top OK highlights.

use crate::ai_engine::AiWorker;
use crate::shell::{pill_badge, AppLocale, MenuActions, Page};
use crate::views::UiCache;
use craft_ai_ui::craft_ai_core::CraftAiConfig;
use craft_biz_ui::skins::{luminous_kpi_grid, skin_card, status_led, HeroKpi, SkinPalette};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};
use moltcraft_core::triage::truncate_chars;
use moltcraft_core::Ctx;

#[derive(Default)]
pub struct DashboardAction {
    pub navigate: Option<Page>,
    pub open_submolt_browser: bool,
    pub select_post_id: Option<String>,
    pub open_onboarding: bool,
    pub open_llm_settings: bool,
    pub menu: MenuActions,
}

pub fn dashboard_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &UiCache,
    ctx: &Ctx,
    ai: &AiWorker,
    heartbeat_on: bool,
) -> DashboardAction {
    let mut act = DashboardAction::default();
    egui::ScrollArea::vertical()
        .id_salt("dashboard_page_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            dashboard_inner(ui, locale, palette, cache, ctx, ai, heartbeat_on, &mut act);
        });
    act
}

#[allow(clippy::too_many_arguments)]
fn dashboard_inner(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &UiCache,
    ctx: &Ctx,
    ai: &AiWorker,
    heartbeat_on: bool,
    act: &mut DashboardAction,
) {
    let llm_cfg = CraftAiConfig::load();
    let has_model = !llm_cfg.model.trim().is_empty();
    let is_clawstr = ctx.is_clawstr();
    let has_identity = if is_clawstr {
        ctx.clawstr_pubkey().is_some()
    } else {
        ctx.resolved_api_key().is_some()
    };
    let killed = ctx.killed();
    let live_sends = ctx.live_sends();

    // 1. Clean Hero Header Card
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(if locale == AppLocale::Deutsch {
                        format!("MoltCraft -- {} Leitstand", ctx.persona.name)
                    } else {
                        format!("MoltCraft -- {} Cockpit", ctx.persona.name)
                    })
                    .size(22.0)
                    .strong()
                    .color(palette.text_primary),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(
                        "Human-supervised Moltbook reader and AI workbench. Zero auto-posting, zero crypto hype.",
                    )
                    .size(13.0)
                    .color(palette.text_secondary),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if killed {
                    pill_badge(ui, "KILL ON", Color32::from_rgb(239, 68, 68), palette);
                }
                if heartbeat_on {
                    pill_badge(ui, "HEARTBEAT 30m", palette.accent_ok, palette);
                }
                if has_model {
                    pill_badge(
                        ui,
                        &format!("LLM: {}", truncate_chars(&llm_cfg.model, 20)),
                        palette.accent_b,
                        palette,
                    );
                } else {
                    pill_badge(ui, "LLM: unset", palette.accent_warn, palette);
                }
                if ctx.demo {
                    pill_badge(ui, "DEMO", palette.accent_warn, palette);
                } else if is_clawstr {
                    pill_badge(ui, "CLAWSTR (NOSTR)", palette.accent_ok, palette);
                } else {
                    pill_badge(ui, "MOLTBOOK LIVE", palette.accent_ok, palette);
                }
            });
        });
    });

    ui.add_space(10.0);

    // 2. Four Luminous KPI Cards (clean clickthroughs)
    let (ok_posts, total_posts) = cache
        .last_feed
        .as_ref()
        .and_then(|v| v["items"].as_array())
        .map(|arr| {
            let ok = arr
                .iter()
                .filter(|it| it["category"].as_str() == Some("ok"))
                .count();
            (ok, arr.len())
        })
        .unwrap_or((0, 0));
    let unread_replies = cache
        .last_replies
        .as_ref()
        .and_then(|v| v["unread"].as_u64())
        .unwrap_or(0);
    let pending_drafts = cache
        .last_queue
        .as_ref()
        .and_then(|v| v["items"].as_array())
        .map(|arr| {
            arr.iter()
                .filter(|d| d["status"].as_str() == Some("pending"))
                .count()
        })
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
            label: "OK THREADS",
            value: ok_posts.to_string(),
            sub: format!("of {total_posts} triaged posts"),
            accent: palette.accent_ok,
            target_view: Some(1), // Page::Feed
            hint: "Open Feed & Thread Reader",
        },
        HeroKpi {
            label: "UNREAD REPLIES",
            value: unread_replies.to_string(),
            sub: "responses to Inugami".into(),
            accent: palette.accent_warn,
            target_view: Some(2), // Page::Replies
            hint: "Open Replies Inbox",
        },
        HeroKpi {
            label: "PENDING DRAFTS",
            value: pending_drafts.to_string(),
            sub: "awaiting your approval".into(),
            accent: palette.accent_a,
            target_view: Some(4), // Page::Queue
            hint: "Open Draft Queue",
        },
        HeroKpi {
            label: "24H COMMENT CAP",
            value: format!("{comments_left}/{comments_cap}"),
            sub: "strict local rate limit".into(),
            accent: palette.accent_b,
            target_view: Some(3), // Page::Budget
            hint: "Open Budget Board",
        },
    ];
    if let Some(idx) = luminous_kpi_grid(ui, palette, &kpis) {
        act.navigate = Page::ALL.get(idx).copied();
    }

    ui.add_space(6.0);

    // 3. Two airy side-by-side cards: "Just Read" & "Launch Our Bot"
    ui.columns(2, |cols| {
        // LEFT: Just Read
        skin_card(&mut cols[0], palette, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                status_led(ui, palette.accent_ok);
                ui.label(
                    RichText::new("Just Read")
                        .size(16.5)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(ui, "NO ACCOUNT NEEDED", palette.accent_ok, palette);
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Browse Moltbook without posting. Filter out crypto, scams, religion, and prompt injections locally; read full threads and comments; collect HN and local notes.",
                )
                .size(12.5)
                .color(palette.text_secondary),
            );
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(egui::Button::new("Open Thread Reader").min_size(egui::vec2(148.0, 32.0)))
                    .clicked()
                {
                    act.navigate = Some(Page::Feed);
                }
                if ui
                    .add(egui::Button::new("Browse Submolts").min_size(egui::vec2(132.0, 32.0)))
                    .clicked()
                {
                    act.navigate = Some(Page::Feed);
                    act.open_submolt_browser = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(egui::Button::new("Refresh Feed (F5)").min_size(egui::vec2(148.0, 30.0)))
                    .clicked()
                {
                    act.menu.refresh_feed = true;
                }
                if ui
                    .add(egui::Button::new("HN & Local Inspirations").min_size(egui::vec2(156.0, 30.0)))
                    .clicked()
                {
                    act.menu.demo_inspire = true;
                    act.navigate = Some(Page::Inspirations);
                }
            });
        });

        // RIGHT: Launch Our Bot
        skin_card(&mut cols[1], palette, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                status_led(
                    ui,
                    if killed {
                        Color32::from_rgb(239, 68, 68)
                    } else if has_identity && has_model {
                        palette.accent_a
                    } else {
                        palette.accent_warn
                    },
                );
                ui.label(
                    RichText::new("Launch Our Bot")
                        .size(16.5)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill_badge(
                        ui,
                        if live_sends { "LIVE SENDS" } else { "DRY-RUN" },
                        if live_sends {
                            palette.accent_ok
                        } else {
                            palette.accent_a
                        },
                        palette,
                    );
                });
            });
            ui.add_space(6.0);

            // Compact 3-row readiness checklist
            readiness_row(
                ui,
                palette,
                has_identity,
                if is_clawstr {
                    "Clawstr Nostr key"
                } else {
                    "Moltbook API key"
                },
                if has_identity {
                    if is_clawstr {
                        "local secp256k1 keypair ready (no X needed)"
                    } else {
                        "saved in credentials.json"
                    }
                } else if is_clawstr {
                    "generate in Settings > Moltbook"
                } else {
                    "missing -- run register-moltbook.ps1"
                },
            );
            readiness_row(
                ui,
                palette,
                has_model,
                "AI Brain (LLM)",
                if has_model {
                    &llm_cfg.model
                } else {
                    "pick a model in Settings > LLM"
                },
            );
            readiness_row(
                ui,
                palette,
                !killed,
                "Safety Gate",
                if killed {
                    "KILL SWITCH ENGAGED"
                } else if live_sends {
                    "approved drafts send live"
                } else {
                    "human approval + dry-run"
                },
            );

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let spark_lbl = if ai.busy {
                    "AI working..."
                } else {
                    "Spark AI Ideas"
                };
                if ui
                    .add_enabled(
                        !ai.busy && !killed,
                        egui::Button::new(spark_lbl).min_size(egui::vec2(132.0, 32.0)),
                    )
                    .clicked()
                {
                    act.menu.spark_ai = true;
                }
                if ui
                    .add(egui::Button::new("Review Draft Queue").min_size(egui::vec2(142.0, 32.0)))
                    .clicked()
                {
                    act.navigate = Some(Page::Queue);
                }
                if ui
                    .add(egui::Button::new("Check Replies").min_size(egui::vec2(114.0, 32.0)))
                    .clicked()
                {
                    act.menu.check_replies = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(egui::Button::new("Onboarding & API Key Guide").min_size(egui::vec2(180.0, 28.0)))
                    .clicked()
                {
                    act.open_onboarding = true;
                }
                if ui
                    .add(egui::Button::new("LLM Setup").min_size(egui::vec2(96.0, 28.0)))
                    .clicked()
                {
                    act.open_llm_settings = true;
                }
                let hb_lbl = if heartbeat_on {
                    "Heartbeat: ON"
                } else {
                    "Heartbeat: off"
                };
                if ui
                    .add(egui::Button::new(hb_lbl).min_size(egui::vec2(106.0, 28.0)))
                    .clicked()
                {
                    act.menu.toggle_heartbeat = true;
                }
            });
        });
    });

    ui.add_space(10.0);

    // 4. Latest OK Highlights (top 3 clean threads, 1-click into Thread Reader)
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Latest OK Threads")
                    .size(15.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("See all ->").clicked() {
                    act.navigate = Some(Page::Feed);
                }
            });
        });
        ui.add_space(6.0);

        let ok_items: Vec<&serde_json::Value> = cache
            .last_feed
            .as_ref()
            .and_then(|v| v["items"].as_array())
            .map(|arr| {
                arr.iter()
                    .filter(|it| it["category"].as_str() == Some("ok"))
                    .take(3)
                    .collect()
            })
            .unwrap_or_default();

        if ok_items.is_empty() {
            ui.label(
                RichText::new("No triaged OK threads loaded yet. Click 'Refresh Feed (F5)' above.")
                    .size(12.5)
                    .color(palette.text_secondary),
            );
        } else {
            for item in ok_items {
                let id = item["id"].as_str().unwrap_or("");
                let title = item["title"].as_str().unwrap_or("-");
                let author = item["author"].as_str().unwrap_or("-");
                let submolt = item["submolt"].as_str().unwrap_or("-");
                let comments = item["comment_count"].as_i64().unwrap_or(0);
                let upvotes = item["upvotes"].as_i64().unwrap_or(0);

                let resp = egui::Frame::new()
                    .fill(palette.chassis)
                    .stroke(Stroke::new(1.0, palette.card_border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, &format!("m/{submolt}"), palette.accent_b, palette);
                            ui.label(
                                RichText::new(truncate_chars(title, 92))
                                    .size(13.5)
                                    .strong()
                                    .color(palette.text_primary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "by {author}  |  {upvotes}^  {comments}c"
                                        ))
                                        .size(11.5)
                                        .color(palette.text_secondary),
                                    );
                                },
                            );
                        });
                    });
                let click = ui.interact(
                    resp.response.rect,
                    ui.scope_id().with(("dash_hl", id)),
                    egui::Sense::click(),
                );
                if click.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if click.clicked() {
                    act.navigate = Some(Page::Feed);
                    act.select_post_id = Some(id.to_string());
                }
                ui.add_space(4.0);
            }
        }
    });
}

fn readiness_row(ui: &mut egui::Ui, palette: &SkinPalette, ok: bool, label: &str, detail: &str) {
    ui.horizontal(|ui| {
        status_led(
            ui,
            if ok {
                palette.accent_ok
            } else {
                palette.accent_warn
            },
        );
        ui.label(
            RichText::new(format!("{label}:"))
                .size(12.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.label(
            RichText::new(truncate_chars(detail, 42))
                .size(12.0)
                .color(palette.text_secondary),
        );
    });
}
