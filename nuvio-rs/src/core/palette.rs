//! Theme palettes, ported from `ThemeColors.kt`, `AppTheme.kt` and
//! `CustomThemeColors.kt`.

use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppTheme {
    Custom,
    Gold,
    Jade,
    RoseGold,
    ArcticBlue,
    Graphite,
    Crimson,
    Ocean,
    Violet,
    Emerald,
    Amber,
    Rose,
    #[default]
    White,
}

impl AppTheme {
    pub const ALL: [AppTheme; 13] = [
        AppTheme::Custom,
        AppTheme::Gold,
        AppTheme::Jade,
        AppTheme::RoseGold,
        AppTheme::ArcticBlue,
        AppTheme::Graphite,
        AppTheme::Crimson,
        AppTheme::Ocean,
        AppTheme::Violet,
        AppTheme::Emerald,
        AppTheme::Amber,
        AppTheme::Rose,
        AppTheme::White,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppTheme::Custom => "Custom",
            AppTheme::Gold => "Gold",
            AppTheme::Jade => "Jade",
            AppTheme::RoseGold => "Rose Gold",
            AppTheme::ArcticBlue => "Arctic Blue",
            AppTheme::Graphite => "Graphite",
            AppTheme::Crimson => "Crimson",
            AppTheme::Ocean => "Ocean",
            AppTheme::Violet => "Violet",
            AppTheme::Emerald => "Emerald",
            AppTheme::Amber => "Amber",
            AppTheme::Rose => "Rose",
            AppTheme::White => "White",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            AppTheme::Custom => "custom",
            AppTheme::Gold => "gold",
            AppTheme::Jade => "jade",
            AppTheme::RoseGold => "rose_gold",
            AppTheme::ArcticBlue => "arctic_blue",
            AppTheme::Graphite => "graphite",
            AppTheme::Crimson => "crimson",
            AppTheme::Ocean => "ocean",
            AppTheme::Violet => "violet",
            AppTheme::Emerald => "emerald",
            AppTheme::Amber => "amber",
            AppTheme::Rose => "rose",
            AppTheme::White => "white",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "custom" => AppTheme::Custom,
            "gold" => AppTheme::Gold,
            "jade" => AppTheme::Jade,
            "rose_gold" => AppTheme::RoseGold,
            "arctic_blue" => AppTheme::ArcticBlue,
            "graphite" => AppTheme::Graphite,
            "crimson" => AppTheme::Crimson,
            "ocean" => AppTheme::Ocean,
            "violet" => AppTheme::Violet,
            "emerald" => AppTheme::Emerald,
            "amber" => AppTheme::Amber,
            "rose" => AppTheme::Rose,
            _ => AppTheme::White,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemePalette {
    pub secondary: Color32,
    pub secondary_variant: Color32,
    pub accent_gradient: Vec<Color32>,
    pub native_accent_hex: String,
    pub on_secondary: Color32,
    pub on_secondary_variant: Color32,
    pub focus_ring: Color32,
    pub focus_background: Color32,
    pub background: Color32,
    pub background_elevated: Color32,
    pub background_card: Color32,
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

pub struct ThemeColors;

impl ThemeColors {
    pub fn gold() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xE8A91C),
            secondary_variant: rgb(0x9A6200),
            accent_gradient: vec![
                rgb(0x8A5700),
                rgb(0xE8A91C),
                rgb(0xFFF1A8),
                rgb(0xFFD45C),
                rgb(0x9A6200),
            ],
            native_accent_hex: "#FFD45C".into(),
            on_secondary: rgb(0x111111),
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xFFD45C),
            focus_background: rgb(0x3D2D1A),
            background: rgb(0x0F0E0B),
            background_elevated: rgb(0x1D1A14),
            background_card: rgb(0x262116),
        }
    }

    pub fn jade() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0x22D37C),
            secondary_variant: rgb(0x0BBF9A),
            accent_gradient: vec![rgb(0x7BF08D), rgb(0x22D37C), rgb(0x0BBF9A)],
            native_accent_hex: "#7BF08D".into(),
            on_secondary: rgb(0x111111),
            on_secondary_variant: rgb(0x111111),
            focus_ring: rgb(0x7BF08D),
            focus_background: rgb(0x153A2C),
            background: rgb(0x0B0F0D),
            background_elevated: rgb(0x141D18),
            background_card: rgb(0x16251D),
        }
    }

    pub fn rose_gold() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xEC70A9),
            secondary_variant: rgb(0xB75AFF),
            accent_gradient: vec![rgb(0xB75AFF), rgb(0xEC70A9), rgb(0xFFB37A)],
            native_accent_hex: "#FFB37A".into(),
            on_secondary: rgb(0x111111),
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xFFB37A),
            focus_background: rgb(0x442037),
            background: rgb(0x100C0F),
            background_elevated: rgb(0x1F161D),
            background_card: rgb(0x281A24),
        }
    }

    pub fn arctic_blue() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0x3185F5),
            secondary_variant: rgb(0x4D55E8),
            accent_gradient: vec![rgb(0x4DE3FF), rgb(0x3185F5), rgb(0x4D55E8)],
            native_accent_hex: "#4DE3FF".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0x4DE3FF),
            focus_background: rgb(0x172844),
            background: rgb(0x0B0E14),
            background_elevated: rgb(0x141A24),
            background_card: rgb(0x161E2A),
        }
    }

    pub fn graphite() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xAAB2BE),
            secondary_variant: rgb(0x687381),
            accent_gradient: vec![rgb(0xF3F5F7), rgb(0xAAB2BE), rgb(0x687381)],
            native_accent_hex: "#F3F5F7".into(),
            on_secondary: rgb(0x111111),
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xF3F5F7),
            focus_background: rgb(0x30343A),
            background: rgb(0x0C0D0F),
            background_elevated: rgb(0x17191D),
            background_card: rgb(0x20242A),
        }
    }

    pub fn crimson() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xE53935),
            secondary_variant: rgb(0xC62828),
            accent_gradient: vec![rgb(0xE53935)],
            native_accent_hex: "#E53935".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xFF5252),
            focus_background: rgb(0x3D1A1A),
            background: rgb(0x0D0D0D),
            background_elevated: rgb(0x1A1A1A),
            background_card: rgb(0x241A1A),
        }
    }

    pub fn ocean() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0x1E88E5),
            secondary_variant: rgb(0x1565C0),
            accent_gradient: vec![rgb(0x1E88E5)],
            native_accent_hex: "#1E88E5".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0x42A5F5),
            focus_background: rgb(0x1A2D3D),
            background: rgb(0x0D0D0F),
            background_elevated: rgb(0x1A1A1E),
            background_card: rgb(0x1A1F24),
        }
    }

    pub fn violet() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0x8E24AA),
            secondary_variant: rgb(0x6A1B9A),
            accent_gradient: vec![rgb(0x8E24AA)],
            native_accent_hex: "#8E24AA".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xAB47BC),
            focus_background: rgb(0x2D1A3D),
            background: rgb(0x0D0D0F),
            background_elevated: rgb(0x1A1A1E),
            background_card: rgb(0x1F1A24),
        }
    }

    pub fn emerald() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0x43A047),
            secondary_variant: rgb(0x2E7D32),
            accent_gradient: vec![rgb(0x43A047)],
            native_accent_hex: "#43A047".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0x66BB6A),
            focus_background: rgb(0x1A3D1E),
            background: rgb(0x0D0D0D),
            background_elevated: rgb(0x1A1A1A),
            background_card: rgb(0x1A241A),
        }
    }

    pub fn amber() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xFB8C00),
            secondary_variant: rgb(0xEF6C00),
            accent_gradient: vec![rgb(0xFB8C00)],
            native_accent_hex: "#FB8C00".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xFFA726),
            focus_background: rgb(0x3D2D1A),
            background: rgb(0x0F0D0D),
            background_elevated: rgb(0x1E1A1A),
            background_card: rgb(0x24201A),
        }
    }

    pub fn rose() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xD81B60),
            secondary_variant: rgb(0xC2185B),
            accent_gradient: vec![rgb(0xD81B60)],
            native_accent_hex: "#D81B60".into(),
            on_secondary: Color32::WHITE,
            on_secondary_variant: Color32::WHITE,
            focus_ring: rgb(0xEC407A),
            focus_background: rgb(0x3D1A2D),
            background: rgb(0x0D0D0D),
            background_elevated: rgb(0x1A1A1A),
            background_card: rgb(0x241A1F),
        }
    }

    pub fn white() -> ThemePalette {
        ThemePalette {
            secondary: rgb(0xF5F5F5),
            secondary_variant: rgb(0xE0E0E0),
            accent_gradient: vec![rgb(0xF5F5F5)],
            native_accent_hex: "#F5F5F5".into(),
            on_secondary: rgb(0x111111),
            on_secondary_variant: rgb(0x111111),
            focus_ring: Color32::WHITE,
            focus_background: rgb(0x303030),
            background: rgb(0x0D0D0D),
            background_elevated: rgb(0x1A1A1A),
            background_card: rgb(0x222222),
        }
    }

    pub fn palette(theme: AppTheme, custom: &CustomThemeColors) -> ThemePalette {
        match theme {
            AppTheme::Custom => custom.to_palette(),
            AppTheme::Gold => Self::gold(),
            AppTheme::Jade => Self::jade(),
            AppTheme::RoseGold => Self::rose_gold(),
            AppTheme::ArcticBlue => Self::arctic_blue(),
            AppTheme::Graphite => Self::graphite(),
            AppTheme::Crimson => Self::crimson(),
            AppTheme::Ocean => Self::ocean(),
            AppTheme::Violet => Self::violet(),
            AppTheme::Emerald => Self::emerald(),
            AppTheme::Amber => Self::amber(),
            AppTheme::Rose => Self::rose(),
            AppTheme::White => Self::white(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomThemeColors {
    pub accent: u32,
    pub accent_variant: u32,
    pub background: u32,
}

impl Default for CustomThemeColors {
    fn default() -> Self {
        Self {
            accent: 0xB75AFF,
            accent_variant: 0xEC70A9,
            background: 0x0D0D0D,
        }
    }
}

impl CustomThemeColors {
    fn shade(hex: u32, factor: f32) -> Color32 {
        let r = ((hex >> 16) & 0xFF) as f32;
        let g = ((hex >> 8) & 0xFF) as f32;
        let b = (hex & 0xFF) as f32;
        Color32::from_rgb(
            (r * factor).clamp(0.0, 255.0) as u8,
            (g * factor).clamp(0.0, 255.0) as u8,
            (b * factor).clamp(0.0, 255.0) as u8,
        )
    }

    pub fn to_palette(&self) -> ThemePalette {
        let accent = Self::shade(self.accent, 1.0);
        ThemePalette {
            secondary: accent,
            secondary_variant: Self::shade(self.accent_variant, 1.0),
            accent_gradient: vec![accent, Self::shade(self.accent_variant, 1.0)],
            native_accent_hex: format!("#{:06X}", self.accent),
            on_secondary: if luminance(accent) > 0.5 {
                rgb(0x111111)
            } else {
                Color32::WHITE
            },
            on_secondary_variant: Color32::WHITE,
            focus_ring: accent,
            focus_background: Self::shade(self.accent, 0.25),
            background: Self::shade(self.background, 1.0),
            background_elevated: Self::shade(self.background, 1.6),
            background_card: Self::shade(self.background, 2.1),
        }
    }
}

/// Rec. 709 relative luminance used for on-colour decisions.
pub fn luminance(color: Color32) -> f32 {
    let f = |v: u8| {
        let c = v as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(color.r()) + 0.7152 * f(color.g()) + 0.0722 * f(color.b())
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedTheme {
    pub palette: ThemePalette,
    pub amoled: bool,
}

impl ResolvedTheme {
    pub fn new(theme: AppTheme, custom: &CustomThemeColors, amoled: bool) -> Self {
        Self {
            palette: ThemeColors::palette(theme, custom),
            amoled,
        }
    }

    pub fn background(&self) -> Color32 {
        if self.amoled {
            Color32::BLACK
        } else {
            self.palette.background
        }
    }

    pub fn surface(&self) -> Color32 {
        self.palette.background_elevated
    }

    pub fn surface_card(&self) -> Color32 {
        self.palette.background_card
    }

    pub fn palette(&self) -> &ThemePalette {
        &self.palette
    }

    pub fn accent(&self) -> Color32 {
        self.palette.secondary
    }

    pub fn accent_strong(&self) -> Color32 {
        self.palette.secondary_variant
    }

    pub fn text_primary(&self) -> Color32 {
        rgb(0xF5F7F8)
    }

    pub fn text_secondary(&self) -> Color32 {
        rgb(0xB8BEC5)
    }

    pub fn text_muted(&self) -> Color32 {
        rgb(0x969CA3)
    }

    pub fn border_default(&self) -> Color32 {
        rgb(0x252A2A)
    }

    pub fn border_strong(&self) -> Color32 {
        rgb(0x3A4040)
    }

    pub fn success(&self) -> Color32 {
        rgb(0x66BB6A)
    }

    pub fn warning(&self) -> Color32 {
        rgb(0xFFC857)
    }

    pub fn danger(&self) -> Color32 {
        rgb(0xE36A8A)
    }

    pub fn info(&self) -> Color32 {
        rgb(0x42A5F5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_resolves() {
        for theme in AppTheme::ALL {
            let palette = ThemeColors::palette(theme, &CustomThemeColors::default());
            assert!(!palette.accent_gradient.is_empty());
        }
    }

    #[test]
    fn theme_keys_round_trip() {
        for theme in AppTheme::ALL {
            assert_eq!(AppTheme::from_key(theme.key()), theme);
        }
    }

    #[test]
    fn luminance_extremes() {
        assert!(luminance(Color32::WHITE) > 0.9);
        assert!(luminance(Color32::BLACK) < 0.01);
    }
}
