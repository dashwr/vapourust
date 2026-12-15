//! Filesystem watcher for external Steam library manifest changes.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tracing::{debug, warn};

/// Type of external change detected in a watched `steamapps/` directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// An `appmanifest_<appid>.acf` file was created, modified, or removed.
    ManifestUpdated,
    /// A `libraryfolders.vdf` file was created, modified, or removed.
    LibraryFoldersUpdated,
}

/// Event emitted when a watched Steam library metadata file changes on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryChangeEvent {
    /// Path to the changed manifest or `libraryfolders.vdf` file.
    pub path: PathBuf,
    /// Classification of the detected file change.
    pub kind: ChangeKind,
}

/// Watches one or more `steamapps/` directories for external manifest changes.
pub struct SteamLibraryWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<LibraryChangeEvent>,
}

impl SteamLibraryWatcher {
    /// Starts watching each directory in `paths` non-recursively for changes to
    /// `appmanifest_*.acf` and `libraryfolders.vdf`.
    pub fn new(paths: &[PathBuf]) -> Result<Self, notify::Error> {
        let (tx, rx) = mpsc::channel();
        let mut watcher =
            notify::recommended_watcher(move |res: notify::Result<Event>| match res {
                Ok(event) => handle_notify_event(&event, &tx),
                Err(err) => warn!(error = %err, "steam library watcher error"),
            })?;

        for path in paths {
            watcher.watch(path, RecursiveMode::NonRecursive)?;
            debug!(path = %path.display(), "watching steamapps directory");
        }

        Ok(Self {
            _watcher: watcher,
            rx,
        })
    }

    /// Attempts to receive the next pending [`LibraryChangeEvent`] without blocking.
    pub fn try_recv(&self) -> Option<LibraryChangeEvent> {
        self.rx.try_recv().ok()
    }
}

fn handle_notify_event(event: &Event, tx: &mpsc::Sender<LibraryChangeEvent>) {
    if !matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    ) {
        return;
    }

    for path in &event.paths {
        if let Some(kind) = classify_path(path) {
            let change = LibraryChangeEvent {
                path: path.clone(),
                kind,
            };
            if tx.send(change).is_err() {
                return;
            }
        }
    }
}

fn classify_path(path: &Path) -> Option<ChangeKind> {
    let file_name = path.file_name()?.to_str()?;
    if file_name == "libraryfolders.vdf" {
        Some(ChangeKind::LibraryFoldersUpdated)
    } else if file_name.starts_with("appmanifest_") && file_name.ends_with(".acf") {
        Some(ChangeKind::ManifestUpdated)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::thread;
    use std::time::{Duration, Instant};

    use tempfile::TempDir;

    use super::*;

    fn recv_with_timeout(
        watcher: &SteamLibraryWatcher,
        timeout: Duration,
    ) -> Option<LibraryChangeEvent> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if let Some(event) = watcher.try_recv() {
                return Some(event);
            }
            thread::sleep(Duration::from_millis(20));
        }
        None
    }

    #[test]
    fn classify_path_recognizes_manifests_and_libraryfolders() {
        assert_eq!(
            classify_path(Path::new("/tmp/steamapps/appmanifest_400.acf")),
            Some(ChangeKind::ManifestUpdated)
        );
        assert_eq!(
            classify_path(Path::new("/tmp/steamapps/libraryfolders.vdf")),
            Some(ChangeKind::LibraryFoldersUpdated)
        );
        assert_eq!(
            classify_path(Path::new("/tmp/steamapps/unrelated.txt")),
            None
        );
        assert_eq!(
            classify_path(Path::new("/tmp/steamapps/appmanifest_400.bak")),
            None
        );
    }

    #[test]
    fn watcher_detects_manifest_creation_and_modification() {
        let temp_dir = TempDir::new().expect("create temp dir");
        let steamapps = temp_dir.path().join("steamapps");
        fs::create_dir_all(&steamapps).expect("create steamapps dir");

        let watcher =
            SteamLibraryWatcher::new(std::slice::from_ref(&steamapps)).expect("start watcher");

        let manifest_path = steamapps.join("appmanifest_400.acf");
        fs::write(&manifest_path, "\"AppState\"\n{\n\t\"appid\"\t\"400\"\n}\n")
            .expect("write initial manifest");

        let created_event = recv_with_timeout(&watcher, Duration::from_secs(3))
            .expect("expected ManifestUpdated event on creation");
        assert_eq!(created_event.kind, ChangeKind::ManifestUpdated);
        assert_eq!(
            fs::canonicalize(&created_event.path).expect("canonicalize event path"),
            fs::canonicalize(&manifest_path).expect("canonicalize manifest path")
        );

        // Drain any follow-up events from the initial write before modifying.
        while watcher.try_recv().is_some() {}

        fs::write(
            &manifest_path,
            "\"AppState\"\n{\n\t\"appid\"\t\"400\"\n\t\"StateFlags\"\t\"4\"\n}\n",
        )
        .expect("modify manifest");

        let modified_event = recv_with_timeout(&watcher, Duration::from_secs(3))
            .expect("expected ManifestUpdated event on modification");
        assert_eq!(modified_event.kind, ChangeKind::ManifestUpdated);
        assert_eq!(
            fs::canonicalize(&modified_event.path).expect("canonicalize event path"),
            fs::canonicalize(&manifest_path).expect("canonicalize manifest path")
        );
    }
}
