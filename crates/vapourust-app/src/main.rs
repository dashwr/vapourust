//! Entrypoint for the vapourust desktop client.

mod config;
mod webview_router;

use config::{AppConfig, AppMode, AppPaths};
use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions,
};
use std::rc::Rc;
use steam_local::discovery::discover_steam_install;
use steam_local::library::LocalLibraryIndex;
use steam_social::chat::{ChatAttachment, ChatEngine};
use steam_social::friends::FriendsRoster;
use tracing_subscriber::EnvFilter;
use vapourust_ui::actions::{NavTab, OnAction, UiAction};
use vapourust_ui::artwork::resolve_game_artwork;
use vapourust_ui::icons::{icon_svg, IconId};
use vapourust_ui::menus::{render_menu_overlay, MenuAction, MenuId, MenuState};
use vapourust_ui::theme::{Theme, ThemeId};
use vapourust_ui::views::deck_mode::{render_deck_mode, DeckModeState, DeckPage, DeckTab};
use vapourust_ui::views::friends::{render_friends_view, FriendsViewState};
use vapourust_ui::views::game_detail::{render_game_detail, GameDetailState};
use vapourust_ui::views::library::{
    render_library_home, render_library_sidebar, GameItem, LibraryState,
};
use vapourust_ui::views::login::{render_login_view, LoginMode, LoginViewState};
use vapourust_ui::views::settings::{render_settings, SettingsSection, SettingsState};

struct VapourustShell {
    paths: AppPaths,
    config: AppConfig,
    theme: Theme,
    nav: NavTab,
    library: LibraryState,
    game_detail: GameDetailState,
    settings: SettingsState,
    deck_mode: DeckModeState,
    friends: FriendsViewState,
    roster: FriendsRoster,
    chat: ChatEngine,
    login: LoginViewState,
    menus: MenuState,
    show_settings: bool,
    show_login: bool,
    user_status: String,
    status_toast: Option<String>,
    webview: webview_router::WebViewRouter,
}

impl VapourustShell {
    fn new(paths: AppPaths, config: AppConfig) -> Self {
        let theme = theme_from_id(&config.theme_id);
        let install = discover_steam_install(config.steam_path.as_deref());
        let steam_root = install.as_ref().map(|i| i.root.clone());
        let mut library = load_local_library_or_demo(install.as_ref(), steam_root.as_deref());
        if library.selected_app_id.is_none() {
            library.selected_app_id = library.games.first().map(|g| g.app_id);
        }

        let settings = SettingsState {
            active_theme: config.theme_id.clone(),
            ..Default::default()
        };

        Self {
            paths,
            config,
            theme,
            nav: NavTab::Library,
            library,
            game_detail: GameDetailState::default(),
            settings,
            deck_mode: DeckModeState::default(),
            friends: FriendsViewState::sanitized_demo(),
            roster: FriendsRoster::sanitized_demo(),
            chat: ChatEngine::sanitized_demo(),
            login: LoginViewState::default(),
            menus: MenuState::default(),
            show_settings: false,
            show_login: false,
            user_status: "Online".to_string(),
            status_toast: None,
            webview: webview_router::WebViewRouter::default(),
        }
    }

    fn toggle_mode(&mut self) {
        self.config.mode = match self.config.mode {
            AppMode::Desktop => AppMode::Deck,
            AppMode::Deck => AppMode::Desktop,
        };
        let _ = self.config.save_atomic(&self.paths);
    }

    fn set_theme(&mut self, id: ThemeId) {
        self.theme = theme_from_id(&id);
        self.config.theme_id = id.clone();
        self.settings.active_theme = id;
        let _ = self.config.save_atomic(&self.paths);
    }

