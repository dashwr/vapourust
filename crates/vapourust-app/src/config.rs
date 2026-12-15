//! Isolated configuration and cache path management for vapourust.

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use vapourust_ui::theme::ThemeId;

/// Active presentation mode for the client shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppMode {
    /// Standard desktop window layout.
    #[default]
    Desktop,
    /// Gamepad-first fullscreen deck layout.
    Deck,
}

/// Persistent user configuration stored in `config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Global UI scale factor.
    pub ui_scale: f32,
    /// Active shell mode (`Desktop` or `Deck`).
    pub mode: AppMode,
    /// Optional override for the local Steam installation path.
    pub steam_path: Option<PathBuf>,
    /// Whether to skip local Steam discovery and start from a fresh session.
    pub fresh_start: bool,
    /// Selected UI theme identifier.
    pub theme_id: ThemeId,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            mode: AppMode::Desktop,
            steam_path: None,
            fresh_start: false,
            theme_id: ThemeId::CosmicDark,
        }
    }
}

/// Isolated filesystem locations for vapourust configuration and cache data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// Directory containing configuration files (`~/.config/vapourust`).
    pub config_dir: PathBuf,
    /// Directory containing cached metadata and assets (`~/.cache/vapourust`).
    pub cache_dir: PathBuf,
    /// Path to the main configuration file (`config.toml`).
    pub config_file: PathBuf,
}

impl AppPaths {
    /// Resolves configuration and cache paths using `ProjectDirs`, falling back to
    /// `~/.config/vapourust` and `~/.cache/vapourust`.
    pub fn resolve() -> Self {
        if let Some(proj_dirs) = directories::ProjectDirs::from("org", "vapourust", "vapourust") {
            let config_dir = proj_dirs.config_dir().to_path_buf();
            let cache_dir = proj_dirs.cache_dir().to_path_buf();
            let config_file = config_dir.join("config.toml");
            return Self {
                config_dir,
                cache_dir,
                config_file,
            };
        }

        let home = directories::BaseDirs::new()
            .map(|base| base.home_dir().to_path_buf())
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));

        let config_dir = home.join(".config").join("vapourust");
        let cache_dir = home.join(".cache").join("vapourust");
        let config_file = config_dir.join("config.toml");

        Self {
            config_dir,
            cache_dir,
            config_file,
        }
    }

    /// Creates isolated configuration and cache paths rooted under `base` for testing.
    #[allow(dead_code)]
    pub fn from_base(base: &Path) -> Self {
        let config_dir = base.join("config");
        let cache_dir = base.join("cache");
        let config_file = config_dir.join("config.toml");

        Self {
            config_dir,
            cache_dir,
            config_file,
        }
    }
}

impl AppConfig {
    /// Loads configuration from `paths.config_file`, falling back to [`AppConfig::default`]
    /// when the file is missing or cannot be parsed.
    pub fn load_or_default(paths: &AppPaths) -> Self {
        let contents = match std::fs::read_to_string(&paths.config_file) {
            Ok(contents) => contents,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                tracing::debug!(
                    path = %paths.config_file.display(),
                    "config file not found, using defaults"
                );
                return Self::default();
            }
            Err(err) => {
                tracing::warn!(
                    path = %paths.config_file.display(),
                    error = %err,
                    "failed to read config file, using defaults"
                );
                return Self::default();
            }
        };

