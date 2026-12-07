mod account;
mod cache;
mod cleaner;
mod config;
mod diagnostics;
mod discord;
mod fivem_ini;
mod graphics;
mod keybinds;
mod metrics;
mod nettest;
mod news;
mod nickkeep;
mod nickstore;
mod notes;
mod notify;
mod preflight;
mod rpc;
mod server_keybinds;
mod settings;
mod status;
mod update;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, Size, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tokio::net::TcpStream;
use tokio::sync::watch;

use crate::account::{fetch_account_profile, login_discord_oauth, AccountProfile};
use crate::cache::{
    default_download_dir, fetch_cache_info, fetch_small_file, run_download, shell_open, CacheInfo,
    DlProgress, Downloader, ExtractResult, BIN_NAME, EXE_NAME,
};
use crate::cleaner::{run_cleaner, scan_cleaner, CleanResult, CleanerScan};
use crate::config::{
    app_data_dir, is_fivem_data, normalise_fivem_dir, Config, ConfigStore, Gate, KeybindPreset,
};
use crate::diagnostics::{build_diagnostics, DiagnosticsReport};
use crate::discord::{fetch_discords, DiscordInfo};
use crate::fivem_ini::{apply_fivem_settings, is_fivem_running};
use crate::graphics::{apply_graphics_preset, get_graphics_info, toggle_mod_file, GraphicsInfo};
use crate::keybinds::{read_keybinds_list, save_keybinds_file, Keybind, KeybindList};
use crate::metrics::{get_metrics_cached, Metrics};
use crate::nettest::{run_gate_test, NetResult};
use crate::news::{fetch_server_feed, ServerFeed};
use crate::nickkeep::{apply_kept_nickname, keep_nickname, remove_kept_nickname};
use crate::nickstore::{read_nick_override, write_nick_override, ERR_NO_NICK_STORE};
use crate::notes::{get_release_notes, ReleaseNotes};
use crate::notify::{send_windows_toast, ServerWatcher, WatchState};
use crate::preflight::{check_preflight, kill_fivem_processes, KillResult, PreflightStatus};
use crate::rpc::{RpcManager, RpcStatus};
use crate::server_keybinds::{
    get_server_keybinds, save_server_keybinds, ServerBind, ServerKeybindList,
};
use crate::settings::{
    fivem_cfg_path, read_nickname, set_nickname_in_file, valid_nickname, NicknameInfo,
    SettingsResult,
};
use crate::status::{fetch_remote_status, LauncherStatus, STATUS_REFRESH, STATUS_RETRY, VERSION};
use crate::update::{cleanup_update, run_self_update, UpdateProgress};

pub const USER_AGENT: &str = "LumoraLauncher/1.0 (+https://lumorarp.com)";
const WINDOW_WIDTH: f64 = 1140.0;

pub struct AppState {
    pub cfg: ConfigStore,
    pub dl: Downloader,
    pub rpc: RpcManager,
    pub watcher: ServerWatcher,
    pub status: Mutex<LauncherStatus>,
    pub updating: Mutex<bool>,
}

impl AppState {
    pub fn new() -> Self {
        let cfg_path = app_data_dir().join("config.json");
        Self {
            cfg: ConfigStore::new(cfg_path),
            dl: Downloader::new(),
            rpc: RpcManager::new(),
            watcher: ServerWatcher::new(),
            status: Mutex::new(LauncherStatus::checking()),
            updating: Mutex::new(false),
        }
    }

    pub fn get_status(&self) -> LauncherStatus {
        self.status.lock().unwrap().clone()
    }

    pub fn set_status(&self, app: &AppHandle, st: LauncherStatus) {
        *self.status.lock().unwrap() = st.clone();
        if st.blocked {
            self.dl.pause();
        }
        let _ = app.emit("launcher:status", st);
    }

    pub fn allowed(&self) -> bool {
        !self.status.lock().unwrap().blocked
    }

    pub fn locked_msg(&self) -> String {
        let st = self.get_status();
        if st.title.is_empty() {
            "Launcher terkunci".into()
        } else {
            format!("Launcher terkunci: {}", st.title)
        }
    }

