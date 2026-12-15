//! Runtime resolution of local Steam library artwork assets.

use std::path::{Path, PathBuf};

/// Resolved local paths for a Steam game's artwork in `appcache/librarycache`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GameArtwork {
    pub cover_600x900: Option<PathBuf>,
    pub hero: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub header: Option<PathBuf>,
}

fn first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.is_file()).cloned()
}

/// Resolves local artwork files for `app_id` under `<steam_root>/appcache/librarycache`.
///
/// Supports both Steam's nested `<app_id>/<asset>` layout and flat
/// `<app_id>_<asset>` files, preferring nested over flat. When `library_600x900.jpg`
/// is missing, `cover_600x900` falls back to `header.jpg`.
pub fn resolve_game_artwork(steam_root: Option<&Path>, app_id: u32) -> GameArtwork {
    let Some(root) = steam_root else {
        return GameArtwork::default();
    };

    let cache_dir = root.join("appcache").join("librarycache");
    let app_dir = cache_dir.join(app_id.to_string());

    let header = first_existing(&[
        app_dir.join("header.jpg"),
        cache_dir.join(format!("{app_id}_header.jpg")),
    ]);

    let hero = first_existing(&[
        app_dir.join("library_hero.jpg"),
        cache_dir.join(format!("{app_id}_library_hero.jpg")),
    ]);

    let logo = first_existing(&[
        app_dir.join("logo.png"),
        cache_dir.join(format!("{app_id}_logo.png")),
    ]);

    let cover_600x900 = first_existing(&[
        app_dir.join("library_600x900.jpg"),
        cache_dir.join(format!("{app_id}_library_600x900.jpg")),
    ])
    .or_else(|| header.clone());

    GameArtwork {
        cover_600x900,
        hero,
        logo,
        header,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(tag: &str) -> Self {
            let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "vapourust-ui-artwork-{tag}-{}-{seq}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("failed to create temp dir");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_root_or_empty_cache_returns_default() {
        assert_eq!(resolve_game_artwork(None, 400), GameArtwork::default());

        let temp = TempDirGuard::new("empty");
        assert_eq!(
            resolve_game_artwork(Some(temp.path()), 400),
            GameArtwork::default()
        );
    }

    #[test]
    fn resolves_nested_artwork_and_prefers_it_over_flat() {
        let temp = TempDirGuard::new("nested");
        let cache = temp.path().join("appcache").join("librarycache");
        let nested = cache.join("400");
        fs::create_dir_all(&nested).expect("failed to create nested dir");

        let nested_cover = nested.join("library_600x900.jpg");
        let nested_hero = nested.join("library_hero.jpg");
        let nested_logo = nested.join("logo.png");
        let nested_header = nested.join("header.jpg");

        fs::write(&nested_cover, b"cover").expect("write cover");
        fs::write(&nested_hero, b"hero").expect("write hero");
        fs::write(&nested_logo, b"logo").expect("write logo");
        fs::write(&nested_header, b"header").expect("write header");

        // Also place flat files to verify nested takes precedence.
        fs::write(cache.join("400_library_600x900.jpg"), b"flat").expect("write flat cover");
        fs::write(cache.join("400_library_hero.jpg"), b"flat").expect("write flat hero");
        fs::write(cache.join("400_logo.png"), b"flat").expect("write flat logo");
        fs::write(cache.join("400_header.jpg"), b"flat").expect("write flat header");

        let artwork = resolve_game_artwork(Some(temp.path()), 400);
        assert_eq!(artwork.cover_600x900, Some(nested_cover));
        assert_eq!(artwork.hero, Some(nested_hero));
        assert_eq!(artwork.logo, Some(nested_logo));
        assert_eq!(artwork.header, Some(nested_header));
    }

    #[test]
    fn resolves_flat_artwork_and_falls_back_cover_to_header() {
        let temp = TempDirGuard::new("flat");
        let cache = temp.path().join("appcache").join("librarycache");
        fs::create_dir_all(&cache).expect("failed to create cache dir");

        let flat_hero = cache.join("730_library_hero.jpg");
        let flat_logo = cache.join("730_logo.png");
        let flat_header = cache.join("730_header.jpg");
        fs::write(&flat_hero, b"hero").expect("write hero");
        fs::write(&flat_logo, b"logo").expect("write logo");
        fs::write(&flat_header, b"header").expect("write header");

        let artwork = resolve_game_artwork(Some(temp.path()), 730);
        assert_eq!(artwork.cover_600x900, Some(flat_header.clone()));
        assert_eq!(artwork.hero, Some(flat_hero));
        assert_eq!(artwork.logo, Some(flat_logo));
        assert_eq!(artwork.header, Some(flat_header));
    }

    #[test]
    fn flat_cover_takes_precedence_over_nested_header() {
        let temp = TempDirGuard::new("precedence");
        let cache = temp.path().join("appcache").join("librarycache");
        let nested = cache.join("220");
        fs::create_dir_all(&nested).expect("failed to create nested dir");

        let flat_cover = cache.join("220_library_600x900.jpg");
        let nested_header = nested.join("header.jpg");
        fs::write(&flat_cover, b"cover").expect("write flat cover");
        fs::write(&nested_header, b"header").expect("write nested header");

        let artwork = resolve_game_artwork(Some(temp.path()), 220);
        assert_eq!(artwork.cover_600x900, Some(flat_cover));
        assert_eq!(artwork.header, Some(nested_header));
    }
}
