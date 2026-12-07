use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::fivem_ini::is_fivem_running;
use crate::keybinds::{split_cfg, RE_BIND_TOKEN};
use crate::metrics::fetch_server_doc;
use crate::settings::{commit_cfg, fivem_cfg_path, SettingsResult};

const RES_TTL: Duration = Duration::from_secs(600);

static RE_RBIND_LINE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^\s*rbind\s+(\S+)\s+(\S+)\s+(\S+)\s*(.*?)\s*$").unwrap());

static RES_CACHE: Lazy<Mutex<Option<(HashSet<String>, Instant)>>> = Lazy::new(|| Mutex::new(None));

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerBind {
    pub resource: String,
    pub mapper: String,
    pub key: String,
    pub command: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerKeybindList {
    pub ok: bool,
    pub items: Vec<ServerBind>,
    pub running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

async fn server_resources(metrics_id: &str) -> Result<HashSet<String>, String> {
    {
        let guard = RES_CACHE.lock().unwrap();
        if let Some((set, at)) = guard.as_ref() {
            if at.elapsed() < RES_TTL {
                return Ok(set.clone());
            }
        }
    }

    match fetch_server_doc(metrics_id).await {
        Ok(doc) => {
            if doc.resources.is_empty() {
                return Err("Resource list from 5metrics is empty.".into());
            }
            let set: HashSet<String> = doc
                .resources
                .into_iter()
                .map(|r| r.trim().to_ascii_lowercase())
                .filter(|r| !r.is_empty())
                .collect();
            let mut guard = RES_CACHE.lock().unwrap();
            *guard = Some((set.clone(), Instant::now()));
            Ok(set)
        }
        Err(err) => {
            let guard = RES_CACHE.lock().unwrap();
            if let Some((set, _)) = guard.as_ref() {
                return Ok(set.clone());
            }
            Err(format!("Unable to load resource list from 5metrics: {err}"))
        }
    }
}

fn parse_rbind_line(line: &str) -> Option<ServerBind> {
    let cap = RE_RBIND_LINE.captures(line)?;
    let cmd_raw = cap.get(4)?.as_str();
    if cmd_raw.is_empty() {
        return None;
    }
    let cmd = if cmd_raw.len() >= 2 && cmd_raw.starts_with('"') && cmd_raw.ends_with('"') {
        &cmd_raw[1..cmd_raw.len() - 1]
    } else {
        cmd_raw
    };
    Some(ServerBind {
        resource: cap.get(1)?.as_str().to_string(),
        mapper: cap.get(2)?.as_str().to_ascii_uppercase(),
        key: cap.get(3)?.as_str().to_ascii_uppercase(),
        command: cmd.to_string(),
    })
}

fn parse_server_binds(text: &str, set: &HashSet<String>) -> Vec<ServerBind> {
    let (lines, _) = split_cfg(text);
    lines
        .iter()
        .filter_map(|l| parse_rbind_line(l))
        .filter(|b| set.contains(&b.resource.to_ascii_lowercase()))
        .collect()
}

fn apply_server_binds(
    text: &str,
    set: &HashSet<String>,
    edits: &[ServerBind],
) -> Result<String, String> {
    let (mut lines, eol) = split_cfg(text);
    let mut n = 0usize;
    let mut changed = 0usize;

    for line in &mut lines {
        let Some(b) = parse_rbind_line(line) else {
            continue;
        };
        if !set.contains(&b.resource.to_ascii_lowercase()) {
            continue;
        }
        let Some(e) = edits.get(n) else {
            return Err("Keybind list changed; reload before saving.".into());
        };
        n += 1;
        if e.resource != b.resource || e.command != b.command {
            return Err("Keybind list changed; reload before saving.".into());
        }
        let mut mapper = e.mapper.trim().to_ascii_uppercase();
        let key = e.key.trim().to_ascii_uppercase();
        if mapper.is_empty() {
            mapper = "KEYBOARD".into();
        }
        if !RE_BIND_TOKEN.is_match(&mapper) {
            return Err(format!("Invalid input mapper \"{mapper}\"."));
        }
        if !RE_BIND_TOKEN.is_match(&key) {
            return Err(format!(
                "Invalid key \"{key}\" (use letters, numbers, and underscores, e.g. I, F5, NUMPAD0)."
            ));
        }
        if mapper != b.mapper || key != b.key {
            changed += 1;
            *line = format!(r#"rbind {} {} {} "{}""#, b.resource, mapper, key, b.command);
        }
    }

    if n != edits.len() {
        return Err("Keybind list changed; reload before saving.".into());
    }
    if changed == 0 {
        return Ok(text.to_string());
    }
    Ok(format!("{}{}", lines.join(eol), eol))
}

pub async fn get_server_keybinds(metrics_id: &str) -> ServerKeybindList {
    let running = is_fivem_running();
    let set = match server_resources(metrics_id).await {
        Ok(s) => s,
        Err(e) => {
            return ServerKeybindList {
                ok: false,
                items: Vec::new(),
                running,
                error: Some(e),
            }
        }
    };
    let path = match fivem_cfg_path() {
        Ok(p) => p,
        Err(e) => {
            return ServerKeybindList {
                ok: false,
                items: Vec::new(),
                running,
                error: Some(e),
            }
        }
    };
    match fs::read_to_string(&path) {
        Ok(text) => ServerKeybindList {
            ok: true,
            items: parse_server_binds(&text, &set),
            running,
            error: None,
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => ServerKeybindList {
            ok: true,
            items: Vec::new(),
            running,
            error: None,
        },
        Err(e) => ServerKeybindList {
            ok: false,
            items: Vec::new(),
            running,
            error: Some(e.to_string()),
        },
    }
}

pub async fn save_server_keybinds(metrics_id: &str, items: Vec<ServerBind>) -> SettingsResult {
    if is_fivem_running() {
        return SettingsResult {
            ok: false,
            msg: "FiveM is currently open. Quit FiveM completely before saving, as FiveM overwrites fivem.cfg on exit.".into(),
        };
    }
    let set = match server_resources(metrics_id).await {
        Ok(s) => s,
        Err(e) => return SettingsResult { ok: false, msg: e },
    };
    let path = match fivem_cfg_path() {
        Ok(p) => p,
        Err(e) => return SettingsResult { ok: false, msg: e },
    };
    let orig = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            return SettingsResult {
                ok: false,
                msg: format!("Unable to read fivem.cfg: {e}"),
            }
        }
    };
    let orig_text = String::from_utf8_lossy(&orig).to_string();
    let next = match apply_server_binds(&orig_text, &set, &items) {
        Ok(n) => n,
        Err(e) => return SettingsResult { ok: false, msg: e },
    };
    if next == orig_text {
        return SettingsResult {
            ok: true,
            msg: "No changes to save.".into(),
        };
    }
    if let Err(e) = commit_cfg(&path, &orig, true, &next) {
        return SettingsResult {
            ok: false,
            msg: format!("Unable to write fivem.cfg: {e}"),
        };
    }
    SettingsResult {
        ok: true,
        msg: "Keybinds saved.".into(),
    }
}