    fn handle_action(&mut self, action: UiAction, _window: &mut Window, cx: &mut Context<Self>) {
        match action {
            UiAction::SetNav(tab) => {
                self.nav = tab;
                self.show_settings = false;
                self.show_login = false;
                self.menus.close();
                self.webview.open_for_nav(tab);
            }
            UiAction::ToggleMode => {
                self.menus.close();
                self.toggle_mode();
            }
            UiAction::OpenSettings => {
                self.show_settings = true;
                self.show_login = false;
                self.menus.close();
                self.webview.close();
            }
            UiAction::CloseSettings => {
                self.show_settings = false;
                if self.config.mode == AppMode::Deck {
                    self.deck_mode.page = DeckPage::Library;
                }
            }
            UiAction::OpenLogin => {
                self.show_login = true;
                self.show_settings = false;
                self.menus.close();
                self.webview.close();
            }
            UiAction::CloseLogin => {
                self.show_login = false;
            }
            UiAction::OpenMenu(menu_id, app_id) => {
                if self.menus.is_open(menu_id) && self.menus.context_app_id == app_id {
                    self.menus.close();
                } else {
                    self.menus.open(menu_id, app_id);
                }
            }
            UiAction::CloseMenu => {
                self.menus.close();
            }
            UiAction::ExecuteMenuAction(menu_action) => {
                self.menus.close();
                match menu_action {
                    MenuAction::OpenSettings => self.show_settings = true,
                    MenuAction::SwitchToDeckMode => self.toggle_mode(),
                    MenuAction::OpenLogin => self.show_login = true,
                    MenuAction::ExitApp => cx.quit(),
                    MenuAction::OpenLibrary => {
                        self.nav = NavTab::Library;
                        self.show_settings = false;
                    }
                    MenuAction::OpenFriends => {
                        self.nav = NavTab::Friends;
                        self.show_settings = false;
                    }
                    MenuAction::OpenDownloads => {
                        self.nav = NavTab::Downloads;
                        self.show_settings = false;
                    }
                    MenuAction::OpenStore => {
                        self.nav = NavTab::Store;
                        self.show_settings = false;
                    }
                    MenuAction::OpenCommunity => {
                        self.nav = NavTab::Community;
                        self.show_settings = false;
                    }
                    MenuAction::OpenProfile => {
                        self.nav = NavTab::Profile;
                        self.show_settings = false;
                    }
                    MenuAction::SetUserStatus(status) => {
                        self.user_status = status.clone();
                        self.status_toast = Some(format!("Status: {status}"));
                    }
                    MenuAction::LaunchGame(app_id) => {
                        self.status_toast =
                            Some(format!("Launch requested: app {app_id} (Stage 06)"));
                    }
                    MenuAction::AddToFavorites(app_id) => {
                        if let Some(g) = self.library.games.iter_mut().find(|g| g.app_id == app_id)
                        {
                            g.favorite = true;
                        }
                    }
                    MenuAction::RemoveFromFavorites(app_id) => {
                        if let Some(g) = self.library.games.iter_mut().find(|g| g.app_id == app_id)
                        {
                            g.favorite = false;
                        }
                    }
                    MenuAction::BrowseLocalFiles(app_id) => {
                        self.status_toast =
                            Some(format!("Browse local files: app {app_id} (Stage 06)"));
                    }
                    MenuAction::UninstallGame(app_id) => {
                        self.status_toast =
                            Some(format!("Uninstall requested: app {app_id} (Stage 06)"));
                    }
                    MenuAction::AttachImage => {
                        if let Some(friend) = self.roster.friends.get(self.friends.selected_idx) {
                            self.chat.send_message(
                                friend.steam_id,
                                &self.roster.my_persona_name,
                                "Shared an image",
                                Some(ChatAttachment::Image {
                                    path: std::path::PathBuf::from("screenshot.png"),
                                    spoiler: false,
                                }),
                            );
                            self.friends.messages.push((
                                self.roster.my_persona_name.clone(),
                                "Shared an image".to_string(),
                            ));
                        }
                    }
                    other => {
                        self.status_toast = Some(format!("Action: {other:?}"));
                    }
                }
            }
            UiAction::QuitApp => {
                cx.quit();
            }
            UiAction::SelectGame(app_id) => {
                self.library.selected_app_id = app_id;
                self.game_detail.show_review_modal = false;
                self.game_detail.show_achievements_modal = false;
            }
            UiAction::SetLibraryFilter(filter) => {
                self.library.filter = filter;
            }
            UiAction::ToggleFavorite(app_id) => {
                if let Some(g) = self.library.games.iter_mut().find(|g| g.app_id == app_id) {
                    g.favorite = !g.favorite;
                }
            }
            UiAction::SetGameDetailTab(tab) => {
                self.game_detail.active_tab = tab;
            }
            UiAction::ToggleReviewModal(open) => {
                self.game_detail.show_review_modal = open;
                if open {
                    self.game_detail.show_achievements_modal = false;
                }
            }
            UiAction::ToggleAchievementsModal(open) => {
                self.game_detail.show_achievements_modal = open;
                if open {
                    self.game_detail.show_review_modal = false;
                }
            }
            UiAction::LaunchGame(app_id) => {
                self.status_toast = Some(format!("Launch requested: app {app_id} (Stage 06)"));
            }
            UiAction::SetDeckPage(page) => {
                self.deck_mode.page = page;
                self.deck_mode.steam_menu_open = false;
                self.deck_mode.quick_access_open = false;
            }
            UiAction::SetDeckTab(tab) => {
                self.deck_mode.active_tab = tab;
                self.deck_mode.page = DeckPage::Library;
            }
            UiAction::CycleDeckTab(delta) => {
                let all = DeckTab::ALL;
                let cur = all
                    .iter()
                    .position(|t| *t == self.deck_mode.active_tab)
                    .unwrap_or(0);
                let next = if delta < 0 {
                    (cur + all.len() - 1) % all.len()
                } else {
                    (cur + 1) % all.len()
                };
                self.deck_mode.active_tab = all[next];
                self.deck_mode.page = DeckPage::Library;
            }
            UiAction::ToggleSteamMenu => {
                self.deck_mode.steam_menu_open = !self.deck_mode.steam_menu_open;
                if self.deck_mode.steam_menu_open {
                    self.deck_mode.quick_access_open = false;
                }
            }
            UiAction::CloseSteamMenu => {
                self.deck_mode.steam_menu_open = false;
            }
            UiAction::ToggleQuickAccess => {
                self.deck_mode.quick_access_open = !self.deck_mode.quick_access_open;
                if self.deck_mode.quick_access_open {
                    self.deck_mode.steam_menu_open = false;
                }
            }
            UiAction::CloseQuickAccess => {
                self.deck_mode.quick_access_open = false;
            }
            UiAction::SetQuickAccessTab(tab) => {
                self.deck_mode.quick_access_tab = tab;
            }
            UiAction::FocusDeckIndex(idx) => {
                self.deck_mode.focus.focused_index = idx;
            }
            UiAction::SetDeckHomeFeed(feed) => {
                self.deck_mode.home_feed = feed;
            }
            UiAction::SetSettingsSection(section) => {
                self.settings.active_section = section;
            }
            UiAction::SetTheme(id) => {
                self.set_theme(id);
            }
            UiAction::ToggleAppendNicknames => {
                self.settings.append_nicknames = !self.settings.append_nicknames;
            }
            UiAction::SetChatFontSize(idx) => {
                self.settings.chat_font_size_idx = idx;
            }
            UiAction::SetUiScale(val) => {
                self.settings.ui_scale_0_to_1 = val.clamp(0.0, 1.0);
            }
            UiAction::ToggleHighContrast => {
                self.settings.high_contrast = !self.settings.high_contrast;
            }
            UiAction::ToggleReduceMotion => {
                self.settings.reduce_motion = !self.settings.reduce_motion;
            }
            UiAction::SetFpsCorner(idx) => {
                self.settings.fps_corner = idx;
            }
            UiAction::SelectDrive(idx) => {
                self.settings.selected_drive = idx;
            }
            UiAction::SelectFriend(idx) => {
                self.friends.selected_idx = idx;
            }
            UiAction::SendQuickMessage(msg) => {
                if let Some(friend) = self.roster.friends.get(self.friends.selected_idx) {
                    self.chat.send_message(
                        friend.steam_id,
                        &self.roster.my_persona_name,
                        &msg,
                        None,
                    );
                }
                self.friends
                    .messages
                    .push((self.roster.my_persona_name.clone(), msg));
            }
            UiAction::SetLoginMode(mode) => {
                self.login.mode = mode;
                if mode == LoginMode::QrCode && self.login.qr_modules.is_none() {
                    self.login.qr_modules = Some(demo_qr_matrix());
                    self.login.status_text = "Demo QR ready (offline mode).".to_string();
                }
            }
            UiAction::TriggerDemoQr => {
                self.login.qr_modules = Some(demo_qr_matrix());
                self.login.status_text = "Demo QR refreshed (offline mode).".to_string();
            }
            UiAction::SubmitDemoLogin => {
                self.login.status_text = "Signed in as dasher (offline demo session).".to_string();
            }
        }
        cx.notify();
    }
}

