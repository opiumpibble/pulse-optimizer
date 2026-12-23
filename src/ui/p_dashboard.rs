//! Dashboard page: real-time system status and quick actions.

use crate::i18n::{tr, Tr};
use egui::epaint::Shadow;
use egui::{
    vec2, Align, Align2, Color32, Context, CornerRadius, Frame, Layout, Margin, Rect, Sense,
    Stroke, StrokeKind, Ui,
};

use crate::format::{dec1, format_bytes, format_uptime, shorten};
use crate::theme::{font_bold, font_mono, font_reg, font_semi, mix, with_alpha, Palette};
use crate::widgets::{self, paint_icon, paint_ring, ChartSeries, Icon};
use crate::win;

use super::{App, Page};

fn load_color(frac: f32, p: &Palette) -> Color32 {
    if frac >= 0.85 {
        p.red
    } else if frac >= 0.65 {
        p.amber
    } else {
        p.accent
    }
}

/// Acorta el nombre comercial de una GPU para que quepa en la tarjeta.
fn short_gpu(name: &str) -> String {
    let mut s = name.trim().to_string();
    for (prefix, replacement) in [
        ("NVIDIA GeForce RTX ", "RTX "),
        ("NVIDIA GeForce GTX ", "GTX "),
        ("NVIDIA GeForce ", ""),
        ("NVIDIA ", ""),
        ("AMD Radeon(TM) ", ""),
        ("AMD Radeon ", ""),
        ("Radeon ", ""),
        ("Intel(R) ", ""),
        ("Intel ", ""),
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = format!("{replacement}{rest}");
            break;
        }
    }
    shorten(&s, 15)
}

struct Stat<'a> {
    title: &'a str,
    icon: Icon,
    color: Color32,
    main: String,
    main_size: f32,
    sub: String,
    sub2: String,
    frac: Option<f32>,
    ring_color: Color32,
}

fn paint_stat(ui: &mut Ui, p: &Palette, size: egui::Vec2, st: Stat<'_>) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    let cr = CornerRadius::same(16);
    let shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(56),
    };
    painter.add(shadow.as_shape(rect, cr));
    let hovered = resp.hovered();
    let fill = if hovered {
        mix(p.card, p.card_hover, 0.35)
    } else {
        p.card
    };
    painter.rect_filled(rect, cr, fill);
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0, if hovered { p.border_strong } else { p.border }),
        StrokeKind::Inside,
    );

    // Título
    let (irect, _) = (
        Rect::from_min_size(
            egui::pos2(rect.left() + 16.0, rect.top() + 14.0),
            vec2(15.0, 15.0),
        ),
        (),
    );
    paint_icon(&painter, irect, st.icon, st.color, 1.0);
    painter.text(
        egui::pos2(rect.left() + 38.0, rect.top() + 21.5),
        Align2::LEFT_CENTER,
        st.title,
        font_semi(11.5),
        p.text_2,
    );

    // Valor principal (recortado para no invadir el anillo)
    let max_main_w = (rect.width() - 16.0 - 78.0).max(40.0);
    let max_main_chars = ((max_main_w / (st.main_size * 0.615)).floor() as usize).max(3);
    painter.text(
        egui::pos2(rect.left() + 16.0, rect.top() + 66.0),
        Align2::LEFT_CENTER,
        shorten(&st.main, max_main_chars),
        font_bold(st.main_size),
        p.text,
    );
    painter.text(
        egui::pos2(rect.left() + 16.0, rect.top() + 94.0),
        Align2::LEFT_CENTER,
        &st.sub,
        font_reg(11.5),
        p.text_2,
    );
    if !st.sub2.is_empty() {
        painter.text(
            egui::pos2(rect.left() + 16.0, rect.top() + 110.0),
            Align2::LEFT_CENTER,
            &st.sub2,
            font_reg(10.5),
            p.muted,
        );
    }

    // Anillo
    let center = egui::pos2(rect.right() - 43.0, rect.top() + 78.0);
    let radius = 25.0;
    paint_ring(
        &painter,
        center,
        radius,
        6.5,
        st.frac.unwrap_or(0.0),
        st.ring_color,
        with_alpha(p.text, 22),
        st.frac.unwrap_or(0.0) > 0.0,
    );
    if let Some(f) = st.frac {
        painter.text(
            center,
            Align2::CENTER_CENTER,
            format!("{:.0}%", (f * 100.0).clamp(0.0, 100.0)),
            font_semi(11.5),
            p.text,
        );
    }
}

