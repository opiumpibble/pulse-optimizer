//! Widgets personalizados dibujados con el pintor de egui para un aspecto moderno.

use egui::epaint::PathShape;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Margin, Painter, Pos2,
    Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
};

use crate::theme::{font_semi, mix, with_alpha, Palette};

// ---------------------------------------------------------------------------
// Iconos vectoriales
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Pulse,
    Grid,
    Sparkles,
    Bolt,
    Power,
    Cpu,
    Globe,
    Gear,
    Search,
    Refresh,
    Shield,
    Check,
    Close,
    Warn,
    ChevronRight,
    Trash,
    Memory,
    ArrowDown,
    ArrowUp,
    ArrowLeft,
    ArrowRight,
    Clock,
    Drive,
    Lock,
    Info,
    Gauge,
    Gamepad,
}

pub fn paint_icon(painter: &Painter, rect: Rect, kind: Icon, color: Color32, weight: f32) {
    let side = rect.width().min(rect.height());
    let inner = Rect::from_center_size(rect.center(), vec2(side, side)).shrink(side * 0.11);
    let p = |x: f32, y: f32| -> Pos2 {
        pos2(
            inner.left() + inner.width() * x / 24.0,
            inner.top() + inner.height() * y / 24.0,
        )
    };
    let w = ((side * 0.085).max(1.25)) * weight;
    let stroke = Stroke::new(w, color);
    let line = |pts: &[(f32, f32)]| -> Shape {
        Shape::line(pts.iter().map(|&(x, y)| p(x, y)).collect(), stroke)
    };
    let closed = |pts: &[(f32, f32)]| -> Shape {
        Shape::closed_line(pts.iter().map(|&(x, y)| p(x, y)).collect(), stroke)
    };
    let circle = |cx: f32, cy: f32, r: f32| -> Shape {
        Shape::circle_stroke(p(cx, cy), inner.width() * r / 24.0, stroke)
    };
    let dot = |cx: f32, cy: f32, r: f32| -> Shape {
        Shape::circle_filled(p(cx, cy), inner.width() * r / 24.0, color)
    };
    let mut shapes: Vec<Shape> = Vec::new();
    match kind {
        Icon::Pulse => {
            shapes.push(line(&[
                (1.5, 12.0),
                (6.5, 12.0),
                (9.0, 6.5),
                (12.0, 18.5),
                (15.0, 3.5),
                (18.0, 12.0),
                (22.5, 12.0),
            ]));
        }
        Icon::Grid => {
            for (x0, x1) in [(3.0, 10.5), (13.5, 21.0)] {
                for (y0, y1) in [(3.0, 10.5), (13.5, 21.0)] {
                    shapes.push(Shape::rect_stroke(
                        Rect::from_two_pos(p(x0, y0), p(x1, y1)),
                        CornerRadius::same((side * 0.07) as u8),
                        stroke,
                        StrokeKind::Middle,
                    ));
                }
            }
        }
        Icon::Sparkles => {
            let diamond = |cx: f32, cy: f32, rx: f32, ry: f32| -> Shape {
                Shape::convex_polygon(
                    vec![
                        p(cx, cy - ry),
                        p(cx + rx, cy),
                        p(cx, cy + ry),
                        p(cx - rx, cy),
                    ],
                    color,
                    Stroke::NONE,
                )
            };
            shapes.push(diamond(10.0, 13.0, 5.2, 8.2));
            shapes.push(diamond(18.6, 5.6, 2.8, 4.0));
            shapes.push(diamond(19.6, 17.4, 1.8, 2.6));
        }
        Icon::Bolt => {
            shapes.push(closed(&[
                (13.5, 2.2),
                (4.8, 13.2),
                (10.6, 13.2),
                (9.2, 21.8),
                (19.2, 10.2),
                (12.8, 10.2),
            ]));
        }
        Icon::Power => {
            let mut pts = Vec::new();
            let mut deg = -48.0_f32;
            while deg <= 228.0 {
                let a = deg.to_radians();
                pts.push(p(12.0 + 8.6 * a.cos(), 12.0 + 8.6 * a.sin()));
                deg += 8.0;
            }
            shapes.push(Shape::line(pts, stroke));
            shapes.push(line(&[(12.0, 2.4), (12.0, 11.2)]));
        }
        Icon::Cpu => {
            shapes.push(Shape::rect_stroke(
                Rect::from_two_pos(p(5.5, 5.5), p(18.5, 18.5)),
                CornerRadius::same((side * 0.08) as u8),
                stroke,
                StrokeKind::Middle,
            ));
            shapes.push(Shape::rect_stroke(
                Rect::from_two_pos(p(9.5, 9.5), p(14.5, 14.5)),
                CornerRadius::same((side * 0.03) as u8),
                stroke,
                StrokeKind::Middle,
            ));
            for v in [8.5, 12.0, 15.5] {
                shapes.push(line(&[(v, 5.5), (v, 2.2)]));
                shapes.push(line(&[(v, 18.5), (v, 21.8)]));
                shapes.push(line(&[(5.5, v), (2.2, v)]));
                shapes.push(line(&[(18.5, v), (21.8, v)]));
            }
        }
        Icon::Globe => {
            shapes.push(circle(12.0, 12.0, 9.4));
            let mut meridian = Vec::new();
            let mut deg = 0.0_f32;
            while deg <= 360.0 {
                let a = deg.to_radians();
                meridian.push(p(12.0 + 4.4 * a.sin(), 12.0 - 9.4 * a.cos()));
                deg += 12.0;
            }
            shapes.push(Shape::line(meridian, stroke));
            shapes.push(line(&[(2.6, 12.0), (21.4, 12.0)]));
        }
        Icon::Gear => {
            shapes.push(circle(12.0, 12.0, 6.4));
            shapes.push(circle(12.0, 12.0, 2.4));
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                let (s, c) = a.sin_cos();
                shapes.push(line(&[
                    (12.0 + 6.4 * c, 12.0 + 6.4 * s),
                    (12.0 + 9.6 * c, 12.0 + 9.6 * s),
                ]));
            }
        }
        Icon::Search => {
            shapes.push(circle(10.4, 10.4, 6.4));
            shapes.push(line(&[(15.2, 15.2), (21.0, 21.0)]));
        }
        Icon::Refresh => {
            let mut pts = Vec::new();
            let mut deg = 35.0_f32;
            while deg <= 325.0 {
                let a = deg.to_radians();
                pts.push(p(12.0 + 8.0 * a.cos(), 12.0 + 8.0 * a.sin()));
                deg += 8.0;
            }
            shapes.push(Shape::line(pts.clone(), stroke));
            if pts.len() >= 3 {
                let end = pts[pts.len() - 1];
                let side = inner.width() / 24.0;
                let tx = 0.5_f32;
                let ty = 0.866_f32;
                let nx = -0.866_f32;
                let ny = 0.5_f32;
                let back = 4.6 * side;
                let wing = 3.4 * side;
                shapes.push(Shape::line(
                    vec![
                        pos2(end.x - tx * back + nx * wing, end.y - ty * back + ny * wing),
                        end,
                        pos2(end.x - tx * back - nx * wing, end.y - ty * back - ny * wing),
                    ],
                    stroke,
                ));
            }
        }
        Icon::Shield => {
            shapes.push(closed(&[
                (12.0, 2.4),
                (20.0, 5.4),
                (20.0, 11.4),
                (17.0, 17.4),
                (12.0, 21.6),
                (7.0, 17.4),
                (4.0, 11.4),
                (4.0, 5.4),
            ]));
            shapes.push(line(&[(8.4, 12.0), (11.0, 14.6), (15.8, 9.4)]));
        }
        Icon::Check => {
            shapes.push(line(&[(4.8, 12.6), (9.8, 17.6), (19.4, 6.8)]));
        }
        Icon::Close => {
            shapes.push(line(&[(6.0, 6.0), (18.0, 18.0)]));
            shapes.push(line(&[(18.0, 6.0), (6.0, 18.0)]));
        }
        Icon::Warn => {
            shapes.push(closed(&[(12.0, 3.4), (21.6, 20.2), (2.4, 20.2)]));
            shapes.push(line(&[(12.0, 9.4), (12.0, 14.4)]));
            shapes.push(dot(12.0, 17.3, 1.15));
        }
        Icon::ChevronRight => {
            shapes.push(line(&[(9.0, 5.2), (15.8, 12.0), (9.0, 18.8)]));
        }
        Icon::Trash => {
            shapes.push(line(&[(3.8, 6.8), (20.2, 6.8)]));
            shapes.push(line(&[(9.4, 6.8), (9.4, 4.0), (14.6, 4.0), (14.6, 6.8)]));
            shapes.push(closed(&[
                (5.8, 6.8),
                (7.0, 20.4),
                (17.0, 20.4),
                (18.2, 6.8),
            ]));
            shapes.push(line(&[(10.0, 10.4), (10.0, 16.8)]));
            shapes.push(line(&[(14.0, 10.4), (14.0, 16.8)]));
        }
        Icon::Memory => {
            shapes.push(Shape::rect_stroke(
                Rect::from_two_pos(p(3.0, 6.6), p(21.0, 16.6)),
                CornerRadius::same((side * 0.07) as u8),
                stroke,
                StrokeKind::Middle,
            ));
            for x in [7.6, 12.0, 16.4] {
                shapes.push(Shape::rect_stroke(
                    Rect::from_two_pos(p(x - 1.2, 9.2), p(x + 1.2, 14.0)),
                    CornerRadius::same(1),
                    Stroke::new(w * 0.8, color),
                    StrokeKind::Middle,
                ));
            }
            for x in [6.0, 9.6, 12.0, 14.4, 18.0] {
                shapes.push(line(&[(x, 16.6), (x, 20.0)]));
            }
        }
        Icon::ArrowDown => {
            shapes.push(line(&[(12.0, 4.0), (12.0, 19.4)]));
            shapes.push(line(&[(6.4, 13.4), (12.0, 19.4), (17.6, 13.4)]));
        }
        Icon::ArrowUp => {
            shapes.push(line(&[(12.0, 20.0), (12.0, 4.6)]));
            shapes.push(line(&[(6.4, 10.6), (12.0, 4.6), (17.6, 10.6)]));
        }
        Icon::ArrowLeft => {
            shapes.push(line(&[(20.8, 12.0), (3.4, 12.0)]));
            shapes.push(line(&[(10.3, 5.1), (3.4, 12.0), (10.3, 18.9)]));
        }
        Icon::ArrowRight => {
            shapes.push(line(&[(3.2, 12.0), (20.6, 12.0)]));
            shapes.push(line(&[(13.7, 5.1), (20.6, 12.0), (13.7, 18.9)]));
        }
        Icon::Clock => {
            shapes.push(circle(12.0, 12.0, 9.2));
            shapes.push(line(&[(12.0, 6.6), (12.0, 12.2), (16.0, 14.2)]));
        }
        Icon::Drive => {
            shapes.push(Shape::rect_stroke(
                Rect::from_two_pos(p(2.6, 7.4), p(21.4, 17.0)),
                CornerRadius::same((side * 0.09) as u8),
                stroke,
                StrokeKind::Middle,
            ));
            shapes.push(line(&[(2.6, 12.4), (21.4, 12.4)]));
            shapes.push(dot(17.2, 14.8, 1.15));
            shapes.push(dot(7.0, 14.8, 1.0));
        }
        Icon::Lock => {
            shapes.push(Shape::rect_stroke(
                Rect::from_two_pos(p(5.2, 10.6), p(18.8, 20.8)),
                CornerRadius::same((side * 0.08) as u8),
                stroke,
                StrokeKind::Middle,
            ));
            let mut shackle = Vec::new();
            let mut deg = 180.0_f32;
            while deg <= 360.0 {
                let a = deg.to_radians();
                shackle.push(p(12.0 + 4.4 * a.cos(), 10.8 + 4.6 * a.sin()));
                deg += 12.0;
            }
            shapes.push(Shape::line(shackle, stroke));
            shapes.push(dot(12.0, 15.6, 1.25));
        }
        Icon::Info => {
            shapes.push(circle(12.0, 12.0, 9.4));
            shapes.push(line(&[(12.0, 10.6), (12.0, 16.8)]));
            shapes.push(dot(12.0, 7.4, 1.2));
        }
        Icon::Gauge => {
            let mut pts = Vec::new();
            let mut deg = 150.0_f32;
            while deg <= 390.0 {
                let a = deg.to_radians();
                pts.push(p(12.0 + 9.0 * a.cos(), 13.0 + 9.0 * a.sin()));
                deg += 8.0;
            }
            shapes.push(Shape::line(pts, stroke));
            let a = 322.0_f32.to_radians();
            shapes.push(line(&[
                (12.0, 13.0),
                (12.0 + 6.2 * a.cos(), 13.0 + 6.2 * a.sin()),
            ]));
            shapes.push(dot(12.0, 13.0, 1.6));
        }
        Icon::Gamepad => {
            // Cuerpo del mando
            shapes.push(Shape::rect_stroke(
                Rect::from_two_pos(p(4.0, 6.0), p(20.0, 18.0)),
                CornerRadius::same(3),
                stroke,
                StrokeKind::Inside,
            ));
            // Sticks analógicos
            shapes.push(circle(8.0, 9.0, 2.6));
            shapes.push(circle(16.0, 15.0, 2.6));
            // Botones derecho (diamante)
            shapes.push(line(&[
                (18.0, 10.0),
                (20.0, 12.0),
                (18.0, 14.0),
                (16.0, 12.0),
                (18.0, 10.0),
            ]));
            shapes.push(dot(18.0, 10.0, 1.2));
            shapes.push(dot(20.0, 12.0, 1.2));
            shapes.push(dot(18.0, 14.0, 1.2));
            shapes.push(dot(16.0, 12.0, 1.2));
            // D-pad izquierdo
            shapes.push(line(&[(6.0, 12.0), (8.0, 12.0)]));
            shapes.push(line(&[(6.0, 10.0), (6.0, 14.0)]));
            shapes.push(dot(6.0, 12.0, 1.0));
        }
    }
    painter.extend(shapes);
}

