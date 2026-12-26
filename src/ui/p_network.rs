//! Network & DNS page: physical adapters, DNS presets, and latency measurement.

use crate::format::shorten;
use crate::i18n::{tr, Tr};
use crate::netops::{self, AdapterInfo, BenchResult};
use crate::theme::{font_mono, font_reg, font_semi, mix, with_alpha};
use crate::widgets::{self, paint_icon, Icon};
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Shape,
    Stroke, Ui,
};

use super::App;

fn paint_spinner(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    color: Color32,
    time: f64,
) {
    let thickness = (radius * 0.30).clamp(1.8, 3.2);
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

fn dns_tokens(a: &AdapterInfo) -> Vec<String> {
    a.dns4
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Devuelve `Some(None)` si el DNS es automático, `Some(Some(i))` si coincide con un preset y `None` si es personalizado.
fn current_preset(a: &AdapterInfo) -> Option<Option<usize>> {
    let tokens = dns_tokens(a);
    if tokens.is_empty() {
        return Some(None);
    }
    for (i, (_, _, servers)) in netops::DNS_PRESETS.iter().enumerate() {
        if servers.len() == tokens.len()
            && servers
                .iter()
                .all(|s| tokens.iter().any(|t| t.eq_ignore_ascii_case(s)))
        {
            return Some(Some(i));
        }
    }
    None
}

impl App {
    pub(crate) fn page_network(&mut self, ui: &mut Ui) {
        let p = self.p;
        let is_admin = self.is_admin;
        let adapters = self.adapters.clone();
        let loaded = self.adapters_loaded;
        let applying = self.net_busy.clone();
        let busy = self.net_rx.is_some() || self.net_busy.is_some();
        let loading_adapters = busy && applying.is_none();
        let bench = self.bench.clone();
        let bench_running = self.bench_rx.is_some();
        let time = ui.ctx().input(|i| i.time);

        let mut do_reload = false;
        let mut do_flush = false;
        let mut do_bench = false;
        let mut do_ping_bench = false;
        let mut do_admin = false;
        let mut apply: Option<(u32, Option<Vec<String>>, String)> = None;

        self.header(ui, tr(Tr::NetworkTitle), tr(Tr::NetworkSubtitle), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if widgets::button(
                ui,
                &p,
                tr(Tr::FlushDns),
                Some(Icon::Refresh),
                widgets::BtnKind::Secondary,
                true,
            )
            .clicked()
            {
                do_flush = true;
            }
            if widgets::button(
                ui,
                &p,
                tr(Tr::RefreshAdapters),
                Some(Icon::Refresh),
                widgets::BtnKind::Secondary,
                !busy,
            )
            .clicked()
            {
                do_reload = true;
            }
        });

        egui::ScrollArea::vertical()
            .id_salt("net_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if !is_admin {
                    Frame::new()
                        .fill(with_alpha(p.amber, 12))
                        .stroke(Stroke::new(1.0, with_alpha(p.amber, 46)))
                        .corner_radius(8)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                paint_icon(ui.painter(), r, Icon::Shield, p.amber, 1.1);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(tr(Tr::AdminBannerNetwork))
                                            .font(font_reg(12.0))
                                            .color(p.text),
                                    )
                                    .wrap(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::button(
                                        ui,
                                        &p,
                                        tr(Tr::RelaunchAdmin),
                                        Some(Icon::Shield),
                                        widgets::BtnKind::Secondary,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        do_admin = true;
                                    }
                                });
                            });
                        });
                    ui.add_space(12.0);
                }

                // ---------------------------------------------------------------
                // Adaptadores
                // ---------------------------------------------------------------
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tr(Tr::NetworkTitle))
                            .font(font_semi(13.0))
                            .color(p.text),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {}",
                            adapters.len(),
                            tr(Tr::AdaptersConnected)
                        ))
                        .font(font_reg(11.5))
                        .color(p.muted),
                    );
                    if loading_adapters {
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        paint_spinner(ui.painter(), r.center(), 6.5, p.accent, time);
                        ui.label(
                            egui::RichText::new(tr(Tr::AdaptersLoading))
                                .font(font_reg(12.0))
                                .color(p.text_2),
                        );
                    }
                });
                ui.add_space(8.0);

                if adapters.is_empty() {
                    widgets::card_frame(&p).show(ui, |ui| {
                        if loading_adapters || (!loaded && busy) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                                paint_spinner(ui.painter(), r.center(), 8.0, p.accent, time);
                                ui.label(
                                    egui::RichText::new(tr(Tr::Loading))
                                        .font(font_reg(13.0))
                                        .color(p.text_2),
                                );
                            });
                            ui.ctx().request_repaint();
                        } else {
                            widgets::empty_state(
                                ui,
                                &p,
                                Icon::Globe,
                                tr(Tr::NoAdapters),
                                tr(Tr::NoAdaptersDesc),
                            );
                        }
                    });
                }

                for a in &adapters {
                    let preset = current_preset(a);
                    widgets::card_frame(&p).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        // Adapter header
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (irect, _) =
                                ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                            let painter = ui.painter_at(irect);
                            painter.rect_filled(
                                irect,
                                CornerRadius::same(8),
                                with_alpha(p.cyan, 22),
                            );
                            paint_icon(&painter, irect.shrink(9.0), Icon::Globe, p.cyan, 1.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(
                                    egui::RichText::new(&a.name)
                                        .font(font_semi(14.0))
                                        .color(p.text),
                                );
                                ui.label(
                                    egui::RichText::new(shorten(&a.desc, 78))
                                        .font(font_reg(11.0))
                                        .color(p.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                widgets::badge_with_icon(
                                    ui,
                                    &p,
                                    tr(Tr::AdapterConnected),
                                    p.green,
                                    Some(Icon::Check),
                                );
                            });
                        });

                        // Current data
                        let ip = if a.ipv4.is_empty() {
                            tr(Tr::NoAdapters).to_string()
                        } else {
                            a.ipv4.clone()
                        };
                        let dns4 = if a.dns4.trim().is_empty() {
                            tr(Tr::DnsAuto).to_string()
                        } else {
                            a.dns4.clone()
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            widgets::badge(ui, &p, &format!("{} {}", tr(Tr::Ipv4), ip), p.blue);
                            widgets::badge(
                                ui,
                                &p,
                                &format!("{} {}", tr(Tr::DnsLabel), dns4),
                                p.accent,
                            );
                            if !a.dns6.trim().is_empty() {
                                widgets::badge(
                                    ui,
                                    &p,
                                    &format!("{} IPv6 {}", tr(Tr::DnsLabel), shorten(&a.dns6, 34)),
                                    p.text_2,
                                );
                            }
                            if preset.is_none() {
                                widgets::badge_with_icon(
                                    ui,
                                    &p,
                                    tr(Tr::DnsCustom),
                                    p.amber,
                                    Some(Icon::Info),
                                );
                            }
                        });

                        // DNS Presets
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(tr(Tr::DnsPresetLabel))
                                .font(font_semi(10.5))
                                .color(p.muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                            let auto_selected = preset == Some(None);
                            let r = widgets::chip(ui, &p, tr(Tr::DnsAuto), auto_selected, p.accent)
                                .on_hover_text(tr(Tr::DnsAutoTooltip));
                            if r.clicked() && !busy {
                                apply = Some((a.if_index, None, a.name.clone()));
                            }
                            for (i, (label, servers_desc, servers)) in
                                netops::DNS_PRESETS.iter().enumerate()
                            {
                                let selected = preset == Some(Some(i));
                                let text = format!("{} · {}", label, servers[0]);
                                let r = widgets::chip(ui, &p, &text, selected, p.accent)
                                    .on_hover_text(format!("{}: {}", label, servers_desc));
                                if r.clicked() && !busy {
                                    apply = Some((
                                        a.if_index,
                                        Some(servers.iter().map(|s| s.to_string()).collect()),
                                        a.name.clone(),
                                    ));
                                }
                            }
                        });
                        if let Some(i) = preset.flatten() {
                            let (label, servers_desc, _) = &netops::DNS_PRESETS[i];
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} uses {}. The change applies instantly.",
                                    label, servers_desc
                                ))
                                .font(font_reg(11.0))
                                .color(p.muted),
                            );
                        } else if !is_admin {
                            ui.label(
                                egui::RichText::new(tr(Tr::AdminBannerNetwork))
                                    .font(font_reg(11.0))
                                    .color(p.amber),
                            );
                        }
                        if let Some(msg) = &applying {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                paint_spinner(ui.painter(), r.center(), 6.5, p.accent, time);
                                ui.label(
                                    egui::RichText::new(msg)
                                        .font(font_reg(12.0))
                                        .color(p.text_2),
                                );
                            });
                            ui.ctx().request_repaint();
                        }
                    });
                    ui.add_space(10.0);
                }

                // ---------------------------------------------------------------
                // Latencia DNS
                // ---------------------------------------------------------------
                ui.add_space(4.0);
                widgets::card_frame(&p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        widgets::card_title(
                            ui,
                            &p,
                            tr(Tr::DnsBenchTitle),
                            Some(Icon::Gauge),
                            p.amber,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let enabled = !bench_running;
                            let label = if bench_running {
                                tr(Tr::DnsBenchRunning)
                            } else {
                                tr(Tr::DnsBenchBtn)
                            };
                            if widgets::button(
                                ui,
                                &p,
                                label,
                                Some(Icon::Gauge),
                                widgets::BtnKind::Primary,
                                enabled,
                            )
                            .clicked()
                                && enabled
                            {
                                do_bench = true;
                            }
                        });
                    });
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(tr(Tr::DnsBenchDesc))
                            .font(font_reg(12.0))
                            .color(p.text_2),
                    );
                    ui.add_space(8.0);
                    if bench_running {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                            paint_spinner(ui.painter(), r.center(), 8.0, p.accent, time);
                            ui.label(
                                egui::RichText::new(tr(Tr::DnsBenchRunning))
                                    .font(font_reg(12.5))
                                    .color(p.text_2),
                            );
                        });
                        ui.ctx().request_repaint();
                    } else if let Some(results) = &bench {
                        let valid: Vec<&BenchResult> =
                            results.iter().filter(|r| r.ms.is_some()).collect();
                        let best_ms = valid
                            .iter()
                            .filter_map(|r| r.ms)
                            .fold(f64::INFINITY, f64::min);
                        let best_idx = results
                            .iter()
                            .enumerate()
                            .filter(|(_, r)| r.ms.is_some())
                            .min_by(|a, b| {
                                a.1.ms
                                    .unwrap()
                                    .partial_cmp(&b.1.ms.unwrap())
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|(i, _)| i);
                        let max_ms = valid
                            .iter()
                            .filter_map(|r| r.ms)
                            .fold(1.0_f64, f64::max)
                            .max(40.0);
                        let mut sorted: Vec<usize> = (0..results.len()).collect();
                        sorted.sort_by(|&a, &b| {
                            results[a]
                                .ms
                                .unwrap_or(f64::INFINITY)
                                .partial_cmp(&results[b].ms.unwrap_or(f64::INFINITY))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                        for pos in 0..sorted.len() {
                            let idx = sorted[pos];
                            let r = &results[idx];
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 38.0),
                                Sense::hover(),
                            );
                            let cy = rect.center().y;
                            let painter = ui.painter_at(rect);
                            let is_best = Some(idx) == best_idx;
                            let color = match r.ms {
                                None => p.red,
                                Some(ms) if is_best => p.green,
                                Some(ms) if ms >= 100.0 => p.amber,
                                Some(_) => p.accent,
                            };
                            // Ranking
                            let rank_c = pos2(rect.left() + 14.0, cy);
                            painter.circle_filled(rank_c, 10.0, with_alpha(color, 22));
                            painter.text(
                                rank_c,
                                Align2::CENTER_CENTER,
                                format!("{}", pos + 1),
                                font_semi(10.5),
                                color,
                            );
                            // Name + server
                            painter.text(
                                pos2(rect.left() + 34.0, cy - 7.5),
                                Align2::LEFT_CENTER,
                                r.label,
                                font_semi(12.5),
                                p.text,
                            );
                            painter.text(
                                pos2(rect.left() + 34.0, cy + 8.0),
                                Align2::LEFT_CENTER,
                                r.server,
                                font_mono(10.0),
                                p.muted,
                            );
                            // Bar
                            let bar_left = rect.left() + 160.0;
                            let bar_right = rect.right() - 112.0;
                            let bar_w = (bar_right - bar_left).max(60.0);
                            let bar_rect =
                                Rect::from_min_size(pos2(bar_left, cy - 2.5), vec2(bar_w, 5.0));
                            painter.rect_filled(
                                bar_rect,
                                CornerRadius::same(2),
                                with_alpha(p.text, 14),
                            );
                            if let Some(ms) = r.ms {
                                let frac = ((ms / max_ms) as f32).clamp(0.04, 1.0);
                                let fill =
                                    Rect::from_min_size(bar_rect.min, vec2(bar_w * frac, 5.0));
                                painter.rect_filled(fill, CornerRadius::same(2), color);
                                painter.text(
                                    pos2(rect.right() - 8.0, cy),
                                    Align2::RIGHT_CENTER,
                                    format!("{:.0} ms", ms),
                                    font_semi(12.5),
                                    color,
                                );
                            } else {
                                painter.text(
                                    pos2(rect.right() - 8.0, cy),
                                    Align2::RIGHT_CENTER,
                                    tr(Tr::DnsBenchNoResponse),
                                    font_semi(12.0),
                                    p.red,
                                );
                            }
                        }
                        ui.add_space(4.0);
                        if let Some(bi) = best_idx {
                            let best = &results[bi];
                            if let Some(ms) = best.ms {
                                let _ = best_ms;
                                ui.label(
                                    egui::RichText::new(
                                        tr(Tr::DnsBenchBest).replace(
                                            "{}",
                                            &format!("{} ({:.0} ms)", best.label, ms),
                                        ),
                                    )
                                    .font(font_semi(12.0))
                                    .color(p.green),
                                );
                            }
                        }
                    } else {
                        ui.label(
                            egui::RichText::new(tr(Tr::DnsBenchDesc))
                                .font(font_reg(12.0))
                                .color(p.muted),
                        );
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                    paint_icon(ui.painter(), r, Icon::Info, p.muted, 1.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(tr(Tr::DnsBenchNote))
                                .font(font_reg(11.5))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
            });

            // ---------------------------------------------------------------
            // Ping (ICMP)
            // ---------------------------------------------------------------
            ui.add_space(10.0);
            widgets::card_frame(&p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    widgets::card_title(
                        ui,
                        &p,
                        tr(Tr::PingTitle),
                        Some(Icon::Gamepad),
                        p.green,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let enabled = !bench_running && !self.ping_bench_rx.is_some();
                        let label = if let Some(rx) = &self.ping_bench_rx {
                            if rx.try_recv().is_err() {
                                tr(Tr::PingRunning)
                            } else {
                                tr(Tr::PingBtn)
                            }
                        } else {
                            tr(Tr::PingBtn)
                        };
                        if widgets::button(
                            ui,
                            &p,
                            label,
                            Some(Icon::Gauge),
                            widgets::BtnKind::Primary,
                            enabled,
                        )
                        .clicked()
                            && enabled
                        {
                            do_ping_bench = true;
                        }
                    });
                });
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(tr(Tr::PingDesc))
                        .font(font_reg(12.0))
                        .color(p.text_2),
                );
                ui.add_space(8.0);
                if self.ping_bench_rx.is_some() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                        paint_spinner(ui.painter(), r.center(), 8.0, p.accent, time);
                        ui.label(
                            egui::RichText::new(tr(Tr::PingRunning))
                                .font(font_reg(12.5))
                                .color(p.text_2),
                        );
                    });
                    ui.ctx().request_repaint();
                } else if let Some(results) = &self.ping_bench {
                    let valid: Vec<&BenchResult> =
                        results.iter().filter(|r| r.ms.is_some()).collect();
                    let best_idx = results
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| r.ms.is_some())
                        .min_by(|a, b| {
                            a.1.ms
                                .unwrap()
                                .partial_cmp(&b.1.ms.unwrap())
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|(i, _)| i);
                    let max_ms = valid
                        .iter()
                        .filter_map(|r| r.ms)
                        .fold(1.0_f64, f64::max)
                        .max(40.0);
                    let mut sorted: Vec<usize> = (0..results.len()).collect();
                    sorted.sort_by(|&a, &b| {
                        results[a]
                            .ms
                            .unwrap_or(f64::INFINITY)
                            .partial_cmp(&results[b].ms.unwrap_or(f64::INFINITY))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                    for pos in 0..sorted.len() {
                        let idx = sorted[pos];
                        let r = &results[idx];
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 38.0),
                            Sense::hover(),
                        );
                        let cy = rect.center().y;
                        let painter = ui.painter_at(rect);
                        let is_best = Some(idx) == best_idx;
                        let color = match r.ms {
                            None => p.red,
                            Some(ms) if is_best => p.green,
                            Some(ms) if ms >= 100.0 => p.amber,
                            Some(_) => p.accent,
                        };
                        let rank_c = pos2(rect.left() + 14.0, cy);
                        painter.circle_filled(rank_c, 10.0, with_alpha(color, 22));
                        painter.text(
                            rank_c,
                            Align2::CENTER_CENTER,
                            format!("{}", pos + 1),
                            font_semi(10.5),
                            color,
                        );
                        painter.text(
                            pos2(rect.left() + 34.0, cy - 7.5),
                            Align2::LEFT_CENTER,
                            r.label,
                            font_semi(12.5),
                            p.text,
                        );
                        painter.text(
                            pos2(rect.left() + 34.0, cy + 8.0),
                            Align2::LEFT_CENTER,
                            r.server,
                            font_mono(10.0),
                            p.muted,
                        );
                        let bar_left = rect.left() + 160.0;
                        let bar_right = rect.right() - 112.0;
                        let bar_w = (bar_right - bar_left).max(60.0);
                        let bar_rect =
                            Rect::from_min_size(pos2(bar_left, cy - 2.5), vec2(bar_w, 5.0));
                        painter.rect_filled(
                            bar_rect,
                            CornerRadius::same(2),
                            with_alpha(p.text, 14),
                        );
                        if let Some(ms) = r.ms {
                            let frac = ((ms / max_ms) as f32).clamp(0.04, 1.0);
                            let fill =
                                Rect::from_min_size(bar_rect.min, vec2(bar_w * frac, 5.0));
                            painter.rect_filled(fill, CornerRadius::same(2), color);
                            painter.text(
                                pos2(rect.right() - 8.0, cy),
                                Align2::RIGHT_CENTER,
                                format!("{:.0} ms", ms),
                                font_semi(12.5),
                                color,
                            );
                        } else {
                            painter.text(
                                pos2(rect.right() - 8.0, cy),
                                Align2::RIGHT_CENTER,
                                tr(Tr::PingNoResponse),
                                font_semi(12.0),
                                p.red,
                            );
                        }
                    }
                    ui.add_space(4.0);
                    if let Some(bi) = best_idx {
                        let best = &results[bi];
                        if let Some(ms) = best.ms {
                            ui.label(
                                egui::RichText::new(
                                    tr(Tr::PingBest).replace(
                                        "{}",
                                        &format!("{} ({:.0} ms)", best.label, ms),
                                    ),
                                )
                                .font(font_semi(12.0))
                                .color(p.green),
                            );
                        }
                    }
                } else {
                    ui.label(
                        egui::RichText::new(tr(Tr::PingDesc))
                            .font(font_reg(12.0))
                            .color(p.muted),
                    );
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                    paint_icon(ui.painter(), r, Icon::Info, p.muted, 1.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(tr(Tr::PingNote))
                                .font(font_reg(11.5))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
            });

        let ctx = ui.ctx().clone();
        if do_admin {
            self.relaunch_admin(&ctx);
        }
        if do_flush {
            self.flush_dns();
        }
        if do_reload {
            self.adapters_loaded = false;
            self.spawn_load_adapters(&ctx);
        }
        if do_bench {
            self.start_bench(&ctx);
        }
        if do_ping_bench {
            self.start_ping_bench(&ctx);
        }
        if let Some((if_index, servers, name)) = apply {
            self.apply_dns_to(if_index, servers, name, &ctx);
        }
        let _ = (
            mix as fn(Color32, Color32, f32) -> Color32,
            Rect::from_center_size,
        );
    }
}
