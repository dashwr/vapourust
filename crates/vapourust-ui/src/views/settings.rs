//! Settings view with section sidebar and per-section content panels.

use crate::actions::{OnAction, UiAction};
use crate::components::{
    btn_secondary, continuous_slider, drive_pill, segmented_bar, toggle_switch,
};
use crate::icons::{icon_svg, IconId};
use crate::menus::MenuAction;
use crate::theme::{ThemeColors, ThemeId};
use gpui::{
    div, ease_out_quint, prelude::*, px, rgb, Animation, AnimationExt as _, Div, SharedString,
};
use std::time::Duration;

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

    /// Lucide icon for the settings sidebar entry.
    pub const fn icon(&self) -> IconId {
        match self {
            SettingsSection::Account => IconId::SteamAvatarDefault,
            SettingsSection::FriendsAndChat => IconId::Users,
            SettingsSection::Security => IconId::ShieldCheck,
            SettingsSection::Interface => IconId::Monitor,
            SettingsSection::Library => IconId::Library,
            SettingsSection::Downloads => IconId::Download,
            SettingsSection::Storage => IconId::HardDrive,
            SettingsSection::InGame => IconId::Zap,
            SettingsSection::Accessibility => IconId::SlidersHorizontal,
            SettingsSection::Controller => IconId::Gamepad,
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
    pub ui_sounds_enabled: bool,
    pub preview_controller_glyphs: bool,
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
            ui_sounds_enabled: true,
            preview_controller_glyphs: false,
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
pub fn render_settings(state: &SettingsState, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_close = on_action.clone();
    let close_btn = div()
        .id("settings-close")
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_close(UiAction::CloseSettings, win, cx);
        })
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .child(icon_svg(IconId::X, 12.0, colors.text_secondary))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child("Close"),
        );

    let mut sidebar = div()
        .w(px(230.0))
        .h_full()
        .p(px(14.0))
        .bg(rgb(colors.bg_sidebar))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .px(px(8.0))
                .py(px(6.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(colors.text_muted))
                        .child("SETTINGS"),
                )
                .child(close_btn),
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
        let sec = *section;
        let on_sec = on_action.clone();

        let item = div()
            .id(("settings-nav", idx))
            .px(px(12.0))
            .py(px(9.0))
            .rounded(px(8.0))
            .bg(rgb(bg_col))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .text_sm()
            .font_weight(if is_active {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .text_color(rgb(text_col))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.bg_surface)))
            .on_click(move |_ev, win, cx| {
                on_sec(UiAction::SetSettingsSection(sec), win, cx);
            })
            .child(icon_svg(section.icon(), 16.0, text_col))
            .child(section.label());

        sidebar = sidebar.child(item);
    }

    let content = match state.active_section {
        SettingsSection::Account => render_account(colors, on_action),
        SettingsSection::FriendsAndChat => render_friends_and_chat(state, colors, on_action),
        SettingsSection::Security => render_security(colors),
        SettingsSection::Interface => render_interface(state, colors, on_action),
        SettingsSection::Library => render_library(colors, on_action),
        SettingsSection::Downloads => render_downloads(colors),
        SettingsSection::Storage => render_storage(state, colors, on_action),
        SettingsSection::InGame => render_in_game(state, colors, on_action),
        SettingsSection::Accessibility => render_accessibility(state, colors, on_action),
        SettingsSection::Controller => render_controller(state, colors, on_action),
    };

    let section_idx = SettingsSection::ALL
        .iter()
        .position(|s| *s == state.active_section)
        .unwrap_or(0) as u64;

    let anim_ms = if state.reduce_motion { 0 } else { 170 };
    let slide_px = if state.reduce_motion { 0.0 } else { 10.0 };

    div()
        .relative()
        .w_full()
        .h_full()
        .bg(rgb(colors.bg_window))
        .overflow_hidden()
        .flex()
        .flex_row()
        .child(
            gpui::img(crate::icons::holo_bg_image())
                .absolute()
                .inset_0()
                .w_full()
                .h_full()
                .object_fit(gpui::ObjectFit::Cover),
        )
        .child(sidebar)
        .child(
            div()
                .id("settings-content-scroll")
                .flex_1()
                .h_full()
                .overflow_y_scroll()
                .p(px(24.0))
                .child(div().w_full().child(content).with_animation(
                    ("settings-section-transition", section_idx),
                    Animation::new(Duration::from_millis(anim_ms)).with_easing(ease_out_quint()),
                    move |el, delta| el.opacity(delta).mt(px((1.0 - delta) * slide_px)),
                )),
        )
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

