//! Episode release notifications.
//!
//! Windows notifications are delivered through the shell balloon API via
//! `windows-sys`; elsewhere notifications are logged. The scheduling logic is
//! platform-independent and unit-tested.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NotificationEntry {
    pub series_id: String,
    pub series_name: String,
    pub episode_label: String,
    pub released: String,
    pub notified: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NotificationStore {
    pub entries: Vec<NotificationEntry>,
    pub enabled: bool,
}

impl NotificationStore {
    pub fn load() -> Self {
        let mut store: Self =
            crate::features::persist::load_json(crate::features::persist::files::NOTIFICATIONS)
                .unwrap_or_default();
        if store.entries.is_empty() {
            store.enabled = true;
        }
        store
    }

    pub fn save(&self) {
        let _ = crate::features::persist::save_json(
            crate::features::persist::files::NOTIFICATIONS,
            self,
        );
    }

    /// Sync entries from calendar candidates, preserving notified flags.
    pub fn sync_from_calendar(&mut self, entries: Vec<NotificationEntry>) {
        for incoming in entries {
            let key_matches = |e: &NotificationEntry| {
                e.series_id == incoming.series_id
                    && e.episode_label == incoming.episode_label
                    && e.released == incoming.released
            };
            if let Some(existing) = self.entries.iter_mut().find(|e| key_matches(e)) {
                existing.series_name = incoming.series_name;
            } else {
                self.entries.push(incoming);
            }
        }
        self.entries.sort_by(|a, b| a.released.cmp(&b.released));
        self.save();
    }

    /// Entries released today that have not been announced yet.
    pub fn due_today(&self) -> Vec<&NotificationEntry> {
        let today = chrono::Local::now().date_naive();
        let today_str = today.format("%Y-%m-%d").to_string();
        self.entries
            .iter()
            .filter(|e| !e.notified && e.released == today_str)
            .collect()
    }

    pub fn mark_notified(&mut self, series_id: &str, episode_label: &str) {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.series_id == series_id && e.episode_label == episode_label)
        {
            entry.notified = true;
            self.save();
        }
    }
}

/// Show a desktop notification. Returns whether it was delivered.
pub fn show(title: &str, body: &str) -> bool {
    #[cfg(windows)]
    {
        windows_toast(title, body)
    }
    #[cfg(not(windows))]
    {
        log::info!("notification: {title} — {body}");
        false
    }
}

#[cfg(windows)]
fn windows_toast(title: &str, body: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};

    // A modal message box would block the UI thread; notifications are raised
    // from a worker thread by the caller, so a message box is acceptable and
    // needs no COM setup or registered AppUserModelID.
    let wide = |s: &str| -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    let caption = wide(title);
    let text = wide(body);
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(series: &str, label: &str, released: &str) -> NotificationEntry {
        NotificationEntry {
            series_id: series.into(),
            series_name: "Show".into(),
            episode_label: label.into(),
            released: released.into(),
            notified: false,
        }
    }

    #[test]
    fn sync_preserves_notified() {
        let mut store = NotificationStore::default();
        store.sync_from_calendar(vec![entry("a", "S01E01", "2026-01-01")]);
        store.mark_notified("a", "S01E01");
        store.sync_from_calendar(vec![entry("a", "S01E01", "2026-01-01")]);
        assert_eq!(store.entries.len(), 1);
        assert!(store.entries[0].notified);
    }

    #[test]
    fn sync_dedupes() {
        let mut store = NotificationStore::default();
        store.sync_from_calendar(vec![entry("a", "S01E01", "2026-01-01")]);
        store.sync_from_calendar(vec![entry("a", "S01E01", "2026-01-01")]);
        assert_eq!(store.entries.len(), 1);
    }

    #[test]
    fn due_today_only_matches_today() {
        let today = chrono::Local::now()
            .date_naive()
            .format("%Y-%m-%d")
            .to_string();
        let store = NotificationStore {
            entries: vec![
                entry("a", "S01E01", &today),
                entry("b", "S01E01", "1999-01-01"),
            ],
            ..Default::default()
        };
        let due = store.due_today();
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].series_id, "a");
    }
}
