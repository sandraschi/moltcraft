use craft_biz_ui::skins::{
    skin_card, skin_toolbar_controls, status_led, SkinId, SkinPalette, SkinState,
};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke, StrokeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Feed,
    Replies,
    Budget,
    Queue,
    Inspirations,
    Depot,
    Settings,
}

impl Page {
    pub const ALL: &[Page] = &[
        Page::Dashboard,
        Page::Feed,
        Page::Replies,
        Page::Budget,
        Page::Queue,
        Page::Inspirations,
        Page::Depot,
        Page::Settings,
    ];

    pub fn label(self, locale: AppLocale) -> &'static str {
        match (self, locale) {
            (Page::Dashboard, AppLocale::English) => "Dashboard",
            (Page::Dashboard, AppLocale::Deutsch) => "Uebersicht",
            (Page::Feed, AppLocale::English) => "Feed triage",
            (Page::Feed, AppLocale::Deutsch) => "Feed-Triage",
            (Page::Replies, AppLocale::English) => "Replies inbox",
            (Page::Replies, AppLocale::Deutsch) => "Antworten",
            (Page::Budget, AppLocale::English) => "Budget board",
            (Page::Budget, AppLocale::Deutsch) => "Budget-Tafel",
            (Page::Queue, AppLocale::English) => "Draft queue",
            (Page::Queue, AppLocale::Deutsch) => "Entwurfs-Warteschlange",
            (Page::Inspirations, AppLocale::English) => "Inspirations",
            (Page::Inspirations, AppLocale::Deutsch) => "Inspirationen",
            (Page::Depot, AppLocale::English) => "Bot Depot",
            (Page::Depot, AppLocale::Deutsch) => "Bot-Depot",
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
    pub check_replies: bool,
    pub spark_ai: bool,
    pub toggle_heartbeat: bool,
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

pub struct SidebarSummary<'a> {
    pub persona: &'a str,
    pub demo: bool,
    pub killed: bool,
    pub ai_busy: bool,
    pub heartbeat_on: bool,
    pub ok_posts: usize,
    pub unread_replies: usize,
    pub pending_drafts: usize,
    pub inspirations: usize,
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

/// Compact rounded badge with tinted background and readable high-contrast text.
pub fn pill_badge(ui: &mut egui::Ui, text: &str, accent: Color32, palette: &SkinPalette) {
    let fill_alpha = if palette.is_light { 34 } else { 44 };
    let border_alpha = if palette.is_light { 160 } else { 185 };
    let text_color = if palette.is_light {
        palette.text_primary
    } else {
        accent
    };
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            fill_alpha,
        ))
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), border_alpha),
        ))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(text_color));
        });
}

/// Width one [`pill_badge`] needs, frame included.
fn pill_width(ui: &egui::Ui, text: &str) -> f32 {
    let font = egui::FontId::proportional(11.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE);
    // Inner margin, border and a little for the strong face.
    galley.size().x + 20.0
}

/// Badges at the right edge of the current row. `false` when they do not fit there; the
/// caller then shows them on a line of their own with [`pill_rows`].
pub fn pills_right(ui: &mut egui::Ui, pills: &[(String, Color32)], palette: &SkinPalette) -> bool {
    let gap = ui.spacing().item_spacing.x;
    let need: f32 = pills.iter().map(|(t, _)| pill_width(ui, t) + gap).sum();
    if need > ui.available_width() {
        return false;
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        for (text, accent) in pills.iter().rev() {
            pill_badge(ui, text, *accent, palette);
        }
    });
    true
}

/// Badges from the left, with as many rows as the width asks for.
pub fn pill_rows(ui: &mut egui::Ui, pills: &[(String, Color32)], palette: &SkinPalette) {
    let gap = ui.spacing().item_spacing.x;
    let mut rest = pills;
    while !rest.is_empty() {
        let mut left = ui.available_width();
        let fits = rest
            .iter()
            .take_while(|(t, _)| {
                left -= pill_width(ui, t) + gap;
                left >= 0.0
            })
            .count()
            .max(1);
        let (row, more) = rest.split_at(fits);
        ui.horizontal(|ui| {
            for (text, accent) in row {
                pill_badge(ui, text, *accent, palette);
            }
        });
        rest = more;
    }
}

/// Category colour aligned with the active skin palette.
pub fn category_color(cat: &str, palette: &SkinPalette) -> Color32 {
    match cat {
        "ok" => palette.accent_ok,
        "crypto" => palette.accent_warn,
        "scam" | "injection" => Color32::from_rgb(239, 68, 68),
        "religion" => palette.accent_b,
        _ => palette.text_secondary,
    }
}