        match toml::from_str(&contents) {
            Ok(config) => config,
            Err(err) => {
                tracing::warn!(
                    path = %paths.config_file.display(),
                    error = %err,
                    "failed to parse config TOML, using defaults"
                );
                Self::default()
            }
        }
    }

    /// Writes configuration atomically by creating a temporary file inside `paths.config_dir`,
    /// flushing it to disk, and renaming it over `paths.config_file`.
    #[allow(dead_code)]
    pub fn save_atomic(&self, paths: &AppPaths) -> std::io::Result<()> {
        std::fs::create_dir_all(&paths.config_dir)?;

        let serialized = toml::to_string_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;

        let mut temp = tempfile::NamedTempFile::new_in(&paths.config_dir)?;
        temp.write_all(serialized.as_bytes())?;
        temp.flush()?;
        temp.as_file().sync_all()?;

        let temp_path = temp.into_temp_path();
        std::fs::rename(&temp_path, &paths.config_file)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_expected_values() {
        let config = AppConfig::default();
        assert_eq!(config.theme_id, ThemeId::CosmicDark);
        assert!((config.ui_scale - 1.0).abs() < f32::EPSILON);
        assert_eq!(config.mode, AppMode::Desktop);
        assert_eq!(config.steam_path, None);
        assert!(!config.fresh_start);
    }

    #[test]
    fn paths_from_base_builds_isolated_layout() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        assert_eq!(paths.config_dir, dir.path().join("config"));
        assert_eq!(paths.cache_dir, dir.path().join("cache"));
        assert_eq!(
            paths.config_file,
            dir.path().join("config").join("config.toml")
        );
    }

    #[test]
    fn save_atomic_and_load_roundtrip() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        let config = AppConfig {
            theme_id: ThemeId::Qt6Breeze,
            ui_scale: 1.25,
            mode: AppMode::Deck,
            steam_path: Some(dir.path().join("steam-fixture")),
            fresh_start: true,
        };

        config.save_atomic(&paths).expect("save config atomically");
        assert!(paths.config_file.exists());

        let entries: Vec<_> = std::fs::read_dir(&paths.config_dir)
            .expect("read config dir")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect entries");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].file_name(), "config.toml");

        let loaded = AppConfig::load_or_default(&paths);
        assert_eq!(loaded, config);
    }

    #[test]
    fn save_atomic_overwrites_existing_config() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        let initial = AppConfig::default();
        initial.save_atomic(&paths).expect("save initial config");

        let updated = AppConfig {
            theme_id: ThemeId::SteamClassic,
            ui_scale: 1.5,
            mode: AppMode::Deck,
            steam_path: None,
            fresh_start: true,
        };
        updated.save_atomic(&paths).expect("save updated config");

        let loaded = AppConfig::load_or_default(&paths);
        assert_eq!(loaded, updated);
    }

    #[test]
    fn load_or_default_returns_default_when_missing() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        let loaded = AppConfig::load_or_default(&paths);
        assert_eq!(loaded, AppConfig::default());
    }

    #[test]
    fn load_or_default_returns_default_when_corrupt() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        std::fs::create_dir_all(&paths.config_dir).expect("create config dir");
        std::fs::write(&paths.config_file, "mode = [invalid = toml").expect("write corrupt file");

        let loaded = AppConfig::load_or_default(&paths);
        assert_eq!(loaded, AppConfig::default());
    }

    #[test]
    fn load_or_default_fills_missing_fields_from_default() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        std::fs::create_dir_all(&paths.config_dir).expect("create config dir");
        std::fs::write(&paths.config_file, "mode = \"Deck\"\n").expect("write partial config");

        let loaded = AppConfig::load_or_default(&paths);
        assert_eq!(loaded.mode, AppMode::Deck);
        assert_eq!(loaded.theme_id, ThemeId::CosmicDark);
        assert!((loaded.ui_scale - 1.0).abs() < f32::EPSILON);
        assert_eq!(loaded.steam_path, None);
        assert!(!loaded.fresh_start);
    }

    #[test]
    fn save_atomic_and_load_roundtrip_custom_theme() {
        let dir = tempfile::tempdir().expect("create temp dir");
        let paths = AppPaths::from_base(dir.path());

        let config = AppConfig {
            theme_id: ThemeId::Custom("nord-slate".to_string()),
            ui_scale: 1.1,
            mode: AppMode::Desktop,
            steam_path: None,
            fresh_start: false,
        };

        config
            .save_atomic(&paths)
            .expect("save custom theme config");
        let loaded = AppConfig::load_or_default(&paths);
        assert_eq!(loaded, config);
    }
}
