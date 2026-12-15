//! Local Steam library scanning for drives, installed games, and compatibility tools.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::compat::{scan_compat_tools, CompatTool};
use crate::discovery::SteamInstall;
use crate::vdf::{parse_vdf, VdfDocument, VdfValue};

/// Metadata for a locally installed Steam game parsed from `appmanifest_*.acf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalGame {
    pub app_id: u32,
    pub name: String,
    pub install_dir: PathBuf,
    pub library_folder: PathBuf,
    pub size_on_disk: u64,
    pub last_updated: u64,
    pub state_flags: u32,
    pub compat_tool: Option<String>,
}

/// A Steam library folder / drive discovered from `libraryfolders.vdf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryDrive {
    pub path: PathBuf,
    pub label: String,
    pub app_ids: Vec<u32>,
    pub total_bytes: u64,
}

/// Complete index of local Steam library drives, installed games, and compatibility tools.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalLibraryIndex {
    pub games: Vec<LocalGame>,
    pub drives: Vec<LibraryDrive>,
    pub compat_tools: Vec<CompatTool>,
}

impl LocalLibraryIndex {
    /// Scans the given Steam installation for library drives, installed game manifests,
    /// and available compatibility tools.
    pub fn scan(install: &SteamInstall) -> Self {
        let mut drives = load_library_drives(install);
        let mut games = Vec::new();

        for drive in &mut drives {
            let steamapps_dir = if drive.path == install.root {
                install.steamapps.clone()
            } else {
                drive.path.join("steamapps")
            };

            scan_drive_manifests(&steamapps_dir, drive, &mut games);
            drive.app_ids.sort_unstable();
        }

        games.sort_by_key(|game| game.app_id);
        let compat_tools = scan_compat_tools(&install.root);

        Self {
            games,
            drives,
            compat_tools,
        }
    }
}

fn load_library_drives(install: &SteamInstall) -> Vec<LibraryDrive> {
    let vdf_path = install.steamapps.join("libraryfolders.vdf");
    let content = match fs::read_to_string(&vdf_path) {
        Ok(content) => content,
        Err(err) => {
            debug!(
                path = %vdf_path.display(),
                error = %err,
                "libraryfolders.vdf not readable; falling back to primary steamapps"
            );
            return vec![default_drive(&install.root)];
        }
    };

    let doc = match parse_vdf(&content) {
        Ok(doc) => doc,
        Err(err) => {
            warn!(
                path = %vdf_path.display(),
                error = %err,
                "failed to parse libraryfolders.vdf; falling back to primary steamapps"
            );
            return vec![default_drive(&install.root)];
        }
    };

    let drives = extract_drives_from_vdf(&doc);
    if drives.is_empty() {
        vec![default_drive(&install.root)]
    } else {
        drives
    }
}

fn default_drive(root: &Path) -> LibraryDrive {
    LibraryDrive {
        path: root.to_path_buf(),
        label: String::new(),
        app_ids: Vec::new(),
        total_bytes: 0,
    }
}

fn extract_drives_from_vdf(doc: &VdfDocument) -> Vec<LibraryDrive> {
    let Some(folders) = doc.get("libraryfolders").and_then(VdfValue::as_object) else {
        return Vec::new();
    };

    let mut seen_paths = HashSet::new();
    let mut drives = Vec::new();

    for (_, value) in folders {
        let Some(path_str) = value.get_str("path") else {
            continue;
        };
        if path_str.is_empty() {
            continue;
        }

        let path = PathBuf::from(path_str);
        if !seen_paths.insert(path.clone()) {
            continue;
        }

        let label = value.get_str("label").unwrap_or("").to_string();
        drives.push(LibraryDrive {
            path,
            label,
            app_ids: Vec::new(),
            total_bytes: 0,
        });
    }

    drives
}

fn scan_drive_manifests(
    steamapps_dir: &Path,
    drive: &mut LibraryDrive,
    games: &mut Vec<LocalGame>,
) {
    let entries = match fs::read_dir(steamapps_dir) {
        Ok(entries) => entries,
        Err(err) => {
            debug!(
                path = %steamapps_dir.display(),
                error = %err,
                "failed to read steamapps directory"
            );
            return;
        }
    };

    for entry_result in entries {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(err) => {
                warn!(
                    path = %steamapps_dir.display(),
                    error = %err,
                    "failed to read directory entry"
                );
                continue;
            }
        };

        let file_name = entry.file_name();
        let Some(name_str) = file_name.to_str() else {
            continue;
        };
        if !name_str.starts_with("appmanifest_") || !name_str.ends_with(".acf") {
            continue;
        }

        let manifest_path = entry.path();
        if let Some(game) = parse_app_manifest(&manifest_path, steamapps_dir, &drive.path) {
            drive.app_ids.push(game.app_id);
            drive.total_bytes = drive.total_bytes.saturating_add(game.size_on_disk);
            games.push(game);
        }
    }
}

