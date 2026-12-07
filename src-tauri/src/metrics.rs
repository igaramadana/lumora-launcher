use chrono::DateTime;
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::USER_AGENT;

const METRICS_TTL: Duration = Duration::from_secs(120);

static RE_FLIGHT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?s)self\.__next_f\.push\(\[1,("(?:[^"\\]|\\.)*")\]\)"#).unwrap());

static METRICS_CACHE: Lazy<Mutex<Option<(Metrics, Instant)>>> = Lazy::new(|| Mutex::new(None));

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricPoint {
    pub t: i64,
    pub n: i32,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub ok: bool,
    pub players: i32,
    pub avg: i32,
    pub peak: i32,
    pub min: i32,
    pub rank: i32,
    pub series: Vec<MetricPoint>,
    pub updated: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerDoc {
    #[serde(default)]
    pub players: i32,
    #[serde(default)]
    pub avg_players: i32,
    #[serde(default)]
    pub max_players: i32,
    #[serde(default)]
    pub min_players: i32,
    #[serde(default)]
    pub rank: i32,
    #[serde(default)]
    pub player_counts: Vec<RawPlayerCount>,
    #[serde(default)]
    pub resources: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawPlayerCount {
    #[serde(rename = "playerCount", default)]
    pub n: i32,
    #[serde(rename = "timestmap", default)]
    pub t: String,
}

pub async fn fetch_server_doc(id: &str) -> Result<ServerDoc, String> {
    if id.trim().is_empty() {
        return Err("5metrics server ID is empty.".into());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!("https://5metrics.dev/server/{}", id.trim());
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("5metrics HTTP {}", resp.status().as_u16()));
    }
    let html = resp.text().await.map_err(|e| e.to_string())?;

    let mut payload = String::new();
    for cap in RE_FLIGHT.captures_iter(&html) {
        if let Some(m) = cap.get(1) {
            if let Ok(chunk) = serde_json::from_str::<String>(m.as_str()) {
                payload.push_str(&chunk);
            }
        }
    }

    let marker = r#""server":{"#;
    let at = payload
        .find(marker)
        .ok_or_else(|| "Unexpected 5metrics page format.".to_string())?;
    let slice = &payload[at + r#""server":"#.len()..];
    let mut de = serde_json::Deserializer::from_str(slice);
    ServerDoc::deserialize(&mut de).map_err(|e| format!("Unable to parse 5metrics data: {e}"))
}

pub async fn get_metrics_cached(metrics_id: &str) -> Metrics {
    {
        let guard = METRICS_CACHE.lock().unwrap();
        if let Some((cached, at)) = guard.as_ref() {
            if cached.ok && at.elapsed() < METRICS_TTL {
                return cached.clone();
            }
        }
    }

    match fetch_server_doc(metrics_id).await {
        Ok(doc) => {
            let mut series = Vec::new();
            for pt in doc.player_counts {
                if let Ok(dt) = DateTime::parse_from_rfc3339(&pt.t) {
                    series.push(MetricPoint {
                        t: dt.timestamp_millis(),
                        n: pt.n,
                    });
                }
            }
            let updated = series.last().map(|p| p.t).unwrap_or(0);
            let out = Metrics {
                ok: true,
                players: doc.players,
                avg: doc.avg_players,
                peak: doc.max_players,
                min: doc.min_players,
                rank: doc.rank,
                series,
                updated,
                error: None,
            };
            let mut guard = METRICS_CACHE.lock().unwrap();
            *guard = Some((out.clone(), Instant::now()));
            out
        }
        Err(err) => {
            let guard = METRICS_CACHE.lock().unwrap();
            if let Some((cached, _)) = guard.as_ref() {
                if cached.ok {
                    return cached.clone();
                }
            }
            Metrics {
                error: Some(err),
                ..Default::default()
            }
        }
    }
}
