//! Processes page: sortable table, search, and process termination with confirmation.

use crate::format::{dec1, format_bytes, shorten};
use crate::i18n::{tr, Tr};
use crate::monitor::ProcInfo;
use crate::theme::{font_mono, font_reg, font_semi, mix, with_alpha, Palette};
use crate::widgets::{self, paint_icon, Icon};
use crate::win;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect, Sense,
    Stroke, StrokeKind, Ui,
};

use super::{App, Confirm, ConfirmAction, ProcSort, ToastKind};

fn col_layout(right: f32) -> (f32, f32, f32, f32) {
    // (pid_right, cpu_right, mem_right, action_center_x)
    let action_c = right - 56.0;
    let mem_r = right - 112.0;
    let cpu_r = mem_r - 104.0;
    let pid_r = cpu_r - 104.0;
    (pid_r, cpu_r, mem_r, action_c)
}

fn paint_header(ui: &mut Ui, p: &Palette, table_w: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(table_w, 30.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let (pid_r, cpu_r, mem_r, action_c) = col_layout(rect.right());
    let y = rect.center().y;
    let font = font_semi(10.5);
    painter.text(
        pos2(rect.left() + 54.0, y),
        Align2::LEFT_CENTER,
        tr(Tr::Action),
        font.clone(),
        p.muted,
    );
    painter.text(
        pos2(pid_r, y),
        Align2::RIGHT_CENTER,
        tr(Tr::Pid),
        font.clone(),
        p.muted,
    );
    painter.text(
        pos2(cpu_r, y),
        Align2::RIGHT_CENTER,
        tr(Tr::Cpu),
        font.clone(),
        p.muted,
    );
    painter.text(
        pos2(mem_r, y),
        Align2::RIGHT_CENTER,
        tr(Tr::Memory),
        font.clone(),
        p.muted,
    );
    painter.text(
        pos2(action_c, y),
        Align2::CENTER_CENTER,
        tr(Tr::Action),
        font,
        p.muted,
    );
}

impl App {
    pub(crate) fn page_processes(&mut self, ui: &mut Ui) {
        let p = self.p;
        let total = self.monitor.processes.len();
        let self_pid = std::process::id();

        self.header(
            ui,
            tr(Tr::ProcessesTitle),
            tr(Tr::ProcessesSubtitle),
            |ui| {
                widgets::badge_with_icon(
                    ui,
                    &p,
                    &format!("{} {}", total, tr(Tr::ProcessCount)),
                    p.accent,
                    Some(Icon::Cpu),
                );
            },
        );

        // ---- Toolbar ----
        let mut new_sort: Option<ProcSort> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            widgets::search_box(
                ui,
                &p,
                &mut self.proc_search,
                tr(Tr::SearchProcesses),
                300.0,
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(tr(Tr::SortBy))
                    .font(font_reg(12.0))
                    .color(p.muted),
            );
            for (sort, label) in [
                (ProcSort::Cpu, tr(Tr::SortCpu)),
                (ProcSort::Mem, tr(Tr::SortMem)),
                (ProcSort::Name, tr(Tr::SortName)),
            ] {
                let selected = self.proc_sort == sort;
                let arrow = if selected {
                    if self.proc_asc {
                        " ↑"
                    } else {
                        " ↓"
                    }
                } else {
                    ""
                };
                if widgets::chip(ui, &p, &format!("{label}{arrow}"), selected, p.accent).clicked() {
                    new_sort = Some(sort);
                }
            }
        });
        if let Some(sort) = new_sort {
            if self.proc_sort == sort {
                self.proc_asc = !self.proc_asc;
            } else {
                self.proc_sort = sort;
                self.proc_asc = sort == ProcSort::Name;
            }
        }
        ui.add_space(10.0);

        // ---- Filtered and sorted data ----
        let query = self.proc_search.trim().to_lowercase();
        let mut rows: Vec<ProcInfo> = self
            .monitor
            .processes
            .iter()
            .filter(|pr| {
                query.is_empty()
                    || pr.name.to_lowercase().contains(&query)
                    || pr.pid.to_string() == query
                    || pr.pid.to_string().contains(&query)
            })
            .cloned()
            .collect();
        let sort = self.proc_sort;
        let asc = self.proc_asc;
        rows.sort_by(|a, b| {
            let ord = match sort {
                ProcSort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                ProcSort::Cpu => a
                    .cpu
                    .partial_cmp(&b.cpu)
                    .unwrap_or(std::cmp::Ordering::Equal),
                ProcSort::Mem => a.mem.cmp(&b.mem),
            };
            let ord = ord.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            if asc {
                ord
            } else {
                ord.reverse()
            }
        });

        let shown = rows.len();
        ui.horizontal(|ui| {
            let total_cpu: f32 = rows.iter().map(|r| r.cpu.max(0.0)).sum();
            let total_mem: u64 = rows.iter().map(|r| r.mem).sum();
            ui.label(
                egui::RichText::new(format!(
                    "{} {shown} / {total} · {} {}% · {} {}",
                    tr(Tr::ShowingOf),
                    tr(Tr::CpuTotal),
                    dec1(total_cpu),
                    tr(Tr::MemTotal),
                    format_bytes(total_mem)
                ))
                .font(font_reg(11.5))
                .color(p.muted),
            );
        });
        ui.add_space(6.0);

        // ---- Table ----
        let remaining = ui.available_height().max(260.0);
        let table_w = (ui.available_width() - 18.0).max(420.0);
        let row_h = 44.0;
        let time = ui.ctx().input(|i| i.time);
        let mut kill_target: Option<ProcInfo> = None;
        let colors = [p.accent, p.violet, p.green, p.amber, p.blue, p.pink];

        Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(16)
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                paint_header(ui, &p, table_w);
                let (srect, _) = ui.allocate_exact_size(vec2(table_w, 1.0), Sense::hover());
                ui.painter().hline(
                    srect.left()..=srect.right(),
                    srect.center().y,
                    Stroke::new(1.0, with_alpha(p.text, 14)),
                );
                ui.add_space(2.0);
                if rows.is_empty() {
                    widgets::empty_state(
                        ui,
                        &p,
                        Icon::Search,
                        tr(Tr::NoProcessResults),
                        tr(Tr::NoProcessResults),
                    );
                    return;
                }
                let scroll_h = (remaining - 78.0).max(160.0);
                egui::ScrollArea::vertical()
                    .id_salt("proc_scroll")
                    .auto_shrink([false, false])
                    .max_height(scroll_h)
                    .show_rows(ui, row_h, rows.len(), |ui, range| {
                        for i in range {
                            let pr = &rows[i];
                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(table_w, row_h), Sense::hover());
                            let cy = rect.center().y;
                            let protected = pr.pid <= 4
                                || pr.pid == self_pid
                                || win::is_protected_process(&pr.name);
                            let (pid_r, cpu_r, mem_r, action_c) = col_layout(rect.right());
                            if ui.is_rect_visible(rect) {
                                let painter = ui.painter_at(rect);
                                let hovered = resp.hovered();
                                if hovered {
                                    painter.rect_filled(
                                        rect.shrink2(vec2(0.0, 2.0)),
                                        CornerRadius::same(10),
                                        p.card_2,
                                    );
                                }
                                // Avatar
                                let hash = pr
                                    .name
                                    .bytes()
                                    .fold(0u32, |a, b| a.wrapping_mul(33).wrapping_add(b as u32));
                                let color = colors[(hash as usize) % colors.len()];
                                let center = pos2(rect.left() + 28.0, cy);
                                painter.circle_filled(center, 15.0, with_alpha(color, 36));
                                let initial = pr
                                    .name
                                    .chars()
                                    .find(|c| c.is_alphanumeric())
                                    .map(|c| c.to_uppercase().to_string())
                                    .unwrap_or_else(|| "?".to_string());
                                painter.text(
                                    center,
                                    Align2::CENTER_CENTER,
                                    initial,
                                    font_semi(12.0),
                                    color,
                                );

                                // Name
                                let name_max_px = (pid_r - 82.0) - (rect.left() + 52.0);
                                let max_chars = ((name_max_px / 6.8).max(10.0)) as usize;
                                let name_color = if protected { p.text } else { p.text };
                                painter.text(
                                    pos2(rect.left() + 52.0, cy),
                                    Align2::LEFT_CENTER,
                                    shorten(&pr.name, max_chars),
                                    font_semi(13.5),
                                    name_color,
                                );

                                // PID
                                painter.text(
                                    pos2(pid_r, cy),
                                    Align2::RIGHT_CENTER,
                                    pr.pid.to_string(),
                                    font_mono(12.0),
                                    p.text_2,
                                );

                                // CPU
                                let cpu_color = if pr.cpu >= 40.0 {
                                    p.red
                                } else if pr.cpu >= 10.0 {
                                    p.amber
                                } else {
                                    p.text
                                };
                                painter.text(
                                    pos2(cpu_r, cy),
                                    Align2::RIGHT_CENTER,
                                    format!("{}%", dec1(pr.cpu)),
                                    font_semi(12.5),
                                    if pr.cpu < 0.05 { p.muted } else { cpu_color },
                                );

                                // Memory
                                painter.text(
                                    pos2(mem_r, cy),
                                    Align2::RIGHT_CENTER,
                                    format_bytes(pr.mem),
                                    font_reg(12.5),
                                    p.text,
                                );

                                // Action
                                if protected {
                                    let lock_rect = Rect::from_center_size(
                                        pos2(action_c - 26.0, cy),
                                        vec2(12.0, 12.0),
                                    );
                                    paint_icon(&painter, lock_rect, Icon::Lock, p.muted, 1.0);
                                    painter.text(
                                        pos2(action_c - 17.0, cy),
                                        Align2::LEFT_CENTER,
                                        tr(Tr::Protected),
                                        font_semi(10.5),
                                        p.muted,
                                    );
                                } else {
                                    let btn = Rect::from_center_size(
                                        pos2(action_c, cy),
                                        vec2(82.0, 26.0),
                                    );
                                    let bresp = ui.interact(
                                        btn,
                                        Id::new(("proc_kill", pr.pid, pr.name.as_str())),
                                        Sense::click(),
                                    );
                                    let bresp =
                                        bresp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                    let bh = bresp.hovered();
                                    let cr = CornerRadius::same(8);
                                    if bh {
                                        painter.rect_filled(btn, cr, with_alpha(p.red, 34));
                                    }
                                    painter.rect_stroke(
                                        btn,
                                        cr,
                                        Stroke::new(
                                            1.0,
                                            if bh {
                                                with_alpha(p.red, 160)
                                            } else {
                                                with_alpha(p.red, 70)
                                            },
                                        ),
                                        StrokeKind::Inside,
                                    );
                                    painter.text(
                                        btn.center(),
                                        Align2::CENTER_CENTER,
                                        tr(Tr::KillProcess),
                                        font_semi(11.5),
                                        if bh {
                                            mix(p.red, Color32::WHITE, 0.25)
                                        } else {
                                            p.red
                                        },
                                    );
                                    if bresp.clicked() {
                                        kill_target = Some(pr.clone());
                                    }
                                }
                            }
                        }
                    });
            });

        let _ = (time, ToastKind::Info);
        if let Some(pr) = kill_target {
            self.ask(Confirm {
                title: tr(Tr::KillConfirmTitle).to_string(),
                message: tr(Tr::KillConfirmMsg)
                    .replace("{}", &pr.name)
                    .replace("{}", &pr.pid.to_string()),
                confirm_label: tr(Tr::KillConfirmBtn).to_string(),
                danger: true,
                action: ConfirmAction::KillProcess {
                    pid: pr.pid,
                    name: pr.name,
                },
            });
        }
    }
}
