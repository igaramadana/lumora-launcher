use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::status::STATUS_URL;
use crate::USER_AGENT;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ServerFeed {
    pub ok: bool,
    pub restart_schedule: Vec<String>,
    pub news: Vec<NewsItem>,
    pub source: String,
}

#[derive(Deserialize)]
struct FeedDoc {
    #[serde(default)]
    restart_schedule: Vec<String>,
    #[serde(default)]
    news: Vec<NewsItem>,
}

fn parse_feed(raw: &[u8], source: &str) -> Option<ServerFeed> {
    let slice = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(raw);
    let doc: FeedDoc = serde_json::from_slice(slice).ok()?;
    Some(ServerFeed {
        ok: true,
        restart_schedule: doc.restart_schedule,
        news: doc.news,
        source: source.into(),
    })
}

pub async fn fetch_server_feed() -> ServerFeed {
    let target = std::env::var("LUMORA_STATUS_URL").unwrap_or_else(|_| STATUS_URL.to_string());
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let sep = if target.contains('?') { "&" } else { "?" };
    let url = format!("{target}{sep}t={ts}");

    if let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent(USER_AGENT)
        .build()
    {
        if let Ok(resp) = client
            .get(url)
            .header("Cache-Control", "no-cache")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    if let Some(feed) = parse_feed(&bytes, "remote") {
                        return feed;
                    }
                }
            }
        }
    }

    for candidate in ["launcher.json", "../launcher.json"] {
        if let Ok(raw) = std::fs::read(candidate) {
            if let Some(feed) = parse_feed(&raw, "local") {
                return feed;
            }
        }
    }

    ServerFeed {
        ok: true,
        restart_schedule: vec!["06:00 WIB".into(), "18:00 WIB".into()],
        news: Vec::new(),
        source: "default".into(),
    }
}
