use futures_util::StreamExt;
use once_cell::sync::Lazy;
use regex::Regex;
use reqwest::redirect::Policy;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use url::Url;

use crate::status::LauncherStatus;
use crate::USER_AGENT;

const MAX_UPDATE_SIZE: u64 = 150 * 1024 * 1024;

static RE_SHA256: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[0-9a-f]{64}$").unwrap());

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub state: String, // downloading | verifying | applying | restarting | error
    pub done: u64,
    pub total: u64,
    pub speed: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn valid_sha256(s: &str) -> bool {
    RE_SHA256.is_match(s)
}

pub fn trusted_url(u: &Url, redirect: bool) -> bool {
    #[cfg(debug_assertions)]
    if u.scheme() == "http" && matches!(u.host_str(), Some("127.0.0.1" | "localhost")) {
        return true;
    }

    if u.scheme() != "https" {
        return false;
    }
    let Some(host) = u.host_str() else {
        return false;
    };
    let h = host.to_ascii_lowercase();
    if h == "github.com" || h == "www.github.com" {
        return true;
    }
    redirect && h.ends_with(".githubusercontent.com")
}

fn self_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(fs::canonicalize(&exe).unwrap_or(exe))
}

pub fn cleanup_update() {
    let Ok(exe) = self_path() else {
        return;
    };
    let new_path = PathBuf::from(format!("{}.new", exe.display()));
    let old_path = PathBuf::from(format!("{}.old", exe.display()));
    let _ = fs::remove_file(new_path);

    for _ in 0..60 {
        if !old_path.exists() || fs::remove_file(&old_path).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn emit_progress(app: &AppHandle, p: UpdateProgress) {
    let _ = app.emit("update:progress", p);
}

pub async fn run_self_update(app: &AppHandle, st: LauncherStatus) -> Result<(), String> {
    let exe = self_path()?;
    let new_path = PathBuf::from(format!("{}.new", exe.display()));
    let old_path = PathBuf::from(format!("{}.old", exe.display()));

    if let Err(e) = fetch_and_verify(app, &st.download_url, &new_path, &st.sha256).await {
        let _ = fs::remove_file(&new_path);
        return Err(e);
    }

    emit_progress(
        app,
        UpdateProgress {
            state: "applying".into(),
            done: 0,
            total: 0,
            speed: 0.0,
            error: None,
        },
    );

    if let Err(e) = swap_exe(&exe, &new_path, &old_path) {
        let _ = fs::remove_file(&new_path);
        return Err(e);
    }

    let mut cmd = Command::new(&exe);
    if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }

    if let Err(e) = cmd.spawn() {
        let _ = fs::remove_file(&exe);
        let _ = fs::rename(&old_path, &exe);
        return Err(format!("Unable to launch updated binary: {e}"));
    }

    emit_progress(
        app,
        UpdateProgress {
            state: "restarting".into(),
            done: 0,
            total: 0,
            speed: 0.0,
            error: None,
        },
    );
    tokio::time::sleep(Duration::from_millis(600)).await;
    app.exit(0);
    Ok(())
}

async fn fetch_and_verify(
    app: &AppHandle,
    raw_url: &str,
    dst: &Path,
    want_sha: &str,
) -> Result<(), String> {
    let parsed = Url::parse(raw_url).map_err(|_| "Untrusted download URL.".to_string())?;
    if !trusted_url(&parsed, false) {
        return Err("Untrusted download URL.".into());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(900))
        .user_agent(USER_AGENT)
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() > 5 {
                attempt.error("too many redirects")
            } else if !trusted_url(attempt.url(), true) {
                attempt.error("redirect to untrusted URL")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(raw_url)
        .send()
        .await
        .map_err(|e| format!("Unable to download update: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Unable to download update: HTTP {}",
            resp.status().as_u16()
        ));
    }

    let total = resp.content_length().unwrap_or(0);
    if total > MAX_UPDATE_SIZE {
        return Err("Update file exceeds maximum allowed size.".into());
    }

    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(dst)
        .map_err(|e| format!("Launcher folder is not writable: {e}"))?;

    let mut hasher = Sha256::new();
    let mut done: u64 = 0;
    let start = Instant::now();
    let mut last_emit = Instant::now() - Duration::from_secs(1);
    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| format!("Download interrupted: {e}"))?;
        done += data.len() as u64;
        if done > MAX_UPDATE_SIZE {
            return Err("Update file exceeds maximum allowed size.".into());
        }
        hasher.update(&data);
        file.write_all(&data).map_err(|e| e.to_string())?;

        if last_emit.elapsed() >= Duration::from_millis(150) {
            last_emit = Instant::now();
            let elapsed = start.elapsed().as_secs_f64().max(0.001);
            emit_progress(
                app,
                UpdateProgress {
                    state: "downloading".into(),
                    done,
                    total,
                    speed: done as f64 / elapsed,
                    error: None,
                },
            );
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);

    emit_progress(
        app,
        UpdateProgress {
            state: "verifying".into(),
            done,
            total: done,
            speed: 0.0,
            error: None,
        },
    );

    let got = hex::encode(hasher.finalize());
    if got != want_sha {
        return Err("Update file checksum mismatch; update canceled.".into());
    }
    Ok(())
}

fn swap_exe(exe: &Path, new_path: &Path, old_path: &Path) -> Result<(), String> {
    let _ = fs::remove_file(old_path);
    fs::rename(exe, old_path)
        .map_err(|e| format!("Unable to replace launcher binary (check permissions): {e}"))?;
    if let Err(e) = fs::rename(new_path, exe) {
        let _ = fs::rename(old_path, exe);
        return Err(format!("Unable to install updated launcher: {e}"));
    }
    Ok(())
}