fn parse_app_manifest(
    manifest_path: &Path,
    steamapps_dir: &Path,
    library_folder: &Path,
) -> Option<LocalGame> {
    let content = match fs::read_to_string(manifest_path) {
        Ok(content) => content,
        Err(err) => {
            warn!(
                path = %manifest_path.display(),
                error = %err,
                "failed to read appmanifest"
            );
            return None;
        }
    };

    let doc = match parse_vdf(&content) {
        Ok(doc) => doc,
        Err(err) => {
            warn!(
                path = %manifest_path.display(),
                error = %err,
                "failed to parse appmanifest"
            );
            return None;
        }
    };

    let app_state = doc.get("AppState")?;
    let app_id: u32 = app_state.get_str("appid")?.parse().ok()?;
    let name = app_state.get_str("name").unwrap_or("").to_string();
    let install_dir_name = app_state.get_str("installdir").unwrap_or("");
    let install_dir = steamapps_dir.join("common").join(install_dir_name);
    let size_on_disk: u64 = app_state
        .get_str("SizeOnDisk")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let last_updated: u64 = app_state
        .get_str("LastUpdated")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let state_flags: u32 = app_state
        .get_str("StateFlags")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    Some(LocalGame {
        app_id,
        name,
        install_dir,
        library_folder: library_folder.to_path_buf(),
        size_on_disk,
        last_updated,
        state_flags,
        compat_tool: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_manifest(
        steamapps_dir: &Path,
        app_id: u32,
        name: &str,
        installdir: &str,
        size_on_disk: u64,
        last_updated: u64,
        state_flags: u32,
    ) {
        let content = format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{app_id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"installdir\"\t\t\"{installdir}\"\n\t\"SizeOnDisk\"\t\t\"{size_on_disk}\"\n\t\"LastUpdated\"\t\t\"{last_updated}\"\n\t\"StateFlags\"\t\t\"{state_flags}\"\n}}\n"
        );
        let path = steamapps_dir.join(format!("appmanifest_{app_id}.acf"));
        fs::write(path, content).expect("write appmanifest");
    }

    #[test]
    fn scans_two_drives_and_ten_sanitized_manifests() {
        let temp = tempdir().expect("create tempdir");
        let drive0 = temp.path().join("drive0");
        let drive1 = temp.path().join("drive1");

        let steamapps0 = drive0.join("steamapps");
        let steamapps1 = drive1.join("steamapps");
        fs::create_dir_all(steamapps0.join("common").join("Proton - Experimental"))
            .expect("create drive0 common");
        fs::create_dir_all(steamapps1.join("common")).expect("create drive1 common");

        let libraryfolders = format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t\t\"label\"\t\t\"Primary\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t\t\"label\"\t\t\"Secondary\"\n\t}}\n}}\n",
            drive0.display(),
            drive1.display()
        );
        fs::write(steamapps0.join("libraryfolders.vdf"), libraryfolders)
            .expect("write libraryfolders.vdf");

        for i in 1..=5 {
            let app_id = 1000 + i;
            write_manifest(
                &steamapps0,
                app_id,
                &format!("Sanitized Game {i}"),
                &format!("SanitizedGame{i}"),
                u64::from(i) * 1_000_000,
                1_700_000_000 + u64::from(i),
                4,
            );
        }

        for i in 6..=10 {
            let app_id = 1000 + i;
            write_manifest(
                &steamapps1,
                app_id,
                &format!("Sanitized Game {i}"),
                &format!("SanitizedGame{i}"),
                u64::from(i) * 1_000_000,
                1_700_000_000 + u64::from(i),
                4,
            );
        }

        let install = SteamInstall {
            root: drive0.clone(),
            steamapps: steamapps0.clone(),
            config_dir: drive0.join("config"),
            is_fresh_start: false,
        };

        let index = LocalLibraryIndex::scan(&install);

        assert_eq!(index.drives.len(), 2);
        assert_eq!(index.drives[0].label, "Primary");
        assert_eq!(index.drives[0].app_ids, vec![1001, 1002, 1003, 1004, 1005]);
        assert_eq!(index.drives[0].total_bytes, 15_000_000);

        assert_eq!(index.drives[1].label, "Secondary");
        assert_eq!(index.drives[1].app_ids, vec![1006, 1007, 1008, 1009, 1010]);
        assert_eq!(index.drives[1].total_bytes, 40_000_000);

        assert_eq!(index.games.len(), 10);
        assert_eq!(index.games[0].app_id, 1001);
        assert_eq!(index.games[0].name, "Sanitized Game 1");
        assert_eq!(
            index.games[0].install_dir,
            steamapps0.join("common").join("SanitizedGame1")
        );
        assert_eq!(index.games[9].app_id, 1010);
        assert_eq!(index.games[9].library_folder, drive1);

        assert_eq!(index.compat_tools.len(), 1);
        assert_eq!(index.compat_tools[0].name, "Proton - Experimental");
    }
}
