//! Page "Game Mode": per-game profiles, boost with one click / automatic and safe restore.

use crate::gaming::{detect_game_process, BoostPlan, GamePriority, GameProfile, LastSession};
use crate::i18n::{tr, Tr};
use crate::theme::{font_bold, font_reg, font_semi, with_alpha, Palette};
use crate::ui::{App, ToastKind};
use crate::widgets::{self, paint_icon, BtnKind, Icon};
use crate::win;
use egui::{
    vec2, Align, Color32, CornerRadius, Frame, Id, Layout, Margin, RichText, Sense, Stroke, Ui,
};

const LIST_W: f32 = 340.0;

pub fn page_gaming(app: &mut App, ui: &mut Ui) {
    let is_admin = app.is_admin;
    let self_pid = std::process::id();
    let p = app.p; // Palette es Copy

    // Notify once if a stale boost was recovered on startup.
    if app.gaming.take_recovered() {
        app.toast(tr(Tr::GamingRecovered), ToastKind::Info);
    }

    // Todo el cuerpo de la pagina va dentro de un ScrollArea para poder bajar con la rueda.
    egui::ScrollArea::vertical().show(ui, |ui| {
        app.header(ui, tr(Tr::GamingTitle), tr(Tr::GamingSubtitle), |ui| {
            let active = app.gaming.active;
            let chip_label = if active {
                tr(Tr::GamingStatusActive)
            } else {
                tr(Tr::GamingStatusInactive)
            };
            let chip_color = if active { p.green } else { p.amber };
            widgets::chip(ui, &p, chip_label, active, chip_color);
        });
        ui.add_space(8.0);

        if !is_admin {
            app.admin_banner(ui, tr(Tr::GamingAdminRequiredDesc));
            ui.add_space(8.0);
        }

        // -----------------------------------------------------------------------
        // Barra de acciones: auto-boost + boost/detener
        // -----------------------------------------------------------------------
        ui.horizontal(|ui| {
            ui.set_min_width(LIST_W);
            let active = app.gaming.active;
            let ab_label = if app.gaming.cfg.auto_boost {
                format!("{} (ON)", tr(Tr::GamingAutoBoost))
            } else {
                tr(Tr::GamingAutoBoost).to_string()
            };
            if widgets::button(
                ui,
                &p,
                &ab_label,
                Some(Icon::Bolt),
                widgets::BtnKind::Secondary,
                true,
            )
            .clicked()
            {
                app.gaming.cfg.auto_boost = !app.gaming.cfg.auto_boost;
                app.gaming.save();
            }
            ui.add_space(8.0);
            if active {
                if widgets::button(
                    ui,
                    &p,
                    tr(Tr::GamingStopBtn),
                    Some(Icon::Close),
                    widgets::BtnKind::Danger,
                    true,
                )
                .clicked()
                {
                    if let Some(ls) = app.gaming.end_boost() {
                        app.toast(
                            format!(
                                "{} {} — {}",
                                tr(Tr::GamingSessionEnded),
                                ls.game,
                                fmt_duration(ls.duration_secs)
                            ),
                            ToastKind::Info,
                        );
                    }
                }
            } else {
                if widgets::button(
                    ui,
                    &p,
                    tr(Tr::GamingBoostBtn),
                    Some(Icon::Bolt),
                    widgets::BtnKind::Primary,
                    true,
                )
                .clicked()
                {
                    let procs = app.monitor.processes.clone();
                    do_manual_boost(app, is_admin, &procs, self_pid);
                }
            }
        });
        ui.add_space(8.0);

        // -----------------------------------------------------------------------
        // Tarjeta principal: estado y acciones aplicadas
        // -----------------------------------------------------------------------
        Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                let active = app.gaming.active;
                ui.horizontal(|ui| {
                    let (irect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                    let painter = ui.painter_at(irect);
                    painter.rect_filled(
                        irect,
                        CornerRadius::same(5),
                        with_alpha(if active { p.green } else { p.muted }, 22),
                    );
                    paint_icon(
                        &painter,
                        irect.shrink(4.0),
                        if active { Icon::Bolt } else { Icon::Gamepad },
                        if active { p.green } else { p.text_2 },
                        1.1,
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr(Tr::GamingMode))
                            .font(font_bold(15.0))
                            .color(p.text),
                    );
                    if active {
                        if let Some(name) = &app.gaming.game_name {
                            ui.label(
                                RichText::new(format!("— {}", name))
                                    .font(font_reg(13.0))
                                    .color(p.text_2),
                            );
                        }
                        if let Some(started) = app.gaming.started {
                            let secs = started.elapsed().as_secs();
                            ui.label(
                                RichText::new(format!("({}s)", secs))
                                    .font(font_reg(12.0))
                                    .color(p.muted),
                            );
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(tr(Tr::GamingModeDesc))
                        .font(font_reg(12.5))
                        .color(p.text_2),
                );

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(10.0);

                ui.label(
                    RichText::new(tr(Tr::GamingAppliedActions))
                        .font(font_semi(12.5))
                        .color(p.text),
                );
                ui.add_space(4.0);
                if app.gaming.notes.is_empty() && !app.gaming.active {
                    ui.label(
                        RichText::new("—")
                            .font(font_reg(13.0))
                            .italics()
                            .color(p.muted),
                    );
                } else {
                    egui::Grid::new("gaming_actions_grid")
                        .num_columns(2)
                        .spacing(vec2(10.0, 4.0))
                        .show(ui, |ui| {
                            for note in &app.gaming.notes {
                                let icon = if note.ok { Icon::Check } else { Icon::Warn };
                                let color = if note.ok { p.green } else { p.amber };
                                let (irect, _) =
                                    ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                let painter = ui.painter_at(irect);
                                paint_icon(&painter, irect, icon, color, 1.0);
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(&note.label)
                                        .font(font_reg(12.5))
                                        .color(if note.ok { p.text } else { p.text_2 }),
                                );
                                ui.end_row();
                            }
                        });
                }
            });

        ui.add_space(14.0);

        // -----------------------------------------------------------------------
        // Ajustes del boost
        // -----------------------------------------------------------------------
        boost_settings_card(app, &p, ui);
        ui.add_space(14.0);

        // -----------------------------------------------------------------------
        // Mis juegos
        // -----------------------------------------------------------------------
        games_list_card(app, &p, ui);
        ui.add_space(14.0);

        // -----------------------------------------------------------------------
        // Apps en segundo plano
        // -----------------------------------------------------------------------
        bg_apps_card(app, &p, ui);
        ui.add_space(14.0);

        // -----------------------------------------------------------------------
        // Ultima sesion
        // -----------------------------------------------------------------------
        if let Some(ls) = app.gaming.cfg.last_session.clone() {
            last_session_card(ui, &p, &ls);
            ui.add_space(14.0);
        }

        // Modales.
        add_game_modal(app);
        edit_profile_modal(app, ui);
    });
}

