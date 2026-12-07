use serde::Serialize;
use std::process::Command;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WatchState {
    pub watching: bool,
    pub auto_connect: bool,
    pub gate_id: String,
    pub last_message: String,
}

pub struct ServerWatcher {
    state: Mutex<WatchState>,
}

impl ServerWatcher {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(WatchState::default()),
        }
    }

    pub fn get(&self) -> WatchState {
        self.state.lock().unwrap().clone()
    }

    pub fn set(&self, watching: bool, auto_connect: bool, gate_id: String) -> WatchState {
        let mut g = self.state.lock().unwrap();
        g.watching = watching;
        g.auto_connect = auto_connect;
        if !gate_id.is_empty() {
            g.gate_id = gate_id;
        }
        g.last_message = if watching {
            if auto_connect {
                "Watching server — will notify and auto-connect when online.".into()
            } else {
                "Watching server — a Windows notification will appear when online.".into()
            }
        } else {
            String::new()
        };
        g.clone()
    }

    pub fn mark_triggered(&self, msg: String) -> WatchState {
        let mut g = self.state.lock().unwrap();
        g.watching = false;
        g.last_message = msg;
        g.clone()
    }
}

fn escape_ps_single(s: &str) -> String {
    s.replace('\'', "''")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Mengirim notifikasi Windows Toast asli via WinRT PowerShell (tanpa jendela console).
#[cfg(windows)]
pub fn send_windows_toast(title: &str, body: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let t = escape_ps_single(title);
    let b = escape_ps_single(body);
    let script = format!(
        r#"[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null;
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null;
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument;
$xml.LoadXml('<toast><visual><binding template="ToastGeneric"><text>{t}</text><text>{b}</text></binding></visual></toast>');
$toast = [Windows.UI.Notifications.ToastNotification]::new($xml);
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Lumora Launcher').Show($toast);"#
    );

    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW);

    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("unable to send Windows notification: {e}"))
}

#[cfg(not(windows))]
pub fn send_windows_toast(_title: &str, _body: &str) -> Result<(), String> {
    Ok(())
}
