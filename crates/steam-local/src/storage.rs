//! Steam library storage management: disk usage breakdown, adding drives,
//! moving games between drives with progress, and verifying local file integrity.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::vdf::{parse_vdf, VdfValue};

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("VDF error: {0}")]
    Vdf(#[from] crate::vdf::VdfError),
    #[error("game {0} manifest not found in source drive")]
    ManifestNotFound(u32),
    #[error("game {0} installdir missing from manifest")]
    MissingInstallDir(u32),
    #[error("target drive already contains app {0}")]
    AlreadyExistsOnTarget(u32),
}

/// Disk usage breakdown for a Steam library drive.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StorageBreakdown {
    pub games_bytes: u64,
    pub dlc_bytes: u64,
    pub workshop_bytes: u64,
    pub shaders_bytes: u64,
    pub other_bytes: u64,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

impl StorageBreakdown {
    pub fn used_bytes(&self) -> u64 {
        self.games_bytes
            + self.dlc_bytes
            + self.workshop_bytes
            + self.shaders_bytes
            + self.other_bytes
    }
}

/// Progress update emitted while moving a game between library drives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveProgress {
    pub copied_bytes: u64,
    pub total_bytes: u64,
    pub current_file: String,
}

/// Result of verifying local game files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrityReport {
    pub app_id: u32,
    pub manifest_ok: bool,
    pub install_dir_ok: bool,
    pub files_checked: usize,
    pub empty_files: usize,
    pub total_bytes: u64,
}

impl IntegrityReport {
    pub fn is_valid(&self) -> bool {
        self.manifest_ok && self.install_dir_ok && self.files_checked > 0
    }
}

/// Computes disk usage breakdown for a Steam library root (`steamapps` parent).
pub fn compute_storage_breakdown(library_root: &Path) -> StorageBreakdown {
    let steamapps = if library_root.ends_with("steamapps") {
        library_root.to_path_buf()
    } else {
        library_root.join("steamapps")
    };

    let games_bytes = dir_size(&steamapps.join("common"));
    let workshop_bytes = dir_size(&steamapps.join("workshop"));
    let shaders_bytes = dir_size(&steamapps.join("shadercache"));
    let downloading_bytes = dir_size(&steamapps.join("downloading"));
    let temp_bytes = dir_size(&steamapps.join("temp"));
    let other_bytes = downloading_bytes + temp_bytes;

    let (total_bytes, free_bytes) = fs_space_bytes(library_root);

    StorageBreakdown {
        games_bytes,
        dlc_bytes: 0,
        workshop_bytes,
        shaders_bytes,
        other_bytes,
        free_bytes,
        total_bytes,
    }
}

