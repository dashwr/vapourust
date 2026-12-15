//! Discovery of official Proton, Steam Linux Runtime, and custom compatibility tools.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Classification of a discovered Steam compatibility tool or runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompatToolKind {
    /// Official Valve Proton installation under `steamapps/common/Proton*`.
    OfficialProton,
    /// Steam Linux Runtime container under `steamapps/common/SteamLinuxRuntime*`.
    SteamLinuxRuntime,
    /// Custom compatibility tool under `compatibilitytools.d/*`.
    CustomProton,
}

/// Discovered Proton or Steam Linux Runtime compatibility tool installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatTool {
    /// Internal identifier or directory name of the tool.
    pub name: String,
    /// Human-readable display name for UI presentation.
    pub display_name: String,
    /// Root directory of the compatibility tool installation.
    pub path: PathBuf,
    /// Classification of the compatibility tool.
    pub kind: CompatToolKind,
}

/// Scans a Steam root directory for official Proton versions, Steam Linux Runtime
/// containers, and custom compatibility tools in `compatibilitytools.d/`.
pub fn scan_compat_tools(steam_root: &Path) -> Vec<CompatTool> {
    let mut tools = Vec::new();

    let common_dir = steam_root.join("steamapps").join("common");
    scan_dir(
        &common_dir,
        |dir_name, path| {
            let kind = if dir_name.starts_with("Proton") {
                CompatToolKind::OfficialProton
            } else if dir_name.starts_with("SteamLinuxRuntime") {
                CompatToolKind::SteamLinuxRuntime
            } else {
                return None;
            };

            Some(build_compat_tool(dir_name, path, kind))
        },
        &mut tools,
    );

    let custom_dir = steam_root.join("compatibilitytools.d");
    scan_dir(
        &custom_dir,
        |dir_name, path| {
            Some(build_compat_tool(
                dir_name,
                path,
                CompatToolKind::CustomProton,
            ))
        },
        &mut tools,
    );

    tools.sort_by(|a, b| {
        kind_sort_order(a.kind)
            .cmp(&kind_sort_order(b.kind))
            .then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
            .then_with(|| a.name.cmp(&b.name))
    });

    tools
}

fn scan_dir<F>(dir: &Path, mut classify: F, out: &mut Vec<CompatTool>)
where
    F: FnMut(String, PathBuf) -> Option<CompatTool>,
{
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!(path = %dir.display(), "compatibility directory not found");
            return;
        }
        Err(err) => {
            tracing::warn!(
                path = %dir.display(),
                error = %err,
                "failed to read compatibility directory"
            );
            return;
        }
    };

    for entry_result in entries {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(err) => {
                tracing::warn!(
                    path = %dir.display(),
                    error = %err,
                    "failed to read directory entry"
                );
                continue;
            }
        };

        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let dir_name = entry.file_name().to_string_lossy().into_owned();
        if dir_name.starts_with('.') {
            continue;
        }

        if let Some(tool) = classify(dir_name, path) {
            out.push(tool);
        }
    }
}

fn build_compat_tool(dir_name: String, path: PathBuf, kind: CompatToolKind) -> CompatTool {
    let display_name = read_vdf_display_name(&path).unwrap_or_else(|| dir_name.clone());
    CompatTool {
        name: dir_name,
        display_name,
        path,
        kind,
    }
}

fn kind_sort_order(kind: CompatToolKind) -> u8 {
    match kind {
        CompatToolKind::OfficialProton => 0,
        CompatToolKind::CustomProton => 1,
        CompatToolKind::SteamLinuxRuntime => 2,
    }
}

fn read_vdf_display_name(tool_dir: &Path) -> Option<String> {
    let vdf_path = tool_dir.join("compatibilitytool.vdf");
    let contents = fs::read_to_string(vdf_path).ok()?;
    extract_vdf_display_name(&contents)
}

