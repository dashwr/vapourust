//! Steam installation discovery and fresh-start directory initialization.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

/// Resolved Steam installation paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamInstall {
    /// Root directory of the Steam installation (e.g. `~/.local/share/Steam`).
    pub root: PathBuf,
    /// Path to the `steamapps` directory inside `root`.
    pub steamapps: PathBuf,
    /// Path to the `config` directory inside `root`.
    pub config_dir: PathBuf,
    /// Whether this installation was initialized as a clean fresh-start directory.
    pub is_fresh_start: bool,
}

/// Discovers an existing Steam installation on disk.
///
/// Checks `custom_path` (if provided), `~/.local/share/Steam`, and `~/.steam/steam`
/// in order, returning the first directory that contains a valid `steamapps/` directory.
pub fn discover_steam_install(custom_path: Option<&Path>) -> Option<SteamInstall> {
    let base_dirs = BaseDirs::new();
    let home_dir = base_dirs.as_ref().map(BaseDirs::home_dir);
    discover_steam_install_with_home(custom_path, home_dir)
}

fn discover_steam_install_with_home(
    custom_path: Option<&Path>,
    home_dir: Option<&Path>,
) -> Option<SteamInstall> {
    if let Some(custom) = custom_path {
        if let Some(install) = validate_steam_root(custom) {
            debug!(root = %install.root.display(), "discovered Steam installation at custom path");
            return Some(install);
        }
    }

    if let Some(home) = home_dir {
        let default_candidates = [
            home.join(".local").join("share").join("Steam"),
            home.join(".steam").join("steam"),
        ];

        for candidate in &default_candidates {
            if let Some(install) = validate_steam_root(candidate) {
                debug!(
                    root = %install.root.display(),
                    "discovered Steam installation at default path"
                );
                return Some(install);
            }
        }
    }

    debug!("no existing Steam installation found");
    None
}

fn validate_steam_root(root: &Path) -> Option<SteamInstall> {
    let steamapps = root.join("steamapps");
    if root.is_dir() && steamapps.is_dir() {
        Some(SteamInstall {
            root: root.to_path_buf(),
            steamapps,
            config_dir: root.join("config"),
            is_fresh_start: false,
        })
    } else {
        None
    }
}

/// Initializes a minimal Steam-compatible directory structure at `target_root`
/// without touching any existing Steam installation on the system.
///
/// Creates `steamapps/common`, `steamapps/compatdata`, `config`, and `userdata`
/// inside `target_root`.
pub fn init_fresh_steam_dir(target_root: &Path) -> io::Result<SteamInstall> {
    let steamapps = target_root.join("steamapps");
    let config_dir = target_root.join("config");

    let required_dirs = [
        steamapps.join("common"),
        steamapps.join("compatdata"),
        config_dir.clone(),
        target_root.join("userdata"),
    ];

    for dir in &required_dirs {
        fs::create_dir_all(dir)?;
    }

    info!(
        root = %target_root.display(),
        "initialized fresh-start Steam directory structure"
    );

    Ok(SteamInstall {
        root: target_root.to_path_buf(),
        steamapps,
        config_dir,
        is_fresh_start: true,
    })
}

/// Scans a list of mount points (and optional primary Steam root) for Steam library folders.
///
/// Checks `<mount>/SteamLibrary`, `<mount>/Steam`, `<mount>/Games/SteamLibrary`, and `<mount>`
/// itself when `<mount>/steamapps` exists, deduplicating by canonical path.
pub fn scan_steam_libraries_in_mounts(
    mounts: &[PathBuf],
    primary_root: Option<&Path>,
) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();

    let mut push_if_valid = |candidate: PathBuf| {
        if candidate.join("steamapps").is_dir() {
            let key = fs::canonicalize(&candidate).unwrap_or_else(|_| candidate.clone());
            if seen.insert(key) {
                found.push(candidate);
            }
        }
    };

    if let Some(root) = primary_root {
        push_if_valid(root.to_path_buf());
    }

    for mount in mounts {
        for sub in ["SteamLibrary", "Steam", "Games/SteamLibrary"] {
            push_if_valid(mount.join(sub));
        }
        push_if_valid(mount.clone());
    }

    found
}

