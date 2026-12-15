//! Fullscreen controller-first Deck Mode view and navigation overlays.

use crate::actions::{OnAction, UiAction};
use crate::focus_nav::{FocusGrid, FOCUS_RING_WIDTH_PX};
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;
use crate::views::friends::{render_friends_view, FriendsViewState};
use crate::views::game_detail::{render_game_detail, GameDetailState};
use crate::views::library::GameItem;
use crate::views::settings::{render_settings, SettingsState};
use gpui::{div, img, prelude::*, px, rgb, rgba, Div, ObjectFit, SharedString};

/// Active page in Deck Mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeckPage {
    Home,
    #[default]
    Library,
    GameDetail(u32),
    Settings,
    Friends,
    Downloads,
}

/// Active feed tab on `DeckPage::Home`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeckHomeFeed {
    #[default]
    WhatsNew,
    Friends,
    Recommended,
}

impl DeckHomeFeed {
    pub const ALL: [Self; 3] = [Self::WhatsNew, Self::Friends, Self::Recommended];

    pub const fn label(self) -> &'static str {
        match self {
            Self::WhatsNew => "WHAT'S NEW",
            Self::Friends => "FRIENDS",
            Self::Recommended => "RECOMMENDED",
        }
    }
}

/// Top-level collection tabs in Deck Mode, cycled via `L1` / `R1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeckTab {
    #[default]
    AllGames,
    Installed,
    Favorites,
    Collections,
    NonSteam,
}

impl DeckTab {
    /// All tabs in `L1`/`R1` cycle order.
    pub const ALL: [Self; 5] = [
        Self::AllGames,
        Self::Installed,
        Self::Favorites,
        Self::Collections,
        Self::NonSteam,
    ];

    /// Plain ASCII label for the tab strip.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AllGames => "ALL GAMES",
            Self::Installed => "INSTALLED",
            Self::Favorites => "FAVORITES",
            Self::Collections => "COLLECTIONS",
            Self::NonSteam => "NON-STEAM",
        }
    }
}

/// Sub-tabs inside the right-hand Quick Access drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum QuickAccessTab {
    #[default]
    Notifications,
    Friends,
    QuickSettings,
    Performance,
    Help,
}

impl QuickAccessTab {
    /// All Quick Access tabs in display order.
    pub const ALL: [Self; 5] = [
        Self::Notifications,
        Self::Friends,
        Self::QuickSettings,
        Self::Performance,
        Self::Help,
    ];

    /// Plain ASCII label for the Quick Access tab strip.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Notifications => "Notifications",
            Self::Friends => "Friends",
            Self::QuickSettings => "Quick Settings",
            Self::Performance => "Performance",
            Self::Help => "Help",
        }
    }

    pub const fn icon(self) -> IconId {
        match self {
            Self::Notifications => IconId::Bell,
            Self::Friends => IconId::Users,
            Self::QuickSettings => IconId::Settings,
            Self::Performance => IconId::Zap,
            Self::Help => IconId::HelpCircle,
        }
    }
}

/// UI state for Deck Mode.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeckModeState {
    pub page: DeckPage,
    pub home_feed: DeckHomeFeed,
    pub active_tab: DeckTab,
    pub steam_menu_open: bool,
    pub quick_access_open: bool,
    pub quick_access_tab: QuickAccessTab,
    pub focus: FocusGrid,
}

/// Renders the fullscreen controller-first Deck Mode layout.
pub fn render_deck_mode(
    state: &DeckModeState,
    games: &[GameItem],
    settings: &SettingsState,
    friends: &FriendsViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let top_bar = render_top_bar(colors, on_action);

    let page_content = match state.page {
        DeckPage::Home => div()
            .flex_1()
            .overflow_hidden()
            .child(render_home_page(state, games, colors, on_action)),
        DeckPage::Library => div()
            .flex_1()
            .overflow_hidden()
            .child(render_library_page(state, games, colors, on_action)),
        DeckPage::GameDetail(app_id) => {
            if let Some(game) = games.iter().find(|g| g.app_id == app_id) {
                let detail = GameDetailState::default();
                div()
                    .flex_1()
                    .overflow_hidden()
                    .child(render_game_detail(game, &detail, colors, on_action))
            } else {
                div()
                    .flex_1()
                    .overflow_hidden()
                    .child(render_library_page(state, games, colors, on_action))
            }
        }
        DeckPage::Settings => div()
            .flex_1()
            .overflow_hidden()
            .child(render_settings(settings, colors, on_action)),
        DeckPage::Friends => div()
            .flex_1()
            .overflow_hidden()
            .child(render_friends_view(friends, colors, on_action)),
        DeckPage::Downloads => div()
            .flex_1()
            .overflow_hidden()
            .child(render_downloads_page(colors)),
    };

    let mut content_area = div()
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(page_content);

    if state.steam_menu_open {
        content_area = content_area.child(render_steam_menu_overlay(state.page, colors, on_action));
    }

    if state.quick_access_open {
        content_area = content_area.child(render_quick_access_overlay(
            state.quick_access_tab,
            friends,
            colors,
            on_action,
        ));
    }

    let hints_bar = render_hints_bar(state.page, colors, on_action);

    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(rgb(colors.bg_window))
        .text_color(rgb(colors.text_primary))
        .child(top_bar)
        .child(content_area)
        .child(hints_bar)
}

