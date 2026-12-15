//! Lightweight on-demand WebView host and lifecycle state machine.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use tracing::{debug, warn};

const DEFAULT_USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Vapourust/0.1";

const WEBKIT_LIBRARY_FILENAMES: &[&str] = &[
    "libwebkit2gtk-4.1.so.0",
    "libwebkit2gtk-4.1.so",
    "libwebkit2gtk-4.0.so.37",
    "libwebkit2gtk-4.0.so",
];

const WEBKIT_LIBRARY_DIRS: &[&str] = &[
    "/usr/lib",
    "/usr/lib64",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib/aarch64-linux-gnu",
    "/lib",
    "/lib64",
    "/lib/x86_64-linux-gnu",
    "/lib/aarch64-linux-gnu",
];

/// Configuration for the isolated lightweight WebView host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebViewConfig {
    /// Isolated browser profile/cache directory (defaults to `~/.cache/vapourust/web/`).
    pub profile_dir: PathBuf,
    /// User-Agent string advertised by the embedded WebView.
    pub user_agent: String,
    /// Whether developer tools should be enabled when spawning the WebView.
    pub enable_devtools: bool,
}

impl Default for WebViewConfig {
    fn default() -> Self {
        Self {
            profile_dir: default_profile_dir(),
            user_agent: DEFAULT_USER_AGENT.to_owned(),
            enable_devtools: false,
        }
    }
}

/// Lifecycle state of the on-demand WebView host.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WebViewState {
    /// No native WebView process or memory is allocated.
    #[default]
    Idle,
    /// WebView is spawned and currently displaying a page.
    Active {
        /// Currently loaded URL.
        url: String,
        /// Current page title reported by the WebView.
        title: String,
    },
    /// Host has been permanently torn down.
    Destroyed,
}

/// Manages an on-demand WebView instance with an isolated profile directory
/// and zero-RAM idle semantics when returning to native views.
#[derive(Debug)]
pub struct WebViewHost {
    config: WebViewConfig,
    state: WebViewState,
    history: Vec<String>,
}

impl Default for WebViewHost {
    fn default() -> Self {
        Self::new(WebViewConfig::default())
    }
}

impl Drop for WebViewHost {
    fn drop(&mut self) {
        if !matches!(self.state, WebViewState::Destroyed) {
            self.history.clear();
            self.state = WebViewState::Destroyed;
        }
    }
}

impl WebViewHost {
    /// Creates a new `WebViewHost` in the `Idle` state.
    pub fn new(config: WebViewConfig) -> Self {
        Self {
            config,
            state: WebViewState::Idle,
            history: Vec::new(),
        }
    }

    /// Returns the host configuration.
    pub fn config(&self) -> &WebViewConfig {
        &self.config
    }

    /// Returns the current lifecycle state.
    pub fn state(&self) -> &WebViewState {
        &self.state
    }

    /// Returns the navigation history recorded during the active session.
    pub fn history(&self) -> &[String] {
        &self.history
    }

    /// Spawns or activates the WebView for `url` and records it in history.
    pub fn open(&mut self, url: impl Into<String>) {
        let url = url.into();
        debug!(
            url = %url,
            profile_dir = %self.config.profile_dir.display(),
            devtools = self.config.enable_devtools,
            "opening webview"
        );
        self.state = WebViewState::Active {
            url: url.clone(),
            title: String::new(),
        };
        self.history.push(url);
    }

    /// Navigates an active WebView to `url` and appends it to history.
    ///
    /// Has no effect if the WebView is not currently `Active`.
    pub fn navigate(&mut self, url: impl Into<String>) {
        let url = url.into();
        match &mut self.state {
            WebViewState::Active {
                url: current_url,
                title,
            } => {
                debug!(from = %current_url, to = %url, "navigating webview");
                *current_url = url.clone();
                title.clear();
                self.history.push(url);
            }
            WebViewState::Idle | WebViewState::Destroyed => {
                warn!(url = %url, "ignoring navigate call while webview is not active");
            }
        }
    }

    /// Updates the title of the currently active page.
    pub fn set_title(&mut self, title: impl Into<String>) {
        if let WebViewState::Active {
            title: current_title,
            ..
        } = &mut self.state
        {
            *current_title = title.into();
        }
    }

    /// Closes the WebView, clears navigation history, and transitions to `Idle`
    /// so zero memory is held when returning to the native Library.
    pub fn close(&mut self) {
        debug!("closing webview and releasing session memory");
        self.history.clear();
        self.history.shrink_to_fit();
        self.state = WebViewState::Idle;
    }

    /// Permanently tears down the WebView host and releases session memory.
    pub fn destroy(&mut self) {
        debug!("destroying webview host");
        self.history.clear();
        self.history.shrink_to_fit();
        self.state = WebViewState::Destroyed;
    }

