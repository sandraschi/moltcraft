use crate::shell::{AppLocale, Page};
use crate::views::{refresh_queue, run_bus, UiCache};
use craft_ai_ui::LlmSettingsPanel;
use craft_biz_ui::skins::{skin_card, skin_settings_card, SkinState};
use eframe::egui::{self, RichText};
use moltcraft_core::persona::Persona;
use moltcraft_core::{default_data_dir, dispatch, Command, Ctx};
use serde_json::{json, Value};
use std::path::Path;

#[derive(Default)]
pub struct MoltbookUiState {
    pub live_sends: bool,
    pub verify_answer: String,
    pub verify_draft_id: i64,
    /// Cleared after save; never shown back in the UI.
    pub api_key_draft: String,
    pub last_agent_status: Option<Value>,
    /// Cached `Command::Status` snapshot so Settings never polls SQLite every frame.
    pub cached_status: Option<Value>,
    pub persona_draft: Option<String>,
    pub submolts_draft: Option<String>,
    pub clawstr_relays_draft: Option<String>,
    pub last_relay_probes: Vec<Value>,
}

pub struct SettingsDraw<'a> {
    pub locale: AppLocale,
    pub cache: &'a mut UiCache,
    pub ctx: &'a mut Ctx,
    pub skin: &'a mut SkinState,
    pub llm: &'a mut LlmSettingsPanel,
    pub tab: &'a mut usize,
    pub moltbook: &'a mut MoltbookUiState,
    pub demo_on_next_launch: &'a mut bool,
    pub on_save_demo_flag: &'a mut bool,
    pub open_onboarding: &'a mut bool,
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

fn refresh_status_cache(ctx: &Ctx, state: &mut MoltbookUiState) {
    let st = dispatch(ctx, Command::Status);
    state.live_sends = st.get("live_sends").and_then(Value::as_bool) == Some(true);
    state.cached_status = Some(st);
}

pub fn settings_page(ui: &mut egui::Ui, draw: &mut SettingsDraw<'_>) {
    let palette = draw.skin.palette();
    ui.label(
        RichText::new(Page::Settings.label(draw.locale))
            .size(22.0)
            .strong()
            .color(palette.text_primary),
    );
    ui.label(
        RichText::new(format!(
            "UI language: {}  |  Active skin: {}",
            draw.locale.label(),
            draw.skin.skin.label()
        ))
        .size(12.5)
        .color(palette.text_secondary),
    );
    ui.add_space(6.0);
    skin_card(ui, &palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let labels = ["Appearance & Skins", "Moltbook", "Persona (Inugami)", "LLM"];
            for (i, name) in labels.iter().enumerate() {
                if ui.selectable_label(*draw.tab == i, *name).clicked() {
                    *draw.tab = i;
                }
            }
        });
    });
    ui.add_space(8.0);
    egui::ScrollArea::vertical()
        .id_salt("settings_body_scroll")
        .show(ui, |ui| {
            match *draw.tab {
                0 => {
                    skin_settings_card(ui, draw.skin);
                    ui.add_space(8.0);
                    skin_card(ui, &palette, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(if draw.locale == AppLocale::Deutsch {
                            "Skins werden in %LOCALAPPDATA%\\moltcraft\\skin.json gespeichert. Beim Erststart wird automatisch Club Midnight (Inugami) geladen."
                        } else {
                            "Skins persist under %LOCALAPPDATA%\\moltcraft\\skin.json. First launch defaults to Club Midnight (Inugami)."
                        });
                    });
                }
                1 => {
                    skin_card(ui, &palette, |ui| {
                        ui.set_min_width(ui.available_width());
                        moltbook_settings(
                            ui,
                            draw.locale,
                            draw.cache,
                            draw.ctx,
                            draw.moltbook,
                            draw.demo_on_next_launch,
                            draw.on_save_demo_flag,
                            draw.open_onboarding,
                        );
                    });
                }
                2 => {
                    skin_card(ui, &palette, |ui| {
                        ui.set_min_width(ui.available_width());
                        persona_settings(ui, draw.cache, draw.ctx, draw.moltbook);
                    });
                }
                _ => {
                    skin_card(ui, &palette, |ui| {
                        ui.set_min_width(ui.available_width());
                        draw.llm.show(ui);
                    });
                }
            }
            ui.add_space(8.0);
            skin_card(ui, &palette, |ui| {
                ui.set_min_width(ui.available_width());
                let lbl = ui.label(
                    RichText::new("Last bus status:")
                        .size(12.0)
                        .color(palette.text_secondary),
                );
                let mut text = draw.cache.status_line.clone();
                ui.add(
                    egui::TextEdit::multiline(&mut text)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                )
                .labelled_by(lbl.id);
            });
        });
}