fn render_top_bar(colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_settings = on_action.clone();
    let on_qam = on_action.clone();

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(48.0))
        .px(px(20.0))
        .bg(rgb(colors.bg_topbar))
        .border_b_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(999.0))
                .bg(rgb(colors.bg_input))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(icon_svg(IconId::Search, 14.0, colors.text_muted))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.text_muted))
                        .child("Search for games or profiles..."),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .child(
                    div()
                        .id("deck-topbar-settings")
                        .p(px(6.0))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_surface)))
                        .on_click(move |_ev, win, cx| {
                            on_settings(UiAction::SetDeckPage(DeckPage::Settings), win, cx);
                        })
                        .child(icon_svg(IconId::Settings, 16.0, colors.text_secondary)),
                )
                .child(icon_svg(IconId::Globe, 16.0, colors.text_secondary))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child("14:55"),
                )
                .child(
                    div()
                        .id("deck-topbar-avatar")
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(4.0))
                        .border_2()
                        .border_color(rgb(colors.status_online))
                        .bg(rgb(colors.bg_surface))
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_qam(UiAction::ToggleQuickAccess, win, cx);
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_svg(
                            IconId::SteamAvatarDefault,
                            22.0,
                            colors.text_primary,
                        )),
                ),
        )
}

fn render_home_page(
    state: &DeckModeState,
    games: &[GameItem],
    colors: &ThemeColors,
    on_action: &OnAction,
) -> gpui::Stateful<Div> {
    let mut recent_strip = div().flex().flex_row().items_end().gap(px(12.0));
    for (idx, game) in games.iter().take(6).enumerate() {
        let app_id = game.app_id;
        let on_click = on_action.clone();
        let is_focused = idx == 0 || idx == state.focus.focused_index;

        if idx == 0 {
            let mut card = div()
                .id(("deck-home-recent", app_id))
                .relative()
                .w(px(360.0))
                .h(px(215.0))
                .rounded(px(6.0))
                .overflow_hidden()
                .bg(rgb(colors.bg_surface))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_click(UiAction::SetDeckPage(DeckPage::GameDetail(app_id)), win, cx);
                });

            if is_focused {
                card = card
                    .border(px(FOCUS_RING_WIDTH_PX))
                    .border_color(rgb(colors.accent));
            }

            if let Some(art) = game.artwork.header.as_ref().or(game.artwork.hero.as_ref()) {
                card = card.child(
                    img(art.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                );
            }

            card = card.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .p(px(12.0))
                    .bg(rgba(0x0b0d10cc))
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(colors.text_primary))
                    .child(SharedString::from(game.name.clone())),
            );
            recent_strip = recent_strip.child(card);
        } else {
            let mut card = div()
                .id(("deck-home-recent", app_id))
                .relative()
                .w(px(145.0))
                .h(px(215.0))
                .rounded(px(6.0))
                .overflow_hidden()
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_click(UiAction::SetDeckPage(DeckPage::GameDetail(app_id)), win, cx);
                });

            if let Some(cover) = &game.artwork.cover_600x900 {
                card = card.child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover));
            } else {
                card = card.p(px(10.0)).flex().flex_col().justify_end().child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child(SharedString::from(game.name.clone())),
                );
            }
            recent_strip = recent_strip.child(card);
        }
    }

    let mut feed_tabs = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(10.0));
    for (idx, feed) in DeckHomeFeed::ALL.iter().copied().enumerate() {
        let active = feed == state.home_feed;
        let on_feed = on_action.clone();
        feed_tabs = feed_tabs.child(
            div()
                .id(("deck-home-feed-tab", idx as u32))
                .px(px(16.0))
                .py(px(6.0))
                .rounded(px(999.0))
                .bg(rgb(if active {
                    colors.accent
                } else {
                    colors.bg_surface
                }))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_feed(UiAction::SetDeckHomeFeed(feed), win, cx);
                })
                .text_xs()
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(rgb(if active {
                    colors.bg_window
                } else {
                    colors.text_secondary
                }))
                .child(feed.label()),
        );
    }

    let news_row = div()
        .flex()
        .flex_row()
        .gap(px(14.0))
        .child(render_deck_news_card(
            "Counter-Strike 2",
            "Armory update and map pool adjustments",
            "Today",
            colors,
        ))
        .child(render_deck_news_card(
            "Portal",
            "Community workshop spotlight: chamber pack",
            "Yesterday",
            colors,
        ));

    div()
        .id("deck-home-scroll")
        .flex_1()
        .overflow_y_scroll()
        .p(px(24.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child("Recent Games"),
        )
        .child(recent_strip)
        .child(feed_tabs)
        .child(news_row)
}