fn demo_qr_matrix() -> (usize, Vec<bool>) {
    let size = 15usize;
    let mut modules = vec![false; size * size];
    for r in 0..size {
        for c in 0..size {
            let border = r == 0 || r == size - 1 || c == 0 || c == size - 1;
            let checker = (r + c) % 3 == 0;
            modules[r * size + c] = border || checker;
        }
    }
    (size, modules)
}

fn theme_from_id(id: &ThemeId) -> Theme {
    match id {
        ThemeId::CosmicDark => Theme::cosmic_dark(),
        ThemeId::Qt6Breeze => Theme::qt6_breeze(),
        ThemeId::SteamClassic => Theme::steam_classic(),
        ThemeId::Custom(_) => Theme::cosmic_dark(),
    }
}

fn is_utility_tool(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("proton")
        || lower.contains("steam linux runtime")
        || lower.contains("steamworks common redistributables")
}

fn load_local_library_or_demo(
    install: Option<&steam_local::discovery::SteamInstall>,
    steam_root: Option<&std::path::Path>,
) -> LibraryState {
    if let Some(install) = install {
        let index = LocalLibraryIndex::scan(install);
        if !index.games.is_empty() {
            let mut games: Vec<GameItem> = index
                .games
                .into_iter()
                .map(|g| GameItem {
                    app_id: g.app_id,
                    name: g.name,
                    installed: true,
                    favorite: false,
                    size_label: format!("{:.1} GB", g.size_on_disk as f64 / 1_073_741_824.0),
                    playtime_hours: 0.0,
                    last_played: "Local".to_string(),
                    collection: "Installed".to_string(),
                    artwork: resolve_game_artwork(steam_root, g.app_id),
                })
                .collect();
            games.sort_by_key(|g| (is_utility_tool(&g.name), g.name.to_lowercase()));
            return LibraryState {
                games,
                search_query: String::new(),
                filter: vapourust_ui::views::library::LibraryFilter::All,
                selected_app_id: None,
            };
        }
    }
    let mut demo = LibraryState::sanitized_demo();
    for game in &mut demo.games {
        game.artwork = resolve_game_artwork(steam_root, game.app_id);
    }
    demo
}

