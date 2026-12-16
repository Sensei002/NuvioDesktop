//! Episode progress tracker. Persists `watchprogress` entries used by the
//! Continue Watching row and resume prompts.

use crate::features::library::WatchProgressEntry;
use crate::features::persist;
use serde::{Deserialize, Serialize};

/// Completion threshold from `WatchProgressModels.kt` (90%).
pub const COMPLETION_PERCENT: f32 = 90.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgressStore {
    entries: Vec<WatchProgressEntry>,
}

impl ProgressStore {
    pub fn load() -> Self {
        Self {
            entries: persist::load_json(persist::files::WATCH_PROGRESS).unwrap_or_default(),
        }
    }

    pub fn save(&self) {
        let _ = persist::save_json(persist::files::WATCH_PROGRESS, &self.entries);
    }

    pub fn all(&self) -> &[WatchProgressEntry] {
        &self.entries
    }

    /// Upsert progress for `video_id`, marking completion at the threshold.
    pub fn record(&mut self, mut entry: WatchProgressEntry) {
        entry.updated_at_epoch_ms = now_ms();
        if entry.duration_ms > 0 {
            let percent = entry.progress_fraction() * 100.0;
            if percent >= COMPLETION_PERCENT {
                entry.position_ms = entry.duration_ms;
            }
        }
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.video_id == entry.video_id)
        {
            *existing = entry;
        } else {
            self.entries.push(entry);
        }
        self.save();
    }

    pub fn for_video(&self, video_id: &str) -> Option<&WatchProgressEntry> {
        self.entries.iter().find(|e| e.video_id == video_id)
    }

    /// Most recently updated resumable entries, newest first. This is what the
    /// Continue Watching row renders.
    pub fn continue_watching(&self, limit: usize) -> Vec<&WatchProgressEntry> {
        let mut items: Vec<&WatchProgressEntry> =
            self.entries.iter().filter(|e| e.is_resumable()).collect();
        items.sort_by_key(|e| std::cmp::Reverse(e.updated_at_epoch_ms));
        items.truncate(limit);
        items
    }

    /// Next episode lookup within the same series, ordered by season/episode.
    pub fn next_after(
        &self,
        entry: &WatchProgressEntry,
        all_videos: &[(u32, u32, String)],
    ) -> Option<String> {
        let current = (entry.season?, entry.episode?);
        let mut sorted: Vec<&(u32, u32, String)> = all_videos.iter().collect();
        sorted.sort_by_key(|(s, e, _)| (*s, *e));
        sorted
            .iter()
            .find(|(s, e, _)| (*s, *e) > current)
            .map(|(_, _, id)| id.clone())
    }

    pub fn remove(&mut self, video_id: &str) {
        self.entries.retain(|e| e.video_id != video_id);
        self.save();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.save();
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

    fn entry(id: &str, pos: u64, dur: u64) -> WatchProgressEntry {
        WatchProgressEntry {
            video_id: id.into(),
            parent_meta_id: "tt1".into(),
            parent_meta_type: "series".into(),
            title: "Episode".into(),
            position_ms: pos,
            duration_ms: dur,
            ..Default::default()
        }
    }

    #[test]
    fn record_marks_completion() {
        let mut store = ProgressStore::default();
        store.entries.clear();
        store.record(entry("v1", 9_500, 10_000));
        let stored = store.for_video("v1").unwrap();
        assert_eq!(stored.position_ms, 10_000);
        assert!(stored.is_finished());
    }

    #[test]
    fn record_upserts() {
        let mut store = ProgressStore::default();
        store.entries.clear();
        store.record(entry("v1", 1_000, 10_000));
        let mut second = entry("v1", 5_000, 10_000);
        second.title = "Updated".into();
        store.record(second);
        assert_eq!(store.all().len(), 1);
        assert_eq!(store.for_video("v1").unwrap().title, "Updated");
    }

    #[test]
    fn continue_watching_filters_and_orders() {
        let mut store = ProgressStore::default();
        store.entries.clear();
        store.record(entry("a", 1_000, 10_000));
        store.record(entry("b", 9_900, 10_000));
        let items = store.continue_watching(10);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].video_id, "a");
    }

    #[test]
    fn next_episode_lookup() {
        let store = ProgressStore::default();
        let mut current = entry("v1", 1, 2);
        current.season = Some(1);
        current.episode = Some(1);
        let videos = vec![
            (1, 1, "ep1".to_string()),
            (1, 2, "ep2".to_string()),
            (1, 3, "ep3".to_string()),
        ];
        assert_eq!(store.next_after(&current, &videos).as_deref(), Some("ep2"));
    }
}