    pub fn locate_fivem(&self) -> String {
        let saved = self.cfg.get().fivem_dir;
        if !saved.is_empty() && is_fivem_data(Path::new(&saved)) {
            return saved;
        }
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let candidate = PathBuf::from(local_app_data).join("FiveM");
            if let Some(norm) = normalise_fivem_dir(&candidate) {
                self.cfg.update(|c| c.fivem_dir = norm.clone());
                return norm;
            }
        }
        String::new()
    }

    pub fn get_nickname_info(&self) -> NicknameInfo {
        let path = match fivem_cfg_path() {
            Ok(p) => p,
            Err(e) => {
                return NicknameInfo {
                    ok: false,
                    value: String::new(),
                    source: String::new(),
                    path: String::new(),
                    cfg_value: String::new(),
                    exists: false,
                    running: false,
                    kept: String::new(),
                    error: Some(e),
                }
            }
        };

        let mut info = NicknameInfo {
            ok: true,
            value: String::new(),
            source: "fivem.cfg".into(),
            path: path.to_string_lossy().to_string(),
            cfg_value: String::new(),
            exists: false,
            running: is_fivem_running(),
            kept: self.cfg.get().kept_nick,
            error: None,
        };

        if let Ok(text) = std::fs::read_to_string(&path) {
            info.exists = true;
            if let Some(v) = read_nickname(&text) {
                info.cfg_value = v.clone();
                info.value = v;
            }
        }

        let app = self.locate_fivem();
        if !app.is_empty() {
            if let Some((v, dir)) = read_nick_override(&app) {
                if !v.trim().is_empty() {
                    info.value = v;
                    info.source = "Settings FiveM".into();
                    info.path = dir;
                }
            }
        }
        info
    }

    pub fn write_nickname_both(&self, name: &str) -> SettingsResult {
        let path = match fivem_cfg_path() {
            Ok(p) => p,
            Err(e) => return SettingsResult { ok: false, msg: e },
        };
        if let Err(e) = set_nickname_in_file(&path, name) {
            return SettingsResult {
                ok: false,
                msg: format!("Unable to write fivem.cfg: {e}"),
            };
        }
        let app = self.locate_fivem();
        if app.is_empty() {
            return SettingsResult {
                ok: true,
                msg: "Saved to fivem.cfg. FiveM folder is not set, so FiveM Settings was not updated.".into(),
            };
        }
        match write_nick_override(&app, name) {
            Ok(()) => {
                if name.is_empty() {
                    SettingsResult {
                        ok: true,
                        msg: "Nickname cleared from fivem.cfg and FiveM Settings.".into(),
                    }
                } else {
                    SettingsResult {
                        ok: true,
                        msg: "Saved to fivem.cfg and FiveM Settings.".into(),
                    }
                }
            }
            Err(e) if e == ERR_NO_NICK_STORE => SettingsResult {
                ok: true,
                msg: "Saved to fivem.cfg. FiveM Settings storage has no data yet.".into(),
            },
            Err(e) => SettingsResult {
                ok: false,
                msg: format!("Saved to fivem.cfg, but FiveM Settings could not be updated: {e}"),
            },
        }
    }

    pub fn connect_internal(&self, gate_id: &str) -> ConnectResult {
        if !self.allowed() {
            return ConnectResult {
                ok: false,
                msg: self.locked_msg(),
            };
        }
        let Some(gate) = self.cfg.gate(gate_id) else {
            return ConnectResult {
                ok: false,
                msg: "Unknown server gate.".into(),
            };
        };

        let fivem = self.locate_fivem();
        if fivem.is_empty() {
            return ConnectResult {
                ok: false,
                msg: "Select your FiveM folder first using the FiveM Location control.".into(),
            };
        }

        let settings = self.cfg.get().fivem_settings;
        match apply_fivem_settings(&fivem, &settings) {
            Ok(changed) => {
                if changed && is_fivem_running() {
                    return ConnectResult {
                        ok: false,
                        msg: "Lumora configuration was just applied. Quit FiveM completely, then click Connect again.".into(),
                    };
                }
            }
            Err(e) => {
                return ConnectResult {
                    ok: false,
                    msg: format!("Unable to apply FiveM settings: {e}"),
                }
            }
        }

        let note = apply_kept_nickname(self);

        let uri = format!("fivem://connect/{}:{}", gate.host, gate.port);
        if let Err(e) = Command::new("explorer.exe").arg(&uri).spawn() {
            return ConnectResult {
                ok: false,
                msg: format!("Unable to launch FiveM: {e}"),
            };
        }

        let mut msg = format!("Launching FiveM & connecting to {}…", gate.name);
        if !note.is_empty() {
            msg.push(' ');
            msg.push_str(&note);
        }
        ConnectResult { ok: true, msg }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct PlayerInfo {
    ok: bool,
    players: i32,
    max: i32,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectResult {
    pub ok: bool,
    pub msg: String,
}

#[derive(Deserialize)]
struct DynamicJson {
    #[serde(default)]
    clients: i32,
    #[serde(default)]
    sv_maxclients: String,
    #[serde(default)]
    hostname: String,
}

async fn fetch_dynamic(gate: &Gate) -> Result<PlayerInfo, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("http://{}:{}/dynamic.json", gate.host, gate.port);
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    let d: DynamicJson = resp.json().await.map_err(|e| e.to_string())?;
    let max = d.sv_maxclients.trim().parse::<i32>().unwrap_or(0);
    Ok(PlayerInfo {
        ok: true,
        players: d.clients,
        max,
        name: d.hostname,
        error: None,
    })
}

fn existing_dir(mut path: PathBuf) -> Option<PathBuf> {
    loop {
        if path.is_dir() {
            return Some(path);
        }
        if !path.pop() {
            return None;
        }
    }
}

// ---- Window Commands ----

#[tauri::command]
fn minimise(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.minimize();
    }
}

