//! Collapsible Submolt Explorer panel: search, hide crypto/NSFW, active-only filter,
//! sort by posts/subscribers/name, stats, short description, and 1-click open.

use crate::feed_ui::{FeedUiState, SubmoltSort};
use crate::shell::pill_badge;
use craft_biz_ui::skins::{skin_card, SkinPalette};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};
use moltcraft_core::triage::truncate_chars;
use moltcraft_core::Ctx;
use serde_json::Value;

/// Returns `true` if the user selected a submolt (or reset to global) and the feed should reload.
pub fn submolt_browser_panel(
    ui: &mut egui::Ui,
    palette: &SkinPalette,
    ctx: &Ctx,
    state: &mut FeedUiState,
) -> bool {
    let mut picked = false;
    skin_card(ui, palette, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let lbl = ui.label(
                RichText::new("Submolt Explorer:")
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add(
                egui::TextEdit::singleline(&mut state.submolt_search)
                    .desired_width(210.0)
                    .hint_text("Search name or description..."),
            )
            .labelled_by(lbl.id);
            ui.checkbox(&mut state.hide_flagged_submolts, "Hide crypto/nsfw");
            ui.checkbox(&mut state.active_submolts_only, "Active only");
            egui::ComboBox::from_id_salt("submolt_sort")
                .width(105.0)
                .selected_text(match state.submolt_sort {
                    SubmoltSort::Posts => "By posts",
                    SubmoltSort::Subscribers => "By subs",
                    SubmoltSort::Name => "By name",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut state.submolt_sort, SubmoltSort::Posts, "By posts");
                    ui.selectable_value(
                        &mut state.submolt_sort,
                        SubmoltSort::Subscribers,
                        "By subscribers",
                    );
                    ui.selectable_value(&mut state.submolt_sort, SubmoltSort::Name, "By name");
                });
            if ui.button("Reload list").clicked() {
                state.fetch_submolts_async(ctx);
            }
            if state.selected_submolt.is_some() && ui.button("Reset to global").clicked() {
                state.selected_submolt = None;
                state.submolt_browser_open = false;
                picked = true;
            }
        });
        ui.add_space(6.0);

        let q = state.submolt_search.trim().to_lowercase();
        let mut filtered: Vec<Value> = state
            .submolts
            .iter()
            .filter(|m| {
                if state.hide_flagged_submolts && m["flagged"].as_bool() == Some(true) {
                    return false;
                }
                if state.active_submolts_only && m["post_count"].as_i64().unwrap_or(0) <= 0 {
                    return false;
                }
                if !q.is_empty() {
                    let hay = format!(
                        "{} {} {}",
                        m["name"].as_str().unwrap_or(""),
                        m["display_name"].as_str().unwrap_or(""),
                        m["description"].as_str().unwrap_or("")
                    )
                    .to_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        match state.submolt_sort {
            SubmoltSort::Posts => filtered.sort_by(|a, b| {
                b["post_count"]
                    .as_i64()
                    .unwrap_or(0)
                    .cmp(&a["post_count"].as_i64().unwrap_or(0))
            }),
            SubmoltSort::Subscribers => filtered.sort_by(|a, b| {
                b["subscriber_count"]
                    .as_i64()
                    .unwrap_or(0)
                    .cmp(&a["subscriber_count"].as_i64().unwrap_or(0))
            }),
            SubmoltSort::Name => filtered.sort_by(|a, b| {
                a["name"]
                    .as_str()
                    .unwrap_or("")
                    .cmp(b["name"].as_str().unwrap_or(""))
            }),
        }

        if state.loading_submolts {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Loading submolts from www.moltbook.com...");
            });
            return;
        }
        if filtered.is_empty() {
            ui.label(
                RichText::new("No submolts match the current filter.")
                    .color(palette.text_secondary),
            );
            return;
        }

        egui::ScrollArea::vertical()
            .id_salt("submolt_browser_scroll")
            .max_height(210.0)
            .show(ui, |ui| {
                for m in &filtered {
                    let name = m["name"].as_str().unwrap_or("");
                    let display = m["display_name"].as_str().unwrap_or(name);
                    let desc = m["description"].as_str().unwrap_or("");
                    let subs = m["subscriber_count"].as_i64().unwrap_or(0);
                    let posts = m["post_count"].as_i64().unwrap_or(0);
                    let flagged = m["flagged"].as_bool() == Some(true);
                    let is_cur = state.selected_submolt.as_deref() == Some(name);

                    egui::Frame::new()
                        .fill(if is_cur {
                            Color32::from_rgba_unmultiplied(
                                palette.accent_a.r(),
                                palette.accent_a.g(),
                                palette.accent_a.b(),
                                if palette.is_light { 30 } else { 42 },
                            )
                        } else {
                            palette.chassis
                        })
                        .stroke(Stroke::new(
                            if is_cur { 1.4 } else { 1.0 },
                            if is_cur {
                                palette.accent_a
                            } else {
                                palette.card_border
                            },
                        ))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(7))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!("m/{name}"))
                                        .monospace()
                                        .strong()
                                        .color(palette.accent_a),
                                );
                                if display != name {
                                    ui.label(
                                        RichText::new(display).strong().color(palette.text_primary),
                                    );
                                }
                                if flagged {
                                    pill_badge(
                                        ui,
                                        m["category"].as_str().unwrap_or("flagged"),
                                        palette.accent_warn,
                                        palette,
                                    );
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("Open feed").clicked() {
                                            state.selected_submolt = Some(name.to_string());
                                            state.submolt_browser_open = false;
                                            picked = true;
                                        }
                                        ui.label(
                                            RichText::new(format!("{posts} posts  |  {subs} subs"))
                                                .size(11.5)
                                                .monospace()
                                                .color(palette.text_secondary),
                                        );
                                    },
                                );
                            });
                            if !desc.is_empty() {
                                ui.label(
                                    RichText::new(truncate_chars(desc, 180))
                                        .size(12.0)
                                        .color(palette.text_secondary),
                                );
                            }
                        });
                    ui.add_space(4.0);
                }
            });
    });
    picked
}
