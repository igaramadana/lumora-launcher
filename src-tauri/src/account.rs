use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::config::SavedDiscordUser;
use crate::USER_AGENT;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CharacterCard {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub job: String,
    #[serde(default)]
    pub grade: String,
    #[serde(default)]
    pub citizen_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountProfile {
    pub oauth_configured: bool,
    pub api_configured: bool,
    pub logged_in: bool,
    pub user: Option<SavedDiscordUser>,
    pub whitelist_status: String, // unknown | approved | pending | rejected | unconfigured
    pub whitelist_label: String,
    pub queue_position: Option<i32>,
    pub character: Option<CharacterCard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Deserialize)]
struct DiscordMe {
    id: String,
    username: String,
    #[serde(default)]
    global_name: Option<String>,
    #[serde(default)]
    avatar: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteAccountResp {
    #[serde(default)]
    whitelist_status: String,
    #[serde(default)]
    whitelist_label: String,
    #[serde(default)]
    queue_position: Option<i32>,
    #[serde(default)]
    character: Option<CharacterCard>,
}

pub async fn fetch_account_profile(
    discord_client_id: &str,
    account_api_url: &str,
    saved_user: Option<SavedDiscordUser>,
) -> AccountProfile {
    let oauth_configured = !discord_client_id.trim().is_empty();
    let api_configured = !account_api_url.trim().is_empty();

    let Some(user) = saved_user else {
        return AccountProfile {
            oauth_configured,
            api_configured,
            logged_in: false,
            user: None,
            whitelist_status: if oauth_configured {
                "unknown".into()
            } else {
                "unconfigured".into()
            },
            whitelist_label: "Not Connected".into(),
            queue_position: None,
            character: None,
            note: if !oauth_configured {
                Some(
                    "Enter your Discord Client ID (and optional Account API URL) to enable Discord Sign-In and live whitelist status.".into(),
                )
            } else {
                None
            },
        };
    };

    if !api_configured {
        return AccountProfile {
            oauth_configured,
            api_configured: false,
            logged_in: true,
            user: Some(user),
            whitelist_status: "unconfigured".into(),
            whitelist_label: "Discord Connected".into(),
            queue_position: None,
            character: None,
            note: Some(
                "Discord account connected. Add your Lumora Account API URL to display live whitelist and character details.".into(),
            ),
        };
    }

    let endpoint = if account_api_url.contains("{discord_id}") {
        account_api_url.replace("{discord_id}", &user.id)
    } else {
        let sep = if account_api_url.contains('?') { "&" } else { "?" };
        format!("{account_api_url}{sep}discord_id={}", user.id)
    };

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return AccountProfile {
                oauth_configured,
                api_configured: true,
                logged_in: true,
                user: Some(user),
                whitelist_status: "unknown".into(),
                whitelist_label: "API Request Failed".into(),
                queue_position: None,
                character: None,
                note: Some(e.to_string()),
            }
        }
    };

    match client.get(endpoint).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<RemoteAccountResp>().await {
            Ok(data) => {
                let status = if data.whitelist_status.is_empty() {
                    "unknown".into()
                } else {
                    data.whitelist_status
                };
                let label = if !data.whitelist_label.is_empty() {
                    data.whitelist_label
                } else {
                    match status.as_str() {
                        "approved" => "Whitelisted".into(),
                        "pending" => "Pending Review".into(),
                        "rejected" => "Not Whitelisted".into(),
                        _ => "Unknown Status".into(),
                    }
                };
                AccountProfile {
                    oauth_configured,
                    api_configured: true,
                    logged_in: true,
                    user: Some(user),
                    whitelist_status: status,
                    whitelist_label: label,
                    queue_position: data.queue_position,
                    character: data.character,
                    note: None,
                }
            }
            Err(e) => AccountProfile {
                oauth_configured,
                api_configured: true,
                logged_in: true,
                user: Some(user),
                whitelist_status: "unknown".into(),
                whitelist_label: "Invalid API Response".into(),
                queue_position: None,
                character: None,
                note: Some(e.to_string()),
            },
        },
        Ok(resp) => AccountProfile {
            oauth_configured,
            api_configured: true,
            logged_in: true,
            user: Some(user),
            whitelist_status: "unknown".into(),
            whitelist_label: format!("API HTTP {}", resp.status().as_u16()),
            queue_position: None,
            character: None,
            note: Some("The whitelist API returned a non-200 response.".into()),
        },
        Err(e) => AccountProfile {
            oauth_configured,
            api_configured: true,
            logged_in: true,
            user: Some(user),
            whitelist_status: "unknown".into(),
            whitelist_label: "API Unreachable".into(),
            queue_position: None,
            character: None,
            note: Some(e.to_string()),
        },
    }
}

