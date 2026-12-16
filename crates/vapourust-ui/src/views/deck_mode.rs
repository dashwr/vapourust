//! Fullscreen controller-first Deck Mode view and navigation overlays.

use crate::actions::{OnAction, UiAction};
use crate::controller::{controller_glyph_svg, ControllerGlyph};
use crate::focus_nav::{FocusGrid, FOCUS_RING_WIDTH_PX};
use crate::icons::{
    icon_svg, vapourust_build_date, vapourust_build_version, vapourust_logo_image, IconId,
};
use crate::theme::ThemeColors;
use crate::views::friends::{render_friends_view, FriendsViewState};
use crate::views::game_detail::{render_game_detail, GameDetailState};
use crate::views::library::{
    render_library_home, render_library_sidebar, GameItem, LibraryFilter, LibraryState,
};
use crate::views::settings::{render_settings, SettingsState};
use gpui::{
    div, ease_out_quint, img, prelude::*, px, rgb, rgba, Animation, AnimationExt as _, Div,
    ObjectFit, SharedString,
};
use std::time::Duration;

/// Active page in Deck Mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeckPage {
    Home,
    #[default]
    Library,
    GameDetail(u32),
    WebView,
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
    Friends,
    Notifications,
    QuickSettings,
}

impl QuickAccessTab {
    /// All Quick Access tabs in display order.
    pub const ALL: [Self; 3] = [Self::Friends, Self::Notifications, Self::QuickSettings];

    /// Plain ASCII label for the Quick Access tab strip.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Friends => "Friends",
            Self::Notifications => "Notifications",
            Self::QuickSettings => "Quick Settings",
        }
    }

    pub const fn icon(self) -> IconId {
        match self {
            Self::Friends => IconId::Users,
            Self::Notifications => IconId::Bell,
            Self::QuickSettings => IconId::Settings,
        }
    }
}

/// Live news item for the Home "What's New" feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsCardItem {
    pub app_id: u32,
    pub game_name: String,
    pub title: String,
    pub snippet: String,
    pub date_label: String,
    pub url: String,
    pub header_image: Option<std::path::PathBuf>,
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
    pub can_go_back: bool,
    pub nav_generation: u64,
    pub vertical_library: bool,
    pub selected_app_id: Option<u32>,
    pub focus: FocusGrid,
    pub news_items: Vec<NewsCardItem>,
    pub user_avatar: Option<std::path::PathBuf>,
}