/// Dibuja un icono dentro de la interfaz ocupando `size` puntos.
pub fn icon(ui: &mut Ui, kind: Icon, color: Color32, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_icon(ui.painter(), rect, kind, color, 1.0);
    }
    resp
}

/// Icono con fondo redondeado de color tenue.
pub fn icon_tile(ui: &mut Ui, p: &Palette, kind: Icon, color: Color32, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same((size * 0.24).round().clamp(4.0, 8.0) as u8);
        painter.rect_filled(rect, cr, with_alpha(color, 24));
        paint_icon(&painter, rect.shrink(size * 0.26), kind, color, 1.0);
    }
    let _ = p;
    resp
}

// ---------------------------------------------------------------------------
// Spinner y barras
// ---------------------------------------------------------------------------

/// Indicador de carga circular animado.
pub fn spinner(ui: &mut Ui, p: &Palette, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let center = rect.center();
        let radius = size * 0.36;
        let thickness = (size * 0.11).clamp(2.0, 3.6);
        let t = ui.ctx().input(|i| i.time) as f32;
        let start = t * 4.2;
        painter.circle_stroke(
            center,
            radius,
            Stroke::new(thickness, with_alpha(p.text, 24)),
        );
        let mut pts: Vec<Pos2> = Vec::new();
        for i in 0..=14 {
            let a = start + (i as f32 / 14.0) * std::f32::consts::TAU * 0.72;
            pts.push(pos2(
                center.x + radius * a.cos(),
                center.y + radius * a.sin(),
            ));
        }
        painter.add(Shape::line(pts.clone(), Stroke::new(thickness, color)));
        painter.circle_filled(pts[0], thickness * 0.5, color);
        ui.ctx().request_repaint();
    }
    resp
}

