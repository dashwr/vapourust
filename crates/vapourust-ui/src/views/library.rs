//! Library sidebar and home shelves view for vapourust.

use crate::actions::{OnAction, UiAction};
use crate::artwork::GameArtwork;
use crate::icons::{icon_svg, IconId};
use crate::menus::MenuId;
use crate::theme::ThemeColors;
use gpui::{div, img, prelude::*, px, rgb, Div, ObjectFit, SharedString};

/// View-model representation of a game in the library.
#[derive(Debug, Clone, PartialEq)]
pub struct GameItem {
    pub app_id: u32,
    pub name: String,
    pub installed: bool,
    pub favorite: bool,
    pub size_label: String,
    pub playtime_hours: f32,
    pub last_played: String,
    pub collection: String,
    pub artwork: GameArtwork,
}

/// Filter mode for the library sidebar game list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryFilter {
    #[default]
    All,
    Installed,
    Favorites,
}

/// State for the desktop library view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LibraryState {
    pub games: Vec<GameItem>,
    pub search_query: String,
    pub filter: LibraryFilter,
    pub selected_app_id: Option<u32>,
}

impl LibraryState {
    /// Returns a sanitized demo library state for UI development and tests.
    pub fn sanitized_demo() -> Self {
        Self {
            games: vec![
                GameItem {
                    app_id: 400,
                    name: "Portal".to_string(),
                    installed: true,
                    favorite: true,
                    size_label: "7.8 GB".to_string(),
                    playtime_hours: 14.5,
                    last_played: "Yesterday".to_string(),
                    collection: "Favorites".to_string(),
                    artwork: GameArtwork::default(),
                },
                GameItem {
                    app_id: 220,
                    name: "Half-Life 2".to_string(),
                    installed: true,
                    favorite: true,
                    size_label: "6.5 GB".to_string(),
                    playtime_hours: 28.0,
                    last_played: "3 days ago".to_string(),
                    collection: "Favorites".to_string(),
                    artwork: GameArtwork::default(),
                },
                GameItem {
                    app_id: 730,
                    name: "Counter-Strike 2".to_string(),
                    installed: true,
                    favorite: false,
                    size_label: "42.1 GB".to_string(),
                    playtime_hours: 112.4,
                    last_played: "Today".to_string(),
                    collection: "Multiplayer".to_string(),
                    artwork: GameArtwork::default(),
                },
                GameItem {
                    app_id: 440,
                    name: "Team Fortress 2".to_string(),
                    installed: false,
                    favorite: false,
                    size_label: "24.0 GB".to_string(),
                    playtime_hours: 46.2,
                    last_played: "Last month".to_string(),
                    collection: "Multiplayer".to_string(),
                    artwork: GameArtwork::default(),
                },
            ],
            search_query: String::new(),
            filter: LibraryFilter::All,
            selected_app_id: Some(400),
        }
    }

    /// Returns games matching the active filter and case-insensitive search query.
    pub fn filtered_games(&self) -> Vec<&GameItem> {
        let query = self.search_query.trim().to_lowercase();

        self.games
            .iter()
            .filter(|game| match self.filter {
                LibraryFilter::All => true,
                LibraryFilter::Installed => game.installed,
                LibraryFilter::Favorites => game.favorite,
            })
            .filter(|game| query.is_empty() || game.name.to_lowercase().contains(&query))
            .collect()
    }
}

