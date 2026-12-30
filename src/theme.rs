//! Colours, letters and sizes of the interface.

use eframe::egui::{self, Color32};

const fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Stage light on midnight blue. What is chosen or can be pressed first is
/// amber with dark ink on it.
pub const APP_COLOR: Color32 = rgb(0xF5B041);
/// Text and icons drawn on the amber.
pub const ON_ACCENT: Color32 = rgb(0x1A1626);
pub const SECONDARY: Color32 = rgb(0x8FB4FF);
pub const ACTIVE_TINT: Color32 = rgb(0xF9D79A);
pub const MENUBAR_BG: Color32 = rgb(0x1B1D2E);
pub const MENUBAR_FG: Color32 = rgb(0xF1F2FA);
pub const MENU_DARK_BG: Color32 = rgb(0x151726);
pub const MENU_DARK_INSET: Color32 = rgb(0x0E1019);
pub const MENU_DARK_STROKE: Color32 = rgb(0x313552);
pub const SEGMENTED_TRACK: Color32 = rgb(0x2A2E48);
pub const WINDOW_BG: Color32 = rgb(0x131522);
pub const DESK_BG: Color32 = rgb(0x2A2E48);
pub const PANE_HEADER_BG: Color32 = rgb(0x1B1D2E);
pub const SEARCH_BG: Color32 = rgb(0x262A42);
pub const SEARCH_FG: Color32 = rgb(0xA7ACC8);
pub const STAR_ON: Color32 = rgb(0xF5B041);
pub const STAR_OFF: Color32 = rgb(0x4A5074);
pub const DARK_LABEL: Color32 = rgb(0x969CBC);
pub const EMPTY_TEXT: Color32 = rgb(0x8A8FA8);
/// what erases something
pub const DANGER: Color32 = rgb(0xFF8A80);
/// Page behind the chart.
pub const PAGE_BG: Color32 = rgb(0xFBF7EF);
/// Text on the paper, and its quieter shade.
pub const PAGE_INK: Color32 = rgb(0x23202C);
pub const PAGE_SUB: Color32 = rgb(0x7A7268);
/// Chords on the paper, and in low light.
pub const CHORD_INK: Color32 = rgb(0xC2410C);
pub const CHORD_LOW: Color32 = APP_COLOR;
/// The band with the song's name, a step lighter than the menu above it.
pub const BAND_BG: Color32 = rgb(0x262B4A);
pub const BAND_LOW: Color32 = rgb(0x1B1D2E);
pub const BAND_SUB: Color32 = rgb(0xBFC4E0);
/// Lists: flat rows on the window, parted by hairlines.
pub const LIST_HEADER: Color32 = WINDOW_BG;
pub const LIST_ROW: Color32 = rgb(0x1F2236);
pub const LIST_SELECTED: Color32 = rgb(0x4A3B24);
pub const LIST_TEXT: Color32 = rgb(0xF1F2FA);
pub const LIST_SUB: Color32 = rgb(0x969CBC);
pub const LIST_HEADER_TEXT: Color32 = APP_COLOR;
/// The controls floating over the chart.
pub const CAPSULE_BG: Color32 = rgb(0x1B1D2E);
pub const GRAY: Color32 = rgb(0x80849C);
/// Selected and pressed things that keep white text.
pub const ACCENT_DEEP: Color32 = rgb(0x7A5A1E);

pub fn row_divider() -> Color32 {
    Color32::from_rgba_unmultiplied(0x9A, 0xA2, 0xD8, 20)
}

pub fn secondary_dim() -> Color32 {
    rgb(0x27304A)
}

pub fn section_color() -> Color32 {
    Color32::from_rgba_unmultiplied(0xF5, 0xB0, 0x41, 0x66)
}

/// The left rail, on wide screens.
pub const RAIL_W: f32 = 88.0;
/// The tabs at the bottom, on phones.
pub const TABS_H: f32 = 60.0;
pub const MODAL_W: f32 = 540.0;
pub const MODAL_H: f32 = 750.0;
pub const MENUBAR_H: f32 = 54.0;
pub const LIVEBAR_H: f32 = 46.0;
pub const WIDE: f32 = 700.0;

pub fn named_color(name: &str) -> Option<Color32> {
    let n = name.trim().trim_start_matches('#').to_lowercase();
    let c = match n.as_str() {
        "red" => Color32::from_rgb(0xFF, 0x00, 0x00),
        "orange" => Color32::from_rgb(0xFF, 0x96, 0x00),
        "yellow" => Color32::from_rgb(0xFF, 0xE6, 0x00),
        "green" => Color32::from_rgb(0x3C, 0xB0, 0x00),
        "blue" => Color32::from_rgb(0x00, 0x66, 0xFF),
        "purple" => Color32::from_rgb(0x99, 0x33, 0xCC),
        "pink" => Color32::from_rgb(0xFF, 0x00, 0xB4),
        "gray" | "grey" => Color32::from_rgb(0x80, 0x80, 0x80),
        "black" => Color32::BLACK,
        "white" => Color32::WHITE,
        "teal" | "onsong" => Color32::from_rgb(0x12, 0x8C, 0x9A),
        hex if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) => {
            let v = u32::from_str_radix(hex, 16).ok()?;
            Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
        }
        _ => return None,
    };
    Some(c)
}

