//! SteamVR detection and runtime launch delegation (AppID 250820).

use std::path::{Path, PathBuf};

pub const STEAMVR_APP_ID: u32 = 250820;

/// Detects an installed SteamVR runtime directory across Steam library roots.
pub fn detect_steamvr(library_roots: &[PathBuf]) -> Option<PathBuf> {
    for root in library_roots {
        let steamapps = root.join("steamapps");
        let manifest = steamapps.join(format!("appmanifest_{STEAMVR_APP_ID}.acf"));
        let vr_dir = steamapps.join("common/SteamVR");
        if (manifest.is_file() || vr_dir.is_dir()) && vr_dir.join("bin/vrstartup.sh").is_file() {
            return Some(vr_dir);
        }
    }
    None
}

/// Builds the executable path and arguments for launching SteamVR.
pub fn build_vr_launch_command(steamvr_dir: &Path) -> (PathBuf, Vec<String>) {
    (
        steamvr_dir.join("bin/vrstartup.sh"),
        vec!["--vr".to_string()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_steamvr_when_vrstartup_exists() {
        let dir = tempfile::tempdir().unwrap();
        let bin_dir = dir.path().join("steamapps/common/SteamVR/bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::write(bin_dir.join("vrstartup.sh"), b"#!/bin/sh\n").unwrap();

        let found = detect_steamvr(&[dir.path().to_path_buf()]).expect("steamvr");
        let (cmd, args) = build_vr_launch_command(&found);
        assert!(cmd.ends_with("vrstartup.sh"));
        assert_eq!(args, vec!["--vr"]);
    }
}
