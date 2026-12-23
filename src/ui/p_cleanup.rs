//! Cleanup page: analysis and safe deletion of temporary files in background.

use crate::cleanup::CleanupId;
use crate::format::{format_bytes, shorten};
use crate::i18n::{tr, Tr};
use crate::theme::{font_bold, font_reg, font_semi, mix, with_alpha, Palette};
use crate::widgets::{self, paint_icon, Icon};
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect, Sense,
    Shape, Stroke, StrokeKind, Ui,
};

use super::{App, CatStatus};

fn cat_color(id: CleanupId, p: &Palette) -> Color32 {
    match id {
        CleanupId::UserTemp => p.amber,
        CleanupId::WindowsTemp => p.blue,
        CleanupId::WindowsUpdate => p.violet,
        CleanupId::Prefetch => p.cyan,
        CleanupId::RecycleBin => p.green,
        CleanupId::ErrorReports => p.pink,
        CleanupId::BrowserCache => p.accent,
        CleanupId::ShaderCache => p.green,
    }
}

fn cat_icon(id: CleanupId) -> Icon {
    match id {
        CleanupId::UserTemp => Icon::Sparkles,
        CleanupId::WindowsTemp => Icon::Gear,
        CleanupId::WindowsUpdate => Icon::Refresh,
        CleanupId::Prefetch => Icon::Bolt,
        CleanupId::RecycleBin => Icon::Trash,
        CleanupId::ErrorReports => Icon::Warn,
        CleanupId::BrowserCache => Icon::Globe,
        CleanupId::ShaderCache => Icon::Gauge,
    }
}

fn paint_spinner(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    color: Color32,
    time: f64,
) {
    let thickness = (radius * 0.30).clamp(1.8, 3.0);
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(thickness, with_alpha(color, 40)),
    );
    let t = time as f32;
    let start = t * 4.2;
    let mut pts: Vec<egui::Pos2> = Vec::new();
    for i in 0..=14 {
        let a = start + (i as f32 / 14.0) * std::f32::consts::TAU * 0.72;
        pts.push(pos2(
            center.x + radius * a.cos(),
            center.y + radius * a.sin(),
        ));
    }
    painter.add(Shape::line(pts.clone(), Stroke::new(thickness, color)));
    if let Some(first) = pts.first() {
        painter.circle_filled(*first, thickness * 0.5, color);
    }
}

fn paint_check(
    painter: &egui::Painter,
    rect: Rect,
    p: &Palette,
    t: f32,
    enabled: bool,
    hovered: bool,
) {
    let cr = CornerRadius::same(6);
    let accent = if enabled {
        p.accent
    } else {
        with_alpha(p.accent, 110)
    };
    let fill = mix(p.card_2, accent, t);
    let stroke_col = if t > 0.5 {
        with_alpha(accent, 200)
    } else if enabled && hovered {
        with_alpha(p.accent, 170)
    } else if enabled {
        p.border_strong
    } else {
        p.border
    };
    painter.rect_filled(rect, cr, fill);
    painter.rect_stroke(rect, cr, Stroke::new(1.2, stroke_col), StrokeKind::Inside);
    if t > 0.05 {
        let base = if enabled {
            p.on_accent
        } else {
            with_alpha(p.on_accent, 150)
        };
        let c = with_alpha(base, (t * 255.0) as u8);
        let pts = vec![
            pos2(rect.left() + 5.6, rect.top() + 11.4),
            pos2(rect.left() + 9.3, rect.top() + 15.0),
            pos2(rect.left() + 16.4, rect.top() + 7.4),
        ];
        painter.add(Shape::line(pts, Stroke::new(2.2, c)));
    }
}

fn summary_block(
    ui: &mut Ui,
    p: &Palette,
    width: f32,
    label: &str,
    value: &str,
    sub: &str,
    color: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 62.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.text(
        pos2(rect.left(), rect.top() + 10.0),
        Align2::LEFT_CENTER,
        label,
        font_semi(10.5),
        p.muted,
    );
    painter.text(
        pos2(rect.left(), rect.top() + 31.0),
        Align2::LEFT_CENTER,
        value,
        font_bold(20.0),
        color,
    );
    painter.text(
        pos2(rect.left(), rect.top() + 52.0),
        Align2::LEFT_CENTER,
        sub,
        font_reg(11.0),
        p.text_2,
    );
}