/// Renders the fullscreen controller-first Deck Mode layout.
#[allow(clippy::too_many_arguments)]
pub fn render_deck_mode(
    state: &DeckModeState,
    games: &[GameItem],
    game_detail: &GameDetailState,
    settings: &SettingsState,
    friends: &FriendsViewState,
    web_view: Option<gpui::AnyElement>,
    show_controller_glyphs: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let top_bar = render_top_bar(
        friends.friends.len(),
        state.user_avatar.as_deref(),
        colors,
        on_action,
    );

    let page_content = match state.page {
        DeckPage::Home => div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_home_page(state, games, colors, on_action)),
        DeckPage::Library => div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_library_page(
                state,
                games,
                game_detail,
                show_controller_glyphs,
                colors,
                on_action,
            )),
        DeckPage::GameDetail(app_id) => {
            if let Some(game) = games.iter().find(|g| g.app_id == app_id) {
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(render_game_detail(game, game_detail, colors, on_action))
            } else {
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(render_library_page(
                        state,
                        games,
                        game_detail,
                        show_controller_glyphs,
                        colors,
                        on_action,
                    ))
            }
        }
        DeckPage::WebView => {
            let mut slot = div().flex_1().min_h_0().overflow_hidden().flex().flex_col();
            if let Some(wv) = web_view {
                slot = slot.child(wv);
            }
            slot
        }
        DeckPage::Settings => div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_settings(settings, colors, on_action)),
        DeckPage::Friends => div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_friends_view(friends, colors, on_action)),
        DeckPage::Downloads => div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_downloads_page(colors)),
    };

    let page_key: u64 = state.nav_generation.wrapping_mul(1_000_000)
        + match state.page {
            DeckPage::Home => 0,
            DeckPage::Library => 1,
            DeckPage::GameDetail(app_id) => 10_000 + u64::from(app_id),
            DeckPage::WebView => 2,
            DeckPage::Settings => 3,
            DeckPage::Friends => 4,
            DeckPage::Downloads => 5,
        };

    let can_show_back =
        state.can_go_back && !matches!(state.page, DeckPage::Home | DeckPage::Library);
    let needs_back_clearance = can_show_back && !matches!(state.page, DeckPage::GameDetail(_));
    let page_anim_ms = if settings.reduce_motion { 0 } else { 180 };
    let page_slide_px = if settings.reduce_motion { 0.0 } else { 12.0 };

    let content_area = div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .when(needs_back_clearance, |el| el.pt(px(44.0)))
                .flex()
                .flex_col()
                .child(page_content)
                .with_animation(
                    ("deck-page-transition", page_key),
                    Animation::new(Duration::from_millis(page_anim_ms))
                        .with_easing(ease_out_quint()),
                    move |el, delta| el.opacity(delta).mt(px((1.0 - delta) * page_slide_px)),
                ),
        );

    let hints_bar = render_hints_bar(state.page, show_controller_glyphs, colors, on_action);

    let mut root = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .bg(rgb(colors.bg_window))
        .text_color(rgb(colors.text_primary))
        .child(top_bar)
        .child(content_area)
        .child(hints_bar);

    if can_show_back && !state.steam_menu_open && !state.quick_access_open {
        let on_back = on_action.clone();
        root = root.child(
            div()
                .id("deck-float-back")
                .absolute()
                .top(px(64.0))
                .left(px(16.0))
                .px(px(12.0))
                .py(px(7.0))
                .rounded(px(999.0))
                .bg(rgb(colors.bg_elevated))
                .occlude()
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_surface_alt)))
                .on_click(move |_ev, win, cx| {
                    on_back(UiAction::NavigateBack, win, cx);
                })
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(icon_svg(IconId::ArrowLeft, 14.0, colors.text_primary))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child("Back"),
                )
                .with_animation(
                    "deck-float-back-fade",
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * -4.0)),
                ),
        );
    }

    if state.steam_menu_open {
        root = root.child(render_steam_menu_overlay(state.page, colors, on_action));
    }

    if state.quick_access_open {
        root = root.child(render_quick_access_overlay(
            state.quick_access_tab,
            friends,
            colors,
            on_action,
        ));
    }

    root
}