fn unimplemented_bento_tile(
    icon: IconId,
    title: &'static str,
    subtitle: &'static str,
    colors: &ThemeColors,
) -> Div {
    div()
        .p(px(16.0))
        .rounded(px(10.0))
        .bg(rgb(colors.bg_surface))
        .opacity(0.45)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(icon_svg(icon, 22.0, colors.text_muted))
                .child(icon_svg(IconId::AlertTriangle, 14.0, colors.text_muted)),
        )
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_muted))
                .child(title),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(subtitle),
        )
}

fn render_account(colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_profile = on_action.clone();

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
                                .border_color(rgb(colors.status_online))
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_svg(
                                    IconId::SteamAvatarDefault,
                                    44.0,
                                    colors.text_secondary,
                                )),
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
                .child(
                    btn_secondary("account-view-profile", "View Profile", colors).on_click(
                        move |_ev, win, cx| {
                            on_profile(
                                UiAction::ExecuteMenuAction(MenuAction::OpenProfile),
                                win,
                                cx,
                            );
                        },
                    ),
                ),
        )
        // 3 horizontal bento tiles
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(div().flex_1().child(unimplemented_bento_tile(
                    IconId::CreditCard,
                    "Add Funds",
                    "Manage wallet balance",
                    colors,
                )))
                .child(div().flex_1().child(unimplemented_bento_tile(
                    IconId::EyeOff,
                    "Privacy Settings",
                    "Profile and game visibility",
                    colors,
                )))
                .child(div().flex_1().child(unimplemented_bento_tile(
                    IconId::Pencil,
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

fn render_friends_and_chat(
    state: &SettingsState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let preview_name = if state.append_nicknames {
        "Example Friend (Nickname)"
    } else {
        "Example Friend"
    };
    let on_nicknames = on_action.clone();

    let font_options = ["Small", "Default", "Large"];
    let mut font_segments = div()
        .id("chat-font-size")
        .p(px(4.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_input))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .gap(px(4.0));

    for (idx, option) in font_options.iter().enumerate() {
        let is_selected = idx == state.chat_font_size_idx;
        let on_seg = on_action.clone();
        let segment = div()
            .id(("chat-font-size-seg", idx))
            .px(px(12.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .text_xs()
            .font_weight(if is_selected {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .bg(rgb(if is_selected {
                colors.bg_elevated
            } else {
                colors.bg_input
            }))
            .text_color(rgb(if is_selected {
                colors.text_primary
            } else {
                colors.text_secondary
            }))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.bg_surface)))
            .on_click(move |_ev, win, cx| {
                on_seg(UiAction::SetChatFontSize(idx), win, cx);
            })
            .child(SharedString::from((*option).to_string()));
        font_segments = font_segments.child(segment);
    }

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
                        .child(
                            toggle_switch(
                                "toggle-append-nicknames",
                                state.append_nicknames,
                                colors,
                            )
                            .on_click(move |_ev, win, cx| {
                                on_nicknames(UiAction::ToggleAppendNicknames, win, cx);
                            }),
                        ),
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
                                .border_color(rgb(colors.status_online))
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_svg(
                                    IconId::SteamAvatarDefault,
                                    28.0,
                                    colors.text_secondary,
                                )),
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
                .child(font_segments),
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
                                .w(px(36.0))
                                .h(px(36.0))
                                .rounded(px(6.0))
                                .bg(rgb(colors.bg_elevated))
                                .border_1()
                                .border_color(rgb(colors.play_green))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_svg(IconId::ShieldCheck, 20.0, colors.play_green)),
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
                .child(unimplemented_button("Backup Steam Guard Codes", colors))
                .child(unimplemented_button("Deauthorize All Devices", colors)),
        )
}

fn render_interface(state: &SettingsState, colors: &ThemeColors, on_action: &OnAction) -> Div {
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
        let theme_id = id.clone();
        let on_theme = on_action.clone();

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
            .hover(|s| s.bg(rgb(colors.bg_elevated)))
            .on_click(move |_ev, win, cx| {
                on_theme(UiAction::SetTheme(theme_id.clone()), win, cx);
            })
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

    let on_sounds = on_action.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_header("Interface", colors))
        .child(row)
        .child(
            div()
                .p(px(16.0))
                .rounded(px(10.0))
                .bg(rgb(colors.bg_surface))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("UI Sound Effects"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child("Play subtle Steam Deck navigation ticks and chimes."),
                        ),
                )
                .child(
                    toggle_switch("toggle-ui-sounds", state.ui_sounds_enabled, colors).on_click(
                        move |_ev, win, cx| {
                            on_sounds(UiAction::ToggleUiSounds, win, cx);
                        },
                    ),
                ),
        )
}

