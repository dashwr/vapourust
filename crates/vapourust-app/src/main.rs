//! Entrypoint for the vapourust desktop client.

mod config;

use config::{AppConfig, AppMode, AppPaths};
use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions,
};
use steam_local::discovery::discover_steam_install;
use steam_local::library::LocalLibraryIndex;
use tracing_subscriber::EnvFilter;
use vapourust_ui::icons::IconId;
use vapourust_ui::menus::{MenuId, MenuState};
use vapourust_ui::theme::{Theme, ThemeId};
use vapourust_ui::views::deck_mode::{render_deck_mode, DeckModeState};
use vapourust_ui::views::friends::{render_friends_view, FriendsViewState};
use vapourust_ui::views::game_detail::{render_game_detail, GameDetailState};
use vapourust_ui::views::library::{
    render_library_home, render_library_sidebar, GameItem, LibraryState,
};
use vapourust_ui::views::login::{render_login_view, LoginViewState};
use vapourust_ui::views::settings::{render_settings, SettingsState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveNav {
    Store,
    Library,
    Community,
    Profile,
    Friends,
}

struct VapourustShell {
    paths: AppPaths,
    config: AppConfig,
    theme: Theme,
    nav: ActiveNav,
    library: LibraryState,
    game_detail: GameDetailState,
    settings: SettingsState,
    deck_mode: DeckModeState,
    friends: FriendsViewState,
    login: LoginViewState,
    menus: MenuState,
    show_settings: bool,
    show_login: bool,
}

impl VapourustShell {
    fn new(paths: AppPaths, config: AppConfig) -> Self {
        let theme = theme_from_id(&config.theme_id);
        let mut library = load_local_library_or_demo(config.steam_path.as_deref());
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
            nav: ActiveNav::Library,
            library,
            game_detail: GameDetailState::default(),
            settings,
            deck_mode: DeckModeState::default(),
            friends: FriendsViewState::sanitized_demo(),
            login: LoginViewState::default(),
            menus: MenuState::default(),
            show_settings: false,
            show_login: false,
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
}

fn theme_from_id(id: &ThemeId) -> Theme {
    match id {
        ThemeId::CosmicDark => Theme::cosmic_dark(),
        ThemeId::Qt6Breeze => Theme::qt6_breeze(),
        ThemeId::SteamClassic => Theme::steam_classic(),
        ThemeId::Custom(_) => Theme::cosmic_dark(),
    }
}

fn load_local_library_or_demo(custom_path: Option<&std::path::Path>) -> LibraryState {
    if let Some(install) = discover_steam_install(custom_path) {
        let index = LocalLibraryIndex::scan(&install);
        if !index.games.is_empty() {
            let games = index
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
                })
                .collect();
            return LibraryState {
                games,
                search_query: String::new(),
                filter: vapourust_ui::views::library::LibraryFilter::All,
                selected_app_id: None,
            };
        }
    }
    LibraryState::sanitized_demo()
}

impl Render for VapourustShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = &self.theme.colors;

        if self.config.mode == AppMode::Deck {
            return div()
                .size_full()
                .font_family("Noto Sans")
                .bg(rgb(c.bg_window))
                .text_color(rgb(c.text_primary))
                .child(render_deck_mode(&self.deck_mode, &self.library.games, c));
        }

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
                    .gap(px(16.0))
                    .child(
                        div()
                            .id("menu-steam")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.menus.open(MenuId::Steam, None);
                                cx.notify();
                            }))
                            .child("Steam"),
                    )
                    .child("View")
                    .child("Friends")
                    .child("Games")
                    .child("Help"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .id("btn-deck-mode")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_elevated))
                            .text_color(rgb(c.text_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_mode();
                                cx.notify();
                            }))
                            .child("Deck Mode"),
                    )
                    .child(
                        div()
                            .id("btn-settings")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_elevated))
                            .text_color(rgb(c.text_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_settings = !this.show_settings;
                                cx.notify();
                            }))
                            .child("Settings"),
                    ),
            );

        let nav_bar = div()
            .h(px(40.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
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
                    .child(nav_tab("STORE", self.nav == ActiveNav::Store, c))
                    .child(
                        div()
                            .id("nav-library")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.nav = ActiveNav::Library;
                                this.show_settings = false;
                                cx.notify();
                            }))
                            .child(nav_tab("LIBRARY", self.nav == ActiveNav::Library, c)),
                    )
                    .child(nav_tab("COMMUNITY", self.nav == ActiveNav::Community, c))
                    .child(nav_tab("DASHER", self.nav == ActiveNav::Profile, c)),
            )
            .child(
                div()
                    .id("btn-login-pill")
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded(px(4.0))
                    .bg(rgb(c.bg_surface))
                    .text_size(px(12.0))
                    .text_color(rgb(c.status_online))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.show_login = !this.show_login;
                        cx.notify();
                    }))
                    .child("dasher"),
            );

        let main_content = if self.show_settings {
            render_settings(&self.settings, c)
        } else if self.show_login {
            render_login_view(&self.login, c)
        } else if self.nav == ActiveNav::Friends {
            render_friends_view(&self.friends, c)
        } else {
            let detail_or_home = if let Some(selected_id) = self.library.selected_app_id {
                if let Some(game) = self.library.games.iter().find(|g| g.app_id == selected_id) {
                    render_game_detail(game, &self.game_detail, c)
                } else {
                    render_library_home(&self.library, c)
                }
            } else {
                render_library_home(&self.library, c)
            };

            div()
                .flex_1()
                .w_full()
                .flex()
                .child(render_library_sidebar(&self.library, c))
                .child(div().flex_1().child(detail_or_home))
        };

        let bottom_bar = div()
            .h(px(32.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .px(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.0))
            .text_color(rgb(c.text_secondary))
            .child("Downloads: Idle")
            .child(
                div()
                    .id("btn-friends")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.nav = ActiveNav::Friends;
                        this.show_settings = false;
                        cx.notify();
                    }))
                    .child("Friends & Chat"),
            );

        div()
            .size_full()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .bg(rgb(c.bg_window))
            .text_color(rgb(c.text_primary))
            .child(top_menu_bar)
            .child(nav_bar)
            .child(div().flex_1().w_full().flex().child(main_content))
            .child(bottom_bar)
    }
}

fn nav_tab(label: &'static str, active: bool, c: &vapourust_ui::theme::ThemeColors) -> gpui::Div {
    div()
        .text_color(rgb(if active { c.accent } else { c.text_secondary }))
        .child(SharedString::from(label))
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