    /// Returns `true` if the WebView is currently `Active`.
    pub fn is_active(&self) -> bool {
        matches!(self.state, WebViewState::Active { .. })
    }

    /// Returns the currently loaded URL when the WebView is `Active`.
    pub fn current_url(&self) -> Option<&str> {
        match &self.state {
            WebViewState::Active { url, .. } => Some(url.as_str()),
            WebViewState::Idle | WebViewState::Destroyed => None,
        }
    }

    /// Returns the current page title when the WebView is `Active`.
    pub fn current_title(&self) -> Option<&str> {
        match &self.state {
            WebViewState::Active { title, .. } => Some(title.as_str()),
            WebViewState::Idle | WebViewState::Destroyed => None,
        }
    }

    /// Checks without panicking whether a system WebView (`webkit2gtk` or `xdg-open`)
    /// and a graphical display (`WAYLAND_DISPLAY` or `DISPLAY`) are available.
    pub fn can_spawn_system_webview() -> bool {
        let has_wayland = env_non_empty("WAYLAND_DISPLAY");
        let has_x11 = env_non_empty("DISPLAY");
        let has_webkit = has_webkit2gtk(std::env::var_os("LD_LIBRARY_PATH").as_deref());
        let has_xdg_open = command_exists_in_path("xdg-open", std::env::var_os("PATH").as_deref());

        evaluate_webview_availability(has_wayland, has_x11, has_webkit, has_xdg_open)
    }
}

/// Resolves the isolated WebView profile directory, defaulting to `~/.cache/vapourust/web/`.
pub fn default_profile_dir() -> PathBuf {
    resolve_profile_dir(None)
}

/// Resolves a custom or default profile directory while expanding leading `~/`
/// and keeping WebView state isolated under `vapourust`.
pub fn resolve_profile_dir(custom: Option<&Path>) -> PathBuf {
    let xdg_cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    let home = std::env::var_os("HOME").map(PathBuf::from);
    resolve_profile_dir_with_env(custom, xdg_cache.as_deref(), home.as_deref())
}

fn resolve_profile_dir_with_env(
    custom: Option<&Path>,
    xdg_cache_home: Option<&Path>,
    home: Option<&Path>,
) -> PathBuf {
    if let Some(custom_path) = custom.filter(|p| !p.as_os_str().is_empty()) {
        return expand_tilde(custom_path, home);
    }

    if let Some(xdg) = xdg_cache_home.filter(|p| !p.as_os_str().is_empty()) {
        return xdg.join("vapourust").join("web");
    }

    if let Some(home_dir) = home.filter(|p| !p.as_os_str().is_empty()) {
        return home_dir.join(".cache").join("vapourust").join("web");
    }

    std::env::temp_dir().join("vapourust").join("web")
}

fn expand_tilde(path: &Path, home: Option<&Path>) -> PathBuf {
    let Some(home_dir) = home.filter(|p| !p.as_os_str().is_empty()) else {
        return path.to_path_buf();
    };

    if path == Path::new("~") {
        return home_dir.to_path_buf();
    }

    if let Ok(stripped) = path.strip_prefix("~") {
        return home_dir.join(stripped);
    }

    path.to_path_buf()
}

fn env_non_empty(key: &str) -> bool {
    std::env::var_os(key).is_some_and(|val| !val.is_empty())
}

fn command_exists_in_path(cmd: &str, path_var: Option<&OsStr>) -> bool {
    let Some(paths) = path_var else {
        return false;
    };
    std::env::split_paths(paths).any(|dir| dir.join(cmd).is_file())
}

fn has_webkit2gtk(ld_library_path: Option<&OsStr>) -> bool {
    if let Some(extra_paths) = ld_library_path {
        for dir in std::env::split_paths(extra_paths) {
            if WEBKIT_LIBRARY_FILENAMES
                .iter()
                .any(|lib| dir.join(lib).exists())
            {
                return true;
            }
        }
    }

    WEBKIT_LIBRARY_DIRS.iter().any(|dir| {
        let base = Path::new(dir);
        WEBKIT_LIBRARY_FILENAMES
            .iter()
            .any(|lib| base.join(lib).exists())
    })
}

fn evaluate_webview_availability(
    has_wayland: bool,
    has_x11: bool,
    has_webkit: bool,
    has_xdg_open: bool,
) -> bool {
    (has_wayland || has_x11) && (has_webkit || has_xdg_open)
}

/// Detects a Chromium-based browser on `PATH` for lightweight `--app=` Steam web windows.
pub fn detect_chromium_binary() -> Option<&'static str> {
    const CANDIDATES: &[&str] = &[
        "chromium",
        "chromium-browser",
        "google-chrome",
        "brave",
        "vivaldi",
        "microsoft-edge",
    ];
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        for bin in CANDIDATES {
            if dir.join(bin).is_file() {
                return Some(bin);
            }
        }
    }
    None
}