fn render_top_bar(
    friend_count: usize,
    user_avatar: Option<&std::path::Path>,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_menu = on_action.clone();
    let on_home = on_action.clone();
    let on_library = on_action.clone();
    let on_search = on_action.clone();
    let on_friends = on_action.clone();
    let on_downloads = on_action.clone();
    let on_settings = on_action.clone();
    let on_globe = on_action.clone();
    let on_qam = on_action.clone();

    let floating_pill = |id: &'static str, icon: IconId, label: Option<&'static str>| {
        let mut el = div()
            .id(id)
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(rgb(colors.bg_surface))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.bg_elevated)))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(icon_svg(icon, 14.0, colors.text_secondary));
        if let Some(text) = label {
            el = el.child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(colors.text_primary))
                    .child(text),
            );
        }
        el
    };

    let left_group = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            floating_pill("deck-float-menu", IconId::MoreHorizontal, Some("Menu")).on_click(
                move |_ev, win, cx| {
                    on_menu(UiAction::ToggleSteamMenu, win, cx);
                },
            ),
        )
        .child(
            floating_pill("deck-float-home", IconId::Home, None).on_click(move |_ev, win, cx| {
                on_home(UiAction::SetDeckPage(DeckPage::Home), win, cx);
            }),
        )
        .child(
            floating_pill("deck-float-library", IconId::Library, None).on_click(
                move |_ev, win, cx| {
                    on_library(UiAction::SetDeckPage(DeckPage::Library), win, cx);
                },
            ),
        )
        .child(
            div()
                .id("deck-topbar-search")
                .px(px(14.0))
                .py(px(6.0))
                .rounded(px(999.0))
                .bg(rgb(colors.bg_input))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_surface)))
                .on_click(move |_ev, win, cx| {
                    on_search(
                        UiAction::ShowNotice {
                            title: "Global Search".to_string(),
                            reason: "Interactive Deck keyboard / search modal is pending live input focus wiring.".to_string(),
                        },
                        win,
                        cx,
                    );
                })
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
        );

    let right_group = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            floating_pill("deck-float-friends", IconId::Users, Some("Friends"))
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(1.0))
                        .rounded(px(999.0))
                        .bg(rgb(colors.bg_elevated))
                        .text_xs()
                        .text_color(rgb(colors.status_online))
                        .child(SharedString::from(friend_count.to_string())),
                )
                .on_click(move |_ev, win, cx| {
                    on_friends(UiAction::SetDeckPage(DeckPage::Friends), win, cx);
                }),
        )
        .child(
            floating_pill("deck-float-downloads", IconId::Download, None).on_click(
                move |_ev, win, cx| {
                    on_downloads(UiAction::SetDeckPage(DeckPage::Downloads), win, cx);
                },
            ),
        )
        .child(
            floating_pill("deck-topbar-settings", IconId::Settings, None).on_click(
                move |_ev, win, cx| {
                    on_settings(UiAction::SetDeckPage(DeckPage::Settings), win, cx);
                },
            ),
        )
        .child(
            floating_pill("deck-topbar-globe", IconId::Globe, None).on_click(
                move |_ev, win, cx| {
                    on_globe(
                        UiAction::ShowNotice {
                            title: "Network Status".to_string(),
                            reason: "Running in offline-safe mode with local Steam fixtures (Steam CM network calls are isolated).".to_string(),
                        },
                        win,
                        cx,
                    );
                },
            ),
        )
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .px(px(4.0))
                .child("14:55"),
        )
        .child(
            {
                let mut avatar_btn = div()
                    .id("deck-topbar-avatar")
                    .w(px(32.0))
                    .h(px(32.0))
                    .rounded(px(8.0))
                    .border_2()
                    .border_color(rgb(colors.status_online))
                    .bg(rgb(colors.bg_surface))
                    .overflow_hidden()
                    .cursor_pointer()
                    .on_click(move |_ev, win, cx| {
                        on_qam(
                            UiAction::OpenExternalWeb(
                                "https://steamcommunity.com/my/profile".to_string(),
                            ),
                            win,
                            cx,
                        );
                    })
                    .flex()
                    .items_center()
                    .justify_center();
                if let Some(avatar_path) = user_avatar {
                    avatar_btn = avatar_btn.child(
                        img(avatar_path.to_path_buf())
                            .w_full()
                            .h_full()
                            .object_fit(ObjectFit::Cover),
                    );
                } else {
                    avatar_btn = avatar_btn.child(icon_svg(
                        IconId::SteamAvatarDefault,
                        22.0,
                        colors.text_primary,
                    ));
                }
                avatar_btn
            },
        );

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(52.0))
        .px(px(16.0))
        .bg(rgb(colors.bg_topbar))
        .child(left_group)
        .child(right_group)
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

    let mut news_grid = div().flex().flex_row().flex_wrap().gap(px(14.0));
    if state.news_items.is_empty() {
        news_grid = news_grid.child(
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(colors.bg_surface))
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child("Loading recent news for your games..."),
        );
    } else {
        for (idx, item) in state.news_items.iter().enumerate() {
            news_grid = news_grid.child(render_deck_news_card(idx, item, colors, on_action));
        }
    }

    div()
        .id("deck-home-scroll")
        .flex_1()
        .min_h_0()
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
        .child(news_grid)
}