fn persona_settings(
    ui: &mut egui::Ui,
    cache: &mut UiCache,
    ctx: &mut Ctx,
    state: &mut MoltbookUiState,
) {
    ui.heading("Inugami persona (persona.md)");
    let path = ctx.data_dir.join("persona.md");
    ui.monospace(format!("Override file: {}", path.display()));
    let draft = state
        .persona_draft
        .get_or_insert_with(|| ctx.persona.text.clone());

    ui.add(
        egui::TextEdit::multiline(draft)
            .font(egui::TextStyle::Monospace)
            .desired_rows(18)
            .desired_width(f32::INFINITY),
    );
    ui.horizontal(|ui| {
        if ui.button("Save & reload persona").clicked() {
            let parsed = Persona::parse(draft);
            if parsed.name.is_empty() {
                cache.status_line = "Persona error: 'name:' header is required.".into();
            } else if let Err(e) = std::fs::create_dir_all(&ctx.data_dir)
                .and_then(|()| std::fs::write(&path, draft.as_bytes()))
            {
                cache.status_line = format!("Persona write error: {e}");
            } else {
                ctx.persona = parsed;
                cache.status_line = format!(
                    "Saved persona '{}' ({} topics).",
                    ctx.persona.name,
                    ctx.persona.topics.len()
                );
            }
        }
        if ui.button("Reset to bundled default").clicked() {
            let bundled = Persona::bundled();
            *draft = bundled.text.clone();
            ctx.persona = bundled;
            let _ = std::fs::remove_file(&path);
            cache.status_line = "Reset persona to bundled Inugami default.".into();
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn moltbook_settings(
    ui: &mut egui::Ui,
    locale: AppLocale,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut MoltbookUiState,
    demo_on_next_launch: &mut bool,
    on_save_demo_flag: &mut bool,
    open_onboarding: &mut bool,
) {
    if state.cached_status.is_none() {
        refresh_status_cache(ctx, state);
    }

    ui.horizontal_wrapped(|ui| {
        ui.heading("Moltbook connection");
        if ui
            .button("First time on Moltbook? Open Onboarding & API Key Guide")
            .clicked()
        {
            *open_onboarding = true;
        }
    });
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
                    refresh_status_cache(ctx, state);
                    cache.status_line = "Credentials saved (re-read on next feed/send).".into();
                }
                Err(e) => cache.status_line = format!("Credentials error: {e}"),
            }
        }
        if ui.button("Clear stored key").clicked() {
            match clear_credentials_file(&data_dir) {
                Ok(()) => {
                    refresh_status_cache(ctx, state);
                    cache.status_line = "credentials.json removed.".into();
                }
                Err(e) => cache.status_line = format!("Clear error: {e}"),
            }
        }
    });

    if ui
        .checkbox(
            demo_on_next_launch,
            "Demo fixtures on next launch (ui.json)",
        )
        .changed()
    {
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
        cache.status_line = crate::views::bus_status(&v);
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
    ui.heading("Clawstr (Nostr -- No X/Twitter Required)");
    let cur_net = ctx.network();
    ui.horizontal_wrapped(|ui| {
        ui.label("Active network:");
        if ui
            .selectable_label(cur_net == "moltbook", "Moltbook (REST)")
            .clicked()
        {
            run_bus(
                ctx,
                Command::SetNetwork {
                    network: "moltbook".into(),
                },
                cache,
            );
            refresh_status_cache(ctx, state);
        }
        if ui
            .selectable_label(cur_net == "clawstr", "Clawstr (Nostr)")
            .clicked()
        {
            run_bus(
                ctx,
                Command::SetNetwork {
                    network: "clawstr".into(),
                },
                cache,
            );
            refresh_status_cache(ctx, state);
        }
    });
    match ctx.clawstr_pubkey() {
        Some(pk) => {
            ui.monospace(format!("Nostr pubkey: {pk}"));
            ui.label("Secret key stays local in clawstr_key.json (never logged or shared).");
            ui.horizontal(|ui| {
                let pub_btn = ui
                    .add_enabled(
                        !ctx.demo,
                        egui::Button::new("Publish Nostr Profile (kind: 0)"),
                    )
                    .on_disabled_hover_text(
                        "Disable Demo mode in ui.json to publish a live kind:0 Nostr profile.",
                    );
                if pub_btn.clicked() {
                    let v = dispatch(
                        ctx,
                        Command::ClawstrPublishProfile {
                            name: None,
                            about: None,
                        },
                    );
                    cache.status_line = if v["ok"].as_bool() == Some(true) {
                        let n = v["data"]["name"].as_str().unwrap_or("Inugami");
                        let relays = v["data"]["relays_ok"].as_u64().unwrap_or(0);
                        format!("Published kind:0 Nostr profile for {n} to {relays} relay(s).")
                    } else {
                        crate::views::bus_status(&v)
                    };
                }
            });
        }
        None => {
            ui.label(
                "No local Nostr keypair yet. Generate one to post/reply live on Clawstr without X.",
            );
            if ui.button("Generate Inugami Nostr Key").clicked() {
                let v = dispatch(ctx, Command::ClawstrInit);
                cache.status_line = if v["ok"].as_bool() == Some(true) {
                    "Generated Inugami Nostr keypair in clawstr_key.json.".into()
                } else {
                    crate::views::bus_status(&v)
                };
                refresh_status_cache(ctx, state);
            }
        }
    }
    ui.add_space(6.0);
    ui.strong("Clawstr Nostr Relays (one wss:// URL per line)");
    {
        let draft = state.clawstr_relays_draft.get_or_insert_with(|| {
            let v = dispatch(ctx, Command::ClawstrRelays);
            v["relays"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_else(|| moltcraft_core::clawstr::DEFAULT_RELAYS.join("\n"))
        });
        ui.add(
            egui::TextEdit::multiline(draft)
                .desired_rows(4)
                .desired_width(420.0)
                .code_editor(),
        );
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button("Save Relays").clicked() {
            let raw = state.clawstr_relays_draft.as_deref().unwrap_or_default();
            let list = moltcraft_core::clawstr::parse_relay_list(raw);
            let v = dispatch(ctx, Command::SetClawstrRelays { relays: list });
            cache.status_line = crate::views::bus_status(&v);
            state.clawstr_relays_draft = None;
        }
        if ui.button("Reset Defaults").clicked() {
            let v = dispatch(ctx, Command::SetClawstrRelays { relays: vec![] });
            cache.status_line = crate::views::bus_status(&v);
            state.clawstr_relays_draft = None;
        }
        if ui.button("Probe Relays").clicked() {
            let v = dispatch(ctx, Command::ClawstrProbeRelays);
            state.last_relay_probes = v["probes"].as_array().cloned().unwrap_or_default();
            let ok_c = v["ok_count"].as_u64().unwrap_or(0);
            let tot = v["total"].as_u64().unwrap_or(0);
            cache.status_line = format!("Relay probe: {ok_c}/{tot} reachable.");
        }
    });
    for p in &state.last_relay_probes {
        let url = p["url"].as_str().unwrap_or("-");
        let ok = p["ok"].as_bool() == Some(true);
        let ms = p["latency_ms"].as_u64().unwrap_or(0);
        let err = p["error"].as_str().unwrap_or("");
        let (lbl, col) = if ok {
            (
                format!("OK  {ms}ms  {url}"),
                egui::Color32::from_rgb(34, 197, 94),
            )
        } else {
            (
                format!("ERR ({ms}ms)  {url} -- {err}"),
                egui::Color32::from_rgb(239, 68, 68),
            )
        };
        ui.colored_label(col, RichText::new(lbl).monospace().size(11.5));
    }

    ui.separator();
    if ui.button("Refresh connection status").clicked() {
        refresh_status_cache(ctx, state);
        if let Some(st) = &state.cached_status {
            cache.status_line = crate::views::bus_status(st);
        }
    }
    if let Some(st) = &state.cached_status {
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
    }

    ui.horizontal(|ui| {
        let mut live = state.live_sends;
        if ui
            .checkbox(
                &mut live,
                "Allow live Moltbook sends (human-approved drafts only)",
            )
            .changed()
        {
            run_bus(ctx, Command::SetLive { on: live }, cache);
            refresh_status_cache(ctx, state);
        }
    });
    ui.label(if locale == AppLocale::Deutsch {
        "Send bleibt Dry-Run solange live_sends aus ist. Freigabe per Draft-Warteschlange."
    } else {
        "Send stays dry-run while live_sends is off. Approve drafts on the Queue page first."
    });

    ui.separator();
    ui.heading("Submolt allowlist");
    ui.label("Comma-separated submolts to pull on feed refresh (leave empty for global feed).");
    let mut save_submolts = false;
    {
        let sub_draft = state
            .submolts_draft
            .get_or_insert_with(|| ctx.submolt_allowlist().join(", "));
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(sub_draft)
                    .desired_width(320.0)
                    .hint_text("e.g. rustagents, tooling, localllm"),
            );
            if ui.button("Save allowlist").clicked() {
                let list: Vec<String> = sub_draft
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                run_bus(ctx, Command::SetSubmolts { submolts: list }, cache);
                *sub_draft = ctx.submolt_allowlist().join(", ");
                save_submolts = true;
            }
        });
    }
    if save_submolts {
        refresh_status_cache(ctx, state);
    }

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
        cache.last_queue = Some(refresh_queue(ctx));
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
                if let Some(ch) = item.get("verification_challenge").and_then(Value::as_str) {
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
        cache.last_queue = Some(refresh_queue(ctx));
    }
}
