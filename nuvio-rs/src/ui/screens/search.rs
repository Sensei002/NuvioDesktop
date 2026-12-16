//! Search screen: query box plus a poster grid of aggregated results.

use crate::core::palette::ResolvedTheme;
use crate::features::addons::MetaPreview;
use crate::features::images::ImageCache;
use crate::features::settings::PosterSize;
use crate::ui::widgets::{empty_state, poster_card, skeleton};
use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub submitted_query: String,
    pub results: Vec<MetaPreview>,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct SearchScreen {
    pub state: SearchState,
}

pub struct SearchAction {
    pub search: Option<String>,
    pub open_meta: Option<MetaPreview>,
}

impl SearchScreen {
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        poster_size: PosterSize,
        time: f64,
    ) -> SearchAction {
        let mut action = SearchAction {
            search: None,
            open_meta: None,
        };
        let screen = ui.max_rect();
        let mut hovered_card = None;

        // Search field.
        let mut y = screen.top() + 12.0;
        let field_rect = Rect::from_min_size(
            pos2(screen.left() + 4.0, y),
            vec2((screen.width() - 8.0).min(520.0), 40.0),
        );
        ui.painter().rect_filled(
            field_rect,
            crate::core::tokens::radius::XL,
            theme.surface_card(),
        );
        let response = ui.interact(
            field_rect,
            ui.scope_id().with("search_field"),
            Sense::click(),
        );
        if response.clicked() {
            ui.memory_mut(|m| m.request_focus(ui.scope_id().with("search_edit")));
        }
        crate::ui::icons::paint(
            ui.painter(),
            Rect::from_center_size(
                pos2(field_rect.left() + 20.0, field_rect.center().y),
                vec2(16.0, 16.0),
            ),
            crate::ui::icons::Icon::Search,
            theme.text_muted(),
            1.4,
        );
        let edit_rect = Rect::from_min_max(
            pos2(field_rect.left() + 38.0, field_rect.top() + 4.0),
            pos2(field_rect.right() - 8.0, field_rect.bottom() - 4.0),
        );
        let mut edit_ui = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
        edit_ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
        let edit = edit_ui.add(
            egui::TextEdit::singleline(&mut self.state.query)
                .hint_text("Search movies, shows and more…")
                .frame(egui::Frame::NONE)
                .id(ui.scope_id().with("search_edit"))
                .desired_width(edit_rect.width()),
        );
        if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            action.search = self.submit();
        }
        y += 52.0;

        if self.state.loading {
            let card_width = poster_size.card_width();
            let mut x = screen.left();
            let mut rows = 0;
            while x + card_width < screen.right() && rows < 3 {
                let rect = Rect::from_min_size(pos2(x, y), vec2(card_width, card_width * 1.5));
                skeleton(ui, theme, rect, time as f32 + x * 0.01);
                x += card_width + 12.0;
                if x + card_width > screen.right() {
                    x = screen.left();
                    y += card_width * 1.5 + 12.0;
                    rows += 1;
                }
            }
            ui.allocate_rect(screen, Sense::hover());
            return action;
        }

        if let Some(error) = &self.state.error {
            empty_state(ui, theme, "Search failed", error);
            return action;
        }

        if self.state.submitted_query.is_empty() {
            ui.painter().text(
                pos2(screen.center().x, screen.top() + 140.0),
                Align2::CENTER_CENTER,
                "Search across your installed addons",
                FontId::proportional(15.0),
                theme.text_muted(),
            );
            return action;
        }

        if self.state.results.is_empty() {
            empty_state(
                ui,
                theme,
                "No results",
                &format!("Nothing matched “{}”.", self.state.submitted_query),
            );
            return action;
        }

        let card_width = poster_size.card_width();
        let gap = 12.0;
        let mut x = screen.left();
        let mut row_y = y + 8.0;
        let mut max_y = row_y;
        for meta in &self.state.results {
            if x + card_width > screen.right() {
                x = screen.left();
                row_y += card_width * 1.5 + gap;
            }
            let rect = Rect::from_min_size(pos2(x, row_y), vec2(card_width, card_width * 1.5));
            let card = poster_card(ui, images, theme, rect, meta, &mut hovered_card);
            if card.open {
                action.open_meta = Some(meta.clone());
            }
            x += card_width + gap;
            max_y = max_y.max(rect.bottom());
        }
        ui.allocate_rect(
            Rect::from_min_max(screen.min, pos2(screen.right(), max_y + 24.0)),
            Sense::hover(),
        );
        if ui.rect_contains_pointer(field_rect) {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }
        action
    }

    pub fn submit(&mut self) -> Option<String> {
        let query = self.state.query.trim().to_string();
        if query.is_empty() {
            return None;
        }
        self.state.submitted_query = query.clone();
        self.state.loading = true;
        self.state.error = None;
        self.state.results.clear();
        Some(query)
    }

    pub fn append_results(&mut self, mut metas: Vec<MetaPreview>) {
        self.state.results.append(&mut metas);
    }

    pub fn finish_loading(&mut self, error: Option<String>) {
        self.state.loading = false;
        self.state.error = error;
    }
}
