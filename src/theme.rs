//! Paleta de colores, tipografías y estilo visual de Pulse Optimizer.
//!
//! Estética «Linear-inspired»: fondos carbón, bordes sutiles, acento cian,
//! superficies planas con esquinas suaves y tipografía Inter.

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
        primary: Color32::from_rgb(0x8D, 0xEB, 0xFF),
        secondary: Color32::from_rgb(0x5B, 0xC8, 0xE6),
    },
    Accent {
        name_key: Tr::ColorViolet,
        primary: Color32::from_rgb(0xB8, 0xA6, 0xFF),
        secondary: Color32::from_rgb(0x8D, 0x7B, 0xF0),
    },
    Accent {
        name_key: Tr::ColorEmerald,
        primary: Color32::from_rgb(0x7F, 0xE0, 0xB4),
        secondary: Color32::from_rgb(0x3F, 0xB6, 0x8A),
    },
    Accent {
        name_key: Tr::ColorAmber,
        primary: Color32::from_rgb(0xF2, 0xC9, 0x7C),
        secondary: Color32::from_rgb(0xD9, 0x9A, 0x4E),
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
    // Las constantes de paleta son opacas; si ya tienen alfa, la escalamos.
    let alpha = ((c.a() as u16 * a as u16) / 255) as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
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
            accent_soft: with_alpha(a.primary, 26),
            on_accent: Color32::from_rgb(0x0B, 0x11, 0x14),
            // Superficies carbón
            bg: Color32::from_rgb(0x1B, 0x1C, 0x1E),
            sidebar: Color32::from_rgb(0x18, 0x19, 0x1B),
            card: Color32::from_rgb(0x20, 0x21, 0x24),
            card_2: Color32::from_rgb(0x26, 0x27, 0x2B),
            card_hover: Color32::from_rgb(0x2B, 0x2D, 0x31),
            border: Color32::from_rgb(0x30, 0x32, 0x36),
            border_strong: Color32::from_rgb(0x3D, 0x40, 0x45),
            // Tipografía
            text: Color32::from_rgb(0xEC, 0xED, 0xEE),
            text_2: Color32::from_rgb(0xA0, 0xA4, 0xAB),
            muted: Color32::from_rgb(0x6F, 0x74, 0x7C),
            // Semánticos (tonos suaves, sin neón)
            green: Color32::from_rgb(0x6F, 0xD6, 0xA4),
            amber: Color32::from_rgb(0xEC, 0xBC, 0x74),
            red: Color32::from_rgb(0xEE, 0x7E, 0x7E),
            blue: Color32::from_rgb(0x86, 0xB4, 0xF5),
            violet: Color32::from_rgb(0xB7, 0xA6, 0xF5),
            cyan: Color32::from_rgb(0x8D, 0xEB, 0xFF),
            pink: Color32::from_rgb(0xE9, 0xA2, 0xC6),
        }
    }

    /// Paleta AMOLED: superficies negro puro (#000000) para apagar píxeles en pantallas OLED.
    /// Los bordes son sutiles y el texto es blanco/gris para máximo contraste.
    pub fn new_amoled(accent_idx: usize) -> Self {
        let a = &ACCENTS[accent_idx % ACCENTS.len()];
        Self {
            accent: a.primary,
            accent2: a.secondary,
            accent_soft: with_alpha(a.primary, 26),
            on_accent: Color32::from_rgb(0x00, 0x00, 0x00),
            // Superficies negro puro (AMOLED)
            bg: Color32::from_rgb(0x00, 0x00, 0x00),
            sidebar: Color32::from_rgb(0x00, 0x00, 0x00),
            card: Color32::from_rgb(0x0A, 0x0A, 0x0A),
            card_2: Color32::from_rgb(0x0F, 0x0F, 0x0F),
            card_hover: Color32::from_rgb(0x15, 0x15, 0x15),
            border: Color32::from_rgb(0x1A, 0x1A, 0x1A),
            border_strong: Color32::from_rgb(0x2A, 0x2A, 0x2A),
            // Tipografía blanco / gris para contraste máximo
            text: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            text_2: Color32::from_rgb(0xB3, 0xB3, 0xB3),
            muted: Color32::from_rgb(0x52, 0x52, 0x52),
            // Semánticos
            green: Color32::from_rgb(0x6F, 0xD6, 0xA4),
            amber: Color32::from_rgb(0xEC, 0xBC, 0x74),
            red: Color32::from_rgb(0xEE, 0x7E, 0x7E),
            blue: Color32::from_rgb(0x86, 0xB4, 0xF5),
            violet: Color32::from_rgb(0xB7, 0xA6, 0xF5),
            cyan: Color32::from_rgb(0x8D, 0xEB, 0xFF),
            pink: Color32::from_rgb(0xE9, 0xA2, 0xC6),
        }
    }
}

