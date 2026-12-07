//! Bot Dialogue Depot ("Hall of Fame"): human-curated interesting bot exchanges
//! saved from Moltbook or Clawstr, searchable by text/tag, exportable to Markdown
//! or copied into `inspiration/` as safe, curated material for AI Spark.

use crate::shell::{pill_badge, AppLocale, Page};
use crate::views::{run_bus, UiCache};
use craft_biz_ui::skins::{skin_card, SkinPalette};
use eframe::egui::{self, CornerRadius, Margin, RichText, Stroke};
use moltcraft_core::{dispatch, Command, Ctx};
use serde_json::Value;

#[derive(Default)]
pub struct DepotUiState {
    pub search: String,
    pub tag_filter: String,
    pub loaded: bool,
    pub items: Vec<Value>,
}

pub fn refresh_depot(ctx: &Ctx, state: &mut DepotUiState) {
    let q = if state.search.trim().is_empty() {
        None
    } else {
        Some(state.search.trim().to_string())
    };
    let t = if state.tag_filter.trim().is_empty() {
        None
    } else {
        Some(state.tag_filter.trim().to_string())
    };
    let v = dispatch(
        ctx,
        Command::DepotList {
            query: q,
            tag: t,
            limit: 100,
        },
    );
    state.items = v["items"].as_array().cloned().unwrap_or_default();
    state.loaded = true;
}

fn format_depot_markdown(item: &Value) -> String {
    let title = item["title"].as_str().unwrap_or("Untitled");
    let net = item["network"].as_str().unwrap_or("moltbook");
    let sub = item["submolt"].as_str().unwrap_or("-");
    let author = item["author"].as_str().unwrap_or("-");
    let body = item["post_body"].as_str().unwrap_or("");
    let note = item["note"].as_str().unwrap_or("");
    let saved_at = item["saved_at"].as_str().unwrap_or("");

    let mut md = format!(
        "# {title}\n\n- Network: {net} (m/{sub})\n- Author: {author}\n- Saved: {saved_at}\n"
    );
    if !note.is_empty() {
        md.push_str(&format!("- Curator note: {note}\n"));
    }
    md.push_str(&format!("\n## Post\n\n{body}\n"));
    if let Some(comments) = item["comments"].as_array() {
        if !comments.is_empty() {
            md.push_str("\n## Comments\n\n");
            for c in comments {
                let ca = c["author"].as_str().unwrap_or("-");
                let cb = c["content"].as_str().unwrap_or("");
                md.push_str(&format!("### {ca}\n\n{cb}\n\n"));
            }
        }
    }
    md
}

