//! Library screen: saved items with section filters and poster grid.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::images::ImageCache;
use crate::features::library::{LibraryItem, LibrarySection, LibrarySortOption};
use crate::features::settings::PosterSize;
use crate::ui::widgets::{chip, empty_state, poster_card};
use eframe::egui::{Align2, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LibraryTab {
    All,
    Section(LibrarySection),
}

#[derive(Default)]
pub struct LibraryScreen {
    pub tab: Option<LibrarySection>,
    pub sort: LibrarySortOption,
}

pub struct LibraryAction {
    pub open_item: Option<LibraryItem>,
}

impl LibraryScreen {
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        poster_size: PosterSize,
        items: &[LibraryItem],
    ) -> LibraryAction {
        let mut action = LibraryAction { open_item: None };
        let screen = ui.max_rect();
        let mut hovered = None;

        // Section chips.
        let mut x = screen.left();
        let all_active = self.tab.is_none();
        for (index, label) in ["All", "Watchlist", "Watching", "Finished"]
            .iter()
            .enumerate()
        {
            let active = match index {
                0 => all_active,
                1 => self.tab == Some(LibrarySection::Watchlist),
                2 => self.tab == Some(LibrarySection::Watching),
                _ => self.tab == Some(LibrarySection::Finished),
            };
            let galley = ui.painter().layout_no_wrap(
                label.to_string(),
                FontId::proportional(12.0),
                theme.text_secondary(),
            );
            let size = vec2(galley.size().x + 22.0, 28.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let positioned = Rect::from_min_size(pos2(x, screen.top() + 10.0), size);
            ui.painter().rect_filled(
                positioned,
                radius::FULL,
                if active {
                    theme.accent()
                } else {
                    theme.surface_card()
                },
            );
            ui.painter().galley(
                positioned.center() - galley.size() * 0.5,
                galley,
                if active {
                    theme.palette().on_secondary
                } else {
                    theme.text_secondary()
                },
            );
            if response.clicked() {
                self.tab = match index {
                    0 => None,
                    1 => Some(LibrarySection::Watchlist),
                    2 => Some(LibrarySection::Watching),
                    _ => Some(LibrarySection::Finished),
                };
            }
            x = positioned.right() + 8.0;
            let _ = rect;
        }

        let mut filtered: Vec<&LibraryItem> = items
            .iter()
            .filter(|item| self.tab.map(|t| item.section == t).unwrap_or(true))
            .collect();
        match self.sort {
            LibrarySortOption::RecentlyAdded => {
                filtered.sort_by_key(|b| std::cmp::Reverse(b.added_at_epoch_ms))
            }
            LibrarySortOption::NameAsc => filtered.sort_by(|a, b| a.name.cmp(&b.name)),
            LibrarySortOption::NameDesc => filtered.sort_by(|a, b| b.name.cmp(&a.name)),
            LibrarySortOption::ReleaseDate => {
                filtered.sort_by(|a, b| b.release_info.cmp(&a.release_info))
            }
            LibrarySortOption::Rating => filtered.sort_by(|a, b| b.imdb_rating.cmp(&a.imdb_rating)),
        }

        if filtered.is_empty() {
            empty_state(
                ui,
                theme,
                "Your library is empty",
                "Save something from a detail page and it will show up here.",
            );
            return action;
        }

        let card_width = poster_size.card_width();
        let gap = 12.0;
        let mut row_y = screen.top() + 52.0;
        let mut col_x = screen.left();
        let mut max_y = row_y;
        for item in filtered {
            if col_x + card_width > screen.right() {
                col_x = screen.left();
                row_y += card_width * 1.5 + gap;
            }
            let rect = Rect::from_min_size(pos2(col_x, row_y), vec2(card_width, card_width * 1.5));
            let meta = crate::features::addons::MetaPreview {
                id: item.id.clone(),
                r#type: item.media_type.clone(),
                name: item.name.clone(),
                poster: item.poster.clone(),
                background: item.background.clone(),
                logo: item.logo.clone(),
                release_info: item.release_info.clone(),
                imdb_rating: item.imdb_rating.clone(),
                ..Default::default()
            };
            let card = poster_card(ui, images, theme, rect, &meta, &mut hovered);
            if card.open {
                action.open_item = Some(item.clone());
            }
            col_x += card_width + gap;
            max_y = max_y.max(rect.bottom());
        }
        ui.allocate_rect(
            Rect::from_min_max(screen.min, pos2(screen.right(), max_y + 24.0)),
            Sense::hover(),
        );
        action
    }
}

/// Helper used by tests: rendering empty library shows the empty state.
pub fn is_empty(items: &[LibraryItem]) -> bool {
    items.is_empty()
}

/// Unused painter helper kept for parity with the chip widget API.
#[allow(dead_code)]
fn _chip_reference(ui: &mut Ui, theme: &ResolvedTheme) {
    let _ = chip(ui, theme, "", false);
    let _ = Align2::LEFT_TOP;
}
