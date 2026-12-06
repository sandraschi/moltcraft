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
    pub shortcuts: bool,
    pub licenses: bool,
    pub about: bool,
    pub toggle_chat: bool,
    pub goto_queue: bool,
    pub quit: bool,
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
            if ui.button("Toggle chat dock").clicked() {
                actions.toggle_chat = true;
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
            if ui.button("Command Palette").clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button("Help Center").clicked() {
                actions.help_center = true;
                ui.close();
            }
        });
        ui.menu_button("Help", |ui| {
            if ui.button("MoltCraft Help Center").clicked() {
                actions.help_center = true;
                ui.close();
            }
            if ui.button("Command Palette").clicked() {
                actions.command_palette = true;
                ui.close();
            }
            if ui.button("Keyboard Shortcuts").clicked() {
                actions.shortcuts = true;
                ui.close();
            }
            if ui.button("Licenses").clicked() {
                actions.licenses = true;
                ui.close();
            }
            if ui.button("About").clicked() {
                actions.about = true;
                ui.close();
            }
        });
    });
}

pub fn apply_theme(ctx: &egui::Context, theme: ThemeChoice) {
    let mut visuals = match theme {
        ThemeChoice::Dark => egui::Visuals::dark(),
        ThemeChoice::Light => egui::Visuals::light(),
    };
    visuals.override_text_color = Some(match theme {
        ThemeChoice::Dark => egui::Color32::from_rgb(226, 232, 240),
        ThemeChoice::Light => egui::Color32::from_rgb(30, 41, 59),
    });
    ctx.set_visuals(visuals);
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