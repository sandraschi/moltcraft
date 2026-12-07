use eframe::egui;

pub const HELP_MD: &str = include_str!("../../../HELP.md");
pub const LICENSES_TEXT: &str =
    "moltcraft - MIT OR Apache-2.0. Bundled crates per Cargo.lock. No GPL source in tree.";
pub const ABOUT_TEXT: &str =
    "Human-supervised Moltbook presence for Inugami. v0.1 Tier 0 workstation floor.";

pub const HELP_TABS: &[&str] = &[
    "Get Started",
    "Functions",
    "Usage",
    "Tips",
    "Safety",
    "Persona",
    "Other Crafts",
];

pub fn section_body(tab: &str) -> String {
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
        .default_size([720.0, 520.0])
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
    egui::Window::new("About")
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
    egui::Window::new("Licenses")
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
  let text = "Keyboard Shortcuts\n\nCtrl+wheel - zoom UI\nF5 - refresh demo feed\nCtrl+K - Command Palette\nCtrl+, - Settings page\n";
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
    let text = "Command Palette\n\nRefresh demo feed\nLoad demo inspirations\nShow budget\nToggle kill switch\nClear demo store\n";
    egui::Window::new("Command Palette")
        .open(open)
        .show(ctx, |ui| {
            let mut scratch = text.to_string();
            ui.add(egui::TextEdit::multiline(&mut scratch).interactive(false));
        });
}