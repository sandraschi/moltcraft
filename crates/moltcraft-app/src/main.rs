//! moltcraft-app L3: egui workstation over moltcraft-core dispatch.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]

mod ai_engine;
mod chat;
mod dashboard_ui;
mod depot_ui;
mod feed_ui;
mod help_ui;
mod queue_ui;
mod settings_ui;
mod shell;
mod stream_llm;
mod submolt_ui;
mod views;

use chat::ChatDock;
use craft_ai_ui::LlmSettingsPanel;
use craft_biz_ui::shell::{handle_zoom, UiSettings};
use craft_biz_ui::skins::{paint_backdrop, status_led, SkinId, SkinState};
use craft_biz_ui::theme;
use eframe::egui::{self, Color32, Key, RichText};
use moltcraft_core::{default_data_dir, dispatch, Command, Ctx, MoltError};
use serde::{Deserialize, Serialize};
use shell::{
    apply_skin, menu_bar, pill_badge, sidebar, AppLocale, MenuActions, Page, SidebarSummary,
    ThemeChoice,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct MoltPersist {
    #[serde(flatten)]
    shell: UiSettings,
    demo: bool,
    #[serde(default)]
    heartbeat: bool,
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
            heartbeat: false,
        }
    }
}

fn ui_settings_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("moltcraft").join("ui.json"))
}

fn skin_config_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("moltcraft").join("skin.json"))
}

fn first_use_skin_state(app: &str) -> SkinState {
    let mut skin = SkinState {
        app: app.to_string(),
        ..SkinState::default()
    };
    skin.select(SkinId::ClubMidnight);
    skin
}