fn extract_vdf_display_name(contents: &str) -> Option<String> {
    let mut chars = contents.chars().peekable();
    let mut pending_key: Option<String> = None;

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                let mut token = String::new();
                while let Some(c) = chars.next() {
                    if c == '"' {
                        break;
                    }
                    if c == '\\' {
                        if let Some(escaped) = chars.next() {
                            token.push(escaped);
                        }
                    } else {
                        token.push(c);
                    }
                }

                if let Some(key) = pending_key.take() {
                    if key.eq_ignore_ascii_case("display_name") {
                        let trimmed = token.trim();
                        if !trimmed.is_empty() {
                            return Some(trimmed.to_owned());
                        }
                    }
                } else {
                    pending_key = Some(token);
                }
            }
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '{' | '}' => {
                pending_key = None;
            }
            _ => {}
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_official_proton_runtime_and_custom_tools() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let root = dir.path();

        let common = root.join("steamapps").join("common");
        fs::create_dir_all(common.join("Proton 9.0")).expect("create Proton 9.0");
        fs::create_dir_all(common.join("Proton - Experimental"))
            .expect("create Proton Experimental");
        fs::create_dir_all(common.join("SteamLinuxRuntime_sniper"))
            .expect("create SteamLinuxRuntime_sniper");
        fs::create_dir_all(common.join("Counter-Strike 2")).expect("create unrelated game dir");
        fs::write(common.join("not_a_dir.txt"), "ignored").expect("create regular file");

        let custom = root.join("compatibilitytools.d");
        fs::create_dir_all(custom.join("GE-Proton10-1")).expect("create GE-Proton10-1");

        let cachyos_dir = custom.join("proton-cachyos-11.0-20261015-slr");
        fs::create_dir_all(&cachyos_dir).expect("create proton-cachyos");
        fs::write(
            cachyos_dir.join("compatibilitytool.vdf"),
            r#"
            "compatibilitytools"
            {
              "compat_tools"
              {
                "proton-cachyos"
                {
                  "install_path" "."
                  "display_name" "Proton CachyOS 11.0"
                }
              }
            }
            "#,
        )
        .expect("write compatibilitytool.vdf");

        fs::create_dir_all(custom.join(".hidden")).expect("create hidden dir");
        fs::write(custom.join("archive.tar.gz"), "ignored").expect("create custom archive file");

        let tools = scan_compat_tools(root);

        assert_eq!(
            tools,
            vec![
                CompatTool {
                    name: "Proton - Experimental".to_owned(),
                    display_name: "Proton - Experimental".to_owned(),
                    path: common.join("Proton - Experimental"),
                    kind: CompatToolKind::OfficialProton,
                },
                CompatTool {
                    name: "Proton 9.0".to_owned(),
                    display_name: "Proton 9.0".to_owned(),
                    path: common.join("Proton 9.0"),
                    kind: CompatToolKind::OfficialProton,
                },
                CompatTool {
                    name: "GE-Proton10-1".to_owned(),
                    display_name: "GE-Proton10-1".to_owned(),
                    path: custom.join("GE-Proton10-1"),
                    kind: CompatToolKind::CustomProton,
                },
                CompatTool {
                    name: "proton-cachyos-11.0-20261015-slr".to_owned(),
                    display_name: "Proton CachyOS 11.0".to_owned(),
                    path: cachyos_dir,
                    kind: CompatToolKind::CustomProton,
                },
                CompatTool {
                    name: "SteamLinuxRuntime_sniper".to_owned(),
                    display_name: "SteamLinuxRuntime_sniper".to_owned(),
                    path: common.join("SteamLinuxRuntime_sniper"),
                    kind: CompatToolKind::SteamLinuxRuntime,
                },
            ]
        );
    }

    #[test]
    fn returns_empty_when_steam_root_missing() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let missing = dir.path().join("nonexistent-steam");

        let tools = scan_compat_tools(&missing);
        assert!(tools.is_empty());
    }

    #[test]
    fn scans_partial_installation_without_custom_dir() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let root = dir.path();
        let proton_dir = root.join("steamapps").join("common").join("Proton 8.0");
        fs::create_dir_all(&proton_dir).expect("create Proton 8.0");

        let tools = scan_compat_tools(root);
        assert_eq!(
            tools,
            vec![CompatTool {
                name: "Proton 8.0".to_owned(),
                display_name: "Proton 8.0".to_owned(),
                path: proton_dir,
                kind: CompatToolKind::OfficialProton,
            }]
        );
    }

    #[test]
    fn ignores_vdf_comments_and_non_display_name_values() {
        let vdf = r#"
        // "display_name" "Commented Out"
        "compatibilitytools"
        {
          "compat_tools"
          {
            "custom_tool"
            {
              "alias" "display_name"
              "display_name" "Custom \"Display\" Name"
            }
          }
        }
        "#;

        assert_eq!(
            extract_vdf_display_name(vdf),
            Some("Custom \"Display\" Name".to_owned())
        );
    }
}