/// Renders the 260px library sidebar with Home row, search box, filter pills, and game list.
pub fn render_library_sidebar(
    state: &LibraryState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let search_text = if state.search_query.is_empty() {
        "Search by name".to_string()
    } else {
        state.search_query.clone()
    };
    let search_text_color = if state.search_query.is_empty() {
        colors.text_muted
    } else {
        colors.text_primary
    };

    let home_selected = state.selected_app_id.is_none();
    let on_home = on_action.clone();
    let home_row = div()
        .id("sidebar-home-row")
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(4.0))
        .bg(rgb(if home_selected {
            colors.bg_elevated
        } else {
            colors.bg_sidebar
        }))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .on_click(move |_ev, win, cx| {
            on_home(UiAction::SelectGame(None), win, cx);
        })
        .child(icon_svg(IconId::Home, 14.0, colors.text_primary))
        .child(
            div()
                .text_xs()
                .font_weight(if home_selected {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(rgb(colors.text_primary))
                .child("Home"),
        );

    let filter_pills = div()
        .flex()
        .flex_row()
        .gap(px(4.0))
        .child(render_filter_pill(
            "sidebar-filter-all",
            "All",
            LibraryFilter::All,
            state.filter == LibraryFilter::All,
            colors,
            on_action,
        ))
        .child(render_filter_pill(
            "sidebar-filter-installed",
            "Installed",
            LibraryFilter::Installed,
            state.filter == LibraryFilter::Installed,
            colors,
            on_action,
        ))
        .child(render_filter_pill(
            "sidebar-filter-favorites",
            "Favorites",
            LibraryFilter::Favorites,
            state.filter == LibraryFilter::Favorites,
            colors,
            on_action,
        ));

    let mut list = div()
        .id("sidebar-game-list")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.0));
    let filtered = state.filtered_games();
    if filtered.is_empty() {
        list = list.child(
            div()
                .px(px(8.0))
                .py(px(12.0))
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child("No matching games"),
        );
    } else {
        for game in filtered {
            let selected = state.selected_app_id == Some(game.app_id);
            list = list.child(render_sidebar_game_row(game, selected, colors, on_action));
        }
    }

    div()
        .relative()
        .w(px(260.0))
        .h_full()
        .p(px(12.0))
        .bg(rgb(colors.bg_sidebar))
        .border_r_1()
        .border_color(rgb(colors.bg_surface_alt))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            gpui::img(crate::icons::holo_sidebar_image())
                .absolute()
                .inset_0()
                .w_full()
                .h_full()
                .object_fit(gpui::ObjectFit::Cover),
        )
        .child(home_row)
        .child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(4.0))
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
                        .text_color(rgb(search_text_color))
                        .child(SharedString::from(search_text)),
                ),
        )
        .child(filter_pills)
        .child(list)
}

