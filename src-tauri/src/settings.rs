use once_cell::sync::Lazy;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_NICKNAME: usize = 30;

static RE_NICKNAME: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?i)^\s*(?:seta|sets|set)\s+"?cl_nickname"?(?:\s|$)"#).unwrap());

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NicknameInfo {
    pub ok: bool,
    pub value: String,
    pub source: String,
    pub path: String,
    pub cfg_value: String,
    pub exists: bool,
    pub running: bool,
    pub kept: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResult {
    pub ok: bool,
    pub msg: String,
}

pub fn fivem_cfg_path() -> Result<PathBuf, String> {
    let base = dirs::config_dir().ok_or_else(|| "Unable to locate AppData folder.".to_string())?;
    Ok(base.join("CitizenFX").join("fivem.cfg"))
}

pub fn valid_nickname(input: &str) -> Result<String, String> {
    let n = input.trim();
    if n.is_empty() {
        return Err("Enter a nickname.".into());
    }
    if n.chars().count() > MAX_NICKNAME {
        return Err("Nickname is too long (maximum 30 characters).".into());
    }
    for ch in n.chars() {
        if ch.is_control() || ch == '"' || ch == '\\' || ch == ';' {
            return Err(r#"Nickname cannot contain quotes ("), backslashes (\), semicolons (;), or control characters."#.into());
        }
    }
    Ok(n.to_string())
}

pub fn read_nickname(text: &str) -> Option<String> {
    for line in text.replace("\r\n", "\n").split('\n') {
        if !RE_NICKNAME.is_match(line) {
            continue;
        }
        let fields: Vec<&str> = line.trim().splitn(5, '"').collect();
        if fields.len() >= 4 {
            return Some(fields[3].to_string());
        }
        return Some(String::new());
    }
    None
}

pub fn commit_cfg(path: &Path, orig: &[u8], exists: bool, next: &str) -> Result<(), String> {
    if exists {
        let bak = PathBuf::from(format!("{}.lumorabak", path.display()));
        if !bak.exists() {
            let _ = fs::write(&bak, orig);
        }
    } else if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    fs::write(&tmp, next).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

pub fn set_nickname_in_file(path: &Path, name: &str) -> Result<bool, String> {
    let (orig, exists) = match fs::read(path) {
        Ok(b) => (b, true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), false),
        Err(e) => return Err(e.to_string()),
    };
    let text = String::from_utf8_lossy(&orig).to_string();
    let eol = if exists && !text.contains("\r\n") && text.contains('\n') {
        "\n"
    } else {
        "\r\n"
    };

    let mut lines: Vec<String> = if text.is_empty() {
        Vec::new()
    } else {
        let mut ls: Vec<String> = text
            .replace("\r\n", "\n")
            .split('\n')
            .map(String::from)
            .collect();
        if ls.last().map(|s| s.is_empty()).unwrap_or(false) {
            ls.pop();
        }
        ls
    };

    let want = format!(r#"seta "cl_nickname" "{name}""#);
    let mut out = Vec::with_capacity(lines.len() + 1);
    let mut placed = false;
    for line in lines.drain(..) {
        if !RE_NICKNAME.is_match(&line) {
            out.push(line);
            continue;
        }
        if !name.is_empty() && !placed {
            out.push(want.clone());
            placed = true;
        }
    }
    if !name.is_empty() && !placed {
        out.push(want);
    }

    let next = if out.is_empty() {
        String::new()
    } else {
        format!("{}{}", out.join(eol), eol)
    };

    if (exists && next == text) || (!exists && name.is_empty()) {
        return Ok(false);
    }
    commit_cfg(path, &orig, exists, &next)?;
    Ok(true)
}
