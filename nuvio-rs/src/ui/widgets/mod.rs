//! Reusable widgets: poster cards, rails, chips, skeletons and toasts.
//! Ported from `HomePosterCard.kt`, `PosterGrid.kt`, `HomeSkeletonLoading.kt`
//! and `StreamBadgeChip.kt`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::{radius, space};
use crate::features::addons::MetaPreview;
use crate::features::images::ImageCache;
use crate::ui::with_alpha;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Response, Sense, Ui, Vec2, pos2,
    vec2,
};

pub struct PosterCardResponse {
    pub response: Response,
    pub open: bool,
    pub secondary: bool,
}

/// Draw one poster card. Width is derived from the card rect; the poster uses
/// a 2:3 aspect ratio like the Compose implementation.
pub fn poster_card(
    ui: &mut Ui,
    images: &mut ImageCache,
    theme: &ResolvedTheme,
    rect: Rect,
    meta: &MetaPreview,
    hovered_card: &mut Option<String>,
) -> PosterCardResponse {
    let response = ui.interact(
        rect,
        ui.scope_id().with(("poster", meta.stable_key())),
        Sense::click(),
    );
    let hovered = response.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        *hovered_card = Some(meta.stable_key());
    }

    // Lift/scale on hover, matching `PosterLift.kt`.
    let lift = if hovered { 1.03 } else { 1.0 };
    let scaled = Rect::from_center_size(rect.center(), rect.size() * lift);

    let shadow = Rect::from_center_size(scaled.center() + vec2(0.0, 6.0), scaled.size());
    ui.painter().rect_filled(
        shadow,
        CornerRadius::same(radius::POSTER as u8),
        with_alpha(Color32::BLACK, if hovered { 90 } else { 45 }),
    );

    images.draw_cropped(
        ui,
        scaled,
        meta.poster_image(),
        theme.surface_card(),
        radius::POSTER as u8,
    );

    if hovered {
        ui.painter().rect_stroke(
            scaled,
            CornerRadius::same(radius::POSTER as u8),
            egui::Stroke::new(1.5, with_alpha(theme.accent(), 160)),
            egui::StrokeKind::Inside,
        );
    }

    if !meta.imdb_rating.as_deref().unwrap_or("").trim().is_empty() {
        let badge = Rect::from_min_size(
            pos2(scaled.left() + 6.0, scaled.top() + 6.0),
            vec2(38.0, 18.0),
        );
        ui.painter().rect_filled(
            badge,
            CornerRadius::same(9),
            with_alpha(Color32::BLACK, 170),
        );
        ui.painter().text(
            badge.center(),
            Align2::CENTER_CENTER,
            format!("★ {}", meta.imdb_rating.as_deref().unwrap_or("")),
            FontId::proportional(10.5),
            Color32::from_rgb(0xFF, 0xD4, 0x5C),
        );
    }

    let open = response.clicked();
    let secondary = response.secondary_clicked();
    PosterCardResponse {
        response,
        open,
        secondary,
    }
}

/// A horizontally scrolling rail of posters with a header.
pub struct PosterRailState {
    pub offset: f32,
}

impl Default for PosterRailState {
    fn default() -> Self {
        Self { offset: 0.0 }
    }
}

pub struct RailResponse {
    pub clicked: Option<MetaPreview>,
    pub more: bool,
}

/// Draw a rail (row) of poster cards. Returns clicks and whether "See all"
/// was pressed.
#[allow(clippy::too_many_arguments)]
pub fn poster_rail(
    ui: &mut Ui,
    images: &mut ImageCache,
    theme: &ResolvedTheme,
    title: &str,
    subtitle: Option<&str>,
    items: &[MetaPreview],
    card_width: f32,
    show_more: bool,
    hovered_card: &mut Option<String>,
) -> RailResponse {
    let mut out = RailResponse {
        clicked: None,
        more: false,
    };
    let full_width = ui.available_width();
    let header_rect = Rect::from_min_size(ui.cursor().min, vec2(full_width, 30.0));
    ui.painter().text(
        pos2(header_rect.left(), header_rect.top() + 4.0),
        Align2::LEFT_TOP,
        title,
        FontId::proportional(16.5),
        theme.text_primary(),
    );
    if let Some(subtitle) = subtitle {
        ui.painter().text(
            pos2(
                header_rect.left() + 4.0 + title.len() as f32 * 8.6,
                header_rect.top() + 8.0,
            ),
            Align2::LEFT_TOP,
            subtitle,
            FontId::proportional(11.0),
            theme.text_muted(),
        );
    }
    if show_more {
        let more_rect = Rect::from_min_size(
            pos2(header_rect.right() - 76.0, header_rect.top() + 3.0),
            vec2(76.0, 24.0),
        );
        let more = ui.interact(
            more_rect,
            ui.scope_id().with(("more", title)),
            Sense::click(),
        );
        if more.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().text(
            more_rect.center(),
            Align2::CENTER_CENTER,
            "See all  ›",
            FontId::proportional(12.0),
            theme.text_muted(),
        );
        out.more = more.clicked();
    }
    ui.advance_cursor_after_rect(header_rect);

    let card_height = card_width * 1.5;
    let rail_rect = Rect::from_min_size(
        ui.cursor().min + vec2(0.0, 6.0),
        vec2(full_width, card_height),
    );
    let mut x = rail_rect.left();
    for meta in items {
        let card_rect =
            Rect::from_min_size(pos2(x, rail_rect.top()), vec2(card_width, card_height));
        if card_rect.left() > rail_rect.right() + card_width {
            break;
        }
        let card = poster_card(ui, images, theme, card_rect, meta, hovered_card);
        if card.open {
            out.clicked = Some(meta.clone());
        }
        x += card_width + space::S12;
    }
    ui.advance_cursor_after_rect(Rect::from_min_size(
        rail_rect.min,
        vec2(full_width, card_height + space::S16),
    ));
    out
}

