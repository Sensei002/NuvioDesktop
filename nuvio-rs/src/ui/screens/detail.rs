//! Detail (meta) screen: artwork header, description, actions, and the
//! season/episode browser for series. Ported from `features/details`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::addons::MetaPreview;
use crate::features::images::ImageCache;
use crate::features::library::LibraryItem;
use crate::features::watchprogress::ProgressStore;
use crate::ui::nav::pill_button;
use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Debug, Default)]
pub struct DetailState {
    pub meta: Option<MetaPreview>,
    pub details: Option<crate::features::meta::MetaDetails>,
    pub loading: bool,
    pub selected_season: Option<u32>,
}

#[derive(Default)]
pub struct DetailScreen {
    pub state: DetailState,
}

pub enum DetailAction {
    None,
    Back,
    ToggleLibrary,
    Play,
    /// Play a specific episode / video.
    PlayVideo {
        video_id: String,
        label: String,
    },
    Download,
    SeasonChanged(u32),
}

impl DetailScreen {
    pub fn load(&mut self, meta: MetaPreview) {
        self.state.meta = Some(meta);
        self.state.details = None;
        self.state.selected_season = None;
        self.state.loading = true;
    }

    pub fn set_details(&mut self, details: crate::features::meta::MetaDetails) {
        if self.state.selected_season.is_none() {
            self.state.selected_season = details.seasons().first().copied();
        }
        self.state.details = Some(details);
        self.state.loading = false;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        meta: &MetaPreview,
        library: Option<&LibraryItem>,
        progress: &ProgressStore,
    ) -> DetailAction {
        let mut action = DetailAction::None;
        let header_height = 320.0_f32;
        let screen = ui.max_rect();
        let header = Rect::from_min_size(
            screen.min,
            vec2(screen.width(), header_height.min(screen.height() * 0.44)),
        );
        ui.painter().rect_filled(header, 0.0, theme.surface());
        images.draw_cropped(
            ui,
            header,
            meta.background.as_deref().or(meta.banner.as_deref()),
            theme.surface_card(),
            0,
        );
        for i in 0..16 {
            let t = i as f32 / 16.0;
            let band = Rect::from_min_max(
                pos2(header.left(), header.top() + header.height() * t),
                pos2(
                    header.right(),
                    header.top() + header.height() * (t + 0.0625),
                ),
            );
            ui.painter().rect_filled(
                band,
                0.0,
                crate::ui::with_alpha(theme.background(), (t * 255.0 * 0.92) as u8),
            );
        }

        let back_rect = Rect::from_min_size(
            pos2(header.left() + 16.0, header.top() + 14.0),
            vec2(36.0, 36.0),
        );
        ui.painter().rect_filled(
            back_rect,
            radius::FULL,
            crate::ui::with_alpha(Color32::BLACK, 140),
        );
        crate::ui::icons::paint(
            ui.painter(),
            back_rect.shrink(10.0),
            crate::ui::icons::Icon::ChevronLeft,
            theme.text_primary(),
            1.8,
        );
        if ui
            .interact(back_rect, ui.scope_id().with("detail_back"), Sense::click())
            .clicked()
        {
            return DetailAction::Back;
        }

        let poster_width = 148.0;
        let poster_rect = Rect::from_min_size(
            pos2(header.left() + 24.0, header.bottom() - poster_width * 1.2),
            vec2(poster_width, poster_width * 1.5),
        );
        images.draw_cropped(
            ui,
            poster_rect,
            meta.poster_image(),
            theme.surface_card(),
            radius::POSTER as u8,
        );

        let title_left = poster_rect.right() + 24.0;
        let title_y = poster_rect.top() + 24.0;
        ui.painter().text(
            pos2(title_left, title_y),
            Align2::LEFT_TOP,
            &meta.name,
            FontId::proportional(30.0),
            theme.text_primary(),
        );
        let meta_line = [meta.release_info.as_deref(), meta.imdb_rating.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("  ·  ");
        if !meta_line.is_empty() {
            ui.painter().text(
                pos2(title_left, title_y + 40.0),
                Align2::LEFT_TOP,
                meta_line,
                FontId::proportional(12.5),
                theme.text_secondary(),
            );
        }
        if !meta.genres.is_empty() {
            ui.painter().text(
                pos2(title_left, title_y + 62.0),
                Align2::LEFT_TOP,
                meta.genres.join(" · "),
                FontId::proportional(11.5),
                theme.text_muted(),
            );
        }

        let mut button_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
            pos2(title_left, title_y + 88.0),
            vec2((header.right() - title_left - 24.0).max(200.0), 40.0),
        )));
        button_ui.horizontal(|ui| {
            let resume = meta.id.as_str();
            let resumable = progress
                .all()
                .iter()
                .find(|e| e.parent_meta_id == resume && e.is_resumable());
            let play_label = match resumable {
                Some(entry) => format!("▶  Resume · {}", format_clock(entry.position_ms / 1000)),
                None => "▶  Play".to_string(),
            };
            if pill_button(ui, theme, &play_label, true).clicked() {
                action = DetailAction::Play;
            }
            let in_lib = library.is_some();
            let label = if in_lib {
                "✓  In library"
            } else {
                "+  Library"
            };
            if pill_button(ui, theme, label, false).clicked() {
                action = DetailAction::ToggleLibrary;
            }
            if pill_button(ui, theme, "⬇  Download", false).clicked() {
                action = DetailAction::Download;
            }
        });

        let mut y = header_height + 16.0;

        // Description.
        if let Some(description) = &meta.description {
            ui.painter().text(
                pos2(screen.left(), screen.top() + y),
                Align2::LEFT_TOP,
                wrap(description, 108),
                FontId::proportional(12.5),
                theme.text_secondary(),
            );
            y += 84.0;
        }

        // Season / episode browser.
        if let Some(details) = &self.state.details {
            let seasons = details.seasons();
            if !seasons.is_empty() {
                let mut chip_ui =
                    ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
                        pos2(screen.left(), screen.top() + y),
                        vec2(screen.width(), 32.0),
                    )));
                chip_ui.horizontal(|ui| {
                    for season in seasons {
                        let selected = self.state.selected_season == Some(season);
                        let label = format!("Season {season}");
                        let galley = ui.painter().layout_no_wrap(
                            label.clone(),
                            FontId::proportional(11.5),
                            if selected {
                                theme.palette().on_secondary
                            } else {
                                theme.text_secondary()
                            },
                        );
                        let size = vec2(galley.size().x + 20.0, 26.0);
                        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                        ui.painter().rect_filled(
                            rect,
                            radius::FULL,
                            if selected {
                                theme.accent()
                            } else {
                                theme.surface_card()
                            },
                        );
                        ui.painter().galley(
                            rect.center() - galley.size() * 0.5,
                            galley,
                            if selected {
                                theme.palette().on_secondary
                            } else {
                                theme.text_secondary()
                            },
                        );
                        if response.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if response.clicked() && !selected {
                            action = DetailAction::SeasonChanged(season);
                        }
                    }
                });
                y += 40.0;

                if let Some(season) = self.state.selected_season {
                    let episodes = details.season_episodes(season);
                    for video in episodes.iter().take(8) {
                        let row = Rect::from_min_size(
                            pos2(screen.left(), screen.top() + y),
                            vec2(screen.width(), 54.0),
                        );
                        if row.bottom() > screen.bottom() - 8.0 {
                            break;
                        }
                        let response = ui.interact(
                            row,
                            ui.scope_id().with(("episode", video.id.as_str())),
                            Sense::click(),
                        );
                        if response.hovered() {
                            ui.painter().rect_filled(
                                row,
                                radius::LG,
                                crate::ui::with_alpha(Color32::WHITE, 8),
                            );
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let progress_entry = progress.for_video(&video.id);
                        ui.painter().text(
                            pos2(row.left() + 10.0, row.top() + 10.0),
                            Align2::LEFT_TOP,
                            format!(
                                "S{:02}E{:02}  {}",
                                video.season.unwrap_or(season),
                                video.episode.unwrap_or(0),
                                video.title.clone().unwrap_or_default()
                            ),
                            FontId::proportional(12.5),
                            theme.text_primary(),
                        );
                        let subtitle = match progress_entry {
                            Some(entry) if entry.is_resumable() => format!(
                                "Resume at {} · {:.0}%",
                                format_clock(entry.position_ms / 1000),
                                entry.progress_fraction() * 100.0
                            ),
                            Some(entry) if entry.is_finished() => "Watched".to_string(),
                            _ => video
                                .overview
                                .as_deref()
                                .map(|o| wrap(o, 120))
                                .unwrap_or_else(|| video.released.clone().unwrap_or_default()),
                        };
                        ui.painter().text(
                            pos2(row.left() + 10.0, row.top() + 30.0),
                            Align2::LEFT_TOP,
                            clip(&subtitle, 130),
                            FontId::proportional(10.5),
                            theme.text_muted(),
                        );
                        if let Some(entry) = progress_entry {
                            let bar = Rect::from_min_size(
                                pos2(row.right() - 120.0, row.center().y - 1.5),
                                vec2(104.0, 3.0),
                            );
                            ui.painter().rect_filled(
                                bar,
                                1.5,
                                crate::ui::with_alpha(Color32::WHITE, 30),
                            );
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    bar.min,
                                    vec2(bar.width() * entry.progress_fraction(), 3.0),
                                ),
                                1.5,
                                theme.accent(),
                            );
                        }
                        if response.clicked() {
                            action = DetailAction::PlayVideo {
                                video_id: video.id.clone(),
                                label: format!(
                                    "S{:02}E{:02} · {}",
                                    video.season.unwrap_or(season),
                                    video.episode.unwrap_or(0),
                                    video.title.clone().unwrap_or_default()
                                ),
                            };
                        }
                        y += 58.0;
                    }
                }
            }
        } else if self.state.loading {
            ui.painter().text(
                pos2(screen.left(), screen.top() + y),
                Align2::LEFT_TOP,
                "Loading details…",
                FontId::proportional(12.0),
                theme.accent(),
            );
            ui.ctx().request_repaint();
        } else {
            let hint = match meta.r#type.as_str() {
                "series" => "Select an episode to load streams.",
                _ => "Press Play to load streams.",
            };
            ui.painter().text(
                pos2(screen.left(), screen.top() + y),
                Align2::LEFT_TOP,
                hint,
                FontId::proportional(12.0),
                theme.text_muted(),
            );
        }

        ui.allocate_rect(screen, Sense::hover());
        action
    }
}

pub fn format_clock(seconds: u64) -> String {
    let h = seconds / 3600;
    let m = (seconds % 3600) / 60;
    let s = seconds % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn wrap(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.len() + word.len() + 1 > max_chars {
            lines.push(std::mem::take(&mut current));
            if lines.len() >= 4 {
                break;
            }
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() && lines.len() < 4 {
        lines.push(current);
    }
    let mut out = lines.join("\n");
    if text.chars().count() > max_chars * 4 {
        out.push('…');
    }
    out
}

fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        text.chars()
            .take(limit.saturating_sub(1))
            .collect::<String>()
            + "…"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_formats_hours() {
        assert_eq!(format_clock(65), "1:05");
        assert_eq!(format_clock(3725), "1:02:05");
    }

    #[test]
    fn wrap_breaks_long_text() {
        let text = "word ".repeat(80);
        let wrapped = wrap(&text, 40);
        assert!(wrapped.lines().count() <= 4);
    }

    #[test]
    fn clip_appends_ellipsis() {
        assert_eq!(clip("abcdef", 3), "ab…");
        assert_eq!(clip("ab", 10), "ab");
    }
}
