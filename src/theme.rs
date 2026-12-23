//! Paleta de colores, tipografías y estilo visual de Pulse Optimizer.

use std::path::Path;
use std::sync::Arc;

use crate::i18n::Tr;
use egui::epaint::Shadow;
use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, ThemePreference, Visuals,
};

pub struct Accent {
    pub name_key: Tr,
    pub primary: Color32,
    pub secondary: Color32,
}

impl Accent {
    pub fn name(&self) -> &'static str {
        crate::i18n::tr(self.name_key)
    }
}

pub const ACCENTS: [Accent; 4] = [
    Accent {
        name_key: Tr::ColorCyan,
        primary: Color32::from_rgb(0x22, 0xD3, 0xEE),
        secondary: Color32::from_rgb(0x63, 0x66, 0xF1),
    },
    Accent {
        name_key: Tr::ColorViolet,
        primary: Color32::from_rgb(0xA7, 0x8B, 0xFA),
        secondary: Color32::from_rgb(0xEC, 0x48, 0x99),
    },
    Accent {
        name_key: Tr::ColorEmerald,
        primary: Color32::from_rgb(0x34, 0xD3, 0x99),
        secondary: Color32::from_rgb(0x0E, 0xA5, 0xE9),
    },
    Accent {
        name_key: Tr::ColorAmber,
        primary: Color32::from_rgb(0xFB, 0xBF, 0x24),
        secondary: Color32::from_rgb(0xFB, 0x71, 0x85),
    },
];

#[derive(Clone, Copy)]
pub struct Palette {
    pub accent: Color32,
    pub accent2: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_2: Color32,
    pub card_hover: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_2: Color32,
    pub muted: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub blue: Color32,
    pub violet: Color32,
    pub cyan: Color32,
    pub pink: Color32,
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

impl Palette {
    pub fn new(accent_idx: usize) -> Self {
        let a = &ACCENTS[accent_idx % ACCENTS.len()];
        Self {
            accent: a.primary,
            accent2: a.secondary,
            accent_soft: with_alpha(a.primary, 34),
            on_accent: Color32::from_rgb(0x06, 0x12, 0x1F),
            bg: Color32::from_rgb(0x0A, 0x0F, 0x1C),
            sidebar: Color32::from_rgb(0x0C, 0x12, 0x23),
            card: Color32::from_rgb(0x11, 0x19, 0x2D),
            card_2: Color32::from_rgb(0x17, 0x21, 0x3A),
            card_hover: Color32::from_rgb(0x1D, 0x29, 0x46),
            border: Color32::from_rgba_unmultiplied(0x94, 0xA3, 0xB8, 0x24),
            border_strong: Color32::from_rgba_unmultiplied(0x94, 0xA3, 0xB8, 0x4A),
            text: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            text_2: Color32::from_rgb(0x9C, 0xAB, 0xC2),
            muted: Color32::from_rgb(0x67, 0x76, 0x8F),
            green: Color32::from_rgb(0x34, 0xD3, 0x99),
            amber: Color32::from_rgb(0xFB, 0xBF, 0x24),
            red: Color32::from_rgb(0xFB, 0x71, 0x85),
            blue: Color32::from_rgb(0x60, 0xA5, 0xFA),
            violet: Color32::from_rgb(0xA7, 0x8B, 0xFA),
            cyan: Color32::from_rgb(0x22, 0xD3, 0xEE),
            pink: Color32::from_rgb(0xF4, 0x72, 0xB6),
        }
    }
}

// ---------------------------------------------------------------------------
// Tipografías
// ---------------------------------------------------------------------------

pub fn font_reg(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn font_semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("PulseSemi".into()))
}
pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("PulseBold".into()))
}
pub fn font_display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("PulseDisplay".into()))
}
pub fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

fn read_font(dir: &Path, file: &str) -> Option<Arc<FontData>> {
    std::fs::read(dir.join(file))
        .ok()
        .map(|bytes| Arc::new(FontData::from_owned(bytes)))
}

/// Carga Segoe UI (y Consolas) desde Windows con los nombres de egui como respaldo.
pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let dir = Path::new(r"C:\Windows\Fonts");

    for (key, file) in [
        ("segoe", "segoeui.ttf"),
        ("semibold", "seguisb.ttf"),
        ("bold", "segoeuib.ttf"),
        ("black", "seguibl.ttf"),
        ("consola", "consola.ttf"),
    ] {
        if let Some(data) = read_font(dir, file) {
            fonts.font_data.insert(key.to_string(), data);
        }
    }

    // Familias base: Segoe UI primero, luego los glifos de respaldo de egui.
    if fonts.font_data.contains_key("segoe") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".to_string());
    }
    if fonts.font_data.contains_key("consola") {
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "consola".to_string());
    }

    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut add_family = |name: &str, keys: &[&str]| {
        let mut list: Vec<String> = keys
            .iter()
            .filter(|k| fonts.font_data.contains_key(**k))
            .map(|k| k.to_string())
            .collect();
        list.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(name.into()), list);
    };
    add_family("PulseSemi", &["semibold", "bold", "segoe"]);
    add_family("PulseBold", &["bold", "semibold", "segoe"]);
    add_family("PulseDisplay", &["black", "bold", "segoe"]);

    ctx.set_fonts(fonts);
}

