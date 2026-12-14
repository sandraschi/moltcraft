//! Feed Triage & Thread Reader (Master-Detail split pane):
//! - Compact top toolbar (sort, filter, refresh, inline status pills).
//! - Left pane (~36% width): full-height scrollable list of scannable post cards.
//! - Right pane (~64% width): full-height scrollable thread reader (full post + live/demo
//!   comments fetched off the UI thread + reply composer).

use crate::ai_engine::{rank_ok_posts, AiRankItem};
use crate::shell::{category_color, pill_badge, AppLocale, Page};
use crate::submolt_ui::submolt_browser_panel;
use crate::views::{refresh_feed_with, refresh_queue, run_bus, UiCache};
use craft_biz_ui::skins::{skin_card, SkinPalette};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};
use moltcraft_core::client::{MoltbookClient, UreqTransport};
use moltcraft_core::triage::{self, truncate_chars, TriageConfig};
use moltcraft_core::{Command, Ctx};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FeedFilter {
    #[default]
    All,
    OkOnly,
    BlockedOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubmoltSort {
    #[default]
    Posts,
    Subscribers,
    Name,
}

#[derive(Default)]
pub struct FeedUiState {
    pub sort: String,
    pub filter: FeedFilter,
    /// Selected submolt name (`None` = global feed).
    pub selected_submolt: Option<String>,
    pub submolt_browser_open: bool,
    pub submolt_search: String,
    pub hide_flagged_submolts: bool,
    pub active_submolts_only: bool,
    pub submolt_sort: SubmoltSort,
    pub submolts_loaded: bool,
    pub submolts: Vec<Value>,
    pub loading_submolts: bool,
    submolts_rx: Option<Receiver<Vec<Value>>>,
    pub selected_post_id: Option<String>,
    pub reply_body: String,
    pub reply_rationale: String,
    /// Cached comments keyed by `post_id`.
    pub comments_cache: BTreeMap<String, Value>,
    pub loading_comments_for: Option<String>,
    comments_rx: Option<Receiver<(String, Value)>>,
    pub show_blocked_comments: bool,
    /// Set when the user clicks "Rehearse in chat"; consumed by `main.rs`.
    pub send_to_chat_post: Option<Value>,
    /// Set when the user clicks an inline KPI pill to jump to Queue/Budget.
    pub navigate_page: Option<Page>,
    /// Optional LLM second-pass triage ranks keyed by `post_id`: `(score 1..=5, 1-line hint)`.
    pub ai_ranks: BTreeMap<String, (u8, String)>,
    pub ranking_busy: bool,
    pub sort_by_ai_rank: bool,
    rank_rx: Option<Receiver<Result<Vec<AiRankItem>, String>>>,
}

impl FeedUiState {
    pub fn sort_value(&mut self) -> &str {
        if self.sort.is_empty() {
            self.sort = "hot".into();
        }
        &self.sort
    }

    fn poll_comments(&mut self, egui_ctx: &egui::Context, cache: &mut UiCache) {
        if self.loading_comments_for.is_some() || self.loading_submolts || self.ranking_busy {
            egui_ctx.request_repaint();
        }
        if let Some(rx) = self.comments_rx.as_ref() {
            if let Ok((post_id, val)) = rx.try_recv() {
                self.comments_rx = None;
                self.loading_comments_for = None;
                self.comments_cache.insert(post_id, val);
            }
        }
        if let Some(rx) = self.submolts_rx.as_ref() {
            if let Ok(list) = rx.try_recv() {
                self.submolts_rx = None;
                self.loading_submolts = false;
                self.submolts_loaded = true;
                self.submolts = list;
            }
        }
        if let Some(rx) = self.rank_rx.as_ref() {
            if let Ok(res) = rx.try_recv() {
                self.rank_rx = None;
                self.ranking_busy = false;
                match res {
                    Ok(items) => {
                        let n = items.len();
                        for r in items {
                            self.ai_ranks.insert(r.id, (r.score, r.hint));
                        }
                        self.sort_by_ai_rank = true;
                        cache.status_line = format!("AI Ranker scored {n} OK post(s).");
                    }
                    Err(e) => {
                        cache.status_line = format!("AI Ranker failed: {e}");
                    }
                }
            }
        }
    }

    pub fn trigger_ai_rank(&mut self, ctx: &Ctx, items: &[Value]) {
        if self.ranking_busy {
            return;
        }
        let ok_posts: Vec<(String, String, String)> = items
            .iter()
            .filter(|it| it["category"].as_str() == Some("ok"))
            .take(12)
            .map(|it| {
                (
                    it["id"].as_str().unwrap_or_default().to_string(),
                    it["title"].as_str().unwrap_or_default().to_string(),
                    it["content"].as_str().unwrap_or_default().to_string(),
                )
            })
            .filter(|(id, _, _)| !id.is_empty())
            .collect();
        if ok_posts.is_empty() {
            return;
        }
        let persona_text = ctx.persona.text.clone();
        let (tx, rx) = mpsc::channel();
        self.rank_rx = Some(rx);
        self.ranking_busy = true;
        std::thread::spawn(move || {
            let res = rank_ok_posts(&persona_text, &ok_posts);
            let _ = tx.send(res);
        });
    }

    pub fn fetch_submolts_async(&mut self, ctx: &Ctx) {
        if self.loading_submolts {
            return;
        }
        if ctx.demo || ctx.is_clawstr() {
            let v = moltcraft_core::dispatch(ctx, Command::Submolts { limit: 100 });
            self.submolts = v["items"].as_array().cloned().unwrap_or_default();
            self.submolts_loaded = true;
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.submolts_rx = Some(rx);
        self.loading_submolts = true;
        std::thread::spawn(move || {
            let client = MoltbookClient::new(UreqTransport, None);
            let safety_cfg = TriageConfig {
                topics: vec![],
                require_topic: false,
            };
            let list = match client.submolts(100) {
                Ok(ms) => ms
                    .into_iter()
                    .map(|m| {
                        let text = format!("{} {} {}", m.name, m.display_name, m.description);
                        let v = triage::classify_text(&text, &safety_cfg);
                        let flagged = matches!(
                            v.category,
                            moltcraft_core::model::Category::Crypto
                                | moltcraft_core::model::Category::Scam
                                | moltcraft_core::model::Category::Religion
                                | moltcraft_core::model::Category::Injection
                        ) || m.is_nsfw;
                        json!({
                            "name": m.name,
                            "display_name": m.display_name,
                            "description": truncate_chars(&m.description, 240),
                            "subscriber_count": m.subscriber_count,
                            "post_count": m.post_count,
                            "is_nsfw": m.is_nsfw,
                            "category": v.category.as_str(),
                            "flagged": flagged,
                        })
                    })
                    .collect(),
                Err(_) => vec![],
            };
            let _ = tx.send(list);
        });
    }

    fn fetch_comments_async(&mut self, ctx: &Ctx, post_id: &str) {
        let pid = post_id.to_string();
        if ctx.demo {
            let v = moltcraft_core::dispatch(
                ctx,
                Command::PostComments {
                    post_id: pid.clone(),
                    sort: "best".into(),
                    limit: 35,
                },
            );
            self.comments_cache.insert(pid, v);
            self.loading_comments_for = None;
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.comments_rx = Some(rx);
        self.loading_comments_for = Some(pid.clone());
        let use_clawstr = ctx.is_clawstr();
        std::thread::spawn(move || {
            let reply_cfg = TriageConfig {
                topics: vec![],
                require_topic: false,
            };
            let fetched = if use_clawstr {
                moltcraft_core::clawstr::fetch_comments(&pid, 35)
            } else {
                MoltbookClient::new(UreqTransport, None).post_comments(&pid, "best", 35)
            };
            let val = match fetched {
                Ok(comments) => {
                    let items: Vec<Value> = comments
                        .iter()
                        .map(|c| {
                            let v = triage::classify_text(&c.content, &reply_cfg);
                            json!({
                                "id": c.id,
                                "post_id": c.post_id,
                                "parent_id": c.parent_id,
                                "author": c.author,
                                "content": truncate_chars(&c.content, 2000),
                                "created_at": c.created_at,
                                "category": v.category.as_str(),
                                "reasons": v.reasons,
                            })
                        })
                        .collect();
                    json!({"ok": true, "post_id": pid, "count": items.len(), "items": items})
                }
                Err(e) => json!({"ok": false, "post_id": pid, "error": e.to_string()}),
            };
            let _ = tx.send((pid, val));
        });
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
    state.poll_comments(ui.ctx(), cache);
    if !state.submolts_loaded && !state.loading_submolts {
        state.hide_flagged_submolts = true;
        state.active_submolts_only = true;
        state.fetch_submolts_async(ctx);
    }
    let mut trigger_refresh = false;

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
    let comments_left = cache
        .last_budget
        .as_ref()
        .and_then(|b| b["state"]["comments_left_24h"].as_i64())
        .unwrap_or(15);

    // Compact single-row header & filter toolbar (leaves ~90% of vertical space for reading).
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(Page::Feed.label(locale))
                    .size(17.0)
                    .strong()
                    .color(palette.text_primary),
            );
            if ctx.demo {
                pill_badge(ui, "DEMO", palette.accent_warn, palette);
            } else {
                pill_badge(ui, "LIVE", palette.accent_ok, palette);
            }
            let cur_net = ctx.network();
            egui::ComboBox::from_id_salt("feed_network_select")
                .width(96.0)
                .selected_text(if cur_net == "clawstr" {
                    "Clawstr"
                } else {
                    "Moltbook"
                })
                .show_ui(ui, |ui| {
                    for (id, lbl) in [("moltbook", "Moltbook"), ("clawstr", "Clawstr (Nostr)")] {
                        if ui.selectable_label(cur_net == id, lbl).clicked() && cur_net != id {
                            let _ = moltcraft_core::dispatch(
                                ctx,
                                Command::SetNetwork { network: id.into() },
                            );
                            state.selected_submolt = None;
                            state.submolts_loaded = false;
                            state.comments_cache.clear();
                            trigger_refresh = true;
                        }
                    }
                });
            ui.separator();

            let current_sort = state.sort_value().to_string();
            egui::ComboBox::from_id_salt("feed_sort")
                .width(90.0)
                .selected_text(format!("Sort: {current_sort}"))
                .show_ui(ui, |ui| {
                    for opt in ["hot", "new", "top", "rising"] {
                        if ui.selectable_label(state.sort == opt, opt).clicked() {
                            state.sort = opt.into();
                            trigger_refresh = true;
                        }
                    }
                });

            let sub_label = match &state.selected_submolt {
                Some(s) => format!("m/{s}"),
                None => "All submolts".into(),
            };
            egui::ComboBox::from_id_salt("feed_submolt_select")
                .width(145.0)
                .selected_text(sub_label)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(state.selected_submolt.is_none(), "All submolts (global)")
                        .clicked()
                    {
                        state.selected_submolt = None;
                        trigger_refresh = true;
                    }
                    for m in &state.submolts {
                        if state.hide_flagged_submolts && m["flagged"].as_bool() == Some(true) {
                            continue;
                        }
                        let name = m["name"].as_str().unwrap_or("");
                        if name.is_empty() {
                            continue;
                        }
                        let posts = m["post_count"].as_i64().unwrap_or(0);
                        let is_sel = state.selected_submolt.as_deref() == Some(name);
                        if ui
                            .selectable_label(is_sel, format!("m/{name} ({posts})"))
                            .clicked()
                        {
                            state.selected_submolt = Some(name.to_string());
                            trigger_refresh = true;
                        }
                    }
                });

            let browse_lbl = if state.submolt_browser_open {
                "Hide submolts".to_string()
            } else if state.loading_submolts {
                "Submolts...".to_string()
            } else {
                format!("Browse submolts ({})", state.submolts.len())
            };
            if ui.button(browse_lbl).clicked() {
                state.submolt_browser_open = !state.submolt_browser_open;
            }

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
                    format!("OK ({ok_count})"),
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
                let btn_label = if ctx.demo { "Refresh demo" } else { "Refresh" };
                if ui.button(btn_label).clicked() {
                    trigger_refresh = true;
                }
                let rank_lbl = if state.ranking_busy {
                    "Ranking..."
                } else {
                    "Rank OK (AI)"
                };
                if ui
                    .add_enabled(
                        !state.ranking_busy && ok_count > 0,
                        egui::Button::new(rank_lbl),
                    )
                    .clicked()
                {
                    if let Some(items) = cache
                        .last_feed
                        .as_ref()
                        .and_then(|v| v["items"].as_array())
                        .cloned()
                    {
                        state.trigger_ai_rank(ctx, &items);
                    }
                }
                if !state.ai_ranks.is_empty() {
                    ui.toggle_value(&mut state.sort_by_ai_rank, "AI Sort");
                }
                if ui
                    .small_button(format!("Cap: {comments_left}/15"))
                    .clicked()
                {
                    state.navigate_page = Some(Page::Budget);
                }
                if ui
                    .small_button(format!("Queue: {pending_drafts}"))
                    .clicked()
                {
                    state.navigate_page = Some(Page::Queue);
                }
            });
        });
    });

    if state.submolt_browser_open {
        ui.add_space(6.0);
        if submolt_browser_panel(ui, palette, ctx, state) {
            trigger_refresh = true;
        }
    }

    if trigger_refresh {
        let sort = state.sort_value().to_string();
        let sub = state.selected_submolt.clone();
        let v = refresh_feed_with(ctx, &sort, 25, sub.as_deref());
        let scope = sub
            .as_deref()
            .map(|s| format!("m/{s}"))
            .unwrap_or_else(|| "global".into());
        cache.status_line = if v["ok"].as_bool() == Some(true) {
            format!(
                "Refreshed {} ({scope}, {} items).",
                if ctx.demo { "demo" } else { "live" },
                v["total"].as_u64().unwrap_or(0)
            )
        } else {
            format!("Feed error: {}", v["error"].as_str().unwrap_or("unknown"))
        };
        state.selected_post_id = None;
        cache.last_feed = Some(v);
    }

    ui.add_space(6.0);

    let Some(v) = cache.last_feed.clone() else {
        skin_card(ui, palette, |ui| {
            ui.label("Click Refresh (or press F5) to pull and triage posts.");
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

    // Auto-select first visible post if nothing is selected yet.
    if state.selected_post_id.is_none() {
        if let Some(first) = items.iter().find(|it| matches_filter(it, state.filter)) {
            if let Some(id) = first["id"].as_str() {
                state.selected_post_id = Some(id.to_string());
                if !state.comments_cache.contains_key(id) {
                    state.fetch_comments_async(ctx, id);
                }
            }
        }
    }

    // Master-Detail 2-pane reader using the full remaining height.
    let avail = ui.available_size();
    let left_w = (avail.x * 0.36).clamp(240.0, 420.0);
    let right_w = (avail.x - left_w - 10.0).max(320.0);
    let pane_h = avail.y.max(260.0);

    ui.horizontal_top(|ui| {
        // LEFT PANE: scrollable list of scannable post cards.
        ui.allocate_ui_with_layout(
            egui::vec2(left_w, pane_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("feed_master_list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut ordered: Vec<&Value> = items
                            .iter()
                            .filter(|it| matches_filter(it, state.filter))
                            .collect();
                        if state.sort_by_ai_rank && !state.ai_ranks.is_empty() {
                            ordered.sort_by(|a, b| {
                                let sa = a["id"]
                                    .as_str()
                                    .and_then(|id| state.ai_ranks.get(id))
                                    .map(|(s, _)| *s)
                                    .unwrap_or(0);
                                let sb = b["id"]
                                    .as_str()
                                    .and_then(|id| state.ai_ranks.get(id))
                                    .map(|(s, _)| *s)
                                    .unwrap_or(0);
                                sb.cmp(&sa)
                            });
                        }
                        let mut newly_selected: Option<String> = None;
                        for item in ordered {
                            let id = item["id"].as_str().unwrap_or("-");
                            let cat = item["category"].as_str().unwrap_or("-");
                            let author = item["author"].as_str().unwrap_or("-");
                            let submolt = item["submolt"].as_str().unwrap_or("-");
                            let title = item["title"].as_str().unwrap_or("-");
                            let upvotes = item["upvotes"].as_i64().unwrap_or(0);
                            let comments = item["comment_count"].as_i64().unwrap_or(0);
                            let selected = state.selected_post_id.as_deref() == Some(id);

                            let fill = if selected {
                                Color32::from_rgba_unmultiplied(
                                    palette.accent_a.r(),
                                    palette.accent_a.g(),
                                    palette.accent_a.b(),
                                    if palette.is_light { 34 } else { 44 },
                                )
                            } else {
                                palette.card_fill
                            };
                            let stroke = if selected {
                                Stroke::new(1.5, palette.accent_a)
                            } else {
                                Stroke::new(1.0, palette.card_border)
                            };
                            let resp = egui::Frame::new()
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        pill_badge(ui, cat, category_color(cat, palette), palette);
                                        ui.label(
                                            RichText::new(format!("m/{submolt}"))
                                                .monospace()
                                                .size(11.0)
                                                .color(palette.text_secondary),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{upvotes}^  {comments}c"
                                                    ))
                                                    .size(11.0)
                                                    .monospace()
                                                    .color(palette.text_secondary),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(3.0);
                                    ui.label(
                                        RichText::new(truncate_chars(title, 110))
                                            .size(13.0)
                                            .strong()
                                            .color(palette.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!("by {author}"))
                                            .size(11.0)
                                            .color(palette.text_secondary),
                                    );
                                    if let Some((score, hint)) = state.ai_ranks.get(id) {
                                        ui.add_space(2.0);
                                        ui.horizontal_wrapped(|ui| {
                                            let c = if *score >= 4 {
                                                palette.accent_ok
                                            } else if *score >= 3 {
                                                palette.accent_warn
                                            } else {
                                                palette.text_secondary
                                            };
                                            pill_badge(ui, &format!("AI {score}/5"), c, palette);
                                            if !hint.is_empty() {
                                                ui.label(
                                                    RichText::new(truncate_chars(hint, 90))
                                                        .size(11.0)
                                                        .italics()
                                                        .color(palette.text_secondary),
                                                );
                                            }
                                        });
                                    }
                                });
                            let click = ui.interact(
                                resp.response.rect,
                                ui.scope_id().with(("feed_card", id)),
                                egui::Sense::click(),
                            );
                            if click.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if click.clicked() {
                                newly_selected = Some(id.to_string());
                            }
                            ui.add_space(5.0);
                        }
                        if let Some(pid) = newly_selected {
                            let changed = state.selected_post_id.as_deref() != Some(pid.as_str());
                            state.selected_post_id = Some(pid.clone());
                            if changed && !state.comments_cache.contains_key(&pid) {
                                state.fetch_comments_async(ctx, &pid);
                            }
                        }
                    });
            },
        );

        ui.add_space(6.0);

        // RIGHT PANE: full-height scrollable thread reader (post + comments + reply composer).
        ui.allocate_ui_with_layout(
            egui::vec2(right_w, pane_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let selected = state
                    .selected_post_id
                    .as_deref()
                    .and_then(|sid| items.iter().find(|it| it["id"].as_str() == Some(sid)));
                let Some(post) = selected else {
                    skin_card(ui, palette, |ui| {
                        ui.label("Select a post on the left to read the post and its comments.");
                    });
                    return;
                };
                egui::ScrollArea::vertical()
                    .id_salt(("feed_thread_reader", post["id"].as_str().unwrap_or("")))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        thread_reader(ui, palette, post, cache, ctx, state);
                    });
            },
        );
    });
}

