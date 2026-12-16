//! Stremio addon protocol models and transport.
//!
//! Ported from `features/addons/AddonModels.kt`, `AddonManifestParser.kt` and
//! `AddonTransportUrls.kt`. Nuvio speaks the open Stremio addon protocol, so
//! this layer is desktop-agnostic and fully testable on CI without a display.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub logo: Option<String>,
    pub resources: Vec<AddonResource>,
    pub types: Vec<String>,
    pub id_prefixes: Vec<String>,
    pub catalogs: Vec<AddonCatalog>,
    pub behavior_hints: AddonBehaviorHints,
    /// Where this manifest was fetched from. Not part of the wire format.
    #[serde(skip)]
    pub transport_url: String,
}

impl AddonManifest {
    pub fn supports_resource(&self, name: &str, media_type: &str, id: &str) -> bool {
        self.resources.iter().any(|resource| {
            resource.name == name
                && resource.types.iter().any(|t| t == media_type)
                && (resource.id_prefixes.is_empty()
                    || resource.id_prefixes.iter().any(|p| id.starts_with(p)))
        })
    }

    pub fn is_tracking_addon(&self) -> bool {
        self.resources
            .iter()
            .any(|r| r.name == "player" || r.name == "library")
    }

    /// The display name for the addon in the sidebar/lists.
    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            self.id.as_str()
        } else {
            self.name.as_str()
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AddonResource {
    pub name: String,
    pub types: Vec<String>,
    pub id_prefixes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonCatalog {
    pub r#type: String,
    pub id: String,
    pub name: String,
    pub extra: Vec<AddonExtraProperty>,
}

impl AddonCatalog {
    pub fn supports_search(&self) -> bool {
        self.extra.iter().any(|e| e.name == "search")
    }

    pub fn supports_skip(&self) -> bool {
        self.extra.iter().any(|e| e.name == "skip")
    }

    pub fn genres(&self) -> Vec<String> {
        self.extra
            .iter()
            .find(|e| e.name == "genre")
            .map(|e| e.options.clone())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonExtraProperty {
    pub name: String,
    pub is_required: bool,
    pub options: Vec<String>,
    pub options_limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct AddonBehaviorHints {
    pub configurable: bool,
    pub configuration_required: bool,
    pub adult: bool,
    pub p2p: bool,
}

/// A manifest registered by the user, together with cached state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ManagedAddon {
    pub manifest_url: String,
    pub manifest: Option<AddonManifest>,
    pub user_set_name: Option<String>,
    pub enabled: bool,
    #[serde(skip)]
    pub refreshing: bool,
    #[serde(skip)]
    pub error: Option<String>,
}

impl Default for ManagedAddon {
    fn default() -> Self {
        Self {
            manifest_url: String::new(),
            manifest: None,
            user_set_name: None,
            enabled: true,
            refreshing: false,
            error: None,
        }
    }
}

impl ManagedAddon {
    pub fn is_active(&self) -> bool {
        self.enabled && self.manifest.is_some()
    }

    pub fn display_title(&self) -> String {
        if let Some(name) = self.user_set_name.as_deref() {
            if !name.trim().is_empty()
                && Some(name) != self.manifest.as_ref().map(|m| m.name.as_str())
            {
                return name.to_string();
            }
        }
        if let Some(manifest) = &self.manifest {
            return manifest.display_name().to_string();
        }
        self.manifest_url
            .split('?')
            .next()
            .unwrap_or_default()
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("Addon")
            .to_string()
    }
}

/// A catalog returned by an addon's `/catalog` endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CatalogResponse {
    pub metas: Vec<MetaPreview>,
}

/// A minimal meta preview (poster/banner/logo/name).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct MetaPreview {
    pub id: String,
    pub r#type: String,
    pub name: String,
    pub poster: Option<String>,
    pub poster_shape: String,
    pub banner: Option<String>,
    pub logo: Option<String>,
    pub background: Option<String>,
    pub description: Option<String>,
    pub release_info: Option<String>,
    pub imdb_rating: Option<String>,
    pub genres: Vec<String>,
    pub runtime: Option<String>,
}

impl MetaPreview {
    pub fn stable_key(&self) -> String {
        format!("{}:{}", self.r#type, self.id)
    }

    pub fn is_landscape(&self) -> bool {
        self.poster_shape.eq_ignore_ascii_case("landscape")
    }

    /// Prefer the landscape/background art for hero/backdrops.
    pub fn hero_image(&self) -> Option<&str> {
        self.background
            .as_deref()
            .or(self.banner.as_deref())
            .or(self.poster.as_deref())
    }

    pub fn poster_image(&self) -> Option<&str> {
        self.poster.as_deref().or(self.logo.as_deref())
    }
}

/// Errors produced by addon operations.
#[derive(Debug, thiserror::Error)]
pub enum AddonError {
    #[error("invalid manifest url: {0}")]
    InvalidUrl(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("invalid manifest: {0}")]
    InvalidManifest(String),
    #[error("catalog not found")]
    CatalogNotFound,
}

/// Collection of helpers for turning manifests into concrete URLs.
pub mod transport {
    /// Normalise a user-entered manifest URL: ensure a `manifest.json` suffix.
    pub fn normalize_manifest_url(input: &str) -> Result<String, super::AddonError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(super::AddonError::InvalidUrl(input.to_string()));
        }
        let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else {
            format!("https://{trimmed}")
        };
        let mut parsed = url_base(&with_scheme)?;
        if !parsed.trim_end_matches('/').ends_with("manifest.json") {
            parsed = format!("{}/manifest.json", parsed.trim_end_matches('/'));
        }
        Ok(parsed)
    }

    fn url_base(url: &str) -> Result<String, super::AddonError> {
        let ok = url.starts_with("http://") || url.starts_with("https://");
        if !ok || url.len() < 9 {
            return Err(super::AddonError::InvalidUrl(url.to_string()));
        }
        Ok(url.to_string())
    }

    /// Build `/catalog/{type}/{id}/{extra}.json`.
    pub fn catalog_url(
        manifest_url: &str,
        media_type: &str,
        catalog_id: &str,
        extra: &str,
    ) -> String {
        let base = manifest_url
            .trim_end_matches("manifest.json")
            .trim_end_matches('/');
        if extra.is_empty() {
            format!("{base}/catalog/{media_type}/{catalog_id}.json")
        } else {
            format!("{base}/catalog/{media_type}/{catalog_id}/{extra}.json")
        }
    }

    /// Build `/meta/{type}/{id}.json`.
    pub fn meta_url(manifest_url: &str, media_type: &str, id: &str) -> String {
        let base = manifest_url
            .trim_end_matches("manifest.json")
            .trim_end_matches('/');
        format!("{base}/meta/{media_type}/{id}.json")
    }

    /// Build `/stream/{type}/{id}.json`.
    pub fn stream_url(manifest_url: &str, media_type: &str, id: &str) -> String {
        let base = manifest_url
            .trim_end_matches("manifest.json")
            .trim_end_matches('/');
        format!("{base}/stream/{media_type}/{id}.json")
    }

    /// Encode a search extra component.
    pub fn search_extra(query: &str) -> String {
        let encoded: String =
            percent_encoding::utf8_percent_encode(query, percent_encoding::NON_ALPHANUMERIC)
                .to_string();
        format!("search={encoded}")
    }
}

/// HTTP client wrapper used to talk to addons.
pub struct AddonClient {
    agent: ureq::Agent,
}

impl AddonClient {
    pub fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(30)))
            .user_agent("NuvioDesktop-RS/1.0")
            .build();
        Self {
            agent: config.new_agent(),
        }
    }

    fn get_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T, AddonError> {
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|e| AddonError::Network(e.to_string()))?;
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| AddonError::Network(e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| AddonError::InvalidManifest(e.to_string()))
    }

    pub fn fetch_manifest(&self, manifest_url: &str) -> Result<AddonManifest, AddonError> {
        let mut manifest: AddonManifest = self.get_json(manifest_url)?;
        manifest.transport_url = manifest_url.to_string();
        Ok(manifest)
    }

    pub fn fetch_catalog(
        &self,
        manifest_url: &str,
        media_type: &str,
        catalog_id: &str,
        extra: &str,
    ) -> Result<CatalogResponse, AddonError> {
        self.get_json(&transport::catalog_url(
            manifest_url,
            media_type,
            catalog_id,
            extra,
        ))
    }

    pub fn fetch_streams(
        &self,
        manifest_url: &str,
        media_type: &str,
        id: &str,
    ) -> Result<crate::features::streams::StreamResponse, AddonError> {
        self.get_json(&transport::stream_url(manifest_url, media_type, id))
    }

    /// Fetch meta details from an already-built URL.
    pub fn fetch_meta_url(
        &self,
        url: &str,
    ) -> Result<crate::features::meta::MetaResponse, AddonError> {
        self.get_json(url)
    }

    pub fn fetch_meta(
        &self,
        manifest_url: &str,
        media_type: &str,
        id: &str,
    ) -> Result<crate::features::meta::MetaResponse, AddonError> {
        self.get_json(&transport::meta_url(manifest_url, media_type, id))
    }
}

