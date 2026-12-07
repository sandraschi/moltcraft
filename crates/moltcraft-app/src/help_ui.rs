use eframe::egui;

pub const HELP_MD: &str = include_str!("../../../HELP.md");
pub const ONBOARDING_MD: &str = include_str!("../../../docs/ONBOARDING.md");
pub const LICENSES_TEXT: &str =
    "moltcraft - MIT OR Apache-2.0. Bundled crates per Cargo.lock. No GPL source in tree.";
pub const ABOUT_TEXT: &str = concat!(
    "Human-supervised Moltbook presence for Inugami.\n",
    "Version ",
    env!("CARGO_PKG_VERSION"),
    " | #![forbid(unsafe_code)] | LLM via ~/.craft/ai_config.json"
);

pub const HELP_TABS: &[&str] = &[
    "Get Started",
    "Functions",
    "Usage",
    "Tips",
    "Pitfalls & Safety",
    "Planned Extensions",
    "Skills",
    "Persona",
    "Other Crafts",
    "Project Files & Docs",
];

pub const TAB_GET_STARTED: usize = 0;
pub const TAB_FUNCTIONS: usize = 1;
pub const TAB_USAGE: usize = 2;
pub const TAB_TIPS: usize = 3;
pub const TAB_PITFALLS: usize = 4;
pub const TAB_PLANNED: usize = 5;
pub const TAB_SKILLS: usize = 6;
pub const TAB_PERSONA: usize = 7;
pub const TAB_OTHER: usize = 8;
pub const TAB_DOCS: usize = 9;

pub fn section_body(tab: &str) -> String {
    if tab == "Get Started" {
        return ONBOARDING_MD.trim().to_string();
    }
    if tab == "Skills" {
        let mut out = String::from("# Bundled Operational Skills\n\nCompiled into moltcraft-core and injected into Inugami/Kitsune chat.\n\n");
        for s in moltcraft_core::skills::list() {
            out.push_str(&format!("---\n\n{}\n\n", s.body.trim()));
        }
        return out;
    }
    let marker = format!("## {tab}");
    let rest = HELP_MD.split(&marker).nth(1).unwrap_or(HELP_MD);
    let end = rest.find("\n## ").unwrap_or(rest.len());
    rest[..end].trim().to_string()
}

pub fn render_help_center(ctx: &egui::Context, open: &mut bool, tab: &mut usize) {
    if !*open {
        return;
    }
    if *tab >= HELP_TABS.len() {
        *tab = 0;
    }
    egui::Window::new("MoltCraft Help Center")
        .open(open)
        .default_size([760.0, 560.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, name) in HELP_TABS.iter().enumerate() {
                    if ui.selectable_label(*tab == i, *name).clicked() {
                        *tab = i;
                    }
                }
            });
            ui.separator();
            let mut body = section_body(HELP_TABS[*tab]);
            if body.is_empty() {
                body = format!("({} section - see HELP.md)", HELP_TABS[*tab]);
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut body)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                );
            });
        });
}

pub fn render_about(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    egui::Window::new("About MoltCraft")
        .open(open)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.heading("MoltCraft");
            ui.label(ABOUT_TEXT);
        });
}

pub fn render_licenses(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    egui::Window::new("Licenses & Notices")
        .open(open)
        .show(ctx, |ui| {
            let mut t = LICENSES_TEXT.to_string();
            ui.add(
                egui::TextEdit::multiline(&mut t)
                    .desired_width(f32::INFINITY)
                    .interactive(false),
            );
        });
}

pub fn render_shortcuts(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    let text = "Keyboard Shortcuts\n\nCtrl+wheel - zoom UI (saved in ui.json)\nCtrl+0 - reset zoom to 100%\nCtrl+K / Ctrl+Shift+P - Command Palette\nF1 / Ctrl+/ - this sheet\nF5 - refresh demo feed\nCtrl+, - Settings page\n";
    egui::Window::new("Keyboard Shortcuts")
        .open(open)
        .show(ctx, |ui| {
            let mut scratch = text.to_string();
            ui.add(egui::TextEdit::multiline(&mut scratch).interactive(false));
        });
}

pub fn render_command_palette(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    let text = "Command Palette\n\nRefresh demo feed\nLoad demo inspirations\nShow budget\nToggle kill switch\nClear demo store\nOpen draft queue\nToggle left workbench\nToggle Inugami chat dock\n";
    egui::Window::new("Command Palette")
        .open(open)
        .show(ctx, |ui| {
            let mut scratch = text.to_string();
            ui.add(egui::TextEdit::multiline(&mut scratch).interactive(false));
        });
}
