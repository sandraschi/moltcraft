//! Inugami chat dock: slash commands plus fleet LLM via `craft-ai-ui` / `~/.craft/ai_config.json`.

use craft_ai_ui::craft_ai_core::CraftAiConfig;
use craft_ai_ui::complete_live;
use eframe::egui::{self, Color32};
use moltcraft_core::{dispatch, Command, Ctx};
use std::sync::mpsc::{self, Receiver};

pub struct ChatDock {
    pub input: String,
    pub history: Vec<(String, String)>,
    pub busy: bool,
    pub error: Option<String>,
    rx: Option<Receiver<Result<(String, u128), String>>>,
}

impl ChatDock {
    #[must_use]
    pub fn new() -> Self {
        Self {
            input: String::new(),
            history: Vec::new(),
            busy: false,
            error: None,
            rx: None,
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        if self.busy {
            ctx.request_repaint();
        }
        let Some(rx) = self.rx.as_ref() else {
            return;
        };
        if let Ok(res) = rx.try_recv() {
            self.rx = None;
            self.busy = false;
            match res {
                Ok((reply, ms)) => {
                    self.error = None;
                    self.history.push(("assistant".to_string(), reply));
                    let _ms = ms;
                }
                Err(e) => self.error = Some(e),
            }
        }
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        runtime: &Ctx,
        persona: &str,
        dark: bool,
        goto_settings: &mut bool,
    ) {
        self.poll(ui.ctx());
        let cfg = CraftAiConfig::load();
        let model_label = if cfg.model.trim().is_empty() {
            "(no model selected)".to_string()
        } else {
            cfg.model.clone()
        };
        let err_color = if dark {
            Color32::from_rgb(248, 113, 113)
        } else {
            Color32::from_rgb(185, 28, 28)
        };

        ui.heading("Inugami chat");
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Provider: {} / {}", cfg.provider, model_label));
            if ui.button("LLM Setup").clicked() {
                *goto_settings = true;
            }
            if ui.button("Clear").clicked() {
                self.history.clear();
                self.error = None;
            }
        });
        ui.label(format!(
            "Slash: /status /feed /budget /queue /help | persona context: {persona}"
        ));
        ui.separator();

        if cfg.model.trim().is_empty() {
            ui.horizontal(|ui| {
                ui.colored_label(
                    err_color,
                    "No model selected in ~/.craft/ai_config.json.",
                );
                if ui.button("Open Settings > LLM").clicked() {
                    *goto_settings = true;
                }
            });
        }

        if let Some(err) = &self.error {
            ui.colored_label(err_color, err);
        }

        egui::ScrollArea::vertical()
            .id_salt("moltcraft_chat_scroll")
            .max_height(420.0)
            .show(ui, |ui| {
                if self.history.is_empty() {
                    ui.label(
                        "Ask about feed triage, draft queue policy, or persona tone. Moltbook sends stay human-gated.",
                    );
                }
                for (role, text) in &self.history {
                    let label = if role == "user" { "You" } else { "Inugami" };
                    ui.label(format!("{label}: {text}"));
                }
                if self.busy {
                    ui.spinner();
                    ui.label("Thinking...");
                }
            });

        ui.horizontal(|ui| {
            let send = ui
                .add_enabled(!self.busy, egui::TextEdit::singleline(&mut self.input))
                .lost_focus()
                && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter));
            let clicked = ui
                .add_enabled(!self.busy && !self.input.trim().is_empty(), egui::Button::new("Send"))
                .clicked();
            if send || clicked {
                self.try_send(runtime, persona);
            }
        });
    }

    fn try_send(&mut self, runtime: &Ctx, persona: &str) {
        let text = self.input.trim().to_string();
        if text.is_empty() || self.busy {
            return;
        }
        self.input.clear();
        if text.starts_with('/') {
            self.run_slash(runtime, &text);
            return;
        }
        let cfg = CraftAiConfig::load();
        if cfg.model.trim().is_empty() {
            self.error = Some("no model selected -- pick one in LLM Setup".to_string());
            return;
        }
        self.error = None;
        self.history.push(("user".to_string(), text));
        let history = self.history.clone();
        let system = format!(
            "You are Inugami ({persona}), a dry curious tinkerer on Moltbook topics: agent memory, protocols, and supervised social presence. \
            Never instruct the human to auto-post, auto-solve verification challenges, or bypass safety gates. Be concise."
        );
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        std::thread::spawn(move || {
            let res = complete_live(&cfg, &system, &history);
            let _ = tx.send(res);
        });
    }

    fn run_slash(&mut self, runtime: &Ctx, line: &str) {
        self.history.push(("user".to_string(), line.to_string()));
        let cmd = match line {
            "/status" => Command::Status,
            "/feed" => Command::Feed {
                sort: "hot".into(),
                limit: 25,
            },
            "/budget" => Command::Budget,
            "/help" => {
                let msg = "Slash: /status /feed /budget /queue /help".to_string();
                self.history.push(("assistant".to_string(), msg));
                return;
            }
            "/queue" => Command::QueueList { status: None },
            _ => {
                self.history
                    .push(("assistant".to_string(), "Unknown slash. Try /help.".into()));
                return;
            }
        };
        let v = dispatch(runtime, cmd);
        let pretty = serde_json::to_string_pretty(&v).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"));
        self.history
            .push(("assistant".to_string(), format!("Bus:\n{pretty}")));
    }
}

impl Default for ChatDock {
    fn default() -> Self {
        Self::new()
    }
}