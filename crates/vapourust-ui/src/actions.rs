//! Shared UI action types and callback alias for interactive views.

use crate::menus::{MenuAction, MenuId};
use crate::theme::ThemeId;
use crate::views::deck_mode::{DeckHomeFeed, DeckPage, DeckTab, QuickAccessTab};
use crate::views::library::LibraryFilter;
use crate::views::login::{LoginField, LoginMode};
use crate::views::settings::SettingsSection;

/// External Steam web routes opened from Game Detail Chromium link buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameWebRoute {
    StorePage,
    CommunityHub,
    Discussions,
    Guides,
    Support,
}

impl GameWebRoute {
    pub const ALL: [Self; 5] = [
        Self::StorePage,
        Self::CommunityHub,
        Self::Discussions,
        Self::Guides,
        Self::Support,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::StorePage => "Store Page",
            Self::CommunityHub => "Community Hub",
            Self::Discussions => "Discussions",
            Self::Guides => "Guides",
            Self::Support => "Support",
        }
    }

    pub fn url_for_app(self, app_id: u32) -> String {
        match self {
            Self::StorePage => format!("https://store.steampowered.com/app/{app_id}"),
            Self::CommunityHub => format!("https://steamcommunity.com/app/{app_id}"),
            Self::Discussions => format!("https://steamcommunity.com/app/{app_id}/discussions/"),
            Self::Guides => format!("https://steamcommunity.com/app/{app_id}/guides/"),
            Self::Support => {
                format!("https://help.steampowered.com/en/wizard/HelpWithGame/?appid={app_id}")
            }
        }
    }
}

/// Callback invoked by UI components and views to dispatch a [`UiAction`].
pub type OnAction = std::rc::Rc<dyn Fn(UiAction, &mut gpui::Window, &mut gpui::App)>;

/// Returns a no-op [`OnAction`] callback for static previews and tests.
pub fn noop_action() -> OnAction {
    std::rc::Rc::new(|_, _, _| {})
}

/// Top-level desktop navigation tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavTab {
    Store,
    Library,
    Community,
    Profile,
    Friends,
    Downloads,
}

/// Unified action enum dispatched from interactive GPUI views to the shell.
#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    // Navigation & Shell
    SetNav(NavTab),
    ToggleMode,
    OpenSettings,
    CloseSettings,
    OpenLogin,
    CloseLogin,
    RequestSignOut,
    CancelSignOut,
    ConfirmSignOut,
    OpenMenu(MenuId, Option<u32>),
    OpenMenuAt(MenuId, Option<u32>, f32, f32),
    ToggleMenuSubmenu(usize),
    CloseMenu,
    ExecuteMenuAction(MenuAction),
    ShowNotice {
        title: String,
        reason: String,
    },
    DismissNotice,
    NavigateBack,
    QuitApp,

    // Library & Game Detail
    SelectGame(Option<u32>),
    SetLibraryFilter(LibraryFilter),
    ToggleFavorite(u32),
    OpenGameWebUrl(u32, GameWebRoute),
    ToggleReviewModal(bool),
    ToggleAchievementsModal(bool),
    ToggleAchGlobalStats,
    ToggleAchPin,
    CycleAchFilter,
    CycleAchSort,
    LaunchGame(u32),
    StopGame(u32),
    VerifyGameFiles(u32),
    DismissVerifyModal,
    ResolveCloudConflict {
        app_id: u32,
        use_cloud: bool,
    },
    OpenExternalWeb(String),

    // Deck Mode
    SetDeckPage(DeckPage),
    SetDeckTab(DeckTab),
    ToggleLibraryLayout,
    CycleDeckTab(i8),
    CycleDeckSort,
    CycleDeckFilter,
    ToggleSteamMenu,
    CloseSteamMenu,
    ToggleQuickAccess,
    CloseQuickAccess,
    SetQuickAccessTab(QuickAccessTab),
    FocusDeckIndex(usize),
    SetDeckHomeFeed(DeckHomeFeed),

    // Settings
    SetSettingsSection(SettingsSection),
    SetTheme(ThemeId),
    ToggleAppendNicknames,
    SetChatFontSize(usize),
    SetUiScale(f32),
    ToggleHighContrast,
    ToggleReduceMotion,
    ToggleUiSounds,
    ToggleControllerGlyphsPreview,
    SetFpsCorner(usize),
    SelectDrive(usize),
    AddStorageDrive,
    RepairStorageDrive(usize),
    ConfirmUninstallGame(u32),
    CancelUninstallGame,
    ToggleSettingFlag {
        key: String,
        default: bool,
    },
    RunSettingAction {
        key: String,
        title: String,
    },

    // Friends & Login
    SelectFriend(usize),
    SendQuickMessage(String),
    SetLoginMode(LoginMode),
    TriggerDemoQr,
    SubmitDemoLogin,
    LoginUseLocalSteamAccount,
    LoginToggleRememberMe,
    LoginToggleHelp,
    LoginBackToSignIn,
    LoginConfirmLibrary,
    LoginFocusField(LoginField),
    LoginSetCursor {
        field: LoginField,
        index: usize,
        extend: bool,
    },
    LoginSelectAll(LoginField),
    LoginAddLibraryFolder,
    LoginRemoveLibraryFolder(String),
    LoginDismissLibraryPopup,
    LoginSignOut,
}