fn render_deck_news_card(
    idx: usize,
    item: &NewsCardItem,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> gpui::Stateful<Div> {
    let on_click = on_action.clone();
    let url = item.url.clone();
    let mut card = div()
        .id(("deck-news-card", idx))
        .w(px(340.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .overflow_hidden()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            if !url.is_empty() {
                on_click(UiAction::OpenExternalWeb(url.clone()), win, cx);
            }
        })
        .flex()
        .flex_col();

    if let Some(hdr) = &item.header_image {
        card = card.child(
            img(hdr.clone())
                .w_full()
                .h(px(110.0))
                .object_fit(ObjectFit::Cover),
        );
    }

    card.child(
        div()
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.accent))
                            .child(SharedString::from(item.game_name.clone())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text_muted))
                            .child(SharedString::from(item.date_label.clone())),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.text_primary))
                    .child(SharedString::from(item.title.clone())),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(colors.text_secondary))
                    .child(SharedString::from(item.snippet.clone())),
            ),
    )
}

fn render_library_page(
    state: &DeckModeState,
    games: &[GameItem],
    game_detail: &GameDetailState,
    show_controller_glyphs: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_l1 = on_action.clone();
    let on_r1 = on_action.clone();
    let on_layout = on_action.clone();

    let mut tab_strip = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .px(px(20.0))
        .py(px(10.0))
        .bg(rgb(colors.bg_surface));

    if show_controller_glyphs {
        tab_strip = tab_strip.child(
            div()
                .id("deck-tab-l1")
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_elevated)))
                .on_click(move |_ev, win, cx| {
                    on_l1(UiAction::CycleDeckTab(-1), win, cx);
                })
                .child(controller_glyph_svg(
                    ControllerGlyph::L1,
                    colors.text_primary,
                )),
        );
    }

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
                .px(px(14.0))
                .py(px(6.0))
                .rounded(px(999.0))
                .bg(rgb(if is_active {
                    colors.accent
                } else {
                    colors.bg_surface_alt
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

    if show_controller_glyphs {
        tab_strip = tab_strip.child(
            div()
                .id("deck-tab-r1")
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_elevated)))
                .on_click(move |_ev, win, cx| {
                    on_r1(UiAction::CycleDeckTab(1), win, cx);
                })
                .child(controller_glyph_svg(
                    ControllerGlyph::R1,
                    colors.text_primary,
                )),
        );
    }

    tab_strip = tab_strip.child(
        div()
            .id("deck-lib-layout-toggle")
            .ml(px(12.0))
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(rgb(if state.vertical_library {
                colors.accent
            } else {
                colors.bg_surface_alt
            }))
            .cursor_pointer()
            .hover(|s| {
                s.bg(rgb(if state.vertical_library {
                    colors.accent
                } else {
                    colors.bg_elevated
                }))
            })
            .on_click(move |_ev, win, cx| {
                on_layout(UiAction::ToggleLibraryLayout, win, cx);
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(icon_svg(
                IconId::Library,
                13.0,
                if state.vertical_library {
                    colors.bg_window
                } else {
                    colors.text_secondary
                },
            ))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(if state.vertical_library {
                        colors.bg_window
                    } else {
                        colors.text_primary
                    }))
                    .child(if state.vertical_library {
                        "Vertical"
                    } else {
                        "Grid"
                    }),
            ),
    );

    if state.vertical_library {
        let filter = match state.active_tab {
            DeckTab::Installed => LibraryFilter::Installed,
            DeckTab::Favorites => LibraryFilter::Favorites,
            _ => LibraryFilter::All,
        };
        let selected_app_id = state
            .selected_app_id
            .or_else(|| games.first().map(|g| g.app_id));
        let lib_state = LibraryState {
            games: games.to_vec(),
            search_query: String::new(),
            filter,
            selected_app_id,
        };
        let detail_or_home = if let Some(game) =
            selected_app_id.and_then(|id| lib_state.games.iter().find(|g| g.app_id == id))
        {
            render_game_detail(game, game_detail, colors, on_action).into_any_element()
        } else {
            render_library_home(&lib_state, colors, on_action).into_any_element()
        };

        return div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(tab_strip)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    .child(render_library_sidebar(&lib_state, colors, on_action))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .h_full()
                            .overflow_hidden()
                            .flex()
                            .child(detail_or_home),
                    ),
            );
    }

    let mut grid = div()
        .id("deck-library-grid")
        .flex_1()
        .min_h_0()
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
                .rounded(px(10.0))
                .overflow_hidden()
                .bg(rgb(colors.bg_surface))
                .cursor_pointer()
                .hover(|s| s.opacity(0.92))
                .on_click(move |_ev, win, cx| {
                    on_card(UiAction::SetDeckPage(DeckPage::GameDetail(app_id)), win, cx);
                });

            if is_focused {
                card = card
                    .border(px(FOCUS_RING_WIDTH_PX))
                    .border_color(rgb(colors.accent));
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
        .min_h_0()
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
) -> gpui::Stateful<Div> {
    let on_backdrop = on_action.clone();

    let items: [(&str, Option<DeckPage>); 7] = [
        ("Home", Some(DeckPage::Home)),
        ("Library", Some(DeckPage::Library)),
        ("Store", None),
        ("Friends & Chat", Some(DeckPage::Friends)),
        ("Media", None),
        ("Downloads", Some(DeckPage::Downloads)),
        ("Settings", Some(DeckPage::Settings)),
    ];

    let mut drawer = div()
        .w(px(260.0))
        .h_full()
        .p(px(16.0))
        .bg(rgb(colors.bg_sidebar))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .pb(px(10.0))
                .child(render_vapourust_brand_badge(colors)),
        );

    for (idx, (label, target_page)) in items.into_iter().enumerate() {
        let is_active = target_page == Some(current_page);
        let on_item = on_action.clone();
        drawer = drawer.child(
            div()
                .id(("steam-menu-item", idx as u32))
                .px(px(12.0))
                .py(px(10.0))
                .rounded(px(8.0))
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
                    } else if label == "Store" {
                        on_item(
                            UiAction::ExecuteMenuAction(crate::menus::MenuAction::OpenStore),
                            win,
                            cx,
                        );
                    } else {
                        on_item(
                            UiAction::ShowNotice {
                                title: label.to_string(),
                                reason: format!("{label} action is not wired to a live backend in this offline build."),
                            },
                            win,
                            cx,
                        );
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
        .id("steam-menu-overlay-root")
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .flex_row()
        .child(
            div()
                .id("steam-menu-drawer-box")
                .h_full()
                .occlude()
                .on_click(|_ev, _win, cx| {
                    cx.stop_propagation();
                })
                .child(drawer)
                .with_animation(
                    "steam-menu-slide",
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.ml(px(-260.0 * (1.0 - delta))).opacity(delta),
                ),
        )
        .child(
            div()
                .id("steam-menu-backdrop")
                .flex_1()
                .h_full()
                .occlude()
                .bg(rgba(0x00000099))
                .on_click(move |_ev, win, cx| {
                    on_backdrop(UiAction::CloseSteamMenu, win, cx);
                })
                .with_animation(
                    "steam-menu-backdrop-fade",
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta),
                ),
        )
}

