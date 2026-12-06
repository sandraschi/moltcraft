use crate::shell::{AppLocale, Page};
use craft_ai_ui::LlmSettingsPanel;
use craft_biz_ui::skins::{skin_settings_card, SkinState};
use eframe::egui;
use moltcraft_core::{dispatch, Command, Ctx, default_data_dir};
use serde_json::{json, Value};
use std::path::Path;

#[derive(Default)]
pub struct UiCache {
    pub last_feed: Option<Value>,
    pub last_budget: Option<Value>,
    pub last_queue: Option<Value>,
    pub last_inspire: Option<Value>,
    pub status_line: String,
}

#[derive(Default)]
pub struct QueueUiState {
    pub selected_id: i64,
    pub verify_answer: String,
}

#[derive(Default)]
pub struct MoltbookUiState {
    pub live_sends: bool,
    pub verify_answer: String,
    pub verify_draft_id: i64,
    /// Cleared after save; never shown back in the UI.
    pub api_key_draft: String,
    pub last_agent_status: Option<Value>,
}

pub struct SettingsDraw<'a> {
    pub locale: AppLocale,
    pub cache: &'a mut UiCache,
    pub ctx: &'a Ctx,
    pub skin: &'a mut SkinState,
    pub llm: &'a mut LlmSettingsPanel,
    pub tab: &'a mut usize,
    pub moltbook: &'a mut MoltbookUiState,
    pub demo_on_next_launch: &'a mut bool,
    pub on_save_demo_flag: &'a mut bool,
}

fn bus_status(v: &Value) -> String {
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

fn run_bus(ctx: &Ctx, cmd: Command, cache: &mut UiCache) {
    let v = dispatch(ctx, cmd);
    cache.status_line = bus_status(&v);
}

fn refresh_queue_cache(ctx: &Ctx, cache: &mut UiCache) {
    cache.last_queue = Some(refresh_queue(ctx));
}

fn write_credentials_file(data_dir: &Path, api_key: &str) -> Result<(), String> {
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return Err("API key is empty".into());
    }
    std::fs::create_dir_all(data_dir).map_err(|e| format!("create data dir: {e}"))?;
    let path = data_dir.join("credentials.json");
    let text = serde_json::to_string_pretty(&json!({ "api_key": trimmed }))
        .map_err(|e| format!("encode credentials: {e}"))?;
    std::fs::write(&path, text).map_err(|e| format!("write credentials: {e}"))?;
    Ok(())
}

fn clear_credentials_file(data_dir: &Path) -> Result<(), String> {
    let path = data_dir.join("credentials.json");
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("remove credentials: {e}"))?;
    }
    Ok(())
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

pub fn central_page(
    ui: &mut egui::Ui,
    page: Page,
    locale: AppLocale,
    cache: &mut UiCache,
    ctx: &Ctx,
    queue_ui: &mut QueueUiState,
) {
    match page {
        Page::Feed => feed_view(ui, locale, cache, ctx.demo),
        Page::Budget => budget_view(ui, locale, cache),
        Page::Queue => queue_view(ui, locale, cache, ctx, queue_ui),
        Page::Inspirations => inspire_view(ui, locale, cache),
        Page::Settings => {
            ui.label("Settings render from main (appearance + LLM + Moltbook tabs).");
        }
    }
}

pub fn settings_page(ui: &mut egui::Ui, draw: &mut SettingsDraw<'_>) {
    ui.heading(Page::Settings.label(draw.locale));
    ui.label(format!("UI language: {}", draw.locale.label()));
    ui.horizontal_wrapped(|ui| {
        let labels = ["Appearance", "Moltbook", "LLM"];
        for (i, name) in labels.iter().enumerate() {
            if ui.selectable_label(*draw.tab == i, *name).clicked() {
                *draw.tab = i;
            }
        }
    });
    ui.separator();
    match *draw.tab {
        0 => {
            skin_settings_card(ui, draw.skin);
            ui.add_space(8.0);
            ui.label(if draw.locale == AppLocale::Deutsch {
                "Skins werden in %LOCALAPPDATA%\\moltcraft\\skin.json gespeichert."
            } else {
                "Skins persist under %LOCALAPPDATA%\\moltcraft\\skin.json."
            });
        }
        1 => moltbook_settings(
            ui,
            draw.locale,
            draw.cache,
            draw.ctx,
            draw.moltbook,
            draw.demo_on_next_launch,
            draw.on_save_demo_flag,
        ),
        _ => draw.llm.show(ui),
    }
    ui.separator();
    ui.label("Last bus status:");
    let mut text = draw.cache.status_line.clone();
    ui.add(egui::TextEdit::multiline(&mut text).interactive(false));
}