fn render_filter_pill(
    id: &'static str,
    label: &str,
    filter: LibraryFilter,
    active: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    let on_click = on_action.clone();
    div()
        .id(id)
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(4.0))
        .bg(rgb(if active {
            colors.accent
        } else {
            colors.bg_surface
        }))
        .cursor_pointer()
        .hover(|s| {
            s.bg(rgb(if active {
                colors.accent
            } else {
                colors.bg_elevated
            }))
        })
        .on_click(move |_ev, win, cx| {
            on_click(UiAction::SetLibraryFilter(filter), win, cx);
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
        .child(SharedString::from(label.to_string()))
}

fn render_sidebar_game_row(
    game: &GameItem,
    selected: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    let row_bg = if selected {
        colors.bg_elevated
    } else {
        colors.bg_sidebar
    };
    let name_color = if selected {
        colors.text_primary
    } else if game.installed {
        colors.text_secondary
    } else {
        colors.text_muted
    };
    let app_id = game.app_id;
    let on_select = on_action.clone();
    let on_menu = on_action.clone();

    div()
        .id(("sidebar-game", app_id))
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(4.0))
        .bg(rgb(row_bg))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_select(UiAction::SelectGame(Some(app_id)), win, cx);
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .when_some(
            game.artwork
                .icon
                .clone()
                .or_else(|| game.artwork.header.clone()),
            |this, icon_path| {
                this.child(
                    gpui::img(icon_path)
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded(px(3.0))
                        .object_fit(gpui::ObjectFit::Cover),
                )
            },
        )
        .child(
            div()
                .flex_1()
                .overflow_hidden()
                .text_xs()
                .font_weight(if selected {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(rgb(name_color))
                .child(SharedString::from(game.name.clone())),
        )
        .child(
            div()
                .id(("sidebar-game-menu", app_id))
                .p(px(2.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_surface)))
                .on_click(move |ev, win, cx| {
                    cx.stop_propagation();
                    let pos = ev.position();
                    on_menu(
                        UiAction::OpenMenuAt(
                            MenuId::GameContext,
                            Some(app_id),
                            f32::from(pos.x),
                            f32::from(pos.y),
                        ),
                        win,
                        cx,
                    );
                })
                .child(icon_svg(IconId::MoreHorizontal, 14.0, colors.text_muted)),
        )
}

/// Renders the library home view with `What's New`, `Recent Games`, and `All Games` shelves.
pub fn render_library_home(
    state: &LibraryState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    let recent_games: Vec<&GameItem> = state.games.iter().take(6).collect();
    let all_games: Vec<&GameItem> = state.games.iter().collect();

    div()
        .id("library-home-scroll")
        .flex_1()
        .min_h_0()
        .h_full()
        .overflow_y_scroll()
        .p(px(24.0))
        .bg(rgb(colors.bg_window))
        .flex()
        .flex_col()
        .gap(px(24.0))
        .child(render_whats_new_shelf(colors))
        .child(render_game_shelf(
            "Recent Games",
            &recent_games,
            colors,
            on_action,
        ))
        .child(render_game_shelf(
            "All Games",
            &all_games,
            colors,
            on_action,
        ))
}

fn render_whats_new_shelf(colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child("What's New"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(render_news_card(
                    "Counter-Strike 2",
                    "Armory update and map pool adjustments",
                    "Today",
                    colors,
                ))
                .child(render_news_card(
                    "Portal",
                    "Community workshop spotlight: chamber pack",
                    "Yesterday",
                    colors,
                )),
        )
}

fn render_news_card(title: &str, summary: &str, date: &str, colors: &ThemeColors) -> Div {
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

fn render_game_shelf(
    title: &str,
    games: &[&GameItem],
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let mut row = div().flex().flex_row().flex_wrap().gap(px(14.0));
    for game in games {
        row = row.child(render_game_card(game, colors, on_action));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(title.to_string())),
        )
        .child(row)
}

fn render_game_card(
    game: &GameItem,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    let app_id = game.app_id;
    let on_click = on_action.clone();

    let cover = if let Some(cover_path) = &game.artwork.cover_600x900 {
        div()
            .w(px(168.0))
            .h(px(252.0))
            .rounded(px(4.0))
            .overflow_hidden()
            .bg(rgb(colors.bg_surface_alt))
            .child(
                img(cover_path.clone())
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
    } else {
        div()
            .w(px(168.0))
            .h(px(252.0))
            .p(px(12.0))
            .rounded(px(4.0))
            .bg(rgb(colors.bg_surface_alt))
            .border_1()
            .border_color(rgb(colors.bg_elevated))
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
            )
    };

    div()
        .id(("library-home-card", app_id))
        .w(px(168.0))
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(move |_ev, win, cx| {
            on_click(UiAction::SelectGame(Some(app_id)), win, cx);
        })
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(cover)
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(game.name.clone())),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(format!(
                    "{:.1} hrs - {}",
                    game.playtime_hours, game.last_played
                ))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_demo_has_four_expected_games() {
        let state = LibraryState::sanitized_demo();
        assert_eq!(state.games.len(), 4);
        assert_eq!(state.games[0].name, "Portal");
        assert_eq!(state.games[1].name, "Half-Life 2");
        assert_eq!(state.games[2].name, "Counter-Strike 2");
        assert_eq!(state.games[3].name, "Team Fortress 2");
    }

    #[test]
    fn filtered_games_respects_filter_and_query() {
        let mut state = LibraryState::sanitized_demo();

        assert_eq!(state.filtered_games().len(), 4);

        state.filter = LibraryFilter::Installed;
        assert_eq!(state.filtered_games().len(), 3);

        state.filter = LibraryFilter::Favorites;
        assert_eq!(state.filtered_games().len(), 2);

        state.filter = LibraryFilter::All;
        state.search_query = "portal".to_string();
        let matches = state.filtered_games();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].app_id, 400);
    }
}