/// Reads `/proc/mounts` and scans mounted drives for Steam library folders.
pub fn scan_mounted_steam_libraries(primary_root: Option<&Path>) -> Vec<PathBuf> {
    let mut mounts = Vec::new();
    if let Ok(content) = fs::read_to_string("/proc/mounts") {
        for line in content.lines() {
            let mut parts = line.split_whitespace();
            let _dev = parts.next();
            let Some(mount_point) = parts.next() else {
                continue;
            };
            let Some(fs_type) = parts.next() else {
                continue;
            };
            let is_real_fs = matches!(
                fs_type,
                "ext4" | "btrfs" | "xfs" | "ntfs" | "ntfs3" | "fuseblk" | "exfat" | "vfat"
            );
            let is_user_mount = mount_point.starts_with("/mnt")
                || mount_point.starts_with("/media")
                || mount_point.starts_with("/run/media")
                || mount_point.starts_with("/home");
            if is_real_fs || is_user_mount {
                let decoded = mount_point.replace("\\040", " ");
                mounts.push(PathBuf::from(decoded));
            }
        }
    }
    scan_steam_libraries_in_mounts(&mounts, primary_root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn scans_steam_libraries_across_mount_roots() {
        let drive_a = tempdir().expect("drive a");
        let drive_b = tempdir().expect("drive b");
        fs::create_dir_all(drive_a.path().join("SteamLibrary/steamapps")).unwrap();
        fs::create_dir_all(drive_b.path().join("Steam/steamapps")).unwrap();

        let libs = scan_steam_libraries_in_mounts(
            &[drive_a.path().to_path_buf(), drive_b.path().to_path_buf()],
            None,
        );
        assert_eq!(libs.len(), 2);
        assert_eq!(libs[0], drive_a.path().join("SteamLibrary"));
        assert_eq!(libs[1], drive_b.path().join("Steam"));
    }

    #[test]
    fn discover_existing_custom_path() {
        let temp = tempdir().expect("create temp dir");
        let steamapps = temp.path().join("steamapps");
        fs::create_dir_all(&steamapps).expect("create steamapps");

        let install = discover_steam_install(Some(temp.path())).expect("should discover custom");
        assert_eq!(install.root, temp.path());
        assert_eq!(install.steamapps, steamapps);
        assert_eq!(install.config_dir, temp.path().join("config"));
        assert!(!install.is_fresh_start);
    }

    #[test]
    fn discover_existing_default_local_share_path() {
        let fake_home = tempdir().expect("create fake home");
        let local_steam = fake_home.path().join(".local").join("share").join("Steam");
        fs::create_dir_all(local_steam.join("steamapps")).expect("create steamapps");

        let install = discover_steam_install_with_home(None, Some(fake_home.path()))
            .expect("should discover ~/.local/share/Steam");
        assert_eq!(install.root, local_steam);
        assert_eq!(install.steamapps, local_steam.join("steamapps"));
        assert_eq!(install.config_dir, local_steam.join("config"));
        assert!(!install.is_fresh_start);
    }

    #[test]
    fn discover_fallback_to_dot_steam_path() {
        let fake_home = tempdir().expect("create fake home");
        let dot_steam = fake_home.path().join(".steam").join("steam");
        fs::create_dir_all(dot_steam.join("steamapps")).expect("create steamapps");

        let install = discover_steam_install_with_home(None, Some(fake_home.path()))
            .expect("should discover ~/.steam/steam");
        assert_eq!(install.root, dot_steam);
        assert_eq!(install.steamapps, dot_steam.join("steamapps"));
        assert!(!install.is_fresh_start);
    }

    #[test]
    fn discover_custom_path_takes_priority_over_defaults() {
        let fake_home = tempdir().expect("create fake home");
        let default_steam = fake_home.path().join(".local").join("share").join("Steam");
        fs::create_dir_all(default_steam.join("steamapps")).expect("create default steamapps");

        let custom = tempdir().expect("create custom dir");
        fs::create_dir_all(custom.path().join("steamapps")).expect("create custom steamapps");

        let install = discover_steam_install_with_home(Some(custom.path()), Some(fake_home.path()))
            .expect("should prefer custom path");
        assert_eq!(install.root, custom.path());
    }

    #[test]
    fn discover_missing_directories_returns_none() {
        let fake_home = tempdir().expect("create fake home");
        let empty_custom = tempdir().expect("create empty custom dir");
        let nonexistent = fake_home.path().join("nonexistent");

        assert!(discover_steam_install_with_home(None, Some(fake_home.path())).is_none());
        assert!(discover_steam_install_with_home(
            Some(empty_custom.path()),
            Some(fake_home.path())
        )
        .is_none());
        assert!(
            discover_steam_install_with_home(Some(&nonexistent), Some(fake_home.path())).is_none()
        );
        assert!(discover_steam_install_with_home(None, None).is_none());
    }

    #[test]
    fn discover_rejects_steamapps_when_not_a_directory() {
        let fake_home = tempdir().expect("create fake home");
        let custom = tempdir().expect("create custom dir");
        fs::write(custom.path().join("steamapps"), b"not a directory").expect("write file");

        assert!(
            discover_steam_install_with_home(Some(custom.path()), Some(fake_home.path())).is_none()
        );
    }

    #[test]
    fn init_fresh_steam_dir_creates_minimal_structure() {
        let temp = tempdir().expect("create temp dir");
        let target = temp.path().join("vapourust-steam");

        let install = init_fresh_steam_dir(&target).expect("initialize fresh steam dir");
        assert_eq!(install.root, target);
        assert_eq!(install.steamapps, target.join("steamapps"));
        assert_eq!(install.config_dir, target.join("config"));
        assert!(install.is_fresh_start);

        assert!(target.join("steamapps").join("common").is_dir());
        assert!(target.join("steamapps").join("compatdata").is_dir());
        assert!(target.join("config").is_dir());
        assert!(target.join("userdata").is_dir());

        let discovered =
            discover_steam_install(Some(&target)).expect("fresh dir should be discoverable");
        assert_eq!(discovered.root, target);
        assert!(!discovered.is_fresh_start);
    }

    #[test]
    fn init_fresh_steam_dir_does_not_touch_existing_install() {
        let existing = tempdir().expect("create existing dir");
        let existing_steamapps = existing.path().join("steamapps");
        fs::create_dir_all(&existing_steamapps).expect("create existing steamapps");
        let marker = existing_steamapps.join("libraryfolders.vdf");
        fs::write(&marker, b"existing-data").expect("write marker");

        let fresh_parent = tempdir().expect("create fresh parent");
        let fresh_target = fresh_parent.path().join("fresh");
        let install = init_fresh_steam_dir(&fresh_target).expect("initialize fresh dir");
        assert!(install.is_fresh_start);

        let marker_contents = fs::read(&marker).expect("read existing marker");
        assert_eq!(marker_contents, b"existing-data");
        assert!(!existing.path().join("userdata").exists());
    }
}