fn render_deck_news_card(title: &str, summary: &str, date: &str, colors: &ThemeColors) -> Div {
    div()
        .w(px(320.0))
        .p(px(16.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.accent))
                .child(SharedString::from(date.to_string())),
        )
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(title.to_string())),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(summary.to_string())),
        )
}

fn render_library_page(
    state: &DeckModeState,
    games: &[GameItem],
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_l1 = on_action.clone();
    let on_r1 = on_action.clone();

    let mut tab_strip = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .px(px(20.0))
        .py(px(10.0))
        .bg(rgb(colors.bg_surface))
        .border_b_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .id("deck-tab-l1")
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_elevated))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_l1(UiAction::CycleDeckTab(-1), win, cx);
                })
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_primary))
                .child("L1"),
        );

    for (idx, tab) in DeckTab::ALL.iter().copied().enumerate() {
        let count = match tab {
            DeckTab::AllGames => games.len(),
            DeckTab::Installed => games.iter().filter(|g| g.installed).count(),
            DeckTab::Favorites => games.iter().filter(|g| g.favorite).count(),
            DeckTab::Collections => 3,
            DeckTab::NonSteam => 0,
        };
        let is_active = tab == state.active_tab;
        let on_tab = on_action.clone();

        tab_strip = tab_strip.child(
            div()
                .id(("deck-lib-tab", idx as u32))
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(4.0))
                .bg(rgb(if is_active {
                    colors.accent
                } else {
                    colors.bg_surface_alt
                }))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_tab(UiAction::SetDeckTab(tab), win, cx);
                })
                .text_xs()
                .font_weight(if is_active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(rgb(if is_active {
                    colors.bg_window
                } else {
                    colors.text_secondary
                }))
                .child(SharedString::from(format!("{} ({})", tab.label(), count))),
        );
    }

    tab_strip = tab_strip.child(
        div()
            .id("deck-tab-r1")
            .px(px(8.0))
            .py(px(3.0))
            .rounded(px(4.0))
            .bg(rgb(colors.bg_elevated))
            .cursor_pointer()
            .on_click(move |_ev, win, cx| {
                on_r1(UiAction::CycleDeckTab(1), win, cx);
            })
            .text_xs()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(rgb(colors.text_primary))
            .child("R1"),
    );

    let mut grid = div()
        .id("deck-library-grid")
        .flex_1()
        .overflow_y_scroll()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(16.0))
        .p(px(20.0));

    if state.active_tab == DeckTab::Collections {
        for (idx, (title, count)) in [("Favorites", 2), ("Multiplayer", 2), ("Installed", 3)]
            .iter()
            .enumerate()
        {
            grid = grid.child(
                div()
                    .id(("deck-collection-tile", idx as u32))
                    .w(px(180.0))
                    .h(px(180.0))
                    .p(px(16.0))
                    .rounded(px(6.0))
                    .bg(rgb(colors.bg_surface))
                    .border_1()
                    .border_color(rgb(colors.bg_surface_alt))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.text_primary))
                            .child(*title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text_muted))
                            .child(SharedString::from(format!("{} games", count))),
                    ),
            );
        }
    } else {
        let filtered: Vec<&GameItem> = games
            .iter()
            .filter(|g| match state.active_tab {
                DeckTab::AllGames => true,
                DeckTab::Installed => g.installed,
                DeckTab::Favorites => g.favorite,
                DeckTab::Collections | DeckTab::NonSteam => false,
            })
            .collect();

        for (idx, game) in filtered.iter().enumerate() {
            let is_focused = idx == state.focus.focused_index;
            let app_id = game.app_id;
            let on_card = on_action.clone();

            let mut card = div()
                .id(("deck-lib-card", app_id))
                .relative()
                .w(px(172.0))
                .h(px(258.0))
                .rounded(px(6.0))
                .overflow_hidden()
                .bg(rgb(colors.bg_surface))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_card(UiAction::SetDeckPage(DeckPage::GameDetail(app_id)), win, cx);
                });

            if is_focused {
                card = card
                    .border(px(FOCUS_RING_WIDTH_PX))
                    .border_color(rgb(colors.accent));
            } else {
                card = card.border_1().border_color(rgb(colors.bg_surface_alt));
            }

            if let Some(cover) = &game.artwork.cover_600x900 {
                card = card.child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover));
            } else {
                card = card
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text_muted))
                            .child(SharedString::from(format!("App {}", game.app_id))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(colors.text_primary))
                            .child(SharedString::from(game.name.clone())),
                    );
            }

            grid = grid.child(card);
        }
    }

    div()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(tab_strip)
        .child(grid)
}

