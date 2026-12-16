//! Player screen: full-window video surface with a controls overlay.
//! The actual decoding is handled by libmpv (see `features/player.rs`).

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::player::PlayerEngine;
use crate::ui::icons::{Icon, paint};
use crate::ui::with_alpha;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Rect, Sense, Stroke, Ui, pos2, vec2,
};

pub struct PlayerScreen {
    pub engine: PlayerEngine,
    pub title: String,
    pub source_url: Option<String>,
    pub controls_visible: bool,
    pub last_mouse_move: f64,
    pub seek_preview: Option<f32>,
    pub error: Option<String>,
}

pub enum PlayerAction {
    None,
    Close,
    TogglePause,
    Seek(f64),
    Volume(f64),
    ToggleFullscreen,
}

impl PlayerScreen {
    pub fn new(engine: PlayerEngine) -> Self {
        Self {
            engine,
            title: String::new(),
            source_url: None,
            controls_visible: true,
            last_mouse_move: 0.0,
            seek_preview: None,
            error: None,
        }
    }

    pub fn open(&mut self, url: &str, title: &str) {
        self.title = title.to_string();
        self.source_url = Some(url.to_string());
        self.controls_visible = true;
        self.error = None;
        self.engine.with(|mpv| mpv.load_file(url));
    }

    pub fn ui(&mut self, ui: &mut Ui, theme: &ResolvedTheme, now: f64) -> PlayerAction {
        let mut action = PlayerAction::None;
        let screen = ui.max_rect();
        ui.painter().rect_filled(screen, 0.0, Color32::BLACK);

        let moved = ui.ctx().input(|i| i.pointer.delta() != egui::Vec2::ZERO);
        if moved {
            self.last_mouse_move = now;
            self.controls_visible = true;
        } else if now - self.last_mouse_move > 2.5 {
            self.controls_visible = false;
        }
        if self.controls_visible {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }

        if let Some(error) = self.engine.error() {
            ui.painter().text(
                screen.center(),
                Align2::CENTER_CENTER,
                format!("Video engine unavailable\n{error}"),
                FontId::proportional(15.0),
                theme.text_secondary(),
            );
            if ui
                .interact(
                    Rect::from_center_size(screen.center() + vec2(0.0, 60.0), vec2(90.0, 34.0)),
                    ui.scope_id().with("player_close"),
                    Sense::click(),
                )
                .clicked()
            {
                return PlayerAction::Close;
            }
            return action;
        }

        // Read live state from mpv.
        let (position, duration, paused) = self
            .engine
            .with(|mpv| {
                (
                    mpv.position_seconds(),
                    mpv.duration_seconds(),
                    mpv.is_paused(),
                )
            })
            .unwrap_or((0.0, 0.0, false));

        if self.controls_visible {
            // Top scrim.
            let top = Rect::from_min_size(screen.min, vec2(screen.width(), 90.0));
            for i in 0..10 {
                let t = i as f32 / 10.0;
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        pos2(top.left(), top.top() + top.height() * t),
                        pos2(top.right(), top.top() + top.height() * (t + 0.1)),
                    ),
                    0.0,
                    with_alpha(Color32::BLACK, ((1.0 - t) * 150.0) as u8),
                );
            }
            ui.painter().text(
                pos2(screen.left() + 24.0, screen.top() + 22.0),
                Align2::LEFT_TOP,
                &self.title,
                FontId::proportional(15.0),
                theme.text_primary(),
            );
            let close_rect = Rect::from_center_size(
                pos2(screen.right() - 32.0, screen.top() + 32.0),
                vec2(34.0, 34.0),
            );
            let close = ui.interact(
                close_rect,
                ui.scope_id().with("player_close_top"),
                Sense::click(),
            );
            if close.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            paint(
                ui.painter(),
                close_rect.shrink(9.0),
                Icon::Close,
                theme.text_primary(),
                1.6,
            );
            if close.clicked() {
                return PlayerAction::Close;
            }

            // Bottom controls.
            let bar = Rect::from_min_size(
                pos2(screen.left() + 24.0, screen.bottom() - 86.0),
                vec2(screen.width() - 48.0, 64.0),
            );
            ui.painter().rect_filled(
                bar,
                radius::XXL,
                with_alpha(Color32::from_rgb(0x14, 0x14, 0x16), 200),
            );

