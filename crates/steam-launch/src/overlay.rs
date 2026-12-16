//! Steam Overlay and FPS counter environment configuration.

use std::path::{Path, PathBuf};

/// Corner anchor for the in-game FPS counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayCorner {
    #[default]
    Off,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl OverlayCorner {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::TopLeft,
            2 => Self::TopRight,
            3 => Self::BottomLeft,
            4 => Self::BottomRight,
            _ => Self::Off,
        }
    }

    pub fn mango_position(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::TopLeft => Some("top-left"),
            Self::TopRight => Some("top-right"),
            Self::BottomLeft => Some("bottom-left"),
            Self::BottomRight => Some("bottom-right"),
        }
    }
}

/// Configuration for the in-game overlay and FPS HUD.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OverlayConfig {
    pub enabled: bool,
    pub fps_corner: OverlayCorner,
    pub steam_root: Option<PathBuf>,
}

/// Finds `gameoverlayrenderer.so` under `steam_root` if installed.
pub fn find_gameoverlay_renderer(steam_root: &Path) -> Option<PathBuf> {
    let candidates = [
        steam_root.join("ubuntu12_64/gameoverlayrenderer.so"),
        steam_root.join("ubuntu12_32/gameoverlayrenderer.so"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// Builds environment variables for Steam Overlay & FPS counter hooks.
pub fn build_overlay_env(cfg: &OverlayConfig) -> Vec<(String, String)> {
    let mut vars = Vec::new();
    if cfg.enabled {
        if let Some(root) = &cfg.steam_root {
            if let Some(so) = find_gameoverlay_renderer(root) {
                vars.push(("LD_PRELOAD".to_string(), so.to_string_lossy().to_string()));
            }
        }
        vars.push(("STEAM_OVERLAY_ENABLED".to_string(), "1".to_string()));
    }
    if let Some(pos) = cfg.fps_corner.mango_position() {
        vars.push(("MANGOHUD".to_string(), "1".to_string()));
        vars.push(("MANGOHUD_CONFIG".to_string(), format!("position={pos},fps")));
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_env_respects_corner_and_renderer() {
        let dir = tempfile::tempdir().unwrap();
        let so_dir = dir.path().join("ubuntu12_64");
        std::fs::create_dir_all(&so_dir).unwrap();
        std::fs::write(so_dir.join("gameoverlayrenderer.so"), b"elf").unwrap();

        let cfg = OverlayConfig {
            enabled: true,
            fps_corner: OverlayCorner::from_index(2),
            steam_root: Some(dir.path().to_path_buf()),
        };
        let env = build_overlay_env(&cfg);
        assert!(env.iter().any(|(k, _)| k == "LD_PRELOAD"));
        assert!(env
            .iter()
            .any(|(k, v)| k == "MANGOHUD_CONFIG" && v.contains("top-right")));
    }
}