#[tauri::command]
fn quit(app: AppHandle, state: State<'_, Arc<AppState>>) {
    state.rpc.disconnect();
    app.exit(0);
}

#[tauri::command]
fn set_height(app: AppHandle, h: f64) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_size(Size::Logical(LogicalSize {
            width: WINDOW_WIDTH,
            height: h,
        }));
    }
}

// ---- Config & Navigation Commands ----

#[tauri::command]
fn get_config(state: State<'_, Arc<AppState>>) -> Config {
    state.cfg.get()
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) {
    if url.starts_with("https://") {
        let _ = app.opener().open_url(url, None::<&str>);
    }
}

#[tauri::command]
fn open_folder(path: String) {
    if !path.is_empty() {
        let _ = shell_open(&path, None);
    }
}

// ---- Gate / Network / Metrics / Discord / Pre-Flight Commands ----

#[tauri::command]
fn get_preflight(state: State<'_, Arc<AppState>>) -> PreflightStatus {
    let fivem = state.locate_fivem();
    check_preflight(&fivem)
}

#[tauri::command]
fn kill_fivem() -> KillResult {
    kill_fivem_processes()
}

#[tauri::command]
async fn get_players(state: State<'_, Arc<AppState>>) -> Result<PlayerInfo, String> {
    if !state.allowed() {
        return Ok(PlayerInfo {
            error: Some(state.locked_msg()),
            ..Default::default()
        });
    }
    let cfg = state.cfg.get();
    let mut last_err = String::from("tidak ada gate");
    for g in &cfg.gates {
        match fetch_dynamic(g).await {
            Ok(info) => return Ok(info),
            Err(e) => last_err = e,
        }
    }
    if !cfg.metrics_id.is_empty() {
        let m = get_metrics_cached(&cfg.metrics_id).await;
        if m.ok {
            return Ok(PlayerInfo {
                ok: true,
                players: m.players,
                max: 0,
                name: "Lumora Roleplay".into(),
                error: None,
            });
        }
    }
    Ok(PlayerInfo {
        error: Some(last_err),
        ..Default::default()
    })
}

#[tauri::command]
async fn test_gate(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    gate_id: String,
) -> Result<NetResult, String> {
    if !state.allowed() {
        return Ok(NetResult {
            gate: gate_id,
            host: String::new(),
            ok: false,
            sent: 0,
            recv: 0,
            loss: 0.0,
            min: 0.0,
            avg: 0.0,
            max: 0.0,
            jitter: 0.0,
            rating: String::new(),
            level: 0,
            error: Some(state.locked_msg()),
        });
    }
    let Some(gate) = state.cfg.gate(&gate_id) else {
        return Ok(NetResult {
            gate: gate_id,
            host: String::new(),
            ok: false,
            sent: 0,
            recv: 0,
            loss: 0.0,
            min: 0.0,
            avg: 0.0,
            max: 0.0,
            jitter: 0.0,
            rating: String::new(),
            level: 0,
            error: Some("Unknown gate".into()),
        });
    };
    Ok(run_gate_test(&app, gate).await)
}