fn fmt_duration(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    if m > 0 {
        format!("{} min {} s", m, s)
    } else {
        format!("{} s", s)
    }
}

fn do_manual_boost(
    app: &mut App,
    is_admin: bool,
    procs: &[crate::monitor::ProcInfo],
    self_pid: u32,
) {
    let profile = app
        .gaming
        .armed
        .take()
        .and_then(|id| app.gaming.cfg.games.iter().find(|g| g.id == id).cloned());
    let game_pid = profile
        .as_ref()
        .and_then(|pf| detect_game_process(&[pf.clone()], procs).map(|(_, pid)| pid));
    let result = app
        .gaming
        .begin_boost(profile, game_pid, is_admin, procs, self_pid);
    match result {
        Ok(notes) => {
            if notes.iter().any(|n| n.ok) {
                app.toast(
                    format!(
                        "{} {}",
                        tr(Tr::GamingBoostActive),
                        app.gaming.game_name.as_deref().unwrap_or("game")
                    ),
                    ToastKind::Success,
                );
            } else if notes.iter().any(|n| !n.ok) {
                app.toast(tr(Tr::GamingAdminRequired).to_string(), ToastKind::Warn);
            }
        }
        Err(e) => app.toast(e, ToastKind::Error),
    }
}

/// Tarjeta de toggles del boost.
fn boost_settings_card(app: &mut App, p: &Palette, ui: &mut Ui) {
    let is_admin = app.is_admin;
    let cfg = &mut app.gaming.cfg;

    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            widgets::card_title(ui, p, tr(Tr::GamingMode), Some(Icon::Bolt), p.accent);
            ui.add_space(8.0);

            toggle_row(
                ui,
                p,
                tr(Tr::GamingAutoBoost),
                tr(Tr::GamingAutoBoostDesc),
                &mut cfg.auto_boost,
                true,
                Icon::Bolt,
            );
            toggle_row(
                ui,
                p,
                tr(Tr::GamingPurgeStandby),
                tr(Tr::GamingPurgeStandbyDesc),
                &mut cfg.purge_standby,
                is_admin,
                Icon::Memory,
            );
            toggle_row(
                ui,
                p,
                tr(Tr::GamingMuteNotifications),
                tr(Tr::GamingMuteNotificationsDesc),
                &mut cfg.mute_notifications,
                true,
                Icon::Close,
            );
            toggle_row(
                ui,
                p,
                tr(Tr::GamingPauseUpdates),
                tr(Tr::GamingPauseUpdatesDesc),
                &mut cfg.pause_updates,
                is_admin,
                Icon::Clock,
            );
            toggle_row(
                ui,
                p,
                tr(Tr::GamingSuspendBg),
                tr(Tr::GamingSuspendBgDesc),
                &mut cfg.suspend_bg,
                true,
                Icon::Refresh,
            );
            toggle_row(
                ui,
                p,
                tr(Tr::GamingTimerResolution),
                tr(Tr::GamingTimerResolutionDesc),
                &mut cfg.timer_resolution,
                true,
                Icon::Clock,
            );
        });
}

