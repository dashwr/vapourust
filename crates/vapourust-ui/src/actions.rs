//! Shared UI action types and callback alias for interactive views.

use crate::menus::{MenuAction, MenuId};
use crate::theme::ThemeId;
use crate::views::deck_mode::{DeckHomeFeed, DeckPage, DeckTab, QuickAccessTab};
use crate::views::game_detail::GameDetailTab;
use crate::views::library::LibraryFilter;
use crate::views::login::LoginMode;
use crate::views::settings::SettingsSection;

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
    OpenMenu(MenuId, Option<u32>),
    CloseMenu,
    ExecuteMenuAction(MenuAction),
    QuitApp,

    // Library & Game Detail
    SelectGame(Option<u32>),
    SetLibraryFilter(LibraryFilter),
    ToggleFavorite(u32),
    SetGameDetailTab(GameDetailTab),
    ToggleReviewModal(bool),
    ToggleAchievementsModal(bool),
    LaunchGame(u32),

    // Deck Mode
    SetDeckPage(DeckPage),
    SetDeckTab(DeckTab),
    CycleDeckTab(i8),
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
    SetFpsCorner(usize),
    SelectDrive(usize),

    // Friends & Login
    SelectFriend(usize),
    SendQuickMessage(String),
    SetLoginMode(LoginMode),
    TriggerDemoQr,
    SubmitDemoLogin,
}