#[tauri::command]
async fn get_metrics(state: State<'_, Arc<AppState>>) -> Result<Metrics, String> {
    if !state.allowed() {
        return Ok(Metrics {
            error: Some(state.locked_msg()),
            ..Default::default()
        });
    }
    let id = state.cfg.get().metrics_id;
    Ok(get_metrics_cached(&id).await)
}

#[tauri::command]
async fn get_discords(state: State<'_, Arc<AppState>>) -> Result<Vec<DiscordInfo>, String> {
    if !state.allowed() {
        return Ok(Vec::new());
    }
    Ok(fetch_discords(state.cfg.get().discords).await)
}

// ---- FiveM Discovery & Connect ----

#[tauri::command]
fn locate_fivem(state: State<'_, Arc<AppState>>) -> String {
    state.locate_fivem()
}

#[tauri::command]
async fn pick_fivem(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<String, String> {
    if !state.allowed() {
        return Err(state.locked_msg());
    }
    let mut builder = app
        .dialog()
        .file()
        .set_title("Select FiveM Application Data Folder (FiveM.app)");

    if let Ok(la) = std::env::var("LOCALAPPDATA") {
        if let Some(d) = existing_dir(PathBuf::from(la).join("FiveM")) {
            builder = builder.set_directory(d);
        }
    }

    let picked = tokio::task::spawn_blocking(move || builder.blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;

    let Some(fp) = picked else {
        return Ok(String::new());
    };
    let path = fp.into_path().map_err(|e| e.to_string())?;
    let Some(norm) = normalise_fivem_dir(&path) else {
        return Err(format!(
            "Invalid folder: no \"data\" subfolder found inside {}",
            path.display()
        ));
    };
    state.cfg.update(|c| c.fivem_dir = norm.clone());
    Ok(norm)
}

#[tauri::command]
fn connect(state: State<'_, Arc<AppState>>, gate_id: String) -> ConnectResult {
    state.connect_internal(&gate_id)
}

// ---- Cache Downloader, Smart Cleaner & Diagnostics Commands ----

#[tauri::command]
async fn get_cache_info(state: State<'_, Arc<AppState>>) -> Result<CacheInfo, String> {
    if !state.allowed() {
        return Ok(CacheInfo {
            error: Some(state.locked_msg()),
            ..Default::default()
        });
    }
    let cfg = state.cfg.get();
    let dir = default_download_dir(&cfg.download_dir);
    let fivem = state.locate_fivem();
    Ok(fetch_cache_info(&cfg.cache_url, &dir, &fivem).await)
}

#[tauri::command]
fn get_download_state(state: State<'_, Arc<AppState>>) -> DlProgress {
    state.dl.last_state()
}

#[tauri::command]
async fn pick_download_dir(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<String, String> {
    if !state.allowed() {
        return Err(state.locked_msg());
    }
    let current = default_download_dir(&state.cfg.get().download_dir);
    let mut builder = app
        .dialog()
        .file()
        .set_title("Select Cache Download Folder");
    if let Some(d) = existing_dir(PathBuf::from(current)) {
        builder = builder.set_directory(d);
    }
    let picked = tokio::task::spawn_blocking(move || builder.blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;
    let Some(fp) = picked else {
        return Ok(String::new());
    };
    let dir = fp
        .into_path()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .to_string();
    state.cfg.update(|c| c.download_dir = dir.clone());
    Ok(dir)
}

#[tauri::command]
async fn start_download(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    if !state.allowed() {
        return Err(state.locked_msg());
    }
    let cancel_rx = {
        let mut guard = state.dl.cancel_tx.lock().unwrap();
        if guard.is_some() {
            return Err("A download is already in progress.".into());
        }
        let (tx, rx) = watch::channel(false);
        *guard = Some(tx);
        rx
    };

    let st = Arc::clone(&state);
    let cfg = st.cfg.get();
    let dir = default_download_dir(&cfg.download_dir);
    let fivem = st.locate_fivem();

    tauri::async_runtime::spawn(async move {
        let res = run_download(&app, &st.dl, &cfg.cache_url, &dir, &fivem, cancel_rx).await;
        *st.dl.cancel_tx.lock().unwrap() = None;
        let mut last = st.dl.last_state();
        match res {
            Ok(()) => {}
            Err(e) if e == "__PAUSED__" => {
                last.state = "paused".into();
                last.speed = 0.0;
                last.eta = -1;
                last.message = Some("Paused".into());
                st.dl.publish(&app, last);
            }
            Err(e) => {
                last.state = "error".into();
                last.speed = 0.0;
                last.eta = -1;
                last.message = Some(e);
                st.dl.publish(&app, last);
            }
        }
    });
    Ok(())
}

#[tauri::command]
fn pause_download(state: State<'_, Arc<AppState>>) {
    state.dl.pause();
}

#[tauri::command]
async fn extract_cache(state: State<'_, Arc<AppState>>) -> Result<ExtractResult, String> {
    if !state.allowed() {
        return Ok(ExtractResult {
            ok: false,
            msg: state.locked_msg(),
            target: String::new(),
        });
    }
    let cfg = state.cfg.get();
    let dir = default_download_dir(&cfg.download_dir);
    let bin_path = PathBuf::from(&dir).join(BIN_NAME);
    let meta = match std::fs::metadata(&bin_path) {
        Ok(m) => m,
        Err(_) => {
            return Ok(ExtractResult {
                ok: false,
                msg: "Cache file has not been downloaded yet.".into(),
                target: String::new(),
            })
        }
    };
    let fivem = state.locate_fivem();
    let info = fetch_cache_info(&cfg.cache_url, &dir, &fivem).await;
    if info.size > 0 && meta.len() != info.size {
        return Ok(ExtractResult {
            ok: false,
            msg: "Cache download is not complete yet.".into(),
            target: String::new(),
        });
    }
    if fivem.is_empty() {
        return Ok(ExtractResult {
            ok: false,
            msg: "Select your FiveM Application Data folder first.".into(),
            target: String::new(),
        });
    }
    let target = PathBuf::from(&fivem)
        .join("data")
        .join("server-cache-priv")
        .to_string_lossy()
        .to_string();
    if info.exe_url.is_empty() {
        return Ok(ExtractResult {
            ok: false,
            msg: format!("{EXE_NAME} link was not found on CDN."),
            target,
        });
    }
    let exe_path = PathBuf::from(&dir).join(EXE_NAME);
    if let Err(e) = fetch_small_file(&info.exe_url, &exe_path).await {
        return Ok(ExtractResult {
            ok: false,
            msg: format!("Unable to download {EXE_NAME}: {e}"),
            target,
        });
    }
    if let Err(e) = shell_open(&exe_path.to_string_lossy(), Some(&dir)) {
        return Ok(ExtractResult {
            ok: false,
            msg: format!("Unable to launch installer: {e}"),
            target,
        });
    }
    Ok(ExtractResult {
        ok: true,
        target,
        msg: "Installer launched. Follow the on-screen steps to complete extraction.".into(),
    })
}

#[tauri::command]
fn scan_cache_cleaner(state: State<'_, Arc<AppState>>) -> CleanerScan {
    let fivem = state.locate_fivem();
    scan_cleaner(&fivem)
}

#[tauri::command]
fn clean_fivem_cache(state: State<'_, Arc<AppState>>, ids: Vec<String>) -> CleanResult {
    if !state.allowed() {
        return CleanResult {
            ok: false,
            freed_bytes: 0,
            deleted_files: 0,
            msg: state.locked_msg(),
        };
    }
    let fivem = state.locate_fivem();
    run_cleaner(&fivem, &ids)
}

#[tauri::command]
fn get_diagnostics(state: State<'_, Arc<AppState>>) -> DiagnosticsReport {
    let fivem = state.locate_fivem();
    build_diagnostics(&fivem, VERSION)
}

// ---- Settings: Nickname, Keybinds (+ Presets), Graphics & Mods, RPC ----

#[tauri::command]
fn get_nickname(state: State<'_, Arc<AppState>>) -> NicknameInfo {
    state.get_nickname_info()
}

#[tauri::command]
fn set_nickname(state: State<'_, Arc<AppState>>, name: String) -> SettingsResult {
    if !state.allowed() {
        return SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        };
    }
    let clean = if name.trim().is_empty() {
        String::new()
    } else {
        match valid_nickname(&name) {
            Ok(n) => n,
            Err(e) => return SettingsResult { ok: false, msg: e },
        }
    };
    if is_fivem_running() {
        return SettingsResult {
            ok: false,
            msg: "FiveM is currently open. Quit FiveM completely before saving, as FiveM overwrites fivem.cfg on exit.".into(),
        };
    }
    state.write_nickname_both(&clean)
}

#[tauri::command]
fn keep_nickname_cmd(state: State<'_, Arc<AppState>>, name: String) -> SettingsResult {
    keep_nickname(&state, &name)
}

#[tauri::command]
fn remove_kept_nickname_cmd(state: State<'_, Arc<AppState>>) -> SettingsResult {
    remove_kept_nickname(&state)
}

#[tauri::command]
fn get_keybinds(state: State<'_, Arc<AppState>>) -> KeybindList {
    read_keybinds_list(state.cfg.get().disabled_binds)
}

#[tauri::command]
fn save_keybinds(state: State<'_, Arc<AppState>>, items: Vec<Keybind>) -> SettingsResult {
    if !state.allowed() {
        return SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        };
    }
    match save_keybinds_file(items) {
        Ok((off, res)) => {
            state.cfg.update(|c| c.disabled_binds = off);
            res
        }
        Err(res) => res,
    }
}

#[tauri::command]
fn get_keybind_presets(state: State<'_, Arc<AppState>>) -> Vec<KeybindPreset> {
    state.cfg.get().keybind_presets
}

#[tauri::command]
fn save_keybind_preset(
    state: State<'_, Arc<AppState>>,
    name: String,
    binds: Vec<Keybind>,
) -> SettingsResult {
    let clean = name.trim();
    if clean.is_empty() || clean.chars().count() > 28 {
        return SettingsResult {
            ok: false,
            msg: "Preset name must be 1–28 characters.".into(),
        };
    }
    state.cfg.update(|c| {
        if let Some(existing) = c
            .keybind_presets
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(clean))
        {
            existing.name = clean.to_string();
            existing.binds = binds;
        } else {
            c.keybind_presets.push(KeybindPreset {
                name: clean.to_string(),
                binds,
            });
        }
    });
    SettingsResult {
        ok: true,
        msg: format!("Saved preset \"{clean}\"."),
    }
}

#[tauri::command]
fn delete_keybind_preset(state: State<'_, Arc<AppState>>, name: String) -> SettingsResult {
    let clean = name.trim();
    state.cfg.update(|c| {
        c.keybind_presets
            .retain(|p| !p.name.eq_ignore_ascii_case(clean));
    });
    SettingsResult {
        ok: true,
        msg: format!("Deleted preset \"{clean}\"."),
    }
}

#[tauri::command]
async fn get_server_keybinds_cmd(
    state: State<'_, Arc<AppState>>,
) -> Result<ServerKeybindList, String> {
    let id = state.cfg.get().metrics_id;
    Ok(get_server_keybinds(&id).await)
}

#[tauri::command]
async fn save_server_keybinds_cmd(
    state: State<'_, Arc<AppState>>,
    items: Vec<ServerBind>,
) -> Result<SettingsResult, String> {
    if !state.allowed() {
        return Ok(SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        });
    }
    let id = state.cfg.get().metrics_id;
    Ok(save_server_keybinds(&id, items).await)
}

