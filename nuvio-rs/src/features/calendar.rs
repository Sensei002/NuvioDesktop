//! Release calendar. Built from the meta details of tracked series.
//! Ported from `features/calendar`.

use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalendarViewMode {
    #[default]
    Month,
    Week,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CalendarEntry {
    pub series_id: String,
    pub series_name: String,
    pub poster: Option<String>,
    pub season: u32,
    pub episode: u32,
    pub episode_title: Option<String>,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub released: String,
}

impl CalendarEntry {
    pub fn date(&self) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(&self.released, "%Y-%m-%d").ok()
    }

    pub fn label(&self) -> String {
        format!("S{:02}E{:02}", self.season, self.episode)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CalendarState {
    pub entries: Vec<CalendarEntry>,
    pub view: CalendarViewMode,
    /// Anchor month (year, month).
    pub year: i32,
    pub month: u32,
}

impl CalendarState {
    pub fn today() -> Self {
        let now = Local::now();
        Self {
            entries: Vec::new(),
            view: CalendarViewMode::Month,
            year: now.year(),
            month: now.month(),
        }
    }

    pub fn set_entries(&mut self, mut entries: Vec<CalendarEntry>) {
        entries.sort_by(|a, b| a.released.cmp(&b.released));
        self.entries = entries;
    }

    /// Entries grouped per day for the given month grid, oldest first.
    pub fn month_grid(&self) -> Vec<(NaiveDate, Vec<&CalendarEntry>)> {
        let mut days: Vec<(NaiveDate, Vec<&CalendarEntry>)> = Vec::new();
        for entry in &self.entries {
            let Some(date) = entry.date() else { continue };
            if date.year() != self.year || date.month() != self.month {
                continue;
            }
            match days.last_mut() {
                Some((last, items)) if *last == date => items.push(entry),
                _ => days.push((date, vec![entry])),
            }
        }
        days
    }

    /// Entries released in the next `days` days (inclusive of today).
    pub fn upcoming(&self, days: i64) -> Vec<&CalendarEntry> {
        let today = Local::now().date_naive();
        let limit = today + chrono::Duration::days(days);
        self.entries
            .iter()
            .filter(|e| e.date().map(|d| d >= today && d <= limit).unwrap_or(false))
            .collect()
    }

    pub fn previous_month(&mut self) {
        if self.month == 1 {
            self.month = 12;
            self.year -= 1;
        } else {
            self.month -= 1;
        }
    }

    pub fn next_month(&mut self) {
        if self.month == 12 {
            self.month = 1;
            self.year += 1;
        } else {
            self.month += 1;
        }
    }

    pub fn month_label(&self) -> String {
        const MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let name = MONTHS
            .get(self.month.saturating_sub(1) as usize)
            .copied()
            .unwrap_or("");
        format!("{name} {}", self.year)
    }
}

/// Build calendar entries from the video lists of tracked series.
pub fn entries_from_series(
    series: impl IntoIterator<
        Item = (
            String,
            String,
            Option<String>,
            Vec<crate::features::meta::MetaVideo>,
        ),
    >,
) -> Vec<CalendarEntry> {
    let mut out = Vec::new();
    for (series_id, series_name, poster, videos) in series {
        for video in videos {
            let Some(released) = video.released.clone() else {
                continue;
            };
            let Some(season) = video.season else { continue };
            let Some(episode) = video.episode else {
                continue;
            };
            out.push(CalendarEntry {
                series_id: series_id.clone(),
                series_name: series_name.clone(),
                poster: poster.clone(),
                season,
                episode,
                episode_title: video.title.clone(),
                released,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(date: &str, season: u32, episode: u32) -> CalendarEntry {
        CalendarEntry {
            series_id: "tt1".into(),
            series_name: "Show".into(),
            season,
            episode,
            released: date.into(),
            ..Default::default()
        }
    }

    #[test]
    fn label_pads_numbers() {
        assert_eq!(entry("2026-01-01", 1, 2).label(), "S01E02");
    }

    #[test]
    fn month_grid_filters() {
        let mut state = CalendarState {
            year: 2026,
            month: 1,
            ..Default::default()
        };
        state.set_entries(vec![
            entry("2026-01-05", 1, 1),
            entry("2026-01-05", 1, 2),
            entry("2026-02-01", 1, 3),
        ]);
        let grid = state.month_grid();
        assert_eq!(grid.len(), 1);
        assert_eq!(grid[0].1.len(), 2);
    }

    #[test]
    fn month_navigation_wraps() {
        let mut state = CalendarState {
            year: 2026,
            month: 1,
            ..Default::default()
        };
        state.previous_month();
        assert_eq!((state.year, state.month), (2025, 12));
        state.next_month();
        assert_eq!((state.year, state.month), (2026, 1));
    }

    #[test]
    fn month_label_formats() {
        let state = CalendarState {
            year: 2026,
            month: 3,
            ..Default::default()
        };
        assert_eq!(state.month_label(), "March 2026");
    }

    #[test]
    fn invalid_dates_are_skipped() {
        let mut state = CalendarState {
            year: 2026,
            month: 1,
            ..Default::default()
        };
        state.set_entries(vec![entry("not-a-date", 1, 1)]);
        assert!(state.month_grid().is_empty());
    }
}
