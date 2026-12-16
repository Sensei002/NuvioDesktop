//! Calendar screen: month grid of upcoming episode releases.
//! Ported from `features/calendar`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::calendar::CalendarState;
use crate::features::i18n::Translator;
use chrono::Datelike;
use eframe::egui::{Align2, Color32, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Default)]
pub struct CalendarScreen {
    pub state: CalendarState,
    pub selected_day: Option<chrono::NaiveDate>,
}

pub struct CalendarAction {
    pub open_series: Option<String>,
    pub refresh: bool,
}

impl CalendarScreen {
    pub fn ui(&mut self, ui: &mut Ui, theme: &ResolvedTheme, tr: &Translator) -> CalendarAction {
        let mut action = CalendarAction {
            open_series: None,
            refresh: false,
        };
        if self.state.year == 0 {
            self.state = CalendarState::today();
        }
        let screen = ui.max_rect();

        ui.painter().text(
            pos2(screen.left(), screen.top() + 8.0),
            Align2::LEFT_TOP,
            tr.t("calendar_title"),
            FontId::proportional(22.0),
            theme.text_primary(),
        );

        // Month navigation.
        let prev_rect = Rect::from_min_size(
            pos2(screen.right() - 196.0, screen.top() + 6.0),
            vec2(30.0, 30.0),
        );
        let next_rect = Rect::from_min_size(
            pos2(screen.right() - 84.0, screen.top() + 6.0),
            vec2(30.0, 30.0),
        );
        let refresh_rect = Rect::from_min_size(
            pos2(screen.right() - 44.0, screen.top() + 6.0),
            vec2(30.0, 30.0),
        );
        for (rect, icon) in [
            (prev_rect, crate::ui::icons::Icon::ChevronLeft),
            (next_rect, crate::ui::icons::Icon::ChevronRight),
            (refresh_rect, crate::ui::icons::Icon::Refresh),
        ] {
            let response = ui.interact(
                rect,
                ui.scope_id().with(("cal_btn", rect.left() as i32)),
                Sense::click(),
            );
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter()
                    .rect_filled(rect, radius::LG, theme.surface_card());
            }
            crate::ui::icons::paint(
                ui.painter(),
                rect.shrink(8.0),
                icon,
                theme.text_secondary(),
                1.5,
            );
            if response.clicked() {
                match icon {
                    crate::ui::icons::Icon::ChevronLeft => self.state.previous_month(),
                    crate::ui::icons::Icon::ChevronRight => self.state.next_month(),
                    _ => action.refresh = true,
                }
            }
        }
        ui.painter().text(
            pos2(screen.right() - 150.0, screen.top() + 21.0),
            Align2::CENTER_CENTER,
            self.state.month_label(),
            FontId::proportional(13.0),
            theme.text_primary(),
        );

        let grid_top = screen.top() + 52.0;
        let grid_width = (screen.width() - 8.0).min(880.0);
        let cell_width = grid_width / 7.0;
        let cell_height = ((screen.height() - grid_top - 20.0) / 6.0).clamp(58.0, 96.0);

        // Weekday headers.
        let start_date = chrono::NaiveDate::from_ymd_opt(self.state.year, self.state.month, 1);
        let Some(start_date) = start_date else {
            return action;
        };
        let first_weekday = start_date.weekday().num_days_from_monday() as usize;
        for (index, day) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .enumerate()
        {
            ui.painter().text(
                pos2(
                    screen.left() + index as f32 * cell_width + cell_width * 0.5,
                    grid_top - 6.0,
                ),
                Align2::CENTER_BOTTOM,
                day[..2].to_string(),
                FontId::proportional(10.5),
                theme.text_muted(),
            );
        }

        let days_in_month = days_in_month(self.state.year, self.state.month);
        let grid = self.state.month_grid();
        let today = chrono::Local::now().date_naive();

        for (index, _) in self.state.month_grid().iter().enumerate() {
            let _ = index;
        }

