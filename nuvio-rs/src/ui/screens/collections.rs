//! Collections screen: user-curated folders of titles.
//! Ported from `features/collection`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::collections::{Collection, CollectionStore};
use crate::features::images::ImageCache;
use crate::ui::widgets::empty_state;
use eframe::egui::{self, Align2, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Default)]
pub struct CollectionsScreen {
    pub selected: Option<String>,
    pub creating: bool,
    pub new_name: String,
}

pub struct CollectionsAction {
    pub selected: Option<String>,
    pub create: Option<String>,
    pub delete: Option<String>,
}

impl CollectionsScreen {
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        store: &CollectionStore,
    ) -> CollectionsAction {
        let mut action = CollectionsAction {
            selected: None,
            create: None,
            delete: None,
        };
        let screen = ui.max_rect();

        ui.painter().text(
            pos2(screen.left(), screen.top() + 8.0),
            Align2::LEFT_TOP,
            "Collections",
            FontId::proportional(22.0),
            theme.text_primary(),
        );

        let new_rect = Rect::from_min_size(
            pos2(screen.right() - 120.0, screen.top() + 6.0),
            vec2(116.0, 30.0),
        );
        let new_button = ui.interact(
            new_rect,
            ui.scope_id().with("collections_new"),
            Sense::click(),
        );
        ui.painter()
            .rect_filled(new_rect, radius::XL, theme.surface_card());
        if new_button.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().text(
            new_rect.center(),
            Align2::CENTER_CENTER,
            "+  New",
            FontId::proportional(12.0),
            theme.text_primary(),
        );
        if new_button.clicked() {
            self.creating = true;
            self.new_name.clear();
        }

        if self.creating {
            let input_rect = Rect::from_min_size(
                pos2(screen.right() - 320.0, screen.top() + 42.0),
                vec2(240.0, 30.0),
            );
            let mut input_ui = ui.new_child(egui::UiBuilder::new().max_rect(input_rect));
            let response = input_ui.add(
                egui::TextEdit::singleline(&mut self.new_name)
                    .hint_text("Collection name")
                    .desired_width(240.0),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let name = self.new_name.trim().to_string();
                if !name.is_empty() {
                    action.create = Some(name);
                    self.creating = false;
                }
            }
        }

        if store.collections.is_empty() {
            empty_state(
                ui,
                theme,
                "No collections yet",
                "Create a collection to organise titles into your own folders.",
            );
            return action;
        }

        // Collection cards.
        let card_width = 180.0;
        let card_height = 110.0;
        let mut x = screen.left();
        let mut y = screen.top() + 56.0;
        for collection in &store.collections {
            if x + card_width > screen.right() {
                x = screen.left();
                y += card_height + 12.0;
            }
            let rect = Rect::from_min_size(pos2(x, y), vec2(card_width, card_height));
            let response = ui.interact(
                rect,
                ui.scope_id().with(("coll", collection.id.as_str())),
                Sense::click(),
            );
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let is_selected = self.selected.as_deref() == Some(collection.id.as_str());
            ui.painter().rect_filled(
                rect,
                radius::LG,
                if is_selected {
                    crate::ui::with_alpha(theme.accent(), 45)
                } else {
                    theme.surface_card()
                },
            );
            // Collage of first up-to-4 posters.
            let mut posters: Vec<&str> = collection
                .folders
                .iter()
                .flat_map(|f| f.items.iter())
                .filter_map(|i| i.poster.as_deref())
                .take(4)
                .collect();
            if !posters.is_empty() {
                let size = vec2(card_width * 0.5 - 4.0, 44.0);
                for (i, poster) in posters.drain(..).take(4).enumerate() {
                    let cell = Rect::from_min_size(
                        pos2(
                            rect.left() + 4.0 + (i % 2) as f32 * (size.x + 4.0),
                            rect.top() + 4.0 + (i / 2) as f32 * (size.y + 4.0),
                        ),
                        size,
                    );
                    images.draw_cropped(ui, cell, Some(poster), theme.surface(), radius::SM as u8);
                }
            }
            ui.painter().text(
                pos2(rect.left() + 10.0, rect.bottom() - 34.0),
                Align2::LEFT_BOTTOM,
                &collection.name,
                FontId::proportional(12.5),
                theme.text_primary(),
            );
            ui.painter().text(
                pos2(rect.left() + 10.0, rect.bottom() - 14.0),
                Align2::LEFT_BOTTOM,
                format!(
                    "{} items · {} folders",
                    collection.item_count(),
                    collection.folders.len()
                ),
                FontId::proportional(10.0),
                theme.text_muted(),
            );
            if response.clicked() {
                self.selected = Some(collection.id.clone());
                action.selected = Some(collection.id.clone());
            }
            if response.secondary_clicked()
                || (response.clicked() && ui.input(|i| i.modifiers.ctrl))
            {
                action.delete = Some(collection.id.clone());
            }
            x += card_width + 12.0;
        }

        // Folder detail for the selected collection.
        if let Some(selected_id) = &self.selected {
            if let Some(collection) = store.collections.iter().find(|c| &c.id == selected_id) {
                render_folders(ui, images, theme, collection, screen.top() + 190.0);
            }
        }

        action
    }
}

fn render_folders(
    ui: &mut Ui,
    images: &mut ImageCache,
    theme: &ResolvedTheme,
    collection: &Collection,
    y_start: f32,
) {
    let screen = ui.max_rect();
    let mut y = y_start;
    for folder in &collection.folders {
        ui.painter().text(
            pos2(screen.left(), y),
            Align2::LEFT_TOP,
            format!("{}  ({})", folder.title, folder.items.len()),
            FontId::proportional(13.0),
            theme.text_primary(),
        );
        y += 22.0;
        let card_width = 96.0;
        let mut x = screen.left();
        for item in folder.items.iter().take(8) {
            let rect = Rect::from_min_size(pos2(x, y), vec2(card_width, card_width * 1.5));
            images.draw_cropped(
                ui,
                rect,
                item.poster.as_deref(),
                theme.surface_card(),
                radius::POSTER as u8,
            );
            x += card_width + 8.0;
        }
        if folder.items.is_empty() {
            ui.painter().text(
                pos2(screen.left(), y + 4.0),
                Align2::LEFT_TOP,
                "Empty folder",
                FontId::proportional(11.0),
                theme.text_muted(),
            );
        }
        y += card_width * 1.5 + 16.0;
        if y > screen.bottom() {
            break;
        }
    }
}
