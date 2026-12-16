//! Stream DTOs, ported from `features/streams/StreamModels.kt`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StreamResponse {
    pub streams: Vec<Stream>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Stream {
    pub name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub external_url: Option<String>,
    pub info_hash: Option<String>,
    pub file_idx: Option<u32>,
    pub behavior_hints: StreamBehaviorHints,
    pub logo: Option<String>,
    /// Sidecar subtitle tracks advertised by the addon.
    #[serde(default)]
    pub subtitles: Vec<StreamSubtitle>,
}

/// A subtitle track returned alongside a stream.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StreamSubtitle {
    pub url: String,
    pub language: String,
    pub name: Option<String>,
    #[serde(default)]
    pub headers: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct StreamBehaviorHints {
    pub binge_group: Option<String>,
    pub not_web_ready: bool,
    pub proxy_headers: std::collections::HashMap<String, String>,
    pub filename: Option<String>,
}

impl Stream {
    pub fn is_external(&self) -> bool {
        self.external_url.is_some()
    }

    /// A human readable primary label ("1080p", "Provider", ...).
    pub fn primary_name(&self) -> &str {
        self.name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or(self.title.as_deref())
            .unwrap_or("Stream")
    }

    pub fn subtitle(&self) -> &str {
        self.description
            .as_deref()
            .or(self.title.as_deref())
            .unwrap_or("")
    }
}

/// Aggregated streams from one addon, matching `StreamGroup` in Kotlin.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StreamGroup {
    pub addon_id: String,
    pub addon_name: String,
    pub streams: Vec<Stream>,
}

/// Persisted stream link cache entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CachedStreamLink {
    pub url: String,
    pub expires_at_epoch_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stream_payload() {
        let json = r#"{"streams":[
            {"name":"Provider","title":"1080p","url":"https://x/y.mkv","behaviorHints":{"bingeGroup":"g","notWebReady":false}},
            {"name":"Open","externalUrl":"https://example.com"}
        ]}"#;
        let response: StreamResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.streams.len(), 2);
        assert_eq!(response.streams[0].primary_name(), "Provider");
        assert!(response.streams[1].is_external());
        assert_eq!(
            response.streams[0].behavior_hints.binge_group.as_deref(),
            Some("g")
        );
    }
}
