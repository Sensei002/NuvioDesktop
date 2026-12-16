//! Discord Rich Presence over the local IPC socket, replacing
//! `DiscordPresenceManager.kt`.
//!
//! Discord exposes a named pipe (`\\.\pipe\discord-ipc-N`); the handshake and
//! frame encoding are the same on every platform.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

/// Activity type: 3 = Watching.
const ACTIVITY_WATCHING: u8 = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscordActivity {
    pub details: String,
    pub state: String,
    pub large_image: Option<String>,
    pub large_text: Option<String>,
    /// Unix seconds when playback started (shows elapsed timer).
    pub start_timestamp: Option<u64>,
    pub activity_type: u8,
}

impl DiscordActivity {
    pub fn watching(title: &str, subtitle: &str) -> Self {
        Self {
            details: title.to_string(),
            state: subtitle.to_string(),
            large_image: None,
            large_text: None,
            start_timestamp: Some(now()),
            activity_type: ACTIVITY_WATCHING,
        }
    }

    fn to_json(&self) -> serde_json::Value {
        let mut activity = serde_json::json!({
            "type": self.activity_type,
            "details": self.details,
            "state": self.state,
        });
        if let (Some(image), Some(text)) = (&self.large_image, &self.large_text) {
            activity["assets"] = serde_json::json!({
                "large_image": image,
                "large_text": text,
            });
        }
        if let Some(start) = self.start_timestamp {
            activity["timestamps"] = serde_json::json!({ "start": start });
        }
        activity
    }
}

#[derive(Debug, Clone, Serialize)]
struct Handshake<'a> {
    v: u8,
    client_id: &'a str,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct ReadyPayload {
    evt: Option<String>,
    data: Option<ReadyData>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct ReadyData {
    user: Option<ReadyUser>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct ReadyUser {
    username: Option<String>,
}

/// Opcodes used by the Discord IPC protocol.
const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;

/// Create a new (non-personalised) activity name for the frame.
fn write_frame(
    stream: &mut impl Write,
    opcode: u32,
    payload: &serde_json::Value,
) -> std::io::Result<()> {
    let body = serde_json::to_vec(payload)?;
    let length = body.len() as u32;
    let mut header = [0u8; 8];
    header[0..4].copy_from_slice(&opcode.to_le_bytes());
    header[4..8].copy_from_slice(&length.to_le_bytes());
    stream.write_all(&header)?;
    stream.write_all(&body)?;
    stream.flush()
}

fn read_frame(stream: &mut impl Read) -> std::io::Result<(u32, Vec<u8>)> {
    let mut header = [0u8; 8];
    stream.read_exact(&mut header)?;
    let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body)?;
    Ok((opcode, body))
}

/// Connection to the Discord IPC socket.
pub struct DiscordIpc {
    stream: Box<dyn ReadWrite>,
    client_id: String,
    connected: bool,
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

impl DiscordIpc {
    /// Connect to `discord-ipc-0..9`. Returns `None` when Discord is not running.
    #[cfg(windows)]
    pub fn connect(client_id: &str) -> Option<Self> {
        for index in 0..10 {
            let path = format!(r"\\.\pipe\discord-ipc-{index}");
            if let Ok(file) = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
            {
                return Some(Self {
                    stream: Box::new(file),
                    client_id: client_id.to_string(),
                    connected: false,
                });
            }
        }
        None
    }

    #[cfg(not(windows))]
    pub fn connect(_client_id: &str) -> Option<Self> {
        None
    }

    /// Perform the handshake. Returns the Discord username when available.
    pub fn handshake(&mut self) -> Result<Option<String>, String> {
        let payload = serde_json::to_value(Handshake {
            v: 1,
            client_id: &self.client_id,
        })
        .map_err(|e| e.to_string())?;
        write_frame(&mut self.stream, OP_HANDSHAKE, &payload).map_err(|e| e.to_string())?;
        self.connected = true;
        // Read the READY dispatch if Discord sends one.
        if let Ok((opcode, body)) = read_frame(&mut self.stream) {
            if opcode == OP_FRAME {
                if let Ok(ready) = serde_json::from_slice::<ReadyPayload>(&body) {
                    if ready.evt.as_deref() == Some("READY") {
                        return Ok(ready.data.and_then(|d| d.user).and_then(|u| u.username));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Push an activity to Discord.
    pub fn set_activity(&mut self, activity: &DiscordActivity) -> Result<(), String> {
        if !self.connected {
            self.handshake()?;
        }
        let payload = serde_json::json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": activity.to_json() },
            "nonce": format!("{}-{}", std::process::id(), now()),
        });
        write_frame(&mut self.stream, OP_FRAME, &payload).map_err(|e| e.to_string())
    }

    pub fn clear_activity(&mut self) -> Result<(), String> {
        let payload = serde_json::json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": serde_json::Value::Null },
            "nonce": format!("{}-{}", std::process::id(), now()),
        });
        write_frame(&mut self.stream, OP_FRAME, &payload).map_err(|e| e.to_string())
    }
}

/// Manager that owns the connection and suppresses redundant updates.
#[derive(Default)]
pub struct DiscordPresence {
    ipc: Option<DiscordIpc>,
    enabled: bool,
    last: Option<DiscordActivity>,
}

impl DiscordPresence {
    pub fn set_enabled(&mut self, client_id: &str, enabled: bool) {
        self.enabled = enabled;
        if enabled {
            if self.ipc.is_none() {
                if let Some(mut ipc) = DiscordIpc::connect(client_id) {
                    let _ = ipc.handshake();
                    self.ipc = Some(ipc);
                }
            }
        } else {
            if let Some(mut ipc) = self.ipc.take() {
                let _ = ipc.clear_activity();
            }
        }
    }

    /// Publish an activity. No-op when disabled or identical to the last one.
    pub fn update(&mut self, activity: DiscordActivity) {
        if !self.enabled {
            return;
        }
        if self.last.as_ref() == Some(&activity) {
            return;
        }
        if let Some(ipc) = self.ipc.as_mut() {
            if ipc.set_activity(&activity).is_ok() {
                self.last = Some(activity);
            } else {
                // Connection dropped (Discord closed).
                self.ipc = None;
            }
        }
    }

    pub fn clear(&mut self) {
        if let Some(ipc) = self.ipc.as_mut() {
            let _ = ipc.clear_activity();
        }
        self.last = None;
    }

    pub fn is_connected(&self) -> bool {
        self.ipc.is_some()
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_json_contains_watching_type() {
        let activity = DiscordActivity::watching("Alien", "1979 · Movie");
        let json = activity.to_json();
        assert_eq!(json["type"], 3);
        assert_eq!(json["details"], "Alien");
        assert_eq!(json["state"], "1979 · Movie");
        assert!(json["timestamps"]["start"].is_number());
    }

    #[test]
    fn frame_round_trip() {
        let mut buffer: Vec<u8> = Vec::new();
        write_frame(&mut buffer, OP_FRAME, &serde_json::json!({"cmd":"x"})).unwrap();
        let mut cursor = std::io::Cursor::new(buffer);
        let (opcode, body) = read_frame(&mut cursor).unwrap();
        assert_eq!(opcode, OP_FRAME);
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["cmd"], "x");
    }

    #[test]
    fn presence_disabled_ignores_updates() {
        let mut presence = DiscordPresence::default();
        presence.update(DiscordActivity::watching("A", "B"));
        assert!(presence.last.is_none());
        assert!(!presence.is_connected());
    }
}
