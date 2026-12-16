//! Home screen: hero banner plus catalog rails. Ported from `HomeScreen.kt`
//! and the `features/home/components` package.

use crate::core::palette::ResolvedTheme;
use crate::features::addons::MetaPreview;
use crate::features::images::ImageCache;
use crate::features::settings::PosterSize;
use crate::ui::widgets::{empty_state, hero, poster_rail, skeleton};
use eframe::egui::{Rect, Sense, Ui, pos2, vec2};

/// One loaded catalog rail.
#[derive(Debug, Clone, Default)]
pub struct HomeSection {
    pub key: String,
    pub title: String,
    pub addon_name: String,
    pub items: Vec<MetaPreview>,
    pub has_more: bool,
}

/// Full home state, owned by the app.
#[derive(Debug, Default)]
pub struct HomeState {
    pub hero: Option<MetaPreview>,
    pub sections: Vec<HomeSection>,
    pub loading: bool,
    pub error: Option<String>,
    pub scrolled_from_top: bool,
}

pub struct HomeAction {
    pub play_hero: bool,
    pub open_meta: Option<MetaPreview>,
    pub see_all: Option<String>,
    /// Resume a specific episode from the Continue Watching row.
    pub resume: Option<(MetaPreview, String)>,
}

#[derive(Default)]
pub struct HomeScreen {
    pub state: HomeState,
}

