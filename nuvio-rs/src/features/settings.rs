//! User settings, ported from `features/settings`.
//!
//! Persistence (JSON on disk) lives in [`crate::features::persist`]; this
//! module only defines the data and its defaults, matching the Kotlin storage
//! classes.

use crate::core::palette::{AppTheme, CustomThemeColors};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DesktopNavigationLayout {
    #[default]
    Sidebar,
    TopBar,
}

impl DesktopNavigationLayout {
    pub const ALL: [Self; 2] = [Self::Sidebar, Self::TopBar];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sidebar => "Sidebar",
            Self::TopBar => "Top bar",
        }
    }

    pub fn from_name(name: &str) -> Self {
        if name.eq_ignore_ascii_case("topbar") || name.eq_ignore_ascii_case("top_bar") {
            Self::TopBar
        } else {
            Self::Sidebar
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NavBarStyle {
    #[default]
    Adaptive,
    Expanded,
    Compact,
    Classic,
}

impl NavBarStyle {
    pub const ALL: [Self; 4] = [Self::Adaptive, Self::Expanded, Self::Compact, Self::Classic];

    pub fn key(self) -> &'static str {
        match self {
            Self::Adaptive => "adaptive",
            Self::Expanded => "expanded",
            Self::Compact => "compact",
            Self::Classic => "classic",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Adaptive => "Adaptive",
            Self::Expanded => "Expanded",
            Self::Compact => "Compact",
            Self::Classic => "Classic",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.to_ascii_lowercase().as_str() {
            "expanded" => Self::Expanded,
            "compact" => Self::Compact,
            "classic" => Self::Classic,
            _ => Self::Adaptive,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PosterSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl PosterSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// Card width in logical pixels.
    pub fn card_width(self) -> f32 {
        match self {
            Self::Small => 120.0,
            Self::Medium => 150.0,
            Self::Large => 186.0,
        }
    }
}

/// All user-tunable preferences. Defaults mirror the Kotlin repositories.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSettings {
    pub theme: AppTheme,
    pub custom_colors: CustomThemeColors,
    pub amoled: bool,
    pub nav_bar_style: NavBarStyle,
    pub desktop_navigation_layout: DesktopNavigationLayout,
    pub nav_bar_glow: bool,
    pub poster_size: PosterSize,
    pub hero_enabled: bool,
    pub continue_watching_enabled: bool,
    pub show_poster_titles: bool,
    pub player_volume: f32,
    pub player_muted: bool,
    pub autoplay_next_episode: bool,
    pub preferred_language: String,
    pub preferred_subtitle_language: String,
    pub discord_presence: bool,
    pub hardware_decoding: bool,
    pub start_fullscreen: bool,
    /// Locale code such as `en`, `de` or `pt-BR`.
    pub app_language: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            theme: AppTheme::White,
            custom_colors: CustomThemeColors::default(),
            amoled: false,
            nav_bar_style: NavBarStyle::Adaptive,
            desktop_navigation_layout: DesktopNavigationLayout::Sidebar,
            nav_bar_glow: true,
            poster_size: PosterSize::Medium,
            hero_enabled: true,
            continue_watching_enabled: true,
            show_poster_titles: true,
            player_volume: 100.0,
            player_muted: false,
            autoplay_next_episode: true,
            preferred_language: "en".into(),
            preferred_subtitle_language: "en".into(),
            discord_presence: false,
            hardware_decoding: true,
            start_fullscreen: false,
            app_language: "en".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nav_style_defaults_to_adaptive() {
        assert_eq!(NavBarStyle::from_key("nonsense"), NavBarStyle::Adaptive);
        assert_eq!(NavBarStyle::from_key("EXPANDED"), NavBarStyle::Expanded);
        assert_eq!(NavBarStyle::Adaptive.key(), "adaptive");
    }

    #[test]
    fn settings_round_trip_json() {
        let settings = UserSettings {
            theme: AppTheme::Jade,
            amoled: true,
            ..Default::default()
        };
        let json = serde_json::to_string_pretty(&settings).unwrap();
        let parsed: UserSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, settings);
    }

    #[test]
    fn settings_tolerate_unknown_fields() {
        let json = r#"{"theme":"gold","unknown_future_field":42}"#;
        let parsed: UserSettings = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.theme, AppTheme::Gold);
    }
}
