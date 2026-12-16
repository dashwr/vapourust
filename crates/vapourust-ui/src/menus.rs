use crate::actions::{OnAction, UiAction};
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;
use gpui::{
    div, ease_out_quint, prelude::*, px, rgb, Animation, AnimationExt as _, Div, SharedString,
};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuId {
    Steam,
    View,
    Friends,
    Games,
    Help,
    UserStatus,
    GameContext,
    Attachment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    OpenSettings,
    SwitchToDeckMode,
    OpenLogin,
    ExitApp,
    OpenLibrary,
    OpenFriends,
    OpenDownloads,
    OpenStore,
    OpenCommunity,
    OpenProfile,
    OpenScreenshots,
    OpenHelp,
    OpenAbout,
    LaunchGame(u32),
    BrowseLocalFiles(u32),
    VerifyGameFiles(u32),
    UninstallGame(u32),
    AddToFavorites(u32),
    RemoveFromFavorites(u32),
    SetUserStatus(String),
    AttachImage,
    AttachScreenshot,
    AttachLink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub action: Option<MenuAction>,
    pub submenu: Vec<MenuItem>,
    pub separator_after: bool,
    pub disabled: bool,
}

impl MenuItem {
    pub fn action(label: impl Into<String>, action: MenuAction) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            action: Some(action),
            submenu: Vec::new(),
            separator_after: false,
            disabled: false,
        }
    }

    pub fn submenu(label: impl Into<String>, submenu: Vec<MenuItem>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            action: None,
            submenu,
            separator_after: false,
            disabled: false,
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_separator(mut self) -> Self {
        self.separator_after = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuState {
    pub active_menu: Option<MenuId>,
    pub active_submenu: Option<usize>,
    pub context_app_id: Option<u32>,
    pub context_is_favorite: bool,
    pub anchor: Option<(i32, i32)>,
    pub open_generation: u64,
}

impl MenuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, menu: MenuId, app_id: Option<u32>) {
        self.active_menu = Some(menu);
        self.active_submenu = None;
        self.context_app_id = app_id;
        self.anchor = None;
        self.open_generation = self.open_generation.wrapping_add(1);
    }

    pub fn open_at(&mut self, menu: MenuId, app_id: Option<u32>, x: f32, y: f32) {
        self.active_menu = Some(menu);
        self.active_submenu = None;
        self.context_app_id = app_id;
        self.anchor = Some((x.round() as i32, y.round() as i32));
        self.open_generation = self.open_generation.wrapping_add(1);
    }

    pub fn close(&mut self) {
        self.active_menu = None;
        self.active_submenu = None;
        self.context_app_id = None;
        self.context_is_favorite = false;
        self.anchor = None;
    }

    pub fn is_open(&self, menu: MenuId) -> bool {
        self.active_menu == Some(menu)
    }

    pub fn items_for(menu: MenuId, app_id: Option<u32>) -> Vec<MenuItem> {
        match menu {
            MenuId::Steam => vec![
                MenuItem::action("Change Account...", MenuAction::OpenLogin),
                MenuItem::action("Go Offline...", MenuAction::SetUserStatus("Offline".into()))
                    .with_separator(),
                MenuItem::action("Settings", MenuAction::OpenSettings).with_shortcut("Ctrl+,"),
                MenuItem::action("Big Picture Mode", MenuAction::SwitchToDeckMode).with_separator(),
                MenuItem::action("Exit", MenuAction::ExitApp).with_shortcut("Ctrl+Q"),
            ],
            MenuId::View => vec![
                MenuItem::action("Library", MenuAction::OpenLibrary),
                MenuItem::action("Store", MenuAction::OpenStore),
                MenuItem::action("Community", MenuAction::OpenCommunity),
                MenuItem::action("Profile", MenuAction::OpenProfile).with_separator(),
                MenuItem::action("Downloads", MenuAction::OpenDownloads),
                MenuItem::action("Screenshots", MenuAction::OpenScreenshots),
            ],
            MenuId::Friends => vec![
                MenuItem::action("View Friends List", MenuAction::OpenFriends).with_separator(),
                MenuItem::action("Online", MenuAction::SetUserStatus("Online".into())),
                MenuItem::action("Away", MenuAction::SetUserStatus("Away".into())),
                MenuItem::action("Invisible", MenuAction::SetUserStatus("Invisible".into())),
                MenuItem::action("Offline", MenuAction::SetUserStatus("Offline".into())),
            ],
            MenuId::Games => vec![
                MenuItem::action("View Games Library", MenuAction::OpenLibrary),
                MenuItem::action("Downloads", MenuAction::OpenDownloads),
            ],
            MenuId::Help => vec![
                MenuItem::action("Steam Support", MenuAction::OpenHelp).with_separator(),
                MenuItem::action("About Vapourust", MenuAction::OpenAbout),
            ],
            MenuId::UserStatus => vec![
                MenuItem::action("Online", MenuAction::SetUserStatus("Online".into())),
                MenuItem::action("Away", MenuAction::SetUserStatus("Away".into())),
                MenuItem::action("Invisible", MenuAction::SetUserStatus("Invisible".into())),
                MenuItem::action("Offline", MenuAction::SetUserStatus("Offline".into()))
                    .with_separator(),
                MenuItem::action("Switch Account...", MenuAction::OpenLogin),
            ],
            MenuId::GameContext => {
                let id = app_id.unwrap_or(0);
                vec![
                    MenuItem::action("Play", MenuAction::LaunchGame(id)).with_separator(),
                    MenuItem::submenu(
                        "Add to",
                        vec![MenuItem::action(
                            "Favorites",
                            MenuAction::AddToFavorites(id),
                        )],
                    ),
                    MenuItem::submenu(
                        "Remove from",
                        vec![MenuItem::action(
                            "Favorites",
                            MenuAction::RemoveFromFavorites(id),
                        )],
                    )
                    .with_separator(),
                    MenuItem::submenu(
                        "Manage",
                        vec![
                            MenuItem::action(
                                "Browse local files",
                                MenuAction::BrowseLocalFiles(id),
                            ),
                            MenuItem::action(
                                "Verify integrity of game files",
                                MenuAction::VerifyGameFiles(id),
                            ),
                            MenuItem::action("Uninstall", MenuAction::UninstallGame(id)),
                        ],
                    ),
                ]
            }
            MenuId::Attachment => vec![
                MenuItem::action("Upload Image", MenuAction::AttachImage),
                MenuItem::action("Share Screenshot", MenuAction::AttachScreenshot),
                MenuItem::action("Insert Link", MenuAction::AttachLink),
            ],
        }
    }
}

