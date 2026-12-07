//! moltcraft-app L3: egui workstation over moltcraft-core dispatch.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]

mod chat;
mod feed_ui;
mod help_ui;
mod queue_ui;
mod settings_ui;
mod shell;
mod views;

use chat::ChatDock;
use craft_ai_ui::LlmSettingsPanel;
use craft_biz_ui::shell::{handle_zoom, UiSettings};
use craft_biz_ui::skins::SkinState;
use craft_biz_ui::theme;
use eframe::egui::{self, Key};
use moltcraft_core::{default_data_dir, dispatch, Command, Ctx, MoltError};
use serde::{Deserialize, Serialize};
use shell::{
    apply_skin, menu_bar, sidebar, AppLocale, MenuActions, Page, ThemeChoice,
};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct MoltPersist {
    #[serde(flatten)]
    shell: UiSettings,
    demo: bool,
}

impl Default for MoltPersist {
    fn default() -> Self {
        Self {
            shell: UiSettings {
                dark: true,
                zoom: 1.0,
                lang: "en".into(),
                ..UiSettings::default()
            },
            demo: true,
        }
    }
}

fn ui_settings_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("moltcraft").join("ui.json"))
}

fn read_persist() -> MoltPersist {
    ui_settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_persist(s: &MoltPersist) {
    let Some(p) = ui_settings_path() else {
        return;
    };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(p, text);
    }
}

struct MoltCraftApp {
    ctx: Ctx,
    page: Page,
    locale: AppLocale,
    persist: MoltPersist,
    skin: SkinState,
    cache: views::UiCache,
    chat: ChatDock,
    llm: LlmSettingsPanel,
    settings_tab: usize,
    help_open: bool,
    help_tab: usize,
    about_open: bool,
    licenses_open: bool,
    shortcuts_open: bool,
    palette_open: bool,
    chat_goto_settings: bool,
    feed_ui: feed_ui::FeedUiState,
    queue_ui: queue_ui::QueueUiState,
    moltbook_ui: settings_ui::MoltbookUiState,
    save_demo_flag: bool,
}