fn render_downloads_page(colors: &ThemeColors) -> Div {
    div()
        .flex_1()
        .p(px(24.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_lg()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child("Downloads"),
        )
        .child(
            div()
                .p(px(16.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child("No active downloads."),
        )
}

fn render_steam_menu_overlay(
    current_page: DeckPage,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_backdrop = on_action.clone();

    let items: [(&str, Option<DeckPage>); 9] = [
        ("Home", Some(DeckPage::Home)),
        ("Library", Some(DeckPage::Library)),
        ("Store", None),
        ("Friends & Chat", Some(DeckPage::Friends)),
        ("Media", None),
        ("Downloads", Some(DeckPage::Downloads)),
        ("Settings", Some(DeckPage::Settings)),
        ("Desktop Mode", None),
        ("Power", None),
    ];

    let mut drawer = div()
        .w(px(260.0))
        .h_full()
        .p(px(16.0))
        .bg(rgb(colors.bg_sidebar))
        .border_r_1()
        .border_color(rgb(colors.bg_elevated))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .pb(px(10.0))
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_muted))
                .child("STEAM MENU"),
        );

    for (idx, (label, target_page)) in items.into_iter().enumerate() {
        let is_active = target_page == Some(current_page);
        let on_item = on_action.clone();
        drawer = drawer.child(
            div()
                .id(("steam-menu-item", idx as u32))
                .px(px(12.0))
                .py(px(10.0))
                .rounded(px(4.0))
                .bg(rgb(if is_active {
                    colors.accent
                } else {
                    colors.bg_sidebar
                }))
                .cursor_pointer()
                .hover(|s| {
                    s.bg(rgb(if is_active {
                        colors.accent
                    } else {
                        colors.bg_elevated
                    }))
                })
                .on_click(move |_ev, win, cx| {
                    if let Some(page) = target_page {
                        on_item(UiAction::SetDeckPage(page), win, cx);
                    } else {
                        on_item(UiAction::CloseSteamMenu, win, cx);
                    }
                })
                .text_sm()
                .font_weight(if is_active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(rgb(if is_active {
                    colors.bg_window
                } else {
                    colors.text_primary
                }))
                .child(label),
        );
    }

    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_row()
        .child(drawer)
        .child(
            div()
                .id("steam-menu-backdrop")
                .flex_1()
                .h_full()
                .bg(rgba(0x00000099))
                .on_click(move |_ev, win, cx| {
                    on_backdrop(UiAction::CloseSteamMenu, win, cx);
                }),
        )
}

fn render_quick_access_overlay(
    active_tab: QuickAccessTab,
    friends: &FriendsViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_backdrop = on_action.clone();

    let mut rail = div()
        .w(px(48.0))
        .h_full()
        .py(px(12.0))
        .bg(rgb(colors.bg_topbar))
        .border_l_1()
        .border_color(rgb(colors.bg_elevated))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0));

    for (idx, tab) in QuickAccessTab::ALL.iter().copied().enumerate() {
        let is_active = tab == active_tab;
        let on_tab = on_action.clone();
        rail = rail.child(
            div()
                .id(("qam-rail-tab", idx as u32))
                .w(px(36.0))
                .h(px(36.0))
                .rounded(px(6.0))
                .bg(rgb(if is_active {
                    colors.accent
                } else {
                    colors.bg_topbar
                }))
                .cursor_pointer()
                .hover(|s| {
                    s.bg(rgb(if is_active {
                        colors.accent
                    } else {
                        colors.bg_elevated
                    }))
                })
                .on_click(move |_ev, win, cx| {
                    on_tab(UiAction::SetQuickAccessTab(tab), win, cx);
                })
                .flex()
                .items_center()
                .justify_center()
                .child(icon_svg(
                    tab.icon(),
                    16.0,
                    if is_active {
                        colors.bg_window
                    } else {
                        colors.text_secondary
                    },
                )),
        );
    }

    let body_text = match active_tab {
        QuickAccessTab::Notifications => "No new notifications.".to_string(),
        QuickAccessTab::Friends => format!("{} friends in list.", friends.friends.len()),
        QuickAccessTab::QuickSettings => "Brightness: 80%  |  Wi-Fi: Connected".to_string(),
        QuickAccessTab::Performance => "FPS Limit: 60  |  TDP: 15W".to_string(),
        QuickAccessTab::Help => "Press STEAM + X for keyboard.".to_string(),
    };

    let panel_content = div()
        .flex_1()
        .h_full()
        .p(px(16.0))
        .bg(rgb(colors.bg_sidebar))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(active_tab.label()),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(body_text)),
        );

    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_row()
        .child(
            div()
                .id("qam-backdrop")
                .flex_1()
                .h_full()
                .bg(rgba(0x00000099))
                .on_click(move |_ev, win, cx| {
                    on_backdrop(UiAction::CloseQuickAccess, win, cx);
                }),
        )
        .child(
            div()
                .w(px(360.0))
                .h_full()
                .flex()
                .flex_row()
                .child(panel_content)
                .child(rail),
        )
}

