use serde::Serialize;
use std::path::Path;

use crate::cache::free_space;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightStatus {
    pub fivem_ready: bool,
    pub fivem_running: bool,
    pub discord_running: bool,
    pub steam_running: bool,
    pub free_disk_bytes: u64,
    pub fivem_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KillResult {
    pub ok: bool,
    pub killed: usize,
    pub msg: String,
}

#[cfg(windows)]
fn running_process_names() -> Vec<(u32, String)> {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return out;
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let len = pe
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pe.szExeFile.len());
                let name = String::from_utf16_lossy(&pe.szExeFile[..len]);
                out.push((pe.th32ProcessID, name));
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

#[cfg(not(windows))]
fn running_process_names() -> Vec<(u32, String)> {
    Vec::new()
}

fn is_fivem_proc(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "fivem.exe"
        || lower.starts_with("fivem_") && lower.ends_with(".exe")
        || lower == "gta5.exe"
}

fn is_discord_proc(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "discord.exe" | "discordptb.exe" | "discordcanary.exe" | "vesktop.exe"
    )
}

fn is_steam_proc(name: &str) -> bool {
    name.eq_ignore_ascii_case("steam.exe")
}

pub fn check_preflight(fivem_dir: &str) -> PreflightStatus {
    let procs = running_process_names();
    let fivem_running = procs.iter().any(|(_, n)| is_fivem_proc(n));
    let discord_running = procs.iter().any(|(_, n)| is_discord_proc(n));
    let steam_running = procs.iter().any(|(_, n)| is_steam_proc(n));
    let fivem_ready = !fivem_dir.is_empty() && Path::new(fivem_dir).join("data").is_dir();
    let free_disk_bytes = if fivem_ready {
        free_space(Path::new(fivem_dir)).unwrap_or(0)
    } else {
        0
    };

    PreflightStatus {
        fivem_ready,
        fivem_running,
        discord_running,
        steam_running,
        free_disk_bytes,
        fivem_path: fivem_dir.to_string(),
    }
}

#[cfg(windows)]
pub fn kill_fivem_processes() -> KillResult {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    let procs = running_process_names();
    let targets: Vec<u32> = procs
        .into_iter()
        .filter(|(_, n)| is_fivem_proc(n))
        .map(|(pid, _)| pid)
        .collect();

    if targets.is_empty() {
        return KillResult {
            ok: true,
            killed: 0,
            msg: "No running FiveM processes were found.".into(),
        };
    }

    let mut killed = 0usize;
    for pid in targets {
        unsafe {
            let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if !h.is_null() {
                if TerminateProcess(h, 1) != 0 {
                    killed += 1;
                }
                CloseHandle(h);
            }
        }
    }

    if killed > 0 {
        KillResult {
            ok: true,
            killed,
            msg: format!("Force-quit {killed} FiveM process(es)."),
        }
    } else {
        KillResult {
            ok: false,
            killed: 0,
            msg: "Unable to terminate FiveM (administrator privileges may be required).".into(),
        }
    }
}

#[cfg(not(windows))]
pub fn kill_fivem_processes() -> KillResult {
    KillResult {
        ok: false,
        killed: 0,
        msg: "This feature is only available on Windows.".into(),
    }
}
