//! Game detail view with hero header, action bar, subnav strip, and modals.

use crate::components::{btn_play, btn_secondary, modal_shell};
use crate::theme::ThemeColors;
use crate::views::library::GameItem;
use gpui::{div, prelude::*, px, rgb, Div, SharedString};

/// Active sub-navigation tab in the game detail view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameDetailTab {
    #[default]
    StorePage,
    CommunityHub,
    Discussions,
    Guides,
    Support,
    Notes,
}

impl GameDetailTab {
    fn label(self) -> &'static str {
        match self {
            Self::StorePage => "Store Page",
            Self::CommunityHub => "Community Hub",
            Self::Discussions => "Discussions",
            Self::Guides => "Guides",
            Self::Support => "Support",
            Self::Notes => "Notes",
        }
    }

    const ALL: [Self; 6] = [
        Self::StorePage,
        Self::CommunityHub,
        Self::Discussions,
        Self::Guides,
        Self::Support,
        Self::Notes,
    ];
}

/// UI state for the game detail view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GameDetailState {
    pub active_tab: GameDetailTab,
    pub show_review_modal: bool,
    pub show_achievements_modal: bool,
    pub notes_text: String,
}

/// Renders the game detail view with hero header, action bar, transparent subnav strip,
/// tab content, and optional review/achievements modals.
pub fn render_game_detail(game: &GameItem, detail: &GameDetailState, colors: &ThemeColors) -> Div {
    let mut root = div()
        .relative()
        .flex_1()
        .h_full()
        .bg(rgb(colors.bg_window))
        .flex()
        .flex_col()
        .child(render_hero_header(game, colors))
        .child(render_action_bar(game, colors))
        .child(render_subnav_strip(detail.active_tab, colors))
        .child(render_tab_body(game, detail, colors));

    if detail.show_review_modal {
        root = root.child(render_modal_overlay(render_review_modal(game, colors)));
    } else if detail.show_achievements_modal {
        root = root.child(render_modal_overlay(render_achievements_modal(
            game, colors,
        )));
    }

    root
}

fn render_hero_header(game: &GameItem, colors: &ThemeColors) -> Div {
    div()
        .w_full()
        .h(px(180.0))
        .px(px(24.0))
        .py(px(20.0))
        .bg(rgb(colors.bg_surface))
        .border_b_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .justify_end()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(SharedString::from(format!(
                    "APP {} - {}",
                    game.app_id, game.collection
                ))),
        )
        .child(
            div()
                .text_2xl()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(game.name.clone())),
        )
}

fn render_action_bar(game: &GameItem, colors: &ThemeColors) -> Div {
    let play_label = if game.installed { "PLAY" } else { "INSTALL" };

    div()
        .w_full()
        .px(px(24.0))
        .py(px(16.0))
        .bg(rgb(colors.bg_surface_alt))
        .border_b_1()
        .border_color(rgb(colors.bg_elevated))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(20.0))
                .child(btn_play("game-detail-play", play_label, colors))
                .child(render_stat_block(
                    "PLAYTIME",
                    &format!("{:.1} hrs", game.playtime_hours),
                    colors,
                ))
                .child(render_stat_block("LAST PLAYED", &game.last_played, colors))
                .child(render_stat_block("DISK USAGE", &game.size_label, colors)),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(btn_secondary("game-detail-review", "Write Review", colors))
                .child(btn_secondary(
                    "game-detail-achievements",
                    "Achievements",
                    colors,
                )),
        )
}

fn render_stat_block(label: &str, value: &str, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child(SharedString::from(label.to_string())),
        )
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(value.to_string())),
        )
}

fn render_subnav_strip(active_tab: GameDetailTab, colors: &ThemeColors) -> Div {
    let mut strip = div()
        .w_full()
        .px(px(24.0))
        .border_b_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(20.0));

    for tab in GameDetailTab::ALL {
        let is_active = tab == active_tab;
        let item = div()
            .py(px(12.0))
            .border_b_2()
            .border_color(rgb(if is_active {
                colors.accent
            } else {
                colors.bg_window
            }))
            .text_xs()
            .font_weight(if is_active {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .text_color(rgb(if is_active {
                colors.text_primary
            } else {
                colors.text_secondary
            }))
            .child(SharedString::from(tab.label().to_string()));

        strip = strip.child(item);
    }

    strip
}

fn render_tab_body(game: &GameItem, detail: &GameDetailState, colors: &ThemeColors) -> Div {
    let content = match detail.active_tab {
        GameDetailTab::Notes => {
            let notes_display = if detail.notes_text.is_empty() {
                "No personal notes yet for this game.".to_string()
            } else {
                detail.notes_text.clone()
            };

            div()
                .p(px(16.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_sm()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(notes_display))
        }
        other => div()
            .p(px(16.0))
            .rounded(px(6.0))
            .bg(rgb(colors.bg_surface))
            .border_1()
            .border_color(rgb(colors.bg_surface_alt))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.text_primary))
                    .child(SharedString::from(format!(
                        "{} - {}",
                        game.name,
                        other.label()
                    ))),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(colors.text_secondary))
                    .child("Lightweight WebView placeholder for Steam web content."),
            ),
    };

    div().flex_1().p(px(24.0)).child(content)
}

fn render_modal_overlay(modal: Div) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(modal)
}

fn render_review_modal(game: &GameItem, colors: &ThemeColors) -> Div {
    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(format!(
                    "Share your review for {} ({:.1} hrs on record).",
                    game.name, game.playtime_hours
                ))),
        )
        .child(
            div()
                .h(px(96.0))
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_input))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child("Write your review here..."),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .child(btn_secondary("review-cancel", "Cancel", colors))
                .child(btn_play("review-submit", "Post Review", colors)),
        );

    modal_shell("Write a Review", body, colors)
}

fn render_achievements_modal(game: &GameItem, colors: &ThemeColors) -> Div {
    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(format!(
                    "Unlocked 12 of 15 achievements in {}.",
                    game.name
                ))),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_xs()
                .text_color(rgb(colors.text_primary))
                .child("Lab Rat - Completed all test chambers"),
        )
        .child(div().flex().flex_row().justify_end().child(btn_secondary(
            "achievements-close",
            "Close",
            colors,
        )));

    modal_shell("Achievements", body, colors)
}