/// Barra de progreso redondeada que ocupa el ancho disponible.
pub fn progress_bar(ui: &mut Ui, p: &Palette, frac: f32, color: Color32, height: f32) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same((height / 2.0).round().clamp(1.0, 4.0) as u8);
        painter.rect_filled(rect, cr, with_alpha(p.text, 16));
        let f = frac.clamp(0.0, 1.0);
        if f > 0.001 {
            let w = (width * f).max(height);
            let fill = Rect::from_min_size(rect.min, vec2(w.min(width), height));
            painter.rect_filled(fill, cr, color);
        }
    }
    let _ = p;
    resp
}

// ---------------------------------------------------------------------------
// Botones, chips e insignias
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Success,
    DangerGhost,
}

pub fn button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    icon_kind: Option<Icon>,
    kind: BtnKind,
    enabled: bool,
) -> Response {
    let font = font_semi(12.5);
    let pad_x = if icon_kind.is_some() { 10.0 } else { 12.0 };
    let icon_size = 14.0;
    let gap = if icon_kind.is_some() { 6.0 } else { 0.0 };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let icon_part = if icon_kind.is_some() {
        icon_size + gap
    } else {
        0.0
    };
    let w = pad_x * 2.0 + galley.size().x + icon_part;
    let h = 32.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), sense);
    let resp = resp.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::Default
    });
    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let t = ui
            .ctx()
            .animate_bool_responsive(resp.id.with("btn"), hovered);
        let (fill, stroke_c, text_c) = match kind {
            BtnKind::Primary => (
                mix(p.accent, Color32::WHITE, 0.10 * t),
                with_alpha(Color32::WHITE, (t * 26.0) as u8),
                p.on_accent,
            ),
            BtnKind::Secondary => (
                mix(p.card_2, p.card_hover, t),
                mix(p.border, p.border_strong, t),
                p.text,
            ),
            BtnKind::Ghost => (
                with_alpha(mix(p.text, p.text, 1.0), (t * 14.0) as u8),
                Color32::TRANSPARENT,
                mix(p.text_2, p.text, t),
            ),
            BtnKind::Danger => (
                mix(p.red, Color32::WHITE, 0.10 * t),
                with_alpha(Color32::WHITE, (t * 26.0) as u8),
                Color32::from_rgb(0x1C, 0x0B, 0x0B),
            ),
            BtnKind::Success => (
                mix(p.green, Color32::WHITE, 0.10 * t),
                with_alpha(Color32::WHITE, (t * 26.0) as u8),
                Color32::from_rgb(0x07, 0x1A, 0x12),
            ),
            BtnKind::DangerGhost => (
                with_alpha(p.red, (t * 22.0) as u8),
                mix(p.border, with_alpha(p.red, 130), t),
                p.red,
            ),
        };
        let fill = if enabled { fill } else { with_alpha(fill, 80) };
        let text_c = if enabled {
            text_c
        } else {
            with_alpha(text_c, 100)
        };
        let stroke_c = if enabled {
            stroke_c
        } else {
            with_alpha(stroke_c, 50)
        };
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(7);
        if fill.a() > 0 {
            painter.rect_filled(rect, cr, fill);
        }
        if stroke_c.a() > 0 {
            painter.rect_stroke(rect, cr, Stroke::new(1.0, stroke_c), StrokeKind::Inside);
        }
        let content_w = galley.size().x + icon_part;
        let start_x = rect.center().x - content_w / 2.0;
        if let Some(ic) = icon_kind {
            let irect = Rect::from_center_size(
                pos2(start_x + icon_size / 2.0, rect.center().y),
                vec2(icon_size, icon_size),
            );
            paint_icon(&painter, irect, ic, text_c, 1.0);
        }
        painter.text(
            pos2(start_x + icon_part + galley.size().x / 2.0, rect.center().y),
            Align2::CENTER_CENTER,
            label,
            font,
            text_c,
        );
    }
    resp
}

