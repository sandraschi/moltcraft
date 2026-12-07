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
mod help_ui;
mod shell;
mod views;

use chat::ChatDock;
use eframe::egui;
use moltcraft_core::{default_data_dir, dispatch, Command, Ctx, MoltError};
use serde::{Deserialize, Serialize};
use shell::{menu_bar, sidebar, AppLocale, MenuActions, Page, ThemeChoice};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct UiSettings {
    theme: String,
    locale: String,
    zoom: f32,
    demo: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            locale: "en".into(),
            zoom: 1.0,
            demo: true,
        }
    }
}

fn ui_settings_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("moltcraft").join("ui.json"))
}

fn read_ui_settings() -> UiSettings {
    ui_settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_ui_settings(s: &UiSettings) {
    let Some(p) = ui_settings_path() else { return };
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
    theme: ThemeChoice,
    settings: UiSettings,
    cache: views::UiCache,
    chat: ChatDock,
    help_open: bool,
    help_tab: usize,
    about_open: bool,
    licenses_open: bool,
    shortcuts_open: bool,
    palette_open: bool,
}

impl MoltCraftApp {
    fn open() -> Result<Self, MoltError> {
        let settings = read_ui_settings();
        let demo = settings.demo;
        let data = default_data_dir();
        let ctx = Ctx::open(data, demo)?;
        let theme = if settings.theme == "light" {
            ThemeChoice::Light
        } else {
            ThemeChoice::Dark
        };
        let locale = if settings.locale == "de" {
            AppLocale::Deutsch
        } else {
            AppLocale::English
        };
        Ok(Self {
            ctx,
            page: Page::Feed,
            locale,
            theme,
            settings,
            cache: views::UiCache::default(),
            chat: ChatDock::new(),
            help_open: false,
            help_tab: 0,
            about_open: false,
            licenses_open: false,
            shortcuts_open: false,
            palette_open: false,
        })
    }

    fn persona_name(&self) -> String {
        let v = dispatch(&self.ctx, Command::Status);
        v["persona"].as_str().unwrap_or("Inugami").to_string()
    }

    fn apply_menu(&mut self, actions: MenuActions) {
        if actions.quit {
            // viewport close handled by caller
        }
        if actions.refresh_feed {
            self.cache.last_feed = Some(views::refresh_feed(&self.ctx));
            self.cache.status_line = "Refreshed demo feed.".into();
        }
        if actions.demo_inspire {
            self.cache.last_inspire = Some(views::refresh_inspire(&self.ctx));
            self.cache.status_line = "Loaded demo inspirations.".into();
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
            self.theme = t;
            self.settings.theme = match t {
                ThemeChoice::Dark => "dark",
                ThemeChoice::Light => "light",
            }
            .into();
            save_ui_settings(&self.settings);
        }
        if let Some(l) = actions.locale {
            self.locale = l;
            self.settings.locale = match l {
                AppLocale::English => "en",
                AppLocale::Deutsch => "de",
            }
            .into();
            save_ui_settings(&self.settings);
        }
        if actions.toggle_chat {
            self.chat.open = !self.chat.open;
        }
        if actions.command_palette {
            self.palette_open = true;
        }
        if actions.help_center {
            self.help_open = true;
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

    fn draw(&mut self, ui: &mut egui::Ui) {
        let egui_ctx = ui.ctx().clone();
        shell::apply_theme(&egui_ctx, self.theme);
        let wheel = egui_ctx.input(|i| i.zoom_delta());
        if (wheel - 1.0).abs() > f32::EPSILON {
            egui_ctx.set_zoom_factor((egui_ctx.zoom_factor() * wheel).clamp(0.6, 2.5));
        }
        if self.settings.zoom > 0.0 {
            egui_ctx.set_zoom_factor(self.settings.zoom.clamp(0.6, 2.5));
        }

        let mut actions = MenuActions::default();
        menu_bar(ui, &mut actions);
        if actions.quit {
            egui_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.apply_menu(actions);

        let persona = self.persona_name();
        egui::Panel::left("moltcraft_sidebar").show(ui, |ui| {
            sidebar(ui, &mut self.page, self.locale, self.ctx.demo, &persona);
        });

        if self.chat.open {
            egui::Panel::bottom("moltcraft_chat").show(ui, |ui| {
                self.chat.ui(ui, &self.ctx);
            });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            if self.page == Page::Budget && self.cache.last_budget.is_none() {
                self.cache.last_budget = Some(views::refresh_budget(&self.ctx));
            }
            if self.page == Page::Queue && self.cache.last_queue.is_none() {
                self.cache.last_queue = Some(views::refresh_queue(&self.ctx));
            }
            views::central_page(ui, self.page, self.locale, &self.cache);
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
    if std::env::args().any(|a| a == "--smoke") {
        std::process::exit(smoke());
    }
    let app = match MoltCraftApp::open() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("moltcraft-app: {e}");
            std::process::exit(1);
        }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(concat!("MoltCraft ", env!("CARGO_PKG_VERSION")))
            .with_inner_size([1200.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "MoltCraft",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
}