/// Renders an interactive full-window backdrop and positioned flat dropdown panel when a menu is active.
pub fn render_menu_overlay(
    state: &MenuState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Option<Div> {
    let menu_id = state.active_menu?;
    let on_close = on_action.clone();

    if menu_id == MenuId::GameContext {
        let app_id = state.context_app_id.unwrap_or(0);
        let on_close_btn = on_action.clone();
        let fav_option = if state.context_is_favorite {
            (
                "Remove from Favorites",
                MenuAction::RemoveFromFavorites(app_id),
            )
        } else {
            ("Add to Favorites", MenuAction::AddToFavorites(app_id))
        };
        let options: Vec<(&'static str, MenuAction)> = vec![
            ("Play", MenuAction::LaunchGame(app_id)),
            fav_option,
            ("Browse Local Files", MenuAction::BrowseLocalFiles(app_id)),
            ("Verify Game Files", MenuAction::VerifyGameFiles(app_id)),
            ("Uninstall", MenuAction::UninstallGame(app_id)),
        ];

        let mut modal = div()
            .id("game-options-modal")
            .relative()
            .w(px(360.0))
            .rounded(px(12.0))
            .bg(rgb(colors.bg_elevated))
            .overflow_hidden()
            .occlude()
            .flex()
            .flex_col()
            .on_click(|_ev, _win, cx| {
                cx.stop_propagation();
            })
            .child(
                gpui::img(crate::icons::holo_sidebar_image())
                    .absolute()
                    .inset_0()
                    .w_full()
                    .h_full()
                    .object_fit(gpui::ObjectFit::Cover),
            )
            .child(
                div()
                    .px(px(18.0))
                    .py(px(14.0))
                    .border_b_1()
                    .border_color(rgb(colors.bg_surface_alt))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(colors.text_primary))
                            .child("Game Options"),
                    )
                    .child(
                        div()
                            .id("game-options-close")
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(6.0))
                            .bg(rgb(colors.bg_surface))
                            .text_xs()
                            .text_color(rgb(colors.text_secondary))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(colors.bg_surface_alt)))
                            .on_click(move |_ev, win, cx| {
                                cx.stop_propagation();
                                on_close_btn(UiAction::CloseMenu, win, cx);
                            })
                            .child("Close"),
                    ),
            );

        let mut list = div().p(px(10.0)).flex().flex_col().gap(px(4.0));
        for (idx, (label, action)) in options.into_iter().enumerate() {
            let on_opt = on_action.clone();
            list = list.child(
                div()
                    .id(("game-option-row", idx))
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(colors.accent)))
                    .on_click(move |_ev, win, cx| {
                        cx.stop_propagation();
                        on_opt(UiAction::ExecuteMenuAction(action.clone()), win, cx);
                    })
                    .text_sm()
                    .text_color(rgb(colors.text_primary))
                    .child(label),
            );
        }
        modal = modal.child(list);

        let anim_key = state.open_generation;
        return Some(
            div().absolute().inset_0().child(
                div()
                    .id(("menu-backdrop", anim_key))
                    .absolute()
                    .inset_0()
                    .bg(gpui::rgba(0x000000aa))
                    .occlude()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(move |_ev, win, cx| {
                        on_close(UiAction::CloseMenu, win, cx);
                    })
                    .with_animation(
                        ("game-options-backdrop", anim_key),
                        Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
                        |el, delta| el.opacity(delta),
                    )
                    .child(modal.with_animation(
                        ("game-options-slide", anim_key),
                        Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                        |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 16.0)),
                    )),
            ),
        );
    }

    let backdrop = div()
        .id("menu-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .on_click(move |_ev, win, cx| {
            on_close(UiAction::CloseMenu, win, cx);
        });

    let mut panel = div()
        .id("menu-overlay-panel")
        .absolute()
        .w(px(230.0))
        .py(px(6.0))
        .rounded(px(10.0))
        .bg(rgb(colors.bg_elevated))
        .occlude()
        .flex()
        .flex_col()
        .on_click(|_ev, _win, cx| {
            cx.stop_propagation();
        });

    panel = match menu_id {
        MenuId::Steam => panel.top(px(30.0)).left(px(8.0)),
        MenuId::View => panel.top(px(30.0)).left(px(64.0)),
        MenuId::Friends => panel.top(px(30.0)).left(px(112.0)),
        MenuId::Games => panel.top(px(30.0)).left(px(176.0)),
        MenuId::Help => panel.top(px(30.0)).left(px(236.0)),
        MenuId::UserStatus => panel.top(px(68.0)).right(px(16.0)),
        MenuId::GameContext => panel.top(px(140.0)).left(px(270.0)),
        MenuId::Attachment => panel.bottom(px(64.0)).right(px(24.0)),
    };

    let items = MenuState::items_for(menu_id, state.context_app_id);
    let mut active_sub_items: Option<(usize, Vec<MenuItem>)> = None;

    for (idx, item) in items.into_iter().enumerate() {
        if !item.submenu.is_empty() {
            let is_expanded = state.active_submenu == Some(idx);
            let on_sub = on_action.clone();
            if is_expanded {
                active_sub_items = Some((idx, item.submenu.clone()));
            }
            panel = panel.child(
                div()
                    .id(("menu-submenu-trigger", idx))
                    .px(px(12.0))
                    .py(px(7.0))
                    .mx(px(4.0))
                    .rounded(px(6.0))
                    .bg(rgb(if is_expanded {
                        colors.bg_surface_alt
                    } else {
                        colors.bg_elevated
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(colors.bg_surface_alt)))
                    .on_click(move |_ev, win, cx| {
                        cx.stop_propagation();
                        on_sub(UiAction::ToggleMenuSubmenu(idx), win, cx);
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text_primary))
                            .child(SharedString::from(item.label.clone())),
                    )
                    .child(icon_svg(IconId::ChevronRight, 13.0, colors.text_secondary)),
            );
        } else {
            panel = panel.child(render_menu_item_row(idx, &item, false, colors, on_action));
        }

        if item.separator_after {
            panel = panel.child(
                div()
                    .my(px(4.0))
                    .mx(px(8.0))
                    .h(px(1.0))
                    .bg(rgb(colors.bg_surface_alt)),
            );
        }
    }

    let menu_anim_id = match menu_id {
        MenuId::Steam => 1u64,
        MenuId::View => 2,
        MenuId::Friends => 3,
        MenuId::Games => 4,
        MenuId::Help => 5,
        MenuId::UserStatus => 6,
        MenuId::GameContext => 7,
        MenuId::Attachment => 8,
    };

    let mut overlay = div().absolute().inset_0().child(backdrop);

    let animated_panel = panel.with_animation(
        ("menu-panel-open", menu_anim_id),
        Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
        |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 6.0)),
    );

    if let Some((ax, ay)) = state.anchor {
        overlay = overlay.child(
            gpui::anchored()
                .position(gpui::point(px(ax as f32), px(ay as f32)))
                .snap_to_window_with_margin(px(8.0))
                .child(animated_panel),
        );
    } else {
        overlay = overlay.child(animated_panel);
    }

    if let Some((parent_idx, sub_items)) = active_sub_items {
        let mut sub_panel = div()
            .id(("menu-submenu-panel", parent_idx))
            .w(px(210.0))
            .py(px(6.0))
            .rounded(px(10.0))
            .bg(rgb(colors.bg_elevated))
            .occlude()
            .flex()
            .flex_col()
            .on_click(|_ev, _win, cx| {
                cx.stop_propagation();
            });

        for (sub_idx, sub) in sub_items.iter().enumerate() {
            sub_panel = sub_panel.child(render_menu_item_row(
                1000 + sub_idx,
                sub,
                false,
                colors,
                on_action,
            ));
        }

        let animated_sub = sub_panel.with_animation(
            ("menu-sub-open", parent_idx as u64),
            Animation::new(Duration::from_millis(120)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta),
        );

        if let Some((ax, ay)) = state.anchor {
            let sub_x = if ax > 820 {
                (ax - 216).max(8)
            } else {
                ax + 236
            };
            let sub_y = ay + (parent_idx as i32) * 30;
            overlay = overlay.child(
                gpui::anchored()
                    .position(gpui::point(px(sub_x as f32), px(sub_y as f32)))
                    .child(animated_sub),
            );
        } else {
            let mut positioned_sub = div().absolute();
            positioned_sub = match menu_id {
                MenuId::GameContext => positioned_sub
                    .top(px(140.0 + (parent_idx as f32) * 30.0))
                    .left(px(504.0)),
                MenuId::Steam => positioned_sub
                    .top(px(30.0 + (parent_idx as f32) * 30.0))
                    .left(px(242.0)),
                MenuId::View => positioned_sub
                    .top(px(30.0 + (parent_idx as f32) * 30.0))
                    .left(px(298.0)),
                MenuId::Friends => positioned_sub
                    .top(px(30.0 + (parent_idx as f32) * 30.0))
                    .left(px(346.0)),
                MenuId::Games => positioned_sub
                    .top(px(30.0 + (parent_idx as f32) * 30.0))
                    .left(px(410.0)),
                MenuId::Help => positioned_sub
                    .top(px(30.0 + (parent_idx as f32) * 30.0))
                    .left(px(470.0)),
                MenuId::UserStatus => positioned_sub.top(px(68.0)).right(px(250.0)),
                MenuId::Attachment => positioned_sub.bottom(px(64.0)).right(px(258.0)),
            };
            overlay = overlay.child(positioned_sub.child(animated_sub));
        }
    }

    Some(overlay)
}

