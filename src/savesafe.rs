// v11: Save safety — atomic writes (tmp + rename), a 3-deep backup rotation
// of save.json, and export/import. The rotation order is pure data so it is
// unit-tested without touching the filesystem.

use std::io;
use std::path::{Path, PathBuf};

/// Where saves live (mirrors app::save_dir so this module stays standalone).
pub fn dir() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("banana-calc"),
    )
}

pub fn save_file() -> Option<PathBuf> {
    Some(dir()?.join("save.json"))
}

pub fn export_file() -> Option<PathBuf> {
    Some(dir()?.join("export.json"))
}

/// Backup suffixes, oldest-last: .1 is the most recent backup.
pub const BACKUPS: [&str; 3] = ["save.json.1", "save.json.2", "save.json.3"];

/// The rename chain to run BEFORE writing a fresh save.json, in order:
/// drop the oldest, shift each backup up, then promote the live file.
/// Pure data so the ordering is testable without file I/O.
pub fn rotation_moves() -> Vec<(&'static str, &'static str)> {
    vec![
        (BACKUPS[2], BACKUPS[2]), // .3 is dropped by the caller (no move needed)
        (BACKUPS[1], BACKUPS[2]), // .2 -> .3
        (BACKUPS[0], BACKUPS[1]), // .1 -> .2
        ("save.json", BACKUPS[0]), // live -> .1
    ]
}

/// Rotate existing backups out of the way. Missing files are skipped;
/// the oldest (.3) is removed. Best-effort: errors are ignored so a
/// read-only config dir never blocks the app from running.
pub fn rotate_backups() {
    let Some(d) = dir() else { return };
    // Drop the oldest.
    let _ = std::fs::remove_file(d.join(BACKUPS[2]));
    // Shift .2 -> .3, .1 -> .2 (in that order), skipping missing sources.
    for &(from, to) in &rotation_moves()[1..3] {
        let src = d.join(from);
        if src.exists() {
            let _ = std::fs::rename(&src, d.join(to));
        }
    }
    // Promote the live save.
    let live = d.join("save.json");
    if live.exists() {
        let _ = std::fs::rename(&live, d.join(BACKUPS[0]));
    }
}

/// Atomic write: write `name.tmp` in the same directory, then rename over
/// the target. A crash mid-write leaves the old file (or the tmp) intact.
pub fn atomic_write(path: &Path, text: &str) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Full safe-save sequence: rotate current backups, then atomically write
/// the new save. Returns Ok(()) when the write landed.
pub fn safe_save(text: &str) -> io::Result<()> {
    let Some(p) = save_file() else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no save dir"));
    };
    if let Some(d) = dir() {
        std::fs::create_dir_all(&d)?;
    }
    rotate_backups();
    atomic_write(&p, text)
}

/// Load the live save; on any failure fall back to the backups, newest
/// first. Returns (text, which_file_index) — index 0 = live save.json.
pub fn load_with_backups() -> Option<(String, u8)> {
    let d = dir()?;
    // Try the live file first.
    if let Ok(txt) = std::fs::read_to_string(d.join("save.json")) {
        if !txt.trim().is_empty() {
            return Some((txt, 0));
        }
    }
    // Then backups, newest first.
    for (i, name) in BACKUPS.iter().enumerate() {
        if let Ok(txt) = std::fs::read_to_string(d.join(name)) {
            if !txt.trim().is_empty() {
                return Some((txt, i as u8 + 1));
            }
        }
    }
    None
}

/// Export: copy the live save to export.json. Returns the path written.
pub fn export_save() -> io::Result<PathBuf> {
    let d = dir().ok_or(io::Error::new(io::ErrorKind::NotFound, "no dir"))?;
    let src = d.join("save.json");
    let dst = d.join("export.json");
    std::fs::copy(&src, &dst)?;
    Ok(dst)
}

/// Import: read export.json and atomically write it over save.json
/// (after rotating backups, so the pre-import state is recoverable).
/// Returns the imported text.
pub fn import_save() -> io::Result<String> {
    let d = dir().ok_or(io::Error::new(io::ErrorKind::NotFound, "no dir"))?;
    let txt = std::fs::read_to_string(d.join("export.json"))?;
    if txt.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "export.json is empty",
        ));
    }
    safe_save(&txt)?;
    Ok(txt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_order_is_newest_safe() {
        let moves = rotation_moves();
        // First real move shifts .2 -> .3 (index 0 is the .3 drop marker).
        assert_eq!(moves[1], (BACKUPS[1], BACKUPS[2]));
        assert_eq!(moves[2], (BACKUPS[0], BACKUPS[1]));
        // Last move promotes the live file.
        assert_eq!(moves[3], ("save.json", BACKUPS[0]));
        assert_eq!(moves.len(), 4);
    }

    #[test]
    fn backup_names_are_ordered() {
        assert_eq!(BACKUPS.len(), 3);
        assert_eq!(BACKUPS[0], "save.json.1");
        assert_eq!(BACKUPS[2], "save.json.3");
    }

    #[test]
    fn paths_are_under_config_dir() {
        let d = dir().expect("HOME set in test env");
        assert!(d.ends_with(".config/banana-calc"));
        let s = save_file().unwrap();
        assert_eq!(s.file_name().unwrap(), "save.json");
        let e = export_file().unwrap();
        assert_eq!(e.file_name().unwrap(), "export.json");
    }
}