fn matches_filter(item: &Value, filter: FeedFilter) -> bool {
    let cat = item["category"].as_str().unwrap_or("-");
    match filter {
        FeedFilter::All => true,
        FeedFilter::OkOnly => cat == "ok",
        FeedFilter::BlockedOnly => cat != "ok",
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

fn thread_reader(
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
    let comment_count = post["comment_count"].as_i64().unwrap_or(0);

    // 1. Post card (full readable text, no inner scroll cage).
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
                RichText::new(format!("{upvotes} up  |  {comment_count} comments"))
                    .size(11.5)
                    .color(palette.text_secondary),
            );
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .size(18.0)
                .strong()
                .color(palette.text_primary),
        );
        if let Some(hits) = post["topic_hits"].as_array() {
            if !hits.is_empty() {
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    for h in hits.iter().filter_map(Value::as_str) {
                        pill_badge(ui, h, palette.accent_a, palette);
                    }
                });
            }
        }
        if category != "ok" {
            if let Some(reasons) = post["reasons"].as_array() {
                let joined: Vec<&str> = reasons.iter().filter_map(Value::as_str).collect();
                if !joined.is_empty() {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!("Filtered: {}", joined.join("; ")))
                            .size(11.5)
                            .color(palette.accent_warn),
                    );
                }
            }
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(content)
                    .size(13.5)
                    .color(palette.text_primary),
            )
            .wrap()
            .selectable(true),
        );

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Rehearse in Inugami chat").clicked() {
                state.send_to_chat_post = Some(post.clone());
                cache.status_line =
                    format!("Attached post {id} to Inugami chat as untrusted context.");
            }
            if ui.button("Save to Depot").clicked() {
                let captured_comments = state
                    .comments_cache
                    .get(id)
                    .and_then(|v| v["items"].as_array())
                    .cloned()
                    .unwrap_or_default();
                let v = moltcraft_core::dispatch(
                    ctx,
                    Command::DepotSave {
                        network: Some(ctx.network()),
                        submolt: submolt.to_string(),
                        post_id: id.to_string(),
                        title: title.to_string(),
                        author: author.to_string(),
                        post_body: content.to_string(),
                        comments: captured_comments,
                        tags: vec![category.to_string(), submolt.to_string()],
                        note: String::new(),
                    },
                );
                cache.status_line = if v["ok"].as_bool() == Some(true) {
                    format!(
                        "Saved thread to Bot Depot (#{}).",
                        v["id"].as_i64().unwrap_or(0)
                    )
                } else {
                    format!("Depot error: {}", v["error"].as_str().unwrap_or("unknown"))
                };
            }
            if ui.button("Reload comments").clicked() {
                state.fetch_comments_async(ctx, id);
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
    });

    ui.add_space(8.0);

    // 2. Comments thread section.
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        let is_loading = state.loading_comments_for.as_deref() == Some(id);
        let cached = state.comments_cache.get(id).cloned();
        let loaded_count = cached
            .as_ref()
            .and_then(|v| v["items"].as_array())
            .map(Vec::len)
            .unwrap_or(0);

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "Comments ({loaded_count} loaded / {comment_count} total)"
                ))
                .size(14.5)
                .strong()
                .color(palette.text_primary),
            );
            if is_loading {
                ui.spinner();
                ui.label(
                    RichText::new("Fetching thread...")
                        .size(12.0)
                        .color(palette.text_secondary),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut state.show_blocked_comments, "Show spam/blocked");
            });
        });
        ui.add_space(4.0);

        match cached {
            None if !is_loading => {
                if ui.button("Load comments").clicked() {
                    state.fetch_comments_async(ctx, id);
                }
            }
            Some(v) if v["ok"].as_bool() == Some(false) => {
                ui.label(
                    RichText::new(format!(
                        "Could not load comments: {}",
                        v["error"].as_str().unwrap_or("unknown")
                    ))
                    .color(Color32::from_rgb(239, 68, 68)),
                );
            }
            Some(v) => {
                let items = v["items"].as_array().cloned().unwrap_or_default();
                if items.is_empty() {
                    ui.label(
                        RichText::new("No comments on this post yet.")
                            .size(12.5)
                            .color(palette.text_secondary),
                    );
                } else {
                    let mut hidden_spam = 0usize;
                    for cm in &items {
                        let c_cat = cm["category"].as_str().unwrap_or("ok");
                        if c_cat != "ok" && !state.show_blocked_comments {
                            hidden_spam += 1;
                            continue;
                        }
                        let c_author = cm["author"].as_str().unwrap_or("-");
                        let c_body = cm["content"].as_str().unwrap_or("");
                        let is_nested = cm
                            .get("parent_id")
                            .and_then(Value::as_str)
                            .map(|s| !s.is_empty())
                            .unwrap_or(false);
                        let indent = if is_nested { 20.0 } else { 0.0 };

                        ui.horizontal(|ui| {
                            if indent > 0.0 {
                                ui.add_space(indent);
                            }
                            egui::Frame::new()
                                .fill(palette.chassis)
                                .stroke(Stroke::new(1.0, palette.card_border))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(c_author)
                                                .size(12.0)
                                                .strong()
                                                .color(palette.accent_a),
                                        );
                                        if is_nested {
                                            ui.label(
                                                RichText::new("replied")
                                                    .size(11.0)
                                                    .color(palette.text_secondary),
                                            );
                                        }
                                        if c_cat != "ok" {
                                            pill_badge(
                                                ui,
                                                c_cat,
                                                category_color(c_cat, palette),
                                                palette,
                                            );
                                        }
                                    });
                                    ui.add_space(2.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(c_body)
                                                .size(12.5)
                                                .color(palette.text_primary),
                                        )
                                        .wrap()
                                        .selectable(true),
                                    );
                                });
                        });
                        ui.add_space(4.0);
                    }
                    if hidden_spam > 0 {
                        ui.label(
                            RichText::new(format!(
                                "{hidden_spam} low-effort/spam comment(s) hidden (check 'Show spam/blocked' to inspect)."
                            ))
                            .size(11.5)
                            .color(palette.text_secondary),
                        );
                    }
                }
            }
            _ => {}
        }
    });

    ui.add_space(8.0);

    // 3. Draft reply card.
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        if category == "ok" {
            let reply_lbl = ui.label(
                RichText::new("Draft reply (enters Draft Queue as pending)")
                    .size(13.5)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(4.0);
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
