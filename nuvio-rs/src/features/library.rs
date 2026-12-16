//! Library and watch-progress models, ported from `features/library` and
//! `features/watchprogress`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySourceMode {
    #[default]
    Local,
    Trakt,
    Simkl,
    MdbList,
}

impl LibrarySourceMode {
    pub fn label(self) -> &'static str {
        match self {
            LibrarySourceMode::Local => "Local",
            LibrarySourceMode::Trakt => "Trakt",
            LibrarySourceMode::Simkl => "Simkl",
            LibrarySourceMode::MdbList => "MDBList",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySection {
    #[default]
    Watchlist,
    Watching,
    Finished,
}

impl LibrarySection {
    pub const ALL: [LibrarySection; 3] = [
        LibrarySection::Watchlist,
        LibrarySection::Watching,
        LibrarySection::Finished,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LibrarySection::Watchlist => "Watchlist",
            LibrarySection::Watching => "Watching",
            LibrarySection::Finished => "Finished",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySortOption {
    #[default]
    RecentlyAdded,
    NameAsc,
    NameDesc,
    ReleaseDate,
    Rating,
}

impl LibrarySortOption {
    pub const ALL: [LibrarySortOption; 5] = [
        LibrarySortOption::RecentlyAdded,
        LibrarySortOption::NameAsc,
        LibrarySortOption::NameDesc,
        LibrarySortOption::ReleaseDate,
        LibrarySortOption::Rating,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LibrarySortOption::RecentlyAdded => "Recently added",
            LibrarySortOption::NameAsc => "Name (A–Z)",
            LibrarySortOption::NameDesc => "Name (Z–A)",
            LibrarySortOption::ReleaseDate => "Release date",
            LibrarySortOption::Rating => "Rating",
        }
    }
}

/// An entry saved to the user's local library.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LibraryItem {
    /// `type:id` stable key.
    pub key: String,
    pub id: String,
    pub media_type: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    pub release_info: Option<String>,
    pub imdb_rating: Option<String>,
    pub section: LibrarySection,
    pub added_at_epoch_ms: u64,
    pub updated_at_epoch_ms: u64,
}

impl LibraryItem {
    pub fn matches(&self, query: &str) -> bool {
        if query.trim().is_empty() {
            return true;
        }
        self.name.to_lowercase().contains(&query.to_lowercase())
    }
}

/// Watch progress for a single video (episode or movie).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WatchProgressEntry {
    pub video_id: String,
    pub parent_meta_id: String,
    pub parent_meta_type: String,
    pub title: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub episode_title: Option<String>,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub updated_at_epoch_ms: u64,
}

impl WatchProgressEntry {
    /// Fractional progress in 0..=1.
    pub fn progress_fraction(&self) -> f32 {
        if self.duration_ms == 0 {
            0.0
        } else {
            (self.position_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
        }
    }

    /// Whether the entry is resumable (started but neither near-zero nor done).
    pub fn is_resumable(&self) -> bool {
        let f = self.progress_fraction();
        (0.01..0.95).contains(&f)
    }

    pub fn is_finished(&self) -> bool {
        self.progress_fraction() >= 0.95
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_fraction_clamps() {
        let mut e = WatchProgressEntry {
            duration_ms: 1000,
            position_ms: 1500,
            ..Default::default()
        };
        assert_eq!(e.progress_fraction(), 1.0);
        e.position_ms = 500;
        assert!(e.is_resumable());
        e.position_ms = 990;
        assert!(e.is_finished());
        assert!(!e.is_resumable());
    }

    #[test]
    fn library_item_matches_case_insensitive() {
        let item = LibraryItem {
            name: "The Matrix".into(),
            ..Default::default()
        };
        assert!(item.matches("matrix"));
        assert!(!item.matches("zodiac"));
    }
}