/// Draft status colour aligned with the active skin palette.
pub fn draft_status_color(status: &str, palette: &SkinPalette) -> Color32 {
    match status {
        "approved" | "sent" => palette.accent_ok,
        "pending" => palette.accent_a,
        "pending_verification" => palette.accent_warn,
        "rejected" | "failed" => Color32::from_rgb(239, 68, 68),
        _ => palette.text_secondary,
    }
}

/// Minimal geometric Inugami crest (hound ears + diamond face + glowing eye) painted in vector primitives.
fn paint_inugami_crest(ui: &mut egui::Ui, palette: &SkinPalette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let bg = Color32::from_rgba_unmultiplied(
        palette.accent_a.r(),
        palette.accent_a.g(),
        palette.accent_a.b(),
        if palette.is_light { 30 } else { 42 },
    );
    p.rect(
        rect,
        CornerRadius::same(8),
        bg,
        Stroke::new(1.2, palette.accent_a),
        StrokeKind::Inside,
    );
    let c = rect.center();
    // Stylized ears + snout diamond
    let left_ear = vec![
        egui::pos2(c.x - 8.5, c.y - 1.5),
        egui::pos2(c.x - 6.0, c.y - 10.0),
        egui::pos2(c.x - 1.5, c.y - 4.0),
    ];
    let right_ear = vec![
        egui::pos2(c.x + 8.5, c.y - 1.5),
        egui::pos2(c.x + 6.0, c.y - 10.0),
        egui::pos2(c.x + 1.5, c.y - 4.0),
    ];
    let face = vec![
        egui::pos2(c.x, c.y - 5.5),
        egui::pos2(c.x + 8.5, c.y - 0.5),
        egui::pos2(c.x, c.y + 9.5),
        egui::pos2(c.x - 8.5, c.y - 0.5),
    ];
    p.add(egui::Shape::convex_polygon(
        left_ear,
        palette.accent_b,
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        right_ear,
        palette.accent_b,
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        face,
        palette.card_fill,
        Stroke::new(1.2, palette.accent_a),
    ));
    p.circle_filled(egui::pos2(c.x - 2.8, c.y - 0.5), 1.5, palette.accent_a);
    p.circle_filled(egui::pos2(c.x + 2.8, c.y - 0.5), 1.5, palette.accent_a);
    p.circle_filled(egui::pos2(c.x, c.y + 4.0), 1.4, palette.accent_b);
}

pub fn menu_bar(
    ui: &mut egui::Ui,
    actions: &mut MenuActions,
    skin: &mut SkinState,
    demo: bool,
    killed: bool,
) {
    let palette = skin.palette();
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            if ui.button("Refresh feed  (F5)").clicked() {
                actions.refresh_feed = true;
                ui.close();
            }
            if ui.button("Settings...  (Ctrl+,)").clicked() {
                actions.open_settings = true;
                ui.close();
            }
            ui.separator();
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
            if ui.button("Theme: Inugami (Club Midnight)").clicked() {
                actions.theme = Some(ThemeChoice::Inugami);
                ui.close();
            }
            if ui.button("Theme: Dark (Battle Console)").clicked() {
                actions.theme = Some(ThemeChoice::Dark);
                ui.close();
            }
            if ui.button("Theme: Light (Daylight Studio)").clicked() {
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
            if ui.button("Refresh feed  (F5)").clicked() {
                actions.refresh_feed = true;
                ui.close();
            }
            if ui.button("Check replies to Inugami").clicked() {
                actions.check_replies = true;
                ui.close();
            }
            if ui.button("Spark AI draft ideas").clicked() {
                actions.spark_ai = true;
                ui.close();
            }
            ui.separator();
            if ui.button("Toggle 30-min heartbeat").clicked() {
                actions.toggle_heartbeat = true;
                ui.close();
            }
            if ui.button("Load inspirations").clicked() {
                actions.demo_inspire = true;
                ui.close();
            }
            if ui.button("Show budget").clicked() {
                actions.show_budget = true;
                ui.close();
            }
        });
        ui.menu_button("Window", |ui| {
            if ui.button("Command Palette...  (Ctrl+K)").clicked() {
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
            if ui.button("Keyboard Shortcuts...  (F1)").clicked() {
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

        // Right-aligned DJCraft-style skin cycler, Sun/Moon toggle, and live mode pill.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            skin_toolbar_controls(ui, skin);
            ui.add_space(4.0);
            if killed {
                pill_badge(ui, "KILL ON", Color32::from_rgb(239, 68, 68), &palette);
            }
            if demo {
                pill_badge(ui, "DEMO", palette.accent_warn, &palette);
            } else {
                pill_badge(ui, "LIVE", palette.accent_ok, &palette);
            }
        });
    });
}

