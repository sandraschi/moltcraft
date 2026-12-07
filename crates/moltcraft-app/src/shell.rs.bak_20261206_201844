use craft_biz_ui::skins::{SkinId, SkinState};
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Feed,
    Budget,
    Queue,
    Inspirations,
    Settings,
}

impl Page {
    pub const ALL: &[Page] = &[
        Page::Feed,
        Page::Budget,
        Page::Queue,
        Page::Inspirations,
        Page::Settings,
    ];

    pub fn label(self, locale: AppLocale) -> &'static str {
        match (self, locale) {
            (Page::Feed, AppLocale::English) => "Feed triage",
            (Page::Feed, AppLocale::Deutsch) => "Feed-Triage",
            (Page::Budget, AppLocale::English) => "Budget board",
            (Page::Budget, AppLocale::Deutsch) => "Budget-Tafel",
            (Page::Queue, AppLocale::English) => "Draft queue",
            (Page::Queue, AppLocale::Deutsch) => "Entwurfs-Warteschlange",
            (Page::Inspirations, AppLocale::English) => "Inspirations",
            (Page::Inspirations, AppLocale::Deutsch) => "Inspirationen",
            (Page::Settings, AppLocale::English) => "Settings",
            (Page::Settings, AppLocale::Deutsch) => "Einstellungen",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    Dark,
    Light,
    /// Inugami persona palette (Club Midnight skin).
    Inugami,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppLocale {
    #[default]
    English,
    Deutsch,
}

impl AppLocale {
    pub fn label(self) -> &'static str {
        match self {
            AppLocale::English => "English",
            AppLocale::Deutsch => "Deutsch",
        }
    }

    pub fn shell_lang(self) -> &'static str {
        match self {
            AppLocale::English => "en",
            AppLocale::Deutsch => "de",
        }
    }

    pub fn from_shell_lang(s: &str) -> Self {
        if s == "de" {
            AppLocale::Deutsch
        } else {
            AppLocale::English
        }
    }
}

#[derive(Default)]
pub struct MenuActions {
    pub refresh_feed: bool,
    pub demo_inspire: bool,
    pub show_budget: bool,
    pub reset_demo: bool,
    pub toggle_kill: bool,
    pub open_settings: bool,
    pub theme: Option<ThemeChoice>,
    pub locale: Option<AppLocale>,
    pub command_palette: bool,
    pub help_center: bool,
    pub help_tab: Option<usize>,
    pub shortcuts: bool,
    pub licenses: bool,
    pub about: bool,
    pub toggle_left: bool,
    pub toggle_right: bool,
    pub toggle_status: bool,
    pub goto_queue: bool,
    pub quit: bool,
}

pub fn apply_theme_choice(skin: &mut SkinState, theme: ThemeChoice) {
    match theme {
        ThemeChoice::Dark => skin.select(SkinId::BattleConsole),
        ThemeChoice::Light => skin.select(SkinId::DaylightStudio),
        ThemeChoice::Inugami => skin.select(SkinId::ClubMidnight),
    }
}

/// Floor parity: `override_text_color` is set by [`SkinState::apply_to_ctx`].
pub fn apply_skin(ctx: &egui::Context, skin: &SkinState) {
    skin.apply_to_ctx(ctx);
}