/// Adds a new library folder to `libraryfolders.vdf` atomically (creating a `.bak` backup).
pub fn add_library_drive(
    libraryfolders_vdf: &Path,
    new_drive_path: &Path,
    label: Option<&str>,
) -> Result<(), StorageError> {
    let new_path_str = new_drive_path.to_string_lossy().to_string();
    let existing = if libraryfolders_vdf.exists() {
        fs::read_to_string(libraryfolders_vdf)?
    } else {
        "\"libraryfolders\"\n{\n}\n".to_string()
    };

    // Check if already registered.
    if let Ok(doc) = parse_vdf(&existing) {
        if let Some((_, VdfValue::Object(root))) = doc
            .entries
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("libraryfolders"))
        {
            for (_k, val) in root {
                if let VdfValue::Object(entry) = val {
                    if let Some((_, VdfValue::String(p))) =
                        entry.iter().find(|(k, _)| k.eq_ignore_ascii_case("path"))
                    {
                        if Path::new(p) == new_drive_path {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }

    // Backup existing file.
    if libraryfolders_vdf.exists() {
        let backup = libraryfolders_vdf.with_extension("vdf.bak");
        let _ = fs::copy(libraryfolders_vdf, backup);
    }

    // Determine next numeric index.
    let next_idx = if let Ok(doc) = parse_vdf(&existing) {
        doc.entries
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("libraryfolders"))
            .and_then(|(_, v)| match v {
                VdfValue::Object(m) => Some(
                    m.iter()
                        .filter_map(|(k, _)| k.parse::<usize>().ok())
                        .max()
                        .map(|m| m + 1)
                        .unwrap_or(0),
                ),
                _ => None,
            })
            .unwrap_or(0)
    } else {
        0
    };

    let label_line = label
        .map(|l| format!("\t\t\"label\"\t\t\"{}\"\n", l.replace('"', "\\\"")))
        .unwrap_or_default();

    let new_block = format!(
        "\t\"{next_idx}\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n{label_line}\t\t\"apps\"\n\t\t{{\n\t\t}}\n\t}}\n",
        new_path_str.replace('"', "\\\"")
    );

    let updated = if let Some(pos) = existing.rfind('}') {
        let mut s = String::with_capacity(existing.len() + new_block.len() + 4);
        s.push_str(&existing[..pos]);
        s.push_str(&new_block);
        s.push_str(&existing[pos..]);
        s
    } else {
        format!("\"libraryfolders\"\n{{\n{new_block}}}\n")
    };

    if let Some(parent) = libraryfolders_vdf.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = libraryfolders_vdf.with_extension("vdf.tmp");
    {
        let mut f = File::create(&tmp)?;
        f.write_all(updated.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, libraryfolders_vdf)?;
    Ok(())
}

/// Moves a game (`appmanifest_<appid>.acf` and `common/<installdir>`) from `src_drive` to `dst_drive`.
pub fn move_game_between_drives<F>(
    app_id: u32,
    src_drive: &Path,
    dst_drive: &Path,
    mut on_progress: F,
) -> Result<(), StorageError>
where
    F: FnMut(MoveProgress),
{
    let src_steamapps = src_drive.join("steamapps");
    let dst_steamapps = dst_drive.join("steamapps");
    fs::create_dir_all(dst_steamapps.join("common"))?;

    let manifest_name = format!("appmanifest_{app_id}.acf");
    let src_manifest = src_steamapps.join(&manifest_name);
    let dst_manifest = dst_steamapps.join(&manifest_name);

    if !src_manifest.exists() {
        return Err(StorageError::ManifestNotFound(app_id));
    }
    if dst_manifest.exists() {
        return Err(StorageError::AlreadyExistsOnTarget(app_id));
    }

    let manifest_text = fs::read_to_string(&src_manifest)?;
    let install_dir_name =
        extract_install_dir(&manifest_text).ok_or(StorageError::MissingInstallDir(app_id))?;

    let src_game_dir = src_steamapps.join("common").join(&install_dir_name);
    let dst_game_dir = dst_steamapps.join("common").join(&install_dir_name);

    let total_bytes = dir_size(&src_game_dir) + fs::metadata(&src_manifest)?.len();
    let mut copied_bytes = 0u64;

    if src_game_dir.exists() {
        copy_dir_with_progress(
            &src_game_dir,
            &dst_game_dir,
            total_bytes,
            &mut copied_bytes,
            &mut on_progress,
        )?;
    }

    fs::copy(&src_manifest, &dst_manifest)?;
    copied_bytes += fs::metadata(&dst_manifest)?.len();
    on_progress(MoveProgress {
        copied_bytes,
        total_bytes,
        current_file: manifest_name,
    });

    // Remove source after successful copy.
    if src_game_dir.exists() {
        fs::remove_dir_all(&src_game_dir)?;
    }
    fs::remove_file(&src_manifest)?;
    Ok(())
}

/// Verifies local integrity of an installed game in `library_drive`.
pub fn verify_game_integrity(app_id: u32, library_drive: &Path) -> IntegrityReport {
    let steamapps = library_drive.join("steamapps");
    let manifest_path = steamapps.join(format!("appmanifest_{app_id}.acf"));
    let manifest_ok = manifest_path.is_file();

    let install_dir = if manifest_ok {
        fs::read_to_string(&manifest_path)
            .ok()
            .and_then(|t| extract_install_dir(&t))
            .map(|d| steamapps.join("common").join(d))
    } else {
        None
    };

    let mut files_checked = 0usize;
    let mut empty_files = 0usize;
    let mut total_bytes = 0u64;
    let mut install_dir_ok = false;

    if let Some(dir) = install_dir {
        if dir.is_dir() {
            install_dir_ok = true;
            walk_files(&dir, &mut files_checked, &mut empty_files, &mut total_bytes);
        }
    }

    IntegrityReport {
        app_id,
        manifest_ok,
        install_dir_ok,
        files_checked,
        empty_files,
        total_bytes,
    }
}

/// Ensures standard `steamapps` subdirectories exist and returns the count of valid `.acf` manifests.
pub fn repair_library_folder(library_drive: &Path) -> Result<usize, String> {
    let steamapps = library_drive.join("steamapps");
    for sub in ["common", "downloading", "temp", "shadercache", "compatdata"] {
        fs::create_dir_all(steamapps.join(sub))
            .map_err(|e| format!("failed to create steamapps/{sub}: {e}"))?;
    }
    let mut valid_manifests = 0usize;
    if let Ok(entries) = fs::read_dir(&steamapps) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("acf") {
                if let Ok(text) = fs::read_to_string(&path) {
                    if parse_vdf(&text).is_ok() {
                        valid_manifests += 1;
                    }
                }
            }
        }
    }
    Ok(valid_manifests)
}

/// Safely uninstalls an app from `library_drive`, removing its install directory and `.acf` manifest.
pub fn uninstall_game(app_id: u32, library_drive: &Path) -> Result<u64, String> {
    let steamapps = library_drive.join("steamapps");
    let manifest_path = steamapps.join(format!("appmanifest_{app_id}.acf"));
    let mut freed_bytes = 0u64;

    if manifest_path.is_file() {
        if let Ok(text) = fs::read_to_string(&manifest_path) {
            if let Some(dir_name) = extract_install_dir(&text) {
                let install_dir = steamapps.join("common").join(dir_name);
                if install_dir.is_dir() {
                    let mut files = 0;
                    let mut empty = 0;
                    walk_files(&install_dir, &mut files, &mut empty, &mut freed_bytes);
                    fs::remove_dir_all(&install_dir)
                        .map_err(|e| format!("failed to remove install dir: {e}"))?;
                }
            }
        }
        fs::remove_file(&manifest_path).map_err(|e| format!("failed to remove manifest: {e}"))?;
    }

    let compat_dir = steamapps.join("compatdata").join(app_id.to_string());
    if compat_dir.is_dir() {
        let _ = fs::remove_dir_all(&compat_dir);
    }

    Ok(freed_bytes)
}

fn extract_install_dir(manifest: &str) -> Option<String> {
    let doc = parse_vdf(manifest).ok()?;
    let (_, app_state) = doc
        .entries
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("AppState"))?;
    if let VdfValue::Object(m) = app_state {
        if let Some((_, VdfValue::String(dir))) =
            m.iter().find(|(k, _)| k.eq_ignore_ascii_case("installdir"))
        {
            return Some(dir.clone());
        }
    }
    None
}

fn copy_dir_with_progress<F>(
    src: &Path,
    dst: &Path,
    total_bytes: u64,
    copied_bytes: &mut u64,
    on_progress: &mut F,
) -> io::Result<()>
where
    F: FnMut(MoveProgress),
{
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_with_progress(&src_path, &dst_path, total_bytes, copied_bytes, on_progress)?;
        } else if ty.is_file() {
            let mut reader = File::open(&src_path)?;
            let mut writer = File::create(&dst_path)?;
            let mut buf = [0u8; 65536];
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                writer.write_all(&buf[..n])?;
                *copied_bytes += n as u64;
                on_progress(MoveProgress {
                    copied_bytes: *copied_bytes,
                    total_bytes,
                    current_file: entry.file_name().to_string_lossy().to_string(),
                });
            }
        }
    }
    Ok(())
}

