use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::fivem_ini::is_fivem_running;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanTarget {
    pub id: String,
    pub label: String,
    pub description: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: usize,
    pub recommended: bool,
    pub caution: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanerScan {
    pub ok: bool,
    pub fivem_ready: bool,
    pub running: bool,
    pub targets: Vec<CleanTarget>,
    pub total_bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub ok: bool,
    pub freed_bytes: u64,
    pub deleted_files: usize,
    pub msg: String,
}

struct TargetSpec {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    rel: &'static [&'static str],
    recommended: bool,
    caution: bool,
}

const SPECS: &[TargetSpec] = &[
    TargetSpec {
        id: "cache",
        label: "Core Cache (data/cache)",
        description: "Temporary FiveM and browser files. Safe to remove to resolve stutters or crashes.",
        rel: &["data", "cache"],
        recommended: true,
        caution: false,
    },
    TargetSpec {
        id: "server-cache",
        label: "Shared Server Cache (data/server-cache)",
        description: "Public server assets that accumulate across sessions.",
        rel: &["data", "server-cache"],
        recommended: true,
        caution: false,
    },
    TargetSpec {
        id: "logs",
        label: "Logs & Crash Dumps (logs & crashes)",
        description: "Old CitizenFX log files and FiveM crash dumps.",
        rel: &["logs"],
        recommended: true,
        caution: false,
    },
    TargetSpec {
        id: "nui-storage",
        label: "NUI Storage (data/nui-storage)",
        description: "Web UI storage cache. May reset your FiveM nickname unless Keep for Lumora is active.",
        rel: &["data", "nui-storage"],
        recommended: false,
        caution: true,
    },
    TargetSpec {
        id: "server-cache-priv",
        label: "Private Server Cache (data/server-cache-priv)",
        description: "Large streamed city assets (often several GB). Only clean if performing a full cache reset.",
        rel: &["data", "server-cache-priv"],
        recommended: false,
        caution: true,
    },
];

fn resolve_paths(fivem_dir: &Path, spec: &TargetSpec) -> Vec<PathBuf> {
    if spec.id == "logs" {
        return vec![fivem_dir.join("logs"), fivem_dir.join("crashes")];
    }
    let mut p = fivem_dir.to_path_buf();
    for seg in spec.rel {
        p.push(seg);
    }
    vec![p]
}

fn dir_stats(path: &Path) -> (u64, usize) {
    if !path.exists() {
        return (0, 0);
    }
    let mut bytes = 0u64;
    let mut files = 0usize;
    let mut stack = vec![path.to_path_buf()];
    while let Some(cur) = stack.pop() {
        let Ok(entries) = fs::read_dir(&cur) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(meta) = entry.metadata() {
                bytes = bytes.saturating_add(meta.len());
                files += 1;
            }
        }
    }
    (bytes, files)
}

fn remove_dir_contents(path: &Path) -> (u64, usize) {
    if !path.is_dir() {
        return (0, 0);
    }
    let mut freed = 0u64;
    let mut deleted = 0usize;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let (b, f) = dir_stats(&p);
            if fs::remove_dir_all(&p).is_ok() {
                freed = freed.saturating_add(b);
                deleted += f;
            }
        } else {
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(len);
                deleted += 1;
            }
        }
    }
    (freed, deleted)
}

pub fn scan_cleaner(fivem_dir: &str) -> CleanerScan {
    let running = is_fivem_running();
    if fivem_dir.is_empty() || !Path::new(fivem_dir).join("data").is_dir() {
        return CleanerScan {
            ok: false,
            fivem_ready: false,
            running,
            targets: Vec::new(),
            total_bytes: 0,
            error: Some("Select your FiveM Application Data folder (FiveM.app) first.".into()),
        };
    }

    let base = Path::new(fivem_dir);
    let mut targets = Vec::with_capacity(SPECS.len());
    let mut total_bytes = 0u64;

    for spec in SPECS {
        let paths = resolve_paths(base, spec);
        let mut size_bytes = 0u64;
        let mut file_count = 0usize;
        for p in &paths {
            let (b, f) = dir_stats(p);
            size_bytes = size_bytes.saturating_add(b);
            file_count += f;
        }
        total_bytes = total_bytes.saturating_add(size_bytes);
        targets.push(CleanTarget {
            id: spec.id.into(),
            label: spec.label.into(),
            description: spec.description.into(),
            path: paths
                .first()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            size_bytes,
            file_count,
            recommended: spec.recommended,
            caution: spec.caution,
        });
    }

    CleanerScan {
        ok: true,
        fivem_ready: true,
        running,
        targets,
        total_bytes,
        error: None,
    }
}

pub fn run_cleaner(fivem_dir: &str, ids: &[String]) -> CleanResult {
    if fivem_dir.is_empty() || !Path::new(fivem_dir).join("data").is_dir() {
        return CleanResult {
            ok: false,
            freed_bytes: 0,
            deleted_files: 0,
            msg: "Select your FiveM.app folder before cleaning cache.".into(),
        };
    }
    if is_fivem_running() {
        return CleanResult {
            ok: false,
            freed_bytes: 0,
            deleted_files: 0,
            msg: "FiveM is currently running. Close FiveM before cleaning cache.".into(),
        };
    }
    if ids.is_empty() {
        return CleanResult {
            ok: false,
            freed_bytes: 0,
            deleted_files: 0,
            msg: "Select at least one cache category to clean.".into(),
        };
    }

    let base = Path::new(fivem_dir);
    let mut freed_bytes = 0u64;
    let mut deleted_files = 0usize;

    for spec in SPECS {
        if !ids.iter().any(|id| id == spec.id) {
            continue;
        }
        for p in resolve_paths(base, spec) {
            let (b, f) = remove_dir_contents(&p);
            freed_bytes = freed_bytes.saturating_add(b);
            deleted_files += f;
        }
    }

    let mb = freed_bytes as f64 / (1024.0 * 1024.0);
    let msg = if mb >= 1024.0 {
        format!(
            "Cleaned {:.2} GB ({} files removed).",
            mb / 1024.0,
            deleted_files
        )
    } else {
        format!(
            "Cleaned {:.1} MB ({} files removed).",
            mb, deleted_files
        )
    };

    CleanResult {
        ok: true,
        freed_bytes,
        deleted_files,
        msg,
    }
}