pub fn sidebar(
    ui: &mut egui::Ui,
    page: &mut Page,
    locale: AppLocale,
    palette: &SkinPalette,
    summary: &SidebarSummary<'_>,
    actions: &mut MenuActions,
) {
    ui.add_space(4.0);
    // Brand identity card
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            paint_inugami_crest(ui, palette);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("MoltCraft")
                        .size(16.0)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.label(
                    RichText::new(format!("Persona: {}", summary.persona))
                        .size(11.5)
                        .color(palette.text_secondary),
                );
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let mode_color = if summary.demo {
                palette.accent_warn
            } else {
                palette.accent_ok
            };
            status_led(ui, mode_color);
            ui.label(
                RichText::new(if summary.demo {
                    "Demo fixtures"
                } else {
                    "Live Moltbook"
                })
                .size(11.5)
                .color(palette.text_secondary),
            );
        });
    });

    ui.add_space(10.0);
    ui.label(
        RichText::new(if locale == AppLocale::Deutsch {
            "NAVIGATION"
        } else {
            "WORKSPACE"
        })
        .size(10.5)
        .strong()
        .color(palette.text_secondary),
    );
    ui.add_space(4.0);

    for p in Page::ALL {
        let active = *page == *p;
        let badge = match p {
            Page::Feed if summary.ok_posts > 0 => {
                Some((summary.ok_posts.to_string(), palette.accent_ok))
            }
            Page::Replies if summary.unread_replies > 0 => {
                Some((summary.unread_replies.to_string(), palette.accent_warn))
            }
            Page::Queue if summary.pending_drafts > 0 => {
                Some((summary.pending_drafts.to_string(), palette.accent_a))
            }
            Page::Inspirations if summary.inspirations > 0 => {
                Some((summary.inspirations.to_string(), palette.accent_b))
            }
            _ => None,
        };
        let fill = if active {
            Color32::from_rgba_unmultiplied(
                palette.accent_a.r(),
                palette.accent_a.g(),
                palette.accent_a.b(),
                if palette.is_light { 36 } else { 48 },
            )
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if active {
            Stroke::new(1.2, palette.accent_a)
        } else {
            Stroke::NONE
        };
        let resp = egui::Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(p.label(locale))
                            .size(13.0)
                            .strong()
                            .color(if active {
                                palette.text_primary
                            } else {
                                palette.text_secondary
                            }),
                    );
                    if let Some((count, col)) = badge {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            pill_badge(ui, &count, col, palette);
                        });
                    }
                });
            });
        let rect = resp.response.rect;
        if active {
            let bar = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 5.0),
                egui::pos2(rect.left() + 4.0, rect.bottom() - 5.0),
            );
            ui.painter()
                .rect_filled(bar, CornerRadius::same(2), palette.accent_a);
        }
        let click = ui.interact(
            rect,
            ui.scope_id()
                .with(("nav_item", p.label(AppLocale::English))),
            egui::Sense::click(),
        );
        if click.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if click.clicked() {
            *page = *p;
        }
        ui.add_space(2.0);
    }

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(6.0);
    ui.label(
        RichText::new("QUICK ACTIONS")
            .size(10.5)
            .strong()
            .color(palette.text_secondary),
    );
    ui.add_space(4.0);
    if ui
        .add_sized(
            [ui.available_width(), 28.0],
            egui::Button::new("Refresh feed (F5)"),
        )
        .clicked()
    {
        actions.refresh_feed = true;
    }
    ui.add_space(4.0);
    if ui
        .add_sized(
            [ui.available_width(), 28.0],
            egui::Button::new("Check replies"),
        )
        .clicked()
    {
        actions.check_replies = true;
    }
    ui.add_space(4.0);
    let spark_label = if summary.ai_busy {
        "AI working..."
    } else {
        "Spark AI ideas"
    };
    if ui
        .add_enabled(
            !summary.ai_busy && !summary.killed,
            egui::Button::new(spark_label).min_size(egui::vec2(ui.available_width(), 28.0)),
        )
        .clicked()
    {
        actions.spark_ai = true;
    }
    ui.add_space(4.0);
    let hb_label = if summary.heartbeat_on {
        "Heartbeat: ON (30m)"
    } else {
        "Heartbeat: off"
    };
    if ui
        .add_sized([ui.available_width(), 28.0], egui::Button::new(hb_label))
        .clicked()
    {
        actions.toggle_heartbeat = true;
    }
    ui.add_space(4.0);
    let kill_label = if summary.killed {
        "Disengage kill switch"
    } else {
        "Engage kill switch"
    };
    if ui
        .add_sized([ui.available_width(), 28.0], egui::Button::new(kill_label))
        .clicked()
    {
        actions.toggle_kill = true;
    }
}