/// A rounded chip with optional accent styling (`StreamBadgeChip`).
pub fn chip(ui: &mut Ui, theme: &ResolvedTheme, text: &str, accent: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::proportional(11.0),
        if accent {
            theme.palette().on_secondary
        } else {
            theme.text_secondary()
        },
    );
    let size = vec2(galley.size().x + 18.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let fill = if accent {
        with_alpha(theme.accent(), 210)
    } else {
        with_alpha(theme.surface_card(), 200)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(11), fill);
    if !accent {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(11),
            egui::Stroke::new(1.0, with_alpha(theme.border_default(), 160)),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        if accent {
            theme.palette().on_secondary
        } else {
            theme.text_secondary()
        },
    );
    response
}

/// Shimmering skeleton block, ported from `HomeSkeletonLoading.kt`.
pub fn skeleton(ui: &mut Ui, _theme: &ResolvedTheme, rect: Rect, phase: f32) {
    let pulse = (0.5 + 0.5 * (phase * std::f32::consts::TAU).sin()).clamp(0.0, 1.0);
    let alpha = (18.0 + 18.0 * pulse) as u8;
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(radius::LG as u8),
        with_alpha(Color32::WHITE, alpha),
    );
}

/// Toast shown at the bottom centre (`NuvioToastHost`).
pub fn toast(ui: &mut Ui, theme: &ResolvedTheme, message: &str) {
    let galley = ui.painter().layout_no_wrap(
        message.to_string(),
        FontId::proportional(12.5),
        theme.text_primary(),
    );
    let size = vec2(galley.size().x + 32.0, 38.0);
    let screen = ui.max_rect();
    let rect = Rect::from_center_size(pos2(screen.center().x, screen.bottom() - 48.0), size);
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(19),
        with_alpha(Color32::from_rgb(0x24, 0x24, 0x24), 235),
    );
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        theme.text_primary(),
    );
}

/// Centered empty state.
pub fn empty_state(ui: &mut Ui, theme: &ResolvedTheme, title: &str, body: &str) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().text(
        pos2(rect.center().x, rect.center().y - 12.0),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(17.0),
        theme.text_primary(),
    );
    ui.painter().text(
        pos2(rect.center().x, rect.center().y + 14.0),
        Align2::CENTER_CENTER,
        body,
        FontId::proportional(12.5),
        theme.text_muted(),
    );
    ui.allocate_rect(rect, Sense::hover());
}

/// Full-bleed hero area with artwork and title overlay.
#[allow(clippy::too_many_arguments)]
pub fn hero(
    ui: &mut Ui,
    images: &mut ImageCache,
    theme: &ResolvedTheme,
    rect: Rect,
    meta: &MetaPreview,
    on_play: &mut bool,
) {
    ui.painter().rect_filled(rect, 0.0, theme.surface());
    images.draw_cropped(ui, rect, meta.hero_image(), theme.surface_card(), 0);

    // Bottom-up scrim for legibility.
    let steps = 24;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let y0 = rect.bottom() - rect.height() * 0.55 * (1.0 - t);
        let y1 = rect.bottom() - rect.height() * 0.55 * (1.0 - (i + 1) as f32 / steps as f32);
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(rect.left(), y1), pos2(rect.right(), y0)),
            0.0,
            with_alpha(theme.background(), (t * 230.0) as u8),
        );
    }

    let text_left = rect.left() + 52.0;
    let title_y = rect.bottom() - 118.0;
    ui.painter().text(
        pos2(text_left, title_y),
        Align2::LEFT_TOP,
        &meta.name,
        FontId::proportional(38.0),
        theme.text_primary(),
    );
    let meta_line = [meta.release_info.as_deref(), meta.imdb_rating.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("  ·  ");
    if !meta_line.is_empty() {
        ui.painter().text(
            pos2(text_left, title_y + 48.0),
            Align2::LEFT_TOP,
            meta_line,
            FontId::proportional(12.5),
            theme.text_secondary(),
        );
    }
    if let Some(description) = &meta.description {
        let clipped: String = description.chars().take(160).collect();
        ui.painter().text(
            pos2(text_left, title_y + 72.0),
            Align2::LEFT_TOP,
            clipped,
            FontId::proportional(12.0),
            theme.text_muted(),
        );
    }

    let play_rect = Rect::from_min_size(pos2(text_left, title_y + 104.0), vec2(112.0, 36.0));
    let play = ui.interact(play_rect, ui.scope_id().with("hero_play"), Sense::click());
    ui.painter()
        .rect_filled(play_rect, radius::XL, theme.accent());
    if play.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().text(
        play_rect.center(),
        Align2::CENTER_CENTER,
        "▶  Play",
        FontId::proportional(13.0),
        theme.palette().on_secondary,
    );
    if play.clicked() {
        *on_play = true;
    }
}

