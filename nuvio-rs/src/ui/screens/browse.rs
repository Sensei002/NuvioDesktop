//! Catalog browse screen ("See all"): a paginated poster grid for one addon
//! catalog. Ported from the catalog grid in `features/catalog`.
use crate::core::palette::ResolvedTheme;
use crate::features::addons::MetaPreview;
use crate::features::images::ImageCache;
use crate::features::settings::PosterSize;
use crate::ui::widgets::{empty_state, poster_card, skeleton};
use eframe::egui::{Align2, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Debug, Clone, Default)]
pub struct BrowseTarget {
    pub manifest_url: String,
    pub addon_name: String,
    pub media_type: String,
    pub catalog_id: String,
    pub title: String,
}

#[derive(Default)]
pub struct BrowseScreen {
    pub target: Option<BrowseTarget>,
    pub items: Vec<MetaPreview>,
    pub loading: bool,
    pub error: Option<String>,
    pub has_more: bool,
    pub next_skip: u32,
}

pub struct BrowseAction {
    pub back: bool,
    pub open_meta: Option<MetaPreview>,
    pub load_more: bool,
}

impl BrowseScreen {
    pub fn open(&mut self, target: BrowseTarget) {
        self.target = Some(target);
        self.items.clear();
        self.error = None;
        self.loading = true;
        self.has_more = true;
        self.next_skip = 0;
    }

    pub fn append(&mut self, mut items: Vec<MetaPreview>) {
        let before = self.items.len();
        self.items.append(&mut items);
        let added = self.items.len() - before;
        self.next_skip += added as u32;
        // Fewer results than a page means the catalog is exhausted.
        self.has_more = added >= 20;
        self.loading = false;
        self.error = None;
    }

    pub fn fail(&mut self, message: String) {
        self.loading = false;
        self.error = Some(message);
    }

    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        poster_size: PosterSize,
        time: f64,
    ) -> BrowseAction {
        let mut action = BrowseAction {
            back: false,
            open_meta: None,
            load_more: false,
        };
        let screen = ui.max_rect();
        let mut hovered = None;

        let back_rect =
            Rect::from_min_size(pos2(screen.left(), screen.top() + 8.0), vec2(30.0, 30.0));
        let back = ui.interact(back_rect, ui.scope_id().with("browse_back"), Sense::click());
        if back.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        crate::ui::icons::paint(
            ui.painter(),
            back_rect.shrink(7.0),
            crate::ui::icons::Icon::ChevronLeft,
            theme.text_secondary(),
            1.6,
        );
        if back.clicked() {
            action.back = true;
        }

        let title = self
            .target
            .as_ref()
            .map(|t| t.title.clone())
            .unwrap_or_default();
        ui.painter().text(
            pos2(screen.left() + 40.0, screen.top() + 22.0),
            Align2::LEFT_CENTER,
            &title,
            FontId::proportional(20.0),
            theme.text_primary(),
        );
        if let Some(target) = &self.target {
            ui.painter().text(
                pos2(
                    screen.left() + 40.0 + 16.0 + title.len() as f32 * 10.0,
                    screen.top() + 24.0,
                ),
                Align2::LEFT_CENTER,
                &target.addon_name,
                FontId::proportional(11.5),
                theme.text_muted(),
            );
        }

        let grid_top = screen.top() + 48.0;
        if self.loading && self.items.is_empty() {
            let card_width = poster_size.card_width();
            let mut x = screen.left();
            let mut y = grid_top;
            for _ in 0..18 {
                if x + card_width > screen.right() {
                    x = screen.left();
                    y += card_width * 1.5 + 12.0;
                }
                let rect = Rect::from_min_size(pos2(x, y), vec2(card_width, card_width * 1.5));
                skeleton(ui, theme, rect, time as f32 + x * 0.01);
                x += card_width + 12.0;
            }
            ui.allocate_rect(screen, Sense::hover());
            return action;
        }

        if let Some(error) = &self.error {
            empty_state(ui, theme, "Could not load this catalog", error);
            return action;
        }

        if self.items.is_empty() {
            empty_state(
                ui,
                theme,
                "Nothing here",
                "This catalog returned no titles.",
            );
            return action;
        }

        let card_width = poster_size.card_width();
        let gap = 12.0;
        let columns = (((screen.width() + gap) / (card_width + gap)).floor() as usize).max(1);
        let mut x = screen.left();
        let mut y = grid_top;
        for meta in &self.items {
            if x + card_width > screen.right() {
                x = screen.left();
                y += card_width * 1.5 + gap;
            }
            let rect = Rect::from_min_size(pos2(x, y), vec2(card_width, card_width * 1.5));
            if rect.top() > screen.bottom() {
                break;
            }
            let card = poster_card(ui, images, theme, rect, meta, &mut hovered);
            if card.open {
                action.open_meta = Some(meta.clone());
            }
            x += card_width + gap;
        }

        // "Load more" sentinel once the last row is visible.
        let total_height = y + card_width * 1.5;
        let sentinel = Rect::from_min_size(
            pos2(screen.left(), total_height + 12.0),
            vec2(screen.width(), 56.0),
        );
        ui.allocate_rect(sentinel, Sense::hover());
        if self.has_more && sentinel.top() < screen.bottom() && !self.loading {
            action.load_more = true;
            ui.painter().text(
                sentinel.center(),
                Align2::CENTER_CENTER,
                "Loading more…",
                FontId::proportional(12.0),
                theme.text_muted(),
            );
        }
        let _ = columns;
        action
    }
}
