use futures_util::future::join_all;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::config::DiscordLink;
use crate::USER_AGENT;

const DISCORD_TTL: Duration = Duration::from_secs(300);

static DISCORD_CACHE: Lazy<Mutex<HashMap<String, (DiscordInfo, Instant)>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordInfo {
    pub name: String,
    pub url: String,
    pub ok: bool,
    pub members: i32,
    pub online: i32,
    pub icon: String,
}

#[derive(Deserialize)]
struct InviteResp {
    #[serde(default)]
    approximate_member_count: i32,
    #[serde(default)]
    approximate_presence_count: i32,
    guild: Option<InviteGuild>,
}

#[derive(Deserialize)]
struct InviteGuild {
    #[serde(default)]
    id: String,
    #[serde(default)]
    icon: String,
}

async fn fetch_one(link: DiscordLink) -> DiscordInfo {
    {
        let cache = DISCORD_CACHE.lock().unwrap();
        if let Some((cached, at)) = cache.get(&link.url) {
            if at.elapsed() < DISCORD_TTL {
                let mut c = cached.clone();
                c.name = link.name;
                return c;
            }
        }
    }

    let mut info = DiscordInfo {
        name: link.name.clone(),
        url: link.url.clone(),
        ok: false,
        members: 0,
        online: 0,
        icon: String::new(),
    };

    let code = match url::Url::parse(&link.url) {
        Ok(u) => u
            .path_segments()
            .and_then(|mut s| s.next_back())
            .unwrap_or("")
            .to_string(),
        Err(_) => return info,
    };
    if code.is_empty() {
        return info;
    }

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(c) => c,
        Err(_) => return info,
    };

    let endpoint = format!(
        "https://discord.com/api/v10/invites/{}?with_counts=true",
        code
    );
    let resp = match client.get(endpoint).send().await {
        Ok(r) if r.status().is_success() => r,
        _ => return info,
    };

    if let Ok(parsed) = resp.json::<InviteResp>().await {
        if parsed.approximate_member_count > 0 {
            info.ok = true;
            info.members = parsed.approximate_member_count;
            info.online = parsed.approximate_presence_count;
            if let Some(g) = parsed.guild {
                if !g.id.is_empty() && !g.icon.is_empty() {
                    let ext = if g.icon.starts_with("a_") { "gif" } else { "png" };
                    info.icon = format!(
                        "https://cdn.discordapp.com/icons/{}/{}.{}?size=64",
                        g.id, g.icon, ext
                    );
                }
            }
            let mut cache = DISCORD_CACHE.lock().unwrap();
            cache.insert(link.url, (info.clone(), Instant::now()));
        }
    }

    info
}

pub async fn fetch_discords(links: Vec<DiscordLink>) -> Vec<DiscordInfo> {
    join_all(links.into_iter().map(fetch_one)).await
}
