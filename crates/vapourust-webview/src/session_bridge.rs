//! WebView session cookie bridge and `steam://` URI parsing.

use std::fmt;

/// User-Agent string identifying the embedded WebView as the Linux Steam Client.
pub const STEAM_CLIENT_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.6478.183 Safari/537.36 Valve Steam Client/1726604483";

const STEAM_COOKIE_DOMAINS: [&str; 2] = [".steampowered.com", ".steamcommunity.com"];

/// HTTP cookie injected into the embedded webview for Steam web authentication.
#[derive(Clone, PartialEq, Eq)]
pub struct SteamCookie {
    /// Cookie name (for example, `steamLoginSecure` or `sessionid`).
    pub name: String,
    /// Sensitive cookie value (redacted in `Debug` output).
    pub value: String,
    /// Target cookie domain (for example, `.steampowered.com`).
    pub domain: String,
    /// Cookie URL path scope.
    pub path: String,
    /// Whether the cookie is restricted from client-side scripts.
    pub http_only: bool,
    /// Whether the cookie requires HTTPS transport.
    pub secure: bool,
}

impl fmt::Debug for SteamCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SteamCookie")
            .field("name", &self.name)
            .field("value", &"[REDACTED]")
            .field("domain", &self.domain)
            .field("path", &self.path)
            .field("http_only", &self.http_only)
            .field("secure", &self.secure)
            .finish()
    }
}

/// Builds the Steam web session cookies (`steamLoginSecure` and `sessionid`)
/// for `.steampowered.com` and `.steamcommunity.com`.
pub fn build_session_cookies(
    steam_id: u64,
    access_token: &str,
    session_id: &str,
) -> Vec<SteamCookie> {
    let login_secure_value = format!("{steam_id}%7C%7C{access_token}");
    let mut cookies = Vec::with_capacity(STEAM_COOKIE_DOMAINS.len() * 2);

    for domain in STEAM_COOKIE_DOMAINS {
        cookies.push(SteamCookie {
            name: "steamLoginSecure".to_string(),
            value: login_secure_value.clone(),
            domain: domain.to_string(),
            path: "/".to_string(),
            http_only: true,
            secure: true,
        });
        cookies.push(SteamCookie {
            name: "sessionid".to_string(),
            value: session_id.to_string(),
            domain: domain.to_string(),
            path: "/".to_string(),
            http_only: true,
            secure: true,
        });
    }

    cookies
}

/// Parsed representation of a `steam://` protocol URI intercepted by the webview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteamUri {
    /// Launch an application by Steam AppID (`steam://run/<id>`).
    Run(u32),
    /// Install an application by Steam AppID (`steam://install/<id>`).
    Install(u32),
    /// Open a store page by Steam AppID (`steam://store/<id>`).
    Store(u32),
    /// Open native game details (`steam://nav/games/details/<id>`).
    GameDetails(u32),
    /// Open the friends view (`steam://open/friends`).
    OpenFriends,
    /// Open application settings (`steam://open/settings`).
    OpenSettings,
    /// Open downloads view (`steam://open/downloads`).
    OpenDownloads,
    /// Open the active user's profile (`steam://open/profile`).
    OpenProfile,
    /// Open the local games library (`steam://open/games` or `steam://open/main`).
    OpenLibrary,
    /// Open an arbitrary URL (`steam://openurl/<url>` or `steam://openurl_external/<url>`).
    OpenUrl(String),
    /// Any other `steam://` URI not mapped to a typed action.
    Unknown(String),
}

fn parse_prefixed_app_id(path: &str, prefix: &str) -> Option<u32> {
    path.strip_prefix(prefix)
        .and_then(|id| id.parse::<u32>().ok())
}

