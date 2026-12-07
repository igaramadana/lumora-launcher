use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::preflight::check_preflight;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashFinding {
    pub severity: String, // high | medium | info
    pub title: String,
    pub detail: String,
    pub advice: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSummary {
    pub os: String,
    pub cpu_cores: usize,
    pub ram_total_gb: f64,
    pub ram_avail_gb: f64,
    pub fivem_dir: String,
    pub crash_dump_count: usize,
    pub latest_crash_ms: i64,
    pub latest_log_file: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsReport {
    pub ok: bool,
    pub system: SystemSummary,
    pub findings: Vec<CrashFinding>,
    pub log_excerpt: String,
    pub ticket_text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[cfg(windows)]
fn memory_gb() -> (f64, f64) {
    use std::mem::size_of;
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    unsafe {
        let mut st: MEMORYSTATUSEX = std::mem::zeroed();
        st.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut st) != 0 {
            let div = (1024u64 * 1024 * 1024) as f64;
            return (st.ullTotalPhys as f64 / div, st.ullAvailPhys as f64 / div);
        }
    }
    (0.0, 0.0)
}

#[cfg(not(windows))]
fn memory_gb() -> (f64, f64) {
    (0.0, 0.0)
}

fn newest_file(dir: &Path, prefix: Option<&str>) -> Option<(PathBuf, SystemTime)> {
    let entries = fs::read_dir(dir).ok()?;
    let mut best: Option<(PathBuf, SystemTime)> = None;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        if let Some(pref) = prefix {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with(pref) {
                continue;
            }
        }
        let mod_t = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        if best.as_ref().map(|(_, t)| mod_t > *t).unwrap_or(true) {
            best = Some((p, mod_t));
        }
    }
    best
}

fn analyze_log_text(text: &str) -> Vec<CrashFinding> {
    let lower = text.to_ascii_lowercase();
    let mut out = Vec::new();

    if lower.contains("err_mem_")
        || lower.contains("out of memory")
        || lower.contains("pool") && lower.contains("exceeded")
        || lower.contains("poolsizesincrease")
    {
        out.push(CrashFinding {
            severity: "high".into(),
            title: "FiveM Memory or Pool Limit Exceeded".into(),
            detail: "Recent logs show an out-of-memory or pool size allocation error.".into(),
            advice: "Close heavy background apps, launch via Lumora Launcher to apply PoolSizesIncrease, and run Smart Cache Cleaner.".into(),
        });
    }

    if lower.contains("dxgi_error_device_removed")
        || lower.contains("dxgi_error_device_hung")
        || lower.contains("d3d11") && lower.contains("crash")
        || lower.contains("err_gfx_d3d")
    {
        out.push(CrashFinding {
            severity: "high".into(),
            title: "GPU Driver Crash (DirectX / D3D11)".into(),
            detail: "Your graphics driver stopped responding while rendering GTA V / FiveM.".into(),
            advice: "Update your GPU driver, disable GPU overclocks, or switch to the Performance preset under Settings → Graphics & Mods.".into(),
        });
    }

    if lower.contains("failed handshake")
        || lower.contains("connection rejected")
        || lower.contains("timed out")
        || lower.contains("curl error")
    {
        out.push(CrashFinding {
            severity: "medium".into(),
            title: "Server Handshake or Connection Timeout".into(),
            detail: "The log recorded a dropped connection or rejected server handshake.".into(),
            advice: "Ensure Discord and Steam are running before connecting, then run Check Network on the Play view to inspect packet loss.".into(),
        });
    }

    if lower.contains("early exit trap")
        || lower.contains("rivas")
        || lower.contains("rtss")
        || lower.contains("afterburner")
        || lower.contains("nvidia-share")
    {
        out.push(CrashFinding {
            severity: "medium".into(),
            title: "Overlay Conflict / Early Exit Trap".into(),
            detail: "FiveM detected a conflicting third-party overlay or graphics hook.".into(),
            advice: "Temporarily disable MSI Afterburner / RivaTuner (RTSS) or screen-recording overlays, then clean Core Cache.".into(),
        });
    }

    if out.is_empty() {
        out.push(CrashFinding {
            severity: "info".into(),
            title: "No Critical Crash Signatures Found".into(),
            detail: "The latest log shows no DirectX, memory pool, or early exit trap errors.".into(),
            advice: "If issues persist in-game, copy the support report and share it in a Lumora Discord ticket.".into(),
        });
    }

    out
}

pub fn build_diagnostics(fivem_dir: &str, version: &str) -> DiagnosticsReport {
    let (ram_total_gb, ram_avail_gb) = memory_gb();
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(0);
    let pre = check_preflight(fivem_dir);

    let crashes_dir = Path::new(fivem_dir).join("crashes");
    let crash_dump_count = fs::read_dir(&crashes_dir)
        .map(|rd| rd.flatten().filter(|e| e.path().is_file()).count())
        .unwrap_or(0);
    let latest_crash_ms = newest_file(&crashes_dir, None)
        .and_then(|(_, t)| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let logs_dir = Path::new(fivem_dir).join("logs");
    let mut latest_log_file = String::new();
    let mut log_excerpt = String::new();
    let mut findings = Vec::new();

    if !fivem_dir.is_empty() {
        if let Some((log_path, _)) = newest_file(&logs_dir, Some("CitizenFX_log_")) {
            latest_log_file = log_path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if let Ok(raw) = fs::read_to_string(&log_path) {
                let tail_start = raw.len().saturating_sub(32_000);
                let tail = &raw[raw.ceil_char_boundary(tail_start)..];
                findings = analyze_log_text(tail);

                let interesting: Vec<&str> = tail
                    .lines()
                    .filter(|l| {
                        let lo = l.to_ascii_lowercase();
                        lo.contains("error")
                            || lo.contains("crash")
                            || lo.contains("exception")
                            || lo.contains("failed")
                            || lo.contains("fatal")
                            || lo.contains("dxgi")
                    })
                    .rev()
                    .take(16)
                    .collect();

                if !interesting.is_empty() {
                    let mut ordered = interesting;
                    ordered.reverse();
                    log_excerpt = ordered.join("\n");
                } else {
                    let last_lines: Vec<&str> = tail.lines().rev().take(12).collect();
                    let mut ordered = last_lines;
                    ordered.reverse();
                    log_excerpt = ordered.join("\n");
                }
            }
        }
    }

    if findings.is_empty() {
        findings.push(CrashFinding {
            severity: "info".into(),
            title: if fivem_dir.is_empty() {
                "FiveM Folder Not Selected".into()
            } else {
                "No CitizenFX Logs Found".into()
            },
            detail: if fivem_dir.is_empty() {
                "Select your FiveM.app folder so Lumora Launcher can analyze crash logs.".into()
            } else {
                "No CitizenFX_log_*.log files exist in the logs folder yet.".into()
            },
            advice: "Launch FiveM at least once or verify your FiveM.app location.".into(),
        });
    }

    let system = SystemSummary {
        os: format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
        cpu_cores,
        ram_total_gb: (ram_total_gb * 10.0).round() / 10.0,
        ram_avail_gb: (ram_avail_gb * 10.0).round() / 10.0,
        fivem_dir: fivem_dir.to_string(),
        crash_dump_count,
        latest_crash_ms,
        latest_log_file: latest_log_file.clone(),
    };

    let summary_lines: Vec<String> = findings
        .iter()
        .map(|f| format!("- [{}] {}: {}", f.severity.to_uppercase(), f.title, f.detail))
        .collect();

    let ticket_text = format!(
        "=== LUMORA LAUNCHER DIAGNOSTICS ===\n\
Launcher   : v{version}\n\
System     : {} | {} CPU threads | RAM {:.1} GB ({:.1} GB available)\n\
Pre-Flight : FiveM={} | Discord={} | Steam={}\n\
FiveM Dir  : {}\n\
Crash Dumps: {} files | Latest Log: {}\n\
Findings:\n{}\n\
--- Latest Log Excerpt ---\n{}",
        system.os,
        system.cpu_cores,
        system.ram_total_gb,
        system.ram_avail_gb,
        if pre.fivem_running { "Running" } else { "Closed" },
        if pre.discord_running { "Running" } else { "Not Running" },
        if pre.steam_running { "Running" } else { "Not Running" },
        if fivem_dir.is_empty() { "(not set)" } else { fivem_dir },
        crash_dump_count,
        if latest_log_file.is_empty() { "-" } else { &latest_log_file },
        summary_lines.join("\n"),
        if log_excerpt.is_empty() { "(no log)" } else { &log_excerpt }
    );

    DiagnosticsReport {
        ok: true,
        system,
        findings,
        log_excerpt,
        ticket_text,
        error: None,
    }
}