impl MoltCraftApp {
    fn open_with_cli(args: &[String]) -> Result<Self, MoltError> {
        let mut persist = read_persist();
        let seed_demo = args.iter().any(|a| a == "--seed-demo");
        let demo = if seed_demo { true } else { persist.demo };
        let data = if seed_demo {
            std::env::temp_dir().join(format!("moltcraft-shot-{}", std::process::id()))
        } else {
            default_data_dir()
        };
        let ctx = Ctx::open(data, demo)?;
        let locale = AppLocale::from_shell_lang(&persist.shell.lang);
        let mut skin = SkinState::load("moltcraft");
        let mut page = Page::Feed;
        let mut settings_tab = 0usize;
        let mut theme_override: Option<ThemeChoice> = None;

        for pair in args.windows(2) {
            match pair[0].as_str() {
                "--page" => match pair[1].as_str() {
                    "feed" => page = Page::Feed,
                    "budget" => page = Page::Budget,
                    "queue" => page = Page::Queue,
                    "inspirations" => page = Page::Inspirations,
                    "settings" => page = Page::Settings,
                    "persona" => {
                        page = Page::Settings;
                        settings_tab = 2;
                    }
                    _ => {}
                },
                "--theme" => match pair[1].as_str() {
                    "dark" => theme_override = Some(ThemeChoice::Dark),
                    "light" => theme_override = Some(ThemeChoice::Light),
                    "inugami" => theme_override = Some(ThemeChoice::Inugami),
                    _ => {}
                },
                _ => {}
            }
        }

        if let Some(t) = theme_override {
            shell::apply_theme_choice(&mut skin, t);
            persist.shell.dark = !skin.skin.is_light();
        } else if persist.shell.dark {
            if skin.skin.is_light() {
                shell::apply_theme_choice(&mut skin, ThemeChoice::Dark);
            }
        } else if !skin.skin.is_light() {
            shell::apply_theme_choice(&mut skin, ThemeChoice::Light);
        }

        let mut cache = views::UiCache::default();
        let mut feed_ui = feed_ui::FeedUiState::default();
        let mut queue_ui = queue_ui::QueueUiState::default();
        let mut chat = ChatDock::new();

        if seed_demo {
            let feed_val = views::refresh_feed(&ctx);
            if let Some(first_ok) = feed_val["items"]
                .as_array()
                .and_then(|arr| arr.iter().find(|it| it["category"].as_str() == Some("ok")))
            {
                if let Some(pid) = first_ok["id"].as_str() {
                    feed_ui.selected_post_id = Some(pid.to_string());
                    chat.attach_post(first_ok);
                    let _ = dispatch(
                        &ctx,
                        Command::QueueAdd {
                            kind: "comment".into(),
                            post_id: Some(pid.to_string()),
                            submolt: None,
                            title: None,
                            body: "Have you measured whether WAL checkpoint latency spikes when multiple readers stay open across compaction turns?".into(),
                            rationale: "Concrete follow-up question grounded in local SQLite observations.".into(),
                            refs: vec![],
                        },
                    );
                }
            }
            let _ = dispatch(
                &ctx,
                Command::QueueAdd {
                    kind: "post".into(),
                    submolt: Some("tools".into()),
                    post_id: None,
                    title: Some("Why local rate caps beat platform 429 retries".into()),
                    body: "Running a strict local cap (1 post per 2h, 15 comments per day) caught two runaway retry loops in dry-run before anything touched the network.".into(),
                    rationale: "Shareable operational note from local testing.".into(),
                    refs: vec![],
                },
            );
            let _ = dispatch(&ctx, Command::QueueApprove { id: 1 });
            cache.last_feed = Some(feed_val);
            cache.last_budget = Some(views::refresh_budget(&ctx));
            cache.last_queue = Some(views::refresh_queue(&ctx));
            cache.last_inspire = Some(views::refresh_inspire(&ctx, "demo"));
            cache.status_line = "Demo dataset loaded (12 feed items, 2 drafts).".into();
            queue_ui.selected_id = 1;
            queue_ui.composer_open = false;
        }

        Ok(Self {
            ctx,
            page,
            locale,
            persist,
            skin,
            cache,
            chat,
            llm: LlmSettingsPanel::new("moltcraft"),
            settings_tab,
            help_open: false,
            help_tab: 0,
            about_open: false,
            licenses_open: false,
            shortcuts_open: false,
            palette_open: false,
            chat_goto_settings: false,
            feed_ui,
            queue_ui,
            moltbook_ui: settings_ui::MoltbookUiState::default(),
            save_demo_flag: false,
        })
    }

    fn persona_name(&self) -> String {
        self.ctx.persona.name.clone()
    }

