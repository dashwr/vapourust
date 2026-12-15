//! Fullscreen controller-first Deck Mode view and navigation overlays.

use crate::focus_nav::{FocusGrid, FOCUS_RING_WIDTH_PX};
use crate::theme::ThemeColors;
use crate::views::library::GameItem;
use gpui::{div, prelude::*, px, rgb, Div};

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
            Self::AllGames => "All Games",
            Self::Installed => "Installed",
            Self::Favorites => "Favorites",
            Self::Collections => "Collections",
            Self::NonSteam => "Non-Steam",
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
}

impl QuickAccessTab {
    /// All Quick Access tabs in display order.
    pub const ALL: [Self; 4] = [
        Self::Notifications,
        Self::Friends,
        Self::QuickSettings,
        Self::Performance,
    ];

    /// Plain ASCII label for the Quick Access tab strip.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Notifications => "Notifications",
            Self::Friends => "Friends",
            Self::QuickSettings => "Quick Settings",
            Self::Performance => "Performance",
        }
    }
}

/// UI state for Deck Mode.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeckModeState {
    pub active_tab: DeckTab,
    pub steam_menu_open: bool,
    pub quick_access_open: bool,
    pub quick_access_tab: QuickAccessTab,
    pub focus: FocusGrid,
}

/// Renders the fullscreen controller-first Deck Mode layout.
pub fn render_deck_mode(state: &DeckModeState, games: &[GameItem], colors: &ThemeColors) -> Div {
    let mut root = div()
        .flex()
        .flex_col()
        .size_full()
        .bg(rgb(colors.bg_window))
        .text_color(rgb(colors.text_primary));

    // Minimal top bar
    let top_bar = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(40.0))
        .px(px(20.0))
        .bg(rgb(colors.bg_topbar))
        .border_b_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("vapourust Deck"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child("Online"),
        );

    // L1 / R1 tab strip
    let mut tab_strip = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(20.0))
        .py(px(10.0))
        .bg(rgb(colors.bg_surface))
        .border_b_1()
        .border_color(rgb(colors.bg_elevated))
        .child(button_pill("L1", colors));

    for tab in DeckTab::ALL {
        let is_active = tab == state.active_tab;
        let mut tab_el = div()
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(4.0))
            .text_sm()
            .child(tab.label());
        if is_active {
            tab_el = tab_el
                .bg(rgb(colors.accent))
                .text_color(rgb(colors.bg_window))
                .font_weight(gpui::FontWeight::SEMIBOLD);
        } else {
            tab_el = tab_el
                .bg(rgb(colors.bg_surface_alt))
                .text_color(rgb(colors.text_secondary));
        }
        tab_strip = tab_strip.child(tab_el);
    }
    tab_strip = tab_strip.child(button_pill("R1", colors));

    // Main content row (optional left STEAM MENU drawer + game grid + optional right Quick Access drawer)
    let mut main_row = div().flex().flex_1().overflow_hidden();

    if state.steam_menu_open {
        main_row = main_row.child(render_steam_menu_drawer(colors));
    }

    // Game grid
    let mut grid = div()
        .flex()
        .flex_wrap()
        .flex_1()
        .gap(px(16.0))
        .p(px(20.0))
        .overflow_hidden();

    for (idx, game) in games.iter().enumerate() {
        let is_focused = idx == state.focus.focused_index;
        let mut card = div()
            .flex()
            .flex_col()
            .justify_between()
            .w(px(200.0))
            .h(px(120.0))
            .p(px(12.0))
            .rounded(px(6.0))
            .bg(rgb(colors.bg_surface));

        if is_focused {
            card = card
                .border(px(FOCUS_RING_WIDTH_PX))
                .border_color(rgb(colors.accent))
                .bg(rgb(colors.bg_elevated));
        } else {
            card = card.border_1().border_color(rgb(colors.bg_surface_alt));
        }

        let status_label = if game.installed {
            "Installed"
        } else {
            "Not Installed"
        };
        let status_color = if game.installed {
            colors.play_green
        } else {
            colors.text_muted
        };

        card = card
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.text_primary))
                    .child(game.name.clone()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(status_color))
                    .child(status_label),
            );

        grid = grid.child(card);
    }

    main_row = main_row.child(grid);

    if state.quick_access_open {
        main_row = main_row.child(render_quick_access_drawer(state.quick_access_tab, colors));
    }

    // Bottom button hints bar
    let hints_bar = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(36.0))
        .px(px(20.0))
        .bg(rgb(colors.bg_topbar))
        .border_t_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(hint_item("STEAM MENU", "Menu", colors))
                .child(hint_item("QUICK ACCESS", "Quick Access", colors)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(hint_item("A", "SELECT", colors))
                .child(hint_item("B", "BACK", colors)),
        );

    root = root
        .child(top_bar)
        .child(tab_strip)
        .child(main_row)
        .child(hints_bar);

    root
}

fn button_pill(label: &str, colors: &ThemeColors) -> Div {
    div()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_elevated))
        .text_xs()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(colors.text_primary))
        .child(label.to_string())
}

fn hint_item(button: &str, action: &str, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(button_pill(button, colors))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(action.to_string()),
        )
}

fn render_steam_menu_drawer(colors: &ThemeColors) -> Div {
    let items = [
        "Home",
        "Library",
        "Store",
        "Friends & Chat",
        "Downloads",
        "Settings",
        "Power",
    ];
    let mut drawer = div()
        .flex()
        .flex_col()
        .w(px(240.0))
        .h_full()
        .p(px(16.0))
        .gap(px(8.0))
        .bg(rgb(colors.bg_sidebar))
        .border_r_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_muted))
                .pb(px(6.0))
                .child("STEAM MENU"),
        );

    for item in items {
        drawer = drawer.child(
            div()
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_surface))
                .text_sm()
                .text_color(rgb(colors.text_primary))
                .child(item),
        );
    }

    drawer
}

fn render_quick_access_drawer(active: QuickAccessTab, colors: &ThemeColors) -> Div {
    let drawer = div()
        .flex()
        .flex_col()
        .w(px(280.0))
        .h_full()
        .p(px(16.0))
        .gap(px(12.0))
        .bg(rgb(colors.bg_sidebar))
        .border_l_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_muted))
                .child("QUICK ACCESS"),
        );

    let mut tabs = div().flex().flex_wrap().gap(px(6.0));
    for tab in QuickAccessTab::ALL {
        let is_active = tab == active;
        let mut el = div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .text_xs()
            .child(tab.label());
        if is_active {
            el = el
                .bg(rgb(colors.accent))
                .text_color(rgb(colors.bg_window))
                .font_weight(gpui::FontWeight::SEMIBOLD);
        } else {
            el = el
                .bg(rgb(colors.bg_surface))
                .text_color(rgb(colors.text_secondary));
        }
        tabs = tabs.child(el);
    }

    let body = div()
        .flex_1()
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_surface))
        .text_sm()
        .text_color(rgb(colors.text_secondary))
        .child(match active {
            QuickAccessTab::Notifications => "No new notifications.",
            QuickAccessTab::Friends => "Friends online: 0",
            QuickAccessTab::QuickSettings => "Brightness, Wi-Fi, Bluetooth",
            QuickAccessTab::Performance => "FPS Limit: Off | TDP: Auto",
        });

    drawer.child(tabs).child(body)
}