fn moltbook_settings(
    ui: &mut egui::Ui,
    locale: AppLocale,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut MoltbookUiState,
    demo_on_next_launch: &mut bool,
    on_save_demo_flag: &mut bool,
) {
    ui.heading("Moltbook connection");
    let data_dir = default_data_dir();
    ui.monospace(format!("Data: {}", data_dir.display()));
    ui.label(if locale == AppLocale::Deutsch {
        "API-Schluessel: credentials.json oder MOLTBOOK_API_KEY (niemals in Logs)."
    } else {
        "API key: credentials.json or MOLTBOOK_API_KEY (never logged)."
    });
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.api_key_draft)
                .password(true)
                .hint_text("Paste Moltbook API key"),
        );
        if ui.button("Save to credentials.json").clicked() {
            match write_credentials_file(&data_dir, &state.api_key_draft) {
                Ok(()) => {
                    state.api_key_draft.clear();
                    cache.status_line = "Credentials saved (re-read on next feed/send).".into();
                }
                Err(e) => cache.status_line = format!("Credentials error: {e}"),
            }
        }
        if ui.button("Clear stored key").clicked() {
            match clear_credentials_file(&data_dir) {
                Ok(()) => cache.status_line = "credentials.json removed.".into(),
                Err(e) => cache.status_line = format!("Clear error: {e}"),
            }
        }
    });

    if ui.checkbox(demo_on_next_launch, "Demo fixtures on next launch (ui.json)").changed() {
        *on_save_demo_flag = true;
    }
    ui.label(if locale == AppLocale::Deutsch {
        "Demo-Modus blockiert Live-Senden. Neustart nach Aenderung."
    } else {
        "Demo mode blocks live sends. Restart the app after changing demo flag."
    });

    ui.separator();
    if ui.button("Check agent / claim status (live)").clicked() {
        let v = dispatch(ctx, Command::AgentStatus);
        cache.status_line = bus_status(&v);
        state.last_agent_status = Some(v);
    }
    if let Some(v) = &state.last_agent_status {
        let mut text = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
        ui.label("Latest agent status (claim step is human-only):");
        ui.add(
            egui::TextEdit::multiline(&mut text)
                .font(egui::TextStyle::Monospace)
                .desired_rows(5)
                .interactive(false),
        );
        if let Some(url) = v.get("claim_url").and_then(Value::as_str) {
            ui.label(format!("claim_url: {url}"));
        }
    }
    ui.separator();
    let st = dispatch(ctx, Command::Status);
    state.live_sends = st.get("live_sends").and_then(Value::as_bool) == Some(true);
    if ui.button("Refresh connection status").clicked() {
        cache.status_line = bus_status(&st);
    }
    ui.label(format!(
        "Mode: {} | api_key: {} | kill: {} | live_sends: {}",
        if st.get("demo").and_then(Value::as_bool) == Some(true) {
            "demo"
        } else {
            "live-capable"
        },
        st.get("api_key").and_then(Value::as_str).unwrap_or("-"),
        st.get("killed").and_then(Value::as_bool) == Some(true),
        st.get("live_sends").and_then(Value::as_bool) == Some(true),
    ));

    ui.horizontal(|ui| {
        let mut live = state.live_sends;
        if ui
            .checkbox(&mut live, "Allow live Moltbook sends (human-approved drafts only)")
            .changed()
        {
            run_bus(ctx, Command::SetLive { on: live }, cache);
            state.live_sends = live;
        }
    });
    ui.label(if locale == AppLocale::Deutsch {
        "Send bleibt Dry-Run solange live_sends aus ist. Freigabe per Draft-Warteschlange."
    } else {
        "Send stays dry-run while live_sends is off. Approve drafts on the Queue page first."
    });

    ui.separator();
    ui.heading("Human verification");
    ui.label(if locale == AppLocale::Deutsch {
        "moltcraft loest keine Challenges. Antwort selbst eingeben."
    } else {
        "moltcraft never auto-solves challenges. Enter your answer below."
    });
    pending_verification_panel(
        ui,
        cache,
        ctx,
        &mut state.verify_draft_id,
        &mut state.verify_answer,
    );
}

