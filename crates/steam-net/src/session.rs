//! Persistent session storage for authenticated Steam accounts.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use thiserror::Error;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Persisted authentication session metadata and refresh token for a Steam account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredSession {
    /// Steam account login name.
    pub account_name: String,
    /// 64-bit SteamID associated with the account.
    pub steam_id: u64,
    /// Refresh token used to renew access tokens without re-entering credentials.
    pub refresh_token: String,
    /// Short-lived access token for Steam Web API calls.
    #[serde(default)]
    pub access_token: Option<String>,
    /// Whether the session should persist across application restarts.
    pub remember_me: bool,
}

/// Errors returned by [`SessionStore`] operations.
#[derive(Debug, Error)]
pub enum SessionError {
    /// Underlying filesystem I/O failure.
    #[error("session storage i/o error: {0}")]
    Io(#[from] io::Error),
    /// Failed to serialize or deserialize a stored session.
    #[error("session serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    /// Account name is empty or contains invalid path characters.
    #[error("invalid account name for session storage: {0}")]
    InvalidAccountName(String),
    /// Could not resolve the user's configuration directory (`XDG_CONFIG_HOME` or `HOME`).
    #[error("could not determine user config directory for session storage")]
    ConfigDirUnavailable,
    /// OS keyring operation failed.
    #[error("keyring error: {0}")]
    Keyring(String),
}

/// Abstraction for saving, loading, and revoking persisted Steam sessions.
pub trait SessionStore: Send + Sync {
    /// Persists or updates the stored session for `session.account_name`.
    fn save(&self, session: &StoredSession) -> Result<(), SessionError>;

    /// Loads the stored session for `account_name`, returning `None` if absent.
    fn load(&self, account_name: &str) -> Result<Option<StoredSession>, SessionError>;

    /// Revokes and removes any persisted session for `account_name`.
    ///
    /// Succeeds as a no-op if no session is stored for `account_name`.
    fn revoke(&self, account_name: &str) -> Result<(), SessionError>;
}

/// File-backed [`SessionStore`] persisting one JSON file per account with restricted permissions.
///
/// Defaults to `~/.config/vapourust/sessions/` (honoring `XDG_CONFIG_HOME` when set). On Unix
/// platforms, the session directory is restricted to `0700` and session files are written
/// atomically via a temporary file created with `0600` permissions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSessionStore {
    dir: PathBuf,
}

impl FileSessionStore {
    /// Creates a [`FileSessionStore`] storing session files inside `dir`.
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Creates a [`FileSessionStore`] using the default user config directory
    /// (`$XDG_CONFIG_HOME/vapourust/sessions` or `~/.config/vapourust/sessions`).
    pub fn with_default_dir() -> Result<Self, SessionError> {
        Ok(Self::new(default_sessions_dir()?))
    }

    /// Returns the directory where session files are stored.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn session_file_path(&self, account_name: &str) -> Result<PathBuf, SessionError> {
        if account_name.is_empty()
            || account_name == "."
            || account_name == ".."
            || account_name.contains(['/', '\\', '\0'])
        {
            return Err(SessionError::InvalidAccountName(account_name.to_string()));
        }
        Ok(self.dir.join(format!("{account_name}.json")))
    }

    fn ensure_dir(&self) -> Result<(), SessionError> {
        fs::create_dir_all(&self.dir)?;
        #[cfg(unix)]
        {
            fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }

    fn create_temp_file(&self, account_name: &str) -> Result<(PathBuf, fs::File), io::Error> {
        let pid = std::process::id();
        for _ in 0..16 {
            let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let tmp_path = self.dir.join(format!(".{account_name}.tmp.{pid}.{seq}"));
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                options.mode(0o600);
            }
            match options.open(&tmp_path) {
                Ok(file) => return Ok((tmp_path, file)),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "failed to allocate unique temporary session file",
        ))
    }
}