fn action_tile(
    ui: &mut Ui,
    p: &Palette,
    ic: Icon,
    color: Color32,
    title: &str,
    subtitle: &str,
    busy: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(
        vec2(width, 60.0),
        if busy { Sense::hover() } else { Sense::click() },
    );
    let resp = resp.on_hover_cursor(if busy {
        egui::CursorIcon::Progress
    } else {
        egui::CursorIcon::PointingHand
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(12);
        let hovered = !busy && resp.hovered();
        painter.rect_filled(rect, cr, if hovered { p.card_hover } else { p.card_2 });
        painter.rect_stroke(
            rect,
            cr,
            Stroke::new(
                1.0,
                if hovered {
                    with_alpha(p.accent, 120)
                } else {
                    p.border
                },
            ),
            StrokeKind::Inside,
        );
        // Icono
        let tile = Rect::from_min_size(
            egui::pos2(rect.left() + 10.0, rect.center().y - 18.0),
            vec2(36.0, 36.0),
        );
        painter.rect_filled(tile, CornerRadius::same(10), with_alpha(color, 30));
        paint_icon(&painter, tile.shrink(9.0), ic, color, 1.0);
        painter.text(
            egui::pos2(rect.left() + 58.0, rect.center().y - 9.0),
            Align2::LEFT_CENTER,
            title,
            font_semi(13.5),
            p.text,
        );
        // Subtítulo (recortado al ancho disponible)
        let max_chars = (((rect.width() - 86.0) / 6.0).floor() as usize).clamp(20, 64);
        painter.text(
            egui::pos2(rect.left() + 58.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            shorten(subtitle, max_chars),
            font_reg(11.5),
            p.text_2,
        );
        if busy {
            // Arco giratorio dibujado a la derecha
            let spin_rect = Rect::from_center_size(
                egui::pos2(rect.right() - 22.0, rect.center().y),
                vec2(18.0, 18.0),
            );
            let sp = ui.painter_at(spin_rect);
            let center = spin_rect.center();
            let radius = 7.0;
            sp.circle_stroke(center, radius, Stroke::new(2.2, with_alpha(p.text, 28)));
            let t = ui.ctx().input(|i| i.time) as f32;
            let start = t * 4.2;
            let mut pts: Vec<egui::Pos2> = Vec::new();
            for i in 0..=12 {
                let a = start + (i as f32 / 12.0) * std::f32::consts::TAU * 0.7;
                pts.push(egui::pos2(
                    center.x + radius * a.cos(),
                    center.y + radius * a.sin(),
                ));
            }
            sp.add(egui::Shape::line(pts, Stroke::new(2.2, color)));
            ui.ctx().request_repaint();
        } else {
            let chev = Rect::from_center_size(
                egui::pos2(rect.right() - 22.0, rect.center().y),
                vec2(16.0, 16.0),
            );
            paint_icon(
                &painter,
                chev,
                Icon::ChevronRight,
                if hovered { p.accent } else { p.muted },
                1.0,
            );
        }
    }
    resp.clicked()
}

impl App {
    pub(crate) fn page_dashboard(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ctx = ui.ctx().clone();

        let uptime = format_uptime(self.monitor.uptime);
        let subtitle = format!("{} · {}", self.monitor.host_name, self.monitor.os_name);
        widgets::page_header(ui, &p, tr(Tr::DashboardTitle), &subtitle, |ui| {
            Frame::new()
                .fill(p.card)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(10)
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        paint_icon(ui.painter(), r, Icon::Clock, p.accent, 1.0);
                        ui.label(
                            egui::RichText::new(format!("{} {uptime}", tr(Tr::UptimeLabel)))
                                .font(font_semi(12.0))
                                .color(p.text_2),
                        );
                    });
                });
        });
        ui.add_space(16.0);

        egui::ScrollArea::vertical()
            .id_salt("dash_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // ---- Tarjetas de estado ----
                let avail = ui.available_width();
                let gap = 14.0;
                let w = widgets::col_width(avail, 4, gap);
                let h = 128.0;

                let cpu_frac = (self.monitor.cpu_usage / 100.0).clamp(0.0, 1.0);
                let cpu_color = load_color(cpu_frac, &p);
                let freq_ghz = self.monitor.cpu_freq_mhz as f32 / 1000.0;
                let cpu_stat = Stat {
                    title: tr(Tr::CpuTitle),
                    icon: Icon::Cpu,
                    color: p.cyan,
                    main: format!("{}%", dec1(self.monitor.cpu_usage)),
                    main_size: 22.0,
                    sub: format!(
                        "{} {} · {} GHz",
                        self.monitor.cores_logical,
                        tr(Tr::CpuCores),
                        dec1(freq_ghz)
                    ),
                    sub2: format!("{} {}", self.monitor.cores_physical, tr(Tr::CpuCores)),
                    frac: Some(cpu_frac),
                    ring_color: cpu_color,
                };

                let ram_frac = (self.monitor.ram_percent() / 100.0).clamp(0.0, 1.0);
                let ram_stat = Stat {
                    title: tr(Tr::RamTitle),
                    icon: Icon::Memory,
                    color: p.violet,
                    main: format_bytes(self.monitor.ram_used),
                    main_size: 22.0,
                    sub: format!(
                        "{} {} {}",
                        tr(Tr::RamUsedOf),
                        format_bytes(self.monitor.ram_total),
                        tr(Tr::RamUsedOf)
                    ),
                    sub2: format!(
                        "{} {}",
                        format_bytes(self.monitor.ram_available),
                        tr(Tr::RamAvailable)
                    ),
                    frac: Some(ram_frac),
                    ring_color: load_color(ram_frac, &p),
                };

                let (gpu_main, gpu_sub, gpu_sub2, gpu_frac, gpu_title_color) =
                    match &self.monitor.gpu {
                        Some(g) => {
                            let frac = g.usage.map(|u| (u / 100.0).clamp(0.0, 1.0));
                            let vram = match (g.used_mem, g.total_mem) {
                                (Some(u), Some(t)) if t > 0 => format!(
                                    "{} {} / {}",
                                    tr(Tr::GpuVram),
                                    format_bytes(u),
                                    format_bytes(t)
                                ),
                                (None, Some(t)) if t > 0 => {
                                    format!("{} {}", tr(Tr::GpuVram), format_bytes(t))
                                }
                                _ => String::new(),
                            };
                            let sub = match g.usage {
                                Some(u) => format!("{} {}%", tr(Tr::GpuUsage), dec1(u)),
                                None => tr(Tr::GpuNotDetected).to_string(),
                            };
                            let main = if g.name.is_empty() {
                                tr(Tr::GpuTitle).to_string()
                            } else {
                                short_gpu(&g.name)
                            };
                            (main, sub, vram, frac, p.green)
                        }
                        None => (
                            tr(Tr::GpuNotDetected).to_string(),
                            tr(Tr::GpuNotDetected).to_string(),
                            String::new(),
                            None,
                            p.green,
                        ),
                    };
                let gpu_stat = Stat {
                    title: tr(Tr::GpuTitle),
                    icon: Icon::Gauge,
                    color: p.green,
                    main: gpu_main,
                    main_size: 17.0,
                    sub: gpu_sub,
                    sub2: gpu_sub2,
                    frac: gpu_frac,
                    ring_color: gpu_frac.map(|f| load_color(f, &p)).unwrap_or(p.green),
                };

                let disk = self.monitor.system_drive().cloned();
                let disk_stat = match disk {
                    Some(d) => {
                        let used = d.total.saturating_sub(d.free);
                        let frac = if d.total > 0 {
                            used as f32 / d.total as f32
                        } else {
                            0.0
                        };
                        Stat {
                            title: tr(Tr::DiskTitle),
                            icon: Icon::Drive,
                            color: p.blue,
                            main: format!("{:.0}%", frac * 100.0),
                            main_size: 22.0,
                            sub: format!("{} {}", format_bytes(d.free), tr(Tr::DiskFreeOf)),
                            sub2: format!(
                                "{} {} · {}",
                                tr(Tr::DiskFreeOf),
                                format_bytes(d.total),
                                d.fs
                            ),
                            frac: Some(frac.clamp(0.0, 1.0)),
                            ring_color: if frac >= 0.9 {
                                p.red
                            } else if frac >= 0.75 {
                                p.amber
                            } else {
                                p.blue
                            },
                        }
                    }
                    None => Stat {
                        title: tr(Tr::DiskTitle),
                        icon: Icon::Drive,
                        color: p.blue,
                        main: "—".to_string(),
                        main_size: 22.0,
                        sub: tr(Tr::GpuNotDetected).to_string(),
                        sub2: String::new(),
                        frac: None,
                        ring_color: p.blue,
                    },
                };
                let _ = gpu_title_color;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    paint_stat(ui, &p, vec2(w, h), cpu_stat);
                    paint_stat(ui, &p, vec2(w, h), ram_stat);
                    paint_stat(ui, &p, vec2(w, h), gpu_stat);
                    paint_stat(ui, &p, vec2(w, h), disk_stat);
                });
                ui.add_space(14.0);

                // ---- Gráfica en tiempo real ----
                let cpu_series = self.monitor.cpu_series(|s| s.cpu);
                let ram_series = self.monitor.cpu_series(|s| s.ram);
                let gpu_series = self.monitor.cpu_series(|s| s.gpu);
                let has_gpu = self
                    .monitor
                    .samples
                    .back()
                    .map(|s| s.gpu > 0.01)
                    .unwrap_or(false)
                    || self.monitor.gpu.as_ref().and_then(|g| g.usage).is_some();
                widgets::card_frame(&p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        widgets::card_title(
                            ui,
                            &p,
                            tr(Tr::RealTimeActivity),
                            Some(Icon::Gauge),
                            p.accent,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {} s · {} 0-100 %",
                                    tr(Tr::RefreshRate),
                                    self.settings.refresh_secs,
                                    tr(Tr::Percent)
                                ))
                                .font(font_reg(11.5))
                                .color(p.muted),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    let mut series = vec![
                        ChartSeries {
                            values: &cpu_series,
                            color: p.accent,
                            name: "CPU",
                        },
                        ChartSeries {
                            values: &ram_series,
                            color: p.violet,
                            name: "RAM",
                        },
                    ];
                    if has_gpu {
                        series.push(ChartSeries {
                            values: &gpu_series,
                            color: p.green,
                            name: "GPU",
                        });
                    }
                    widgets::line_chart(ui, &p, 186.0, &series);
                });
                ui.add_space(14.0);

                // ---- Columnas inferiores ----
                let gap = 14.0;
                let avail = ui.available_width();
                let w_left = ((avail - gap) * 0.56).floor();
                let w_right = (avail - gap - w_left).floor();
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    ui.allocate_ui_with_layout(
                        vec2(w_left, 10.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(w_left);
                            self.dash_equipment(ui);
                            ui.add_space(12.0);
                            self.dash_drives(ui);
                        },
                    );
                    ui.allocate_ui_with_layout(
                        vec2(w_right, 10.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(w_right);
                            self.dash_actions(ui, &ctx);
                        },
                    );
                });
                ui.add_space(8.0);
            });
    }

    fn dash_equipment(&self, ui: &mut Ui) {
        let p = self.p;
        let m = &self.monitor;
        widgets::card_frame(&p).show(ui, |ui| {
            widgets::card_title(ui, &p, tr(Tr::Equipment), Some(Icon::Cpu), p.cyan);
            ui.add_space(8.0);
            let gpu_name = m
                .gpu
                .as_ref()
                .map(|g| g.name.clone())
                .unwrap_or_else(|| tr(Tr::GpuNotDetected).to_string());
            widgets::info_row(ui, &p, tr(Tr::EquipmentName), &m.host_name);
            widgets::info_row(
                ui,
                &p,
                tr(Tr::EquipmentOS),
                &format!("{} {}", m.os_name, m.os_version),
            );
            widgets::info_row(ui, &p, tr(Tr::EquipmentKernel), &m.kernel_version);
            widgets::info_row(
                ui,
                &p,
                tr(Tr::EquipmentCpu),
                &format!(
                    "{} ({} {})",
                    shorten(&m.cpu_brand, 46),
                    m.cores_logical,
                    tr(Tr::CpuCores)
                ),
            );
            widgets::info_row(
                ui,
                &p,
                tr(Tr::EquipmentRam),
                &format!(
                    "{} RAM · {} {}",
                    format_bytes(m.ram_total),
                    format_bytes(m.swap_total),
                    tr(Tr::EquipmentRam)
                ),
            );
            widgets::info_row(ui, &p, tr(Tr::EquipmentGpu), &gpu_name);
            widgets::info_row(
                ui,
                &p,
                tr(Tr::EquipmentUptime),
                &format!("{} {}", tr(Tr::UptimeLabel), format_uptime(m.uptime)),
            );
        });
    }

    fn dash_drives(&self, ui: &mut Ui) {
        let p = self.p;
        let drives = &self.monitor.drives;
        widgets::card_frame(&p).show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::card_title(ui, &p, tr(Tr::Drives), Some(Icon::Drive), p.blue);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{} {}", drives.len(), tr(Tr::DriveCount)))
                            .font(font_reg(11.5))
                            .color(p.muted),
                    );
                });
            });
            ui.add_space(8.0);
            if drives.is_empty() {
                ui.label(
                    egui::RichText::new(tr(Tr::GpuNotDetected))
                        .font(font_reg(12.5))
                        .color(p.text_2),
                );
                return;
            }
            for (idx, d) in drives.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(10.0);
                }
                let used = d.total.saturating_sub(d.free);
                let frac = if d.total > 0 {
                    used as f32 / d.total as f32
                } else {
                    0.0
                };
                let bar_color = if frac >= 0.9 {
                    p.red
                } else if frac >= 0.75 {
                    p.amber
                } else {
                    p.blue
                };
                ui.horizontal(|ui| {
                    let mount = d.mount.trim_end_matches('\\');
                    let title = if d.name.trim().is_empty() {
                        mount.to_string()
                    } else {
                        format!("{mount} · {}", shorten(d.name.trim(), 30))
                    };
                    ui.label(
                        egui::RichText::new(title)
                            .font(font_semi(13.0))
                            .color(p.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {} {}",
                                format_bytes(d.free),
                                tr(Tr::DriveFree),
                                format_bytes(d.total)
                            ))
                            .font(font_reg(11.5))
                            .color(p.text_2),
                        );
                    });
                });
                ui.add_space(4.0);
                widgets::progress_bar(ui, &p, frac, bar_color, 7.0);
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} {}",
                        if d.fs.is_empty() {
                            tr(Tr::Unknown)
                        } else {
                            d.fs.as_str()
                        },
                        format_bytes(used),
                        tr(Tr::DriveUsed)
                    ))
                    .font(font_reg(11.0))
                    .color(p.muted),
                );
            }
        });
    }

    fn dash_actions(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.p;
        let ram_busy = self.ram_rx.is_some();
        let mut do_ram = false;
        let mut do_bin = false;
        let mut do_dns = false;
        let mut go_clean = false;
        Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(16)
            .inner_margin(Margin::same(16))
            .shadow(Shadow {
                offset: [0, 6],
                blur: 18,
                spread: 0,
                color: Color32::from_black_alpha(56),
            })
            .show(ui, |ui| {
                widgets::card_title(ui, &p, tr(Tr::QuickActions), Some(Icon::Bolt), p.amber);
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(tr(Tr::AdminTip))
                        .font(font_reg(12.0))
                        .color(p.text_2),
                );
                ui.add_space(10.0);
                ui.spacing_mut().item_spacing.y = 8.0;

                if action_tile(
                    ui,
                    &p,
                    Icon::Memory,
                    p.violet,
                    tr(Tr::ActionFreeRam),
                    if ram_busy {
                        tr(Tr::Loading)
                    } else {
                        tr(Tr::ActionFreeRamDesc)
                    },
                    ram_busy,
                ) {
                    do_ram = true;
                }
                if action_tile(
                    ui,
                    &p,
                    Icon::Trash,
                    p.green,
                    tr(Tr::ActionEmptyBin),
                    tr(Tr::ActionEmptyBinDesc),
                    false,
                ) {
                    do_bin = true;
                }
                if action_tile(
                    ui,
                    &p,
                    Icon::Globe,
                    p.cyan,
                    tr(Tr::ActionFlushDns),
                    tr(Tr::ActionFlushDnsDesc),
                    false,
                ) {
                    do_dns = true;
                }
                if action_tile(
                    ui,
                    &p,
                    Icon::Sparkles,
                    p.amber,
                    tr(Tr::ActionScanJunk),
                    tr(Tr::ActionScanJunkDesc),
                    false,
                ) {
                    go_clean = true;
                }
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(tr(Tr::AdminTip))
                        .font(font_reg(11.0))
                        .color(p.muted),
                );
            });
        if do_ram {
            self.free_ram(ctx);
        }
        if do_bin {
            self.empty_recycle_bin();
        }
        if do_dns {
            self.flush_dns();
        }
        if go_clean {
            self.go_to_pub(Page::Cleanup);
        }
    }

    pub(crate) fn go_to_pub(&mut self, page: Page) {
        // La navegación real se aplica en el siguiente fotograma mediante la bandera.
        self.pending_page = Some(page);
    }
}

#[allow(dead_code)]
fn _unused() {
    let _ = (font_mono, win::is_admin);
}
