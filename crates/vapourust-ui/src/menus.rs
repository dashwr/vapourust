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
}

impl MenuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, menu: MenuId, app_id: Option<u32>) {
        self.active_menu = Some(menu);
        self.active_submenu = None;
        self.context_app_id = app_id;
    }

    pub fn close(&mut self) {
        self.active_menu = None;
        self.active_submenu = None;
        self.context_app_id = None;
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