/// Botón cuadrado con solo icono.
pub fn icon_button(ui: &mut Ui, p: &Palette, ic: Icon, enabled: bool, tooltip: &str) -> Response {
    let size = 32.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), sense);
    let resp = resp.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::Default
    });
    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let t = ui
            .ctx()
            .animate_bool_responsive(resp.id.with("ibtn"), hovered);
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(7);
        painter.rect_filled(rect, cr, mix(p.card_2, p.card_hover, t));
        painter.rect_stroke(
            rect,
            cr,
            Stroke::new(1.0, mix(p.border, p.border_strong, t)),
            StrokeKind::Inside,
        );
        let color = if enabled {
            mix(p.text_2, p.text, t)
        } else {
            with_alpha(p.text_2, 80)
        };
        paint_icon(&painter, rect.shrink(9.0), ic, color, 1.0);
    }
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

/// Botón tipo píldora (filtros y selección).
pub fn chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool, accent: Color32) -> Response {
    let font = font_semi(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let w = galley.size().x + 20.0;
    let h = 28.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(6);
        let (fill, stroke_c, text_c) = if selected {
            (with_alpha(accent, 26), with_alpha(accent, 120), accent)
        } else if hovered {
            (p.card_hover, p.border_strong, p.text)
        } else {
            (p.card_2, p.border, p.text_2)
        };
        painter.rect_filled(rect, cr, fill);
        painter.rect_stroke(rect, cr, Stroke::new(1.0, stroke_c), StrokeKind::Inside);
        painter.text(rect.center(), Align2::CENTER_CENTER, label, font, text_c);
    }
    resp
}