fn render_controller(state: &SettingsState, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_preview = on_action.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(section_header("Controller", colors))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(10.0))
                .bg(rgb(colors.bg_surface))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("Always Show Controller Glyphs"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child("By default, L1/R1 and bottom controller glyphs are hidden when no gamepad is connected."),
                        ),
                )
                .child(
                    toggle_switch(
                        "toggle-preview-controller-glyphs",
                        state.preview_controller_glyphs,
                        colors,
                    )
                    .on_click(move |_ev, win, cx| {
                        on_preview(UiAction::ToggleControllerGlyphsPreview, win, cx);
                    }),
                ),
        )
        .child(unimplemented_toggle_row(
            "Enable Steam Input for Xbox controllers",
            Some("Use Steam Input configuration for Xbox gamepads."),
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Enable Steam Input for generic controllers",
            None,
            false,
            colors,
        ))
        .child(unimplemented_action_row(
            "PlayStation Controller Support",
            None,
            "Enabled in Games w/o Support",
            colors,
        ))
        .child(unimplemented_action_row(
            "Calibration & Advanced Settings",
            Some("Calibrate joysticks, gyro, and deadzones."),
            "Open",
            colors,
        ))
}

fn render_in_game(state: &SettingsState, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let corners = ["Top-Left", "Top-Right", "Bottom-Left", "Bottom-Right"];

    let mut grid = div()
        .w(px(280.0))
        .h(px(160.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_input))
        .flex()
        .flex_col()
        .justify_between();

    let top_row = div()
        .w_full()
        .flex()
        .flex_row()
        .justify_between()
        .child(fps_corner_btn(
            0,
            corners[0],
            state.fps_corner == 0,
            colors,
            on_action,
        ))
        .child(fps_corner_btn(
            1,
            corners[1],
            state.fps_corner == 1,
            colors,
            on_action,
        ));

    let bottom_row = div()
        .w_full()
        .flex()
        .flex_row()
        .justify_between()
        .child(fps_corner_btn(
            2,
            corners[2],
            state.fps_corner == 2,
            colors,
            on_action,
        ))
        .child(fps_corner_btn(
            3,
            corners[3],
            state.fps_corner == 3,
            colors,
            on_action,
        ));

    grid = grid
        .child(top_row)
        .child(div().w_full().flex().justify_center().child(fps_corner_btn(
            4,
            "Off",
            state.fps_corner == 4,
            colors,
            on_action,
        )))
        .child(bottom_row);

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(section_header("In-Game", colors))
        .child(unimplemented_toggle_row(
            "Enable the Steam Overlay while in-game",
            None,
            true,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Show toolbar as list view",
            None,
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Restore my previous browser tabs when starting a game",
            None,
            true,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Use the Big Picture Overlay when using a controller",
            None,
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Scale Steam Overlay text and icons to match monitor settings",
            None,
            true,
            colors,
        ))
        .child(unimplemented_action_row(
            "Overlay shortcut key(s)",
            None,
            "Shift+Tab",
            colors,
        ))
        .child(unimplemented_action_row(
            "Web browser home page",
            None,
            "https://store.steampowered.com",
            colors,
        ))
        .child(unimplemented_action_row(
            "Delete Web Browser Data",
            Some("Delete all Steam browser cached files, cookies, and history?"),
            "Delete",
            colors,
        ))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(10.0))
                .bg(rgb(colors.bg_surface))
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
    on_action: &OnAction,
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
    let on_corner = on_action.clone();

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
        .hover(|s| s.opacity(0.9))
        .on_click(move |_ev, win, cx| {
            on_corner(UiAction::SetFpsCorner(idx), win, cx);
        })
        .child(label)
}

