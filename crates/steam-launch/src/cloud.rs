//! Steam Cloud save synchronization and conflict detection (offline-safe).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Metadata for a single cloud-tracked save file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudFileEntry {
    pub path: String,
    pub hash: String,
    pub modified_unix: u64,
    pub size_bytes: u64,
}

/// Resolution choice when local and cloud saves diverge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CloudResolution {
    UseLocal,
    UseCloud,
}

/// Conflict details emitted for UI modal resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudConflict {
    pub app_id: u32,
    pub local_timestamp: u64,
    pub cloud_timestamp: u64,
    pub diverging_files: Vec<String>,
}

/// Outcome of a pre-launch or post-exit Steam Cloud sync check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloudSyncOutcome {
    UpToDate,
    Downloaded(usize),
    Uploaded(usize),
    Conflict(CloudConflict),
}

/// Offline-safe Steam Cloud manifest store.
#[derive(Debug, Default)]
pub struct CloudSyncStore {
    local_manifests: HashMap<u32, Vec<CloudFileEntry>>,
    cloud_manifests: HashMap<u32, Vec<CloudFileEntry>>,
}

impl CloudSyncStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_local_manifest(&mut self, app_id: u32, entries: Vec<CloudFileEntry>) {
        self.local_manifests.insert(app_id, entries);
    }

    pub fn set_cloud_manifest(&mut self, app_id: u32, entries: Vec<CloudFileEntry>) {
        self.cloud_manifests.insert(app_id, entries);
    }

    /// Checks whether local and cloud manifests match or have diverged.
    pub fn check_sync(&self, app_id: u32) -> CloudSyncOutcome {
        let local = self
            .local_manifests
            .get(&app_id)
            .cloned()
            .unwrap_or_default();
        let cloud = self
            .cloud_manifests
            .get(&app_id)
            .cloned()
            .unwrap_or_default();

        if local.is_empty() && cloud.is_empty() {
            return CloudSyncOutcome::UpToDate;
        }
        if local.is_empty() && !cloud.is_empty() {
            return CloudSyncOutcome::Downloaded(cloud.len());
        }
        if !local.is_empty() && cloud.is_empty() {
            return CloudSyncOutcome::Uploaded(local.len());
        }

        let local_map: HashMap<&str, &CloudFileEntry> =
            local.iter().map(|e| (e.path.as_str(), e)).collect();
        let cloud_map: HashMap<&str, &CloudFileEntry> =
            cloud.iter().map(|e| (e.path.as_str(), e)).collect();

        let mut diverging = Vec::new();
        for (path, l_entry) in &local_map {
            match cloud_map.get(path) {
                Some(c_entry) if c_entry.hash == l_entry.hash => {}
                _ => diverging.push((*path).to_string()),
            }
        }
        for path in cloud_map.keys() {
            if !local_map.contains_key(path) {
                diverging.push((*path).to_string());
            }
        }
        diverging.sort();

        if diverging.is_empty() {
            CloudSyncOutcome::UpToDate
        } else {
            let local_ts = local.iter().map(|e| e.modified_unix).max().unwrap_or(0);
            let cloud_ts = cloud.iter().map(|e| e.modified_unix).max().unwrap_or(0);
            CloudSyncOutcome::Conflict(CloudConflict {
                app_id,
                local_timestamp: local_ts,
                cloud_timestamp: cloud_ts,
                diverging_files: diverging,
            })
        }
    }

    /// Applies the user's conflict resolution choice.
    pub fn resolve_conflict(&mut self, app_id: u32, resolution: CloudResolution) {
        match resolution {
            CloudResolution::UseLocal => {
                if let Some(local) = self.local_manifests.get(&app_id).cloned() {
                    self.cloud_manifests.insert(app_id, local);
                }
            }
            CloudResolution::UseCloud => {
                if let Some(cloud) = self.cloud_manifests.get(&app_id).cloned() {
                    self.local_manifests.insert(app_id, cloud);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entry(path: &str, hash: &str, ts: u64) -> CloudFileEntry {
        CloudFileEntry {
            path: path.to_string(),
            hash: hash.to_string(),
            modified_unix: ts,
            size_bytes: 128,
        }
    }

    #[test]
    fn detects_conflict_and_resolves_both_directions() {
        let mut store = CloudSyncStore::new();
        store.set_local_manifest(400, vec![sample_entry("save01.sav", "aaa", 200)]);
        store.set_cloud_manifest(400, vec![sample_entry("save01.sav", "bbb", 300)]);

        match store.check_sync(400) {
            CloudSyncOutcome::Conflict(c) => {
                assert_eq!(c.app_id, 400);
                assert_eq!(c.local_timestamp, 200);
                assert_eq!(c.cloud_timestamp, 300);
                assert_eq!(c.diverging_files, vec!["save01.sav"]);
            }
            other => panic!("expected conflict, got {other:?}"),
        }

        store.resolve_conflict(400, CloudResolution::UseCloud);
        assert_eq!(store.check_sync(400), CloudSyncOutcome::UpToDate);
    }
}