impl HomeScreen {
    #[allow(clippy::too_many_arguments)]
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        poster_size: PosterSize,
        hero_enabled: bool,
        time: f64,
        continue_watching: &[&crate::features::library::WatchProgressEntry],
    ) -> HomeAction {
        let mut action = HomeAction {
            play_hero: false,
            open_meta: None,
            see_all: None,
            resume: None,
        };
        let screen = ui.max_rect();

        if self.state.loading && self.state.sections.is_empty() {
            let mut y = screen.top();
            for row in 0..4 {
                let rect = Rect::from_min_size(pos2(screen.left(), y), vec2(screen.width(), 260.0));
                skeleton(ui, theme, rect, time as f32 * 0.8 + row as f32 * 0.15);
                y += 276.0;
            }
            ui.allocate_rect(screen, Sense::hover());
            return action;
        }

        if let Some(error) = &self.state.error {
            empty_state(ui, theme, "Could not load Home", error);
            return action;
        }

        if self.state.sections.is_empty() && self.state.hero.is_none() {
            empty_state(
                ui,
                theme,
                "Nothing here yet",
                "Install an addon in Settings → Addons to fill your Home screen.",
            );
            return action;
        }

        let mut hovered_card = None;

        // Continue Watching: resumable entries, newest first.
        if !continue_watching.is_empty() {
            ui.add_space(4.0);
            let header = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 28.0));
            ui.painter().text(
                pos2(header.left(), header.top() + 4.0),
                eframe::egui::Align2::LEFT_TOP,
                "Continue Watching",
                eframe::egui::FontId::proportional(16.5),
                theme.text_primary(),
            );
            ui.advance_cursor_after_rect(header);
            let card_width = poster_size.card_width() * 1.06;
            let card_height = card_width * 1.5;
            let total_width = ui.available_width();
            let rail = Rect::from_min_size(
                ui.cursor().min + vec2(0.0, 6.0),
                vec2(total_width, card_height),
            );
            let mut x = rail.left();
            for entry in continue_watching.iter().take(10) {
                let card_rect =
                    Rect::from_min_size(pos2(x, rail.top()), vec2(card_width, card_height));
                let key = format!("cw_{}", entry.video_id);
                let response = ui.interact(
                    card_rect,
                    ui.scope_id().with(("cw", entry.video_id.as_str())),
                    Sense::click(),
                );
                if response.hovered() {
                    ui.ctx()
                        .set_cursor_icon(eframe::egui::CursorIcon::PointingHand);
                    hovered_card = Some(key);
                }
                images.draw_cropped(
                    ui,
                    card_rect,
                    entry.poster.as_deref().or(entry.background.as_deref()),
                    theme.surface_card(),
                    crate::core::tokens::radius::POSTER as u8,
                );
                // Play glyph overlay.
                let play_bg = Rect::from_center_size(card_rect.center(), vec2(40.0, 40.0));
                ui.painter().circle_filled(
                    play_bg.center(),
                    20.0,
                    crate::ui::with_alpha(eframe::egui::Color32::BLACK, 150),
                );
                crate::ui::icons::paint(
                    ui.painter(),
                    play_bg.shrink(12.0),
                    crate::ui::icons::Icon::Play,
                    theme.text_primary(),
                    1.2,
                );
                // Progress bar at the bottom of the poster.
                let bar = Rect::from_min_size(
                    pos2(card_rect.left(), card_rect.bottom() - 4.0),
                    vec2(card_rect.width(), 4.0),
                );
                ui.painter().rect_filled(
                    bar,
                    0.0,
                    crate::ui::with_alpha(eframe::egui::Color32::WHITE, 30),
                );
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        bar.min,
                        vec2(bar.width() * entry.progress_fraction(), 4.0),
                    ),
                    0.0,
                    theme.accent(),
                );
                let label = match (entry.season, entry.episode) {
                    (Some(s), Some(e)) => format!("S{:02}E{:02}", s, e),
                    _ => String::new(),
                };
                ui.painter().text(
                    pos2(card_rect.left() + 6.0, card_rect.bottom() - 12.0),
                    eframe::egui::Align2::LEFT_BOTTOM,
                    label,
                    eframe::egui::FontId::proportional(10.0),
                    theme.text_primary(),
                );
                if response.clicked() {
                    let meta = MetaPreview {
                        id: entry.parent_meta_id.clone(),
                        r#type: entry.parent_meta_type.clone(),
                        name: entry.title.clone(),
                        poster: entry.poster.clone(),
                        background: entry.background.clone(),
                        ..Default::default()
                    };
                    action.resume = Some((meta, entry.video_id.clone()));
                }
                x += card_width + crate::core::tokens::space::S12;
            }
            ui.advance_cursor_after_rect(Rect::from_min_size(
                rail.min,
                vec2(total_width, card_height + crate::core::tokens::space::S16),
            ));
        }

        if hero_enabled {
            if let Some(hero_meta) = self.state.hero.clone() {
                let hero_rect = Rect::from_min_size(screen.min, vec2(screen.width(), 380.0));
                hero(
                    ui,
                    images,
                    theme,
                    hero_rect,
                    &hero_meta,
                    &mut action.play_hero,
                );
                ui.advance_cursor_after_rect(hero_rect);
            }
        }

        let card_width = poster_size.card_width() * 1.06;
        for section in &self.state.sections {
            ui.add_space(8.0);
            let rail = poster_rail(
                ui,
                images,
                theme,
                &section.title,
                Some(&section.addon_name),
                &section.items,
                card_width,
                section.has_more,
                &mut hovered_card,
            );
            if let Some(meta) = rail.clicked {
                action.open_meta = Some(meta);
            }
            if rail.more {
                action.see_all = Some(section.key.clone());
            }
        }

        ui.add_space(48.0);
        self.state.scrolled_from_top = ui.cursor().top() - screen.top() > 120.0;
        action
    }

    pub fn set_sections(&mut self, sections: Vec<HomeSection>) {
        self.state.sections = sections;
        self.state.loading = false;
        self.state.error = None;
    }

    pub fn set_hero(&mut self, hero: Option<MetaPreview>) {
        self.state.hero = hero;
    }

    pub fn set_loading(&mut self, loading: bool) {
        self.state.loading = loading;
    }

    pub fn set_error(&mut self, error: Option<String>) {
        self.state.error = error;
        self.state.loading = false;
    }
}

/// Decide whether a section has anything to render.
pub fn section_is_renderable(section: &HomeSection) -> bool {
    !section.items.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_sections_are_not_renderable() {
        assert!(!section_is_renderable(&HomeSection::default()));
    }

    #[test]
    fn loading_transitions() {
        let mut screen = HomeScreen::default();
        screen.set_loading(true);
        assert!(screen.state.loading);
        screen.set_sections(vec![]);
        assert!(!screen.state.loading);
        assert!(screen.state.error.is_none());
    }
}
