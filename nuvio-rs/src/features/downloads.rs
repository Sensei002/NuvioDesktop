//! Download manager for offline playback.
//!
//! Downloads are performed on a worker thread into the app data directory and
//! tracked in a small JSON manifest so they survive restarts.

use crate::features::persist;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Complete,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DownloadJob {
    pub id: String,
    pub title: String,
    pub source_url: String,
    pub file_name: String,
    pub total_bytes: u64,
    pub received_bytes: u64,
    pub status: DownloadStatus,
    pub error: Option<String>,
    pub poster: Option<String>,
    pub media_type: String,
    pub video_id: String,
    pub created_at_epoch_ms: u64,
}

impl Default for DownloadJob {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            source_url: String::new(),
            file_name: String::new(),
            total_bytes: 0,
            received_bytes: 0,
            status: DownloadStatus::Queued,
            error: None,
            poster: None,
            media_type: "movie".into(),
            video_id: String::new(),
            created_at_epoch_ms: 0,
        }
    }
}

impl DownloadJob {
    pub fn progress(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.received_bytes as f32 / self.total_bytes as f32).clamp(0.0, 1.0)
        }
    }

    pub fn is_complete(&self) -> bool {
        self.status == DownloadStatus::Complete
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DownloadStore {
    pub jobs: Vec<DownloadJob>,
}

impl DownloadStore {
    pub fn load() -> Self {
        persist::load_json(persist::files::DOWNLOADS).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = persist::save_json(persist::files::DOWNLOADS, self);
    }

    pub fn add(&mut self, mut job: DownloadJob) -> String {
        self.jobs
            .retain(|j| j.source_url != job.source_url || j.status != DownloadStatus::Complete);
        if job.id.is_empty() {
            job.id = format!("dl_{}", now_ms());
        }
        job.created_at_epoch_ms = now_ms();
        job.status = DownloadStatus::Queued;
        let id = job.id.clone();
        self.jobs.push(job);
        self.save();
        id
    }

    pub fn update_status(
        &mut self,
        id: &str,
        status: DownloadStatus,
        received: u64,
        error: Option<String>,
    ) {
        if let Some(job) = self.jobs.iter_mut().find(|j| j.id == id) {
            job.status = status;
            job.received_bytes = received;
            job.error = error;
            self.save();
        }
    }

    pub fn remove(&mut self, id: &str) {
        if let Some(job) = self.jobs.iter().find(|j| j.id == id) {
            if let Ok(path) = downloads_dir() {
                let _ = std::fs::remove_file(path.join(&job.file_name));
            }
        }
        self.jobs.retain(|j| j.id != id);
        self.save();
    }

    pub fn completed(&self) -> Vec<&DownloadJob> {
        self.jobs.iter().filter(|j| j.is_complete()).collect()
    }

    pub fn find_complete(&self, video_id: &str) -> Option<&DownloadJob> {
        self.jobs
            .iter()
            .find(|j| j.video_id == video_id && j.is_complete())
    }
}

pub fn downloads_dir() -> std::io::Result<PathBuf> {
    let dir = persist::data_dir().join("downloads");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Download `url` to `file_name` inside the downloads directory, reporting
/// progress through `on_progress`. Blocking; run from a worker thread.
pub fn download_file(
    url: &str,
    file_name: &str,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    let dir = downloads_dir().map_err(|e| e.to_string())?;
    let path = dir.join(file_name);
    let response = ureq::get(url).call().map_err(|e| e.to_string())?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = response.into_body().into_reader();
    let mut file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let mut buffer = [0u8; 64 * 1024];
    let mut received: u64 = 0;
    loop {
        let read = reader.read(&mut buffer).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buffer[..read]).map_err(|e| e.to_string())?;
        received += read as u64;
        on_progress(received, total);
    }
    Ok(path)
}

/// Derive a safe file name from a title + extension.
pub fn safe_file_name(title: &str, extension: &str) -> String {
    let sanitized: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = sanitized.trim().replace(' ', "_");
    let base = if trimmed.is_empty() {
        "download"
    } else {
        &trimmed
    };
    format!("{base}.{extension}")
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

    #[test]
    fn safe_names_strip_specials() {
        assert_eq!(
            safe_file_name("Movie: Part 1/2", "mkv"),
            "Movie__Part_1_2.mkv"
        );
        assert_eq!(safe_file_name("", "mp4"), "download.mp4");
    }

    #[test]
    fn progress_clamps() {
        let mut job = DownloadJob {
            total_bytes: 200,
            received_bytes: 100,
            ..Default::default()
        };
        assert!((job.progress() - 0.5).abs() < 1e-6);
        job.received_bytes = 400;
        assert_eq!(job.progress(), 1.0);
    }

    #[test]
    fn store_tracks_completed() {
        let mut store = DownloadStore::default();
        let job = DownloadJob {
            source_url: "https://x/y".into(),
            video_id: "v1".into(),
            file_name: "movie.mkv".into(),
            ..Default::default()
        };
        let id = store.add(job);
        store.update_status(&id, DownloadStatus::Complete, 10, None);
        assert_eq!(store.completed().len(), 1);
        assert!(store.find_complete("v1").is_some());
    }
}
