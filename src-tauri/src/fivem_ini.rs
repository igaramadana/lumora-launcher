use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    pub key: String,
    pub value: String,
}

pub fn default_fivem_settings() -> Vec<Setting> {
    vec![
        Setting {
            key: "PoolSizesIncrease".into(),
            value: r#"{"AnimStore":20480,"CMoveObject":75,"FragmentStore":14000,"OcclusionInteriorInfo":20,"OcclusionPathNode":5000,"OcclusionPortalEntity":750,"OcclusionPortalInfo":750,"PortalInst":225,"ScaleformStore":200,"StaticBounds":5000,"TxdStore":26000}"#.into(),
        },
        Setting {
            key: "DefaultBuild".into(),
            value: "3889".into(),
        },
        Setting {
            key: "SavedBuildNumber".into(),
            value: "2612".into(),
        },
    ]
}

pub fn migrate_fivem_settings(saved: &[Setting], current: &[Setting]) -> Vec<Setting> {
    let retired: &[(&str, &[&str])] = &[("DefaultBuild", &["3258"])];
    let mut out = saved.to_vec();
    for item in &mut out {
        for (k, olds) in retired {
            if item.key == *k && olds.contains(&item.value.as_str()) {
                if let Some(curr) = current.iter().find(|c| c.key == item.key) {
                    item.value = curr.value.clone();
                }
            }
        }
    }
    out
}

#[cfg(windows)]
pub fn is_fivem_running() -> bool {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return false;
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        let mut running = false;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let len = pe
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pe.szExeFile.len());
                let name = String::from_utf16_lossy(&pe.szExeFile[..len]);
                if name.eq_ignore_ascii_case("FiveM.exe") {
                    running = true;
                    break;
                }
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        running
    }
}

#[cfg(not(windows))]
pub fn is_fivem_running() -> bool {
    false
}

fn find_game_section(lines: &[String]) -> (Option<usize>, usize) {
    let mut start: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if let Some(s) = start {
                return (Some(s), i);
            }
            if trimmed.eq_ignore_ascii_case("[Game]") {
                start = Some(i + 1);
            }
        }
    }
    (start, lines.len())
}

pub fn apply_fivem_settings(app_dir: &str, settings: &[Setting]) -> Result<bool, String> {
    if app_dir.is_empty() {
        return Err("FiveM Application Data folder has not been selected.".into());
    }
    let dir_path = Path::new(app_dir);
    let mut path: PathBuf = dir_path.join("CitizenFX.ini");
    if let Ok(entries) = fs::read_dir(dir_path) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("CitizenFX.ini")
            {
                path = entry.path();
                break;
            }
        }
    }

    let (orig_bytes, exists) = match fs::read(&path) {
        Ok(b) => (b, true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), false),
        Err(e) => return Err(e.to_string()),
    };

    let text = String::from_utf8_lossy(&orig_bytes).to_string();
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

    if find_game_section(&lines).0.is_none() {
        lines.push("[Game]".into());
    }

    let mut changed = false;
    for st in settings {
        let (s_opt, end) = find_game_section(&lines);
        let start = s_opt.unwrap_or(lines.len());
        let mut found = false;
        for line in lines.iter_mut().take(end).skip(start) {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case(&st.key) {
                    found = true;
                    if v.trim() != st.value {
                        *line = format!("{}={}", st.key, st.value);
                        changed = true;
                    }
                    break;
                }
            }
        }
        if !found {
            let mut at = end;
            while at > start && lines[at - 1].trim().is_empty() {
                at -= 1;
            }
            lines.insert(at, format!("{}={}", st.key, st.value));
            changed = true;
        }
    }

    if !changed {
        return Ok(false);
    }

    if exists {
        let bak = PathBuf::from(format!("{}.lumorabak", path.display()));
        if !bak.exists() {
            let _ = fs::write(&bak, &orig_bytes);
        }
    }

    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    let next_content = format!("{}{}", lines.join(eol), eol);
    fs::write(&tmp, next_content).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_retired_default_build() {
        let saved = vec![Setting {
            key: "DefaultBuild".into(),
            value: "3258".into(),
        }];
        let migrated = migrate_fivem_settings(&saved, &default_fivem_settings());
        assert_eq!(migrated[0].value, "3889");
    }
}