pub fn text_button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    color: Color32,
    enabled: bool,
) -> Response {
    let font = font_semi(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), color);
    let (rect, resp) = ui.allocate_exact_size(
        galley.size() + vec2(12.0, 6.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let resp = resp.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::Default
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let c = if !enabled {
            with_alpha(color, 70)
        } else if resp.hovered() {
            mix(color, Color32::WHITE, 0.25)
        } else {
            color
        };
        if enabled && resp.hovered() {
            painter.rect_filled(rect, CornerRadius::same(6), with_alpha(color, 16));
        }
        painter.text(rect.center(), Align2::CENTER_CENTER, label, font, c);
    }
    resp
}

/// Insignia pequeña de estado.
pub fn badge(ui: &mut Ui, p: &Palette, text: &str, color: Color32) -> Response {
    badge_with_icon(ui, p, text, color, None)
}

pub fn badge_with_icon(
    ui: &mut Ui,
    p: &Palette,
    text: &str,
    color: Color32,
    ic: Option<Icon>,
) -> Response {
    let font = font_semi(10.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), color);
    let ih = if ic.is_some() { 11.0 } else { 0.0 };
    let w = galley.size().x + if ic.is_some() { 17.0 } else { 14.0 };
    let h = 20.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(5);
        painter.rect_filled(rect, cr, with_alpha(color, 20));
        painter.rect_stroke(
            rect,
            cr,
            Stroke::new(1.0, with_alpha(color, 46)),
            StrokeKind::Inside,
        );
        let content_w = galley.size().x + ih;
        let start = rect.center().x - content_w / 2.0;
        if let Some(ic) = ic {
            let irect =
                Rect::from_center_size(pos2(start + 5.5, rect.center().y), vec2(11.0, 11.0));
            paint_icon(&painter, irect, ic, color, 1.15);
        }
        painter.text(
            pos2(start + ih + galley.size().x / 2.0, rect.center().y),
            Align2::CENTER_CENTER,
            text,
            font,
            color,
        );
    }
    let _ = p;
    resp
}

