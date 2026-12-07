use crate::fivem_ini::is_fivem_running;
use crate::settings::{valid_nickname, SettingsResult};
use crate::AppState;

pub fn keep_nickname(state: &AppState, name: &str) -> SettingsResult {
    if !state.allowed() {
        return SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        };
    }
    let clean = match valid_nickname(name) {
        Ok(n) => n,
        Err(e) => return SettingsResult { ok: false, msg: e },
    };
    state.cfg.update(|c| c.kept_nick = clean.clone());
    SettingsResult {
        ok: true,
        msg: format!(
            "Saved \"{clean}\" to Keep for Lumora. Applied automatically on Connect."
        ),
    }
}

pub fn remove_kept_nickname(state: &AppState) -> SettingsResult {
    if !state.allowed() {
        return SettingsResult {
            ok: false,
            msg: state.locked_msg(),
        };
    }
    state.cfg.update(|c| c.kept_nick.clear());
    SettingsResult {
        ok: true,
        msg: "Keep for Lumora cleared.".into(),
    }
}

pub fn apply_kept_nickname(state: &AppState) -> String {
    let kept = state.cfg.get().kept_nick;
    if kept.is_empty() {
        return String::new();
    }
    let kept = match valid_nickname(&kept) {
        Ok(k) => k,
        Err(e) => return format!("Kept nickname is invalid: {e}"),
    };
    let info = state.get_nickname_info();
    if info.ok && info.value == kept && info.cfg_value == kept {
        return String::new();
    }
    if is_fivem_running() {
        return format!("Nickname \"{kept}\" could not be applied while FiveM is running.");
    }
    let res = state.write_nickname_both(&kept);
    if !res.ok {
        return format!("Unable to apply kept nickname: {}", res.msg);
    }
    format!("Nickname set to \"{kept}\".")
}