fn render_menu_item_row(
    idx: usize,
    item: &MenuItem,
    indented: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> gpui::Stateful<Div> {
    let text_col = if item.disabled {
        colors.text_muted
    } else {
        colors.text_primary
    };

    let mut row = div()
        .id(("menu-item", idx))
        .pl(if indented { px(20.0) } else { px(12.0) })
        .pr(px(12.0))
        .py(px(6.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0));

    if !item.disabled {
        if let Some(action) = item.action.clone() {
            let on_item = on_action.clone();
            row = row
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_surface_alt)))
                .on_click(move |_ev, win, cx| {
                    cx.stop_propagation();
                    on_item(UiAction::ExecuteMenuAction(action.clone()), win, cx);
                });
        }
    }

    row = row.child(
        div()
            .text_xs()
            .text_color(rgb(text_col))
            .child(SharedString::from(item.label.clone())),
    );

    if let Some(shortcut) = &item.shortcut {
        row = row.child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(SharedString::from(shortcut.clone())),
        );
    }

    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_and_close_menu_state() {
        let mut state = MenuState::new();
        assert!(!state.is_open(MenuId::Steam));
        assert_eq!(state.active_menu, None);

        state.open(MenuId::GameContext, Some(440));
        assert!(state.is_open(MenuId::GameContext));
        assert_eq!(state.context_app_id, Some(440));

        state.close();
        assert!(!state.is_open(MenuId::GameContext));
        assert_eq!(state.active_menu, None);
        assert_eq!(state.context_app_id, None);
    }

    #[test]
    fn game_context_has_expected_submenus_and_actions() {
        let items = MenuState::items_for(MenuId::GameContext, Some(730));
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].action, Some(MenuAction::LaunchGame(730)));

        let add_to = &items[1];
        assert_eq!(add_to.label, "Add to");
        assert_eq!(
            add_to.submenu[0].action,
            Some(MenuAction::AddToFavorites(730))
        );

        let remove_from = &items[2];
        assert_eq!(remove_from.label, "Remove from");
        assert_eq!(
            remove_from.submenu[0].action,
            Some(MenuAction::RemoveFromFavorites(730))
        );

        let manage = &items[3];
        assert_eq!(manage.label, "Manage");
        assert_eq!(
            manage.submenu[0].action,
            Some(MenuAction::BrowseLocalFiles(730))
        );
        assert_eq!(
            manage.submenu[1].action,
            Some(MenuAction::VerifyGameFiles(730))
        );
        assert_eq!(
            manage.submenu[2].action,
            Some(MenuAction::UninstallGame(730))
        );
    }

    #[test]
    fn steam_menu_contains_settings_and_exit() {
        let items = MenuState::items_for(MenuId::Steam, None);
        assert!(items
            .iter()
            .any(|item| item.action == Some(MenuAction::OpenSettings)));
        assert!(items
            .iter()
            .any(|item| item.action == Some(MenuAction::ExitApp)));
    }
}