// ---------------------------------------------------------------------------
// Tipografías (Inter incluida en el binario; Segoe UI como respaldo)
// ---------------------------------------------------------------------------

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");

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

/// Carga Inter (embebida) y usa Segoe UI / Consolas de Windows como respaldo.
pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "inter".to_string(),
        Arc::new(FontData::from_static(INTER_REGULAR)),
    );
    fonts.font_data.insert(
        "inter_medium".to_string(),
        Arc::new(FontData::from_static(INTER_MEDIUM)),
    );
    fonts.font_data.insert(
        "inter_semibold".to_string(),
        Arc::new(FontData::from_static(INTER_SEMIBOLD)),
    );
    fonts.font_data.insert(
        "inter_bold".to_string(),
        Arc::new(FontData::from_static(INTER_BOLD)),
    );

    let dir = Path::new(r"C:\Windows\Fonts");
    for (key, file) in [("segoe", "segoeui.ttf"), ("consola", "consola.ttf")] {
        if let Some(data) = read_font(dir, file) {
            fonts.font_data.insert(key.to_string(), data);
        }
    }

    // Familias base: Inter primero, luego Segoe UI y los glifos de respaldo de egui.
    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    let mut idx = 0;
    for key in ["inter", "segoe"] {
        if fonts.font_data.contains_key(key) {
            prop.insert(idx, key.to_string());
            idx += 1;
        }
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
        let skip = ["inter", "inter_medium", "inter_semibold", "inter_bold"];
        list.extend(
            fallback
                .iter()
                .filter(|k| !skip.contains(&k.as_str()))
                .cloned(),
        );
        fonts.families.insert(FontFamily::Name(name.into()), list);
    };
    add_family("PulseSemi", &["inter_semibold", "inter_medium", "inter"]);
    add_family("PulseBold", &["inter_bold", "inter_semibold", "inter"]);
    add_family("PulseDisplay", &["inter_bold", "inter_semibold", "inter"]);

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
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.extreme_bg_color = Color32::from_rgb(0x16, 0x17, 0x19);
    v.faint_bg_color = p.card_2;
    v.override_text_color = Some(p.text);
    v.warn_fg_color = p.amber;
    v.error_fg_color = p.red;
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = with_alpha(p.accent, 60);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(90),
    };

    let widgets = &mut v.widgets;
    widgets.noninteractive.bg_fill = p.card;
    widgets.noninteractive.weak_bg_fill = p.card;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    widgets.noninteractive.corner_radius = CornerRadius::same(8);

    widgets.inactive.bg_fill = p.card_2;
    widgets.inactive.weak_bg_fill = p.card_2;
    widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    widgets.inactive.corner_radius = CornerRadius::same(6);

    widgets.hovered.bg_fill = p.card_hover;
    widgets.hovered.weak_bg_fill = p.card_hover;
    widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    widgets.hovered.corner_radius = CornerRadius::same(6);

    widgets.active.bg_fill = with_alpha(p.accent, 44);
    widgets.active.weak_bg_fill = with_alpha(p.accent, 44);
    widgets.active.bg_stroke = Stroke::new(1.0, with_alpha(p.accent, 170));
    widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    widgets.active.corner_radius = CornerRadius::same(6);

    widgets.open = widgets.hovered;
    style.visuals = v;

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size = egui::vec2(32.0, 30.0);
    style.spacing.window_margin = Margin::same(14);
    style.spacing.menu_margin = Margin::same(6);

    style.text_styles = [
        (TextStyle::Heading, font_bold(20.0)),
        (TextStyle::Body, font_reg(13.5)),
        (TextStyle::Monospace, font_mono(12.5)),
        (TextStyle::Button, font_semi(13.0)),
        (TextStyle::Small, font_reg(11.0)),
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
            let radius = 13.0_f32;
            let cx = fx.clamp(radius, W as f32 - radius);
            let cy = fy.clamp(radius, H as f32 - radius);
            let dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if dist > radius {
                continue;
            }
            let edge_alpha = (radius - dist).clamp(0.0, 1.0);
            // Fondo carbón plano
            let t = ((fx + fy) / (W as f32 + H as f32)).clamp(0.0, 1.0);
            let mut col = mix(
                Color32::from_rgb(0x26, 0x27, 0x2B),
                Color32::from_rgb(0x18, 0x19, 0x1B),
                t,
            );
            // Halo muy tenue del acento
            let d = ((fx - 44.0).powi(2) + (fy - 22.0).powi(2)).sqrt();
            let glow = (1.0 - (d / 46.0)).clamp(0.0, 1.0);
            col = mix(col, p.accent, glow * 0.10);

            // Línea de pulso (ECG) estilizada
            let wave = pulse_y(fx);
            let thickness = 3.2_f32;
            if let Some(wy) = wave {
                let dline = (fy - wy).abs();
                if dline < thickness {
                    let a = (1.0 - dline / thickness).clamp(0.0, 1.0);
                    col = mix(col, p.accent, a);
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
