//! Settings view with section sidebar and per-section content panels.

use crate::components::{
    bento_tile, btn_secondary, continuous_slider, drive_pill, segmented_bar, segmented_control,
    toggle_switch,
};
use crate::theme::{ThemeColors, ThemeId};
use gpui::{div, prelude::*, px, rgb, Div, SharedString};

/// Active settings sections in vapourust (omits Broadcast, Voice, Music, Game Recording).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsSection {
    #[default]
    Account,
    FriendsAndChat,
    Security,
    Interface,
    Library,
    Downloads,
    Storage,
    InGame,
    Accessibility,
    Controller,
}

impl SettingsSection {
    /// Ordered list of all active settings sections.
    pub const ALL: [SettingsSection; 10] = [
        SettingsSection::Account,
        SettingsSection::FriendsAndChat,
        SettingsSection::Security,
        SettingsSection::Interface,
        SettingsSection::Library,
        SettingsSection::Downloads,
        SettingsSection::Storage,
        SettingsSection::InGame,
        SettingsSection::Accessibility,
        SettingsSection::Controller,
    ];

    /// Human-readable sidebar label for the section.
    pub const fn label(&self) -> &'static str {
        match self {
            SettingsSection::Account => "Account",
            SettingsSection::FriendsAndChat => "Friends & Chat",
            SettingsSection::Security => "Security",
            SettingsSection::Interface => "Interface",
            SettingsSection::Library => "Library",
            SettingsSection::Downloads => "Downloads",
            SettingsSection::Storage => "Storage",
            SettingsSection::InGame => "In-Game",
            SettingsSection::Accessibility => "Accessibility",
            SettingsSection::Controller => "Controller",
        }
    }
}

/// Storage drive summary displayed in the Storage settings section.
#[derive(Debug, Clone, PartialEq)]
pub struct DriveInfo {
    pub label: String,
    pub used_label: String,
    pub used_ratio: f32,
    pub app_count: usize,
}

/// UI state for the Settings view.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsState {
    pub active_section: SettingsSection,
    pub active_theme: ThemeId,
    pub append_nicknames: bool,
    pub chat_font_size_idx: usize,
    pub ui_scale_0_to_1: f32,
    pub high_contrast: bool,
    pub reduce_motion: bool,
    pub fps_corner: usize,
    pub selected_drive: usize,
    pub drives: Vec<DriveInfo>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            active_section: SettingsSection::Account,
            active_theme: ThemeId::CosmicDark,
            append_nicknames: true,
            chat_font_size_idx: 1,
            ui_scale_0_to_1: 0.5,
            high_contrast: false,
            reduce_motion: false,
            fps_corner: 0,
            selected_drive: 0,
            drives: vec![
                DriveInfo {
                    label: "NVMe0 (/home)".to_string(),
                    used_label: "412 GB / 1 TB".to_string(),
                    used_ratio: 0.41,
                    app_count: 18,
                },
                DriveInfo {
                    label: "SSD1 (/mnt/games)".to_string(),
                    used_label: "1.2 TB / 2 TB".to_string(),
                    used_ratio: 0.60,
                    app_count: 42,
                },
            ],
        }
    }
}

/// Renders the full Settings view with a left section sidebar and right content panel.
pub fn render_settings(state: &SettingsState, colors: &ThemeColors) -> Div {
    let mut sidebar = div()
        .w(px(220.0))
        .h_full()
        .p(px(12.0))
        .bg(rgb(colors.bg_sidebar))
        .border_r_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .px(px(12.0))
                .py(px(8.0))
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_muted))
                .child("SETTINGS"),
        );

    for (idx, section) in SettingsSection::ALL.iter().enumerate() {
        let is_active = *section == state.active_section;
        let bg_col = if is_active {
            colors.bg_elevated
        } else {
            colors.bg_sidebar
        };
        let text_col = if is_active {
            colors.text_primary
        } else {
            colors.text_secondary
        };

        let item = div()
            .id(("settings-nav", idx))
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(6.0))
            .bg(rgb(bg_col))
            .text_sm()
            .font_weight(if is_active {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .text_color(rgb(text_col))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.bg_surface)))
            .child(section.label());

        sidebar = sidebar.child(item);
    }

    let content = match state.active_section {
        SettingsSection::Account => render_account(colors),
        SettingsSection::FriendsAndChat => render_friends_and_chat(state, colors),
        SettingsSection::Security => render_security(colors),
        SettingsSection::Interface => render_interface(state, colors),
        SettingsSection::Library => render_placeholder(
            "Library",
            "Configure library display density, low-bandwidth mode, and community content.",
            colors,
        ),
        SettingsSection::Downloads => render_placeholder(
            "Downloads",
            "Manage download region, bandwidth limits, and shader pre-caching.",
            colors,
        ),
        SettingsSection::Storage => render_storage(state, colors),
        SettingsSection::InGame => render_in_game(state, colors),
        SettingsSection::Accessibility => render_accessibility(state, colors),
        SettingsSection::Controller => render_placeholder(
            "Controller",
            "Configure Steam Input, rumble preferences, and desktop layouts.",
            colors,
        ),
    };

    div()
        .w_full()
        .h_full()
        .bg(rgb(colors.bg_window))
        .flex()
        .flex_row()
        .child(sidebar)
        .child(div().flex_1().h_full().p(px(24.0)).child(content))
}