#[tauri::command]
fn get_graphics_info_cmd(state: State<'_, Arc<AppState>>) -> GraphicsInfo {
    let fivem = state.locate_fivem();
    get_graphics_info(&fivem)
}

#[tauri::command]
fn apply_graphics_preset_cmd(
    state: State<'_, Arc<AppState>>,
    preset: String,
) -> SettingsResult {
    if !state.allowed() {
        return SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        };
    }
    apply_graphics_preset(&preset)
}

#[tauri::command]
fn toggle_mod_cmd(
    state: State<'_, Arc<AppState>>,
    name: String,
    enable: bool,
) -> SettingsResult {
    if !state.allowed() {
        return SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        };
    }
    let fivem = state.locate_fivem();
    toggle_mod_file(&fivem, &name, enable)
}

// ---- News, Discord RPC, Server Online Notify, Account / Whitelist ----

#[tauri::command]
async fn get_server_feed() -> Result<ServerFeed, String> {
    Ok(fetch_server_feed().await)
}

#[tauri::command]
fn get_rpc_status(state: State<'_, Arc<AppState>>) -> RpcStatus {
    let cfg = state.cfg.get();
    state.rpc.snapshot(cfg.rpc_enabled, &cfg.rpc_client_id)
}

#[tauri::command]
fn set_rpc_config(
    state: State<'_, Arc<AppState>>,
    enabled: bool,
    client_id: String,
) -> RpcStatus {
    let clean_id = client_id.trim().to_string();
    state.cfg.update(|c| {
        c.rpc_enabled = enabled;
        c.rpc_client_id = clean_id.clone();
    });
    state
        .rpc
        .update_presence(enabled, &clean_id, is_fivem_running(), None)
}

