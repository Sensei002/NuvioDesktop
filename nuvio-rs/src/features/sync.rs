//! Trakt/Simkl/MDBList sync clients.
//!
//! Only the endpoints Nuvio actually uses are implemented. Credentials come
//! from runtime settings (the Kotlin build injected them at compile time).

use serde::{Deserialize, Serialize};

/// Credentials for a tracker integration.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TrackerCredentials {
    pub trakt_client_id: String,
    pub trakt_client_secret: String,
    pub trakt_access_token: Option<String>,
    pub simkl_client_id: String,
    pub simkl_access_token: Option<String>,
    pub mdblist_api_key: Option<String>,
}

impl TrackerCredentials {
    pub fn trakt_ready(&self) -> bool {
        !self.trakt_client_id.trim().is_empty() && self.trakt_access_token.is_some()
    }

    pub fn simkl_ready(&self) -> bool {
        !self.simkl_client_id.trim().is_empty() && self.simkl_access_token.is_some()
    }

    pub fn mdblist_ready(&self) -> bool {
        self.mdblist_api_key
            .as_deref()
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false)
    }
}

/// A scrobble action, matching Trakt's `/scrobble/{action}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrobbleAction {
    Start,
    Pause,
    Stop,
}

impl ScrobbleAction {
    pub fn path(self) -> &'static str {
        match self {
            ScrobbleAction::Start => "start",
            ScrobbleAction::Pause => "pause",
            ScrobbleAction::Stop => "stop",
        }
    }
}

