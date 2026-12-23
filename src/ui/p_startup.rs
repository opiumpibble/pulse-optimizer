//! Startup programs page: enable/disable with StartupApproved.

use crate::format::shorten;
use crate::i18n::{tr, Tr};
use crate::startup;
use crate::theme::{font_reg, font_semi, mix, with_alpha, Palette};
use crate::widgets::{self, paint_icon, Icon};
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect, Sense,
    Stroke, StrokeKind, Ui,
};

use super::{App, ToastKind};

fn paint_toggle(painter: &egui::Painter, rect: Rect, p: &Palette, t: f32, enabled: bool) {
    let cr = CornerRadius::same((rect.height() / 2.0) as u8);
    let off = mix(p.card_hover, p.muted, 0.4);
    let on_col = if enabled {
        p.accent
    } else {
        with_alpha(p.accent, 110)
    };
    let bg = mix(off, on_col, t);
    painter.rect_filled(rect, cr, if enabled { bg } else { with_alpha(bg, 150) });
    let knob_r = rect.height() / 2.0 - 3.0;
    let cx = rect.left() + rect.height() / 2.0 + t * (rect.width() - rect.height());
    painter.circle_filled(
        pos2(cx, rect.center().y + 1.0),
        knob_r,
        Color32::from_black_alpha(50),
    );
    painter.circle_filled(
        pos2(cx, rect.center().y),
        knob_r,
        if enabled {
            Color32::WHITE
        } else {
            with_alpha(Color32::WHITE, 150)
        },
    );
}