fn toggle_row(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    desc: &str,
    checked: &mut bool,
    enabled: bool,
    _ic: Icon,
) {
    ui.horizontal(|ui| {
        let changed = widgets::toggle(ui, p, *checked, enabled).changed();
        if changed {
            *checked = !*checked;
        }
        ui.add_space(10.0);
        ui.label(RichText::new(label).font(font_reg(13.0)).color(p.text));
        ui.add_space(6.0);
        ui.label(RichText::new(desc).font(font_reg(11.0)).color(p.muted));
        if !enabled {
            ui.add_space(8.0);
            widgets::badge(ui, p, "ADMIN", p.amber);
        }
    });
}

/// Tarjeta de la lista de juegos.
fn games_list_card(app: &mut App, p: &Palette, ui: &mut Ui) {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            widgets::card_title(ui, p, tr(Tr::GamingMyGames), Some(Icon::Gamepad), p.accent);
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(Tr::GamingMyGamesSubtitle))
                        .font(font_reg(12.5))
                        .color(p.text_2),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(
                        ui,
                        p,
                        tr(Tr::GamingRescan),
                        Some(Icon::Refresh),
                        widgets::BtnKind::Secondary,
                        true,
                    )
                    .clicked()
                    {
                        let added = app.gaming.rescan();
                        app.toast(
                            format!("{} {}", added, tr(Tr::GamingRescanDesc)),
                            ToastKind::Info,
                        );
                    }
                    ui.add_space(8.0);
                    if widgets::button(
                        ui,
                        p,
                        tr(Tr::GamingAddGame),
                        Some(Icon::Bolt),
                        widgets::BtnKind::Primary,
                        true,
                    )
                    .clicked()
                    {
                        app.gaming_pick_exe = Some(String::new());
                    }
                });
            });
            ui.add_space(10.0);

            let games: Vec<GameProfile> = app.gaming.cfg.games.iter().cloned().collect();

            if games.is_empty() {
                ui.label(
                    RichText::new(tr(Tr::GamingNoGames))
                        .font(font_reg(13.0))
                        .italics()
                        .color(p.muted),
                );
                ui.label(
                    RichText::new(tr(Tr::GamingNoGamesDesc))
                        .font(font_reg(11.5))
                        .color(p.muted),
                );
            } else {
                for g in games {
                    game_row(app, ui, p, g);
                }
            }

            if !app.gaming.cfg.ignored.is_empty() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if widgets::button(
                        ui,
                        p,
                        tr(Tr::GamingRestoreRemoved),
                        None,
                        widgets::BtnKind::Ghost,
                        true,
                    )
                    .clicked()
                    {
                        app.gaming.restore_removed();
                        app.toast(tr(Tr::GamingIgnored).to_string(), ToastKind::Info);
                    }
                    ui.label(
                        RichText::new(format!("({})", app.gaming.cfg.ignored.len()))
                            .font(font_reg(11.0))
                            .color(p.muted),
                    );
                });
            }
        });
}