fn walk_files(dir: &Path, files: &mut usize, empty: &mut usize, bytes: &mut u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_files(&path, files, empty, bytes);
        } else if let Ok(meta) = entry.metadata() {
            *files += 1;
            let len = meta.len();
            if len == 0 {
                *empty += 1;
            }
            *bytes += len;
        }
    }
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total += dir_size(&p);
        } else if let Ok(meta) = entry.metadata() {
            total += meta.len();
        }
    }
    total
}

#[cfg(target_os = "linux")]
fn fs_space_bytes(path: &Path) -> (u64, u64) {
    // Fallback heuristic if statvfs isn't called directly without libc.
    let _ = path;
    (0, 0)
}

#[cfg(not(target_os = "linux"))]
fn fs_space_bytes(_path: &Path) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn breakdown_counts_categories() {
        let dir = TempDir::new().unwrap();
        let common = dir.path().join("steamapps/common/TestGame");
        let workshop = dir.path().join("steamapps/workshop/content");
        let shaders = dir.path().join("steamapps/shadercache/100");
        fs::create_dir_all(&common).unwrap();
        fs::create_dir_all(&workshop).unwrap();
        fs::create_dir_all(&shaders).unwrap();
        fs::write(common.join("game.bin"), vec![1u8; 1024]).unwrap();
        fs::write(workshop.join("mod.pak"), vec![2u8; 512]).unwrap();
        fs::write(shaders.join("cache.bin"), vec![3u8; 256]).unwrap();

        let bd = compute_storage_breakdown(dir.path());
        assert_eq!(bd.games_bytes, 1024);
        assert_eq!(bd.workshop_bytes, 512);
        assert_eq!(bd.shaders_bytes, 256);
        assert_eq!(bd.used_bytes(), 1024 + 512 + 256);
    }

    #[test]
    fn add_library_drive_updates_vdf_idempotently() {
        let dir = TempDir::new().unwrap();
        let vdf = dir.path().join("libraryfolders.vdf");
        let drive_a = dir.path().join("DriveA");
        let drive_b = dir.path().join("DriveB");

        add_library_drive(&vdf, &drive_a, Some("Primary")).unwrap();
        add_library_drive(&vdf, &drive_b, Some("NVMe")).unwrap();
        add_library_drive(&vdf, &drive_b, Some("NVMe")).unwrap();

        let text = fs::read_to_string(&vdf).unwrap();
        let doc = parse_vdf(&text).unwrap();
        let map = match doc
            .entries
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("libraryfolders"))
            .unwrap()
            .1
        {
            VdfValue::Object(ref m) => m,
            _ => panic!("expected object"),
        };
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn move_game_and_verify_integrity() {
        let src = TempDir::new().unwrap();
        let dst = TempDir::new().unwrap();

        let src_common = src.path().join("steamapps/common/Portal");
        fs::create_dir_all(&src_common).unwrap();
        fs::write(src_common.join("hl2.sh"), b"#!/bin/sh\necho hi\n").unwrap();
        fs::write(
            src.path().join("steamapps/appmanifest_400.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"400\"\n\t\"installdir\"\t\t\"Portal\"\n}\n",
        )
        .unwrap();

        let mut progress_events = Vec::new();
        move_game_between_drives(400, src.path(), dst.path(), |p| {
            progress_events.push(p);
        })
        .unwrap();

        assert!(!progress_events.is_empty());
        assert!(!src.path().join("steamapps/appmanifest_400.acf").exists());
        assert!(!src_common.exists());

        let report = verify_game_integrity(400, dst.path());
        assert!(report.is_valid());
        assert_eq!(report.files_checked, 1);
        assert_eq!(report.empty_files, 0);
    }

    #[test]
    fn repair_and_uninstall_game_work() {
        let dir = TempDir::new().unwrap();
        let common = dir.path().join("steamapps/common/TestGame");
        fs::create_dir_all(&common).unwrap();
        fs::write(common.join("data.pak"), vec![7u8; 2048]).unwrap();
        fs::write(
            dir.path().join("steamapps/appmanifest_999.acf"),
            "\"AppState\"\n{\n\t\"appid\"\t\t\"999\"\n\t\"installdir\"\t\t\"TestGame\"\n}\n",
        )
        .unwrap();

        let count = repair_library_folder(dir.path()).unwrap();
        assert_eq!(count, 1);
        assert!(dir.path().join("steamapps/shadercache").is_dir());

        let freed = uninstall_game(999, dir.path()).unwrap();
        assert_eq!(freed, 2048);
        assert!(!common.exists());
        assert!(!dir.path().join("steamapps/appmanifest_999.acf").exists());
    }
}
