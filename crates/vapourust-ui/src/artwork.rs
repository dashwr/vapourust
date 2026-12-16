//! Runtime resolution of local Steam library artwork assets.

use std::path::{Path, PathBuf};

/// Resolved local paths for a Steam game's artwork in `appcache/librarycache`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GameArtwork {
    pub cover_600x900: Option<PathBuf>,
    pub hero: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub header: Option<PathBuf>,
    pub icon: Option<PathBuf>,
}

fn first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.is_file()).cloned()
}

fn is_hex_40_jpg(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".jpg") else {
        return false;
    };
    stem.len() == 40 && stem.bytes().all(|b| b.is_ascii_hexdigit())
}

fn collect_subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

fn find_icon_in_app_dir(app_dir: &Path) -> Option<PathBuf> {
    let direct = app_dir.join("icon.jpg");
    if direct.is_file() {
        return Some(direct);
    }
    let Ok(entries) = std::fs::read_dir(app_dir) else {
        return None;
    };
    let mut hex_jpgs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(is_hex_40_jpg)
        })
        .collect();
    hex_jpgs.sort();
    hex_jpgs.into_iter().next()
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
    let subdirs = collect_subdirs(&app_dir);

    let mut header_candidates = vec![
        app_dir.join("header.jpg"),
        app_dir.join("library_header.jpg"),
    ];
    for sub in &subdirs {
        header_candidates.push(sub.join("header.jpg"));
        header_candidates.push(sub.join("library_header.jpg"));
    }
    header_candidates.push(cache_dir.join(format!("{app_id}_header.jpg")));
    let header = first_existing(&header_candidates);

    let mut hero_candidates = vec![app_dir.join("library_hero.jpg")];
    for sub in &subdirs {
        hero_candidates.push(sub.join("library_hero.jpg"));
    }
    hero_candidates.push(cache_dir.join(format!("{app_id}_library_hero.jpg")));
    let hero = first_existing(&hero_candidates);

    let mut logo_candidates = vec![app_dir.join("logo.png")];
    for sub in &subdirs {
        logo_candidates.push(sub.join("logo.png"));
    }
    logo_candidates.push(cache_dir.join(format!("{app_id}_logo.png")));
    let logo = first_existing(&logo_candidates);

    let mut cover_candidates = vec![
        app_dir.join("library_600x900.jpg"),
        app_dir.join("library_capsule.jpg"),
    ];
    for sub in &subdirs {
        cover_candidates.push(sub.join("library_600x900.jpg"));
        cover_candidates.push(sub.join("library_capsule.jpg"));
    }
    cover_candidates.push(cache_dir.join(format!("{app_id}_library_600x900.jpg")));
    let cover_600x900 = first_existing(&cover_candidates).or_else(|| header.clone());

    let icon = find_icon_in_app_dir(&app_dir)
        .or_else(|| first_existing(&[cache_dir.join(format!("{app_id}_icon.jpg"))]));

    GameArtwork {
        cover_600x900,
        hero,
        logo,
        header,
        icon,
    }
}

/// Resolves artwork from `<steam_root>/appcache/librarycache` and falls back to
/// `<cache_dir>/artwork/<app_id>/` for CDN-cached covers and headers.
pub fn resolve_game_artwork_with_cache(
    steam_root: Option<&Path>,
    cache_dir: &Path,
    app_id: u32,
) -> GameArtwork {
    let mut art = resolve_game_artwork(steam_root, app_id);
    let app_cache = cache_dir.join("artwork").join(app_id.to_string());
    if art.header.is_none() {
        art.header = first_existing(&[app_cache.join("header.jpg")]);
    }
    if art.cover_600x900.is_none() {
        art.cover_600x900 =
            first_existing(&[app_cache.join("library_600x900.jpg")]).or_else(|| art.header.clone());
    }
    if art.icon.is_none() {
        art.icon = art.header.clone();
    }
    art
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

    #[test]
    fn resolves_modern_hash_subdirs_and_hex_icon() {
        let temp = TempDirGuard::new("hash_subdirs");
        let app_dir = temp
            .path()
            .join("appcache")
            .join("librarycache")
            .join("1091500");
        let hash_cap = app_dir.join("6399de67cce3cecadce7900e03f6e09ff910a235");
        let hash_hdr = app_dir.join("812a216dbc8e6bc613cbbebcdb797ae707900a9c");
        let hash_hero = app_dir.join("cf8cec802dc47d0f24b75f9eee135e96812e2652");
        let hash_logo = app_dir.join("37680a273aeee84646db37ed0423aafee948d845");
        fs::create_dir_all(&hash_cap).unwrap();
        fs::create_dir_all(&hash_hdr).unwrap();
        fs::create_dir_all(&hash_hero).unwrap();
        fs::create_dir_all(&hash_logo).unwrap();

        let cap = hash_cap.join("library_capsule.jpg");
        let hdr = hash_hdr.join("library_header.jpg");
        let hero = hash_hero.join("library_hero.jpg");
        let logo = hash_logo.join("logo.png");
        let icon = app_dir.join("6897c3848f3e0350d512f59d5bae174a1e3739f9.jpg");
        fs::write(&cap, b"cap").unwrap();
        fs::write(&hdr, b"hdr").unwrap();
        fs::write(&hero, b"hero").unwrap();
        fs::write(&logo, b"logo").unwrap();
        fs::write(&icon, b"icon").unwrap();

        let art = resolve_game_artwork(Some(temp.path()), 1091500);
        assert_eq!(art.cover_600x900, Some(cap));
        assert_eq!(art.header, Some(hdr));
        assert_eq!(art.hero, Some(hero));
        assert_eq!(art.logo, Some(logo));
        assert_eq!(art.icon, Some(icon));
    }
}
