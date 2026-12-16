//! Collections (user-curated folders of titles). Ported from the Kotlin
//! `features/collection` package: a collection holds ordered folders, each
//! folder holds ordered items.

use crate::features::persist;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CollectionItem {
    pub key: String,
    pub id: String,
    pub media_type: String,
    pub name: String,
    pub poster: Option<String>,
    pub added_at_epoch_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CollectionFolder {
    pub id: String,
    pub title: String,
    pub items: Vec<CollectionItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub created_at_epoch_ms: u64,
    pub folders: Vec<CollectionFolder>,
}

impl Collection {
    pub fn item_count(&self) -> usize {
        self.folders.iter().map(|f| f.items.len()).sum()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.folders
            .iter()
            .any(|f| f.items.iter().any(|i| i.key == key))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CollectionStore {
    pub collections: Vec<Collection>,
    next_id: u64,
}

impl CollectionStore {
    pub fn load() -> Self {
        persist::load_json(persist::files::COLLECTIONS).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = persist::save_json(persist::files::COLLECTIONS, self);
    }

    fn alloc_id(&mut self) -> String {
        self.next_id += 1;
        format!("col_{}", self.next_id)
    }

    pub fn create(&mut self, name: &str) -> String {
        let id = self.alloc_id();
        self.collections.push(Collection {
            id: id.clone(),
            name: name.to_string(),
            created_at_epoch_ms: now_ms(),
            folders: vec![CollectionFolder {
                id: format!("{id}_f1"),
                title: "Default".into(),
                items: Vec::new(),
            }],
        });
        self.save();
        id
    }

    pub fn rename(&mut self, id: &str, name: &str) {
        if let Some(collection) = self.collections.iter_mut().find(|c| c.id == id) {
            collection.name = name.to_string();
            self.save();
        }
    }

    pub fn delete(&mut self, id: &str) {
        self.collections.retain(|c| c.id != id);
        self.save();
    }

    pub fn add_folder(&mut self, collection_id: &str, title: &str) -> Option<String> {
        let collection = self
            .collections
            .iter_mut()
            .find(|c| c.id == collection_id)?;
        let folder_id = format!("{}_f{}", collection.id, collection.folders.len() + 1);
        collection.folders.push(CollectionFolder {
            id: folder_id.clone(),
            title: title.to_string(),
            items: Vec::new(),
        });
        self.save();
        Some(folder_id)
    }

    /// Add an item to the first folder (or a named folder).
    pub fn add_item(
        &mut self,
        collection_id: &str,
        folder_id: Option<&str>,
        item: CollectionItem,
    ) -> bool {
        let Some(collection) = self.collections.iter_mut().find(|c| c.id == collection_id) else {
            return false;
        };
        let folder = match folder_id {
            Some(fid) => collection.folders.iter_mut().find(|f| f.id == fid),
            None => collection.folders.first_mut(),
        };
        let Some(folder) = folder else { return false };
        if folder.items.iter().any(|i| i.key == item.key) {
            return false;
        }
        folder.items.push(item);
        self.save();
        true
    }

    pub fn remove_item(&mut self, collection_id: &str, key: &str) {
        if let Some(collection) = self.collections.iter_mut().find(|c| c.id == collection_id) {
            for folder in &mut collection.folders {
                folder.items.retain(|i| i.key != key);
            }
            self.save();
        }
    }

    pub fn reorder(&mut self, collection_id: &str, from: usize, to: usize) {
        if let Some(collection) = self.collections.iter_mut().find(|c| c.id == collection_id) {
            if from < collection.folders.len() && to < collection.folders.len() && from != to {
                let folder = collection.folders.remove(from);
                collection.folders.insert(to, folder);
                self.save();
            }
        }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str) -> CollectionItem {
        CollectionItem {
            key: key.into(),
            id: key.split(':').nth(1).unwrap_or(key).into(),
            media_type: "movie".into(),
            name: key.into(),
            ..Default::default()
        }
    }

    #[test]
    fn create_collection_has_default_folder() {
        let mut store = CollectionStore::default();
        let id = store.create("Favourites");
        let collection = store.collections.iter().find(|c| c.id == id).unwrap();
        assert_eq!(collection.folders.len(), 1);
        assert_eq!(collection.folders[0].title, "Default");
    }

    #[test]
    fn add_and_dedupe_items() {
        let mut store = CollectionStore::default();
        let id = store.create("Faves");
        assert!(store.add_item(&id, None, item("movie:tt1")));
        assert!(!store.add_item(&id, None, item("movie:tt1")));
        assert_eq!(store.collections[0].item_count(), 1);
    }

    #[test]
    fn remove_item_by_key() {
        let mut store = CollectionStore::default();
        let id = store.create("Faves");
        store.add_item(&id, None, item("movie:tt1"));
        store.remove_item(&id, "movie:tt1");
        assert_eq!(store.collections[0].item_count(), 0);
    }

    #[test]
    fn folder_reorder_is_bounded() {
        let mut store = CollectionStore::default();
        let id = store.create("Faves");
        store.add_folder(&id, "Second");
        store.reorder(&id, 0, 1);
        assert_eq!(store.collections[0].folders[0].title, "Second");
        store.reorder(&id, 0, 99); // no-op
        assert_eq!(store.collections[0].folders.len(), 2);
    }
}