/// Builds lightweight Chromium `--app=` arguments with an isolated `--user-data-dir`.
pub fn chromium_app_args(url: &str, profile_dir: &Path) -> Vec<String> {
    vec![
        format!("--app={url}"),
        format!("--user-data-dir={}", profile_dir.display()),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
    ]
}

/// Spawns a lightweight Chromium `--app=` window (or `xdg-open` fallback) for Steam web pages.
pub fn spawn_lightweight_browser(
    url: &str,
    profile_dir: &Path,
) -> std::io::Result<std::process::Child> {
    if let Some(bin) = detect_chromium_binary() {
        let _ = std::fs::create_dir_all(profile_dir);
        std::process::Command::new(bin)
            .args(chromium_app_args(url, profile_dir))
            .spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_idle_open_navigate_close_idle() {
        let config = WebViewConfig {
            profile_dir: PathBuf::from("/tmp/vapourust-test-web"),
            enable_devtools: true,
            ..WebViewConfig::default()
        };
        let mut host = WebViewHost::new(config.clone());

        assert_eq!(host.state(), &WebViewState::Idle);
        assert!(!host.is_active());
        assert_eq!(host.current_url(), None);
        assert!(host.history().is_empty());
        assert_eq!(host.config(), &config);

        host.open("https://store.steampowered.com/");
        assert!(host.is_active());
        assert_eq!(host.current_url(), Some("https://store.steampowered.com/"));
        assert_eq!(host.history(), &["https://store.steampowered.com/"]);

        host.set_title("Steam Store");
        assert_eq!(host.current_title(), Some("Steam Store"));

        host.navigate("https://store.steampowered.com/app/570");
        assert!(host.is_active());
        assert_eq!(
            host.current_url(),
            Some("https://store.steampowered.com/app/570")
        );
        assert_eq!(host.current_title(), Some(""));
        assert_eq!(
            host.history(),
            &[
                "https://store.steampowered.com/",
                "https://store.steampowered.com/app/570",
            ]
        );

        host.close();
        assert_eq!(host.state(), &WebViewState::Idle);
        assert!(!host.is_active());
        assert_eq!(host.current_url(), None);
        assert_eq!(host.current_title(), None);
        assert!(host.history().is_empty());
        assert_eq!(host.history.capacity(), 0);
    }

    #[test]
    fn navigate_while_idle_is_ignored() {
        let mut host = WebViewHost::default();
        host.navigate("https://steamcommunity.com/");

        assert_eq!(host.state(), &WebViewState::Idle);
        assert!(!host.is_active());
        assert!(host.history().is_empty());
    }

    #[test]
    fn destroy_transitions_to_destroyed_and_clears_history() {
        let mut host = WebViewHost::default();
        host.open("https://store.steampowered.com/");
        host.destroy();

        assert_eq!(host.state(), &WebViewState::Destroyed);
        assert!(!host.is_active());
        assert_eq!(host.current_url(), None);
        assert!(host.history().is_empty());
    }

    #[test]
    fn isolated_profile_path_resolution() {
        let home = Path::new("/home/dasher");
        let steam_dir = home.join(".local/share/Steam");

        let default_home_only = resolve_profile_dir_with_env(None, None, Some(home));
        assert_eq!(
            default_home_only,
            PathBuf::from("/home/dasher/.cache/vapourust/web")
        );
        assert!(!default_home_only.starts_with(&steam_dir));

        let xdg_cache = Path::new("/var/cache/dasher");
        let with_xdg = resolve_profile_dir_with_env(None, Some(xdg_cache), Some(home));
        assert_eq!(with_xdg, PathBuf::from("/var/cache/dasher/vapourust/web"));
        assert!(!with_xdg.starts_with(&steam_dir));

        let tilde_custom = resolve_profile_dir_with_env(
            Some(Path::new("~/.cache/vapourust/web")),
            Some(xdg_cache),
            Some(home),
        );
        assert_eq!(
            tilde_custom,
            PathBuf::from("/home/dasher/.cache/vapourust/web")
        );

        let explicit_custom = resolve_profile_dir_with_env(
            Some(Path::new("/tmp/isolated-profile")),
            Some(xdg_cache),
            Some(home),
        );
        assert_eq!(explicit_custom, PathBuf::from("/tmp/isolated-profile"));
    }

    #[test]
    fn system_webview_probe_does_not_panic() {
        let _available = WebViewHost::can_spawn_system_webview();

        assert!(evaluate_webview_availability(true, false, true, false));
        assert!(evaluate_webview_availability(false, true, false, true));
        assert!(!evaluate_webview_availability(false, false, true, true));
        assert!(!evaluate_webview_availability(true, false, false, false));
    }
}