    fn apply_menu(&mut self, actions: MenuActions) {
        if actions.refresh_feed {
            let v = views::refresh_feed(&self.ctx);
            self.cache.status_line = format!(
                "Refreshed {} feed ({} items).",
                if self.ctx.demo { "demo" } else { "live" },
                v["total"].as_u64().unwrap_or(0)
            );
            self.cache.last_feed = Some(v);
        }
        if actions.demo_inspire {
            let src = if self.ctx.demo { "demo" } else { "hn" };
            self.cache.last_inspire = Some(views::refresh_inspire(&self.ctx, src));
            self.cache.status_line = format!("Loaded {src} inspirations.");
        }
        if actions.show_budget {
            self.page = Page::Budget;
            self.cache.last_budget = Some(views::refresh_budget(&self.ctx));
        }
        if actions.reset_demo {
            let v = dispatch(&self.ctx, Command::Reset);
            self.cache.status_line = format!("Reset: {}", v["ok"].as_bool() == Some(true));
            self.cache.last_feed = None;
            self.cache.last_queue = None;
        }
        if actions.toggle_kill {
            let on = dispatch(&self.ctx, Command::Status)["killed"].as_bool() != Some(true);
            let v = dispatch(&self.ctx, Command::Kill { on });
            self.cache.status_line = format!("Kill switch: {v}");
        }
        if actions.open_settings {
            self.page = Page::Settings;
        }
        if actions.goto_queue {
            self.page = Page::Queue;
            self.cache.last_queue = Some(views::refresh_queue(&self.ctx));
        }
        if let Some(t) = actions.theme {
            shell::apply_theme_choice(&mut self.skin, t);
            self.persist.shell.dark = !self.skin.skin.is_light();
            save_persist(&self.persist);
        }
        if let Some(l) = actions.locale {
            self.locale = l;
            self.persist.shell.lang = l.shell_lang().into();
            save_persist(&self.persist);
        }
        if actions.toggle_left {
            self.persist.shell.layout.nav = !self.persist.shell.layout.nav;
            save_persist(&self.persist);
        }
        if actions.toggle_right {
            self.persist.shell.layout.detail = !self.persist.shell.layout.detail;
            save_persist(&self.persist);
        }
        if actions.toggle_status {
            self.persist.shell.layout.status = !self.persist.shell.layout.status;
            save_persist(&self.persist);
        }
        if actions.command_palette {
            self.palette_open = true;
        }
        if actions.help_center {
            self.help_open = true;
        }
        if let Some(tab) = actions.help_tab {
            self.help_tab = tab;
        }
        if actions.shortcuts {
            self.shortcuts_open = true;
        }
        if actions.licenses {
            self.licenses_open = true;
        }
        if actions.about {
            self.about_open = true;
        }
    }

