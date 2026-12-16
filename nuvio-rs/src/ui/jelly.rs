//! Pixel-faithful port of `JellyNavigationBar` / `JellyTabs` / `JellyDrawing`
//! into an egui widget.
//!
//! The motion controller is the shared [`crate::core::motion::JellyMotion`],
//! so the feel is identical to Compose: the pill springs between items,
//! stretches while dragging, and the whole track squashes vertically.

use crate::core::motion::JellyMotion;
use crate::core::palette::ResolvedTheme;
use crate::ui::icons::{Icon, paint};
use crate::ui::with_alpha;
use eframe::egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Painter, Rect, Sense, Stroke, Ui, Vec2,
    pos2, vec2,
};

/// One tab in the jelly bar.
pub struct JellyItem {
    pub label: String,
    pub icon: Icon,
}

/// Persistent state for a jelly bar instance.
pub struct JellyNavBar {
    motion: JellyMotion,
    pub selected: usize,
    label_fraction: f32,
}

/// Result of interacting with the bar in one frame.
#[derive(Default)]
pub struct JellyResponse {
    pub clicked: Option<usize>,
    pub hovered: bool,
}

/// Geometry constants ported from `JellyDrawing.kt`.
const PILL_INSET: f32 = 4.0;
const LABEL_EXPANSION: f32 = 64.0;

impl JellyNavBar {
    pub fn new(selected: usize, count: usize) -> Self {
        Self {
            motion: JellyMotion::new(selected, count.max(1)),
            selected,
            label_fraction: 0.0,
        }
    }

    pub fn set_selected(&mut self, index: usize) {
        if self.selected != index {
            self.selected = index;
            self.motion.select(index);
        }
    }

    /// Total preferred width including label space for expanded style.
    /// Mirrors `trackWidth` in `DesktopNavigationBar.kt`.
    pub fn preferred_width(item_count: usize, icon_size: f32, label_fraction: f32) -> f32 {
        (icon_size + 20.0 + LABEL_EXPANSION * label_fraction) * item_count as f32 + 8.0
    }

