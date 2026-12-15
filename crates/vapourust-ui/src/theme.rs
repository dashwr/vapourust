//! Semantic theme tokens and TOML theme loading for vapourust.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Identifier for built-in and user-defined themes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeId {
    /// Default COSMIC-inspired dark theme.
    #[default]
    CosmicDark,
    /// KDE Qt6 Breeze dark palette.
    Qt6Breeze,
    /// Classic Steam desktop blue-slate palette.
    SteamClassic,
    /// User-provided custom theme identifier.
    Custom(String),
}

/// Semantic 24-bit RGB color tokens defined by the vapourust design system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeColors {
    #[serde(with = "hex_color")]
    pub bg_window: u32,
    #[serde(with = "hex_color")]
    pub bg_surface: u32,
    #[serde(with = "hex_color")]
    pub bg_surface_alt: u32,
    #[serde(with = "hex_color")]
    pub bg_elevated: u32,
    #[serde(with = "hex_color")]
    pub bg_input: u32,
    #[serde(with = "hex_color")]
    pub bg_sidebar: u32,
    #[serde(with = "hex_color")]
    pub bg_topbar: u32,
    #[serde(with = "hex_color")]
    pub text_primary: u32,
    #[serde(with = "hex_color")]
    pub text_secondary: u32,
    #[serde(with = "hex_color")]
    pub text_muted: u32,
    #[serde(with = "hex_color")]
    pub accent: u32,
    #[serde(with = "hex_color")]
    pub play_green: u32,
    #[serde(with = "hex_color")]
    pub status_online: u32,
    #[serde(with = "hex_color")]
    pub status_ingame: u32,
    #[serde(with = "hex_color")]
    pub danger: u32,
}

impl ThemeColors {
    /// Returns the color palette for `COSMIC Dark`.
    pub const fn cosmic_dark() -> Self {
        Self {
            bg_window: 0x1b1e23,
            bg_surface: 0x22262d,
            bg_surface_alt: 0x272c34,
            bg_elevated: 0x2d333d,
            bg_input: 0x16191e,
            bg_sidebar: 0x1e2228,
            bg_topbar: 0x171a1f,
            text_primary: 0xe4e8ee,
            text_secondary: 0x9aa4b2,
            text_muted: 0x6c7685,
            accent: 0x2c98f0,
            play_green: 0x5ba32b,
            status_online: 0x57cbde,
            status_ingame: 0x90ba3c,
            danger: 0xd64545,
        }
    }

    /// Returns the color palette for `Qt6 Breeze`.
    pub const fn qt6_breeze() -> Self {
        Self {
            bg_window: 0x202326,
            bg_surface: 0x262a2e,
            bg_surface_alt: 0x2b3035,
            bg_elevated: 0x31363b,
            bg_input: 0x1b1e20,
            bg_sidebar: 0x232629,
            bg_topbar: 0x1c1f22,
            text_primary: 0xeff0f1,
            text_secondary: 0xa1a9b1,
            text_muted: 0x767f88,
            accent: 0x3daee9,
            play_green: 0x27ae60,
            status_online: 0x3daee9,
            status_ingame: 0x78b941,
            danger: 0xd64545,
        }
    }

    /// Returns the color palette for `Steam Classic`.
    pub const fn steam_classic() -> Self {
        Self {
            bg_window: 0x1b2838,
            bg_surface: 0x212b38,
            bg_surface_alt: 0x263241,
            bg_elevated: 0x2a3748,
            bg_input: 0x151e29,
            bg_sidebar: 0x1d2530,
            bg_topbar: 0x171a21,
            text_primary: 0xdcdedf,
            text_secondary: 0x8b929a,
            text_muted: 0x626c78,
            accent: 0x1a9fff,
            play_green: 0x5ba32b,
            status_online: 0x57cbde,
            status_ingame: 0x90ba3c,
            danger: 0xd64545,
        }
    }

    /// Returns a high-contrast variant of this color palette for accessibility mode.
    pub const fn with_high_contrast(self) -> Self {
        Self {
            bg_window: 0x05070a,
            bg_surface: 0x11151c,
            bg_surface_alt: 0x202836,
            bg_elevated: 0x1b222e,
            bg_input: 0x090c11,
            bg_sidebar: 0x0c1016,
            bg_topbar: 0x040608,
            text_primary: 0xffffff,
            text_secondary: 0xdbe4f0,
            text_muted: 0xa2b2c8,
            accent: 0x4db8ff,
            play_green: 0x62d932,
            status_online: 0x66e3ff,
            status_ingame: 0xa6e244,
            danger: 0xff5a5a,
        }
    }
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::cosmic_dark()
    }
}

/// Complete theme definition combining metadata and semantic color tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub id: ThemeId,
    pub colors: ThemeColors,
}

