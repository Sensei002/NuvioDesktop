//! Addon store: in-memory state plus persistence, mirroring
//! `AddonRepository.kt`.
//!
//! The store owns the list of installed addons and exposes operations that
//! mutate it. Network calls happen in caller-owned threads; results are
//! applied through [`AddonStore::apply_manifest`].
//!
//! Install order matters: the first addon in the list wins for catalog dedup,
//! exactly like the Compose implementation.

use crate::features::addons::{AddonCatalog, AddonManifest, ManagedAddon};
use crate::features::persist;

/// Result of adding a manifest URL.
#[derive(Debug, Clone, PartialEq)]
pub enum AddAddonResult {
    Success(AddonManifest),
    Duplicate(AddonManifest),
    TrackingConsentRequired(AddonManifest),
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct AddonStore {
    addons: Vec<ManagedAddon>,
    dirty: bool,
}

impl AddonStore {
    pub fn load() -> Self {
        let addons: Vec<ManagedAddon> =
            persist::load_json(persist::files::ADDONS).unwrap_or_default();
        Self {
            addons,
            dirty: false,
        }
    }

    pub fn save(&mut self) {
        if self.dirty {
            let _ = persist::save_json(persist::files::ADDONS, &self.addons);
            self.dirty = false;
        }
    }

    pub fn all(&self) -> &[ManagedAddon] {
        &self.addons
    }

    pub fn enabled(&self) -> impl Iterator<Item = &ManagedAddon> {
        self.addons.iter().filter(|a| a.enabled)
    }

    pub fn active(&self) -> impl Iterator<Item = &ManagedAddon> {
        self.addons.iter().filter(|a| a.is_active())
    }

    pub fn total_catalogs(&self) -> usize {
        self.active()
            .map(|a| a.manifest.as_ref().map(|m| m.catalogs.len()).unwrap_or(0))
            .sum()
    }

    pub fn contains_url(&self, manifest_url: &str) -> bool {
        self.addons
            .iter()
            .any(|a| a.manifest_url.eq_ignore_ascii_case(manifest_url))
    }

    /// Mark every addon as refreshing so the UI can show skeletons while the
    /// manifests are fetched on startup.
    pub fn mark_all_refreshing(&mut self) {
        for addon in &mut self.addons {
            addon.refreshing = addon.manifest.is_none() && addon.enabled;
        }
    }

    /// Register (or refresh) a manifest fetched for `manifest_url`.
    pub fn apply_manifest(&mut self, manifest: AddonManifest) {
        let url = manifest.transport_url.clone();
        if let Some(existing) = self
            .addons
            .iter_mut()
            .find(|a| a.manifest_url.eq_ignore_ascii_case(&url))
        {
            existing.manifest = Some(manifest);
            existing.refreshing = false;
            existing.error = None;
        } else {
            self.addons.push(ManagedAddon {
                manifest_url: url,
                manifest: Some(manifest),
                user_set_name: None,
                enabled: true,
                refreshing: false,
                error: None,
            });
        }
        self.dirty = true;
    }

    pub fn set_error(&mut self, manifest_url: &str, message: String) {
        if let Some(addon) = self
            .addons
            .iter_mut()
            .find(|a| a.manifest_url.eq_ignore_ascii_case(manifest_url))
        {
            addon.error = Some(message);
            addon.refreshing = false;
            self.dirty = true;
        }
    }

    pub fn set_enabled(&mut self, manifest_url: &str, enabled: bool) {
        if let Some(addon) = self
            .addons
            .iter_mut()
            .find(|a| a.manifest_url.eq_ignore_ascii_case(manifest_url))
        {
            addon.enabled = enabled;
            self.dirty = true;
        }
    }

    pub fn rename(&mut self, manifest_url: &str, name: Option<String>) {
        if let Some(addon) = self
            .addons
            .iter_mut()
            .find(|a| a.manifest_url.eq_ignore_ascii_case(manifest_url))
        {
            addon.user_set_name = name.filter(|n| !n.trim().is_empty());
            self.dirty = true;
        }
    }

