//! Design tokens ported from the Compose implementation
//! (`composeApp/src/commonMain/kotlin/com/nuvio/app/core/ui/Tokens.kt`).

/// Cubic bezier easing curve, mirroring `CubicBezierEasing`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezier {
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// Evaluate y for a given x in 0..=1 using Newton iterations with a
    /// bisection fallback.
    pub fn eval(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        let cx = 3.0 * self.x1;
        let bx = 3.0 * (self.x2 - self.x1) - cx;
        let ax = 1.0 - cx - bx;
        let cy = 3.0 * self.y1;
        let by = 3.0 * (self.y2 - self.y1) - cy;
        let ay = 1.0 - cy - by;

        let sample_x = |t: f32| ((ax * t + bx) * t + cx) * t;
        let sample_y = |t: f32| ((ay * t + by) * t + cy) * t;
        let sample_dx = |t: f32| (3.0 * ax * t + 2.0 * bx) * t + cx;

        let mut t = x;
        for _ in 0..8 {
            let dx = sample_x(t) - x;
            if dx.abs() < 1e-5 {
                return sample_y(t);
            }
            let d = sample_dx(t);
            if d.abs() < 1e-6 {
                break;
            }
            t -= dx / d;
        }

        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        t = x;
        for _ in 0..24 {
            let sx = sample_x(t);
            if (sx - x).abs() < 1e-5 {
                break;
            }
            if sx < x {
                lo = t;
            } else {
                hi = t;
            }
            t = 0.5 * (lo + hi);
        }
        sample_y(t)
    }
}

pub mod space {
    pub const NONE: f32 = 0.0;
    pub const HAIRLINE: f32 = 0.5;
    pub const S1: f32 = 1.0;
    pub const S2: f32 = 2.0;
    pub const S4: f32 = 4.0;
    pub const S6: f32 = 6.0;
    pub const S8: f32 = 8.0;
    pub const S10: f32 = 10.0;
    pub const S12: f32 = 12.0;
    pub const S14: f32 = 14.0;
    pub const S16: f32 = 16.0;
    pub const S18: f32 = 18.0;
    pub const S20: f32 = 20.0;
    pub const S24: f32 = 24.0;
    pub const S28: f32 = 28.0;
    pub const S32: f32 = 32.0;
    pub const S36: f32 = 36.0;
    pub const S40: f32 = 40.0;
    pub const S48: f32 = 48.0;
    pub const S56: f32 = 56.0;
    pub const S64: f32 = 64.0;
    pub const S72: f32 = 72.0;
    pub const S80: f32 = 80.0;
    pub const S96: f32 = 96.0;
}

pub mod radius {
    use super::space;
    pub const XS: f32 = space::S4;
    pub const SM: f32 = space::S6;
    pub const MD: f32 = space::S8;
    pub const LG: f32 = space::S12;
    pub const XL: f32 = space::S16;
    pub const XXL: f32 = space::S24;
    pub const FULL: f32 = 999.0;
    pub const CARD: f32 = XXL;
    pub const POSTER: f32 = LG;
    pub const BUTTON: f32 = XL;
    pub const SHEET: f32 = XXL;
    pub const DIALOG: f32 = space::S28;
}

pub mod border {
    use super::space;
    pub const HAIRLINE: f32 = space::HAIRLINE;
    pub const THIN: f32 = space::S1;
    pub const MEDIUM: f32 = space::S2;
}

pub mod opacity {
    pub const DISABLED: f32 = 0.38;
    pub const SECONDARY: f32 = 0.70;
    pub const MUTED: f32 = 0.60;
    pub const SELECTED: f32 = 0.15;
    pub const HOVER: f32 = 0.08;
    pub const PRESSED: f32 = 0.12;
    pub const SUBTLE: f32 = 0.06;
    pub const MEDIUM: f32 = 0.52;
    pub const STRONG: f32 = 0.75;
    pub const OVERLAY_LIGHT: f32 = 0.35;
    pub const OVERLAY_MEDIUM: f32 = 0.56;
    pub const OVERLAY_HEAVY: f32 = 0.82;
}