impl Default for AddonClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_url_normalization() {
        assert_eq!(
            transport::normalize_manifest_url("https://example.com").unwrap(),
            "https://example.com/manifest.json"
        );
        assert_eq!(
            transport::normalize_manifest_url("example.com/manifest.json").unwrap(),
            "https://example.com/manifest.json"
        );
        assert!(transport::normalize_manifest_url("   ").is_err());
    }

    #[test]
    fn catalog_and_stream_urls() {
        let m = "https://addon.example.com/manifest.json";
        assert_eq!(
            transport::catalog_url(m, "movie", "top", ""),
            "https://addon.example.com/catalog/movie/top.json"
        );
        assert_eq!(
            transport::catalog_url(m, "movie", "top", "search=alien"),
            "https://addon.example.com/catalog/movie/top/search=alien.json"
        );
        assert_eq!(
            transport::stream_url(m, "series", "tt123:1:2"),
            "https://addon.example.com/stream/series/tt123:1:2.json"
        );
    }

    #[test]
    fn manifest_parses_minimal_json() {
        let json = r#"{
            "id": "org.example",
            "name": "Example",
            "description": "d",
            "version": "1.0.0",
            "resources": [{"name":"catalog","types":["movie"],"idPrefixes":["tt"]}],
            "types": ["movie"],
            "catalogs": [{"type":"movie","id":"top","name":"Top","extra":[{"name":"search","isRequired":false}]}]
        }"#;
        let manifest: AddonManifest = serde_json::from_str(json).unwrap();
        assert!(manifest.supports_resource("catalog", "movie", "tt123"));
        assert!(!manifest.supports_resource("stream", "movie", "tt123"));
        assert!(manifest.catalogs[0].supports_search());
        assert!(!manifest.is_tracking_addon());
    }

    #[test]
    fn search_extra_encodes() {
        assert_eq!(transport::search_extra("the office"), "search=the%20office");
    }
}
