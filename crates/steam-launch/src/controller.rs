//! Linux gamepad detection and Steam Input per-game override configuration.

use std::path::PathBuf;

/// Detected Linux gamepad device metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamepadInfo {
    pub name: String,
    pub device_path: PathBuf,
}

/// Per-game Steam Input override setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SteamInputOverride {
    #[default]
    UseDefault,
    Enable,
    Disable,
}

/// Scans `/sys/class/input/js*` for connected gamepads without opening exclusive device locks.
pub fn scan_linux_gamepads() -> Vec<GamepadInfo> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/input") else {
        return out;
    };
    for entry in entries.flatten() {
        let fname = entry.file_name().to_string_lossy().to_string();
        if !fname.starts_with("js") {
            continue;
        }
        let name_path = entry.path().join("device/name");
        let name = std::fs::read_to_string(&name_path)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("Gamepad ({fname})"));
        out.push(GamepadInfo {
            name,
            device_path: PathBuf::from(format!("/dev/input/{fname}")),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_gamepads_does_not_panic() {
        let _ = scan_linux_gamepads();
    }
}