    /// Draw the bar inside `rect`. Returns click/hover info and requests a
    /// repaint while the springs are still moving.
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        items: &[JellyItem],
        theme: &ResolvedTheme,
        glow_enabled: bool,
        horizontal_labels: bool,
    ) -> JellyResponse {
        let mut out = JellyResponse::default();
        if items.is_empty() {
            return out;
        }
        let ctx = ui.ctx().clone();
        let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.064);
        if self.selected >= items.len() {
            self.selected = items.len() - 1;
        }

        self.motion.resize(rect.width(), rect.height(), items.len());

        // Hit-testing first, so clicks are applied before advancing.
        let response = ui.interact(
            rect,
            ui.scope_id().with("jelly_bar"),
            Sense::click_and_drag(),
        );
        if response.hovered() || response.dragged() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
            out.hovered = true;
        }
        if let Some(pos) = response.interact_pointer_pos() {
            let local = pos - rect.min;
            if response.drag_started() {
                self.motion.begin(local.x, local.y);
            } else if response.dragged() {
                self.motion.drag(local.x, local.y);
            }
            if response.drag_stopped() {
                let index = self.motion.finish();
                if index != self.selected {
                    self.selected = index;
                    out.clicked = Some(index);
                }
            } else if response.clicked() && !response.dragged() {
                if let Some(index) = self.index_at(local.x, rect.width(), items.len()) {
                    if index != self.selected {
                        self.selected = index;
                        self.motion.select(index);
                        out.clicked = Some(index);
                    }
                }
            }
        }

        self.motion.advance(dt);
        if self.motion.running {
            ctx.request_repaint();
        }

        // Animated label width: 0 for icons-only, 1 for full labels.
        let target_fraction = if horizontal_labels { 1.0 } else { 0.0 };
        self.label_fraction =
            crate::core::motion::smooth_toward(self.label_fraction, target_fraction, dt, 0.07);
        if (self.label_fraction - target_fraction).abs() > 0.001 {
            ctx.request_repaint();
        }

        self.paint(ui.painter(), rect, items, theme, glow_enabled);

        // Cursor feedback per tab.
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
            if rect.contains(pos) {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
        }

        out
    }

    fn index_at(&self, x: f32, width: f32, count: usize) -> Option<usize> {
        let tab_width = (width - 2.0 * PILL_INSET) / count.max(1) as f32;
        if tab_width <= 0.0 {
            return None;
        }
        let idx = ((x - PILL_INSET) / tab_width).floor();
        if idx < 0.0 || idx >= count as f32 {
            None
        } else {
            Some(idx as usize)
        }
    }

    fn paint(
        &self,
        painter: &Painter,
        rect: Rect,
        items: &[JellyItem],
        theme: &ResolvedTheme,
        glow_enabled: bool,
    ) {
        let frame = &self.motion.frame;
        let count = items.len();
        let tab_width = (rect.width() - 2.0 * PILL_INSET) / count as f32;
        let center_y = rect.center().y;

        // Track: squashed vertically while dragging (`trackScale`/`trackScaleX`).
        let track_scale = frame.track_scale;
        let track_scale_x = frame.track_scale_x;
        let origin = pos2(
            rect.left() + frame.origin_x.clamp(0.0, rect.width()),
            center_y,
        );
        let track_rect = Rect::from_center_size(
            origin + vec2(0.0, frame.track_offset_y * track_scale),
            vec2(rect.width() * track_scale_x, rect.height() * track_scale),
        );

        painter.rect_filled(
            track_rect,
            rect.height() * 0.5,
            with_alpha(Color32::from_rgb(0x0F, 0x0F, 0x11), 51),
        );

        // Pill geometry, mirroring `jellyPillPath`.
        let item_height = rect.height() - 2.0 * PILL_INSET;
        let center_x = rect.left() + PILL_INSET + (frame.position + 0.5) * tab_width;
        let half_width = tab_width * frame.pill_scale_x * 0.5;
        let half_height = item_height * frame.pill_scale_y * 0.5;
        let pill_radius = tab_width.min(item_height) * 0.5;
        let pill_rect = Rect::from_center_size(
            pos2(center_x, center_y),
            vec2(half_width * 2.0, half_height * 2.0),
        );

        // Accent glow (only while interacting), ported from `drawJellyGlow`.
        if glow_enabled && frame.glow_opacity > 0.001 {
            let accent = theme.accent();
            let steps = 8;
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let alpha = 0.15 * frame.glow_opacity * (1.0 - t);
                let radius = pill_radius + t * 24.0;
                painter.circle_filled(
                    pos2(
                        rect.left() + frame.origin_x.clamp(0.0, rect.width()),
                        rect.top() + frame.glow_y.clamp(0.0, rect.height()),
                    ),
                    radius,
                    with_alpha(accent, (alpha * 255.0) as u8),
                );
            }
        }

        painter.rect_filled(
            pill_rect,
            CornerRadius::same((pill_radius * frame.pill_scale_x) as u8),
            with_alpha(
                theme.accent(),
                (crate::core::tokens::opacity::SELECTED * 255.0) as u8,
            ),
        );

        // Items.
        let label_fraction = self.label_fraction;
        for (index, item) in items.iter().enumerate() {
            let tab_center_x = rect.left() + PILL_INSET + (index as f32 + 0.5) * tab_width;
            let selected = index == self.selected;
            let distance = (frame.position - index as f32).abs().min(1.0);
            let active_scale = if selected { frame.content_scale } else { 1.0 };

            let icon_size = (rect.height() * 0.34).clamp(12.0, 22.0) * active_scale;
            let label_width = tab_width.clamp(0.0, 64.0) * label_fraction;

            let content_center = pos2(tab_center_x - label_width * 0.5, center_y);
            let icon_rect = Rect::from_center_size(content_center, Vec2::splat(icon_size));
            let color = if selected {
                theme.palette().on_secondary
            } else {
                let base = theme.text_muted();
                Color32::from_rgba_premultiplied(
                    (base.r() as f32 * (1.0 - distance * 0.15)) as u8,
                    (base.g() as f32 * (1.0 - distance * 0.15)) as u8,
                    (base.b() as f32 * (1.0 - distance * 0.15)) as u8,
                    255,
                )
            };
            paint(
                painter,
                icon_rect,
                item.icon,
                color,
                (icon_size * 0.09).max(1.4),
            );

            if label_fraction > 0.02 {
                let alpha = (label_fraction * 255.0) as u8;
                let text_color = Color32::from_rgba_premultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    ((color.a() as f32) * label_fraction) as u8,
                );
                let _ = alpha;
                painter.text(
                    pos2(tab_center_x + label_width * 0.28, center_y),
                    Align2::LEFT_CENTER,
                    &item.label,
                    FontId::proportional((rect.height() * 0.30).clamp(10.0, 14.0)),
                    text_color,
                );
            }
        }
        let _ = Stroke::NONE;
    }
}

/// Convenience: icon-only compact bar used in the top bar style.
pub fn compact_bar_height() -> f32 {
    48.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_width_grows_with_labels() {
        let collapsed = JellyNavBar::preferred_width(4, 28.0, 0.0);
        let expanded = JellyNavBar::preferred_width(4, 28.0, 1.0);
        assert!(expanded > collapsed);
        assert!((collapsed - (48.0 * 4.0 + 8.0)).abs() < 0.01);
    }
}