fn pending_verification_panel(
    ui: &mut egui::Ui,
    cache: &mut UiCache,
    ctx: &Ctx,
    draft_id: &mut i64,
    answer: &mut String,
) {
    if cache.last_queue.is_none() {
        refresh_queue_cache(ctx, cache);
    }
    ui.horizontal(|ui| {
        ui.label("Draft id:");
        ui.add(egui::DragValue::new(draft_id).speed(1));
    });
    if let Some(v) = &cache.last_queue {
        if let Some(items) = v.get("items").and_then(Value::as_array) {
            for item in items {
                let id = item.get("id").and_then(Value::as_i64).unwrap_or(-1);
                let status = item.get("status").and_then(Value::as_str).unwrap_or("");
                if status != "pending_verification" {
                    continue;
                }
                ui.separator();
                ui.label(format!("Draft #{id} awaits verification"));
                if let Some(ch) = item
                    .get("verification_challenge")
                    .and_then(Value::as_str)
                {
                    ui.label("Challenge:");
                    ui.monospace(ch);
                }
            }
        }
    }
    ui.label("Your answer:");
    ui.text_edit_singleline(answer);
    if ui.button("Submit verification answer").clicked() {
        run_bus(
            ctx,
            Command::Verify {
                id: *draft_id,
                answer: answer.clone(),
            },
            cache,
        );
        refresh_queue_cache(ctx, cache);
    }
}

fn feed_view(ui: &mut egui::Ui, locale: AppLocale, cache: &UiCache, demo: bool) {
    ui.heading(Page::Feed.label(locale));
    ui.label(if demo {
        "T2 read-only: demo fixtures (set demo=false in ui.json and restart for live Moltbook)."
    } else {
        "T2 read-only: live Moltbook feed (triage + SQLite; sends stay human-gated)."
    });
    ui.label(&cache.status_line);
    let Some(v) = &cache.last_feed else {
        ui.label(if demo {
            "Run File > Refresh feed to load the demo triage table."
        } else {
            "Run File > Refresh feed to pull and triage the live feed."
        });
        return;
    };
    ui.label(format!("Feed status: {}", ok_label(v)));
    if let Some(counts) = v.get("counts") {
        ui.monospace(format!(
            "Triage: {}",
            serde_json::to_string(counts).unwrap_or_else(|_| "{}".into())
        ));
    }
    if let Some(muted) = v.get("muted").and_then(Value::as_u64) {
        ui.label(format!("Muted authors skipped: {muted}"));
    }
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

fn queue_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut QueueUiState,
) {
    ui.heading(Page::Queue.label(locale));
    ui.label(&cache.status_line);
    ui.horizontal(|ui| {
        if ui.button("Refresh queue").clicked() {
            refresh_queue_cache(ctx, cache);
        }
        ui.label("Approve, send (dry-run or live), or submit verification answers.");
    });
    let Some(v) = cache.last_queue.clone() else {
        ui.label("No queue snapshot yet.");
        return;
    };
    let Some(items) = v.get("items").and_then(Value::as_array) else {
        ui.label("Queue response had no items.");
        return;
    };
    if items.is_empty() {
        ui.label("Queue is empty.");
        return;
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        for item in items {
            let id = item.get("id").and_then(Value::as_i64).unwrap_or(0);
            let status = item.get("status").and_then(Value::as_str).unwrap_or("-");
            let kind = item.get("kind").and_then(Value::as_str).unwrap_or("-");
            let body = item.get("body").and_then(Value::as_str).unwrap_or("");
            let preview = if body.len() > 120 {
                format!("{}...", &body[..120])
            } else {
                body.to_string()
            };
            ui.separator();
            ui.horizontal(|ui| {
                let selected = state.selected_id == id;
                if ui.selectable_label(selected, format!("#{id}")).clicked() {
                    state.selected_id = id;
                }
                ui.label(status);
                ui.label(kind);
            });
            ui.label(preview);
            ui.horizontal(|ui| {
                if ui.button("Approve").clicked() {
                    run_bus(ctx, Command::QueueApprove { id }, cache);
                    refresh_queue_cache(ctx, cache);
                }
                if ui.button("Reject").clicked() {
                    run_bus(ctx, Command::QueueReject { id }, cache);
                    refresh_queue_cache(ctx, cache);
                }
                if ui.button("Send").clicked() {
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
                state.selected_id = id;
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut state.verify_answer);
                    if ui.button("Verify").clicked() {
                        run_bus(
                            ctx,
                            Command::Verify {
                                id,
                                answer: state.verify_answer.clone(),
                            },
                            cache,
                        );
                        refresh_queue_cache(ctx, cache);
                    }
                });
            }
        }
    });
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