/// Body sent to Trakt when scrobbling.
#[derive(Debug, Clone, Serialize)]
pub struct ScrobbleBody<'a> {
    pub progress: f32,
    pub movie: Option<TraktMovie<'a>>,
    pub episode: Option<TraktEpisode<'a>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TraktMovie<'a> {
    pub ids: TraktIds<'a>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TraktEpisode<'a> {
    pub season: u32,
    pub number: u32,
    pub ids: TraktIds<'a>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TraktIds<'a> {
    pub trakt: Option<u64>,
    pub imdb: Option<&'a str>,
    pub tmdb: Option<u64>,
}

pub struct TraktClient {
    agent: ureq::Agent,
    client_id: String,
    access_token: Option<String>,
}

impl TraktClient {
    pub fn new(client_id: &str, access_token: Option<String>) -> Self {
        Self {
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(20)))
                .build()
                .new_agent(),
            client_id: client_id.to_string(),
            access_token,
        }
    }

    fn headers<B>(&self, request: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        let request = request
            .header("trakt-api-version", "2")
            .header("trakt-api-key", &self.client_id)
            .header("Content-Type", "application/json");
        match &self.access_token {
            Some(token) => request.header("Authorization", format!("Bearer {token}")),
            None => request,
        }
    }

    pub fn scrobble(&self, action: ScrobbleAction, body: &ScrobbleBody<'_>) -> Result<(), String> {
        let url = format!("https://api.trakt.tv/scrobble/{}", action.path());
        let request = self.headers(self.agent.post(&url));
        let json = serde_json::to_string(body).map_err(|e| e.to_string())?;
        request
            .send(json.as_str())
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub fn fetch_watchlist(&self) -> Result<Vec<TraktWatchlistItem>, String> {
        let url = "https://api.trakt.tv/sync/watchlist";
        let response = self
            .headers(self.agent.get(url))
            .call()
            .map_err(|e| e.to_string())?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TraktWatchlistItem {
    pub rank: u64,
    pub id: u64,
    pub r#type: String,
    pub movie: Option<TraktMedia>,
    pub show: Option<TraktMedia>,
    pub episode: Option<TraktEpisodeInfo>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TraktMedia {
    pub title: String,
    pub year: Option<u32>,
    pub ids: TraktMediaIds,
    pub images: Option<TraktImages>,
    pub overview: Option<String>,
    pub rating: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TraktMediaIds {
    pub trakt: Option<u64>,
    pub slug: Option<String>,
    pub imdb: Option<String>,
    pub tmdb: Option<u64>,
    pub tvdb: Option<u64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TraktImages {
    pub poster: Option<Vec<String>>,
    pub fanart: Option<Vec<String>>,
    pub logo: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TraktEpisodeInfo {
    pub season: u32,
    pub number: u32,
    pub title: Option<String>,
}

impl TraktWatchlistItem {
    /// The best poster URL for this item.
    pub fn poster(&self) -> Option<&str> {
        self.media()
            .and_then(|m| m.images.as_ref())
            .and_then(|i| i.poster.as_ref())
            .and_then(|p| p.first())
            .map(String::as_str)
    }

    pub fn media(&self) -> Option<&TraktMedia> {
        self.movie.as_ref().or(self.show.as_ref())
    }

    pub fn title(&self) -> &str {
        self.media().map(|m| m.title.as_str()).unwrap_or("")
    }

    pub fn imdb_id(&self) -> Option<&str> {
        self.media().and_then(|m| m.ids.imdb.as_deref())
    }
}

/// Simkl client (watchlist + scrobble).
pub struct SimklClient {
    agent: ureq::Agent,
    client_id: String,
    access_token: Option<String>,
}

impl SimklClient {
    pub fn new(client_id: &str, access_token: Option<String>) -> Self {
        Self {
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(20)))
                .build()
                .new_agent(),
            client_id: client_id.to_string(),
            access_token,
        }
    }

    fn auth_header<B>(&self, request: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        let request = request.header("simkl-api-key", &self.client_id);
        match &self.access_token {
            Some(token) => request.header("Authorization", format!("Bearer {token}")),
            None => request,
        }
    }

    pub fn fetch_watchlist(&self) -> Result<Vec<SimklItem>, String> {
        let url = "https://api.simkl.com/sync/all-items/?extended=full";
        let response = self
            .auth_header(self.agent.get(url))
            .call()
            .map_err(|e| e.to_string())?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| e.to_string())?;
        let parsed: SimklAllItems = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        Ok(parsed.movies.into_iter().chain(parsed.shows).collect())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct SimklAllItems {
    movies: Vec<SimklItem>,
    shows: Vec<SimklItem>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SimklItem {
    pub title: String,
    pub year: Option<u32>,
    pub ids: SimklIds,
    pub poster: Option<String>,
    #[serde(rename = "type")]
    pub media_type: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SimklIds {
    pub simkl: Option<u64>,
    pub imdb: Option<String>,
    pub tmdb: Option<u64>,
}

/// MDBList client.
pub struct MdbListClient {
    agent: ureq::Agent,
    api_key: String,
}

impl MdbListClient {
    pub fn new(api_key: &str) -> Self {
        Self {
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(20)))
                .build()
                .new_agent(),
            api_key: api_key.to_string(),
        }
    }

    pub fn fetch_list(&self, list_slug: &str) -> Result<Vec<MdbListItem>, String> {
        let url = format!(
            "https://api.mdblist.com/lists/{list_slug}/items/?apikey={}",
            self.api_key
        );
        let response = self.agent.get(&url).call().map_err(|e| e.to_string())?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MdbListItem {
    pub title: String,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<u64>,
    pub poster: Option<String>,
    pub r#type: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readiness_flags() {
        let mut creds = TrackerCredentials::default();
        assert!(!creds.trakt_ready());
        creds.trakt_client_id = "id".into();
        creds.trakt_access_token = Some("token".into());
        assert!(creds.trakt_ready());
        assert!(!creds.simkl_ready());
        creds.simkl_client_id = "sid".into();
        creds.simkl_access_token = Some("t".into());
        assert!(creds.simkl_ready());
        creds.mdblist_api_key = Some("key".into());
        assert!(creds.mdblist_ready());
    }

    #[test]
    fn scrobble_action_paths() {
        assert_eq!(ScrobbleAction::Start.path(), "start");
        assert_eq!(ScrobbleAction::Stop.path(), "stop");
    }

    #[test]
    fn watchlist_parses() {
        let json = r#"[{
            "rank": 1, "id": 42, "type": "movie",
            "movie": {
                "title": "Alien",
                "year": 1979,
                "ids": {"trakt": 1, "slug": "alien-1979", "imdb": "tt0078748", "tmdb": 348},
                "images": {"poster": ["https://x/p.jpg"]}
            }
        }]"#;
        let items: Vec<TraktWatchlistItem> = serde_json::from_str(json).unwrap();
        assert_eq!(items[0].title(), "Alien");
        assert_eq!(items[0].imdb_id(), Some("tt0078748"));
        assert_eq!(items[0].poster(), Some("https://x/p.jpg"));
    }
}
