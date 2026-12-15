//! Linux controller detection and SVG button glyph rendering.

use gpui::{svg, Styled as _, Svg};
use std::path::Path;

/// Detects connected gamepads/joysticks from `/dev/input/js*` and `/dev/input/by-id/*-joystick`.
pub fn detect_connected_controllers() -> Vec<String> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/dev/input") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("js") && name[2..].chars().all(|c| c.is_ascii_digit()) {
                found.push(format!("/dev/input/{name}"));
            }
        }
    }
    if found.is_empty() {
        let by_id = Path::new("/dev/input/by-id");
        if let Ok(entries) = std::fs::read_dir(by_id) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with("-joystick") || name.ends_with("-event-joystick") {
                    found.push(name);
                }
            }
        }
    }
    found.sort();
    found
}

/// Returns `true` when at least one controller is connected on this Linux host.
pub fn has_connected_controller() -> bool {
    !detect_connected_controllers().is_empty()
}

/// Steam Deck / standard controller button glyphs rendered as crisp SVGs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControllerGlyph {
    Steam,
    QuickAccess,
    L1,
    R1,
    A,
    B,
    X,
    Y,
    Options,
    View,
}

impl ControllerGlyph {
    /// All supported controller glyphs.
    pub const ALL: [Self; 10] = [
        Self::Steam,
        Self::QuickAccess,
        Self::L1,
        Self::R1,
        Self::A,
        Self::B,
        Self::X,
        Self::Y,
        Self::Options,
        Self::View,
    ];

    /// Inline SVG markup for the glyph (`viewBox="0 0 24 24"` or `"0 0 40 24"` for wide pills).
    pub const fn svg(self) -> &'static str {
        match self {
            Self::Steam => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 24" fill="none"><rect x="1" y="2" width="46" height="20" rx="10" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.6"/><text x="24" y="15.5" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="9.5" font-weight="700" fill="currentColor">STEAM</text></svg>"#
            }
            Self::QuickAccess => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.6"/><circle cx="7.5" cy="12" r="1.4" fill="currentColor"/><circle cx="12" cy="12" r="1.4" fill="currentColor"/><circle cx="16.5" cy="12" r="1.4" fill="currentColor"/></svg>"#
            }
            Self::L1 => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 34 24" fill="none"><path d="M3 15C3 8.5 7.5 4 15 4H30C31.1 4 32 4.9 32 6V18C32 19.1 31.1 20 30 20H5C3.9 20 3 19.1 3 18V15Z" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.6"/><text x="17.5" y="15.5" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="10" font-weight="700" fill="currentColor">L1</text></svg>"#
            }
            Self::R1 => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 34 24" fill="none"><path d="M2 6C2 4.9 2.9 4 4 4H19C26.5 4 31 8.5 31 15V18C31 19.1 30.1 20 29 20H4C2.9 20 2 19.1 2 18V6Z" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.6"/><text x="16.5" y="15.5" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="10" font-weight="700" fill="currentColor">R1</text></svg>"#
            }
            Self::A => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.6"/><text x="12" y="16" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="11.5" font-weight="700" fill="currentColor">A</text></svg>"#
            }
            Self::B => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.6"/><text x="12" y="16" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="11.5" font-weight="700" fill="currentColor">B</text></svg>"#
            }
            Self::X => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.6"/><text x="12" y="16" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="11.5" font-weight="700" fill="currentColor">X</text></svg>"#
            }
            Self::Y => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.6"/><text x="12" y="16" text-anchor="middle" font-family="Noto Sans, sans-serif" font-size="11.5" font-weight="700" fill="currentColor">Y</text></svg>"#
            }
            Self::Options => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.6"/><line x1="7.5" y1="8.5" x2="16.5" y2="8.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="7.5" y1="12" x2="16.5" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="7.5" y1="15.5" x2="16.5" y2="15.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg>"#
            }
            Self::View => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="10" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.6"/><rect x="7" y="9" width="6.5" height="5" rx="1" stroke="currentColor" stroke-width="1.4"/><rect x="10.5" y="10.5" width="6.5" height="5" rx="1" fill="currentColor" fill-opacity="0.25" stroke="currentColor" stroke-width="1.4"/></svg>"#
            }
        }
    }

    /// Default `(width, height)` in pixels for this glyph.
    pub const fn default_size(self) -> (f32, f32) {
        match self {
            Self::Steam => (44.0, 22.0),
            Self::L1 | Self::R1 => (32.0, 22.0),
            _ => (22.0, 22.0),
        }
    }
}

/// Renders a [`ControllerGlyph`] as a GPUI SVG element tinted with `color`.
pub fn controller_glyph_svg(glyph: ControllerGlyph, color: u32) -> Svg {
    let (w, h) = glyph.default_size();
    svg()
        .data(glyph.svg().as_bytes())
        .w(gpui::px(w))
        .h(gpui::px(h))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_controller_glyphs_have_valid_svg() {
        for glyph in ControllerGlyph::ALL {
            let markup = glyph.svg();
            assert!(markup.starts_with("<svg"));
            assert!(markup.ends_with("</svg>"));
        }
    }

    #[test]
    fn detect_controllers_does_not_panic() {
        let _ = detect_connected_controllers();
    }
}