/// Parses a `steam://` URI into a [`SteamUri`], returning `None` if `raw` does not
/// use the `steam://` scheme.
pub fn parse_steam_uri(raw: &str) -> Option<SteamUri> {
    let rest = raw.strip_prefix("steam://")?;

    for prefix in ["openurl/", "openurl_external/"] {
        if let Some(target) = rest.strip_prefix(prefix) {
            if !target.is_empty() {
                return Some(SteamUri::OpenUrl(target.to_string()));
            }
        }
    }

    let normalized = rest.trim_end_matches('/');

    type AppRoute = (&'static str, fn(u32) -> SteamUri);
    let app_routes: [AppRoute; 6] = [
        ("run/", SteamUri::Run),
        ("rungameid/", SteamUri::Run),
        ("install/", SteamUri::Install),
        ("store/", SteamUri::Store),
        ("url/StoreAppPage/", SteamUri::Store),
        ("nav/games/details/", SteamUri::GameDetails),
    ];

    for (prefix, constructor) in app_routes {
        if let Some(app_id) = parse_prefixed_app_id(normalized, prefix) {
            return Some(constructor(app_id));
        }
    }

    if let Some(steam_id) = normalized
        .strip_prefix("url/SteamIDPage/")
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
    {
        return Some(SteamUri::OpenUrl(format!(
            "https://steamcommunity.com/profiles/{steam_id}"
        )));
    }

    let uri = match normalized {
        "open/friends" => SteamUri::OpenFriends,
        "open/settings" => SteamUri::OpenSettings,
        "open/downloads" => SteamUri::OpenDownloads,
        "open/profile" => SteamUri::OpenProfile,
        "open/games" | "open/main" => SteamUri::OpenLibrary,
        _ => SteamUri::Unknown(raw.to_string()),
    };

    Some(uri)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_session_cookies_creates_expected_domains_and_flags() {
        let steam_id = 76561198000000000;
        let access_token = "fixture-access-token";
        let session_id = "fixture-session-id";

        let cookies = build_session_cookies(steam_id, access_token, session_id);
        assert_eq!(cookies.len(), 4);

        let expected_login = format!("{steam_id}%7C%7C{access_token}");
        for domain in [".steampowered.com", ".steamcommunity.com"] {
            let login_cookie = cookies
                .iter()
                .find(|c| c.domain == domain && c.name == "steamLoginSecure")
                .expect("steamLoginSecure cookie must exist");
            assert_eq!(login_cookie.value, expected_login);
            assert_eq!(login_cookie.path, "/");
            assert!(login_cookie.http_only);
            assert!(login_cookie.secure);

            let session_cookie = cookies
                .iter()
                .find(|c| c.domain == domain && c.name == "sessionid")
                .expect("sessionid cookie must exist");
            assert_eq!(session_cookie.value, session_id);
            assert_eq!(session_cookie.path, "/");
            assert!(session_cookie.http_only);
            assert!(session_cookie.secure);
        }
    }

    #[test]
    fn steam_cookie_debug_redacts_token_value() {
        let cookies = build_session_cookies(
            76561198000000000,
            "secret-access-token-value",
            "secret-session-id-value",
        );

        let debug_output = format!("{cookies:?}");
        assert!(debug_output.contains("[REDACTED]"));
        assert!(!debug_output.contains("secret-access-token-value"));
        assert!(!debug_output.contains("secret-session-id-value"));
    }

    #[test]
    fn parse_steam_uri_handles_all_variants() {
        assert_eq!(parse_steam_uri("steam://run/730"), Some(SteamUri::Run(730)));
        assert_eq!(
            parse_steam_uri("steam://install/440"),
            Some(SteamUri::Install(440))
        );
        assert_eq!(
            parse_steam_uri("steam://store/570"),
            Some(SteamUri::Store(570))
        );
        assert_eq!(
            parse_steam_uri("steam://nav/games/details/1091500"),
            Some(SteamUri::GameDetails(1091500))
        );
        assert_eq!(
            parse_steam_uri("steam://open/friends"),
            Some(SteamUri::OpenFriends)
        );
        assert_eq!(
            parse_steam_uri("steam://open/friends/"),
            Some(SteamUri::OpenFriends)
        );
        assert_eq!(
            parse_steam_uri("steam://open/settings"),
            Some(SteamUri::OpenSettings)
        );
        assert_eq!(
            parse_steam_uri("steam://open/downloads"),
            Some(SteamUri::OpenDownloads)
        );
        assert_eq!(
            parse_steam_uri("steam://open/profile"),
            Some(SteamUri::OpenProfile)
        );
        assert_eq!(
            parse_steam_uri("steam://rungameid/730"),
            Some(SteamUri::Run(730))
        );
        assert_eq!(
            parse_steam_uri("steam://open/games"),
            Some(SteamUri::OpenLibrary)
        );
        assert_eq!(
            parse_steam_uri("steam://openurl/https://store.steampowered.com/cart"),
            Some(SteamUri::OpenUrl(
                "https://store.steampowered.com/cart".to_string()
            ))
        );
        assert_eq!(
            parse_steam_uri("steam://foobar/123"),
            Some(SteamUri::Unknown("steam://foobar/123".to_string()))
        );
        assert!(STEAM_CLIENT_USER_AGENT.contains("Valve Steam Client"));
        assert_eq!(
            parse_steam_uri("steam://run/invalid"),
            Some(SteamUri::Unknown("steam://run/invalid".to_string()))
        );
        assert_eq!(
            parse_steam_uri("steam://"),
            Some(SteamUri::Unknown("steam://".to_string()))
        );
        assert_eq!(parse_steam_uri("https://store.steampowered.com"), None);
        assert_eq!(parse_steam_uri(""), None);
    }
}
