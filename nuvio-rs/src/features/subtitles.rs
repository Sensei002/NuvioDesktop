//! Subtitle support: sidecar `.srt`/`.vtt` loading and conversion to WebVTT
//! for libmpv's `sub-add` command.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SubtitleTrack {
    pub url: String,
    pub language: String,
    pub name: Option<String>,
}

impl SubtitleTrack {
    pub fn label(&self) -> &str {
        self.name
            .as_deref()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(&self.language)
    }
}

/// Convert SubRip (`srt`) to WebVTT. libmpv handles VTT natively and its SRT
/// handling is flaky with odd encodings, so normalising is safer.
pub fn srt_to_vtt(input: &str) -> String {
    let mut out = String::from("WEBVTT\n\n");
    let normalised = input.replace("\r\n", "\n").replace('\r', "\n");
    for block in normalised.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let mut lines = block.lines();
        let first = match lines.next() {
            Some(line) => line,
            None => continue,
        };
        // Skip the numeric counter line if present.
        let timing = if first.contains("-->") {
            Some(first)
        } else {
            lines.next()
        };
        let Some(timing) = timing else { continue };
        if !timing.contains("-->") {
            continue;
        }
        let timing = timing.replace(',', ".");
        out.push_str(&timing);
        out.push('\n');
        for line in lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    out
}

/// Detect subtitle format from a file extension or content snippet.
pub fn detect_format(file_name_or_content: &str) -> &'static str {
    let lower = file_name_or_content.to_ascii_lowercase();
    if lower.ends_with(".vtt") || lower.contains("webvtt") {
        "vtt"
    } else if lower.ends_with(".ass") || lower.contains("[script info]") {
        "ass"
    } else if lower.ends_with(".ssa") {
        "ssa"
    } else if lower.ends_with(".sub") {
        "sub"
    } else {
        "srt"
    }
}

/// Write a subtitle sidecar next to a downloaded media file so libmpv picks
/// it up automatically. Returns the path written.
pub fn write_sidecar(
    media_path: &std::path::Path,
    language: &str,
    contents: &str,
) -> std::io::Result<std::path::PathBuf> {
    let stem = media_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "subtitle".into());
    let ext = detect_format(contents);
    let path = media_path.with_file_name(format!("{stem}.{language}.{ext}"));
    std::fs::write(&path, contents)?;
    Ok(path)
}

/// Fetch a subtitle URL as text.
pub fn fetch_text(url: &str) -> Result<String, String> {
    let response = ureq::get(url).call().map_err(|e| e.to_string())?;
    response
        .into_body()
        .read_to_string()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_converts_to_vtt() {
        let srt =
            "1\n00:00:01,000 --> 00:00:02,500\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nWorld\n";
        let vtt = srt_to_vtt(srt);
        assert!(vtt.starts_with("WEBVTT"));
        assert!(vtt.contains("00:00:01.000 --> 00:00:02.500"));
        assert!(vtt.contains("Hello"));
        assert!(vtt.contains("World"));
        // Numeric counters must be dropped.
        assert!(!vtt.contains("\n1\n"));
    }

    #[test]
    fn format_detection() {
        assert_eq!(detect_format("movie.srt"), "srt");
        assert_eq!(detect_format("MOVIE.VTT"), "vtt");
        assert_eq!(detect_format("[Script Info]\nTitle: x"), "ass");
        assert_eq!(detect_format("unknown"), "srt");
    }

    #[test]
    fn track_label_falls_back_to_language() {
        let track = SubtitleTrack {
            url: "u".into(),
            language: "en".into(),
            name: Some("  ".into()),
        };
        assert_eq!(track.label(), "en");
    }
}