// ---------------------------------------------------------------------------
// Controles (interruptor, casilla)
// ---------------------------------------------------------------------------

/// Interruptor animado. No modifica el estado: el llamador decide qué hacer al hacer clic.
pub fn toggle(ui: &mut Ui, p: &Palette, on: bool, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(38.0, 22.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let resp = resp.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::NotAllowed
    });
    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool_responsive(resp.id.with("anim"), on);
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(11);
        let off = if resp.hovered() && enabled {
            mix(p.card_hover, p.muted, 0.45)
        } else {
            mix(p.card_hover, p.muted, 0.28)
        };
        let on_col = if enabled {
            p.accent
        } else {
            with_alpha(p.accent, 90)
        };
        let bg = mix(off, on_col, t);
        painter.rect_filled(rect, cr, if enabled { bg } else { with_alpha(bg, 150) });
        if t < 0.5 && enabled && resp.hovered() {
            painter.rect_stroke(
                rect,
                cr,
                Stroke::new(1.0, p.border_strong),
                StrokeKind::Inside,
            );
        }
        let knob_r = 7.5;
        let cx = rect.left() + 11.0 + t * (rect.width() - 22.0);
        let knob = mix(
            if enabled {
                Color32::from_rgb(0xE6, 0xE8, 0xEA)
            } else {
                with_alpha(Color32::WHITE, 140)
            },
            p.on_accent,
            t,
        );
        painter.circle_filled(pos2(cx, rect.center().y), knob_r, knob);
    }
    resp
}

