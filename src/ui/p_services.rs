//! Services page: enable/disable Windows services with risk labels and Gamer preset.

use crate::i18n::{tr, Tr};
use crate::services::{
    apply_gamer_preset, inspect, revert_all, set_start_type, start, stop, ServiceDef, ServiceRisk,
    ServiceState, StartType, SERVICES,
};
use crate::theme::{font_bold, font_reg, font_semi, Palette};
use crate::ui::{App, ToastKind};
use crate::widgets::{self, paint_icon, BtnKind, Icon};
use crate::win;
use egui::{
    vec2, Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, RichText, Sense, Stroke, Ui,
};

const ROW_H: f32 = 42.0;

pub fn page_services(app: &mut App, ui: &mut Ui) {
    let p = app.p;
    let is_admin = app.is_admin;

    // Todo el cuerpo de la pagina va dentro de un ScrollArea para poder bajar con la rueda.
    egui::ScrollArea::vertical().show(ui, |ui| {
        app.header(ui, tr(Tr::ServicesTitle), tr(Tr::ServicesSubtitle), |ui| {
            ui.label(
                RichText::new(if is_admin { "ADMIN" } else { "" })
                    .font(font_semi(10.0))
                    .color(p.muted),
            );
        });
        ui.add_space(8.0);

        if !is_admin {
            app.admin_banner(ui, tr(Tr::ServicesAdminRequired));
            ui.add_space(8.0);
        }

        // Filtro por categoria + preset gamer.
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(Tr::ServicesFilter))
                    .font(font_reg(12.5))
                    .color(p.text_2),
            );
            ui.add_space(8.0);
            let mut filter = app.services_filter.clone();
            egui::ComboBox::from_label("")
                .selected_text(filter.clone())
                .show_ui(ui, |ui| {
                    for f in ["All", "Safe", "Caution", "Do Not Touch"] {
                        ui.selectable_value(&mut filter, f.to_string(), f);
                    }
                });
            app.services_filter = filter;
            ui.add_space(16.0);
            if is_admin {
                if widgets::button(
                    ui,
                    &p,
                    tr(Tr::ServicesApplyGamer),
                    Some(Icon::Bolt),
                    BtnKind::Primary,
                    true,
                )
                .clicked()
                {
                    let outcome = apply_gamer_preset(true);
                    app.toast(
                        format!(
                            "{} {} — {} {}",
                            tr(Tr::ServicesGamerPresetApplied),
                            outcome.applied,
                            tr(Tr::ServicesAlready),
                            outcome.already
                        ),
                        ToastKind::Info,
                    );
                    if !outcome.failed.is_empty() {
                        app.toast(
                            format!("{}: {}", tr(Tr::ServicesFailed), outcome.failed.join(", ")),
                            ToastKind::Warn,
                        );
                    }
                }
            }
        });
        ui.add_space(10.0);

        // Lista de servicios.
        let filtered: Vec<&ServiceDef> = SERVICES
            .iter()
            .filter(|s| app.services_filter == "All" || s.category == app.services_filter)
            .collect();

        if filtered.is_empty() {
            ui.label(
                RichText::new(tr(Tr::ServicesNoResults))
                    .font(font_reg(13.0))
                    .italics()
                    .color(p.muted),
            );
        } else {
            for s in filtered {
                service_row(app, ui, &p, s, is_admin);
            }
        }

        ui.add_space(16.0);

        // Boton revertir todo.
        if is_admin {
            ui.horizontal(|ui| {
                if widgets::button(
                    ui,
                    &p,
                    tr(Tr::ServicesRevertAll),
                    Some(Icon::Close),
                    BtnKind::DangerGhost,
                    true,
                )
                .clicked()
                {
                    let (restored, skipped) = revert_all(true);
                    app.toast(
                        format!("{} {}", tr(Tr::ServicesReverted), restored),
                        ToastKind::Success,
                    );
                    if skipped > 0 {
                        app.toast(
                            format!("{} {}", tr(Tr::ServicesSkipped), skipped),
                            ToastKind::Warn,
                        );
                    }
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr(Tr::ServicesRevertDesc))
                        .font(font_reg(11.0))
                        .color(p.muted),
                );
            });
        }
    });
}

fn service_row(app: &mut App, ui: &mut Ui, p: &Palette, s: &ServiceDef, is_admin: bool) {
    let (state, start) =
        inspect(s.service_name).unwrap_or((ServiceState::Unknown, StartType::Demand));
    let enabled = start != StartType::Disabled;

    Frame::new()
        .fill(p.card_2)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(8)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // Toggle Enable/Disable.
                let mut toggled = enabled;
                let changed = widgets::toggle(ui, p, toggled, is_admin).changed();
                if changed {
                    let new_start = if toggled {
                        StartType::Disabled
                    } else {
                        StartType::Auto
                    };
                    if let Err(e) = set_start_type(s.service_name, new_start) {
                        app.toast(e, ToastKind::Error);
                    } else if new_start == StartType::Disabled && state.is_running() {
                        let _ = stop(s.service_name);
                    } else if new_start != StartType::Disabled && !state.is_running() {
                        let _ = crate::services::start(s.service_name);
                    }
                }
                ui.add_space(8.0);

                // Badge de riesgo.
                let risk_color = Color32::from_rgb(
                    ((s.risk.color() >> 16) & 0xFF) as u8,
                    ((s.risk.color() >> 8) & 0xFF) as u8,
                    (s.risk.color() & 0xFF) as u8,
                );
                widgets::badge(ui, p, s.risk.label(), risk_color);
                ui.add_space(8.0);

                // Nombre del servicio.
                ui.label(
                    RichText::new(s.display_name)
                        .font(font_reg(13.0))
                        .color(if enabled { p.text } else { p.text_2 }),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(s.service_name)
                        .font(font_reg(10.5))
                        .italics()
                        .color(p.muted),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // Estado actual.
                    let state_color = if state.is_running() { p.green } else { p.amber };
                    ui.label(
                        RichText::new(state.label())
                            .font(font_reg(10.5))
                            .color(state_color),
                    );
                    ui.add_space(10.0);
                    // Tipo de inicio.
                    ui.label(
                        RichText::new(start.label())
                            .font(font_reg(10.5))
                            .color(p.text_2),
                    );
                });
            });
            ui.add_space(4.0);
            // Descripcion.
            ui.label(RichText::new(s.desc).font(font_reg(11.0)).color(p.text_2));
        });
    ui.add_space(6.0);
}