fn game_row(app: &mut App, ui: &mut Ui, p: &Palette, g: GameProfile) {
    Frame::new()
        .fill(p.card_2)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(8)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // Toggle habilitado.
                let enabled = g.enabled;
                let toggled = widgets::toggle(ui, p, enabled, true).changed();
                if toggled {
                    if let Some(gg) = app.gaming.cfg.games.iter_mut().find(|x| x.id == g.id) {
                        gg.enabled = !gg.enabled;
                        app.gaming.save();
                    }
                }
                ui.add_space(8.0);

                // Icono de origen.
                let (src_ic, src_col) = match g.source {
                    crate::gaming::GameSource::Steam => {
                        (Icon::Grid, Color32::from_rgb(0x66, 0xC0, 0xF4))
                    }
                    crate::gaming::GameSource::Epic => {
                        (Icon::Gamepad, Color32::from_rgb(0xF1, 0x2E, 0x51))
                    }
                    crate::gaming::GameSource::Manual => (Icon::Lock, p.text_2),
                };
                let (irect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                let painter = ui.painter_at(irect);
                paint_icon(&painter, irect, src_ic, src_col, 1.0);
                ui.add_space(6.0);

                // Nombre del juego.
                ui.label(
                    RichText::new(&g.name)
                        .font(font_reg(13.0))
                        .color(if g.enabled { p.text } else { p.text_2 }),
                );
                ui.add_space(6.0);
                widgets::badge(ui, p, g.source.label(), p.accent_soft);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // Lanzar.
                    if widgets::button(
                        ui,
                        p,
                        tr(Tr::GamingLaunch),
                        Some(Icon::Bolt),
                        widgets::BtnKind::Ghost,
                        g.enabled,
                    )
                    .clicked()
                    {
                        launch_game(app, &g);
                    }
                    ui.add_space(6.0);
                    // Editar perfil.
                    if widgets::button(
                        ui,
                        p,
                        tr(Tr::GamingEditProfile),
                        None,
                        widgets::BtnKind::Ghost,
                        true,
                    )
                    .clicked()
                    {
                        app.gaming_edit_id = Some(g.id.clone());
                        app.gaming_edit_draft = Some(g.clone());
                    }
                    ui.add_space(6.0);
                    // Quitar.
                    if widgets::button(
                        ui,
                        p,
                        tr(Tr::GamingRemove),
                        Some(Icon::Trash),
                        BtnKind::DangerGhost,
                        true,
                    )
                    .clicked()
                    {
                        if let Some(name) = app.gaming.remove_game(&g.id) {
                            app.toast(
                                format!("{} {}", tr(Tr::GamingRemove), name),
                                ToastKind::Info,
                            );
                        }
                    }
                });
            });
            ui.add_space(4.0);
            // Detalles del perfil.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        tr(Tr::GamingPriority),
                        g.priority.label()
                    ))
                    .font(font_reg(11.0))
                    .color(p.text_2),
                );
                ui.add_space(12.0);
                if let Some(cores) = &g.affinity {
                    if !cores.is_empty() {
                        ui.label(
                            RichText::new(format!(
                                "CPU: {} {}",
                                cores.len(),
                                tr(Tr::GamingAffinity)
                            ))
                            .font(font_reg(11.0))
                            .color(p.text_2),
                        );
                    }
                }
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!("{}: {}", tr(Tr::GamingPowerPlan), g.plan.label()))
                        .font(font_reg(11.0))
                        .color(p.text_2),
                );
            });
        });
}

fn launch_game(app: &mut App, g: &GameProfile) {
    if let Some(launch) = &g.launch {
        if launch.starts_with("steam://") || launch.starts_with("com.epicgames.launcher://") {
            let _ = win::run_hidden("cmd", &["/C", "start", "", launch]);
        } else {
            let _ = win::run_hidden(launch, &[]);
        }
        app.gaming.armed = Some(g.id.clone());
        app.toast(
            format!("{} {}", tr(Tr::GamingLaunch), g.name),
            ToastKind::Info,
        );
    } else if !g.exe_path.is_empty() {
        let _ = win::run_hidden(&g.exe_path, &[]);
        app.gaming.armed = Some(g.id.clone());
        app.toast(
            format!("{} {}", tr(Tr::GamingLaunch), g.name),
            ToastKind::Info,
        );
    }
}

/// Tarjeta de apps en segundo plano.
fn bg_apps_card(app: &mut App, p: &Palette, ui: &mut Ui) {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            widgets::card_title(ui, p, tr(Tr::GamingBgApps), Some(Icon::Refresh), p.accent);
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr(Tr::GamingBgAppsDesc))
                    .font(font_reg(12.5))
                    .color(p.text_2),
            );
            ui.add_space(10.0);

            let cfg = &mut app.gaming.cfg;
            for bg in &mut cfg.bg_apps {
                ui.horizontal(|ui| {
                    let checked = bg.enabled;
                    if widgets::toggle(ui, p, checked, true).changed() {
                        bg.enabled = !bg.enabled;
                    }
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(crate::gaming::bg_label(&bg.exe))
                            .font(font_reg(13.0))
                            .color(p.text),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&bg.exe)
                            .font(font_reg(11.0))
                            .italics()
                            .color(p.muted),
                    );
                });
            }
        });
}