fn section_header(title: &'static str, colors: &ThemeColors) -> Div {
    div()
        .text_xl()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(colors.text_primary))
        .child(title)
}

fn info_row(label: &'static str, value: &'static str, colors: &ThemeColors) -> Div {
    div()
        .w_full()
        .px(px(16.0))
        .py(px(12.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .justify_between()
        .items_center()
        .child(
            div()
                .text_sm()
                .text_color(rgb(colors.text_secondary))
                .child(label),
        )
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(colors.text_primary))
                .child(value),
        )
}

fn render_account(colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Account", colors))
        // Profile header
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(48.0))
                                .h(px(48.0))
                                .rounded(px(6.0))
                                .bg(rgb(colors.bg_elevated))
                                .border_1()
                                .border_color(rgb(colors.status_online)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_base()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(rgb(colors.text_primary))
                                        .child("dasher"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(colors.status_online))
                                        .child("Online"),
                                ),
                        ),
                )
                .child(btn_secondary(
                    "account-view-profile",
                    "View Profile",
                    colors,
                )),
        )
        // 3 horizontal bento tiles
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(div().flex_1().child(bento_tile(
                    "bento-add-funds",
                    "Add Funds",
                    "Manage wallet balance",
                    colors,
                )))
                .child(div().flex_1().child(bento_tile(
                    "bento-privacy",
                    "Privacy Settings",
                    "Profile and game visibility",
                    colors,
                )))
                .child(div().flex_1().child(bento_tile(
                    "bento-details",
                    "Account Details",
                    "Licenses and purchase history",
                    colors,
                ))),
        )
        // Account metadata rows
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(info_row("Friend Code", "000000000", colors))
                .child(info_row("Email Address", "dasher@example.invalid", colors))
                .child(info_row("VAC Status", "No VAC Bans on account", colors)),
        )
}

fn render_friends_and_chat(state: &SettingsState, colors: &ThemeColors) -> Div {
    let preview_name = if state.append_nicknames {
        "Example Friend (Nickname)"
    } else {
        "Example Friend"
    };

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Friends & Chat", colors))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(colors.text_primary))
                                .child("Append nicknames to friends' names"),
                        )
                        .child(toggle_switch(
                            "toggle-append-nicknames",
                            state.append_nicknames,
                            colors,
                        )),
                )
                // Inline preview
                .child(
                    div()
                        .p(px(12.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.bg_input))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(32.0))
                                .h(px(32.0))
                                .rounded(px(4.0))
                                .bg(rgb(colors.bg_elevated))
                                .border_1()
                                .border_color(rgb(colors.status_online)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(rgb(colors.text_primary))
                                        .child(preview_name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(colors.status_online))
                                        .child("Online"),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(colors.text_primary))
                        .child("Chat Font Size"),
                )
                .child(segmented_control(
                    "chat-font-size",
                    &["Small", "Default", "Large"],
                    state.chat_font_size_idx,
                    colors,
                )),
        )
}

fn render_security(colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Security", colors))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(6.0))
                                .bg(rgb(colors.play_green))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(colors.bg_window))
                                .child("SG"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(rgb(colors.text_primary))
                                        .child("Steam Guard"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(colors.play_green))
                                        .child("Protected by Steam Guard Mobile Authenticator"),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(btn_secondary(
                    "security-backup-codes",
                    "Backup Steam Guard Codes",
                    colors,
                ))
                .child(btn_secondary(
                    "security-deauthorize",
                    "Deauthorize All Devices",
                    colors,
                )),
        )
}

