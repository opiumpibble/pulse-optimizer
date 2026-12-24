//! Página de ajustes: apariencia, monitor, datos y copias de seguridad.

use egui::{vec2, Align, Align2, Color32, CornerRadius, Layout, Sense, Stroke, StrokeKind, Ui};

use crate::format::data_dir;
use crate::i18n::{set_language, tr, Language, Tr};
use crate::theme::{font_reg, font_semi, with_alpha, Palette, ACCENTS};
use crate::tweaks::{self, TweakStatus};
use crate::widgets::{self, paint_icon, paint_ring, Icon};

use super::{App, Confirm, ConfirmAction, ToastKind};

fn accent_tile(ui: &mut Ui, p: &Palette, name: &str, color: Color32, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(136.0, 40.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(8);
        let hovered = resp.hovered();
        let (fill, stroke_c) = if selected {
            (with_alpha(color, 22), with_alpha(color, 110))
        } else if hovered {
            (p.card_hover, p.border_strong)
        } else {
            (p.card_2, p.border)
        };
        painter.rect_filled(rect, cr, fill);
        painter.rect_stroke(rect, cr, Stroke::new(1.0, stroke_c), StrokeKind::Inside);
        let c = egui::pos2(rect.left() + 22.0, rect.center().y);
        painter.circle_filled(c, 9.0, color);
        if selected {
            paint_icon(
                &painter,
                egui::Rect::from_center_size(c, vec2(11.0, 11.0)),
                Icon::Check,
                p.on_accent,
                1.6,
            );
        }
        painter.text(
            egui::pos2(rect.left() + 40.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            if selected {
                font_semi(12.5)
            } else {
                font_reg(12.5)
            },
            if selected { p.text } else { p.text_2 },
        );
    }
    resp.clicked()
}

impl App {
    pub(crate) fn page_settings(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ctx = ui.ctx().clone();
        let accent_idx = self.accent_idx;
        let refresh_secs = self.settings.refresh_secs;
        let backup_count = self.backup.entries.len();
        let is_admin = self.is_admin;
        let active_tweaks = tweaks::all_tweaks()
            .iter()
            .filter(|t| tweaks::status(t) != TweakStatus::Inactive)
            .count();
        let total_tweaks = tweaks::all_tweaks().len();
        let data_path = data_dir().display().to_string();

        let mut new_accent: Option<usize> = None;
        let mut new_refresh: Option<u64> = None;
        let mut new_appearance: Option<usize> = None;
        let mut open_folder = false;
        let mut restore_backups = false;
        let mut do_admin = false;

        widgets::page_header(
            ui,
            &p,
            tr(Tr::SettingsTitle),
            tr(Tr::SettingsSubtitle),
            |ui| {
                let edition = tr(Tr::EditionLabel).replace("1.0.0", env!("CARGO_PKG_VERSION"));
                widgets::badge(ui, &p, &edition, p.text_2);
            },
        );
        ui.add_space(14.0);

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // ---------------------------------------------------------------
                // Appearance / Apariencia
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    widgets::card_title(
                        ui,
                        &p,
                        tr(Tr::AppearanceTitle),
                        Some(Icon::Sparkles),
                        p.accent,
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::AppearanceDesc))
                            .font(font_reg(12.0))
                            .color(p.text_2),
                    );
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for (i, a) in ACCENTS.iter().enumerate() {
                            if accent_tile(ui, &p, a.name(), a.primary, i == accent_idx) {
                                new_accent = Some(i);
                            }
                        }
                    });
                });
                ui.add_space(12.0);

                // ---------------------------------------------------------------
                // Appearance style
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    widgets::card_title(
                        ui,
                        &p,
                        tr(Tr::AppearanceStyleTitle),
                        Some(Icon::Gauge),
                        p.accent,
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::AppearanceStyleDesc))
                            .font(font_reg(12.0))
                            .color(p.text_2),
                    );
                    ui.add_space(10.0);
                    let appearance_style = self.settings.appearance_style;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        let styles = [
                            (Tr::AppearanceDark, "Dark"),
                            (Tr::AppearanceAmoled, "AMOLED"),
                        ];
                        for (i, (key, label)) in styles.iter().enumerate() {
                            let selected = appearance_style == i;
                            if widgets::chip(ui, &p, label, selected, p.accent).clicked()
                                && !selected
                            {
                                new_appearance = Some(i);
                            }
                        }
                    });
                });
                ui.add_space(12.0);

                // ---------------------------------------------------------------
                // Monitor
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    widgets::card_title(ui, &p, tr(Tr::MonitorTitle), Some(Icon::Clock), p.cyan);
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::MonitorSubtitle))
                            .font(font_reg(12.0))
                            .color(p.text_2),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for secs in [1u64, 2, 3] {
                            let label =
                                tr(Tr::RefreshIntervalLong).replace("{}", &secs.to_string());
                            if widgets::chip(ui, &p, &label, refresh_secs == secs, p.accent)
                                .clicked()
                                && refresh_secs != secs
                            {
                                new_refresh = Some(secs);
                            }
                        }
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(tr(Tr::RefreshIntervalShort))
                                .font(font_reg(11.5))
                                .color(p.muted),
                        );
                    });
                });
                ui.add_space(12.0);

                // ---------------------------------------------------------------
                // Language / Idioma
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    widgets::card_title(ui, &p, tr(Tr::LangLabel), Some(Icon::Globe), p.blue);
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::LangDesc))
                            .font(font_reg(12.0))
                            .color(p.text_2),
                    );
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for lang in Language::all() {
                            let selected = self.settings.language == lang;
                            let label = lang.label();
                            if widgets::chip(ui, &p, label, selected, p.accent).clicked()
                                && !selected
                            {
                                self.settings.language = lang;
                                set_language(lang);
                                let _ = self.settings.save();
                                self.toast(
                                    &format!("{} {}", tr(Tr::AppearanceDesc), lang.label()),
                                    ToastKind::Info,
                                );
                            }
                        }
                    });
                });
                ui.add_space(12.0);

                // ---------------------------------------------------------------
                // Data & Backups / Datos y copias
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    widgets::card_title(
                        ui,
                        &p,
                        tr(Tr::DataBackupsTitle),
                        Some(Icon::Shield),
                        p.green,
                    );
                    ui.add_space(8.0);

                    // Data folder / Carpeta de datos
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                egui::RichText::new(tr(Tr::DataFolder))
                                    .font(font_semi(13.0))
                                    .color(p.text),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&data_path)
                                        .font(font_reg(11.5))
                                        .color(p.text_2),
                                )
                                .wrap(),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button(
                                ui,
                                &p,
                                tr(Tr::OpenDataFolder),
                                Some(Icon::Drive),
                                widgets::BtnKind::Secondary,
                                true,
                            )
                            .clicked()
                            {
                                open_folder = true;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    let (srect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().hline(
                        srect.left()..=srect.right(),
                        srect.center().y,
                        Stroke::new(1.0, with_alpha(p.text, 14)),
                    );
                    ui.add_space(10.0);

                    // Backups / Copias de seguridad
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                egui::RichText::new(
                                    tr(Tr::BackupsCount)
                                        .replace("{}", &backup_count.to_string())
                                        .replace("{}", &active_tweaks.to_string())
                                        .replace("{}", &total_tweaks.to_string()),
                                )
                                .font(font_semi(13.0))
                                .color(p.text),
                            );
                            ui.label(
                                egui::RichText::new(tr(Tr::BackupsDesc))
                                    .font(font_reg(11.5))
                                    .color(p.muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let enabled = backup_count > 0;
                            if widgets::button(
                                ui,
                                &p,
                                tr(Tr::RestoreBackups),
                                Some(Icon::Refresh),
                                widgets::BtnKind::DangerGhost,
                                enabled,
                            )
                            .clicked()
                                && enabled
                            {
                                restore_backups = true;
                            }
                        });
                    });
                });
                ui.add_space(12.0);

                if !is_admin {
                    // ---------------------------------------------------------------
                    // Administrator Permissions / Permisos de administrador
                    // ---------------------------------------------------------------
                    widgets::card_frame(&p).show(ui, |ui| {
                        widgets::card_title(
                            ui,
                            &p,
                            tr(Tr::AdminSectionTitle),
                            Some(Icon::Shield),
                            p.amber,
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(tr(Tr::AdminSectionDesc))
                                        .font(font_reg(12.0))
                                        .color(p.text_2),
                                )
                                .wrap(),
                            );
                        });
                        ui.add_space(8.0);
                        if widgets::button(
                            ui,
                            &p,
                            tr(Tr::RelaunchAdminBtn),
                            Some(Icon::Shield),
                            widgets::BtnKind::Primary,
                            true,
                        )
                        .clicked()
                        {
                            do_admin = true;
                        }
                    });
                    ui.add_space(12.0);
                }

                // ---------------------------------------------------------------
                // Acerca de
                // ---------------------------------------------------------------
                widgets::card_frame(&p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, CornerRadius::same(10), p.accent);
                        paint_icon(&painter, rect.shrink(11.0), Icon::Pulse, p.on_accent, 1.55);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                egui::RichText::new("Pulse Optimizer")
                                    .font(font_semi(16.0))
                                    .color(p.text),
                            );
                            ui.label(
                                egui::RichText::new(
                                    tr(Tr::EditionLabel)
                                        .replace("1.0.0", env!("CARGO_PKG_VERSION")),
                                )
                                .font(font_reg(12.0))
                                .color(p.text_2),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            widgets::badge(ui, &p, "Rust + egui", p.accent);
                            widgets::badge(ui, &p, "Windows 10", p.blue);
                        });
                    });
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(tr(Tr::AboutDesc))
                                .font(font_reg(12.0))
                                .color(p.text_2),
                        )
                        .wrap(),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                        paint_icon(ui.painter(), r, Icon::Info, p.muted, 1.0);
                        ui.label(
                            egui::RichText::new(tr(Tr::LibsLabel))
                                .font(font_reg(11.0))
                                .color(p.muted),
                        );
                    });
                });
                ui.add_space(10.0);
            });

        // Acciones
        if let Some(idx) = new_accent {
            self.set_accent(&ctx, idx);
        }
        if let Some(secs) = new_refresh {
            self.set_refresh_secs(secs);
            self.toast(
                format!("{} {} {}", tr(Tr::MonitorSection), secs, tr(Tr::Sec)),
                ToastKind::Info,
            );
        }
        if let Some(style) = new_appearance {
            self.set_appearance_style(&ctx, style);
        }
        if open_folder {
            self.open_data_folder();
        }
        if restore_backups {
            self.ask(Confirm {
                title: tr(Tr::RestoreBackups).to_string(),
                message: tr(Tr::RestoreBackupsConfirm).replace("{}", &backup_count.to_string()),
                confirm_label: tr(Tr::RestoreAll).to_string(),
                danger: false,
                action: ConfirmAction::RestoreBackups,
            });
        }
        if do_admin {
            self.relaunch_admin(&ctx);
        }
        let _ = paint_ring;
    }
}