/// Tarjeta de la ultima sesion.
fn last_session_card(ui: &mut Ui, p: &Palette, ls: &LastSession) {
    Frame::new()
        .fill(p.card_2)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(8)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            widgets::card_title(ui, p, tr(Tr::GamingLastSession), Some(Icon::Clock), p.amber);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&ls.game).font(font_bold(14.0)).color(p.text));
                ui.add_space(10.0);
                ui.label(
                    RichText::new(fmt_duration(ls.duration_secs))
                        .font(font_reg(12.0))
                        .color(p.text_2),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("{} {}", ls.actions, tr(Tr::GamingActionsApplied)))
                        .font(font_reg(12.0))
                        .color(p.text_2),
                );
            });
        });
}

/// Modal: agregar juego (selector de .exe).
fn add_game_modal(app: &mut App) {
    if app.gaming_pick_exe.is_none() {
        return;
    }
    let hwnd = 0; // sin owner; funciona como dialogo independiente.
    if let Some(path) = win::pick_exe_file(hwnd, None) {
        match app.gaming.add_manual(std::path::Path::new(&path)) {
            Ok(name) => {
                app.toast(
                    format!("{} {}", tr(Tr::GamingAddGame), name),
                    ToastKind::Success,
                );
            }
            Err(e) => {
                app.toast(e, ToastKind::Error);
            }
        }
    }
    // pick_exe_file es sincronico: siempre devuelve o una ruta o None.
    app.gaming_pick_exe = None;
}

/// Modal: editar perfil de juego.
fn edit_profile_modal(app: &mut App, ui: &mut Ui) {
    let Some(edit_id) = app.gaming_edit_id.clone() else {
        return;
    };
    let Some(draft) = app.gaming_edit_draft.clone() else {
        app.gaming_edit_id = None;
        return;
    };

    let mut draft = draft;
    let mut closed = false;

    egui::Window::new(tr(Tr::GamingEditProfile))
        .id(Id::new("gaming_edit_profile"))
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.set_width(420.0);
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);

            ui.label(
                RichText::new(&draft.name)
                    .font(font_bold(14.0))
                    .color(ui.style().visuals.text_color()),
            );
            ui.add_space(8.0);

            // Prioridad.
            ui.horizontal(|ui| {
                ui.label(tr(Tr::GamingPriority));
                egui::ComboBox::from_id_salt("gaming_edit_priority")
                    .selected_text(draft.priority.label())
                    .show_ui(ui, |ui| {
                        for pr in GamePriority::all() {
                            ui.selectable_value(&mut draft.priority, pr, pr.label());
                        }
                    });
            });
            ui.add_space(6.0);

            // Plan de energia.
            ui.horizontal(|ui| {
                ui.label(tr(Tr::GamingPowerPlan));
                egui::ComboBox::from_id_salt("gaming_edit_plan")
                    .selected_text(draft.plan.label())
                    .show_ui(ui, |ui| {
                        for pl in BoostPlan::all() {
                            ui.selectable_value(&mut draft.plan, pl, pl.label());
                        }
                    });
            });
            ui.add_space(6.0);

            // Afinidad (texto simple, indices separados por coma).
            ui.label(tr(Tr::GamingAffinity));
            let mut aff_str = draft
                .affinity
                .as_ref()
                .map(|v| {
                    v.iter()
                        .map(|i| i.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default();
            let resp = ui.text_edit_singleline(&mut aff_str);
            if resp.lost_focus() {
                if aff_str.trim().is_empty() {
                    draft.affinity = None;
                } else {
                    let cores: Vec<usize> = aff_str
                        .split(',')
                        .filter_map(|s| s.trim().parse::<usize>().ok())
                        .collect();
                    draft.affinity = if cores.is_empty() { None } else { Some(cores) };
                }
            }
            ui.add_space(12.0);

            // Botones.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button(ui, &app.p, tr(Tr::Cancel), None, BtnKind::Secondary, true)
                    .clicked()
                {
                    closed = true;
                }
                ui.add_space(8.0);
                if widgets::button(ui, &app.p, tr(Tr::Save), None, BtnKind::Primary, true).clicked()
                {
                    if let Some(g) = app.gaming.cfg.games.iter_mut().find(|g| g.id == edit_id) {
                        *g = draft;
                        app.gaming.save();
                    }
                    closed = true;
                }
            });
        });

    if closed {
        app.gaming_edit_id = None;
        app.gaming_edit_draft = None;
    }
}
