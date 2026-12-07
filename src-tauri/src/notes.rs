use chrono::DateTime;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use crate::status::safe_download_url;
use crate::USER_AGENT;

pub const RELEASES_API: &str = "https://api.github.com/repos/lumora-rp/Lumora-Launcher/releases";

static NOTES_CACHE: Lazy<Mutex<HashMap<String, ReleaseNotes>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseNotes {
    pub ok: bool,
    pub tag: String,
    pub title: String,
    pub body: String,
    pub url: String,
    pub published: i64,
}

#[derive(Deserialize)]
struct GhRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: String,
}

async fn fetch_release(client: &reqwest::Client, url: &str) -> Result<ReleaseNotes, String> {
    let resp = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }

    let r: GhRelease = resp.json().await.map_err(|e| e.to_string())?;
    if r.tag_name.is_empty() {
        return Err("Invalid release response.".into());
    }
    let published = DateTime::parse_from_rfc3339(&r.published_at)
        .map(|d| d.timestamp_millis())
        .unwrap_or(0);

    Ok(ReleaseNotes {
        ok: true,
        tag: r.tag_name,
        title: r.name,
        body: r.body.replace("\r\n", "\n"),
        url: safe_download_url(&r.html_url),
        published,
    })
}

pub async fn get_release_notes(version: &str) -> ReleaseNotes {
    let version = version.trim();
    if version.is_empty() {
        return ReleaseNotes::default();
    }
    {
        let cache = NOTES_CACHE.lock().unwrap();
        if let Some(cached) = cache.get(version) {
            return cached.clone();
        }
    }

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(c) => c,
        Err(_) => return ReleaseNotes::default(),
    };

    let v = version.trim_start_matches(['v', 'V']);
    let paths = [
        format!("{}/tags/{}", RELEASES_API, v),
        format!("{}/tags/v{}", RELEASES_API, v),
        format!("{}/latest", RELEASES_API),
    ];

    for url in paths {
        if let Ok(notes) = fetch_release(&client, &url).await {
            let mut cache = NOTES_CACHE.lock().unwrap();
            cache.insert(version.to_string(), notes.clone());
            return notes;
        }
    }

    ReleaseNotes::default()
}
