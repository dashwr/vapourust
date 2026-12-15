use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

/// Errors returned by [`SteamCache`].
#[derive(Debug, Error)]
pub enum CacheError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// SQLite-backed key-value cache with per-entry TTL expiration.
#[derive(Debug)]
pub struct SteamCache {
    conn: Connection,
}

impl SteamCache {
    /// Opens or creates a persistent cache database at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CacheError> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// Opens an in-memory cache database (useful for tests).
    pub fn open_in_memory() -> Result<Self, CacheError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, CacheError> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS kv_cache (
                key TEXT PRIMARY KEY,
                value BLOB NOT NULL,
                expires_at INTEGER NOT NULL
            );",
        )?;
        Ok(Self { conn })
    }

    /// Retrieves a cached value if it exists and has not expired at `now_epoch_secs`.
    pub fn get(&self, key: &str, now_epoch_secs: i64) -> Result<Option<Vec<u8>>, CacheError> {
        let row: Option<(Vec<u8>, i64)> = self
            .conn
            .query_row(
                "SELECT value, expires_at FROM kv_cache WHERE key = ?1",
                params![key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        match row {
            Some((value, expires_at)) if expires_at > now_epoch_secs => Ok(Some(value)),
            _ => Ok(None),
        }
    }

    /// Inserts or updates a cached value with a TTL of `ttl_secs` from `now_epoch_secs`.
    pub fn set(
        &self,
        key: &str,
        value: &[u8],
        ttl_secs: i64,
        now_epoch_secs: i64,
    ) -> Result<(), CacheError> {
        let expires_at = now_epoch_secs.saturating_add(ttl_secs.max(0));
        self.conn.execute(
            "INSERT INTO kv_cache (key, value, expires_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET
                 value = excluded.value,
                 expires_at = excluded.expires_at",
            params![key, value, expires_at],
        )?;
        Ok(())
    }

    /// Deletes all entries whose expiration timestamp is at or before `now_epoch_secs`.
    /// Returns the number of purged rows.
    pub fn purge_expired(&self, now_epoch_secs: i64) -> Result<usize, CacheError> {
        let deleted = self.conn.execute(
            "DELETE FROM kv_cache WHERE expires_at <= ?1",
            params![now_epoch_secs],
        )?;
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_hit_miss_expiry_and_purge() {
        let cache = SteamCache::open_in_memory().expect("open in-memory cache");
        let now = 1_700_000_000;

        // Miss on empty cache.
        assert_eq!(cache.get("profile:dasher", now).expect("get miss"), None);

        // Set and hit before expiry.
        cache
            .set("profile:dasher", b"dasher_payload", 60, now)
            .expect("set profile");
        cache
            .set("friends:dasher", b"Friend 1,Friend 2", 120, now)
            .expect("set friends");

        assert_eq!(
            cache.get("profile:dasher", now + 59).expect("get hit"),
            Some(b"dasher_payload".to_vec())
        );

        // Expired at now + 60.
        assert_eq!(
            cache.get("profile:dasher", now + 60).expect("get expired"),
            None
        );

        // Friends entry still valid at now + 60.
        assert_eq!(
            cache.get("friends:dasher", now + 60).expect("get valid"),
            Some(b"Friend 1,Friend 2".to_vec())
        );

        // Purge expired at now + 60 removes 1 row.
        let purged = cache.purge_expired(now + 60).expect("purge expired");
        assert_eq!(purged, 1);

        // Purge at now + 120 removes the remaining row.
        let purged_all = cache.purge_expired(now + 120).expect("purge remaining");
        assert_eq!(purged_all, 1);
    }
}