fn render_interface(state: &SettingsState, colors: &ThemeColors) -> Div {
    let themes = [
        (
            ThemeId::CosmicDark,
            "COSMIC Dark",
            ThemeColors::cosmic_dark(),
        ),
        (ThemeId::Qt6Breeze, "Qt6 Breeze", ThemeColors::qt6_breeze()),
        (
            ThemeId::SteamClassic,
            "Steam Classic",
            ThemeColors::steam_classic(),
        ),
    ];

    let mut row = div().w_full().flex().flex_row().gap(px(12.0));
    for (idx, (id, name, preview)) in themes.into_iter().enumerate() {
        let is_selected = state.active_theme == id;
        let border_col = if is_selected {
            colors.accent
        } else {
            colors.bg_surface_alt
        };

        let card = div()
            .id(("theme-swatch", idx))
            .flex_1()
            .p(px(12.0))
            .rounded(px(8.0))
            .bg(rgb(colors.bg_surface))
            .border_1()
            .border_color(rgb(border_col))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .cursor_pointer()
            .child(
                div()
                    .w_full()
                    .h(px(64.0))
                    .rounded(px(4.0))
                    .bg(rgb(preview.bg_window))
                    .border_1()
                    .border_color(rgb(preview.bg_surface_alt))
                    .p(px(8.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .w(px(48.0))
                            .h(px(6.0))
                            .rounded(px(3.0))
                            .bg(rgb(preview.accent)),
                    )
                    .child(
                        div()
                            .w(px(80.0))
                            .h(px(6.0))
                            .rounded(px(3.0))
                            .bg(rgb(preview.text_secondary)),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.text_primary))
                    .child(name),
            );

        row = row.child(card);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Interface", colors))
        .child(row)
}

fn render_in_game(state: &SettingsState, colors: &ThemeColors) -> Div {
    let corners = ["Top-Left", "Top-Right", "Bottom-Left", "Bottom-Right"];

    let mut grid = div()
        .w(px(280.0))
        .h(px(160.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_input))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .justify_between();

    let top_row = div()
        .w_full()
        .flex()
        .flex_row()
        .justify_between()
        .child(fps_corner_btn(0, corners[0], state.fps_corner == 0, colors))
        .child(fps_corner_btn(1, corners[1], state.fps_corner == 1, colors));

    let bottom_row = div()
        .w_full()
        .flex()
        .flex_row()
        .justify_between()
        .child(fps_corner_btn(2, corners[2], state.fps_corner == 2, colors))
        .child(fps_corner_btn(3, corners[3], state.fps_corner == 3, colors));

    grid = grid.child(top_row).child(bottom_row);

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("In-Game", colors))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child("In-Game FPS Counter Position"),
                )
                .child(grid),
        )
}

fn fps_corner_btn(
    idx: usize,
    label: &'static str,
    selected: bool,
    colors: &ThemeColors,
) -> gpui::Stateful<Div> {
    let bg_col = if selected {
        colors.accent
    } else {
        colors.bg_elevated
    };
    let text_col = if selected {
        colors.bg_window
    } else {
        colors.text_secondary
    };

    div()
        .id(("fps-corner", idx))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(4.0))
        .bg(rgb(bg_col))
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(text_col))
        .cursor_pointer()
        .child(label)
}

fn render_storage(state: &SettingsState, colors: &ThemeColors) -> Div {
    let mut pills = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (idx, drive) in state.drives.iter().enumerate() {
        pills = pills.child(drive_pill(
            ("drive-pill", idx),
            SharedString::from(drive.label.clone()),
            SharedString::from(drive.used_label.clone()),
            idx == state.selected_drive,
            colors,
        ));
    }

    let selected = state.drives.get(state.selected_drive);
    let used_ratio = selected.map(|d| d.used_ratio).unwrap_or(0.0);
    let games_ratio = (used_ratio * 0.75).clamp(0.0, 1.0);
    let other_ratio = (used_ratio - games_ratio).clamp(0.0, 1.0);

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Storage", colors))
        .child(pills)
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(segmented_bar(
                    &[
                        (colors.accent, games_ratio),
                        (colors.text_muted, other_ratio),
                    ],
                    colors,
                ))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.text_secondary))
                        .child(
                            selected
                                .map(|d| format!("{} installed apps on {}", d.app_count, d.label))
                                .unwrap_or_else(|| "No drive selected".to_string()),
                        ),
                ),
        )
}

fn render_accessibility(state: &SettingsState, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Accessibility", colors))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child("UI Scale"),
                )
                .child(continuous_slider(
                    "accessibility-ui-scale",
                    state.ui_scale_0_to_1,
                    0.5,
                    "SMALLER TEXT",
                    "LARGER TEXT",
                    colors,
                )),
        )
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(colors.text_primary))
                                .child("High Contrast Mode"),
                        )
                        .child(toggle_switch(
                            "toggle-high-contrast",
                            state.high_contrast,
                            colors,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(colors.text_primary))
                                .child("Reduce Motion"),
                        )
                        .child(toggle_switch(
                            "toggle-reduce-motion",
                            state.reduce_motion,
                            colors,
                        )),
                ),
        )
}

fn render_placeholder(title: &'static str, description: &'static str, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(section_header(title, colors))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_sm()
                .text_color(rgb(colors.text_secondary))
                .child(description),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_sections_omit_deprecated_tabs() {
        assert_eq!(SettingsSection::ALL.len(), 10);
        let labels: Vec<&str> = SettingsSection::ALL.iter().map(|s| s.label()).collect();
        for omitted in ["Broadcast", "Voice", "Music", "Game Recording"] {
            assert!(
                !labels.contains(&omitted),
                "omitted section {omitted} must not be present"
            );
        }
    }

    #[test]
    fn default_settings_state_values() {
        let state = SettingsState::default();
        assert_eq!(state.active_section, SettingsSection::Account);
        assert_eq!(state.active_theme, ThemeId::CosmicDark);
        assert!(state.append_nicknames);
        assert_eq!(state.chat_font_size_idx, 1);
        assert!((state.ui_scale_0_to_1 - 0.5).abs() < f32::EPSILON);
        assert!(!state.high_contrast);
        assert!(!state.reduce_motion);
        assert_eq!(state.fps_corner, 0);
        assert_eq!(state.selected_drive, 0);
        assert_eq!(state.drives.len(), 2);
    }
}