fn render_quick_access_overlay(
    active_tab: QuickAccessTab,
    friends: &FriendsViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> gpui::Stateful<Div> {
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

    let mut body = div()
        .id("qam-body-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(8.0));

    match active_tab {
        QuickAccessTab::Friends => {
            let on_open_friends = on_action.clone();
            body = body.child(
                div()
                    .id("qam-open-friends")
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(colors.accent))
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.bg_window))
                    .cursor_pointer()
                    .on_click(move |_ev, win, cx| {
                        on_open_friends(UiAction::SetNav(crate::actions::NavTab::Friends), win, cx);
                    })
                    .child("Open Friends & Chat"),
            );
            if friends.friends.is_empty() {
                body = body.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.bg_surface))
                        .text_xs()
                        .text_color(rgb(colors.text_muted))
                        .child("No friends synced yet."),
                );
            } else {
                for (idx, friend) in friends.friends.iter().take(20).enumerate() {
                    let on_f = on_action.clone();
                    body = body.child(
                        div()
                            .id(("qam-friend-row", idx))
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(6.0))
                            .bg(rgb(colors.bg_surface))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(colors.bg_elevated)))
                            .on_click(move |_ev, win, cx| {
                                on_f(UiAction::SelectFriend(idx), win, cx);
                                on_f(UiAction::SetNav(crate::actions::NavTab::Friends), win, cx);
                            })
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(rgb(colors.text_primary))
                                    .child(SharedString::from(friend.name.clone())),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.text_muted))
                                    .child(SharedString::from(friend.status.label())),
                            ),
                    );
                }
            }
        }
        QuickAccessTab::Notifications => {
            body = body.child(
                div()
                    .p(px(12.0))
                    .rounded(px(6.0))
                    .bg(rgb(colors.bg_surface))
                    .text_xs()
                    .text_color(rgb(colors.text_secondary))
                    .child("No new notifications."),
            );
        }
        QuickAccessTab::QuickSettings => {
            let on_layout = on_action.clone();
            let on_sync = on_action.clone();
            let on_signout = on_action.clone();
            let qam_btns: Vec<(&'static str, UiAction)> = vec![
                (
                    "Theme: COSMIC Dark",
                    UiAction::SetTheme(crate::theme::ThemeId::CosmicDark),
                ),
                (
                    "Theme: Qt6 Breeze",
                    UiAction::SetTheme(crate::theme::ThemeId::Qt6Breeze),
                ),
                (
                    "Theme: Steam Classic",
                    UiAction::SetTheme(crate::theme::ThemeId::SteamClassic),
                ),
                ("Toggle Library Layout", UiAction::ToggleLibraryLayout),
                ("Open Full Settings", UiAction::OpenSettings),
                (
                    "Refresh Library",
                    UiAction::SetNav(crate::actions::NavTab::Library),
                ),
                ("Sign Out", UiAction::RequestSignOut),
            ];
            for (idx, (label, act)) in qam_btns.into_iter().enumerate() {
                let on_b = match idx {
                    3 => on_layout.clone(),
                    5 => on_sync.clone(),
                    6 => on_signout.clone(),
                    _ => on_action.clone(),
                };
                body = body.child(
                    div()
                        .id(("qam-qs-btn", idx))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.bg_surface))
                        .text_xs()
                        .text_color(rgb(colors.text_primary))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_elevated)))
                        .on_click(move |_ev, win, cx| {
                            on_b(act.clone(), win, cx);
                        })
                        .child(label),
                );
            }
        }
    }

    let panel_content = div()
        .relative()
        .flex_1()
        .h_full()
        .p(px(16.0))
        .bg(rgb(colors.bg_sidebar))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            img(crate::icons::holo_sidebar_image())
                .absolute()
                .inset_0()
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Cover),
        )
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(active_tab.label()),
        )
        .child(body);

    div()
        .id("qam-overlay-root")
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .flex_row()
        .child(
            div()
                .id("qam-backdrop")
                .flex_1()
                .h_full()
                .occlude()
                .bg(rgba(0x00000099))
                .on_click(move |_ev, win, cx| {
                    on_backdrop(UiAction::CloseQuickAccess, win, cx);
                }),
        )
        .child(
            div()
                .id("qam-drawer-box")
                .w(px(360.0))
                .h_full()
                .occlude()
                .on_click(|_ev, _win, cx| {
                    cx.stop_propagation();
                })
                .flex()
                .flex_row()
                .child(panel_content)
                .child(rail)
                .with_animation(
                    "qam-slide",
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.mr(px(-360.0 * (1.0 - delta))).opacity(delta),
                ),
        )
}