impl Theme {
    /// Returns the built-in `COSMIC Dark` theme.
    pub fn cosmic_dark() -> Self {
        Self {
            name: "COSMIC Dark".to_string(),
            id: ThemeId::CosmicDark,
            colors: ThemeColors::cosmic_dark(),
        }
    }

    /// Returns the built-in `Qt6 Breeze` theme.
    pub fn qt6_breeze() -> Self {
        Self {
            name: "Qt6 Breeze".to_string(),
            id: ThemeId::Qt6Breeze,
            colors: ThemeColors::qt6_breeze(),
        }
    }

    /// Returns the built-in `Steam Classic` theme.
    pub fn steam_classic() -> Self {
        Self {
            name: "Steam Classic".to_string(),
            id: ThemeId::SteamClassic,
            colors: ThemeColors::steam_classic(),
        }
    }

    /// Parses a theme definition from a TOML string.
    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(s)
    }

    /// Loads a theme from a TOML file, falling back to `COSMIC Dark` if reading or parsing fails.
    pub fn load_or_default(path: &Path) -> Self {
        let contents = match std::fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(err) => {
                tracing::warn!(
                    path = %path.display(),
                    error = %err,
                    "failed to read theme file, falling back to COSMIC Dark"
                );
                return Self::cosmic_dark();
            }
        };

        match Self::from_toml_str(&contents) {
            Ok(theme) => theme,
            Err(err) => {
                tracing::warn!(
                    path = %path.display(),
                    error = %err,
                    "failed to parse theme TOML, falling back to COSMIC Dark"
                );
                Self::cosmic_dark()
            }
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::cosmic_dark()
    }
}

mod hex_color {
    use serde::{de, Deserializer, Serializer};
    use std::fmt;

    pub fn serialize<S>(value: &u32, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("#{:06x}", value & 0x00ff_ffff))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<u32, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HexColorVisitor;