/// Casilla de verificación redondeada.
pub fn checkbox(ui: &mut Ui, p: &Palette, checked: bool, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(18.0, 18.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let resp = resp.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::NotAllowed
    });
    if ui.is_rect_visible(rect) {
        let t = ui
            .ctx()
            .animate_bool_responsive(resp.id.with("chk"), checked);
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(4);
        let accent = if enabled {
            p.accent
        } else {
            with_alpha(p.accent, 90)
        };
        let fill = mix(p.card_2, accent, t);
        let stroke_col = if t > 0.5 {
            accent
        } else if enabled && resp.hovered() {
            p.border_strong
        } else {
            p.border
        };
        painter.rect_filled(rect, cr, fill);
        painter.rect_stroke(rect, cr, Stroke::new(1.0, stroke_col), StrokeKind::Inside);
        if t > 0.05 {
            let color = if enabled {
                p.on_accent
            } else {
                with_alpha(p.on_accent, 130)
            };
            let c = with_alpha(color, (t * 255.0) as u8);
            let pts = vec![
                pos2(rect.left() + 4.6, rect.top() + 9.2),
                pos2(rect.left() + 7.6, rect.top() + 12.2),
                pos2(rect.left() + 13.4, rect.top() + 6.0),
            ];
            painter.add(Shape::line(pts, Stroke::new(2.0, c)));
        }
    }
    resp
}

// ---------------------------------------------------------------------------
// Búsqueda
// ---------------------------------------------------------------------------

pub fn search_box(ui: &mut Ui, p: &Palette, query: &mut String, hint: &str, width: f32) -> bool {
    let mut changed = false;
    Frame::new()
        .fill(p.card_2)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(7)
        .inner_margin(Margin::symmetric(8, 1))
        .show(ui, |ui| {
            ui.set_width(width - 18.0);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (irect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                paint_icon(ui.painter(), irect, Icon::Search, p.muted, 1.0);
                let edit = egui::TextEdit::singleline(query)
                    .hint_text(egui::RichText::new(hint).color(p.muted).size(12.5))
                    .desired_width(f32::INFINITY)
                    .frame(Frame::NONE)
                    .font(crate::theme::font_reg(12.5))
                    .text_color(p.text)
                    .margin(Margin::symmetric(2, 5));
                let resp = ui.add(edit);
                if resp.changed() {
                    changed = true;
                }
            });
        });
    changed
}

// ---------------------------------------------------------------------------
// Anillos y gráficas
// ---------------------------------------------------------------------------

/// Dibuja un anillo de progreso con halo tenue. `frac` entre 0 y 1.
pub fn paint_ring(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    thickness: f32,
    frac: f32,
    color: Color32,
    track: Color32,
    glow: bool,
) {
    let f = frac.clamp(0.0, 1.0);
    painter.circle_stroke(center, radius, Stroke::new(thickness, track));
    if f <= 0.001 {
        return;
    }
    let start = -std::f32::consts::FRAC_PI_2;
    let sweep = f * std::f32::consts::TAU;
    let steps = ((f * 96.0).ceil() as usize).clamp(8, 120);
    let mut pts: Vec<Pos2> = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = start + sweep * i as f32 / steps as f32;
        pts.push(pos2(
            center.x + radius * a.cos(),
            center.y + radius * a.sin(),
        ));
    }
    let _ = glow;
    painter.add(Shape::line(pts.clone(), Stroke::new(thickness, color)));
}

pub struct ChartSeries<'a> {
    pub values: &'a [f32],
    pub color: Color32,
    pub name: &'a str,
}

