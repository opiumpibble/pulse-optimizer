//! Optimize page: profiles, power plan, and Registry tweaks.

use crate::i18n::{tr, Tr};
use crate::power::PowerKind;
use crate::theme::{font_bold, font_reg, font_semi, mix, with_alpha, Palette};
use crate::tweaks::{self, Category, Risk, Tweak, TweakStatus};
use crate::widgets::{self, paint_icon, Icon};
use egui::epaint::Shadow;
use egui::{
    vec2, Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke,
    StrokeKind, Ui,
};

use super::{App, ToastKind};

fn profile_icon(id: &str) -> Icon {
    match id {
        "gaming" => Icon::Bolt,
        "privacidad" => Icon::Shield,
        _ => Icon::Gauge,
    }
}

fn profile_color(id: &str, p: &Palette) -> Color32 {
    match id {
        "gaming" => p.amber,
        "privacidad" => p.green,
        _ => p.cyan,
    }
}

fn power_option(
    ui: &mut Ui,
    p: &Palette,
    width: f32,
    kind: PowerKind,
    selected: bool,
    enabled: bool,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(width, 46.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let resp = resp.on_hover_cursor(if enabled {
        egui::CursorIcon::PointingHand
    } else {
        egui::CursorIcon::Default
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(12);
        let hovered = enabled && resp.hovered();
        let (fill, stroke_c, text_c) = if selected {
            (
                with_alpha(p.accent, 30),
                with_alpha(p.accent, 180),
                p.accent,
            )
        } else if hovered {
            (p.card_hover, with_alpha(p.text, 70), p.text)
        } else {
            (p.card_2, p.border, p.text_2)
        };
        painter.rect_filled(rect, cr, fill);
        painter.rect_stroke(rect, cr, Stroke::new(1.0, stroke_c), StrokeKind::Inside);
        let icon = match kind {
            PowerKind::Saver => Icon::Shield,
            PowerKind::Balanced => Icon::Gauge,
            PowerKind::High => Icon::Bolt,
            PowerKind::Ultimate => Icon::Sparkles,
        };
        let irect = Rect::from_center_size(
            egui::pos2(rect.left() + 26.0, rect.center().y),
            vec2(18.0, 18.0),
        );
        paint_icon(&painter, irect, icon, text_c, 1.0);
        painter.text(
            egui::pos2(rect.left() + 44.0, rect.center().y),
            Align2::LEFT_CENTER,
            kind.label(),
            if selected {
                font_semi(13.0)
            } else {
                font_reg(13.0)
            },
            text_c,
        );
        if selected {
            let check = Rect::from_center_size(
                egui::pos2(rect.right() - 20.0, rect.center().y),
                vec2(15.0, 15.0),
            );
            paint_icon(&painter, check, Icon::Check, p.accent, 1.2);
        }
    }
    resp.clicked()
}

impl App {
    pub(crate) fn page_optimize(&mut self, ui: &mut Ui) {
        let p = self.p;
        let is_admin = self.is_admin;
        let statuses = self.tweak_status.clone();
        let cat_filter = self.tweak_cat;
        let active_plan = self.active_plan.clone();
        let active_kind = self.active_plan_kind;
        let backup_count = self.backup.entries.len();

        let st_of = |id: &str| -> TweakStatus {
            statuses
                .iter()
                .find(|(tid, _)| *tid == id)
                .map(|(_, s)| *s)
                .unwrap_or(TweakStatus::Inactive)
        };
        let active_total = statuses
            .iter()
            .filter(|(_, s)| *s != TweakStatus::Inactive)
            .count();

        let mut do_restore = false;
        self.header(ui, tr(Tr::OptimizeTitle), tr(Tr::OptimizeSubtitle), |ui| {
            let enabled = active_total > 0;
            let label = if active_total > 0 {
                format!("{} ({active_total})", tr(Tr::RestoreAll))
            } else {
                tr(Tr::RestoreAll).to_string()
            };
            let resp = widgets::button(
                ui,
                &p,
                &label,
                Some(Icon::Refresh),
                widgets::BtnKind::DangerGhost,
                enabled,
            );
            if resp.clicked() && enabled {
                do_restore = true;
            }
        });
        if do_restore {
            self.request_restore_tweaks();
        }

        let mut action_toggle: Option<&'static str> = None;
        let mut action_profile: Option<&'static str> = None;
        let mut action_power: Option<PowerKind> = None;
        let mut new_filter: Option<Option<Category>> = None;

        egui::ScrollArea::vertical()
            .id_salt("opt_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // ---------------------------------------------------------------
                // Perfiles rápidos
                // ---------------------------------------------------------------
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tr(Tr::QuickProfiles))
                            .font(font_semi(15.0))
                            .color(p.text),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::ProfilesDesc))
                            .font(font_reg(12.0))
                            .color(p.muted),
                    );
                });
                ui.add_space(8.0);
                let gap = 12.0;
                let col_w = widgets::col_width(ui.available_width(), 3, gap);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for profile in tweaks::PROFILES.iter() {
                        let applied = profile
                            .tweak_ids
                            .iter()
                            .filter(|id| st_of(id) == TweakStatus::Active)
                            .count();
                        let total = profile.tweak_ids.len();
                        let all_active = applied == total;
                        let color = profile_color(profile.id, &p);
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 10.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(col_w);
                                Frame::new()
                                    .fill(p.card)
                                    .stroke(Stroke::new(
                                        1.0,
                                        if all_active {
                                            with_alpha(color, 100)
                                        } else {
                                            p.border
                                        },
                                    ))
                                    .corner_radius(16)
                                    .inner_margin(Margin::same(14))
                                    .shadow(Shadow {
                                        offset: [0, 6],
                                        blur: 18,
                                        spread: 0,
                                        color: Color32::from_black_alpha(56),
                                    })
                                    .show(ui, |ui| {
                                        ui.set_min_height(128.0);
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        ui.horizontal(|ui| {
                                            let (irect, _) = ui.allocate_exact_size(
                                                vec2(38.0, 38.0),
                                                Sense::hover(),
                                            );
                                            let painter = ui.painter_at(irect);
                                            painter.rect_filled(
                                                irect,
                                                CornerRadius::same(11),
                                                with_alpha(color, 30),
                                            );
                                            painter.rect_stroke(
                                                irect,
                                                CornerRadius::same(11),
                                                Stroke::new(1.0, with_alpha(color, 60)),
                                                StrokeKind::Inside,
                                            );
                                            paint_icon(
                                                &painter,
                                                irect.shrink(10.0),
                                                profile_icon(profile.id),
                                                color,
                                                1.05,
                                            );
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.0;
                                                ui.label(
                                                    egui::RichText::new(profile.name)
                                                        .font(font_semi(14.5))
                                                        .color(p.text),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{applied}/{total} {}",
                                                        tr(Tr::Applied)
                                                    ))
                                                    .font(font_reg(11.0))
                                                    .color(if applied > 0 {
                                                        color
                                                    } else {
                                                        p.muted
                                                    }),
                                                );
                                            });
                                            if all_active {
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Min),
                                                    |ui| {
                                                        widgets::badge(
                                                            ui,
                                                            &p,
                                                            tr(Tr::Applied),
                                                            p.green,
                                                        );
                                                    },
                                                );
                                            }
                                        });
                                        ui.add_space(2.0);
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(profile.desc)
                                                    .font(font_reg(12.0))
                                                    .color(p.text_2),
                                            )
                                            .wrap(),
                                        );
                                        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                                            ui.add_space(2.0);
                                            let label = if all_active {
                                                tr(Tr::ProfileApplied)
                                            } else {
                                                tr(Tr::ApplyProfile)
                                            };
                                            let kind = if all_active {
                                                widgets::BtnKind::Secondary
                                            } else {
                                                widgets::BtnKind::Primary
                                            };
                                            let icon = if all_active {
                                                Some(Icon::Check)
                                            } else {
                                                Some(Icon::Bolt)
                                            };
                                            if widgets::button(
                                                ui,
                                                &p,
                                                label,
                                                icon,
                                                kind,
                                                !all_active,
                                            )
                                            .clicked()
                                            {
                                                action_profile = Some(profile.id);
                                            }
                                        });
                                    });
                            },
                        );
                    }
                });
                ui.add_space(16.0);

                // ---------------------------------------------------------------
                // Plan de energía
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        widgets::card_title(
                            ui,
                            &p,
                            tr(Tr::PowerPlanTitle),
                            Some(Icon::Gauge),
                            p.amber,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}: {active_plan}",
                                    tr(Tr::PowerPlanActive)
                                ))
                                .font(font_semi(12.0))
                                .color(p.text_2),
                            );
                        });
                    });
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::PowerPlanDesc))
                            .font(font_reg(12.0))
                            .color(p.text_2),
                    );
                    ui.add_space(10.0);
                    let gap = 8.0;
                    let w = widgets::col_width(ui.available_width(), 4, gap);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for kind in [
                            PowerKind::Saver,
                            PowerKind::Balanced,
                            PowerKind::High,
                            PowerKind::Ultimate,
                        ] {
                            if power_option(ui, &p, w, kind, active_kind == Some(kind), true) {
                                action_power = Some(kind);
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::PowerPlanNote))
                            .font(font_reg(11.0))
                            .color(p.muted),
                    );
                    let _ = backup_count;
                });
                ui.add_space(16.0);

                // ---------------------------------------------------------------
                // Ajustes del sistema
                // ---------------------------------------------------------------
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tr(Tr::SystemTweaks))
                            .font(font_semi(15.0))
                            .color(p.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let label = if is_admin {
                            tr(Tr::SystemTweaksAdmin)
                        } else {
                            tr(Tr::AdminNeeded)
                        };
                        ui.label(
                            egui::RichText::new(label)
                                .font(font_reg(11.5))
                                .color(if is_admin { p.green } else { p.amber }),
                        );
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    let active_all = statuses
                        .iter()
                        .filter(|(_, s)| *s != TweakStatus::Inactive)
                        .count();
                    if widgets::chip(
                        ui,
                        &p,
                        &format!("{} · {active_all}", tr(Tr::FilterAll)),
                        cat_filter.is_none(),
                        p.accent,
                    )
                    .clicked()
                    {
                        new_filter = Some(None);
                    }
                    for cat in Category::ALL {
                        let total_cat = tweaks::all_tweaks()
                            .iter()
                            .filter(|t| t.category == cat)
                            .count();
                        let active_cat = tweaks::all_tweaks()
                            .iter()
                            .filter(|t| t.category == cat && st_of(t.id) != TweakStatus::Inactive)
                            .count();
                        let label = format!("{} · {active_cat}/{total_cat}", cat.label());
                        if widgets::chip(ui, &p, &label, cat_filter == Some(cat), p.accent)
                            .clicked()
                        {
                            new_filter = Some(Some(cat));
                        }
                    }
                });
                ui.add_space(10.0);

                // Tarjetas de ajustes (2 columnas)
                let list: Vec<&'static Tweak> = tweaks::all_tweaks()
                    .iter()
                    .filter(|t| cat_filter.map(|c| t.category == c).unwrap_or(true))
                    .collect();
                let gap = 12.0;
                let card_w = widgets::col_width(ui.available_width(), 2, gap);
                for pair in list.chunks(2) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for t in pair {
                            ui.allocate_ui_with_layout(
                                vec2(card_w, 10.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_width(card_w);
                                    let status = st_of(t.id);
                                    let on = status.is_on();
                                    let enabled = !(t.admin && !is_admin);
                                    Frame::new()
                                        .fill(p.card)
                                        .stroke(Stroke::new(
                                            1.0,
                                            if status == TweakStatus::Active {
                                                with_alpha(p.accent, 70)
                                            } else {
                                                p.border
                                            },
                                        ))
                                        .corner_radius(16)
                                        .inner_margin(Margin::same(14))
                                        .shadow(Shadow {
                                            offset: [0, 6],
                                            blur: 18,
                                            spread: 0,
                                            color: Color32::from_black_alpha(48),
                                        })
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
                                            let text_w = (ui.available_width() - 56.0).max(120.0);
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 8.0;
                                                ui.allocate_ui_with_layout(
                                                    vec2(text_w, 10.0),
                                                    Layout::top_down(Align::Min),
                                                    |ui| {
                                                        ui.set_width(text_w);
                                                        ui.spacing_mut().item_spacing.y = 4.0;
                                                        ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(t.name)
                                                                    .font(font_semi(14.0))
                                                                    .color(p.text),
                                                            )
                                                            .wrap(),
                                                        );
                                                        ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(t.desc)
                                                                    .font(font_reg(12.0))
                                                                    .color(p.text_2),
                                                            )
                                                            .wrap(),
                                                        );
                                                    },
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Min),
                                                    |ui| {
                                                        let resp =
                                                            widgets::toggle(ui, &p, on, enabled);
                                                        let resp = if enabled {
                                                            resp
                                                        } else {
                                                            resp.on_hover_text(tr(Tr::AdminNeeded))
                                                        };
                                                        if resp.clicked() && enabled {
                                                            action_toggle = Some(t.id);
                                                        }
                                                    },
                                                );
                                            });
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                                                match status {
                                                    TweakStatus::Active => {
                                                        widgets::badge_with_icon(
                                                            ui,
                                                            &p,
                                                            tr(Tr::StatusActive),
                                                            p.green,
                                                            Some(Icon::Check),
                                                        );
                                                    }
                                                    TweakStatus::Partial => {
                                                        widgets::badge_with_icon(
                                                            ui,
                                                            &p,
                                                            tr(Tr::StatusPartial),
                                                            p.amber,
                                                            Some(Icon::Warn),
                                                        );
                                                    }
                                                    TweakStatus::Inactive => {
                                                        widgets::badge(
                                                            ui,
                                                            &p,
                                                            tr(Tr::StatusInactive),
                                                            p.muted,
                                                        );
                                                    }
                                                }
                                                match t.risk {
                                                    Risk::Low => {
                                                        widgets::badge(
                                                            ui,
                                                            &p,
                                                            tr(Tr::RiskLow),
                                                            p.text_2,
                                                        );
                                                    }
                                                    Risk::Medium => {
                                                        widgets::badge_with_icon(
                                                            ui,
                                                            &p,
                                                            tr(Tr::RiskMedium),
                                                            p.amber,
                                                            Some(Icon::Warn),
                                                        );
                                                    }
                                                }
                                                if t.admin && !is_admin {
                                                    widgets::badge_with_icon(
                                                        ui,
                                                        &p,
                                                        tr(Tr::AdminNeeded),
                                                        p.amber,
                                                        Some(Icon::Lock),
                                                    );
                                                }
                                            });
                                            if let Some(note) = t.note {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    let (r, _) = ui.allocate_exact_size(
                                                        vec2(14.0, 14.0),
                                                        Sense::hover(),
                                                    );
                                                    paint_icon(
                                                        ui.painter(),
                                                        r,
                                                        Icon::Info,
                                                        p.muted,
                                                        1.0,
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(note)
                                                                .font(font_reg(11.0))
                                                                .color(p.muted),
                                                        )
                                                        .wrap(),
                                                    );
                                                });
                                            }
                                        });
                                },
                            );
                        }
                    });
                    ui.add_space(2.0);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                    paint_icon(ui.painter(), r, Icon::Shield, p.muted, 1.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(tr(Tr::BackupCount))
                                .font(font_reg(11.5))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(6.0);
            });

        if let Some(f) = new_filter {
            self.tweak_cat = f;
        }
        if let Some(id) = action_toggle {
            self.toggle_tweak(id);
        }
        if let Some(id) = action_profile {
            self.apply_profile(id);
        }
        if let Some(kind) = action_power {
            self.set_power_plan(kind);
        }
        let _ = (
            font_bold as fn(f32) -> egui::FontId,
            ToastKind::Info,
            mix as fn(Color32, Color32, f32) -> Color32,
        );
    }
}