#[tauri::command]
fn get_watch_state(state: State<'_, Arc<AppState>>) -> WatchState {
    state.watcher.get()
}

#[tauri::command]
fn set_watch_state(
    state: State<'_, Arc<AppState>>,
    watching: bool,
    auto_connect: bool,
    gate_id: String,
) -> WatchState {
    let target_gate = if gate_id.is_empty() {
        state
            .cfg
            .get()
            .gates
            .first()
            .map(|g| g.id.clone())
            .unwrap_or_else(|| "main".into())
    } else {
        gate_id
    };
    state.watcher.set(watching, auto_connect, target_gate)
}

#[tauri::command]
fn test_toast_notification() -> SettingsResult {
    match send_windows_toast(
        "Lumora Launcher",
        "Windows notifications are active — you will be alerted when the server comes online.",
    ) {
        Ok(()) => SettingsResult {
            ok: true,
            msg: "Test notification sent to Windows.".into(),
        },
        Err(e) => SettingsResult { ok: false, msg: e },
    }
}

#[tauri::command]
async fn get_account_profile(state: State<'_, Arc<AppState>>) -> Result<AccountProfile, String> {
    let cfg = state.cfg.get();
    Ok(fetch_account_profile(&cfg.discord_client_id, &cfg.account_api_url, cfg.discord_user).await)
}

