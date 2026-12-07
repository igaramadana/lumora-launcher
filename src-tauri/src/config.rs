use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::fivem_ini::{default_fivem_settings, migrate_fivem_settings, Setting};
use crate::keybinds::Keybind;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gate {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordLink {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeybindPreset {
    pub name: String,
    pub binds: Vec<Keybind>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SavedDiscordUser {
    pub id: String,
    pub username: String,
    pub global_name: String,
    pub avatar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub discords: Vec<DiscordLink>,
    #[serde(default)]
    pub download_dir: String,
    #[serde(default)]
    pub fivem_dir: String,
    #[serde(default)]
    pub cache_url: String,
    #[serde(default)]
    pub metrics_id: String,
    #[serde(default)]
    pub fivem_settings: Vec<Setting>,
    #[serde(default)]
    pub gates: Vec<Gate>,
    #[serde(default)]
    pub disabled_binds: Vec<Keybind>,
    #[serde(default)]
    pub keybind_presets: Vec<KeybindPreset>,
    #[serde(default)]
    pub kept_nick: String,
    #[serde(default = "default_true")]
    pub rpc_enabled: bool,
    #[serde(default)]
    pub rpc_client_id: String,
    #[serde(default)]
    pub discord_client_id: String,
    #[serde(default)]
    pub account_api_url: String,
    #[serde(default)]
    pub discord_user: Option<SavedDiscordUser>,
}

fn default_true() -> bool {
    true
}

pub fn default_config() -> Config {
    Config {
        discords: vec![
            DiscordLink {
                name: "Lumora Roleplay".into(),
                url: "https://discord.gg/lumorarp".into(),
            },
            DiscordLink {
                name: "Lumora Community".into(),
                url: "https://discord.gg/lumoracommunity".into(),
            },
        ],
        download_dir: String::new(),
        fivem_dir: String::new(),
        cache_url: "http://cdn.vibegames.net/4bec3c22-1fe8-4670-9cf4-577b64f82ba1/files".into(),
        metrics_id: "zjovk4d".into(),
        fivem_settings: default_fivem_settings(),
        gates: vec![Gate {
            id: "main".into(),
            name: "Main Gate".into(),
            host: "151.243.226.89".into(),
            port: 30120,
        }],
        disabled_binds: Vec::new(),
        keybind_presets: Vec::new(),
        kept_nick: String::new(),
        rpc_enabled: true,
        rpc_client_id: String::new(),
        discord_client_id: String::new(),
        account_api_url: String::new(),
        discord_user: None,
    }
}

pub fn app_data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(std::env::temp_dir);
    base.join("LumoraLauncher")
}

pub struct ConfigStore {
    path: PathBuf,
    cfg: Mutex<Config>,
}

impl ConfigStore {
    pub fn new(path: PathBuf) -> Self {
        let mut cfg = default_config();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut parsed) = serde_json::from_str::<Config>(&raw) {
                let d = default_config();
                if parsed.discords.is_empty() {
                    parsed.discords = d.discords;
                }
                if parsed.cache_url.is_empty()
                    || parsed.cache_url == "https://cdn.lumorarp.com/?lang=id"
                {
                    parsed.cache_url = d.cache_url;
                }
                if parsed.metrics_id.is_empty() || parsed.metrics_id == "lumora" {
                    parsed.metrics_id = d.metrics_id;
                }
                if parsed.fivem_settings.is_empty() {
                    parsed.fivem_settings = d.fivem_settings;
                } else {
                    parsed.fivem_settings =
                        migrate_fivem_settings(&parsed.fivem_settings, &d.fivem_settings);
                }
                let is_placeholder_gates = parsed.gates.is_empty()
                    || parsed
                        .gates
                        .iter()
                        .all(|g| g.host.ends_with(".lumorarp.com"));
                if is_placeholder_gates {
                    parsed.gates = d.gates;
                }
                cfg = parsed;
            }
        }
        Self {
            path,
            cfg: Mutex::new(cfg),
        }
    }

    pub fn get(&self) -> Config {
        self.cfg.lock().unwrap().clone()
    }

    pub fn update<F>(&self, f: F) -> Config
    where
        F: FnOnce(&mut Config),
    {
        let mut guard = self.cfg.lock().unwrap();
        f(&mut guard);
        if let Ok(json) = serde_json::to_string_pretty(&*guard) {
            if let Some(parent) = self.path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&self.path, json);
        }
        guard.clone()
    }

    pub fn gate(&self, id: &str) -> Option<Gate> {
        self.get().gates.into_iter().find(|g| g.id == id)
    }
}

pub fn is_fivem_data(dir: &Path) -> bool {
    dir.join("data").is_dir()
}

pub fn normalise_fivem_dir(dir: &Path) -> Option<String> {
    let base_is_app = dir
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.eq_ignore_ascii_case("FiveM.app"))
        .unwrap_or(false);

    if is_fivem_data(dir) && base_is_app {
        return Some(dir.to_string_lossy().to_string());
    }
    let sub = dir.join("FiveM.app");
    if is_fivem_data(&sub) {
        return Some(sub.to_string_lossy().to_string());
    }
    if is_fivem_data(dir) {
        return Some(dir.to_string_lossy().to_string());
    }
    None
}