impl SessionStore for FileSessionStore {
    fn save(&self, session: &StoredSession) -> Result<(), SessionError> {
        let target_path = self.session_file_path(&session.account_name)?;
        self.ensure_dir()?;

        let payload = serde_json::to_vec_pretty(session)?;
        let (tmp_path, mut tmp_file) = self.create_temp_file(&session.account_name)?;

        let write_result = write_temp_file(&mut tmp_file, &payload);
        drop(tmp_file);

        if let Err(err) = write_result {
            let _ = fs::remove_file(&tmp_path);
            return Err(SessionError::Io(err));
        }

        if let Err(err) = fs::rename(&tmp_path, &target_path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(SessionError::Io(err));
        }

        Ok(())
    }

    fn load(&self, account_name: &str) -> Result<Option<StoredSession>, SessionError> {
        let target_path = self.session_file_path(account_name)?;
        match fs::read(&target_path) {
            Ok(bytes) => {
                let session = serde_json::from_slice(&bytes)?;
                Ok(Some(session))
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(SessionError::Io(err)),
        }
    }

    fn revoke(&self, account_name: &str) -> Result<(), SessionError> {
        let target_path = self.session_file_path(account_name)?;
        match fs::remove_file(&target_path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(SessionError::Io(err)),
        }
    }
}

fn write_temp_file(file: &mut fs::File, payload: &[u8]) -> io::Result<()> {
    file.write_all(payload)?;
    file.sync_all()?;
    #[cfg(unix)]
    {
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Resolves the default session storage directory (`~/.config/vapourust/sessions/`).
fn default_sessions_dir() -> Result<PathBuf, SessionError> {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(xdg).join("vapourust").join("sessions"));
    }
    if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(home)
            .join(".config")
            .join("vapourust")
            .join("sessions"));
    }
    Err(SessionError::ConfigDirUnavailable)
}

fn b64url_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        if b == b'=' || b.is_ascii_whitespace() {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Extracts `(steam_id, exp_unix)` from a Steam JWT (`header.payload.sig`).
#[must_use]
pub fn decode_jwt_claims(token: &str) -> Option<(u64, u64)> {
    let mut parts = token.split('.');
    let _header = parts.next()?;
    let payload_b64 = parts.next()?;
    let _sig = parts.next()?;
    let bytes = b64url_decode(payload_b64)?;
    let v: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let sub = v
        .get("sub")
        .and_then(|s| s.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| v.get("sub").and_then(|s| s.as_u64()))?;
    let exp = v
        .get("exp")
        .and_then(|e| e.as_u64())
        .or_else(|| {
            v.get("exp")
                .and_then(|e| e.as_str())
                .and_then(|s| s.parse::<u64>().ok())
        })
        .unwrap_or(0);
    Some((sub, exp))
}

/// Returns `true` if `token` cannot be decoded or its `exp` claim is at or before `now_unix`.
#[must_use]
pub fn is_jwt_expired(token: &str, now_unix: u64) -> bool {
    match decode_jwt_claims(token) {
        Some((_, exp)) if exp > 0 => now_unix >= exp,
        _ => true,
    }
}

/// OS keyring-backed [`SessionStore`] using `keyring::Entry("vapourust", "session:<account>")`.
#[derive(Debug, Clone, Default)]
pub struct KeyringSessionStore;

impl KeyringSessionStore {
    fn entry_for(account_name: &str) -> Result<keyring::Entry, SessionError> {
        if account_name.is_empty()
            || account_name == "."
            || account_name == ".."
            || account_name.contains(['/', '\\', '\0'])
        {
            return Err(SessionError::InvalidAccountName(account_name.to_string()));
        }
        keyring::Entry::new("vapourust", &format!("session:{account_name}"))
            .map_err(|e| SessionError::Keyring(e.to_string()))
    }
}

impl SessionStore for KeyringSessionStore {
    fn save(&self, session: &StoredSession) -> Result<(), SessionError> {
        let entry = Self::entry_for(&session.account_name)?;
        let payload = serde_json::to_string(session)?;
        entry
            .set_password(&payload)
            .map_err(|e| SessionError::Keyring(e.to_string()))
    }

    fn load(&self, account_name: &str) -> Result<Option<StoredSession>, SessionError> {
        let entry = Self::entry_for(account_name)?;
        match entry.get_password() {
            Ok(json) => {
                let session = serde_json::from_str(&json)?;
                Ok(Some(session))
            }
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(SessionError::Keyring(e.to_string())),
        }
    }

    fn revoke(&self, account_name: &str) -> Result<(), SessionError> {
        let entry = Self::entry_for(account_name)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(SessionError::Keyring(e.to_string())),
        }
    }
}