impl App {
    pub(crate) fn page_startup(&mut self, ui: &mut Ui) {
        let p = self.p;
        let is_admin = self.is_admin;
        let mut reload = false;
        self.header(ui, tr(Tr::StartupTitle), tr(Tr::StartupSubtitle), |ui| {
            if widgets::icon_button(ui, &p, Icon::Refresh, true, tr(Tr::Reload)).clicked() {
                reload = true;
            }
        });
        if reload {
            self.startup_entries = startup::load_entries();
            self.toast(tr(Tr::Loading), ToastKind::Info);
        }

        let total = self.startup_entries.len();
        let enabled_count = self.startup_entries.iter().filter(|e| e.enabled).count();
        let disabled_count = total - enabled_count;

        // Filter bar
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            widgets::badge_with_icon(
                ui,
                &p,
                &format!("{} {}", enabled_count, tr(Tr::EnabledCount)),
                p.green,
                Some(Icon::Check),
            );
            widgets::badge(
                ui,
                &p,
                &format!("{} {}", disabled_count, tr(Tr::DisabledCount)),
                p.muted,
            );
            ui.label(
                egui::RichText::new(format!("{} {}", total, tr(Tr::TotalCount)))
                    .font(font_reg(12.0))
                    .color(p.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::search_box(
                    ui,
                    &p,
                    &mut self.startup_search,
                    tr(Tr::SearchPlaceholder),
                    280.0,
                );
            });
        });
        ui.add_space(12.0);

        if !is_admin {
            self.admin_banner(ui, tr(Tr::AdminBannerStartup));
            ui.add_space(12.0);
        }

        let query = self.startup_search.trim().to_lowercase();
        let indices: Vec<usize> = self
            .startup_entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                query.is_empty()
                    || e.name.to_lowercase().contains(&query)
                    || e.command.to_lowercase().contains(&query)
                    || e.source.to_lowercase().contains(&query)
            })
            .map(|(i, _)| i)
            .collect();

        let mut toggle_idx: Option<usize> = None;
        let time = ui.ctx().input(|i| i.time) as f32;

        Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(16)
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                let list_h = (ui.available_height() - 12.0).max(220.0);
                egui::ScrollArea::vertical()
                    .id_salt("startup_list_scroll")
                    .auto_shrink([false, false])
                    .max_height(list_h)
                    .show(ui, |ui| {
                        if total == 0 {
                            widgets::empty_state(
                                ui,
                                &p,
                                Icon::Power,
                                tr(Tr::NoStartupItems),
                                tr(Tr::NoStartupItemsMsg),
                            );
                            return;
                        }
                        if indices.is_empty() {
                            widgets::empty_state(
                                ui,
                                &p,
                                Icon::Search,
                                tr(Tr::NoSearchResults),
                                tr(Tr::NoSearchResultsMsg),
                            );
                            return;
                        }
                        let count = indices.len();
                        for (pos_i, &idx) in indices.iter().enumerate() {
                            let e = &self.startup_entries[idx];
                            let locked = e.requires_admin && !is_admin;
                            let (rect, resp) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 68.0),
                                if locked {
                                    Sense::hover()
                                } else {
                                    Sense::click()
                                },
                            );
                            let resp = if locked {
                                resp.on_hover_text(tr(Tr::ToggleTooltipAdmin))
                            } else {
                                resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                            };
                            let cy = rect.center().y;
                            let color = if e.enabled { p.accent } else { p.muted };
                            if ui.is_rect_visible(rect) {
                                let painter = ui.painter_at(rect);
                                let hovered = resp.hovered();
                                let cr = CornerRadius::same(12);
                                if hovered && !locked {
                                    painter.rect_filled(rect, cr, p.card_2);
                                }
                                // Icon
                                let tile = Rect::from_center_size(
                                    pos2(rect.left() + 30.0, cy),
                                    vec2(38.0, 38.0),
                                );
                                painter.rect_filled(
                                    tile,
                                    CornerRadius::same(11),
                                    with_alpha(color, 26),
                                );
                                painter.rect_stroke(
                                    tile,
                                    CornerRadius::same(11),
                                    Stroke::new(1.0, with_alpha(color, 55)),
                                    StrokeKind::Inside,
                                );
                                paint_icon(&painter, tile.shrink(10.0), Icon::Power, color, 1.0);

                                let text_x = rect.left() + 62.0;
                                let name_color = if e.enabled { p.text } else { p.text_2 };
                                painter.text(
                                    pos2(text_x, cy - 11.0),
                                    Align2::LEFT_CENTER,
                                    shorten(&e.name, 52),
                                    font_semi(14.0),
                                    name_color,
                                );
                                let right_text_edge = rect.right() - 104.0;
                                let max_cmd =
                                    (((right_text_edge - text_x) / 6.0).max(60.0) as usize).min(96);
                                painter.text(
                                    pos2(text_x, cy + 11.0),
                                    Align2::LEFT_CENTER,
                                    shorten(&e.command, max_cmd),
                                    font_reg(11.5),
                                    p.muted,
                                );

                                // Status text and source
                                let (state_text, state_color) = if locked {
                                    (tr(Tr::StateRequiresAdmin), p.amber)
                                } else if e.enabled {
                                    (tr(Tr::StateEnabled), p.green)
                                } else {
                                    (tr(Tr::StateDisabled), p.muted)
                                };
                                painter.text(
                                    pos2(right_text_edge, cy - 10.0),
                                    Align2::RIGHT_CENTER,
                                    e.source,
                                    font_reg(11.0),
                                    p.muted,
                                );
                                let state_rect = painter.text(
                                    pos2(right_text_edge, cy + 10.0),
                                    Align2::RIGHT_CENTER,
                                    state_text,
                                    font_semi(11.5),
                                    state_color,
                                );
                                if locked {
                                    let lrect = Rect::from_center_size(
                                        pos2(state_rect.left() - 9.0, cy + 10.0),
                                        vec2(12.0, 12.0),
                                    );
                                    paint_icon(&painter, lrect, Icon::Lock, p.amber, 1.05);
                                }

                                // Painted toggle (animated)
                                let t = ui.ctx().animate_bool_responsive(
                                    Id::new(("startup_toggle", idx)),
                                    e.enabled,
                                );
                                let trect = Rect::from_center_size(
                                    pos2(rect.right() - 40.0, cy),
                                    vec2(44.0, 24.0),
                                );
                                paint_toggle(&painter, trect, &p, t, !locked);
                            }
                            if resp.clicked() && !locked {
                                toggle_idx = Some(idx);
                            }
                            if pos_i + 1 < count {
                                let (srect, _) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 1.0),
                                    Sense::hover(),
                                );
                                ui.painter().hline(
                                    (srect.left() + 16.0)..=(srect.right() - 16.0),
                                    srect.center().y,
                                    Stroke::new(1.0, with_alpha(p.text, 10)),
                                );
                            }
                        }
                    });
            });

        if let Some(idx) = toggle_idx {
            if let Some(entry) = self.startup_entries.get(idx).cloned() {
                let new_state = !entry.enabled;
                match startup::set_enabled(&entry, new_state) {
                    Ok(_) => {
                        if let Some(e) = self.startup_entries.get_mut(idx) {
                            e.enabled = new_state;
                        }
                        self.toast(
                            format!(
                                "{} {}",
                                entry.name,
                                if new_state {
                                    tr(Tr::StateEnabled)
                                } else {
                                    tr(Tr::StateDisabled)
                                }
                            ),
                            ToastKind::Success,
                        );
                    }
                    Err(e) => self.toast(e, ToastKind::Error),
                }
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
            paint_icon(ui.painter(), r, Icon::Info, p.muted, 1.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(tr(Tr::StartupNote))
                        .font(font_reg(11.5))
                        .color(p.muted),
                )
                .wrap(),
            );
        });
        let _ = time;
    }
}