#[tauri::command]
fn set_account_endpoints(
    state: State<'_, Arc<AppState>>,
    discord_client_id: String,
    account_api_url: String,
) -> SettingsResult {
    let cid = discord_client_id.trim().to_string();
    let api = account_api_url.trim().to_string();
    if !api.is_empty() && !api.starts_with("https://") && !api.starts_with("http://127.0.0.1") {
        return SettingsResult {
            ok: false,
            msg: "Account API URL must start with https://".into(),
        };
    }
    state.cfg.update(|c| {
        c.discord_client_id = cid;
        c.account_api_url = api;
    });
    SettingsResult {
        ok: true,
        msg: "Saved Discord and Whitelist API settings.".into(),
    }
}

#[tauri::command]
async fn login_discord_cmd(state: State<'_, Arc<AppState>>) -> Result<AccountProfile, String> {
    if !state.allowed() {
        return Err(state.locked_msg());
    }
    let cfg = state.cfg.get();
    let user = login_discord_oauth(&cfg.discord_client_id).await?;
    state.cfg.update(|c| c.discord_user = Some(user.clone()));
    Ok(fetch_account_profile(&cfg.discord_client_id, &cfg.account_api_url, Some(user)).await)
}

#[tauri::command]
async fn logout_discord_cmd(state: State<'_, Arc<AppState>>) -> Result<AccountProfile, String> {
    let cfg = state.cfg.update(|c| c.discord_user = None);
    Ok(fetch_account_profile(&cfg.discord_client_id, &cfg.account_api_url, None).await)
}

// ---- Status Gate & Self-Update Commands ----

#[tauri::command]
fn get_status(state: State<'_, Arc<AppState>>) -> LauncherStatus {
    state.get_status()
}

