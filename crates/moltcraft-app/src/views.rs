use crate::feed_ui::{feed_view, FeedUiState};
use crate::queue_ui::{queue_view, QueueUiState};
use crate::shell::{AppLocale, Page};
use eframe::egui;
use moltcraft_core::{dispatch, Command, Ctx};
use serde_json::Value;

#[derive(Default)]
pub struct UiCache {
    pub last_feed: Option<Value>,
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
    refresh_feed_with(ctx, "hot", 25)
}

pub fn refresh_feed_with(ctx: &Ctx, sort: &str, limit: u32) -> Value {
    dispatch(
        ctx,
        Command::Feed {
            sort: sort.into(),
            limit,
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

pub fn central_page(
    ui: &mut egui::Ui,
    page: Page,
    locale: AppLocale,
    cache: &mut UiCache,
    ctx: &Ctx,
    feed_ui: &mut FeedUiState,
    queue_ui: &mut QueueUiState,
) {
    match page {
        Page::Feed => feed_view(ui, locale, cache, ctx, feed_ui),
        Page::Budget => budget_view(ui, locale, cache, ctx),
        Page::Queue => queue_view(ui, locale, cache, ctx, queue_ui),
        Page::Inspirations => inspire_view(ui, locale, cache, ctx),
        Page::Settings => {
            ui.label("Settings render from main.");
        }
    }
}

fn budget_view(ui: &mut egui::Ui, locale: AppLocale, cache: &mut UiCache, ctx: &Ctx) {
    ui.heading(Page::Budget.label(locale));
    if ui.button("Refresh budget").clicked() {
        cache.last_budget = Some(refresh_budget(ctx));
    }
    let Some(v) = &cache.last_budget else {
        ui.label("Click Refresh budget to load current send caps and cooldowns.");
        return;
    };
    let st = &v["state"];
    let caps = &v["caps"];
    let killed = v["killed"].as_bool().unwrap_or(false);
    let live = v["live_sends"].as_bool().unwrap_or(false);

    ui.separator();
    egui::Grid::new("budget_grid").striped(true).show(ui, |ui| {
        ui.strong("Kill switch");
        ui.label(if killed { "ENGAGED (all sends blocked)" } else { "off" });
        ui.end_row();

        ui.strong("Live sends");
        ui.label(if live { "ENABLED (approved drafts)" } else { "dry-run only" });
        ui.end_row();

        ui.strong("Comments (24h)");
        ui.label(format!(
            "{} used / {} cap ({} remaining)",
            st["comments_used_24h"].as_i64().unwrap_or(0),
            caps["comments_per_day"].as_i64().unwrap_or(15),
            st["comments_left_24h"].as_i64().unwrap_or(0),
        ));
        ui.end_row();

        ui.strong("Post cooldown");
        ui.label(format!(
            "{}s wait (cap: {}s)",
            st["post_wait_secs"].as_i64().unwrap_or(0),
            caps["post_gap_secs"].as_i64().unwrap_or(7200),
        ));
        ui.end_row();

        ui.strong("Comment cooldown");
        ui.label(format!(
            "{}s wait (cap: {}s)",
            st["comment_wait_secs"].as_i64().unwrap_or(0),
            caps["comment_gap_secs"].as_i64().unwrap_or(60),
        ));
        ui.end_row();

        ui.strong("429 penalty window");
        ui.label(format!(
            "{}s remaining",
            st["penalty_wait_secs"].as_i64().unwrap_or(0)
        ));
        ui.end_row();
    });
}

fn inspire_view(ui: &mut egui::Ui, locale: AppLocale, cache: &mut UiCache, ctx: &Ctx) {
    ui.heading(Page::Inspirations.label(locale));
    ui.horizontal_wrapped(|ui| {
        let default_src = if ctx.demo { "demo" } else { "hn" };
        if ui.button(format!("Fetch ({default_src})")).clicked() {
            let v = refresh_inspire(ctx, default_src);
            cache.status_line = bus_status(&v);
            cache.last_inspire = Some(v);
        }
        if !ctx.demo && ui.button("Load local notes (inspiration/)").clicked() {
            let v = refresh_inspire(ctx, "notes");
            cache.status_line = bus_status(&v);
            cache.last_inspire = Some(v);
        }
        if ui.button("Load demo fixtures").clicked() {
            let v = refresh_inspire(ctx, "demo");
            cache.status_line = bus_status(&v);
            cache.last_inspire = Some(v);
        }
    });

    let Some(v) = &cache.last_inspire else {
        ui.label("Fetch HN front page, local notes, or demo inspirations.");
        return;
    };
    if v["ok"].as_bool() != Some(true) {
        ui.label(format!(
            "Error: {}",
            v["error"].as_str().unwrap_or("unknown")
        ));
        return;
    }
    let Some(items) = v["items"].as_array() else {
        return;
    };
    ui.label(format!(
        "Source: {} ({} items)",
        v["source"].as_str().unwrap_or("-"),
        items.len()
    ));
    ui.separator();
    egui::ScrollArea::vertical()
        .id_salt("inspire_list_scroll")
        .show(ui, |ui| {
            for item in items {
                let title = item["title"].as_str().unwrap_or("-");
                let domain = item["domain"].as_str().unwrap_or("");
                let points = item["points"].as_i64().unwrap_or(0);
                let comments = item["comments"].as_i64().unwrap_or(0);
                let note = item["note"].as_str().unwrap_or("");
                ui.strong(title);
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(item["id"].as_str().unwrap_or("-"));
                    if !domain.is_empty() {
                        ui.label(format!("({domain})"));
                    }
                    if points > 0 || comments > 0 {
                        ui.label(format!("{points} pts, {comments} comments"));
                    }
                });
                if !note.is_empty() {
                    ui.label(moltcraft_core::triage::truncate_chars(note, 200));
                }
                ui.separator();
            }
        });
}