        impl de::Visitor<'_> for HexColorVisitor {
            type Value = u32;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a 24-bit hex color string like \"#1b1e23\" or integer")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                parse_hex_color(value).map_err(de::Error::custom)
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                if value <= 0x00ff_ffff {
                    u32::try_from(value).map_err(de::Error::custom)
                } else {
                    Err(de::Error::custom(format!(
                        "color integer out of 24-bit RGB range: {value}"
                    )))
                }
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                if (0..=0x00ff_ffff).contains(&value) {
                    u32::try_from(value).map_err(de::Error::custom)
                } else {
                    Err(de::Error::custom(format!(
                        "color integer out of 24-bit RGB range: {value}"
                    )))
                }
            }
        }

        deserializer.deserialize_any(HexColorVisitor)
    }

    fn parse_hex_color(raw: &str) -> Result<u32, String> {
        let trimmed = raw.trim();
        let digits = trimmed
            .strip_prefix('#')
            .or_else(|| trimmed.strip_prefix("0x"))
            .or_else(|| trimmed.strip_prefix("0X"))
            .unwrap_or(trimmed);

        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("invalid hex color \"{raw}\""));
        }

        u32::from_str_radix(digits, 16)
            .map_err(|err| format!("failed to parse hex color \"{raw}\": {err}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_path(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time after unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "vapourust-theme-{label}-{}-{nanos}.toml",
            std::process::id()
        ))
    }

    #[test]
    fn cosmic_dark_matches_design_system_tokens() {
        let theme = Theme::cosmic_dark();
        assert_eq!(theme.id, ThemeId::CosmicDark);
        assert_eq!(theme.name, "COSMIC Dark");
        assert_eq!(theme.colors.bg_window, 0x1b1e23);
        assert_eq!(theme.colors.bg_surface, 0x22262d);
        assert_eq!(theme.colors.bg_surface_alt, 0x272c34);
        assert_eq!(theme.colors.bg_elevated, 0x2d333d);
        assert_eq!(theme.colors.bg_input, 0x16191e);
        assert_eq!(theme.colors.bg_sidebar, 0x1e2228);
        assert_eq!(theme.colors.bg_topbar, 0x171a1f);
        assert_eq!(theme.colors.text_primary, 0xe4e8ee);
        assert_eq!(theme.colors.text_secondary, 0x9aa4b2);
        assert_eq!(theme.colors.text_muted, 0x6c7685);
        assert_eq!(theme.colors.accent, 0x2c98f0);
        assert_eq!(theme.colors.play_green, 0x5ba32b);
        assert_eq!(theme.colors.status_online, 0x57cbde);
        assert_eq!(theme.colors.status_ingame, 0x90ba3c);
        assert_eq!(theme.colors.danger, 0xd64545);
    }

    #[test]
    fn builtin_themes_are_distinct_and_populated() {
        let cosmic = Theme::cosmic_dark();
        let breeze = Theme::qt6_breeze();
        let classic = Theme::steam_classic();

        assert_eq!(breeze.id, ThemeId::Qt6Breeze);
        assert_eq!(breeze.name, "Qt6 Breeze");
        assert_eq!(breeze.colors.bg_window, 0x202326);
        assert_eq!(breeze.colors.accent, 0x3daee9);
        assert_eq!(breeze.colors.play_green, 0x27ae60);

        assert_eq!(classic.id, ThemeId::SteamClassic);
        assert_eq!(classic.name, "Steam Classic");
        assert_eq!(classic.colors.bg_window, 0x1b2838);
        assert_eq!(classic.colors.bg_topbar, 0x171a21);
        assert_eq!(classic.colors.accent, 0x1a9fff);

        assert_ne!(cosmic, breeze);
        assert_ne!(cosmic, classic);
        assert_ne!(breeze, classic);
    }

    #[test]
    fn toml_roundtrip_builtin_and_custom() {
        for builtin in [
            Theme::cosmic_dark(),
            Theme::qt6_breeze(),
            Theme::steam_classic(),
        ] {
            let serialized = toml::to_string(&builtin).expect("serialize builtin theme");
            let parsed = Theme::from_toml_str(&serialized).expect("deserialize builtin theme");
            assert_eq!(parsed, builtin);
        }

        let custom = Theme {
            id: ThemeId::Custom("nord".to_string()),
            name: "Nord".to_string(),
            colors: ThemeColors {
                bg_window: 0x2e3440,
                accent: 0x88c0d0,
                ..ThemeColors::cosmic_dark()
            },
        };
        let serialized = toml::to_string(&custom).expect("serialize custom theme");
        let parsed = Theme::from_toml_str(&serialized).expect("deserialize custom theme");
        assert_eq!(parsed, custom);
    }

    #[test]
    fn from_toml_str_accepts_hex_strings_and_integers() {
        let raw = r##"
id = { Custom = "slate" }
name = "Slate"

[colors]
bg_window = "#112233"
bg_surface = "0x223344"
bg_surface_alt = 0x334455
bg_elevated = "#445566"
bg_input = "#101010"
bg_sidebar = "#151515"
bg_topbar = "#121212"
text_primary = "#ffffff"
text_secondary = "#cccccc"
text_muted = "#888888"
accent = "#2c98f0"
play_green = "#5ba32b"
status_online = "#57cbde"
status_ingame = "#90ba3c"
danger = "#d64545"
"##;

        let theme = Theme::from_toml_str(raw).expect("parse mixed hex/int TOML");
        assert_eq!(theme.id, ThemeId::Custom("slate".to_string()));
        assert_eq!(theme.name, "Slate");
        assert_eq!(theme.colors.bg_window, 0x112233);
        assert_eq!(theme.colors.bg_surface, 0x223344);
        assert_eq!(theme.colors.bg_surface_alt, 0x334455);
    }

    #[test]
    fn invalid_toml_errors_and_load_or_default_falls_back() {
        assert!(Theme::from_toml_str("not = [valid").is_err());

        let bad_hex = r##"
id = "CosmicDark"
name = "Broken"

[colors]
bg_window = "#nothex"
bg_surface = "#22262d"
bg_surface_alt = "#272c34"
bg_elevated = "#2d333d"
bg_input = "#16191e"
bg_sidebar = "#1e2228"
bg_topbar = "#171a1f"
text_primary = "#e4e8ee"
text_secondary = "#9aa4b2"
text_muted = "#6c7685"
accent = "#2c98f0"
play_green = "#5ba32b"
status_online = "#57cbde"
status_ingame = "#90ba3c"
danger = "#d64545"
"##;
        assert!(Theme::from_toml_str(bad_hex).is_err());

        let missing_path = unique_temp_path("missing");
        assert_eq!(Theme::load_or_default(&missing_path), Theme::cosmic_dark());

        let invalid_path = unique_temp_path("invalid");
        std::fs::write(&invalid_path, "invalid = [toml").expect("write invalid theme file");
        let fallback = Theme::load_or_default(&invalid_path);
        let _ = std::fs::remove_file(&invalid_path);
        assert_eq!(fallback, Theme::cosmic_dark());

        let valid_path = unique_temp_path("valid");
        let expected = Theme::steam_classic();
        let serialized = toml::to_string(&expected).expect("serialize steam classic");
        std::fs::write(&valid_path, serialized).expect("write valid theme file");
        let loaded = Theme::load_or_default(&valid_path);
        let _ = std::fs::remove_file(&valid_path);
        assert_eq!(loaded, expected);
    }
}