impl Render for VapourustShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let on_action: OnAction = Rc::new(move |action, window, app| {
            entity.update(app, |this, cx| {
                this.handle_action(action, window, cx);
            });
        });

        let c = &self.theme.colors;

        if self.config.mode == AppMode::Deck {
            return div()
                .relative()
                .size_full()
                .font_family("Noto Sans")
                .bg(rgb(c.bg_window))
                .text_color(rgb(c.text_primary))
                .child(render_deck_mode(
                    &self.deck_mode,
                    &self.library.games,
                    &self.settings,
                    &self.friends,
                    c,
                    &on_action,
                ));
        }

        let menu_btn = |id: &'static str, label: &'static str, menu: MenuId| {
            let act = on_action.clone();
            div()
                .id(id)
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(c.bg_surface)))
                .on_click(move |_, w, app| act(UiAction::OpenMenu(menu, None), w, app))
                .child(label)
        };

        let top_menu_bar = div()
            .h(px(28.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .px(px(12.0))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.0))
            .text_color(rgb(c.text_secondary))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(menu_btn("menu-steam", "Steam", MenuId::Steam))
                    .child(menu_btn("menu-view", "View", MenuId::View))
                    .child(menu_btn("menu-friends", "Friends", MenuId::Friends))
                    .child(menu_btn("menu-games", "Games", MenuId::Games))
                    .child(menu_btn("menu-help", "Help", MenuId::Help)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-deck-mode")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_elevated))
                            .text_color(rgb(c.text_primary))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(c.bg_surface_alt)))
                            .on_click(move |_, w, app| act(UiAction::ToggleMode, w, app))
                            .child(icon_svg(IconId::Gamepad, 13.0, c.text_primary))
                            .child("Deck Mode")
                    })
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-settings")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_elevated))
                            .text_color(rgb(c.text_primary))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(c.bg_surface_alt)))
                            .on_click(move |_, w, app| act(UiAction::OpenSettings, w, app))
                            .child(icon_svg(IconId::Settings, 13.0, c.text_primary))
                            .child("Settings")
                    }),
            );

        let nav_item = |id: &'static str, label: &'static str, tab: NavTab| {
            let active = !self.show_settings && !self.show_login && self.nav == tab;
            let act = on_action.clone();
            div()
                .id(id)
                .cursor_pointer()
                .font_weight(if active {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(rgb(if active { c.accent } else { c.text_secondary }))
                .hover(|s| s.text_color(rgb(c.text_primary)))
                .on_click(move |_, w, app| act(UiAction::SetNav(tab), w, app))
                .child(SharedString::from(label))
        };

        let nav_bar = div()
            .h(px(42.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .border_b_1()
            .border_color(rgb(c.bg_surface_alt))
            .px(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(20.0))
                    .text_size(px(14.0))
                    .child(nav_item("nav-store", "STORE", NavTab::Store))
                    .child(nav_item("nav-library", "LIBRARY", NavTab::Library))
                    .child(nav_item("nav-community", "COMMUNITY", NavTab::Community))
                    .child(nav_item("nav-profile", "DASHER", NavTab::Profile)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(icon_svg(IconId::Megaphone, 16.0, c.text_secondary))
                    .child(icon_svg(IconId::Bell, 16.0, c.text_secondary))
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-login-pill")
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_surface))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_size(px(12.0))
                            .text_color(rgb(c.status_online))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(c.bg_elevated)))
                            .on_click(move |_, w, app| act(UiAction::OpenLogin, w, app))
                            .child(icon_svg(IconId::SteamAvatarDefault, 16.0, c.text_primary))
                            .child(SharedString::from(format!("dasher ({})", self.user_status)))
                    }),
            );

        let main_content = if self.show_settings {
            render_settings(&self.settings, c, &on_action)
        } else if self.show_login {
            render_login_view(&self.login, c, &on_action)
        } else if self.nav == NavTab::Friends {
            render_friends_view(&self.friends, c, &on_action)
        } else if self.nav == NavTab::Store
            || self.nav == NavTab::Community
            || self.nav == NavTab::Profile
        {
            webview_router::render_webview_panel(&self.webview, self.nav, c, &on_action)
        } else if self.nav == NavTab::Downloads {
            div()
                .flex_1()
                .h_full()
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_lg()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child("Downloads Queue (Idle)"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(c.text_secondary))
                        .child("Click LIBRARY to return to your local games."),
                )
        } else {
            let detail_or_home = if let Some(selected_id) = self.library.selected_app_id {
                if let Some(game) = self.library.games.iter().find(|g| g.app_id == selected_id) {
                    div()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .child(render_game_detail(game, &self.game_detail, c, &on_action))
                } else {
                    div()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .child(render_library_home(&self.library, c, &on_action))
                }
            } else {
                div()
                    .flex_1()
                    .h_full()
                    .overflow_hidden()
                    .child(render_library_home(&self.library, c, &on_action))
            };

            div()
                .flex_1()
                .h_full()
                .w_full()
                .flex()
                .overflow_hidden()
                .child(render_library_sidebar(&self.library, c, &on_action))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .child(detail_or_home),
                )
        };

        let bottom_bar = div()
            .h(px(32.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .border_t_1()
            .border_color(rgb(c.bg_surface_alt))
            .px(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.0))
            .text_color(rgb(c.text_secondary))
            .child({
                let act = on_action.clone();
                div()
                    .id("btn-downloads")
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(c.text_primary)))
                    .on_click(move |_, w, app| act(UiAction::SetNav(NavTab::Downloads), w, app))
                    .child(icon_svg(IconId::Download, 13.0, c.text_secondary))
                    .child("Downloads: Idle")
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .when_some(self.status_toast.clone(), |this, toast| {
                        this.child(
                            div()
                                .px(px(8.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(c.bg_elevated))
                                .text_color(rgb(c.accent))
                                .child(SharedString::from(toast)),
                        )
                    })
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-friends")
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.text_color(rgb(c.text_primary)))
                            .on_click(move |_, w, app| {
                                act(UiAction::SetNav(NavTab::Friends), w, app)
                            })
                            .child(icon_svg(IconId::Users, 13.0, c.text_secondary))
                            .child("Friends & Chat")
                    }),
            );

        let mut root = div()
            .relative()
            .size_full()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .bg(rgb(c.bg_window))
            .text_color(rgb(c.text_primary))
            .child(top_menu_bar)
            .child(nav_bar)
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .flex()
                    .child(main_content),
            )
            .child(bottom_bar);

        if let Some(menu_overlay) = render_menu_overlay(&self.menus, c, &on_action) {
            root = root.child(menu_overlay);
        }

        root
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let paths = AppPaths::resolve();
    let cfg = AppConfig::load_or_default(&paths);

    if std::env::var("VAPOURUST_TEST_MODE").as_deref() == Ok("1") {
        let mut shell = VapourustShell::new(paths, cfg);
        let _svg = IconId::SteamAvatarDefault.svg();
        shell.set_theme(ThemeId::Qt6Breeze);
        shell.set_theme(ThemeId::CosmicDark);
        shell.menus.open(MenuId::Steam, None);
        assert!(shell.menus.is_open(MenuId::Steam));
        shell.menus.close();
        shell.settings.active_section = SettingsSection::Interface;
        tracing::info!(
            theme = %shell.theme.name,
            games = shell.library.games.len(),
            "vapourust test mode initialized"
        );
        std::process::exit(0);
    }

    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let init_paths = paths.clone();
            let init_cfg = cfg.clone();
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("vapourust".into()),
                        ..Default::default()
                    }),
                    app_id: Some("vapourust".to_string()),
                    ..Default::default()
                },
                move |_, cx| cx.new(|_| VapourustShell::new(init_paths, init_cfg)),
            );
            cx.activate(true);
            cx.spawn(async move |cx| {
                if let Err(err) = opening.await {
                    tracing::error!(error = ?err, "failed to open vapourust window");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
