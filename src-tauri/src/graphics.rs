use once_cell::sync::Lazy;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::fivem_ini::is_fivem_running;
use crate::settings::SettingsResult;

static RE_SHADOW_Q: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"<ShadowQuality\s+value="(\d+)"\s*/>"#).unwrap());
static RE_TEXTURE_Q: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"<TextureQuality\s+value="(\d+)"\s*/>"#).unwrap());

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModItem {
    pub name: String,
    pub enabled: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsInfo {
    pub settings_path: String,
    pub settings_exists: bool,
    pub detected_preset: String, // fps | balanced | high | custom | unknown
    pub has_backup: bool,
    pub running: bool,
    pub mods_dir: String,
    pub mods: Vec<ModItem>,
}

fn gta_settings_path() -> Option<PathBuf> {
    let docs = dirs::document_dir()?;
    Some(docs.join("Rockstar Games").join("GTA V").join("settings.xml"))
}

fn detect_preset(xml: &str) -> String {
    let shadow = RE_SHADOW_Q
        .captures(xml)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok());
    let tex = RE_TEXTURE_Q
        .captures(xml)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok());
    match (shadow, tex) {
        (Some(0 | 1), Some(0)) => "fps".into(),
        (Some(1 | 2), Some(1)) => "balanced".into(),
        (Some(2 | 3), Some(2)) => "high".into(),
        (Some(_), _) => "custom".into(),
        _ => "unknown".into(),
    }
}

