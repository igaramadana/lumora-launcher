use futures_util::StreamExt;
use once_cell::sync::Lazy;
use regex::Regex;
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::sync::watch;

use crate::USER_AGENT;

pub const BIN_NAME: &str = "LumoraCache-1.bin";
pub const EXE_NAME: &str = "LumoraCache.exe";
const MAX_RETRIES: usize = 8;
const PROGRESS_EVERY: Duration = Duration::from_millis(500);

static RE_BIN: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"download/\?file=bin&(?:amp;)?v=(\d+)").unwrap());
static RE_EXE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"download/\?file=exe&(?:amp;)?v=(\d+)").unwrap());

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CacheInfo {
    pub ok: bool,
    pub bin_version: String,
    pub exe_version: String,
    pub bin_url: String,
    pub exe_url: String,
    pub size: u64,
    pub updated: i64,
    pub dir: String,
    pub fivem: String,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DlProgress {
    pub state: String, // idle | downloading | paused | done | error
    pub downloaded: u64,
    pub total: u64,
    pub percent: f64,
    pub speed: f64,
    pub eta: i64,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl Default for DlProgress {
    fn default() -> Self {
        Self {
            state: "idle".into(),
            downloaded: 0,
            total: 0,
            percent: 0.0,
            speed: 0.0,
            eta: -1,
            path: String::new(),
            message: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractResult {
    pub ok: bool,
    pub msg: String,
    pub target: String,
}

pub struct Downloader {
    pub cancel_tx: Mutex<Option<watch::Sender<bool>>>,
    pub last: Mutex<DlProgress>,
}

impl Downloader {
    pub fn new() -> Self {
        Self {
            cancel_tx: Mutex::new(None),
            last: Mutex::new(DlProgress::default()),
        }
    }

    pub fn publish(&self, app: &AppHandle, progress: DlProgress) {
        *self.last.lock().unwrap() = progress.clone();
        let _ = app.emit("cache:progress", progress);
    }

    pub fn last_state(&self) -> DlProgress {
        self.last.lock().unwrap().clone()
    }

    pub fn pause(&self) {
        if let Some(tx) = self.cancel_tx.lock().unwrap().as_ref() {
            let _ = tx.send(true);
        }
    }
}

pub fn default_download_dir(saved: &str) -> String {
    if !saved.is_empty() {
        return saved.to_string();
    }
    let base = dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join("Downloads")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("LumoraCache").to_string_lossy().to_string()
}

fn cdn_download_base(cache_url: &str) -> String {
    if let Ok(mut u) = url::Url::parse(cache_url) {
        u.set_query(None);
        u.set_fragment(None);
        let base = u.to_string();
        return format!("{}/download/", base.trim_end_matches('/'));
    }
    "https://cdn.lumorarp.com/download/".into()
}

pub async fn fetch_cache_info(cache_url: &str, download_dir: &str, fivem_dir: &str) -> CacheInfo {
    let mut info = CacheInfo {
        dir: download_dir.to_string(),
        fivem: fivem_dir.to_string(),
        target: if fivem_dir.is_empty() {
            String::new()
        } else {
            Path::new(fivem_dir)
                .join("data")
                .join("server-cache-priv")
                .to_string_lossy()
                .to_string()
        },
        ..Default::default()
    };

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            info.error = Some(e.to_string());
            return info;
        }
    };

    let head_resp = client.head(cache_url).send().await;
    if let Ok(head) = head_resp {
        let status = head.status();
        let ct = head
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_direct_binary = status.is_success()
            && !ct.contains("text/html")
            && (ct.contains("octet-stream")
                || ct.contains("zip")
                || ct.contains("x-msdownload")
                || cache_url.ends_with(".bin")
                || cache_url.ends_with(".zip")
                || cache_url.ends_with(".exe"));

        if is_direct_binary {
            info.bin_version = "direct".into();
            info.bin_url = cache_url.to_string();
            if let Some(len) = head.content_length() {
                info.size = len;
            }
            if let Some(lm) = head
                .headers()
                .get(reqwest::header::LAST_MODIFIED)
                .and_then(|v| v.to_str().ok())
            {
                if let Ok(st) = httpdate::parse_http_date(lm) {
                    if let Ok(dur) = st.duration_since(UNIX_EPOCH) {
                        info.updated = dur.as_millis() as i64;
                    }
                }
            }
            info.ok = true;
            return info;
        }
    }

    let resp = match client.get(cache_url).send().await {
        Ok(r) => r,
        Err(e) => {
            info.error = Some(e.to_string());
            return info;
        }
    };

    if !resp.status().is_success() {
        let code = resp.status().as_u16();
        if cache_url.contains("cdn.vibegames.net") && (code == 400 || code == 403) {
            info.error = Some(
                "cdn.vibegames.net/.../files is a FiveM file proxy (fileserver_add) for individual asset requests, not a downloadable cache archive. Configure a direct archive link (.zip/.bin/.exe) for launcher downloads.".into(),
            );
        } else {
            info.error = Some(format!("CDN returned HTTP {code}"));
        }
        return info;
    }

    let body = match resp.text().await {
        Ok(t) => t,
        Err(e) => {
            info.error = Some(e.to_string());
            return info;
        }
    };

    let Some(mb) = RE_BIN.captures(&body).and_then(|c| c.get(1)) else {
        info.error = Some("Cache version not found on CDN page.".into());
        return info;
    };

    let base = cdn_download_base(cache_url);
    info.bin_version = mb.as_str().to_string();
    info.bin_url = format!("{base}?file=bin&v={}", info.bin_version);

    if let Some(me) = RE_EXE.captures(&body).and_then(|c| c.get(1)) {
        info.exe_version = me.as_str().to_string();
        info.exe_url = format!("{base}?file=exe&v={}", info.exe_version);
    }

    if let Ok(head) = client.head(&info.bin_url).send().await {
        if let Some(len) = head.content_length() {
            info.size = len;
        }
        if let Some(lm) = head
            .headers()
            .get(reqwest::header::LAST_MODIFIED)
            .and_then(|v| v.to_str().ok())
        {
            if let Ok(st) = httpdate::parse_http_date(lm) {
                if let Ok(dur) = st.duration_since(UNIX_EPOCH) {
                    info.updated = dur.as_millis() as i64;
                }
            }
        }
    }

    info.ok = true;
    info
}

#[cfg(windows)]
pub fn free_space(dir: &Path) -> Result<u64, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let wide: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut avail: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut avail,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        Err("Unable to inspect free disk space.".into())
    } else {
        Ok(avail)
    }
}

#[cfg(not(windows))]
pub fn free_space(_dir: &Path) -> Result<u64, String> {
    Ok(u64::MAX)
}

pub async fn run_download(
    app: &AppHandle,
    downloader: &Downloader,
    cache_url: &str,
    download_dir: &str,
    fivem_dir: &str,
    mut cancel_rx: watch::Receiver<bool>,
) -> Result<(), String> {
    let info = fetch_cache_info(cache_url, download_dir, fivem_dir).await;
    if !info.ok {
        return Err(format!(
            "Unable to verify cache version: {}",
            info.error.unwrap_or_default()
        ));
    }
    if info.size == 0 {
        return Err("CDN did not report a file size.".into());
    }

    let dir_path = PathBuf::from(download_dir);
    fs::create_dir_all(&dir_path).map_err(|e| e.to_string())?;
    let bin_path = dir_path.join(BIN_NAME);
    let ver_path = PathBuf::from(format!("{}.ver", bin_path.display()));

    let same_ver = fs::read_to_string(&ver_path)
        .map(|s| s.trim() == info.bin_version)
        .unwrap_or(false);
    if !same_ver {
        let _ = fs::remove_file(&bin_path);
        let _ = fs::write(&ver_path, &info.bin_version);
    }

    let mut have = fs::metadata(&bin_path).map(|m| m.len()).unwrap_or(0);
    if have > info.size {
        let _ = fs::remove_file(&bin_path);
        have = 0;
    }

    if let Ok(free) = free_space(&dir_path) {
        let need = info.size.saturating_sub(have);
        if free < need {
            return Err(format!(
                "Insufficient disk space: {:.1} GB needed, {:.1} GB available.",
                need as f64 / (1u64 << 30) as f64,
                free as f64 / (1u64 << 30) as f64
            ));
        }
    }

    let mut prog = DlProgress {
        state: "downloading".into(),
        downloaded: have,
        total: info.size,
        percent: if info.size > 0 {
            have as f64 / info.size as f64 * 100.0
        } else {
            0.0
        },
        speed: 0.0,
        eta: -1,
        path: bin_path.to_string_lossy().to_string(),
        message: None,
    };

    if have == info.size {
        prog.state = "done".into();
        prog.percent = 100.0;
        prog.eta = 0;
        downloader.publish(app, prog);
        return Ok(());
    }
    downloader.publish(app, prog.clone());

    let mut last_err = String::from("Download failed");
    for attempt in 0..=MAX_RETRIES {
        if attempt > 0 {
            prog.message = Some(format!(
                "Connection interrupted, retrying ({attempt}/{MAX_RETRIES})…"
            ));
            downloader.publish(app, prog.clone());
            tokio::select! {
                _ = cancel_rx.changed() => {
                    if *cancel_rx.borrow() {
                        return Err("__PAUSED__".into());
                    }
                }
                _ = tokio::time::sleep(Duration::from_secs((attempt as u64) * 2)) => {}
            }
        }

        match transfer_range(app, downloader, &info, &bin_path, &mut prog, &mut cancel_rx).await {
            Ok(()) => {
                prog.state = "done".into();
                prog.percent = 100.0;
                prog.eta = 0;
                prog.speed = 0.0;
                prog.message = Some("Download complete".into());
                downloader.publish(app, prog);
                return Ok(());
            }
            Err(e) if e == "__PAUSED__" => return Err(e),
            Err(e) => last_err = e,
        }
    }

    Err(last_err)
}

async fn transfer_range(
    app: &AppHandle,
    downloader: &Downloader,
    info: &CacheInfo,
    path: &Path,
    prog: &mut DlProgress,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<(), String> {
    let mut have = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| e.to_string())?;

    let mut req = client.get(&info.bin_url);
    if have > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }

    let resp = req.send().await.map_err(|e| e.to_string())?;
    let status = resp.status();
    let truncate = match status {
        reqwest::StatusCode::PARTIAL_CONTENT => false,
        reqwest::StatusCode::OK => {
            have = 0;
            true
        }
        _ => return Err(format!("CDN returned HTTP {}", status.as_u16())),
    };

    let mut opts = OpenOptions::new();
    opts.create(true).write(true);
    if truncate {
        opts.truncate(true);
    }
    let mut file = opts.open(path).map_err(|e| e.to_string())?;
    file.seek(SeekFrom::Start(have)).map_err(|e| e.to_string())?;

    prog.state = "downloading".into();
    prog.message = None;

    let mut done = have;
    let mut last_t = Instant::now();
    let mut last_b = done;
    let mut speed: f64 = 0.0;
    let mut stream = resp.bytes_stream();

    loop {
        tokio::select! {
            biased;
            _ = cancel_rx.changed() => {
                if *cancel_rx.borrow() {
                    return Err("__PAUSED__".into());
                }
            }
            item = stream.next() => {
                match item {
                    Some(Ok(chunk)) => {
                        file.write_all(&chunk).map_err(|e| e.to_string())?;
                        done += chunk.len() as u64;

                        if last_t.elapsed() >= PROGRESS_EVERY {
                            let dt = last_t.elapsed().as_secs_f64().max(0.001);
                            let inst = (done - last_b) as f64 / dt;
                            speed = if speed == 0.0 { inst } else { speed * 0.7 + inst * 0.3 };
                            last_t = Instant::now();
                            last_b = done;

                            prog.downloaded = done;
                            prog.speed = speed;
                            prog.percent = done as f64 / info.size as f64 * 100.0;
                            prog.eta = if speed > 1.0 {
                                ((info.size.saturating_sub(done)) as f64 / speed) as i64
                            } else {
                                -1
                            };
                            downloader.publish(app, prog.clone());
                        }
                    }
                    Some(Err(e)) => return Err(e.to_string()),
                    None => break,
                }
            }
        }
    }

    file.flush().map_err(|e| e.to_string())?;
    prog.downloaded = done;
    if done != info.size {
        return Err(format!(
            "Incomplete download ({done} of {} bytes)",
            info.size
        ));
    }
    Ok(())
}

pub async fn fetch_small_file(url: &str, dest: &Path) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(300))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    let tmp = PathBuf::from(format!("{}.part", dest.display()));
    let mut file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| e.to_string())?;
        file.write_all(&data).map_err(|e| e.to_string())?;
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn shell_open(target: &str, work_dir: Option<&str>) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let to_wide = |s: &str| -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };

    let verb = to_wide("open");
    let file = to_wide(target);
    let dir = work_dir.map(to_wide);

    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            dir.as_ref().map(|d| d.as_ptr()).unwrap_or(std::ptr::null()),
            SW_SHOWNORMAL,
        )
    };
    if (res as isize) <= 32 {
        Err("ShellExecute failed to open target.".into())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn shell_open(_target: &str, _work_dir: Option<&str>) -> Result<(), String> {
    Ok(())
}