fn load_initial_skin() -> SkinState {
    let has_saved = skin_config_path().map(|p| p.exists()).unwrap_or(false);
    if !has_saved {
        // First use: boot into the Inugami domain skin (Club Midnight + SparkleClub + DropShadow),
        // never unskinned or raw egui grey.
        return first_use_skin_state("moltcraft");
    }
    SkinState::load("moltcraft")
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
    depot_ui: depot_ui::DepotUiState,
    moltbook_ui: settings_ui::MoltbookUiState,
    ai: ai_engine::AiWorker,
    last_heartbeat: Instant,
    save_demo_flag: bool,
    /// The saved zoom is applied once the window has a size. Set earlier, egui scales its
    /// 10000 point placeholder and the first frame is laid out far too big (BUG-149).
    zoom_pending: bool,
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
        let mut skin = load_initial_skin();
        let mut page = Page::Dashboard;
        let mut settings_tab = 0usize;
        let mut theme_override: Option<ThemeChoice> = None;

        for pair in args.windows(2) {
            match pair[0].as_str() {
                "--page" => match pair[1].as_str() {
                    "dashboard" => page = Page::Dashboard,
                    "feed" => page = Page::Feed,
                    "replies" => page = Page::Replies,
                    "budget" => page = Page::Budget,
                    "queue" => page = Page::Queue,
                    "inspirations" => page = Page::Inspirations,
                    "depot" => page = Page::Depot,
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
        }
        persist.shell.dark = !skin.skin.is_light();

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
            let _ = dispatch(&ctx, Command::QueueApprove { id: 1, body: None });
            cache.last_feed = Some(feed_val);
            cache.last_budget = Some(views::refresh_budget(&ctx));
            cache.last_queue = Some(views::refresh_queue(&ctx));
            cache.last_inspire = Some(views::refresh_inspire(&ctx, "demo"));
            cache.status_line = "Demo dataset loaded (12 feed items, 2 drafts).".into();
            queue_ui.selected_id = 1;
            queue_ui.composer_open = false;
        } else {
            // First-paint population so the workbench never opens to an empty screen.
            cache.last_budget = Some(views::refresh_budget(&ctx));
            cache.last_queue = Some(views::refresh_queue(&ctx));
            if demo {
                let feed_val = views::refresh_feed(&ctx);
                if let Some(pid) = feed_val["items"]
                    .as_array()
                    .and_then(|arr| arr.iter().find(|it| it["category"].as_str() == Some("ok")))
                    .and_then(|it| it["id"].as_str())
                {
                    feed_ui.selected_post_id = Some(pid.to_string());
                }
                let n = feed_val["total"].as_u64().unwrap_or(0);
                cache.last_feed = Some(feed_val);
                cache.last_inspire = Some(views::refresh_inspire(&ctx, "demo"));
                cache.last_replies = Some(views::check_replies(&ctx));
                cache.status_line = format!("Demo mode ready ({n} triaged posts).");
            } else {
                let stored = dispatch(&ctx, Command::Posts { limit: 25 });
                if stored["items"]
                    .as_array()
                    .map(|a| !a.is_empty())
                    .unwrap_or(false)
                {
                    cache.last_feed = Some(stored);
                }
                cache.last_replies = Some(views::refresh_replies(&ctx));
                cache.status_line = "Live mode ready (press F5 to fetch Moltbook feed).".into();
            }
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
            depot_ui: depot_ui::DepotUiState::default(),
            moltbook_ui: settings_ui::MoltbookUiState::default(),
            ai: ai_engine::AiWorker::default(),
            last_heartbeat: Instant::now(),
            save_demo_flag: false,
            zoom_pending: true,
        })
    }

    fn persona_name(&self) -> String {
        self.ctx
            .store
            .kv_get("active_persona")
            .ok()
            .flatten()
            .unwrap_or_else(|| self.ctx.persona.name.clone())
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
        if actions.check_replies {
            let v = views::check_replies(&self.ctx);
            self.cache.status_line = if v["ok"].as_bool() == Some(true) {
                format!(
                    "Checked replies: {} new, {} unread.",
                    v["new"].as_u64().unwrap_or(0),
                    v["unread"].as_u64().unwrap_or(0)
                )
            } else {
                views::bus_status(&v)
            };
            self.cache.last_replies = Some(v);
            self.page = Page::Replies;
        }
        if actions.spark_ai {
            if self.cache.last_feed.is_none() {
                self.cache.last_feed = Some(views::refresh_feed(&self.ctx));
            }
            if self.cache.last_inspire.is_none() {
                let src = if self.ctx.demo { "demo" } else { "hn" };
                self.cache.last_inspire = Some(views::refresh_inspire(&self.ctx, src));
            }
            self.ai.trigger_spark(
                &self.ctx,
                self.cache.last_feed.as_ref(),
                self.cache.last_inspire.as_ref(),
            );
            if let Some(err) = &self.ai.last_error {
                self.cache.status_line = err.clone();
            } else {
                self.cache.status_line = "AI Spark running in background...".into();
            }
        }
        if actions.toggle_heartbeat {
            self.persist.heartbeat = !self.persist.heartbeat;
            self.last_heartbeat = Instant::now();
            save_persist(&self.persist);
            self.cache.status_line = if self.persist.heartbeat {
                "Heartbeat enabled (30-min cadence: feed + replies + AI Spark into pending queue)."
                    .into()
            } else {
                "Heartbeat disabled.".into()
            };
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
        if self.zoom_pending {
            self.zoom_pending = false;
            egui_ctx.set_zoom_factor(self.persist.shell.zoom.clamp(0.5, 3.0));
        } else if handle_zoom(egui_ctx, &mut self.persist.shell).is_some() {
            save_persist(&self.persist);
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        let egui_ctx = ui.ctx().clone();
        self.poll_hotkeys(&egui_ctx);
        apply_skin(&egui_ctx, &self.skin);
        self.ai.poll(&egui_ctx, &self.ctx, &mut self.cache);

        let killed = self.ctx.killed();
        // Background 30-minute heartbeat: refresh feed + check replies + trigger AI Spark into pending queue.
        if self.persist.heartbeat && !killed {
            egui_ctx.request_repaint_after(Duration::from_secs(15));
            if !self.ai.busy && self.last_heartbeat.elapsed() >= Duration::from_secs(1800) {
                self.last_heartbeat = Instant::now();
                let feed_v = views::refresh_feed(&self.ctx);
                let rep_v = views::check_replies(&self.ctx);
                self.cache.last_feed = Some(feed_v);
                self.cache.last_replies = Some(rep_v);
                self.ai.trigger_spark(
                    &self.ctx,
                    self.cache.last_feed.as_ref(),
                    self.cache.last_inspire.as_ref(),
                );
            }
        }
        let mut actions = MenuActions::default();
        egui::Panel::top("moltcraft_menubar").show(ui, |ui| {
            menu_bar(ui, &mut actions, &mut self.skin, self.ctx.demo, killed);
        });
        if actions.quit {
            egui_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.apply_menu(actions);
        // Re-apply in case the menu bar skin cycler or toggle switched skins this frame.
        apply_skin(&egui_ctx, &self.skin);
        let palette = self.skin.palette();

        if self.chat_goto_settings {
            self.chat_goto_settings = false;
            self.page = Page::Settings;
            self.settings_tab = 3;
        }

        let persona = self.persona_name();
        let show_left = self.persist.shell.layout.nav;
        let show_right = self.persist.shell.layout.detail;
        let show_status = self.persist.shell.layout.status;
        let dark = !palette.is_light;

        if show_status {
            egui::Panel::bottom("moltcraft_status")
                .resizable(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let led_col = if killed {
                            Color32::from_rgb(239, 68, 68)
                        } else if self.ctx.demo {
                            palette.accent_warn
                        } else {
                            palette.accent_ok
                        };
                        status_led(ui, led_col);
                        if self.ai.busy {
                            ui.spinner();
                            ui.label(
                                RichText::new(&self.ai.task_label)
                                    .size(12.0)
                                    .strong()
                                    .color(palette.accent_a),
                            );
                            ui.separator();
                        }
                        ui.label(
                            RichText::new(&self.cache.status_line)
                                .size(12.0)
                                .color(palette.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Zoom: {:.0}%",
                                    egui_ctx.zoom_factor() * 100.0
                                ))
                                .size(11.5)
                                .monospace()
                                .color(palette.text_secondary),
                            );
                            ui.separator();
                            pill_badge(
                                ui,
                                self.skin.skin.short_label(),
                                palette.accent_a,
                                &palette,
                            );
                            if self.persist.heartbeat {
                                let rem =
                                    1800u64.saturating_sub(self.last_heartbeat.elapsed().as_secs());
                                pill_badge(
                                    ui,
                                    &format!("HB {}m", rem / 60),
                                    palette.accent_ok,
                                    &palette,
                                );
                            }
                        });
                    });
                });
        }

        let ok_posts = self
            .cache
            .last_feed
            .as_ref()
            .and_then(|v| v["items"].as_array())
            .map(|arr| {
                arr.iter()
                    .filter(|it| it["category"].as_str() == Some("ok"))
                    .count()
            })
            .unwrap_or(0);
        let pending_drafts = self
            .cache
            .last_queue
            .as_ref()
            .and_then(|v| v["items"].as_array())
            .map(|arr| {
                arr.iter()
                    .filter(|d| d["status"].as_str() == Some("pending"))
                    .count()
            })
            .unwrap_or(0);
        let unread_replies = self
            .cache
            .last_replies
            .as_ref()
            .and_then(|v| v["unread"].as_u64())
            .unwrap_or(0) as usize;
        let inspirations = self
            .cache
            .last_inspire
            .as_ref()
            .and_then(|v| v["items"].as_array())
            .map(|a| a.len())
            .unwrap_or(0);

        let mut sidebar_actions = MenuActions::default();
        if show_left {
            egui::Panel::left("moltcraft_sidebar")
                .resizable(true)
                .default_size(230.0)
                .show(ui, |ui| {
                    let summary = SidebarSummary {
                        persona: &persona,
                        demo: self.ctx.demo,
                        killed,
                        ai_busy: self.ai.busy,
                        heartbeat_on: self.persist.heartbeat,
                        ok_posts,
                        unread_replies,
                        pending_drafts,
                        inspirations,
                    };
                    sidebar(
                        ui,
                        &mut self.page,
                        self.locale,
                        &palette,
                        &summary,
                        &mut sidebar_actions,
                    );
                });
        }
        self.apply_menu(sidebar_actions);

        if show_right {
            egui::Panel::right("moltcraft_chat")
                .resizable(true)
                .default_size(360.0)
                .show(ui, |ui| {
                    self.chat
                        .ui(ui, &self.ctx, &persona, dark, &mut self.chat_goto_settings);
                });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            let t = egui_ctx.input(|i| i.time) as f32;
            paint_backdrop(
                ui,
                &palette,
                self.skin.backdrop,
                if self.skin.animate_backdrop { t } else { 0.0 },
                0.35,
                self.skin.backdrop_intensity,
            );
            if self.skin.animate_backdrop && self.skin.backdrop.animated() {
                egui_ctx.request_repaint_after(Duration::from_millis(33));
            }

            if self.page == Page::Budget && self.cache.last_budget.is_none() {
                self.cache.last_budget = Some(views::refresh_budget(&self.ctx));
            }
            if self.page == Page::Queue && self.cache.last_queue.is_none() {
                self.cache.last_queue = Some(views::refresh_queue(&self.ctx));
            }
            if self.page == Page::Dashboard {
                let d_act = dashboard_ui::dashboard_view(
                    ui,
                    self.locale,
                    &palette,
                    &self.cache,
                    &self.ctx,
                    &self.ai,
                    self.persist.heartbeat,
                );
                if let Some(p) = d_act.navigate {
                    self.page = p;
                }
                if d_act.open_submolt_browser {
                    self.feed_ui.submolt_browser_open = true;
                }
                if let Some(pid) = d_act.select_post_id {
                    self.feed_ui.selected_post_id = Some(pid);
                }
                if d_act.open_onboarding {
                    self.help_open = true;
                    self.help_tab = help_ui::TAB_GET_STARTED;
                }
                if d_act.open_llm_settings {
                    self.page = Page::Settings;
                    self.settings_tab = 3;
                }
                self.apply_menu(d_act.menu);
            } else if self.page == Page::Depot {
                depot_ui::depot_view(
                    ui,
                    self.locale,
                    &palette,
                    &mut self.cache,
                    &self.ctx,
                    &mut self.depot_ui,
                );
            } else if self.page == Page::Settings {
                let mut open_onboarding = false;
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
                    open_onboarding: &mut open_onboarding,
                };
                settings_ui::settings_page(ui, &mut settings);
                if open_onboarding {
                    self.help_open = true;
                    self.help_tab = help_ui::TAB_GET_STARTED;
                }
                if self.save_demo_flag {
                    save_persist(&self.persist);
                    self.save_demo_flag = false;
                }
            } else {
                views::central_page(
                    ui,
                    self.page,
                    self.locale,
                    &palette,
                    &mut self.cache,
                    &self.ctx,
                    &mut self.feed_ui,
                    &mut self.queue_ui,
                    &mut self.ai,
                );
                if let Some(target) = self.feed_ui.navigate_page.take() {
                    self.page = target;
                }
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
            apply_skin(&cc.egui_ctx, &app.skin);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_biz_ui::skins::{BackdropStyle, CardDecorStyle};

    #[test]
    fn first_use_boots_skinned_in_inugami_club_midnight() {
        let skin = first_use_skin_state("");
        assert_eq!(skin.skin, SkinId::ClubMidnight);
        assert_eq!(skin.decor, CardDecorStyle::DropShadow);
        assert_eq!(skin.backdrop, BackdropStyle::SparkleClub);
        assert!(!skin.palette().is_light);
    }
}