/// [`SessionStore`] that tries [`KeyringSessionStore`] first and falls back to [`FileSessionStore`]
/// if the OS keyring / D-Bus Secret Service is unavailable.
#[derive(Debug, Clone)]
pub struct HybridSessionStore {
    keyring: KeyringSessionStore,
    file: FileSessionStore,
}

impl HybridSessionStore {
    /// Creates a [`HybridSessionStore`] with the default file fallback directory.
    pub fn with_default_dir() -> Result<Self, SessionError> {
        Ok(Self {
            keyring: KeyringSessionStore,
            file: FileSessionStore::with_default_dir()?,
        })
    }
}

impl SessionStore for HybridSessionStore {
    fn save(&self, session: &StoredSession) -> Result<(), SessionError> {
        match self.keyring.save(session) {
            Ok(()) => Ok(()),
            Err(SessionError::Keyring(err)) => {
                tracing::warn!("keyring unavailable ({err}); falling back to file session store");
                self.file.save(session)
            }
            Err(e) => Err(e),
        }
    }

    fn load(&self, account_name: &str) -> Result<Option<StoredSession>, SessionError> {
        match self.keyring.load(account_name) {
            Ok(Some(session)) => Ok(Some(session)),
            Ok(None) => self.file.load(account_name),
            Err(SessionError::Keyring(err)) => {
                tracing::warn!("keyring unavailable ({err}); falling back to file session store");
                self.file.load(account_name)
            }
            Err(e) => Err(e),
        }
    }

    fn revoke(&self, account_name: &str) -> Result<(), SessionError> {
        let kr = self.keyring.revoke(account_name);
        if let Err(SessionError::Keyring(ref err)) = kr {
            tracing::warn!("keyring unavailable ({err}) during revoke");
        }
        self.file.revoke(account_name)
    }
}

