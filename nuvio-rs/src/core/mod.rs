//! Core building blocks: design tokens, theme palettes and motion physics.

pub mod motion;
pub mod palette;
pub mod tokens;

pub use motion::{JellyFrame, JellyMotion, Spring};
pub use palette::{AppTheme, CustomThemeColors, ResolvedTheme, ThemeColors, ThemePalette};
pub use tokens::desktop_ui_scale_for_window;