/// Menjalankan alur Discord OAuth2 implicit token via local callback server 127.0.0.1:42919
/// (tambahkan `http://127.0.0.1:42919/callback` di Redirects Discord Developer Portal).
pub async fn login_discord_oauth(client_id: &str) -> Result<SavedDiscordUser, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Enter a Discord Client ID before signing in.".into());
    }

    let listener = TcpListener::bind("127.0.0.1:42919")
        .await
        .map_err(|e| format!("Callback port 42919 is already in use: {e}"))?;

    let redirect_uri = "http://127.0.0.1:42919/callback";
    let auth_url = format!(
        "https://discord.com/oauth2/authorize?client_id={}&response_type=token&redirect_uri={}&scope=identify",
        cid,
        url::form_urlencoded::byte_serialize(redirect_uri.as_bytes()).collect::<String>()
    );

    let _ = crate::cache::shell_open(&auth_url, None);

    // 1) Request pertama /callback berisi fragment #access_token=... di browser -> kirim HTML kecil yang forward token ke /token?t=...
    // 2) Request kedua /token?t=... membawa access_token ke backend Rust
    let token = tokio::time::timeout(Duration::from_secs(120), async {
        loop {
            let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");

            if first_line.starts_with("GET /callback") {
                let html = r#"<!doctype html><meta charset="utf-8"><title>Lumora Launcher</title><body style="background:#0a0a0f;color:#f5f5f7;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0"><p id="m">Connecting Discord to Lumora Launcher...</p><script>const p=new URLSearchParams(location.hash.slice(1));const t=p.get('access_token');if(t){fetch('/token?t='+encodeURIComponent(t)).then(()=>{document.getElementById('m').textContent='Connected! You can close this tab.';setTimeout(()=>window.close(),1200);});}else{document.getElementById('m').textContent='Sign-in canceled or failed.';}</script></body>"#;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    html.len(),
                    html
                );
                let _ = stream.write_all(resp.as_bytes()).await;
            } else if first_line.starts_with("GET /token?") {
                let path = first_line.split_whitespace().nth(1).unwrap_or("");
                let parsed = url::Url::parse(&format!("http://127.0.0.1{path}")).ok();
                let tok = parsed.and_then(|u| {
                    u.query_pairs()
                        .find(|(k, _)| k == "t")
                        .map(|(_, v)| v.to_string())
                });
                let resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK";
                let _ = stream.write_all(resp.as_bytes()).await;
                if let Some(t) = tok {
                    return Ok::<String, String>(t);
                }
            }
        }
    })
    .await
    .map_err(|_| "Discord sign-in timed out after 2 minutes.".to_string())??;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get("https://discord.com/api/v10/users/@me")
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| format!("Unable to read Discord profile: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Discord API HTTP {}", resp.status().as_u16()));
    }

    let me: DiscordMe = resp.json().await.map_err(|e| e.to_string())?;
    let avatar = me
        .avatar
        .map(|h| {
            let ext = if h.starts_with("a_") { "gif" } else { "png" };
            format!("https://cdn.discordapp.com/avatars/{}/{}.{ext}?size=128", me.id, h)
        })
        .unwrap_or_default();

    Ok(SavedDiscordUser {
        id: me.id,
        username: me.username,
        global_name: me.global_name.unwrap_or_default(),
        avatar,
    })
}