impl App {
    pub(crate) fn page_cleanup(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ctx = ui.ctx().clone();
        let time = ui.ctx().input(|i| i.time);
        let scanning = self.cu.scanning;
        let cleaning = self.cu.cleaning;

        let mut rescan = false;
        self.header(ui, tr(Tr::CleanupTitle), tr(Tr::CleanupSubtitle), |ui| {
            if scanning || cleaning {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                paint_spinner(ui.painter(), r.center(), 7.5, p.accent, time);
                ui.label(
                    egui::RichText::new(if cleaning {
                        tr(Tr::Cleaning)
                    } else {
                        tr(Tr::Scanning)
                    })
                    .font(font_semi(12.5))
                    .color(p.text_2),
                );
            } else if widgets::button(
                ui,
                &p,
                tr(Tr::Rescan),
                Some(Icon::Refresh),
                widgets::BtnKind::Secondary,
                true,
            )
            .clicked()
            {
                rescan = true;
            }
        });
        if rescan {
            self.start_scan(&ctx);
        }

        egui::ScrollArea::vertical()
            .id_salt("cleanup_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // ---- Totals ----
                let cats = &self.cu.cats;
                let found_files: u64 = cats
                    .iter()
                    .map(|c| {
                        if c.status == CatStatus::Cleaning {
                            c.live_files
                        } else {
                            c.files
                        }
                    })
                    .sum();
                let found_bytes: u64 = cats
                    .iter()
                    .map(|c| {
                        if c.status == CatStatus::Cleaning {
                            c.live_bytes
                        } else {
                            c.bytes
                        }
                    })
                    .sum();
                let selected_files: u64 = cats.iter().filter(|c| c.sel).map(|c| c.files).sum();
                let selected_bytes: u64 = cats.iter().filter(|c| c.sel).map(|c| c.bytes).sum();
                let scanning_cat = cats
                    .iter()
                    .find(|c| c.status == CatStatus::Scanning)
                    .map(|c| c.def.name);
                let ready_count = cats
                    .iter()
                    .filter(|c| matches!(c.status, CatStatus::Ready))
                    .count();

                let done_bytes: u64 = cats
                    .iter()
                    .filter(|c| self.cu.clean_ids.contains(&c.def.id))
                    .map(|c| {
                        if c.status == CatStatus::Cleaning {
                            c.live_bytes
                        } else {
                            c.bytes
                        }
                    })
                    .sum();
                let done_files: u64 = cats
                    .iter()
                    .filter(|c| self.cu.clean_ids.contains(&c.def.id))
                    .map(|c| {
                        if c.status == CatStatus::Cleaning {
                            c.live_files
                        } else {
                            c.files
                        }
                    })
                    .sum();
                let target_bytes = self.cu.clean_target_bytes.max(1);
                let target_files = self.cu.clean_target_files.max(1);
                let clean_frac = (done_bytes as f32 / target_bytes as f32 * 0.7
                    + done_files as f32 / target_files as f32 * 0.3)
                    .clamp(0.0, 1.0);

                let sub_found = if scanning && ready_count < cats.len() {
                    match scanning_cat {
                        Some(name) => {
                            format!("{}: {}", tr(Tr::ScanningCategory), shorten(name, 34))
                        }
                        None => tr(Tr::Loading).to_string(),
                    }
                } else if found_files == 0 {
                    tr(Tr::NoFilesFound).to_string()
                } else {
                    format!("{} {} {}", found_files, tr(Tr::FilesFound), cats.len())
                };

                let mut request_clean = false;
                widgets::card_frame(&p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let gap = 22.0;
                        let right_w = 236.0;
                        let left_w = (ui.available_width() - right_w - gap).max(300.0);
                        let bw = left_w / 3.0;
                        summary_block(
                            ui,
                            &p,
                            bw,
                            tr(Tr::FilesFound),
                            &found_files.to_string(),
                            &sub_found,
                            if scanning { p.text_2 } else { p.text },
                        );
                        summary_block(
                            ui,
                            &p,
                            bw,
                            tr(Tr::RecoverableSpace),
                            &format_bytes(found_bytes),
                            if scanning {
                                tr(Tr::Loading)
                            } else {
                                tr(Tr::Categories)
                            },
                            if scanning { p.text_2 } else { p.text },
                        );
                        summary_block(
                            ui,
                            &p,
                            bw,
                            tr(Tr::Selected),
                            &format_bytes(selected_bytes),
                            &format!("{} {}", selected_files, tr(Tr::FilesFound)),
                            if selected_bytes > 0 {
                                p.accent
                            } else {
                                p.text_2
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if cleaning {
                                ui.allocate_ui_with_layout(
                                    vec2(230.0, 58.0),
                                    Layout::top_down(Align::Max),
                                    |ui| {
                                        ui.set_width(230.0);
                                        ui.spacing_mut().item_spacing.y = 6.0;
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {} {}",
                                                tr(Tr::CleaningProgress),
                                                format_bytes(done_bytes),
                                                format_bytes(target_bytes)
                                            ))
                                            .font(font_semi(12.5))
                                            .color(p.text),
                                        );
                                        widgets::progress_bar(ui, &p, clean_frac, p.accent, 8.0);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {}",
                                                done_files,
                                                tr(Tr::FilesDeleted)
                                            ))
                                            .font(font_reg(11.0))
                                            .color(p.text_2),
                                        );
                                    },
                                );
                            } else {
                                let enabled = !scanning && selected_bytes > 0;
                                let label = if selected_bytes > 0 {
                                    format!(
                                        "{} ({})",
                                        tr(Tr::CleanSelection),
                                        format_bytes(selected_bytes)
                                    )
                                } else {
                                    tr(Tr::CleanSelection).to_string()
                                };
                                if widgets::button(
                                    ui,
                                    &p,
                                    &label,
                                    Some(Icon::Trash),
                                    widgets::BtnKind::Primary,
                                    enabled,
                                )
                                .clicked()
                                {
                                    request_clean = true;
                                }
                            }
                        });
                    });
                });
                if request_clean {
                    self.request_clean();
                }
                if cleaning {
                    ui.ctx().request_repaint();
                }
                ui.add_space(14.0);

                // ---- Lista de categorías ----
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tr(Tr::Categories))
                            .font(font_semi(14.0))
                            .color(p.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let can_edit = !scanning && !cleaning;
                        if widgets::text_button(ui, &p, tr(Tr::SelectAll), p.accent, can_edit)
                            .clicked()
                            && can_edit
                        {
                            let is_admin = self.is_admin;
                            for c in &mut self.cu.cats {
                                let ok = matches!(c.status, CatStatus::Ready)
                                    && c.bytes > 0
                                    && (is_admin || !c.def.needs_admin);
                                c.sel = ok;
                            }
                        }
                        ui.add_space(4.0);
                        if widgets::text_button(ui, &p, tr(Tr::DeselectAll), p.text_2, can_edit)
                            .clicked()
                            && can_edit
                        {
                            for c in &mut self.cu.cats {
                                c.sel = false;
                            }
                        }
                    });
                });
                ui.add_space(8.0);

                let mut toggles: Vec<usize> = Vec::new();
                Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(16)
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        let is_admin = self.is_admin;
                        let row_h = 76.0;
                        let count = self.cu.cats.len();
                        for (idx, c) in self.cu.cats.iter().enumerate() {
                            let selectable = matches!(c.status, CatStatus::Ready)
                                && c.bytes > 0
                                && (is_admin || !c.def.needs_admin);
                            let sense = if selectable {
                                Sense::click()
                            } else {
                                Sense::hover()
                            };
                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(ui.available_width(), row_h), sense);
                            let row_resp = if selectable {
                                resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                            } else {
                                resp
                            };
                            let cy = rect.center().y;
                            let color = cat_color(c.def.id, &p);
                            let cb_rect = Rect::from_center_size(
                                pos2(rect.left() + 28.0, cy),
                                vec2(22.0, 22.0),
                            );
                            let cb_resp = ui.interact(
                                cb_rect,
                                row_resp.id.with("cb"),
                                if selectable {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(rect) {
                                let painter = ui.painter_at(rect);
                                let hovered = row_resp.hovered();
                                let cr = CornerRadius::same(12);
                                if c.sel && selectable {
                                    painter.rect_filled(rect, cr, with_alpha(p.accent, 12));
                                    painter.rect_stroke(
                                        rect,
                                        cr,
                                        Stroke::new(1.0, with_alpha(p.accent, 46)),
                                        StrokeKind::Inside,
                                    );
                                } else if hovered {
                                    painter.rect_filled(rect, cr, p.card_2);
                                }
                                // Casilla
                                let t = ui
                                    .ctx()
                                    .animate_bool_responsive(Id::new(("clean_chk", idx)), c.sel);
                                paint_check(
                                    &painter,
                                    cb_rect,
                                    &p,
                                    t,
                                    selectable,
                                    cb_resp.hovered() || hovered,
                                );

                                // Icono
                                let tile = Rect::from_center_size(
                                    pos2(rect.left() + 78.0, cy),
                                    vec2(40.0, 40.0),
                                );
                                painter.rect_filled(
                                    tile,
                                    CornerRadius::same(11),
                                    with_alpha(color, 28),
                                );
                                painter.rect_stroke(
                                    tile,
                                    CornerRadius::same(11),
                                    Stroke::new(1.0, with_alpha(color, 55)),
                                    StrokeKind::Inside,
                                );
                                paint_icon(
                                    &painter,
                                    tile.shrink(10.0),
                                    cat_icon(c.def.id),
                                    color,
                                    1.0,
                                );

                                // Textos
                                let name_x = rect.left() + 110.0;
                                let busy =
                                    matches!(c.status, CatStatus::Scanning | CatStatus::Cleaning);
                                let right_edge = if busy {
                                    rect.right() - 52.0
                                } else {
                                    rect.right() - 18.0
                                };
                                let name_color = if matches!(c.status, CatStatus::Idle) {
                                    p.muted
                                } else {
                                    p.text
                                };
                                let g = painter.layout_no_wrap(
                                    c.def.name.to_string(),
                                    font_semi(14.5),
                                    name_color,
                                );
                                painter.galley(
                                    pos2(name_x, cy - 13.0 - g.size().y / 2.0),
                                    g.clone(),
                                    name_color,
                                );
                                if c.def.needs_admin && !is_admin {
                                    let lrect = Rect::from_center_size(
                                        pos2(name_x + g.size().x + 13.0, cy - 13.0),
                                        vec2(13.0, 13.0),
                                    );
                                    paint_icon(&painter, lrect, Icon::Lock, p.amber, 1.05);
                                    painter.text(
                                        pos2(name_x + g.size().x + 23.0, cy - 13.0),
                                        Align2::LEFT_CENTER,
                                        tr(Tr::AdminRequired),
                                        font_semi(10.5),
                                        p.amber,
                                    );
                                }
                                let desc_avail = (rect.right() - 130.0 - name_x).max(80.0);
                                let max_chars = ((desc_avail / 6.05) as usize).max(24);
                                painter.text(
                                    pos2(name_x, cy + 10.0),
                                    Align2::LEFT_CENTER,
                                    shorten(c.def.desc, max_chars),
                                    font_reg(12.0),
                                    p.muted,
                                );

                                // Estado / tamaño
                                let (main, sub, main_color, is_busy) = match c.status {
                                    CatStatus::Idle => (
                                        tr(Tr::CategoryIdle).to_string(),
                                        String::new(),
                                        p.muted,
                                        false,
                                    ),
                                    CatStatus::Scanning => (
                                        if c.live_bytes > 0 {
                                            format_bytes(c.live_bytes)
                                        } else {
                                            tr(Tr::CategoryScanning).to_string()
                                        },
                                        if c.live_files > 0 {
                                            format!("{} {}", c.live_files, tr(Tr::CategoryFiles))
                                        } else {
                                            String::new()
                                        },
                                        p.text_2,
                                        true,
                                    ),
                                    CatStatus::Cleaning => (
                                        format_bytes(c.live_bytes),
                                        format!(
                                            "{} {} · {} {}",
                                            c.live_files,
                                            tr(Tr::CategoryFiles),
                                            c.live_skipped,
                                            tr(Tr::CategorySkipped)
                                        ),
                                        p.text_2,
                                        true,
                                    ),
                                    CatStatus::Ready => {
                                        if c.bytes > 0 {
                                            let sub = if c.skipped > 0 {
                                                format!(
                                                    "{} {} · {} {}",
                                                    c.files,
                                                    tr(Tr::CategoryFiles),
                                                    c.skipped,
                                                    tr(Tr::CategorySkipped)
                                                )
                                            } else {
                                                format!("{} {}", c.files, tr(Tr::CategoryFiles))
                                            };
                                            (format_bytes(c.bytes), sub, p.text, false)
                                        } else if c.skipped > 0 {
                                            (
                                                tr(Tr::CategoryReady).to_string(),
                                                format!(
                                                    "{} {}",
                                                    c.skipped,
                                                    tr(Tr::CategorySkipped)
                                                ),
                                                p.amber,
                                                false,
                                            )
                                        } else if c.files > 0 {
                                            (
                                                format_bytes(0),
                                                format!("{} {}", c.files, tr(Tr::CategoryFiles)),
                                                p.text_2,
                                                false,
                                            )
                                        } else {
                                            (
                                                tr(Tr::CategoryIdle).to_string(),
                                                tr(Tr::CategoryReady).to_string(),
                                                p.text_2,
                                                false,
                                            )
                                        }
                                    }
                                };
                                painter.text(
                                    pos2(right_edge, cy - 10.0),
                                    Align2::RIGHT_CENTER,
                                    main,
                                    font_semi(14.5),
                                    main_color,
                                );
                                if !sub.is_empty() {
                                    painter.text(
                                        pos2(right_edge, cy + 10.0),
                                        Align2::RIGHT_CENTER,
                                        sub,
                                        font_reg(11.0),
                                        p.muted,
                                    );
                                }
                                if is_busy {
                                    paint_spinner(
                                        &painter,
                                        pos2(rect.right() - 28.0, cy),
                                        8.0,
                                        p.accent,
                                        time,
                                    );
                                }
                            }
                            if selectable && (row_resp.clicked() || cb_resp.clicked()) {
                                toggles.push(idx);
                            }
                            if idx + 1 < count {
                                // Separador sutil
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
                for idx in toggles {
                    if let Some(c) = self.cu.cats.get_mut(idx) {
                        c.sel = !c.sel;
                    }
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                    paint_icon(ui.painter(), r, Icon::Info, p.muted, 1.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(tr(Tr::CleanupNote))
                                .font(font_reg(11.5))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(8.0);
            });
    }
}
