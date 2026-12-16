//! Downloads screen: list of offline downloads with progress.
//! Ported from `features/downloads`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::downloads::{DownloadJob, DownloadStatus};
use crate::features::images::ImageCache;
use crate::ui::widgets::{empty_state, progress_bar};
use eframe::egui::{Align2, Color32, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Default)]
pub struct DownloadsScreen;

pub struct DownloadsAction {
    pub play: Option<DownloadJob>,
    pub cancel: Option<String>,
    pub remove: Option<String>,
}

impl DownloadsScreen {
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        images: &mut ImageCache,
        theme: &ResolvedTheme,
        jobs: &[DownloadJob],
    ) -> DownloadsAction {
        let mut action = DownloadsAction {
            play: None,
            cancel: None,
            remove: None,
        };
        let screen = ui.max_rect();

        ui.painter().text(
            pos2(screen.left(), screen.top() + 8.0),
            Align2::LEFT_TOP,
            "Downloads",
            FontId::proportional(22.0),
            theme.text_primary(),
        );

        if jobs.is_empty() {
            empty_state(
                ui,
                theme,
                "No downloads yet",
                "Download a title from its detail page to watch offline.",
            );
            return action;
        }

        let mut y = screen.top() + 48.0;
        for job in jobs {
            let row_height = 78.0;
            let row = Rect::from_min_size(pos2(screen.left(), y), vec2(screen.width(), row_height));
            if row.top() > screen.bottom() {
                break;
            }
            let response = ui.interact(
                row,
                ui.scope_id().with(("dl", job.id.as_str())),
                Sense::click(),
            );
            if response.hovered() {
                ui.painter()
                    .rect_filled(row, radius::LG, crate::ui::with_alpha(Color32::WHITE, 8));
            }

            let poster =
                Rect::from_min_size(pos2(row.left() + 6.0, row.top() + 6.0), vec2(44.0, 66.0));
            images.draw_cropped(
                ui,
                poster,
                job.poster.as_deref(),
                theme.surface_card(),
                radius::MD as u8,
            );

            ui.painter().text(
                pos2(poster.right() + 12.0, row.top() + 14.0),
                Align2::LEFT_TOP,
                &job.title,
                FontId::proportional(13.0),
                theme.text_primary(),
            );
            let status_text = match job.status {
                DownloadStatus::Queued => "Queued".to_string(),
                DownloadStatus::Downloading => {
                    format!("Downloading · {:.0}%", job.progress() * 100.0)
                }
                DownloadStatus::Complete => {
                    format!("Downloaded · {}", format_bytes(job.total_bytes))
                }
                DownloadStatus::Failed => {
                    format!("Failed: {}", job.error.clone().unwrap_or_default())
                }
                DownloadStatus::Cancelled => "Cancelled".to_string(),
            };
            let (status_text, color) = match job.status {
                DownloadStatus::Failed => (status_text, theme.danger()),
                DownloadStatus::Complete => (status_text, theme.success()),
                _ => (status_text, theme.text_muted()),
            };
            ui.painter().text(
                pos2(poster.right() + 12.0, row.top() + 36.0),
                Align2::LEFT_TOP,
                status_text,
                FontId::proportional(11.0),
                color,
            );
            if job.status == DownloadStatus::Downloading || job.status == DownloadStatus::Queued {
                let bar = Rect::from_min_size(
                    pos2(poster.right() + 12.0, row.top() + 56.0),
                    vec2((row.width() - 200.0).max(80.0), 4.0),
                );
                ui.painter()
                    .rect_filled(bar, 2.0, crate::ui::with_alpha(Color32::WHITE, 30));
                let filled = Rect::from_min_size(bar.min, vec2(bar.width() * job.progress(), 4.0));
                ui.painter().rect_filled(filled, 2.0, theme.accent());
            }

            if job.status == DownloadStatus::Complete {
                let play_rect = Rect::from_center_size(
                    pos2(row.right() - 100.0, row.center().y),
                    vec2(70.0, 30.0),
                );
                let play = ui.interact(
                    play_rect,
                    ui.scope_id().with(("dl_play", job.id.as_str())),
                    Sense::click(),
                );
                ui.painter()
                    .rect_filled(play_rect, radius::XL, theme.accent());
                if play.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                ui.painter().text(
                    play_rect.center(),
                    Align2::CENTER_CENTER,
                    "Play",
                    FontId::proportional(12.0),
                    theme.palette().on_secondary,
                );
                if play.clicked() {
                    action.play = Some(job.clone());
                }
            }

            let remove_rect =
                Rect::from_center_size(pos2(row.right() - 26.0, row.center().y), vec2(24.0, 24.0));
            let remove = ui.interact(
                remove_rect,
                ui.scope_id().with(("dl_del", job.id.as_str())),
                Sense::click(),
            );
            crate::ui::icons::paint(
                ui.painter(),
                remove_rect.shrink(6.0),
                crate::ui::icons::Icon::Close,
                theme.text_muted(),
                1.3,
            );
            if remove.clicked() {
                action.remove = Some(job.id.clone());
            }

            if matches!(
                job.status,
                DownloadStatus::Downloading | DownloadStatus::Queued
            ) {
                let cancel_rect = Rect::from_center_size(
                    pos2(row.right() - 150.0, row.center().y),
                    vec2(56.0, 26.0),
                );
                let cancel = ui.interact(
                    cancel_rect,
                    ui.scope_id().with(("dl_cancel", job.id.as_str())),
                    Sense::click(),
                );
                if cancel.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                ui.painter().text(
                    cancel_rect.center(),
                    Align2::CENTER_CENTER,
                    "Cancel",
                    FontId::proportional(11.0),
                    theme.text_secondary(),
                );
                if cancel.clicked() {
                    action.cancel = Some(job.id.clone());
                }
            }

            let _ = progress_bar;
            y += row_height + 4.0;
        }

        action
    }
}

fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB)
    } else if value >= MB {
        format!("{:.0} MB", value / MB)
    } else {
        format!("{:.0} KB", value / 1024.0)
    }
}
