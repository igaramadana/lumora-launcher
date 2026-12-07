use rusty_leveldb::{LdbIterator, Options, DB};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const NUI_ORIGIN: &str = "https://nui-game-internal";
const NICK_OVERRIDE_KEY: &str = "nickOverride";

pub const ERR_NO_NICK_STORE: &str = "FiveM Settings storage not found";

fn profile_dirs(fivem_app: &str) -> Vec<PathBuf> {
    let base = Path::new(fivem_app).join("data").join("nui-storage");
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut cands: Vec<(PathBuf, SystemTime)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("context-server_") {
            continue;
        }
        let ldb = entry.path().join("Local Storage").join("leveldb");
        if !ldb.is_dir() {
            continue;
        }
        let mut newest = SystemTime::UNIX_EPOCH;
        if let Ok(files) = fs::read_dir(&ldb) {
            for f in files.flatten() {
                if let Ok(meta) = f.metadata() {
                    if let Ok(mod_t) = meta.modified() {
                        if mod_t > newest {
                            newest = mod_t;
                        }
                    }
                }
            }
        }
        cands.push((ldb, newest));
    }
    cands.sort_by(|a, b| b.1.cmp(&a.1));
    cands.into_iter().map(|(p, _)| p).collect()
}

#[cfg(windows)]
fn open_shared(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .read(true)
        .share_mode(0x1 | 0x2 | 0x4) // FILE_SHARE_READ | WRITE | DELETE
        .open(path)
}

#[cfg(not(windows))]
fn open_shared(path: &Path) -> io::Result<File> {
    File::open(path)
}

fn copy_file_shared(src: &Path, dst: &Path) -> io::Result<()> {
    let mut input = open_shared(src)?;
    let mut output = File::create(dst)?;
    io::copy(&mut input, &mut output)?;
    Ok(())
}

fn copy_dir_files(src: &Path, dst: &Path) -> io::Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() || name == "LOCK" {
            continue;
        }
        copy_file_shared(&path, &dst.join(name))?;
    }
    Ok(())
}

fn clear_dir_files(dir: &Path) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() || entry.file_name() == "LOCK" {
            continue;
        }
        fs::remove_file(path)?;
    }
    Ok(())
}

