use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;

use crate::fivem_ini::is_fivem_running;
use crate::settings::{commit_cfg, fivem_cfg_path, SettingsResult};

const MAX_KEYBINDS: usize = 200;
const MAX_BIND_CMD_LEN: usize = 200;

static RE_BIND_LINE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^\s*bind\s+(\S+)\s+(\S+)\s*(.*?)\s*$").unwrap());
pub static RE_BIND_TOKEN: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Za-z0-9_]{1,32}$").unwrap());

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Keybind {
    pub mapper: String,
    pub key: String,
    pub command: String,
    #[serde(default)]
    pub disabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeybindList {
    pub ok: bool,
    pub items: Vec<Keybind>,
    pub path: String,
    pub exists: bool,
    pub running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn split_cfg(text: &str) -> (Vec<String>, &'static str) {
    let eol = if !text.contains("\r\n") && text.contains('\n') {
        "\n"
    } else {
        "\r\n"
    };
    if text.is_empty() {
        return (Vec::new(), eol);
    }
    let mut lines: Vec<String> = text
        .replace("\r\n", "\n")
        .split('\n')
        .map(String::from)
        .collect();
    if lines.last().map(|s| s.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    (lines, eol)
}

pub fn parse_bind_line(line: &str) -> Option<Keybind> {
    let cap = RE_BIND_LINE.captures(line)?;
    let cmd_raw = cap.get(3)?.as_str();
    if cmd_raw.is_empty() {
        return None;
    }
    let cmd = if cmd_raw.len() >= 2 && cmd_raw.starts_with('"') && cmd_raw.ends_with('"') {
        &cmd_raw[1..cmd_raw.len() - 1]
    } else {
        cmd_raw
    };
    Some(Keybind {
        mapper: cap.get(1)?.as_str().to_ascii_uppercase(),
        key: cap.get(2)?.as_str().to_ascii_uppercase(),
        command: cmd.to_string(),
        disabled: false,
    })
}

pub fn parse_keybinds(text: &str) -> Vec<Keybind> {
    let (lines, _) = split_cfg(text);
    lines
        .iter()
        .filter_map(|l| parse_bind_line(l))
        .collect()
}

pub fn valid_keybind(mut b: Keybind) -> Result<Keybind, String> {
    b.mapper = b.mapper.trim().to_ascii_uppercase();
    b.key = b.key.trim().to_ascii_uppercase();
    b.command = b.command.trim().to_string();
    if b.mapper.is_empty() {
        b.mapper = "KEYBOARD".into();
    }
    if !RE_BIND_TOKEN.is_match(&b.mapper) {
        return Err(format!("Invalid input mapper \"{}\".", b.mapper));
    }
    if !RE_BIND_TOKEN.is_match(&b.key) {
        return Err(format!(
            "Invalid key \"{}\" (use letters, numbers, and underscores, e.g. I, F5, NUMPAD0).",
            b.key
        ));
    }
    if b.command.is_empty() {
        return Err(format!("Command for key {} is empty.", b.key));
    }
    if b.command.chars().count() > MAX_BIND_CMD_LEN {
        return Err(format!(
            "Command for key {} is too long (maximum {} characters).",
            b.key, MAX_BIND_CMD_LEN
        ));
    }
    for ch in b.command.chars() {
        if ch.is_control() || ch == '"' || ch == '\\' || ch == ';' {
            return Err(format!(
                r#"Command for key {} cannot contain quotes ("), backslashes (\), semicolons (;), or control characters."#,
                b.key
            ));
        }
    }
    Ok(b)
}

pub fn valid_keybinds(items: Vec<Keybind>) -> Result<Vec<Keybind>, String> {
    if items.len() > MAX_KEYBINDS {
        return Err(format!("Too many keybinds (maximum {MAX_KEYBINDS})."));
    }
    let mut out = Vec::with_capacity(items.len());
    let mut seen = HashSet::new();
    for item in items {
        let v = valid_keybind(item)?;
        if !v.disabled {
            let id = format!("{} {}", v.mapper, v.key);
            if !seen.insert(id) {
                return Err(format!(
                    "Key {} is bound twice. Each key can only have one active command.",
                    v.key
                ));
            }
        }
        out.push(v);
    }
    Ok(out)
}

fn bind_line(b: &Keybind) -> String {
    format!(r#"bind {} {} "{}""#, b.mapper, b.key, b.command)
}

pub fn apply_keybinds(text: &str, binds: &[Keybind]) -> String {
    let (lines, eol) = split_cfg(text);
    let news: Vec<String> = binds.iter().map(bind_line).collect();
    let mut out = Vec::with_capacity(lines.len());
    let mut at: Option<usize> = None;

    for line in lines {
        if parse_bind_line(&line).is_some() {
            if at.is_none() {
                at = Some(out.len());
            }
            continue;
        }
        out.push(line);
    }

    let insert_at = at.unwrap_or_else(|| {
        for (i, l) in out.iter().enumerate() {
            if l.trim().eq_ignore_ascii_case("unbindall") {
                return i + 1;
            }
        }
        out.len()
    });

    let mut res = Vec::with_capacity(out.len() + news.len());
    res.extend_from_slice(&out[..insert_at]);
    res.extend(news);
    res.extend_from_slice(&out[insert_at..]);

    if res.is_empty() {
        String::new()
    } else {
        format!("{}{}", res.join(eol), eol)
    }
}

pub fn read_keybinds_list(disabled_binds: Vec<Keybind>) -> KeybindList {
    let path = match fivem_cfg_path() {
        Ok(p) => p,
        Err(e) => {
            return KeybindList {
                ok: false,
                items: Vec::new(),
                path: String::new(),
                exists: false,
                running: false,
                error: Some(e),
            }
        }
    };

    let mut res = KeybindList {
        ok: true,
        items: Vec::new(),
        path: path.to_string_lossy().to_string(),
        exists: false,
        running: is_fivem_running(),
        error: None,
    };

    match fs::read_to_string(&path) {
        Ok(text) => {
            res.exists = true;
            res.items = parse_keybinds(&text);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            res.ok = false;
            res.error = Some(e.to_string());
        }
    }

    for mut d in disabled_binds {
        d.disabled = true;
        res.items.push(d);
    }
    res
}

pub fn save_keybinds_file(items: Vec<Keybind>) -> Result<(Vec<Keybind>, SettingsResult), SettingsResult> {
    let binds = valid_keybinds(items).map_err(|msg| SettingsResult { ok: false, msg })?;
    if is_fivem_running() {
        return Err(SettingsResult {
            ok: false,
            msg: "FiveM is currently open. Quit FiveM completely before saving, as FiveM overwrites fivem.cfg on exit.".into(),
        });
    }

    let mut on = Vec::new();
    let mut off = Vec::new();
    for b in binds {
        if b.disabled {
            off.push(b);
        } else {
            on.push(b);
        }
    }

    let path = fivem_cfg_path().map_err(|msg| SettingsResult { ok: false, msg })?;
    let (orig, exists) = match fs::read(&path) {
        Ok(b) => (b, true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), false),
        Err(e) => {
            return Err(SettingsResult {
                ok: false,
                msg: format!("Unable to read fivem.cfg: {e}"),
            })
        }
    };
    let orig_text = String::from_utf8_lossy(&orig).to_string();
    let next = apply_keybinds(&orig_text, &on);
    if (exists && next != orig_text) || (!exists && !on.is_empty()) {
        commit_cfg(&path, &orig, exists, &next).map_err(|e| SettingsResult {
            ok: false,
            msg: format!("Unable to write fivem.cfg: {e}"),
        })?;
    }

    let msg = format!("Saved: {} active, {} disabled.", on.len(), off.len());
    Ok((off, SettingsResult { ok: true, msg }))
}
