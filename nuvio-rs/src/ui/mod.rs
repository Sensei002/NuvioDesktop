//! egui widget and screens that reproduce the Nuvio interface.

pub mod icons;
pub mod jelly;
pub mod nav;
pub mod screens;
pub mod widgets;

pub use jelly::JellyNavBar;

use crate::core::palette::ResolvedTheme;
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

/// Font family name used for all Nuvio text.
pub const NUVIO_FONT: &str = "JetBrainsSans";

/// Install the bundled JetBrains Sans fonts (regular/semibold/bold).
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let regular = include_bytes!("../../assets/fonts/jetbrains_sans_regular.ttf");
    let semibold = include_bytes!("../../assets/fonts/jetbrains_sans_semibold.ttf");
    let bold = include_bytes!("../../assets/fonts/jetbrains_sans_bold.ttf");

    fonts.font_data.insert(
        "nuvio_regular".to_owned(),
        std::sync::Arc::new(FontData::from_static(regular)),
    );
    fonts.font_data.insert(
        "nuvio_semibold".to_owned(),
        std::sync::Arc::new(FontData::from_static(semibold)),
    );
    fonts.font_data.insert(
        "nuvio_bold".to_owned(),
        std::sync::Arc::new(FontData::from_static(bold)),
    );

    fonts.families.insert(
        FontFamily::Name(NUVIO_FONT.into()),
        vec![
            "nuvio_regular".to_owned(),
            "nuvio_semibold".to_owned(),
            "nuvio_bold".to_owned(),
        ],
    );

    let mut proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    proportional.insert(0, "nuvio_regular".to_owned());
    fonts
        .families
        .insert(FontFamily::Proportional, proportional);

    ctx.set_fonts(fonts);
}

/// A size-aware text style set built from the theme.
pub fn apply_text_styles(ctx: &egui::Context, scale: f32) {
    let s = scale;
    ctx.all_styles_mut(move |style| {
        let family = FontFamily::Name(NUVIO_FONT.into());
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(crate::core::tokens::type_size::TITLE_LG * s, family.clone()),
            ),
            (
                TextStyle::Body,
                FontId::new(crate::core::tokens::type_size::BODY_APP * s, family.clone()),
            ),
            (
                TextStyle::Monospace,
                FontId::new(
                    crate::core::tokens::type_size::BODY_MD * s,
                    FontFamily::Monospace,
                ),
            ),
            (
                TextStyle::Button,
                FontId::new(crate::core::tokens::type_size::BODY_MD * s, family.clone()),
            ),
            (
                TextStyle::Small,
                FontId::new(crate::core::tokens::type_size::BODY_SM * s, family),
            ),
        ]
        .into();
    });
}

/// Apply the resolved Nuvio palette to the egui visuals.
pub fn apply_visuals(ctx: &egui::Context, theme: &ResolvedTheme) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = theme.background();
    visuals.window_fill = theme.surface();
    visuals.extreme_bg_color = Color32::from_rgb(0x05, 0x05, 0x05);
    visuals.faint_bg_color = theme.surface_card();
    visuals.override_text_color = Some(theme.text_primary());
    visuals.hyperlink_color = theme.accent();
    visuals.selection.bg_fill = with_alpha(theme.accent(), 70);
    visuals.selection.stroke = egui::Stroke::new(1.0, theme.accent());
    visuals.window_stroke = egui::Stroke::new(1.0, theme.border_default());
    visuals.window_corner_radius = egui::CornerRadius::same(crate::core::tokens::radius::XL as u8);
    visuals.menu_corner_radius = egui::CornerRadius::same(crate::core::tokens::radius::LG as u8);

    let w = &mut visuals.widgets;
    w.noninteractive.bg_fill = theme.surface();
    w.noninteractive.weak_bg_fill = theme.surface();
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0, theme.border_default());
    w.noninteractive.fg_stroke = egui::Stroke::new(1.0, theme.text_secondary());

    w.inactive.bg_fill = theme.surface_card();
    w.inactive.weak_bg_fill = theme.surface_card();
    w.inactive.bg_stroke = egui::Stroke::new(1.0, theme.border_default());
    w.inactive.fg_stroke = egui::Stroke::new(1.0, theme.text_primary());

    w.hovered.bg_fill = lighten(theme.surface_card(), 14);
    w.hovered.weak_bg_fill = lighten(theme.surface_card(), 14);
    w.hovered.bg_stroke = egui::Stroke::new(1.0, theme.border_strong());
    w.hovered.fg_stroke = egui::Stroke::new(1.0, theme.text_primary());

    w.active.bg_fill = lighten(theme.surface_card(), 24);
    w.active.weak_bg_fill = lighten(theme.surface_card(), 24);
    w.active.bg_stroke = egui::Stroke::new(1.0, theme.accent());
    w.active.fg_stroke = egui::Stroke::new(1.0, theme.text_primary());

    w.open.bg_fill = theme.surface_card();
    w.open.bg_stroke = egui::Stroke::new(1.0, theme.accent());

    ctx.set_visuals(visuals);
}

/// Helper: same colour with a new alpha (egui uses premultiplied alpha).
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let a = alpha as u16;
    let scale = |c: u8| ((c as u16 * a) / 255) as u8;
    Color32::from_rgba_premultiplied(scale(color.r()), scale(color.g()), scale(color.b()), alpha)
}

/// Helper: lighten a colour by adding `amount` to each channel.
pub fn lighten(color: Color32, amount: u8) -> Color32 {
    Color32::from_rgb(
        color.r().saturating_add(amount),
        color.g().saturating_add(amount),
        color.b().saturating_add(amount),
    )
}

/// Linear gradient helper for accent pills (egui has no built-in gradient).
pub fn gradient_rect(
    painter: &egui::Painter,
    rect: egui::Rect,
    _corner_radius: f32,
    colors: &[Color32],
) {
    if colors.is_empty() {
        return;
    }
    if colors.len() == 1 {
        painter.rect_filled(rect, 0.0, colors[0]);
        return;
    }
    let steps = 64;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let color = lerp_gradient(colors, (t0 + t1) * 0.5);
        let y0 = rect.top() + rect.height() * t0;
        let y1 = rect.top() + rect.height() * t1;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), y0),
                egui::pos2(rect.right(), y1 + 0.5),
            ),
            0.0,
            color,
        );
    }
}

fn lerp_gradient(colors: &[Color32], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let scaled = t * (colors.len() - 1) as f32;
    let i = scaled.floor() as usize;
    let j = (i + 1).min(colors.len() - 1);
    let f = scaled - i as f32;
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * f) as u8;
    Color32::from_rgb(
        lerp(colors[i].r(), colors[j].r()),
        lerp(colors[i].g(), colors[j].g()),
        lerp(colors[i].b(), colors[j].b()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_alpha_preserves_channel_ratio() {
        let out = with_alpha(Color32::from_rgb(200, 100, 50), 128);
        assert_eq!(out.a(), 128);
        assert!(out.r() < 200 && out.r() > 90);
    }

    #[test]
    fn gradient_lerp_hits_endpoints() {
        let colors = [Color32::BLACK, Color32::WHITE];
        assert_eq!(lerp_gradient(&colors, 0.0), Color32::BLACK);
        assert_eq!(lerp_gradient(&colors, 1.0), Color32::WHITE);
    }
}