/// Returns the default [`SessionStore`] (OS keyring primary, restricted file store fallback).
pub fn default_session_store() -> Result<Box<dyn SessionStore>, SessionError> {
    Ok(Box::new(HybridSessionStore::with_default_dir()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_session(account_name: &str, steam_id: u64, remember_me: bool) -> StoredSession {
        StoredSession {
            account_name: account_name.to_string(),
            steam_id,
            refresh_token: format!("refresh_token_for_{account_name}"),
            access_token: Some(format!("access_token_for_{account_name}")),
            remember_me,
        }
    }

    #[test]
    fn save_load_revoke_cycle() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let store = FileSessionStore::new(dir.path().join("sessions"));

        // Initially absent.
        assert_eq!(store.load("dasher").expect("load empty"), None);

        // Save and load back.
        let initial = sample_session("dasher", 76_561_198_000_000_001, true);
        store.save(&initial).expect("save initial session");
        assert_eq!(
            store.load("dasher").expect("load saved session"),
            Some(initial)
        );

        // Atomic overwrite updates existing session without leaving temp files.
        let updated = StoredSession {
            account_name: "dasher".to_string(),
            steam_id: 76_561_198_000_000_001,
            refresh_token: "rotated_refresh_token_dasher".to_string(),
            access_token: None,
            remember_me: false,
        };
        store.save(&updated).expect("overwrite session");
        assert_eq!(
            store.load("dasher").expect("load updated session"),
            Some(updated)
        );

        let entries: Vec<String> = fs::read_dir(store.dir())
            .expect("read sessions dir")
            .map(|entry| {
                entry
                    .expect("dir entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(entries, vec!["dasher.json".to_string()]);

        // Revoke removes the file and subsequent revokes are no-ops.
        store.revoke("dasher").expect("revoke session");
        assert_eq!(store.load("dasher").expect("load revoked"), None);
        store.revoke("dasher").expect("idempotent revoke");
    }

    #[cfg(unix)]
    #[test]
    fn unix_permissions_are_restricted() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let store = FileSessionStore::new(dir.path().join("sessions"));

        let session = sample_session("dasher", 76_561_198_000_000_001, true);
        store.save(&session).expect("save session");

        let dir_mode = fs::metadata(store.dir())
            .expect("dir metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700);

        let file_mode = fs::metadata(store.dir().join("dasher.json"))
            .expect("file metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(file_mode, 0o600);
    }

    #[test]
    fn multiple_accounts_are_isolated() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let store = FileSessionStore::new(dir.path());

        let dasher = sample_session("dasher", 76_561_198_000_000_001, true);
        let friend_1 = sample_session("Friend 1", 76_561_198_000_000_002, false);

        store.save(&dasher).expect("save dasher");
        store.save(&friend_1).expect("save Friend 1");

        assert_eq!(
            store.load("dasher").expect("load dasher"),
            Some(dasher.clone())
        );
        assert_eq!(
            store.load("Friend 1").expect("load Friend 1"),
            Some(friend_1)
        );

        store.revoke("Friend 1").expect("revoke Friend 1");
        assert_eq!(store.load("Friend 1").expect("load Friend 1"), None);
        assert_eq!(
            store.load("dasher").expect("dasher preserved"),
            Some(dasher)
        );
    }

    #[test]
    fn rejects_invalid_account_names() {
        let dir = tempfile::tempdir().expect("create tempdir");
        let store = FileSessionStore::new(dir.path());

        for invalid in [
            "",
            ".",
            "..",
            "../escape",
            "sub/dir",
            "sub\\dir",
            "bad\0name",
        ] {
            let session = sample_session(invalid, 76_561_198_000_000_001, true);
            assert!(matches!(
                store.save(&session),
                Err(SessionError::InvalidAccountName(_))
            ));
            assert!(matches!(
                store.load(invalid),
                Err(SessionError::InvalidAccountName(_))
            ));
            assert!(matches!(
                store.revoke(invalid),
                Err(SessionError::InvalidAccountName(_))
            ));
        }
    }

    #[test]
    fn stored_session_serde_roundtrip() {
        let session = sample_session("dasher", 76_561_198_000_000_001, true);
        let json = serde_json::to_string(&session).expect("serialize");
        let decoded: StoredSession = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, session);
    }

    #[test]
    fn stored_session_backward_compat_without_access_token() {
        let legacy = r#"{"account_name":"dasher","steam_id":76561198000000001,"refresh_token":"tok","remember_me":true}"#;
        let decoded: StoredSession = serde_json::from_str(legacy).expect("deserialize legacy");
        assert_eq!(decoded.account_name, "dasher");
        assert_eq!(decoded.access_token, None);
    }

    #[test]
    fn jwt_claims_and_expiry_check() {
        // {"sub":"76561198000000001","exp":2000000000}
        let payload = "eyJzdWIiOiI3NjU2MTE5ODAwMDAwMDAwMSIsImV4cCI6MjAwMDAwMDAwMH0";
        let jwt = format!("hdr.{payload}.sig");
        assert_eq!(
            decode_jwt_claims(&jwt),
            Some((76_561_198_000_000_001, 2_000_000_000))
        );
        assert!(!is_jwt_expired(&jwt, 1_999_999_999));
        assert!(is_jwt_expired(&jwt, 2_000_000_000));
        assert!(is_jwt_expired("not-a-jwt", 100));
    }
}