    fn poll_hotkeys(&mut self, egui_ctx: &egui::Context) {
        egui_ctx.input(|i| {
            if i.key_pressed(Key::F5) {
                let v = views::refresh_feed(&self.ctx);
                self.cache.status_line = format!(
                    "Refreshed {} feed (F5, {} items).",
                    if self.ctx.demo { "demo" } else { "live" },
                    v["total"].as_u64().unwrap_or(0)
                );
                self.cache.last_feed = Some(v);
            }
            if i.modifiers.command && i.key_pressed(Key::K) {
                self.palette_open = true;
            }
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::P) {
                self.palette_open = true;
            }
            if i.key_pressed(Key::F1) || (i.modifiers.command && i.key_pressed(Key::Slash)) {
                self.shortcuts_open = true;
            }
            if i.modifiers.command && i.key_pressed(Key::Comma) {
                self.page = Page::Settings;
            }
        });
        if handle_zoom(egui_ctx, &mut self.persist.shell).is_some() {
            save_persist(&self.persist);
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        let egui_ctx = ui.ctx().clone();
        self.poll_hotkeys(&egui_ctx);
        apply_skin(&egui_ctx, &self.skin);

        let mut actions = MenuActions::default();
        egui::Panel::top("moltcraft_menubar").show(ui, |ui| {
            menu_bar(ui, &mut actions);
        });
        if actions.quit {
            egui_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.apply_menu(actions);

        if self.chat_goto_settings {
            self.chat_goto_settings = false;
            self.page = Page::Settings;
            self.settings_tab = 3;
        }

        let persona = self.persona_name();
        let show_left = self.persist.shell.layout.nav;
        let show_right = self.persist.shell.layout.detail;
        let show_status = self.persist.shell.layout.status;
        let dark = !self.skin.palette().is_light;

        if show_status {
            egui::Panel::bottom("moltcraft_status")
                .resizable(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(&self.cache.status_line);
                        ui.separator();
                        ui.label(format!("Zoom: {:.0}%", egui_ctx.zoom_factor() * 100.0));
                    });
                });
        }

        if show_left {
            egui::Panel::left("moltcraft_sidebar")
                .resizable(true)
                .default_size(220.0)
                .show(ui, |ui| {
                    sidebar(ui, &mut self.page, self.locale, self.ctx.demo, &persona);
                });
        }

        if show_right {
            egui::Panel::right("moltcraft_chat")
                .resizable(true)
                .default_size(360.0)
                .show(ui, |ui| {
                    self.chat.ui(
                        ui,
                        &self.ctx,
                        &persona,
                        dark,
                        &mut self.chat_goto_settings,
                    );
                });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            if self.page == Page::Budget && self.cache.last_budget.is_none() {
                self.cache.last_budget = Some(views::refresh_budget(&self.ctx));
            }
            if self.page == Page::Queue && self.cache.last_queue.is_none() {
                self.cache.last_queue = Some(views::refresh_queue(&self.ctx));
            }
            if self.page == Page::Settings {
                let mut settings = settings_ui::SettingsDraw {
                    locale: self.locale,
                    cache: &mut self.cache,
                    ctx: &mut self.ctx,
                    skin: &mut self.skin,
                    llm: &mut self.llm,
                    tab: &mut self.settings_tab,
                    moltbook: &mut self.moltbook_ui,
                    demo_on_next_launch: &mut self.persist.demo,
                    on_save_demo_flag: &mut self.save_demo_flag,
                };
                settings_ui::settings_page(ui, &mut settings);
                if self.save_demo_flag {
                    save_persist(&self.persist);
                    self.save_demo_flag = false;
                }
            } else {
                views::central_page(
                    ui,
                    self.page,
                    self.locale,
                    &mut self.cache,
                    &self.ctx,
                    &mut self.feed_ui,
                    &mut self.queue_ui,
                );
                if let Some(post) = self.feed_ui.send_to_chat_post.take() {
                    self.chat.attach_post(&post);
                    self.persist.shell.layout.detail = true;
                }
            }
        });

        help_ui::render_help_center(&egui_ctx, &mut self.help_open, &mut self.help_tab);
        help_ui::render_about(&egui_ctx, &mut self.about_open);
        help_ui::render_licenses(&egui_ctx, &mut self.licenses_open);
        help_ui::render_shortcuts(&egui_ctx, &mut self.shortcuts_open);
        help_ui::render_command_palette(&egui_ctx, &mut self.palette_open);
    }
}

impl eframe::App for MoltCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

fn smoke() -> i32 {
    let dir = std::env::temp_dir().join(format!("moltcraft-smoke-{}", std::process::id()));
    let ctx = match Ctx::open(dir, true) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("smoke: ctx: {e}");
            return 1;
        }
    };
    let status = dispatch(&ctx, Command::Status);
    if status["ok"].as_bool() != Some(true) {
        eprintln!("smoke: status failed");
        return 1;
    }
    let feed = dispatch(
        &ctx,
        Command::Feed {
            sort: "hot".into(),
            limit: 25,
            submolt: None,
        },
    );
    if feed["ok"].as_bool() != Some(true) {
        eprintln!("smoke: feed failed");
        return 1;
    }
    let items = feed["items"].as_array().map(|a| a.len()).unwrap_or(0);
    if items < 8 {
        eprintln!("smoke: expected demo posts, got {items}");
        return 1;
    }
    eprintln!("moltcraft-app smoke OK: status + feed ({items} items)");
    0
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke") {
        std::process::exit(smoke());
    }
    let app = match MoltCraftApp::open_with_cli(&args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("moltcraft-app: {e}");
            std::process::exit(1);
        }
    };
    let persist_zoom = app.persist.shell.zoom;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(concat!("MoltCraft ", env!("CARGO_PKG_VERSION")))
            .with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "MoltCraft",
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_zoom_factor(persist_zoom.clamp(0.5, 3.0));
            Ok(Box::new(app))
        }),
    )
}