        for day in 1..=days_in_month {
            let slot = first_weekday + day as usize - 1;
            let col = slot % 7;
            let row = slot / 7;
            if row >= 6 {
                break;
            }
            let date = chrono::NaiveDate::from_ymd_opt(self.state.year, self.state.month, day);
            let Some(date) = date else { continue };
            let rect = Rect::from_min_size(
                pos2(
                    screen.left() + col as f32 * cell_width + 2.0,
                    grid_top + row as f32 * cell_height + 2.0,
                ),
                vec2(cell_width - 4.0, cell_height - 4.0),
            );
            let is_today = date == today;
            let entries: Vec<&crate::features::calendar::CalendarEntry> = grid
                .iter()
                .find(|(d, _)| *d == date)
                .map(|(_, items)| items.clone())
                .unwrap_or_default();
            let response = ui.interact(rect, ui.scope_id().with(("cal_day", day)), Sense::click());
            let fill = if is_today {
                crate::ui::with_alpha(theme.accent(), 40)
            } else if response.hovered() {
                crate::ui::with_alpha(Color32::WHITE, 10)
            } else {
                theme.surface_card()
            };
            ui.painter().rect_filled(rect, radius::LG, fill);
            if !entries.is_empty() {
                ui.painter().circle_filled(
                    rect.right_top() + vec2(-10.0, 10.0),
                    3.0,
                    theme.accent(),
                );
            }
            ui.painter().text(
                pos2(rect.left() + 8.0, rect.top() + 6.0),
                Align2::LEFT_TOP,
                day.to_string(),
                FontId::proportional(11.5),
                if is_today {
                    theme.accent()
                } else {
                    theme.text_secondary()
                },
            );
            let max_lines = ((cell_height - 30.0) / 14.0).max(0.0) as usize;
            for (i, entry) in entries.iter().take(max_lines).enumerate() {
                let text: String = clip(&entry.series_name, (cell_width / 6.0) as usize);
                ui.painter().text(
                    pos2(rect.left() + 6.0, rect.top() + 24.0 + i as f32 * 13.0),
                    Align2::LEFT_TOP,
                    text,
                    FontId::proportional(9.5),
                    theme.text_muted(),
                );
            }
            if response.clicked() {
                self.selected_day = Some(date);
            }
            if let Some((_, items)) = grid.iter().find(|(d, _)| *d == date) {
                if let Some(first) = items.first() {
                    if response.double_clicked() {
                        action.open_series = Some(first.series_id.clone());
                    }
                }
            }
        }

        // Day detail list at the bottom.
        if let Some(day) = self.selected_day {
            let detail_top = screen.bottom() - 120.0;
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(screen.left(), detail_top), screen.max),
                radius::XL,
                theme.surface(),
            );
            if let Some((_, items)) = grid.iter().find(|(d, _)| *d == day) {
                ui.painter().text(
                    pos2(screen.left() + 14.0, detail_top + 10.0),
                    Align2::LEFT_TOP,
                    day.format("%A, %d %B").to_string(),
                    FontId::proportional(12.5),
                    theme.text_primary(),
                );
                let mut y = detail_top + 34.0;
                for entry in items.iter().take(3) {
                    let row = Rect::from_min_size(
                        pos2(screen.left() + 14.0, y),
                        vec2(screen.width() - 28.0, 24.0),
                    );
                    let resp = ui.interact(
                        row,
                        ui.scope_id().with(("cal_entry", y as i32)),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().text(
                        row.left_center(),
                        Align2::LEFT_CENTER,
                        format!(
                            "{} · {} · {}",
                            entry.series_name,
                            entry.label(),
                            entry.episode_title.clone().unwrap_or_default()
                        ),
                        FontId::proportional(11.0),
                        theme.text_secondary(),
                    );
                    if resp.clicked() {
                        action.open_series = Some(entry.series_id.clone());
                    }
                    y += 24.0;
                }
            }
        }

        action
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first = chrono::NaiveDate::from_ymd_opt(year, month, 1);
    let next = chrono::NaiveDate::from_ymd_opt(next_year, next_month, 1);
    match (first, next) {
        (Some(first), Some(next)) => (next - first).num_days() as u32,
        _ => 30,
    }
}

fn clip(text: &str, limit: usize) -> String {
    if limit == 0 {
        return String::new();
    }
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        text.chars()
            .take(limit.saturating_sub(1))
            .collect::<String>()
            + "…"
    }
}
