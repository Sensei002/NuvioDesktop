//! Stream picker screen: lists aggregated streams with provider chips.
//! Ported from `features/streams/StreamsScreen.kt` and `StreamCard.kt`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::streams::StreamGroup;
use crate::ui::widgets::chip;
use eframe::egui::{self, Align2, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Default)]
pub struct StreamsScreen {
    pub loading: bool,
    pub groups: Vec<StreamGroup>,
    pub error: Option<String>,
}

pub enum StreamsAction {
    None,
    Back,
    Play {
        url: String,
        title: String,
        subtitles: Vec<crate::features::subtitles::SubtitleTrack>,
    },
    External(String),
}

impl StreamsScreen {
    pub fn ui(&mut self, ui: &mut Ui, theme: &ResolvedTheme, title: &str) -> StreamsAction {
        let mut action = StreamsAction::None;
        let screen = ui.max_rect();

        ui.painter().text(
            pos2(screen.left(), screen.top() + 10.0),
            Align2::LEFT_TOP,
            "Streams",
            FontId::proportional(22.0),
            theme.text_primary(),
        );
        ui.painter().text(
            pos2(screen.left(), screen.top() + 42.0),
            Align2::LEFT_TOP,
            title,
            FontId::proportional(12.5),
            theme.text_muted(),
        );

        let back_rect = Rect::from_min_size(
            pos2(screen.right() - 84.0, screen.top() + 10.0),
            vec2(76.0, 30.0),
        );
        let back = ui.interact(
            back_rect,
            ui.scope_id().with("streams_back"),
            Sense::click(),
        );
        ui.painter()
            .rect_filled(back_rect, radius::XL, theme.surface_card());
        ui.painter().text(
            back_rect.center(),
            Align2::CENTER_CENTER,
            "‹  Back",
            FontId::proportional(12.0),
            theme.text_primary(),
        );
        if back.clicked() {
            return StreamsAction::Back;
        }

        if self.loading {
            ui.painter().text(
                pos2(screen.left(), screen.top() + 96.0),
                Align2::LEFT_TOP,
                "Searching addons for streams…",
                FontId::proportional(13.0),
                theme.accent(),
            );
            ui.ctx().request_repaint();
            return action;
        }
        if let Some(error) = &self.error {
            ui.painter().text(
                pos2(screen.left(), screen.top() + 96.0),
                Align2::LEFT_TOP,
                error,
                FontId::proportional(13.0),
                theme.danger(),
            );
            return action;
        }
        if self.groups.iter().all(|g| g.streams.is_empty()) {
            ui.painter().text(
                pos2(screen.left(), screen.top() + 96.0),
                Align2::LEFT_TOP,
                "No streams found for this title.",
                FontId::proportional(13.0),
                theme.text_muted(),
            );
            return action;
        }

        let list_start = screen.top() + 72.0;
        let mut y = list_start;
        let mut rows = Vec::new();
        for group in &self.groups {
            for stream in &group.streams {
                rows.push((group.addon_name.clone(), stream.clone()));
            }
        }

        for (index, (group_name, stream)) in rows.iter().enumerate() {
            let row_height = 58.0;
            let row_rect =
                Rect::from_min_size(pos2(screen.left(), y), vec2(screen.width(), row_height));
            if row_rect.top() > screen.bottom() - 8.0 {
                break;
            }
            let response = ui.interact(
                row_rect,
                ui.scope_id().with(("stream_row", index)),
                Sense::click(),
            );
            if response.hovered() {
                ui.painter().rect_filled(
                    row_rect,
                    radius::LG,
                    crate::ui::with_alpha(egui::Color32::WHITE, 10),
                );
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            ui.painter().text(
                pos2(row_rect.left() + 12.0, row_rect.top() + 12.0),
                Align2::LEFT_TOP,
                stream.primary_name(),
                FontId::proportional(13.0),
                theme.text_primary(),
            );
            ui.painter().text(
                pos2(row_rect.left() + 12.0, row_rect.top() + 32.0),
                Align2::LEFT_TOP,
                clip(stream.subtitle(), 110),
                FontId::proportional(11.0),
                theme.text_muted(),
            );
            let mut chip_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
                pos2(row_rect.right() - 190.0, row_rect.top() + 16.0),
                vec2(180.0, 26.0),
            )));
            let _ = chip(&mut chip_ui, theme, group_name, false);
            if stream.file_idx.is_some() {
                let _ = chip(&mut chip_ui, theme, "torrent", false);
            }
            if response.clicked() {
                if let Some(url) = &stream.url {
                    action = StreamsAction::Play {
                        url: url.clone(),
                        title: stream.primary_name().to_string(),
                        subtitles: stream
                            .subtitles
                            .iter()
                            .map(|sub| crate::features::subtitles::SubtitleTrack {
                                url: sub.url.clone(),
                                language: sub.language.clone(),
                                name: sub.name.clone(),
                            })
                            .collect(),
                    };
                } else if let Some(external) = &stream.external_url {
                    action = StreamsAction::External(external.clone());
                }
            }
            y += row_height + 4.0;
        }

        ui.allocate_rect(screen, Sense::hover());
        action
    }

    pub fn set_results(&mut self, groups: Vec<StreamGroup>) {
        self.groups = groups;
        self.loading = false;
        self.error = None;
    }

    pub fn set_error(&mut self, error: String) {
        self.error = Some(error);
        self.loading = false;
    }
}

fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(limit).collect();
        out.push('…');
        out
    }
}
