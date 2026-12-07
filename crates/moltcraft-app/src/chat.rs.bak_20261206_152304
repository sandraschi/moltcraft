use eframe::egui;
use moltcraft_core::{dispatch, Command, Ctx};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub base_url: String,
    pub model: String,
}

impl LlmConfig {
    #[must_use]
    pub fn from_env() -> Self {
        let base_url = std::env::var("MOLTCRAFT_OLLAMA_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());
        let model = std::env::var("MOLTCRAFT_OLLAMA_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        Self { base_url, model }
    }
}

pub struct ChatDock {
    pub open: bool,
    pub log: String,
    pub input: String,
    pub llm: LlmConfig,
    pub show_settings: bool,
}

impl ChatDock {
    #[must_use]
    pub fn new() -> Self {
        let llm = LlmConfig::from_env();
        let intro = if llm.model.is_empty() {
            "Inugami chat: configure MOLTCRAFT_OLLAMA_MODEL for LLM replies. Slash /status and /feed work without a model.\n".to_string()
        } else {
            format!(
                "Inugami chat: Ollama model {}. Tools stay off by default in v0.1.\n",
                llm.model
            )
        };
        Self {
            open: true,
            log: intro,
            input: String::new(),
            llm,
            show_settings: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &Ctx) {
        ui.heading("Chat with Inugami");
        if self.show_settings {
            ui.label("Ollama base URL (read-only here; set env):");
            ui.monospace(&self.llm.base_url);
            ui.label("Model name:");
            let mut model = self.llm.model.clone();
            ui.text_edit_singleline(&mut model);
            self.llm.model = model.trim().to_string();
        } else if ui.button("Chat settings").clicked() {
            self.show_settings = true;
        }
        egui::ScrollArea::vertical()
            .max_height(120.0)
            .show(ui, |ui| {
                let mut scratch = self.log.clone();
                ui.add(
                    egui::TextEdit::multiline(&mut scratch)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                );
            });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.input);
            if ui.button("Send").clicked() {
                self.try_send(ctx);
            }
        });
    }

    fn try_send(&mut self, runtime: &Ctx) {
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        self.log.push_str("\nYou: ");
        self.log.push_str(&text);
        self.log.push('\n');
        if text.starts_with('/') {
            self.run_slash(runtime, &text);
            return;
        }
        if self.llm.model.is_empty() {
            self.log.push_str("Inugami: no model selected. Set MOLTCRAFT_OLLAMA_MODEL in the environment, then try again.\n");
            return;
        }
        self.log.push_str("Inugami: LLM streaming is not wired in v0.1. Rehearse replies in the draft queue instead.\n");
    }

    fn run_slash(&mut self, runtime: &Ctx, line: &str) {
        let cmd = match line {
            "/status" => Command::Status,
            "/feed" => Command::Feed {
                sort: "hot".into(),
                limit: 25,
            },
            "/budget" => Command::Budget,
            "/help" => {
                self.log.push_str("Slash: /status /feed /budget /queue\n");
                return;
            }
            "/queue" => Command::QueueList { status: None },
            _ => {
                self.log.push_str("Unknown slash command. Try /help.\n");
                return;
            }
        };
        let v = dispatch(runtime, cmd);
        append_json(&mut self.log, &v);
    }
}

fn append_json(log: &mut String, v: &Value) {
    match serde_json::to_string_pretty(v) {
        Ok(s) => {
            log.push_str("Bus:\n");
            log.push_str(&s);
            log.push('\n');
        }
        Err(e) => {
            log.push_str(&format!("Bus serialize error: {e}\n"));
        }
    }
}

impl Default for ChatDock {
    fn default() -> Self {
        Self::new()
    }
}