            let play_rect =
                Rect::from_center_size(pos2(bar.left() + 38.0, bar.center().y), vec2(38.0, 38.0));
            let play = ui.interact(play_rect, ui.scope_id().with("player_play"), Sense::click());
            ui.painter().circle_filled(
                play_rect.center(),
                19.0,
                if play.hovered() {
                    theme.accent()
                } else {
                    theme.surface_card()
                },
            );
            paint(
                ui.painter(),
                play_rect.shrink(11.0),
                if paused { Icon::Play } else { Icon::Pause },
                theme.palette().on_secondary,
                1.6,
            );
            if play.clicked() {
                action = PlayerAction::TogglePause;
            }

            // Seek bar.
            let seek_left = bar.left() + 68.0;
            let seek_right = bar.right() - 220.0;
            let seek_y = bar.center().y;
            let seek_rect = Rect::from_min_max(
                pos2(seek_left, seek_y - 10.0),
                pos2(seek_right, seek_y + 10.0),
            );
            let fraction = if duration > 0.0 {
                (position / duration).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            ui.painter().rect_filled(
                Rect::from_center_size(
                    pos2((seek_left + seek_right) * 0.5, seek_y),
                    vec2(seek_right - seek_left, 4.0),
                ),
                2.0,
                with_alpha(Color32::WHITE, 40),
            );
            ui.painter().rect_filled(
                Rect::from_min_size(
                    pos2(seek_left, seek_y - 2.0),
                    vec2((seek_right - seek_left) * fraction, 4.0),
                ),
                2.0,
                theme.accent(),
            );
            ui.painter().circle_filled(
                pos2(seek_left + (seek_right - seek_left) * fraction, seek_y),
                6.0,
                theme.accent(),
            );
            let seek_response = ui.interact(
                seek_rect,
                ui.scope_id().with("player_seek"),
                Sense::click_and_drag(),
            );
            if let Some(pos) = seek_response.interact_pointer_pos() {
                let t = ((pos.x - seek_left) / (seek_right - seek_left)).clamp(0.0, 1.0);
                self.seek_preview = Some(t);
                if seek_response.clicked() || seek_response.drag_stopped() {
                    action = PlayerAction::Seek(t as f64 * duration);
                    self.seek_preview = None;
                }
            }

            ui.painter().text(
                pos2(seek_left, seek_y + 16.0),
                Align2::LEFT_TOP,
                format!("{} / {}", format_time(position), format_time(duration)),
                FontId::proportional(10.5),
                theme.text_muted(),
            );

            // Volume.
            let volume_rect =
                Rect::from_center_size(pos2(bar.right() - 150.0, bar.center().y), vec2(22.0, 22.0));
            paint(
                ui.painter(),
                volume_rect,
                Icon::Volume,
                theme.text_primary(),
                1.4,
            );
            let mut volume = self
                .engine
                .with(|mpv| mpv.get_double("volume").unwrap_or(100.0))
                .unwrap_or(100.0);
            let slider_rect = Rect::from_min_size(
                pos2(bar.right() - 128.0, bar.center().y - 8.0),
                vec2(84.0, 16.0),
            );
            let mut vol_ui = ui.new_child(egui::UiBuilder::new().max_rect(slider_rect));
            if vol_ui
                .add(egui::Slider::new(&mut volume, 0.0..=130.0).show_value(false))
                .changed()
            {
                action = PlayerAction::Volume(volume);
            }

            let fs_rect =
                Rect::from_center_size(pos2(bar.right() - 28.0, bar.center().y), vec2(22.0, 22.0));
            if ui
                .interact(fs_rect, ui.scope_id().with("player_fs"), Sense::click())
                .clicked()
            {
                action = PlayerAction::ToggleFullscreen;
            }
            paint(
                ui.painter(),
                fs_rect,
                Icon::Expand,
                theme.text_primary(),
                1.4,
            );
            if ui.rect_contains_pointer(fs_rect) {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
        }

        // Double-click toggles fullscreen; space toggles pause; Esc closes.
        let backdrop = ui.interact(screen, ui.scope_id().with("player_surface"), Sense::click());
        if backdrop.double_clicked() {
            action = PlayerAction::ToggleFullscreen;
        }
        ui.ctx().input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                action = PlayerAction::Close;
            } else if i.key_pressed(egui::Key::Space) {
                action = PlayerAction::TogglePause;
            }
        });

        let _ = Stroke::NONE;
        action
    }
}

fn format_time(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}