fn render_storage(state: &SettingsState, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let mut pills = div().flex().flex_row().flex_wrap().gap(px(8.0));
    for (idx, drive) in state.drives.iter().enumerate() {
        let on_drive = on_action.clone();
        pills = pills.child(
            drive_pill(
                ("drive-pill", idx),
                SharedString::from(drive.label.clone()),
                SharedString::from(drive.used_label.clone()),
                idx == state.selected_drive,
                colors,
            )
            .on_click(move |_ev, win, cx| {
                on_drive(UiAction::SelectDrive(idx), win, cx);
            }),
        );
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
        .child({
            let on_add = on_action.clone();
            let on_repair = on_action.clone();
            let selected_idx = state.selected_drive;
            div()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(
                    div()
                        .id("storage-add-drive")
                        .px(px(14.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.accent))
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.bg_window))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .on_click(move |_ev, win, cx| {
                            on_add(UiAction::AddStorageDrive, win, cx);
                        })
                        .child("Add Drive"),
                )
                .child(
                    div()
                        .id("storage-repair-folder")
                        .px(px(14.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.bg_surface_alt))
                        .border_1()
                        .border_color(rgb(colors.bg_elevated))
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_elevated)))
                        .on_click(move |_ev, win, cx| {
                            on_repair(UiAction::RepairStorageDrive(selected_idx), win, cx);
                        })
                        .child("Repair Library Folder"),
                )
        })
}

fn render_accessibility(state: &SettingsState, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let dec_scale = (state.ui_scale_0_to_1 - 0.1).clamp(0.0, 1.0);
    let inc_scale = (state.ui_scale_0_to_1 + 0.1).clamp(0.0, 1.0);
    let scale_pct = (80.0 + state.ui_scale_0_to_1 * 40.0).round() as u32;

    let on_dec = on_action.clone();
    let on_reset = on_action.clone();
    let on_inc = on_action.clone();
    let on_hc = on_action.clone();
    let on_rm = on_action.clone();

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
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("UI Scale"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child(SharedString::from(format!("{scale_pct}%"))),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(btn_secondary("ui-scale-dec", "-", colors).on_click(
                            move |_ev, win, cx| {
                                on_dec(UiAction::SetUiScale(dec_scale), win, cx);
                            },
                        ))
                        .child(div().flex_1().child(continuous_slider(
                            "accessibility-ui-scale",
                            state.ui_scale_0_to_1,
                            0.5,
                            "SMALLER TEXT",
                            "LARGER TEXT",
                            colors,
                        )))
                        .child(btn_secondary("ui-scale-inc", "+", colors).on_click(
                            move |_ev, win, cx| {
                                on_inc(UiAction::SetUiScale(inc_scale), win, cx);
                            },
                        ))
                        .child(btn_secondary("ui-scale-reset", "Reset", colors).on_click(
                            move |_ev, win, cx| {
                                on_reset(UiAction::SetUiScale(0.5), win, cx);
                            },
                        )),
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
                        .child(
                            toggle_switch("toggle-high-contrast", state.high_contrast, colors)
                                .on_click(move |_ev, win, cx| {
                                    on_hc(UiAction::ToggleHighContrast, win, cx);
                                }),
                        ),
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
                        .child(
                            toggle_switch("toggle-reduce-motion", state.reduce_motion, colors)
                                .on_click(move |_ev, win, cx| {
                                    on_rm(UiAction::ToggleReduceMotion, win, cx);
                                }),
                        ),
                ),
        )
}

