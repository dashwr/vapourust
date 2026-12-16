//! Steam Remote Play configuration and runtime binary discovery.

use std::path::{Path, PathBuf};

/// Remote Play host/client streaming configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemotePlayConfig {
    pub enabled: bool,
    pub hardware_encoding: bool,
    pub bandwidth_limit_mbps: u32,
}

impl Default for RemotePlayConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            hardware_encoding: true,
            bandwidth_limit_mbps: 0,
        }
    }
}

/// Locates Steam's native `streaming_client` binary if present under `steam_root`.
pub fn detect_streaming_client(steam_root: &Path) -> Option<PathBuf> {
    for sub in [
        "ubuntu12_64/streaming_client",
        "ubuntu12_32/streaming_client",
    ] {
        let candidate = steam_root.join(sub);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_streaming_client_when_present() {
        let dir = tempfile::tempdir().unwrap();
        let bin_dir = dir.path().join("ubuntu12_64");
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::write(bin_dir.join("streaming_client"), b"elf").unwrap();
        assert!(detect_streaming_client(dir.path()).is_some());
    }
}
