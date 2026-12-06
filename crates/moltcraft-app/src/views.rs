use crate::shell::{AppLocale, Page};
use craft_ai_ui::LlmSettingsPanel;
use craft_biz_ui::skins::{skin_settings_card, SkinState};
use eframe::egui;
use moltcraft_core::{Command, Ctx};
use serde_json::Value;

#[derive(Default)]
pub struct UiCache {
    pub last_feed: Option<Value>,
    pub last_budget: Option<Value>,
    pub last_queue: Option<Value>,
    pub last_inspire: Option<Value>,
    pub status_line: String,
}

pub fn refresh_feed(ctx: &Ctx) -> Value {
    moltcraft_core::dispatch(
        ctx,
        Command::Feed {
            sort: "hot".into(),
            limit: 25,
        },
    )
}

pub fn refresh_budget(ctx: &Ctx) -> Value {
    moltcraft_core::dispatch(ctx, Command::Budget)
}

pub fn refresh_queue(ctx: &Ctx) -> Value {
    moltcraft_core::dispatch(ctx, Command::QueueList { status: None })
}

pub fn refresh_inspire(ctx: &Ctx) -> Value {
    moltcraft_core::dispatch(ctx, Command::Inspire { source: "demo".into() })
}

fn ok_label(v: &Value) -> &'static str {
    if v["ok"].as_bool() == Some(true) {
        "ok"
    } else {
        "error"
    }
}

pub fn central_page(ui: &mut egui::Ui, page: Page, locale: AppLocale, cache: &UiCache) {
    match page {
        Page::Feed => feed_view(ui, locale, cache),
        Page::Budget => budget_view(ui, locale, cache),
        Page::Queue => queue_view(ui, locale, cache),
        Page::Inspirations => inspire_view(ui, locale, cache),
        Page::Settings => {
            ui.label("Settings render from main (appearance + LLM tabs).");
        }
    }
}

pub fn settings_page(
    ui: &mut egui::Ui,
    locale: AppLocale,
    cache: &UiCache,
    skin: &mut SkinState,
    llm: &mut LlmSettingsPanel,
    tab: &mut usize,
) {
    ui.heading(Page::Settings.label(locale));
    ui.label(format!("UI language: {}", locale.label()));
    ui.horizontal_wrapped(|ui| {
        let labels = ["Appearance", "Moltbook", "LLM"];
        for (i, name) in labels.iter().enumerate() {
            if ui.selectable_label(*tab == i, *name).clicked() {
                *tab = i;
            }
        }
    });
    ui.separator();
    match *tab {
        0 => {
            skin_settings_card(ui, skin);
            ui.add_space(8.0);
            ui.label(if locale == AppLocale::Deutsch {
                "Skins werden in %LOCALAPPDATA%\\moltcraft\\skin.json gespeichert."
            } else {
                "Skins persist under %LOCALAPPDATA%\\moltcraft\\skin.json."
            });
        }
        1 => moltbook_settings(ui, locale),
        _ => llm.show(ui),
    }
    ui.separator();
    ui.label("Last bus status:");
    let mut text = cache.status_line.clone();
    ui.add(egui::TextEdit::multiline(&mut text).interactive(false));
}

fn moltbook_settings(ui: &mut egui::Ui, locale: AppLocale) {
    ui.heading("Moltbook connection");
    ui.label(if locale == AppLocale::Deutsch {
        "Live-Modus: API-Schluessel in credentials.json oder MOLTBOOK_API_KEY. Kein Auto-Senden in v0.1."
    } else {
        "Live mode: API key in credentials.json or MOLTBOOK_API_KEY. No auto-send in v0.1."
    });
    ui.label("Verification challenges surface here for human action only (not implemented in GUI yet).");
    ui.label("Demo mode ignores network; toggle on next launch via ui.json demo flag.");
}

fn feed_view(ui: &mut egui::Ui, locale: AppLocale, cache: &UiCache) {
    ui.heading(Page::Feed.label(locale));
    ui.label(&cache.status_line);
    let Some(v) = &cache.last_feed else {
        ui.label("Run File > Refresh feed to load the demo triage table.");
        return;
    };
    ui.label(format!("Feed status: {}", ok_label(v)));
    let Some(items) = v["items"].as_array() else {
        return;
    };
    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Grid::new("feed_grid").show(ui, |ui| {
            ui.label("ID");
            ui.label("Category");
            ui.label("Title");
            ui.end_row();
            for item in items {
                ui.monospace(item["id"].as_str().unwrap_or("-"));
                ui.label(item["category"].as_str().unwrap_or("-"));
                ui.label(item["title"].as_str().unwrap_or("-"));
                ui.end_row();
            }
        });
    });
}

fn budget_view(ui: &mut egui::Ui, locale: AppLocale, cache: &UiCache) {
    ui.heading(Page::Budget.label(locale));
    let Some(v) = &cache.last_budget else {
        ui.label("Open Commands > Show budget or select this page after a refresh.");
        return;
    };
    let mut text = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
    ui.add(
        egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .desired_rows(16)
            .interactive(false),
    );
}

fn queue_view(ui: &mut egui::Ui, locale: AppLocale, cache: &UiCache) {
    ui.heading(Page::Queue.label(locale));
    ui.label("Approve and send drafts from the CLI or MCP in v0.1; the table lists local rows.");
    let Some(v) = &cache.last_queue else {
        ui.label("No queue snapshot yet.");
        return;
    };
    let mut text = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
    ui.add(
        egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .desired_rows(12)
            .interactive(false),
    );
}

fn inspire_view(ui: &mut egui::Ui, locale: AppLocale, cache: &UiCache) {
    ui.heading(Page::Inspirations.label(locale));
    let Some(v) = &cache.last_inspire else {
        ui.label("Commands > Load demo inspirations to fetch the fixture list.");
        return;
    };
    let mut text = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
    ui.add(
        egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .desired_rows(12)
            .interactive(false),
    );
}
