//! Local Steam screenshot discovery (`userdata/<id>/760/remote/<appid>/screenshots/`).

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Metadata for a locally stored Steam screenshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenshotEntry {
    pub app_id: u32,
    pub file_path: PathBuf,
    pub thumbnail_path: Option<PathBuf>,
    pub timestamp: u64,
}

/// Scans `steam_root/userdata/*/760/remote/*/screenshots/` for `.jpg` and `.png` captures.
pub fn scan_screenshots(steam_root: &Path) -> Vec<ScreenshotEntry> {
    let mut out = Vec::new();
    let userdata = steam_root.join("userdata");
    let Ok(users) = std::fs::read_dir(&userdata) else {
        return out;
    };

    for user in users.flatten() {
        let remote = user.path().join("760/remote");
        let Ok(apps) = std::fs::read_dir(&remote) else {
            continue;
        };
        for app in apps.flatten() {
            let Ok(app_id) = app.file_name().to_string_lossy().parse::<u32>() else {
                continue;
            };
            let shots_dir = app.path().join("screenshots");
            let Ok(files) = std::fs::read_dir(&shots_dir) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                if !path.is_file() {
                    continue;
                }
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase());
                if !matches!(ext.as_deref(), Some("jpg" | "jpeg" | "png")) {
                    continue;
                }
                let thumb = path
                    .file_name()
                    .map(|n| shots_dir.join("thumbnails").join(n))
                    .filter(|p| p.is_file());
                let timestamp = file
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                out.push(ScreenshotEntry {
                    app_id,
                    file_path: path,
                    thumbnail_path: thumb,
                    timestamp,
                });
            }
        }
    }

    out.sort_by_key(|s| std::cmp::Reverse(s.timestamp));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_userdata_screenshots_and_thumbnails() {
        let dir = tempfile::tempdir().unwrap();
        let shots = dir.path().join("userdata/12345/760/remote/620/screenshots");
        let thumbs = shots.join("thumbnails");
        std::fs::create_dir_all(&thumbs).unwrap();
        std::fs::write(shots.join("20261216_1.jpg"), b"jpg").unwrap();
        std::fs::write(thumbs.join("20261216_1.jpg"), b"thumb").unwrap();

        let list = scan_screenshots(dir.path());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].app_id, 620);
        assert!(list[0].thumbnail_path.is_some());
    }
}