pub fn menu_bar(ui: &mut egui::Ui, actions: &mut MenuActions) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            if ui.button("Refresh feed (demo)").clicked() {
                actions.refresh_feed = true;
                ui.close();
            }
            if ui.button("Exit").clicked() {
                actions.quit = true;
                ui.close();
            }
        });
        ui.menu_button("Edit", |ui| {
            if ui.button("Clear demo store").clicked() {
                actions.reset_demo = true;
                ui.close();
            }
        });
        ui.menu_button("View", |ui| {
            if ui.button("Theme: Dark").clicked() {
                actions.theme = Some(ThemeChoice::Dark);
                ui.close();
            }
            if ui.button("Theme: Light").clicked() {
                actions.theme = Some(ThemeChoice::Light);
                ui.close();
            }
            if ui.button("Theme: Inugami (Club Midnight)").clicked() {
                actions.theme = Some(ThemeChoice::Inugami);
                ui.close();
            }
            ui.separator();
            if ui.button("Language: English").clicked() {
                actions.locale = Some(AppLocale::English);
                ui.close();
            }
            if ui.button("Language: Deutsch").clicked() {
                actions.locale = Some(AppLocale::Deutsch);
                ui.close();
            }
            ui.separator();
            if ui.button("Toggle left workbench").clicked() {
                actions.toggle_left = true;
                ui.close();
            }
            if ui.button("Toggle Inugami chat (right)").clicked() {
                actions.toggle_right = true;
                ui.close();
            }
            if ui.button("Toggle status bar").clicked() {
                actions.toggle_status = true;
                ui.close();
            }
        });
        ui.menu_button("Insert", |ui| {
            if ui.button("Open draft queue page").clicked() {
                actions.goto_queue = true;
                ui.close();
            }
        });
        ui.menu_button("Modify", |ui| {
            if ui.button("Toggle kill switch").clicked() {
                actions.toggle_kill = true;
                ui.close();
            }
        });
        ui.menu_button("Commands", |ui| {
            if ui.button("Refresh demo feed").clicked() {
                actions.refresh_feed = true;
                ui.close();
            }
            if ui.button("Load demo inspirations").clicked() {
                actions.demo_inspire = true;
                ui.close();
            }
            if ui.button("Show budget").clicked() {
                actions.show_budget = true;
                ui.close();
            }
        });
        ui.menu_button("Window", |ui| {
            if ui.button("Command Palette...").clicked() {
                actions.command_palette = true;
                ui.close();
            }
            ui.separator();
            if ui.button("Left workbench").clicked() {
                actions.toggle_left = true;
                ui.close();
            }
            if ui.button("Inugami chat dock").clicked() {
                actions.toggle_right = true;
                ui.close();
            }
            if ui.button("Status bar").clicked() {
                actions.toggle_status = true;
                ui.close();
            }
        });
        ui.menu_button("Help", |ui| {
            if ui.button("Command Palette...").clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button("Keyboard Shortcuts...").clicked() {
                actions.shortcuts = true;
                ui.close();
            }
            ui.separator();
            if ui.button("Getting Started...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_GET_STARTED);
                ui.close();
            }
            if ui.button("Functions...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_FUNCTIONS);
                ui.close();
            }
            if ui.button("Usage (GUI, CLI & MCP)...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_USAGE);
                ui.close();
            }
            if ui.button("Tips & Tricks...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_TIPS);
                ui.close();
            }
            if ui.button("Common Pitfalls & Safety...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_PITFALLS);
                ui.close();
            }
            if ui.button("Planned Extensions...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_PLANNED);
                ui.close();
            }
            if ui.button("Bundled Skills...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_SKILLS);
                ui.close();
            }
            if ui.button("Persona (Inugami)...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_PERSONA);
                ui.close();
            }
            if ui.button("Other Crafts...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_OTHER);
                ui.close();
            }
            if ui.button("Project Files & Docs...").clicked() {
                actions.help_center = true;
                actions.help_tab = Some(crate::help_ui::TAB_DOCS);
                ui.close();
            }
            ui.separator();
            if ui.button("Licenses & Notices...").clicked() {
                actions.licenses = true;
                ui.close();
            }
            if ui.button("About MoltCraft").clicked() {
                actions.about = true;
                ui.close();
            }
        });
    });
}

pub fn sidebar(ui: &mut egui::Ui, page: &mut Page, locale: AppLocale, demo: bool, persona: &str) {
    ui.heading(if locale == AppLocale::Deutsch {
        "Werkzeug"
    } else {
        "Workbench"
    });
    ui.separator();
    ui.label(format!("Persona: {persona}"));
    ui.label(if demo {
        "Mode: demo (fixtures)"
    } else {
        "Mode: live (API key required)"
    });
    ui.separator();
    for p in Page::ALL {
        if ui
            .selectable_label(*page == *p, p.label(locale))
            .clicked()
        {
            *page = *p;
        }
    }
}