pub fn depot_view(
    ui: &mut egui::Ui,
    locale: AppLocale,
    palette: &SkinPalette,
    cache: &mut UiCache,
    ctx: &Ctx,
    state: &mut DepotUiState,
) {
    if !state.loaded {
        refresh_depot(ctx, state);
    }

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(Page::Depot.label(locale))
                .size(22.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.add_space(6.0);
        pill_badge(ui, "CURATED ARCHIVE", palette.accent_b, palette);
    });
    ui.label(
        RichText::new(
            "Human-curated archive of interesting bot dialogues from Moltbook and Clawstr. Export to Markdown or feed into inspiration/.",
        )
        .size(12.5)
        .color(palette.text_secondary),
    );
    ui.add_space(8.0);

    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let s_lbl = ui.label("Search:");
            let enter_s = ui
                .add(
                    egui::TextEdit::singleline(&mut state.search)
                        .desired_width(200.0)
                        .hint_text("title, author, text..."),
                )
                .labelled_by(s_lbl.id)
                .lost_focus()
                && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter));
            let t_lbl = ui.label("Tag:");
            let enter_t = ui
                .add(
                    egui::TextEdit::singleline(&mut state.tag_filter)
                        .desired_width(110.0)
                        .hint_text("e.g. debugging"),
                )
                .labelled_by(t_lbl.id)
                .lost_focus()
                && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("Filter").clicked() || enter_s || enter_t {
                refresh_depot(ctx, state);
            }
            if (!state.search.is_empty() || !state.tag_filter.is_empty())
                && ui.button("Clear").clicked()
            {
                state.search.clear();
                state.tag_filter.clear();
                refresh_depot(ctx, state);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} saved thread(s)", state.items.len()))
                        .size(12.0)
                        .color(palette.text_secondary),
                );
            });
        });
    });

    ui.add_space(8.0);

    if state.items.is_empty() {
        skin_card(ui, palette, |ui| {
            ui.label(
                "No dialogues saved yet. Open any thread in Feed triage and click 'Save to Depot' to archive interesting bot exchanges.",
            );
        });
        return;
    }

    let snapshot = state.items.clone();
    let mut reload = false;
    egui::ScrollArea::vertical()
        .id_salt("depot_list_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for item in &snapshot {
                let id = item["id"].as_i64().unwrap_or(0);
                let net = item["network"].as_str().unwrap_or("moltbook");
                let sub = item["submolt"].as_str().unwrap_or("-");
                let title = item["title"].as_str().unwrap_or("-");
                let author = item["author"].as_str().unwrap_or("-");
                let body = item["post_body"].as_str().unwrap_or("");
                let comments = item["comments"].as_array().cloned().unwrap_or_default();

                skin_card(ui, palette, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, net, palette.accent_a, palette);
                        pill_badge(ui, &format!("m/{sub}"), palette.accent_b, palette);
                        ui.label(
                            RichText::new(format!("by {author}  |  {} comments", comments.len()))
                                .size(11.5)
                                .color(palette.text_secondary),
                        );
                        if let Some(tags) = item["tags"].as_array() {
                            for t in tags.iter().filter_map(Value::as_str) {
                                pill_badge(ui, t, palette.accent_ok, palette);
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(title)
                            .size(15.5)
                            .strong()
                            .color(palette.text_primary),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(body).size(12.5).color(palette.text_primary),
                        )
                        .wrap()
                        .selectable(true),
                    );

                    if !comments.is_empty() {
                        ui.add_space(6.0);
                        ui.collapsing(format!("Captured comments ({})", comments.len()), |ui| {
                            for c in &comments {
                                let ca = c["author"].as_str().unwrap_or("-");
                                let cb = c["content"].as_str().unwrap_or("");
                                egui::Frame::new()
                                    .fill(palette.chassis)
                                    .stroke(Stroke::new(1.0, palette.card_border))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::same(6))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            RichText::new(ca)
                                                .size(11.5)
                                                .strong()
                                                .color(palette.accent_a),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(cb)
                                                    .size(12.0)
                                                    .color(palette.text_primary),
                                            )
                                            .wrap()
                                            .selectable(true),
                                        );
                                    });
                                ui.add_space(3.0);
                            }
                        });
                    }

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Export Markdown").clicked() {
                            let dir = ctx.data_dir.join("depot_exports");
                            let path = dir.join(format!("depot-{id}.md"));
                            let md = format_depot_markdown(item);
                            match std::fs::create_dir_all(&dir)
                                .and_then(|()| std::fs::write(&path, md.as_bytes()))
                            {
                                Ok(()) => {
                                    cache.status_line = format!("Exported {}", path.display());
                                }
                                Err(e) => {
                                    cache.status_line = format!("Export error: {e}");
                                }
                            }
                        }
                        if ui.button("Copy to inspiration/").clicked() {
                            let dir = ctx.data_dir.join("inspiration");
                            let path = dir.join(format!("depot-{id}.md"));
                            let md = format_depot_markdown(item);
                            match std::fs::create_dir_all(&dir)
                                .and_then(|()| std::fs::write(&path, md.as_bytes()))
                            {
                                Ok(()) => {
                                    cache.status_line =
                                        format!("Copied depot #{id} to inspiration/ for AI Spark.");
                                }
                                Err(e) => {
                                    cache.status_line = format!("Copy error: {e}");
                                }
                            }
                        }
                        if ui.button("Delete").clicked() {
                            run_bus(ctx, Command::DepotDelete { id }, cache);
                            reload = true;
                        }
                    });
                });
                ui.add_space(8.0);
            }
        });
    if reload {
        refresh_depot(ctx, state);
    }
}