    pub fn remove(&mut self, manifest_url: &str) -> bool {
        let before = self.addons.len();
        self.addons
            .retain(|a| !a.manifest_url.eq_ignore_ascii_case(manifest_url));
        let removed = self.addons.len() != before;
        if removed {
            self.dirty = true;
        }
        removed
    }

    /// Move an addon up/down in priority order.
    pub fn move_addon(&mut self, from: usize, to: usize) {
        if from >= self.addons.len() || to >= self.addons.len() || from == to {
            return;
        }
        let item = self.addons.remove(from);
        self.addons.insert(to, item);
        self.dirty = true;
    }

    /// Every distinct catalog across active addons, in priority order.
    pub fn catalogs(&self) -> Vec<(String, AddonCatalog)> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for addon in self.active() {
            let Some(manifest) = &addon.manifest else {
                continue;
            };
            for catalog in &manifest.catalogs {
                let key = format!("{}|{}|{}", manifest.id, catalog.r#type, catalog.id);
                if seen.insert(key) {
                    out.push((manifest.id.clone(), catalog.clone()));
                }
            }
        }
        out
    }

    /// Catalogs that support search, used by the Search tab.
    pub fn searchable_catalogs(&self) -> Vec<(String, String, AddonCatalog)> {
        let mut out = Vec::new();
        for addon in self.active() {
            let Some(manifest) = &addon.manifest else {
                continue;
            };
            for catalog in &manifest.catalogs {
                if catalog.supports_search() {
                    out.push((
                        addon.manifest_url.clone(),
                        manifest.name.clone(),
                        catalog.clone(),
                    ));
                }
            }
        }
        out
    }

    pub fn manifest_for_catalog(&self, catalog_id: &str) -> Option<&ManagedAddon> {
        self.active().find(|a| {
            a.manifest
                .as_ref()
                .map(|m| m.catalogs.iter().any(|c| c.id == catalog_id))
                .unwrap_or(false)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::addons::{AddonCatalog, AddonResource};

    fn manifest(id: &str, url: &str) -> AddonManifest {
        AddonManifest {
            id: id.into(),
            name: format!("Addon {id}"),
            description: String::new(),
            version: "1.0.0".into(),
            logo: None,
            resources: vec![AddonResource {
                name: "catalog".into(),
                types: vec!["movie".into()],
                id_prefixes: vec![],
            }],
            types: vec!["movie".into()],
            id_prefixes: vec![],
            catalogs: vec![AddonCatalog {
                r#type: "movie".into(),
                id: format!("{id}_top"),
                name: "Top".into(),
                extra: vec![],
            }],
            behavior_hints: Default::default(),
            transport_url: url.into(),
        }
    }

    #[test]
    fn apply_and_dedup() {
        let mut store = AddonStore::default();
        store.apply_manifest(manifest("a", "https://a/manifest.json"));
        store.apply_manifest(manifest("a", "https://a/manifest.json"));
        assert_eq!(store.all().len(), 1);
        assert_eq!(store.total_catalogs(), 1);
    }

    #[test]
    fn disable_filters_catalogs() {
        let mut store = AddonStore::default();
        store.apply_manifest(manifest("a", "https://a/manifest.json"));
        store.apply_manifest(manifest("b", "https://b/manifest.json"));
        assert_eq!(store.catalogs().len(), 2);
        store.set_enabled("https://a/manifest.json", false);
        assert_eq!(store.catalogs().len(), 1);
        assert_eq!(store.enabled().count(), 1);
    }

    #[test]
    fn ordering_respected_in_catalogs() {
        let mut store = AddonStore::default();
        store.apply_manifest(manifest("a", "https://a/manifest.json"));
        store.apply_manifest(manifest("b", "https://b/manifest.json"));
        store.move_addon(0, 1);
        let catalogs = store.catalogs();
        assert_eq!(catalogs[0].0, "b");
    }

    #[test]
    fn removal_reports_result() {
        let mut store = AddonStore::default();
        store.apply_manifest(manifest("a", "https://a/manifest.json"));
        assert!(store.remove("https://a/manifest.json"));
        assert!(!store.remove("https://a/manifest.json"));
    }
}