fn render_library(colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_store = on_action.clone();
    let display_sizes = ["Automatic", "Small", "Medium", "Large"];
    let mut size_bar = div()
        .w_full()
        .p(px(4.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_input))
        .opacity(0.45)
        .flex()
        .flex_row()
        .gap(px(4.0));
    for (idx, label) in display_sizes.iter().enumerate() {
        let active = idx == 0;
        size_bar = size_bar.child(
            div()
                .flex_1()
                .py(px(8.0))
                .rounded(px(6.0))
                .bg(rgb(if active {
                    colors.bg_elevated
                } else {
                    colors.bg_input
                }))
                .flex()
                .justify_center()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(*label),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(section_header("Library", colors))
        .child(
            div()
                .p(px(14.0))
                .rounded(px(10.0))
                .bg(rgb(colors.bg_surface))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .opacity(0.55)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(icon_svg(IconId::AlertTriangle, 14.0, colors.text_muted))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_muted))
                                .child("Display size for Library user interface elements"),
                        ),
                )
                .child(size_bar),
        )
        .child(unimplemented_toggle_row(
            "Low Bandwidth Mode",
            Some("Reduces bandwidth use by disabling features like auto-load of community content"),
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Low Performance Mode",
            Some("Improves library performance by disabling certain graphical improvements and transitions"),
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Disable Community Content",
            Some("Prevents the automatic load of community content when viewing game details"),
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Show game icons in the left column",
            None,
            true,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Ready to Play should include streamable games",
            None,
            true,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Show Steam Deck compatibility information in library",
            None,
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Show number of copies in Steam Family library",
            None,
            true,
            colors,
        ))
        .child(
            div()
                .pt(px(4.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(10.0))
                .child(unimplemented_button("Add a Non-Steam Game", colors))
                .child(unimplemented_button("Activate a Product", colors))
                .child(
                    btn_secondary("settings-lib-store", "Browse the Steam Store", colors)
                        .on_click(move |_ev, win, cx| {
                            on_store(UiAction::ExecuteMenuAction(MenuAction::OpenStore), win, cx);
                        }),
                ),
        )
}

fn render_downloads(colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(section_header("Downloads", colors))
        .child(unimplemented_action_row(
            "Download Region",
            Some("Select the closest download server region."),
            "Brazil - Sao Paulo",
            colors,
        ))
        .child(unimplemented_action_row(
            "Clear Download Cache",
            Some("Clearing the download cache can resolve issues downloading or starting apps."),
            "Clear Cache",
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Limit download bandwidth",
            None,
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Allow downloads during gameplay",
            None,
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Throttle downloads while streaming",
            None,
            true,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Display download rates in bits per second",
            None,
            false,
            colors,
        ))
        .child(unimplemented_toggle_row(
            "Enable Shader Pre-caching",
            Some("Download pre-compiled GPU shaders for Vulkan titles."),
            true,
            colors,
        ))
}

fn unimplemented_toggle_row(
    title: &'static str,
    subtitle: Option<&'static str>,
    visual_on: bool,
    colors: &ThemeColors,
) -> Div {
    let mut left = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(div().flex_shrink_0().child(icon_svg(
                    IconId::AlertTriangle,
                    14.0,
                    colors.text_muted,
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(colors.text_muted))
                        .child(title),
                ),
        );

    if let Some(sub) = subtitle {
        left = left.child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(sub),
        );
    }

    let knob_bg = if visual_on {
        colors.text_muted
    } else {
        colors.bg_elevated
    };

    let pill = div()
        .w(px(36.0))
        .h(px(20.0))
        .rounded(px(999.0))
        .p(px(2.0))
        .bg(rgb(colors.bg_input))
        .flex()
        .items_center()
        .justify_start()
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(999.0))
                .bg(rgb(knob_bg)),
        );

    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(10.0))
        .bg(rgb(colors.bg_surface))
        .opacity(0.45)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(left)
        .child(pill)
}

fn unimplemented_action_row(
    title: &'static str,
    subtitle: Option<&'static str>,
    value_label: &'static str,
    colors: &ThemeColors,
) -> Div {
    let mut left = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(div().flex_shrink_0().child(icon_svg(
                    IconId::AlertTriangle,
                    14.0,
                    colors.text_muted,
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(colors.text_muted))
                        .child(title),
                ),
        );

    if let Some(sub) = subtitle {
        left = left.child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(sub),
        );
    }

    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(10.0))
        .bg(rgb(colors.bg_surface))
        .opacity(0.45)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(left)
        .child(
            div()
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_input))
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(value_label),
        )
}

fn unimplemented_button(label: &'static str, colors: &ThemeColors) -> Div {
    div()
        .px(px(14.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .opacity(0.45)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(icon_svg(IconId::AlertTriangle, 13.0, colors.text_muted))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(colors.text_muted))
                .child(label),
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
