use serde::Serialize;
use serde_json::json;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RpcStatus {
    pub enabled: bool,
    pub connected: bool,
    pub client_id: String,
    pub state_text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

struct RpcConn {
    pipe: Option<File>,
    client_id: String,
    start_ts: u64,
    last_state: String,
}

pub struct RpcManager {
    inner: Mutex<RpcConn>,
}

impl RpcManager {
    pub fn new() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            inner: Mutex::new(RpcConn {
                pipe: None,
                client_id: String::new(),
                start_ts: now,
                last_state: String::new(),
            }),
        }
    }

    pub fn disconnect(&self) {
        let mut guard = self.inner.lock().unwrap();
        if let Some(mut f) = guard.pipe.take() {
            let _ = write_packet(&mut f, OP_CLOSE, &json!({}));
        }
        guard.last_state.clear();
    }

    pub fn update_presence(
        &self,
        enabled: bool,
        client_id: &str,
        fivem_running: bool,
        players_online: Option<i32>,
    ) -> RpcStatus {
        let cid = client_id.trim();
        if !enabled {
            self.disconnect();
            return RpcStatus {
                enabled: false,
                connected: false,
                client_id: cid.into(),
                state_text: "Disabled".into(),
                note: None,
            };
        }
        if cid.is_empty() {
            self.disconnect();
            return RpcStatus {
                enabled: true,
                connected: false,
                client_id: String::new(),
                state_text: "Missing Client ID".into(),
                note: Some(
                    "Enter a Discord Application Client ID from the Discord Developer Portal to enable Rich Presence.".into(),
                ),
            };
        }

        let details = if fivem_running {
            "Playing on Lumora Roleplay"
        } else {
            "In Lumora Launcher"
        };
        let state_text = match players_online {
            Some(n) if n > 0 => format!("Main Gate · {n} players online"),
            _ => "Main Gate · Indonesia".into(),
        };

        let mut guard = self.inner.lock().unwrap();
        if guard.client_id != cid {
            if let Some(mut old) = guard.pipe.take() {
                let _ = write_packet(&mut old, OP_CLOSE, &json!({}));
            }
            guard.client_id = cid.into();
        }

        if guard.pipe.is_none() {
            match connect_discord_pipe(cid) {
                Ok(f) => guard.pipe = Some(f),
                Err(reason) => {
                    return RpcStatus {
                        enabled: true,
                        connected: false,
                        client_id: cid.into(),
                        state_text,
                        note: Some(reason),
                    };
                }
            }
        }

        let pid = std::process::id();
        let nonce = format!("lumora-{pid}-{}", guard.start_ts);
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": pid,
                "activity": {
                    "details": details,
                    "state": state_text,
                    "timestamps": { "start": guard.start_ts },
                    "assets": {
                        "large_image": "lumora_logo",
                        "large_text": "Lumora Roleplay"
                    }
                }
            },
            "nonce": nonce
        });

        let send_ok = if let Some(pipe) = guard.pipe.as_mut() {
            write_packet(pipe, OP_FRAME, &payload).is_ok()
        } else {
            false
        };

        if !send_ok {
            guard.pipe = None;
            return RpcStatus {
                enabled: true,
                connected: false,
                client_id: cid.into(),
                state_text,
                note: Some("Disconnected from Discord. Make sure the Discord desktop app is running.".into()),
            };
        }

        guard.last_state = state_text.clone();
        RpcStatus {
            enabled: true,
            connected: true,
            client_id: cid.into(),
            state_text: format!("{details} — {state_text}"),
            note: None,
        }
    }

    pub fn snapshot(&self, enabled: bool, client_id: &str) -> RpcStatus {
        let guard = self.inner.lock().unwrap();
        let connected = enabled && guard.pipe.is_some();
        RpcStatus {
            enabled,
            connected,
            client_id: client_id.trim().into(),
            state_text: if !enabled {
                "Disabled".into()
            } else if connected {
                guard.last_state.clone()
            } else if client_id.trim().is_empty() {
                "Client ID not set".into()
            } else {
                "Waiting for Discord desktop…".into()
            },
            note: if enabled && client_id.trim().is_empty() {
                Some("Enter a Discord Application Client ID to display Rich Presence on your profile.".into())
            } else {
                None
            },
        }
    }
}

#[cfg(windows)]
fn connect_discord_pipe(client_id: &str) -> Result<File, String> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        if let Ok(mut f) = OpenOptions::new().read(true).write(true).open(&path) {
            let handshake = json!({
                "v": 1,
                "client_id": client_id
            });
            if write_packet(&mut f, OP_HANDSHAKE, &handshake).is_ok() {
                let mut hdr = [0u8; 8];
                if f.read_exact(&mut hdr).is_ok() {
                    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
                    if len <= 65_536 {
                        let mut body = vec![0u8; len];
                        let _ = f.read_exact(&mut body);
                    }
                    return Ok(f);
                }
            }
        }
    }
    Err("Discord desktop was not detected. Open Discord on your PC to connect Rich Presence.".into())
}

#[cfg(not(windows))]
fn connect_discord_pipe(_client_id: &str) -> Result<File, String> {
    Err("Discord IPC named pipe is only supported on Windows.".into())
}

fn write_packet(pipe: &mut File, op: u32, payload: &serde_json::Value) -> std::io::Result<()> {
    let data = payload.to_string();
    let bytes = data.as_bytes();
    let mut buf = Vec::with_capacity(8 + bytes.len());
    buf.extend_from_slice(&op.to_le_bytes());
    buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(bytes);
    pipe.write_all(&buf)?;
    pipe.flush()
}