#[tauri::command]
async fn check_status(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<LauncherStatus, String> {
    let st = fetch_remote_status().await;
    state.set_status(&app, st.clone());
    Ok(st)
}

#[tauri::command]
async fn get_release_notes_cmd(version: String) -> Result<ReleaseNotes, String> {
    Ok(get_release_notes(&version).await)
}

#[tauri::command]
async fn start_update(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let st = state.get_status();
    if !st.self_update {
        return Err("Automatic update is unavailable; use manual download instead.".into());
    }
    {
        let mut updating = state.updating.lock().unwrap();
        if *updating {
            return Err("An update is already in progress.".into());
        }
        *updating = true;
    }

    let st_arc = Arc::clone(&state);
    tauri::async_runtime::spawn(async move {
        let res = run_self_update(&app, st).await;
        *st_arc.updating.lock().unwrap() = false;
        if let Err(err) = res {
            let _ = app.emit(
                "update:progress",
                UpdateProgress {
                    state: "error".into(),
                    done: 0,
                    total: 0,
                    speed: 0.0,
                    error: Some(err),
                },
            );
        }
    });
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = Arc::new(AppState::new());
    let startup_state = Arc::clone(&app_state);
    let rpc_state = Arc::clone(&app_state);
    let watch_state = Arc::clone(&app_state);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .setup(move |app| {
            std::thread::spawn(cleanup_update);

            // 1) Status version gate loop
            let handle = app.handle().clone();
            let st = Arc::clone(&startup_state);
            tauri::async_runtime::spawn(async move {
                loop {
                    let status = fetch_remote_status().await;
                    let wait = if status.state == "offline" {
                        STATUS_RETRY
                    } else {
                        STATUS_REFRESH
                    };
                    st.set_status(&handle, status);
                    tokio::time::sleep(wait).await;
                }
            });

            // 2) Discord Rich Presence sync loop
            let st_rpc = Arc::clone(&rpc_state);
            tauri::async_runtime::spawn(async move {
                loop {
                    let cfg = st_rpc.cfg.get();
                    if cfg.rpc_enabled && !cfg.rpc_client_id.trim().is_empty() {
                        let players = if !cfg.metrics_id.is_empty() {
                            let m = get_metrics_cached(&cfg.metrics_id).await;
                            if m.ok { Some(m.players) } else { None }
                        } else {
                            None
                        };
                        let _ = st_rpc.rpc.update_presence(
                            cfg.rpc_enabled,
                            &cfg.rpc_client_id,
                            is_fivem_running(),
                            players,
                        );
                    }
                    tokio::time::sleep(Duration::from_secs(20)).await;
                }
            });

            // 3) Server Online Watcher + Windows Toast loop
            let watch_handle = app.handle().clone();
            let st_watch = Arc::clone(&watch_state);
            tauri::async_runtime::spawn(async move {
                loop {
                    let ws = st_watch.watcher.get();
                    if ws.watching && st_watch.allowed() {
                        if let Some(gate) = st_watch.cfg.gate(&ws.gate_id) {
                            let addr = format!("{}:{}", gate.host, gate.port);
                            let online = tokio::time::timeout(
                                Duration::from_secs(2),
                                TcpStream::connect(&addr),
                            )
                            .await
                            .ok()
                            .and_then(|r| r.ok())
                            .is_some();

                            if online {
                                let toast_body = if ws.auto_connect {
                                    format!("{} is online! Launching FiveM automatically…", gate.name)
                                } else {
                                    format!("{} is back online and ready to join.", gate.name)
                                };
                                let _ = send_windows_toast("Lumora Roleplay Online!", &toast_body);
                                let next_ws = st_watch.watcher.mark_triggered(toast_body);
                                let _ = watch_handle.emit("watch:triggered", next_ws);
                                if ws.auto_connect {
                                    let res = st_watch.connect_internal(&gate.id);
                                    let _ = watch_handle.emit("connect:status", res);
                                }
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(10)).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            minimise,
            quit,
            set_height,
            get_config,
            open_url,
            open_folder,
            get_preflight,
            kill_fivem,
            get_players,
            test_gate,
            get_metrics,
            get_discords,
            locate_fivem,
            pick_fivem,
            connect,
            get_cache_info,
            get_download_state,
            pick_download_dir,
            start_download,
            pause_download,
            extract_cache,
            scan_cache_cleaner,
            clean_fivem_cache,
            get_diagnostics,
            get_nickname,
            set_nickname,
            keep_nickname_cmd,
            remove_kept_nickname_cmd,
            get_keybinds,
            save_keybinds,
            get_keybind_presets,
            save_keybind_preset,
            delete_keybind_preset,
            get_server_keybinds_cmd,
            save_server_keybinds_cmd,
            get_graphics_info_cmd,
            apply_graphics_preset_cmd,
            toggle_mod_cmd,
            get_server_feed,
            get_rpc_status,
            set_rpc_config,
            get_watch_state,
            set_watch_state,
            test_toast_notification,
            get_account_profile,
            set_account_endpoints,
            login_discord_cmd,
            logout_discord_cmd,
            get_status,
            check_status,
            get_release_notes_cmd,
            start_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lumora Launcher");
}