fn render_hints_bar(page: DeckPage, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_steam = on_action.clone();
    let on_back = on_action.clone();
    let on_qam = on_action.clone();

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(40.0))
        .px(px(20.0))
        .bg(rgb(colors.bg_topbar))
        .border_t_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .id("deck-hint-steam")
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_steam(UiAction::ToggleSteamMenu, win, cx);
                })
                .child(button_pill("STEAM", colors))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.text_secondary))
                        .child("MENU"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .child(hint_item("X", "FILTER", colors))
                .child(hint_item("Y", "SORT BY", colors))
                .child(hint_item("=", "OPTIONS", colors))
                .child(hint_item("A", "SELECT", colors))
                .child(
                    div()
                        .id("deck-hint-back")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            if matches!(page, DeckPage::GameDetail(_)) {
                                on_back(UiAction::SetDeckPage(DeckPage::Library), win, cx);
                            } else {
                                on_back(UiAction::SetDeckPage(DeckPage::Home), win, cx);
                            }
                        })
                        .child(hint_item("B", "BACK", colors)),
                )
                .child(
                    div()
                        .id("deck-hint-qam")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_qam(UiAction::ToggleQuickAccess, win, cx);
                        })
                        .child(hint_item("...", "QAM", colors)),
                ),
        )
}

fn button_pill(label: &'static str, colors: &ThemeColors) -> Div {
    div()
        .px(px(8.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_elevated))
        .border_1()
        .border_color(rgb(colors.text_muted))
        .text_xs()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(colors.text_primary))
        .child(label)
}

fn hint_item(key: &'static str, label: &'static str, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(button_pill(key, colors))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(label),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_tab_cycle_order_has_five_tabs() {
        assert_eq!(DeckTab::ALL.len(), 5);
        assert_eq!(DeckTab::ALL[0], DeckTab::AllGames);
        assert_eq!(DeckTab::ALL[4], DeckTab::NonSteam);
    }

    #[test]
    fn quick_access_has_five_tabs() {
        assert_eq!(QuickAccessTab::ALL.len(), 5);
        assert_eq!(QuickAccessTab::default(), QuickAccessTab::Notifications);
    }

    #[test]
    fn deck_mode_state_defaults() {
        let state = DeckModeState::default();
        assert_eq!(state.page, DeckPage::Library);
        assert_eq!(state.active_tab, DeckTab::AllGames);
        assert!(!state.steam_menu_open);
        assert!(!state.quick_access_open);
    }
}
