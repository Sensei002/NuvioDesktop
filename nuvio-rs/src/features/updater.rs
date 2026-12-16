//! In-app update checks against GitHub Releases.
//! Ported from `features/updater`.

use serde::{Deserialize, Serialize};

/// One release asset we care about (the portable Windows zip).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct UpdateAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub prerelease: bool,
    pub published_at: String,
    pub assets: Vec<UpdateAsset>,
}

impl ReleaseInfo {
    /// Version without the leading `v`.
    pub fn version(&self) -> &str {
        self.tag_name.trim_start_matches(['v', 'V'])
    }

    pub fn portable_asset(&self) -> Option<&UpdateAsset> {
        self.assets
            .iter()
            .find(|a| a.name.ends_with("windows-x64.zip"))
            .or_else(|| self.assets.first())
    }
}

/// Compare dotted numeric versions. Returns true when `candidate` is newer.
pub fn is_newer(current: &str, candidate: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        v.trim_start_matches(['v', 'V'])
            .split('.')
            .map(|part| {
                part.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<u64>()
                    .unwrap_or(0)
            })
            .collect()
    };
    let a = parse(current);
    let b = parse(candidate);
    for index in 0..a.len().max(b.len()) {
        let left = a.get(index).copied().unwrap_or(0);
        let right = b.get(index).copied().unwrap_or(0);
        if right != left {
            return right > left;
        }
    }
    false
}

pub struct Updater {
    agent: ureq::Agent,
    repo: String,
}

impl Default for Updater {
    fn default() -> Self {
        Self::new("NuvioMedia/NuvioDesktop")
    }
}

impl Updater {
    pub fn new(repo: &str) -> Self {
        Self {
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(15)))
                .build()
                .new_agent(),
            repo: repo.to_string(),
        }
    }

    /// Fetch the newest release (including prereleases, matching the Compose
    /// desktop build).
    pub fn latest(&self) -> Result<ReleaseInfo, String> {
        let url = format!("https://api.github.com/repos/{}/releases", self.repo);
        let response = self
            .agent
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", "NuvioDesktop-RS")
            .call()
            .map_err(|e| e.to_string())?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| e.to_string())?;
        let releases: Vec<ReleaseInfo> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        releases
            .into_iter()
            .find(|r| !r.tag_name.is_empty())
            .ok_or_else(|| "no releases published".to_string())
    }

    /// Returns the release only when it is newer than `current_version`.
    pub fn check(&self, current_version: &str) -> Result<Option<ReleaseInfo>, String> {
        let release = self.latest()?;
        Ok(is_newer(current_version, &release.tag_name).then_some(release))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison() {
        assert!(is_newer("1.0.0", "1.0.1"));
        assert!(is_newer("1.0.0", "v1.1.0"));
        assert!(is_newer("1.9.9", "2.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("2.0.0", "1.9.9"));
        assert!(!is_newer("1.0", "1.0.0"));
        assert!(is_newer("1.0", "1.0.1"));
    }

    #[test]
    fn release_version_strips_prefix() {
        let release = ReleaseInfo {
            tag_name: "v1.4.2".into(),
            ..Default::default()
        };
        assert_eq!(release.version(), "1.4.2");
    }

    #[test]
    fn portable_asset_preferred() {
        let release = ReleaseInfo {
            assets: vec![
                UpdateAsset {
                    name: "source.tar.gz".into(),
                    ..Default::default()
                },
                UpdateAsset {
                    name: "nuvio-desktop-rs-windows-x64.zip".into(),
                    browser_download_url: "https://example.com/app.zip".into(),
                    size: 10,
                },
            ],
            ..Default::default()
        };
        assert_eq!(
            release.portable_asset().map(|a| a.name.as_str()),
            Some("nuvio-desktop-rs-windows-x64.zip")
        );
    }

    #[test]
    fn release_json_parses() {
        let json = r#"[{
            "tag_name": "v1.2.0",
            "name": "1.2.0",
            "body": "notes",
            "html_url": "https://example.com",
            "prerelease": false,
            "published_at": "2026-01-01T00:00:00Z",
            "assets": [{"name":"nuvio-desktop-rs-windows-x64.zip","browser_download_url":"https://x","size":123}]
        }]"#;
        let releases: Vec<ReleaseInfo> = serde_json::from_str(json).unwrap();
        assert_eq!(releases[0].version(), "1.2.0");
        assert_eq!(releases[0].assets.len(), 1);
    }
}
