use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use url::Url;

use crate::update::{trusted_url, valid_sha256};
use crate::USER_AGENT;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// URL manifest remote (hardcoded agar tidak bisa diubah dari config lokal).
/// Ganti dengan URL raw GitHub repo Lumora Launcher saat rilis produksi.
pub const STATUS_URL: &str =
    "https://raw.githubusercontent.com/lumora-rp/Lumora-Launcher/main/launcher.json";

pub const STATUS_REFRESH: Duration = Duration::from_secs(600);
pub const STATUS_RETRY: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherStatus {
    pub state: String, // checking | ok | update | force | maintenance | disabled | offline
    pub blocked: bool,
    pub title: String,
    pub message: String,
    pub current: String,
    pub latest: String,
    pub minimum: String,
    pub download_url: String,
    pub self_update: bool,
    #[serde(skip_serializing)]
    pub sha256: String,
}

impl LauncherStatus {
    pub fn checking() -> Self {
        Self {
            state: "checking".into(),
            blocked: true,
            title: "Checking for Updates".into(),
            message: String::new(),
            current: VERSION.into(),
            latest: String::new(),
            minimum: String::new(),
            download_url: String::new(),
            self_update: false,
            sha256: String::new(),
        }
    }

    pub fn offline() -> Self {
        Self {
            state: "offline".into(),
            blocked: true,
            title: "Unable to Check for Updates".into(),
            message: "An internet connection is required to verify the launcher version. Check your connection and try again.".into(),
            current: VERSION.into(),
            latest: String::new(),
            minimum: String::new(),
            download_url: String::new(),
            self_update: false,
            sha256: String::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RemoteDoc {
    pub launcher: Option<RemoteLauncher>,
}

#[derive(Debug, Deserialize)]
pub struct RemoteLauncher {
    pub enabled: Option<bool>,
    #[serde(default)]
    pub minimum_version: String,
    #[serde(default)]
    pub latest_version: String,
    #[serde(default)]
    pub force_update: bool,
    #[serde(default)]
    pub maintenance: bool,
    #[serde(default)]
    pub download_url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub message: String,
}

fn version_parts(v: &str) -> Vec<u32> {
    let trimmed = v.trim().trim_start_matches(['v', 'V']).trim();
    let core = trimmed
        .split(['-', '+', ' '])
        .next()
        .unwrap_or(trimmed);
    core.split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect()
}

pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let pa = version_parts(a);
    let pb = version_parts(b);
    let max_len = pa.len().max(pb.len());
    for i in 0..max_len {
        let x = *pa.get(i).unwrap_or(&0);
        let y = *pb.get(i).unwrap_or(&0);
        if x != y {
            return x.cmp(&y);
        }
    }
    std::cmp::Ordering::Equal
}

pub fn safe_download_url(raw: &str) -> String {
    match Url::parse(raw.trim()) {
        Ok(u) if trusted_url(&u, false) => u.to_string(),
        _ => String::new(),
    }
}

pub fn decide(cur: &str, doc: RemoteDoc) -> LauncherStatus {
    let Some(l) = doc.launcher else {
        return LauncherStatus::offline();
    };
    let mut st = LauncherStatus {
        state: "ok".into(),
        blocked: false,
        title: String::new(),
        message: l.message.trim().to_string(),
        current: cur.into(),
        latest: l.latest_version.clone(),
        minimum: l.minimum_version.clone(),
        download_url: safe_download_url(&l.download_url),
        self_update: false,
        sha256: String::new(),
    };

    let apply_default = |st: &mut LauncherStatus, title: &str, msg: &str| {
        st.title = title.into();
        if st.message.is_empty() {
            st.message = msg.into();
        }
    };

    let below_min = !l.minimum_version.is_empty()
        && compare_versions(cur, &l.minimum_version).is_lt();
    let below_latest = !l.latest_version.is_empty()
        && compare_versions(cur, &l.latest_version).is_lt();

    if l.enabled == Some(false) {
        st.state = "disabled".into();
        st.blocked = true;
        apply_default(
            &mut st,
            "Launcher Disabled",
            "Lumora Launcher is temporarily disabled. Try again later.",
        );
    } else if l.maintenance {
        st.state = "maintenance".into();
        st.blocked = true;
        apply_default(
            &mut st,
            "Under Maintenance",
            "Lumora Roleplay is currently undergoing maintenance. Check back shortly.",
        );
    } else if below_min || (l.force_update && below_latest) {
        st.state = "force".into();
        st.blocked = true;
        apply_default(
            &mut st,
            "Update Required",
            "This launcher version is no longer supported. Install the latest version to continue.",
        );
    } else if below_latest {
        st.state = "update".into();
        apply_default(&mut st, "Update Available", "A newer version of Lumora Launcher is ready.");
    }

    let sum = l.sha256.trim().to_ascii_lowercase();
    if valid_sha256(&sum)
        && !st.download_url.is_empty()
        && (st.state == "update" || st.state == "force")
    {
        st.self_update = true;
        st.sha256 = sum;
    }

    st
}

pub async fn fetch_remote_status() -> LauncherStatus {
    let target = std::env::var("LUMORA_STATUS_URL").unwrap_or_else(|_| STATUS_URL.to_string());
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let sep = if target.contains('?') { "&" } else { "?" };
    let url = format!("{target}{sep}t={ts}");

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(c) => c,
        Err(_) => return fallback_dev_or_offline(),
    };

    let resp = match client
        .get(url)
        .header("Cache-Control", "no-cache")
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r,
        _ => return fallback_dev_or_offline(),
    };

    let bytes = match resp.bytes().await {
        Ok(b) if b.len() <= 64 * 1024 => b,
        _ => return fallback_dev_or_offline(),
    };

    let slice = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    match serde_json::from_slice::<RemoteDoc>(slice) {
        Ok(doc) if doc.launcher.is_some() => decide(VERSION, doc),
        _ => fallback_dev_or_offline(),
    }
}

/// Di build release selalu fail-closed (`offline`).
/// Di build debug lokal, fallback membaca `../launcher.json` agar development UI lancar.
fn fallback_dev_or_offline() -> LauncherStatus {
    #[cfg(debug_assertions)]
    {
        let candidates = ["launcher.json", "../launcher.json"];
        for p in candidates {
            if let Ok(raw) = std::fs::read(p) {
                let slice = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&raw);
                if let Ok(doc) = serde_json::from_slice::<RemoteDoc>(slice) {
                    if doc.launcher.is_some() {
                        return decide(VERSION, doc);
                    }
                }
            }
        }
        return LauncherStatus {
            state: "ok".into(),
            blocked: false,
            title: String::new(),
            message: String::new(),
            current: VERSION.into(),
            latest: VERSION.into(),
            minimum: VERSION.into(),
            download_url: String::new(),
            self_update: false,
            sha256: String::new(),
        };
    }
    #[cfg(not(debug_assertions))]
    {
        LauncherStatus::offline()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(compare_versions("1.0.2", "1.0.10").is_lt());
        assert!(compare_versions("v1.0.5", "1.0.5").is_eq());
        assert!(compare_versions("2.0.0", "1.9.9").is_gt());
    }
}