fn set_xml_tag(xml: &str, tag: &str, value: &str) -> String {
    let pattern = format!(r#"<{tag}\s+value="[^"]*"\s*/>"#);
    if let Ok(re) = Regex::new(&pattern) {
        if re.is_match(xml) {
            return re
                .replace_all(xml, format!(r#"<{tag} value="{value}" />"#))
                .to_string();
        }
    }
    xml.to_string()
}

pub fn get_graphics_info(fivem_dir: &str) -> GraphicsInfo {
    let running = is_fivem_running();
    let settings_path = gta_settings_path();
    let (path_str, exists, detected, has_backup) = match &settings_path {
        Some(p) => {
            let bak = PathBuf::from(format!("{}.lumorabak", p.display()));
            match fs::read_to_string(p) {
                Ok(xml) => (
                    p.to_string_lossy().to_string(),
                    true,
                    detect_preset(&xml),
                    bak.exists(),
                ),
                Err(_) => (
                    p.to_string_lossy().to_string(),
                    false,
                    "unknown".into(),
                    bak.exists(),
                ),
            }
        }
        None => (String::new(), false, "unknown".into(), false),
    };

    let mods_dir_path = if fivem_dir.is_empty() {
        None
    } else {
        Some(Path::new(fivem_dir).join("mods"))
    };
    let mut mods = Vec::new();
    if let Some(mdir) = &mods_dir_path {
        if let Ok(entries) = fs::read_dir(mdir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let fname = entry.file_name().to_string_lossy().to_string();
                let lower = fname.to_ascii_lowercase();
                let (name, enabled) = if lower.ends_with(".rpf") {
                    (fname, true)
                } else if lower.ends_with(".rpf.disabled") {
                    (fname[..fname.len() - ".disabled".len()].to_string(), false)
                } else {
                    continue;
                };
                let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                mods.push(ModItem {
                    name,
                    enabled,
                    size_bytes,
                });
            }
        }
    }
    mods.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    GraphicsInfo {
        settings_path: path_str,
        settings_exists: exists,
        detected_preset: detected,
        has_backup,
        running,
        mods_dir: mods_dir_path
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        mods,
    }
}

pub fn apply_graphics_preset(preset: &str) -> SettingsResult {
    if is_fivem_running() {
        return SettingsResult {
            ok: false,
            msg: "Close FiveM before changing GTA V graphics presets.".into(),
        };
    }
    let Some(path) = gta_settings_path() else {
        return SettingsResult {
            ok: false,
            msg: "Unable to locate your Documents folder.".into(),
        };
    };
    let orig = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(_) => {
            return SettingsResult {
                ok: false,
                msg: "GTA V settings.xml not found. Launch GTA V or FiveM once to generate it.".into(),
            }
        }
    };

    let bak = PathBuf::from(format!("{}.lumorabak", path.display()));
    if !bak.exists() {
        let _ = fs::write(&bak, &orig);
    }

    let pairs: &[(&str, &str)] = match preset {
        "fps" => &[
            ("TextureQuality", "0"),
            ("ShaderQuality", "0"),
            ("ShadowQuality", "0"),
            ("ReflectionQuality", "0"),
            ("ReflectionMSAA", "0"),
            ("SSAO", "0"),
            ("AnisotropicFiltering", "0"),
            ("MSAA", "0"),
            ("GrassQuality", "0"),
            ("ParticlesQuality", "0"),
            ("WaterQuality", "0"),
            ("PostFX", "0"),
            ("Tessellation", "0"),
            ("Shadow_SoftShadows", "0"),
            ("DistanceScaling", "0.500000"),
            ("PedVarietyMultiplier", "0.500000"),
            ("VehicleVarietyMultiplier", "0.500000"),
        ],
        "balanced" => &[
            ("TextureQuality", "1"),
            ("ShaderQuality", "1"),
            ("ShadowQuality", "1"),
            ("ReflectionQuality", "1"),
            ("ReflectionMSAA", "0"),
            ("SSAO", "1"),
            ("AnisotropicFiltering", "4"),
            ("MSAA", "0"),
            ("GrassQuality", "1"),
            ("ParticlesQuality", "1"),
            ("WaterQuality", "1"),
            ("PostFX", "1"),
            ("Tessellation", "0"),
            ("Shadow_SoftShadows", "1"),
            ("DistanceScaling", "0.750000"),
            ("PedVarietyMultiplier", "0.750000"),
            ("VehicleVarietyMultiplier", "0.750000"),
        ],
        "high" => &[
            ("TextureQuality", "2"),
            ("ShaderQuality", "2"),
            ("ShadowQuality", "2"),
            ("ReflectionQuality", "2"),
            ("ReflectionMSAA", "2"),
            ("SSAO", "2"),
            ("AnisotropicFiltering", "16"),
            ("MSAA", "2"),
            ("GrassQuality", "2"),
            ("ParticlesQuality", "2"),
            ("WaterQuality", "2"),
            ("PostFX", "2"),
            ("Tessellation", "2"),
            ("Shadow_SoftShadows", "2"),
            ("DistanceScaling", "1.000000"),
            ("PedVarietyMultiplier", "1.000000"),
            ("VehicleVarietyMultiplier", "1.000000"),
        ],
        "restore" => {
            if !bak.exists() {
                return SettingsResult {
                    ok: false,
                    msg: "No settings.xml.lumorabak backup exists yet.".into(),
                };
            }
            match fs::copy(&bak, &path) {
                Ok(_) => {
                    return SettingsResult {
                        ok: true,
                        msg: "Restored original GTA V graphics settings.".into(),
                    }
                }
                Err(e) => {
                    return SettingsResult {
                        ok: false,
                        msg: format!("Unable to restore backup: {e}"),
                    }
                }
            }
        }
        _ => {
            return SettingsResult {
                ok: false,
                msg: "Unknown graphics preset.".into(),
            }
        }
    };

    let mut next = orig;
    for (tag, val) in pairs {
        next = set_xml_tag(&next, tag, val);
    }
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    if let Err(e) = fs::write(&tmp, &next) {
        return SettingsResult {
            ok: false,
            msg: format!("Unable to write settings.xml: {e}"),
        };
    }
    if let Err(e) = fs::rename(&tmp, &path) {
        return SettingsResult {
            ok: false,
            msg: format!("Unable to replace settings.xml: {e}"),
        };
    }

    let label = match preset {
        "fps" => "Performance",
        "balanced" => "Balanced",
        _ => "High Fidelity",
    };
    SettingsResult {
        ok: true,
        msg: format!("{label} preset applied to GTA V settings.xml."),
    }
}

pub fn toggle_mod_file(fivem_dir: &str, name: &str, enable: bool) -> SettingsResult {
    if is_fivem_running() {
        return SettingsResult {
            ok: false,
            msg: "Close FiveM before toggling mods.".into(),
        };
    }
    if fivem_dir.is_empty() || name.contains(['/', '\\']) || !name.to_ascii_lowercase().ends_with(".rpf") {
        return SettingsResult {
            ok: false,
            msg: "Invalid mod filename.".into(),
        };
    }
    let mods_dir = Path::new(fivem_dir).join("mods");
    let active_path = mods_dir.join(name);
    let disabled_path = mods_dir.join(format!("{name}.disabled"));

    let (src, dst) = if enable {
        (disabled_path, active_path)
    } else {
        (active_path, disabled_path)
    };
    if !src.exists() {
        return SettingsResult {
            ok: false,
            msg: format!("Mod file {name} was not found."),
        };
    }
    if let Err(e) = fs::rename(&src, &dst) {
        return SettingsResult {
            ok: false,
            msg: format!("Unable to update mod state: {e}"),
        };
    }
    SettingsResult {
        ok: true,
        msg: if enable {
            format!("Enabled {name}.")
        } else {
            format!("Disabled {name}.")
        },
    }
}