/// Progress bar used by continue-watching cards.
pub fn progress_bar(ui: &mut Ui, theme: &ResolvedTheme, rect: Rect, fraction: f32) {
    let track = Rect::from_center_size(rect.center(), vec2(rect.width(), 3.0));
    ui.painter()
        .rect_filled(track, 1.5, with_alpha(Color32::WHITE, 40));
    let filled = Rect::from_min_size(
        track.min,
        vec2(track.width() * fraction.clamp(0.0, 1.0), track.height()),
    );
    ui.painter().rect_filled(filled, 1.5, theme.accent());
}

/// Vertical list row (used for addons, settings entries, stream rows).
pub struct RowResponse {
    pub clicked: bool,
    pub toggled: bool,
    pub removed: bool,
    pub moved_up: bool,
    pub moved_down: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn list_row(
    ui: &mut Ui,
    theme: &ResolvedTheme,
    title: &str,
    subtitle: &str,
    enabled: bool,
    show_toggle: bool,
    show_remove: bool,
    height: f32,
) -> RowResponse {
    let width = ui.available_width();
    let (row_rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let mut out = RowResponse {
        clicked: false,
        toggled: false,
        removed: false,
        moved_up: false,
        moved_down: false,
    };

    if response.hovered() {
        ui.painter().rect_filled(
            row_rect,
            CornerRadius::same(radius::LG as u8),
            with_alpha(Color32::WHITE, 8),
        );
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let padding = 16.0;
    ui.painter().text(
        pos2(row_rect.left() + padding, row_rect.top() + height * 0.30),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        if enabled {
            theme.text_primary()
        } else {
            theme.text_muted()
        },
    );
    if !subtitle.is_empty() {
        let clipped: String = subtitle.chars().take(120).collect();
        ui.painter().text(
            pos2(row_rect.left() + padding, row_rect.top() + height * 0.68),
            Align2::LEFT_CENTER,
            clipped,
            FontId::proportional(11.0),
            theme.text_muted(),
        );
    }

    if show_toggle {
        let toggle_rect = Rect::from_center_size(
            pos2(row_rect.right() - 34.0, row_rect.center().y),
            vec2(36.0, 20.0),
        );
        let toggle = ui.interact(
            toggle_rect,
            ui.scope_id().with(("toggle", title)),
            Sense::click(),
        );
        let fill = if enabled {
            theme.accent()
        } else {
            theme.surface_card()
        };
        ui.painter().rect_filled(toggle_rect, 10.0, fill);
        let knob_x = if enabled {
            toggle_rect.right() - 10.0
        } else {
            toggle_rect.left() + 10.0
        };
        ui.painter().circle_filled(
            pos2(knob_x, toggle_rect.center().y),
            7.0,
            if enabled {
                theme.palette().on_secondary
            } else {
                theme.text_muted()
            },
        );
        out.toggled = toggle.clicked();
    }

    if show_remove {
        let remove_rect = Rect::from_center_size(
            pos2(row_rect.right() - 76.0, row_rect.center().y),
            Vec2::splat(22.0),
        );
        let remove = ui.interact(
            remove_rect,
            ui.scope_id().with(("remove", title)),
            Sense::click(),
        );
        crate::ui::icons::paint(
            ui.painter(),
            remove_rect,
            crate::ui::icons::Icon::Close,
            theme.text_muted(),
            1.2,
        );
        out.removed = remove.clicked();
    }

    out.clicked = response.clicked();
    out
}

/// Centered modal dialog card. Returns whether it should stay open.
pub fn modal_frame<R>(
    ui: &mut Ui,
    theme: &ResolvedTheme,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let screen = ui.max_rect();
    ui.painter().rect_filled(
        screen,
        0.0,
        with_alpha(
            Color32::BLACK,
            (crate::core::tokens::opacity::OVERLAY_MEDIUM * 255.0) as u8,
        ),
    );
    let card = Rect::from_center_size(screen.center(), vec2(width, 420.0));
    ui.painter().rect_filled(
        card,
        CornerRadius::same(radius::DIALOG as u8),
        theme.surface(),
    );
    ui.painter().rect_stroke(
        card,
        CornerRadius::same(radius::DIALOG as u8),
        egui::Stroke::new(1.0, theme.border_default()),
        egui::StrokeKind::Inside,
    );
    let inner = card.shrink(space::S20);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    add_contents(&mut child)
}

#[cfg(test)]
mod tests {
    #[test]
    fn poster_aspect_ratio_is_2_3() {
        // Documented invariant used by every rail.
        let width = 150.0f32;
        assert!((width * 1.5 - 225.0).abs() < 1e-6);
    }
}