/// The typeface (Barlow, SIL Open Font License; see assets/fonts): drawn after
/// road signs, so it stays readable from a music stand's distance. Inter stays
/// behind it for the letters it lacks.
static BARLOW: &[u8] = include_bytes!("../assets/fonts/Barlow-Regular.ttf");
static BARLOW_BOLD: &[u8] = include_bytes!("../assets/fonts/Barlow-SemiBold.ttf");
static INTER: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

/// The heavier letters, for names and titles.
pub fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bold".into()))
}

/// Typeface for the whole app: modern (Barlow) or classic (egui's own). The
/// classic faces stay behind for any letter the modern ones lack (♯ ♭, symbols).
pub fn set_fonts(ctx: &egui::Context, classic: bool) {
    let mut f = egui::FontDefinitions::default();
    for (name, data) in [("barlow", BARLOW), ("barlow-bold", BARLOW_BOLD), ("inter", INTER)] {
        f.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_static(data)));
    }
    let own = f.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let mut list = own.clone();
    // with the classic faces Inter comes last: it has the arrows they lack
    list.insert(if classic { list.len() } else { 0 }, "inter".into());
    if !classic {
        list.insert(0, "barlow".into());
    }
    let mut heavy = vec!["barlow-bold".to_owned(), "inter".to_owned()];
    heavy.extend(own);
    f.families.insert(egui::FontFamily::Proportional, list);
    f.families.insert(egui::FontFamily::Name("bold".into()), heavy);
    ctx.set_fonts(f);
}

/// A one-line text field with room around the words.
pub fn field(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(egui::Margin::symmetric(10, 6))
}

pub fn apply(ctx: &egui::Context) {
    // there from the very first picture: the titles ask for the bold face
    set_fonts(ctx, false);
    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = WINDOW_BG;
    v.window_fill = MENU_DARK_BG;
    v.extreme_bg_color = SEARCH_BG;
    v.faint_bg_color = LIST_ROW;
    v.selection.bg_fill = ACCENT_DEEP;
    v.selection.stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = APP_COLOR;
    v.widgets.inactive.bg_fill = rgb(0x4A5074);
    v.widgets.inactive.weak_bg_fill = rgb(0x2A2E48);
    v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.bg_fill = rgb(0x363B5C);
    v.widgets.hovered.weak_bg_fill = rgb(0x363B5C);
    v.widgets.active.bg_fill = ACCENT_DEEP;
    v.widgets.active.weak_bg_fill = ACCENT_DEEP;
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, rgb(0xE4E6F4));
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, MENU_DARK_STROKE);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = egui::CornerRadius::same(5);
    }
    v.window_corner_radius = egui::CornerRadius::same(8);
    v.menu_corner_radius = egui::CornerRadius::same(6);
    style.visuals = v;
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.interact_size.y = 34.0;
    style.spacing.slider_width = 200.0;
    // egui's own fades (menus, folding sections, scroll bars, tooltips)
    style.animation_time = 0.15;
    // thin scroll bars that widen under the mouse and leave no gutter
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    crate::anim::install(ctx);
    use egui::{FontFamily, FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Heading, bold(20.0)),
        (TextStyle::Monospace, FontId::new(15.0, FontFamily::Monospace)),
    ]
    .into();
    ctx.set_style(style);
}

/// The app's icon, drawn here (no image file): a spotlight falling on an
/// empty stage. RGBA, `n`×`n`.
pub fn app_icon(n: u32) -> Vec<u8> {
    let s = n as f32 / 256.0;
    let cover = |d: f32| (0.5 - d * s).clamp(0.0, 1.0);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let amber = [245.0, 176.0, 65.0];
    let mut px = vec![0u8; (n * n * 4) as usize];
    for y in 0..n {
        for x in 0..n {
            let p = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            // rounded square, night sky
            let (qx, qy) = ((p.0 - 128.0).abs() - 120.0 + 60.0, (p.1 - 128.0).abs() - 120.0 + 60.0);
            let edge = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - 60.0;
            let mut c = mix([44.0, 48.0, 92.0], [19.0, 21.0, 38.0], p.1 / 256.0);
            // the beam: a cone from the lamp to the floor, fading as it falls
            let t = ((p.1 - 58.0) / 130.0).clamp(0.0, 1.0);
            let half = 15.0 + 61.0 * t;
            let beam = (p.0 - 128.0).abs() - half;
            if p.1 >= 58.0 && p.1 <= 190.0 {
                c = mix(c, amber, cover(beam) * (0.78 - 0.34 * t));
            }
            // the pool of light on the floor
            let (ex, ey) = ((p.0 - 128.0) / 80.0, (p.1 - 190.0) / 23.0);
            let pool = ((ex * ex + ey * ey).sqrt() - 1.0) * 23.0;
            c = mix(c, [255.0, 214.0, 138.0], cover(pool));
            // the lamp
            let (lx, ly) = ((p.0 - 128.0).abs() - 24.0 + 8.0, (p.1 - 50.0).abs() - 15.0 + 8.0);
            let lamp = (lx.max(0.0).powi(2) + ly.max(0.0).powi(2)).sqrt() + lx.max(ly).min(0.0) - 8.0;
            c = mix(c, [241.0, 242.0, 250.0], cover(lamp));
            let i = ((y * n + x) * 4) as usize;
            for k in 0..3 {
                px[i + k] = c[k].clamp(0.0, 255.0) as u8;
            }
            px[i + 3] = (cover(edge) * 255.0) as u8;
        }
    }
    px
}

/// Width of the library beside the rail.
pub const LIBRARY_W: f32 = 430.0;

/// Room a wide page leaves at its right, so the play strip covers no text.
pub const STRIP_ROOM: f32 = 66.0;