fn render_hints_bar(
    _page: DeckPage,
    show_controller_glyphs: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_steam = on_action.clone();
    let on_filter = on_action.clone();
    let on_sort = on_action.clone();
    let on_options = on_action.clone();
    let on_back = on_action.clone();
    let on_qam = on_action.clone();

    if !show_controller_glyphs {
        return div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(px(42.0))
            .px(px(20.0))
            .bg(rgb(colors.bg_topbar))
            .child(
                div()
                    .id("deck-hint-steam")
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(colors.bg_surface)))
                    .on_click(move |_ev, win, cx| {
                        on_steam(UiAction::ToggleSteamMenu, win, cx);
                    })
                    .child(render_vapourust_brand_badge(colors)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("deck-hint-filter-mouse")
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(8.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(colors.bg_surface)))
                            .on_click(move |_ev, win, cx| {
                                on_filter(UiAction::CycleDeckFilter, win, cx);
                            })
                            .text_xs()
                            .text_color(rgb(colors.text_secondary))
                            .child("Filter"),
                    )
                    .child(
                        div()
                            .id("deck-hint-sort-mouse")
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(8.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(colors.bg_surface)))
                            .on_click(move |_ev, win, cx| {
                                on_sort(UiAction::CycleDeckSort, win, cx);
                            })
                            .text_xs()
                            .text_color(rgb(colors.text_secondary))
                            .child("Sort By"),
                    )
                    .child(
                        div()
                            .id("deck-hint-qam")
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(8.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(colors.bg_surface)))
                            .on_click(move |_ev, win, cx| {
                                on_qam(UiAction::ToggleQuickAccess, win, cx);
                            })
                            .text_xs()
                            .text_color(rgb(colors.text_secondary))
                            .child("Quick Access"),
                    ),
            );
    }

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(42.0))
        .px(px(20.0))
        .bg(rgb(colors.bg_topbar))
        .child(
            div()
                .id("deck-hint-steam")
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_steam(UiAction::ToggleSteamMenu, win, cx);
                })
                .child(controller_glyph_svg(ControllerGlyph::Steam, colors.text_primary))
                .child(render_vapourust_brand_badge(colors)),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .child(
                    div()
                        .id("deck-hint-filter")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_filter(UiAction::CycleDeckFilter, win, cx);
                        })
                        .child(hint_item(ControllerGlyph::X, "FILTER", colors)),
                )
                .child(
                    div()
                        .id("deck-hint-sort")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_sort(UiAction::CycleDeckSort, win, cx);
                        })
                        .child(hint_item(ControllerGlyph::Y, "SORT BY", colors)),
                )
                .child(
                    div()
                        .id("deck-hint-options")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_options(
                                UiAction::ShowNotice {
                                    title: "Library Options".to_string(),
                                    reason: "Collection & game context options are available from the game's settings gear or right-click menu.".to_string(),
                                },
                                win,
                                cx,
                            );
                        })
                        .child(hint_item(ControllerGlyph::Options, "OPTIONS", colors)),
                )
                .child(hint_item(ControllerGlyph::A, "SELECT", colors))
                .child(
                    div()
                        .id("deck-hint-back")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_back(UiAction::NavigateBack, win, cx);
                        })
                        .child(hint_item(ControllerGlyph::B, "BACK", colors)),
                )
                .child(
                    div()
                        .id("deck-hint-qam")
                        .cursor_pointer()
                        .on_click(move |_ev, win, cx| {
                            on_qam(UiAction::ToggleQuickAccess, win, cx);
                        })
                        .child(hint_item(ControllerGlyph::QuickAccess, "QAM", colors)),
                ),
        )
}

fn hint_item(glyph: ControllerGlyph, label: &'static str, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(controller_glyph_svg(glyph, colors.text_primary))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(label),
        )
}

fn render_vapourust_brand_badge(colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            img(vapourust_logo_image())
                .h(px(22.0))
                .w(px(66.0))
                .object_fit(ObjectFit::Contain),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .line_height(px(12.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child(vapourust_build_version()),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .line_height(px(10.0))
                        .text_color(rgb(colors.text_muted))
                        .child(vapourust_build_date()),
                ),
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
    fn quick_access_has_three_tabs() {
        assert_eq!(QuickAccessTab::ALL.len(), 3);
        assert_eq!(QuickAccessTab::default(), QuickAccessTab::Friends);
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