fn make_temp_dir() -> io::Result<PathBuf> {
    let unique = format!(
        "lumoranick-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let p = std::env::temp_dir().join(unique);
    fs::create_dir_all(&p)?;
    Ok(p)
}

fn decode_local_storage_value(b: &[u8]) -> String {
    if b.is_empty() {
        return String::new();
    }
    let body = &b[1..];
    match b[0] {
        0 => {
            let units: Vec<u16> = body
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        1 => body.iter().map(|&c| c as char).collect(),
        _ => String::from_utf8_lossy(body).to_string(),
    }
}

fn encode_local_storage_value(s: &str) -> Vec<u8> {
    if s.chars().all(|c| (c as u32) <= 0xFF) {
        let mut out = Vec::with_capacity(1 + s.len());
        out.push(1);
        for c in s.chars() {
            out.push(c as u8);
        }
        out
    } else {
        let utf16: Vec<u16> = s.encode_utf16().collect();
        let mut out = Vec::with_capacity(1 + utf16.len() * 2);
        out.push(0);
        for u in utf16 {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out
    }
}

fn read_override_from_dir(dir: &Path) -> Option<String> {
    let tmp = make_temp_dir().ok()?;
    let result = (|| {
        copy_dir_files(dir, &tmp).ok()?;
        let mut opts = Options::default();
        opts.create_if_missing = false;
        let mut db = DB::open(&tmp, opts).ok()?;
        let prefix = format!("_{NUI_ORIGIN}\0");
        let prefix_bytes = prefix.as_bytes();

        let mut iter = db.new_iter().ok()?;
        iter.seek(prefix_bytes);
        let mut k = Vec::new();
        let mut v = Vec::new();
        while iter.valid() {
            if !iter.current(&mut k, &mut v) {
                break;
            }
            if !k.starts_with(prefix_bytes) {
                break;
            }
            let suffix = &k[prefix_bytes.len()..];
            if suffix.len() > 1 && &suffix[1..] == NICK_OVERRIDE_KEY.as_bytes() {
                return Some(decode_local_storage_value(&v));
            }
            if !iter.advance() {
                break;
            }
        }
        None
    })();
    let _ = fs::remove_dir_all(&tmp);
    result
}

fn has_origin(dir: &Path) -> bool {
    let Ok(tmp) = make_temp_dir() else {
        return false;
    };
    let found = (|| -> Option<bool> {
        copy_dir_files(dir, &tmp).ok()?;
        let mut opts = Options::default();
        opts.create_if_missing = false;
        let mut db = DB::open(&tmp, opts).ok()?;
        let prefix = format!("_{NUI_ORIGIN}\0");
        let prefix_bytes = prefix.as_bytes();

        let mut iter = db.new_iter().ok()?;
        iter.seek(prefix_bytes);
        let mut k = Vec::new();
        let mut v = Vec::new();
        if iter.valid() && iter.current(&mut k, &mut v) && k.starts_with(prefix_bytes) {
            return Some(true);
        }
        Some(false)
    })()
    .unwrap_or(false);
    let _ = fs::remove_dir_all(&tmp);
    found
}

pub fn read_nick_override(fivem_app: &str) -> Option<(String, String)> {
    for d in profile_dirs(fivem_app) {
        if let Some(val) = read_override_from_dir(&d) {
            return Some((val, d.to_string_lossy().to_string()));
        }
    }
    None
}

pub fn write_nick_override(fivem_app: &str, name: &str) -> Result<(), String> {
    let mut target: Option<PathBuf> = None;
    for d in profile_dirs(fivem_app) {
        if read_override_from_dir(&d).is_some() || has_origin(&d) {
            target = Some(d);
            break;
        }
    }
    let Some(dir) = target else {
        return Err(ERR_NO_NICK_STORE.into());
    };
    write_nick_override_dir(&dir, name)
}

fn write_nick_override_dir(dir: &Path, name: &str) -> Result<(), String> {
    let parent = dir
        .parent()
        .ok_or_else(|| "Invalid LevelDB parent directory.".to_string())?;
    let once = parent.join("leveldb.lumorabak");
    let run = parent.join("leveldb.lumorabak-run");

    for (b, force) in [(&once, false), (&run, true)] {
        if force || !b.exists() {
            let _ = fs::remove_dir_all(b);
            fs::create_dir_all(b).map_err(|e| e.to_string())?;
            if let Err(e) = copy_dir_files(dir, b) {
                let _ = fs::remove_dir_all(b);
                return Err(format!("Unable to create backup: {e}"));
            }
        }
    }

    let restore = |cause: String| -> String {
        if clear_dir_files(dir).is_ok() && copy_dir_files(&run, dir).is_ok() {
            let _ = fs::remove_dir_all(&run);
            return format!("{cause} (storage restored from backup)");
        }
        format!(
            "{cause} (automatic rollback failed; backup kept at {})",
            run.display()
        )
    };

    let mut opts = Options::default();
    opts.create_if_missing = false;
    let mut db = match DB::open(dir, opts) {
        Ok(db) => db,
        Err(e) => {
            let _ = fs::remove_dir_all(&run);
            return Err(format!(
                "Unable to open storage (is FiveM still running?): {e}"
            ));
        }
    };

    let key = format!("_{NUI_ORIGIN}\0\x01{NICK_OVERRIDE_KEY}");
    let write_res = if name.is_empty() {
        db.delete(key.as_bytes())
    } else {
        db.put(key.as_bytes(), &encode_local_storage_value(name))
    };
    let flush_res = db.flush();
    drop(db);

    if let Err(e) = write_res.and(flush_res) {
        return Err(restore(e.to_string()));
    }

    let verified = read_override_from_dir(dir);
    let ok = if name.is_empty() {
        verified.is_none()
    } else {
        verified.as_deref() == Some(name)
    };
    if !ok {
        return Err(restore(
            "Written value could not be verified after save.".into(),
        ));
    }

    let _ = fs::remove_dir_all(&run);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_latin1_and_utf16() {
        let latin = "LumoraPlayer_01";
        assert_eq!(decode_local_storage_value(&encode_local_storage_value(latin)), latin);

        let unicode = "Lumora✨Rp";
        assert_eq!(
            decode_local_storage_value(&encode_local_storage_value(unicode)),
            unicode
        );
    }
}