/// Gráfica de líneas con relleno y cuadrícula, 0..=100 %.
pub fn line_chart(ui: &mut Ui, p: &Palette, height: f32, series: &[ChartSeries<'_>]) {
    let width = ui.available_width();
    let legend_h = 18.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    let legend_rect = Rect::from_min_size(rect.min, vec2(width, legend_h));
    let plot = Rect::from_min_max(
        pos2(rect.left() + 30.0, rect.top() + legend_h + 2.0),
        pos2(rect.right() - 4.0, rect.bottom() - 12.0),
    );

    // Leyenda
    let mut lx = rect.left();
    for s in series {
        painter.circle_filled(pos2(lx + 3.5, legend_rect.top() + 9.0), 3.0, s.color);
        let g = painter.layout_no_wrap(s.name.to_string(), font_semi(11.0), p.text_2);
        painter.galley(
            pos2(lx + 12.0, legend_rect.top() + 9.0 - g.size().y / 2.0),
            g.clone(),
            p.text_2,
        );
        lx += 12.0 + g.size().x + 16.0;
    }

    // Cuadrícula y etiquetas del eje Y
    for i in 0..=4 {
        let f = i as f32 / 4.0;
        let y = plot.bottom() - f * plot.height();
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0, with_alpha(p.text, if i == 0 { 20 } else { 9 })),
        );
        let label = format!("{:.0}%", f * 100.0);
        painter.text(
            pos2(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            label,
            crate::theme::font_reg(9.5),
            p.muted,
        );
    }
    for i in 1..4 {
        let x = plot.left() + plot.width() * i as f32 / 4.0;
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0, with_alpha(p.text, 8)),
        );
    }

    let n_max = series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    if n_max < 2 {
        return;
    }
    let x_at = |idx: usize| plot.left() + plot.width() * idx as f32 / (n_max - 1) as f32;
    let y_at = |v: f32| plot.bottom() - plot.height() * (v.clamp(0.0, 100.0) / 100.0);

    for s in series {
        let len = s.values.len();
        let offset = n_max - len;
        // Línea
        let pts: Vec<Pos2> = s
            .values
            .iter()
            .enumerate()
            .map(|(i, v)| pos2(x_at(i + offset), y_at(*v)))
            .collect();
        if pts.len() >= 2 {
            painter.add(Shape::line(pts.clone(), Stroke::new(1.6, s.color)));
            if let Some(last) = pts.last() {
                painter.circle_filled(*last, 2.8, s.color);
            }
        }
    }
    let _ = PathShape::line(Vec::new(), Stroke::NONE);
}

// ---------------------------------------------------------------------------
// Tarjetas
// ---------------------------------------------------------------------------

pub fn card_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(14))
}

/// Tarjeta con relleno algo más claro (para elementos anidados).
pub fn inner_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.card_2)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(8)
        .inner_margin(Margin::same(10))
}

/// Título de tarjeta con icono opcional.
pub fn card_title(ui: &mut Ui, p: &Palette, title: &str, ic: Option<Icon>, color: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        if let Some(ic) = ic {
            let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
            paint_icon(ui.painter(), r, ic, color, 1.0);
        }
        ui.label(
            egui::RichText::new(title)
                .font(crate::theme::font_semi(13.0))
                .color(p.text),
        );
    });
}

/// Fila etiqueta / valor para paneles de información.
pub fn info_row(ui: &mut Ui, p: &Palette, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add_sized(
            [92.0, 19.0],
            egui::Label::new(
                egui::RichText::new(label)
                    .font(crate::theme::font_reg(11.5))
                    .color(p.muted),
            )
            .halign(Align::LEFT),
        );
        ui.add(
            egui::Label::new(
                egui::RichText::new(value)
                    .font(crate::theme::font_reg(12.5))
                    .color(p.text),
            )
            .wrap(),
        );
    });
}

/// Cabecera estándar de página: título, subtítulo y cierre derecho opcional.
pub fn page_header(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    subtitle: &str,
    right: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                egui::RichText::new(title)
                    .font(crate::theme::font_semi(20.0))
                    .color(p.text),
            );
            ui.label(
                egui::RichText::new(subtitle)
                    .font(crate::theme::font_reg(12.5))
                    .color(p.text_2),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            right(ui);
        });
    });
}

/// Caja vacía / estado vacío con icono.
pub fn empty_state(ui: &mut Ui, p: &Palette, ic: Icon, title: &str, desc: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(22.0);
        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        let painter = ui.painter_at(rect);
        let cr = CornerRadius::same(10);
        painter.rect_filled(rect, cr, p.card_2);
        painter.rect_stroke(rect, cr, Stroke::new(1.0, p.border), StrokeKind::Inside);
        paint_icon(&painter, rect.shrink(12.0), ic, p.muted, 1.0);
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(title)
                .font(crate::theme::font_semi(13.5))
                .color(p.text),
        );
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(desc)
                .font(crate::theme::font_reg(12.0))
                .color(p.text_2),
        );
        ui.add_space(14.0);
    });
}

/// Ancho de columna para una cuadrícula de `cols` columnas con separación `gap`.
pub fn col_width(avail: f32, cols: usize, gap: f32) -> f32 {
    ((avail - gap * (cols.saturating_sub(1)) as f32) / cols.max(1) as f32).max(120.0)
}
