//! Full meta details, including episodes. Ported from `MetaDetails` in the
//! Kotlin `features/details` package.

use serde::{Deserialize, Serialize};

/// A single video entry (episode for series, the movie itself for movies).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct MetaVideo {
    pub id: String,
    pub title: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub released: Option<String>,
    pub overview: Option<String>,
    pub thumbnail: Option<String>,
    pub available: Option<bool>,
}

/// A stream attached to a video by an addon (rare, but part of the protocol).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MetaVideoStream {
    pub url: Option<String>,
    pub title: Option<String>,
}

/// The full meta object returned by `/meta`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct MetaDetails {
    pub id: String,
    pub r#type: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    pub description: Option<String>,
    pub release_info: Option<String>,
    pub imdb_rating: Option<String>,
    pub genres: Vec<String>,
    pub runtime: Option<String>,
    pub status: Option<String>,
    pub videos: Vec<MetaVideo>,
    pub cast: Vec<String>,
    pub director: Vec<String>,
    pub writer: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MetaResponse {
    pub meta: Option<MetaDetails>,
}

impl MetaDetails {
    /// Episodes for a specific season, sorted.
    pub fn season_episodes(&self, season: u32) -> Vec<&MetaVideo> {
        let mut episodes: Vec<&MetaVideo> = self
            .videos
            .iter()
            .filter(|v| v.season == Some(season))
            .collect();
        episodes.sort_by_key(|v| v.episode.unwrap_or(0));
        episodes
    }

    /// All seasons with at least one episode, ascending.
    pub fn seasons(&self) -> Vec<u32> {
        let mut seasons: Vec<u32> = self
            .videos
            .iter()
            .filter_map(|v| v.season)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        seasons.sort_unstable();
        seasons
    }

    /// The episode following `season`/`episode`.
    pub fn next_episode(&self, season: u32, episode: u32) -> Option<&MetaVideo> {
        let mut sorted: Vec<&MetaVideo> = self.videos.iter().collect();
        sorted.sort_by_key(|v| (v.season.unwrap_or(0), v.episode.unwrap_or(0)));
        sorted
            .into_iter()
            .find(|v| (v.season.unwrap_or(0), v.episode.unwrap_or(0)) > (season, episode))
    }

    /// First episode of a series (or the movie video id for movies).
    pub fn default_video_id(&self) -> Option<&str> {
        if self.r#type == "movie" {
            return self
                .videos
                .first()
                .map(|v| v.id.as_str())
                .or(Some(&self.id));
        }
        let mut sorted: Vec<&MetaVideo> = self.videos.iter().collect();
        sorted.sort_by_key(|v| (v.season.unwrap_or(0), v.episode.unwrap_or(0)));
        sorted.first().map(|v| v.id.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series() -> MetaDetails {
        MetaDetails {
            id: "tt1".into(),
            r#type: "series".into(),
            name: "Show".into(),
            videos: vec![
                MetaVideo {
                    id: "s1e2".into(),
                    season: Some(1),
                    episode: Some(2),
                    ..Default::default()
                },
                MetaVideo {
                    id: "s1e1".into(),
                    season: Some(1),
                    episode: Some(1),
                    ..Default::default()
                },
                MetaVideo {
                    id: "s2e1".into(),
                    season: Some(2),
                    episode: Some(1),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn seasons_are_sorted_and_unique() {
        assert_eq!(series().seasons(), vec![1, 2]);
    }

    #[test]
    fn episodes_are_sorted() {
        let meta = series();
        let eps = meta.season_episodes(1);
        assert_eq!(eps.len(), 2);
        assert_eq!(eps[0].id, "s1e1");
        assert_eq!(eps[1].id, "s1e2");
    }

    #[test]
    fn next_episode_crosses_seasons() {
        let meta = series();
        assert_eq!(meta.next_episode(1, 2).unwrap().id, "s2e1");
        assert!(meta.next_episode(2, 1).is_none());
    }

    #[test]
    fn default_video_is_first_episode() {
        assert_eq!(series().default_video_id(), Some("s1e1"));
    }

    #[test]
    fn movie_defaults_to_own_id() {
        let movie = MetaDetails {
            id: "tt9".into(),
            r#type: "movie".into(),
            name: "Film".into(),
            ..Default::default()
        };
        assert_eq!(movie.default_video_id(), Some("tt9"));
    }
}