pub mod motion {
    use super::CubicBezier;
    pub const FAST_MS: u32 = 150;
    pub const NORMAL_MS: u32 = 220;
    pub const SHEET_ENTER_MS: u32 = 300;
    pub const SHEET_EXIT_MS: u32 = 250;
    pub const SLOW_MS: u32 = 400;
    pub const CINEMATIC_MS: u32 = 700;
    pub const STANDARD: CubicBezier = CubicBezier::new(0.2, 0.0, 0.0, 1.0);
    pub const DECELERATE: CubicBezier = CubicBezier::new(0.0, 0.0, 0.0, 1.0);
    pub const ACCELERATE: CubicBezier = CubicBezier::new(0.3, 0.0, 1.0, 1.0);
}

pub mod icon {
    use super::space;
    pub const XS: f32 = space::S12;
    pub const SM: f32 = space::S16;
    pub const MD: f32 = space::S20;
    pub const LG: f32 = space::S24;
    pub const XL: f32 = space::S32;
    pub const XXL: f32 = space::S40;
}

pub mod type_size {
    pub const LABEL_XS: f32 = 11.0;
    pub const LABEL_SM: f32 = 12.0;
    pub const BODY_SM: f32 = 13.0;
    pub const BODY_MD: f32 = 14.0;
    pub const BODY_APP: f32 = 15.0;
    pub const BODY_LG: f32 = 16.0;
    pub const TITLE_SM: f32 = 18.0;
    pub const TITLE_MD: f32 = 22.0;
    pub const TITLE_LG: f32 = 28.0;
    pub const HEADLINE: f32 = 26.0;
    pub const DISPLAY_SM: f32 = 32.0;
    pub const PAGE_DISPLAY: f32 = 38.0;
    pub const DISPLAY_MD: f32 = 48.0;
}

pub const DESKTOP_FONT_SCALE: f32 = 1.08;
pub const DESKTOP_BASE_WIDTH_DP: f32 = 1280.0;
pub const DESKTOP_BASE_HEIGHT_DP: f32 = 820.0;
pub const DESKTOP_MIN_UI_SCALE: f32 = 1.0;
pub const DESKTOP_MAX_UI_SCALE: f32 = 1.18;

/// Port of `desktopUiScaleForWindow`.
pub fn desktop_ui_scale_for_window(width_dp: f32, height_dp: f32) -> f32 {
    if width_dp <= 0.0 || height_dp <= 0.0 {
        return DESKTOP_MIN_UI_SCALE;
    }
    let raw = (width_dp / DESKTOP_BASE_WIDTH_DP).min(height_dp / DESKTOP_BASE_HEIGHT_DP);
    raw.clamp(DESKTOP_MIN_UI_SCALE, DESKTOP_MAX_UI_SCALE)
}

pub mod breakpoint {
    pub const TABLET: f32 = 600.0;
    pub const DESKTOP: f32 = 1024.0;
    pub const PLAYER_WIDE: f32 = 1280.0;
}

pub mod desktop_nav {
    pub const SIDEBAR_COLLAPSED_WIDTH: f32 = 76.0;
    pub const SIDEBAR_EXPANDED_WIDTH: f32 = 240.0;
    pub const NAV_LABEL_EXPANSION: f32 = 64.0;
    pub const TITLE_BAR_HEIGHT: f32 = 36.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_scale_clamps() {
        assert_eq!(desktop_ui_scale_for_window(0.0, 0.0), 1.0);
        assert!((desktop_ui_scale_for_window(1280.0, 820.0) - 1.0).abs() < 1e-6);
        assert!((desktop_ui_scale_for_window(2560.0, 1440.0) - 1.18).abs() < 1e-6);
    }

    #[test]
    fn easing_identity_endpoints() {
        assert!(motion::STANDARD.eval(0.0).abs() < 1e-3);
        assert!((motion::STANDARD.eval(1.0) - 1.0).abs() < 1e-3);
    }
}