// ---------------------------------------------------------------------------
// Estilo global
// ---------------------------------------------------------------------------

pub fn apply_style(ctx: &Context, p: &Palette) {
    ctx.set_theme(ThemePreference::Dark);
    let mut style = (*ctx.global_style()).clone();

    let mut v = Visuals::dark();
    v.panel_fill = p.bg;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = Color32::from_rgb(0x08, 0x0D, 0x19);
    v.faint_bg_color = p.card_2;
    v.override_text_color = Some(p.text);
    v.warn_fg_color = p.amber;
    v.error_fg_color = p.red;
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = with_alpha(p.accent, 70);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_shadow = Shadow {
        offset: [0, 12],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(130),
    };
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 20,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };

    let widgets = &mut v.widgets;
    widgets.noninteractive.bg_fill = p.card;
    widgets.noninteractive.weak_bg_fill = p.card;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    widgets.noninteractive.corner_radius = CornerRadius::same(10);

    widgets.inactive.bg_fill = p.card_2;
    widgets.inactive.weak_bg_fill = p.card_2;
    widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    widgets.inactive.corner_radius = CornerRadius::same(10);

    widgets.hovered.bg_fill = p.card_hover;
    widgets.hovered.weak_bg_fill = p.card_hover;
    widgets.hovered.bg_stroke = Stroke::new(1.0, with_alpha(p.accent, 150));
    widgets.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    widgets.hovered.corner_radius = CornerRadius::same(10);

    widgets.active.bg_fill = with_alpha(p.accent, 70);
    widgets.active.weak_bg_fill = with_alpha(p.accent, 70);
    widgets.active.bg_stroke = Stroke::new(1.0, with_alpha(p.accent, 200));
    widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    widgets.active.corner_radius = CornerRadius::same(10);

    widgets.open = widgets.hovered;
    style.visuals = v;

    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.interact_size = egui::vec2(36.0, 34.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.menu_margin = Margin::same(8);

    style.text_styles = [
        (TextStyle::Heading, font_bold(24.0)),
        (TextStyle::Body, font_reg(14.0)),
        (TextStyle::Monospace, font_mono(13.0)),
        (TextStyle::Button, font_semi(14.0)),
        (TextStyle::Small, font_reg(11.5)),
    ]
    .into_iter()
    .collect();

    ctx.set_global_style(style);
}

/// Icono vectorial de la ventana (generado por código, 64x64).
pub fn app_icon() -> egui::IconData {
    const W: usize = 64;
    const H: usize = 64;
    let mut rgba = vec![0u8; W * H * 4];
    let p = Palette::new(0);

    for y in 0..H {
        for x in 0..W {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            // Esquinas redondeadas
            let radius = 14.0_f32;
            let cx = fx.clamp(radius, W as f32 - radius);
            let cy = fy.clamp(radius, H as f32 - radius);
            let dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if dist > radius {
                continue;
            }
            let edge_alpha = (radius - dist).clamp(0.0, 1.0);
            // Fondo degradado diagonal
            let t = ((fx + fy) / (W as f32 + H as f32)).clamp(0.0, 1.0);
            let mut col = mix(
                Color32::from_rgb(0x14, 0x1D, 0x36),
                Color32::from_rgb(0x0A, 0x10, 0x20),
                t,
            );
            // Halo del acento
            let d = ((fx - 44.0).powi(2) + (fy - 22.0).powi(2)).sqrt();
            let glow = (1.0 - (d / 44.0)).clamp(0.0, 1.0);
            col = mix(col, p.accent, glow * 0.28);

            // Línea de pulso (ECG) estilizada
            let wave = pulse_y(fx);
            let thickness = 3.4_f32;
            if let Some(wy) = wave {
                let dline = (fy - wy).abs();
                if dline < thickness {
                    let a = (1.0 - dline / thickness).clamp(0.0, 1.0);
                    let col2 = mix(col, p.accent, a);
                    col = col2;
                }
            }
            let alpha = (edge_alpha * 255.0) as u8;
            let idx = (y * W + x) * 4;
            rgba[idx] = col.r();
            rgba[idx + 1] = col.g();
            rgba[idx + 2] = col.b();
            rgba[idx + 3] = alpha;
        }
    }
    egui::IconData {
        rgba,
        width: W as u32,
        height: H as u32,
    }
}

fn pulse_y(x: f32) -> Option<f32> {
    // Coordenadas normalizadas 0..64
    let pts: [(f32, f32); 9] = [
        (8.0, 33.0),
        (21.0, 33.0),
        (26.0, 24.0),
        (31.5, 45.0),
        (38.0, 14.0),
        (44.0, 33.0),
        (49.0, 33.0),
        (52.0, 28.0),
        (56.0, 33.0),
    ];
    for w in pts.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x >= x0 && x <= x1 && (x1 - x0).abs() > 0.001 {
            let t = (x - x0) / (x1 - x0);
            return Some(y0 + (y1 - y0) * t);
        }
    }
    None
}
