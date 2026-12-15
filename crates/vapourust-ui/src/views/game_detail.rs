//! Game detail view with hero header, action bar, subnav strip, and modals.

use crate::actions::{OnAction, UiAction};
use crate::components::modal_shell;
use crate::icons::{icon_svg, IconId};
use crate::menus::MenuId;
use crate::theme::ThemeColors;
use crate::views::library::GameItem;
use gpui::{div, img, prelude::*, px, rgb, rgba, Div, ObjectFit, SharedString};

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

/// Renders the game detail view with hero header, action bar, subnav strip,
/// tab content, and optional review/achievements modals.
pub fn render_game_detail(
    game: &GameItem,
    detail: &GameDetailState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> gpui::Stateful<Div> {
    let mut root = div()
        .id("game-detail-scroll")
        .relative()
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .bg(rgb(colors.bg_window))
        .flex()
        .flex_col()
        .child(render_hero_header(game, colors))
        .child(render_action_bar(game, colors, on_action))
        .child(render_cloud_divider(colors))
        .child(render_subnav_strip(detail.active_tab, colors, on_action))
        .child(render_tab_body(game, detail, colors));

    if detail.show_review_modal {
        root = root.child(render_modal_overlay(render_review_modal(
            game, colors, on_action,
        )));
    } else if detail.show_achievements_modal {
        root = root.child(render_modal_overlay(render_achievements_modal(
            game, colors, on_action,
        )));
    }

    root
}

fn render_hero_header(game: &GameItem, colors: &ThemeColors) -> Div {
    let mut hero = div()
        .relative()
        .w_full()
        .h(px(240.0))
        .overflow_hidden()
        .bg(rgb(colors.bg_surface))
        .border_b_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .justify_end();

    if let Some(hero_path) = &game.artwork.hero {
        hero = hero.child(
            img(hero_path.clone())
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover),
        );
    }

    // Subtle dark bottom scrim (flat semi-transparent overlay, no gradients)
    hero = hero.child(
        div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(px(120.0))
            .bg(rgba(0x0b0d10cc)),
    );

    let foreground =
        if let Some(logo_path) = &game.artwork.logo {
            div().relative().px(px(24.0)).py(px(20.0)).child(
                img(logo_path.clone())
                    .max_h(px(110.0))
                    .max_w(px(360.0))
                    .object_fit(ObjectFit::Contain),
            )
        } else {
            div()
                .relative()
                .px(px(24.0))
                .py(px(20.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(div().text_xs().text_color(rgb(colors.text_muted)).child(
                    SharedString::from(format!("APP {} - {}", game.app_id, game.collection)),
                ))
                .child(
                    div()
                        .text_2xl()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(colors.text_primary))
                        .child(SharedString::from(game.name.clone())),
                )
        };

    hero.child(foreground)
}

fn render_action_bar(game: &GameItem, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let play_label = if game.installed { "PLAY" } else { "INSTALL" };
    let app_id = game.app_id;
    let on_play = on_action.clone();
    let on_fav = on_action.clone();
    let on_review = on_action.clone();
    let on_ach = on_action.clone();
    let on_settings = on_action.clone();

    let play_btn = div()
        .id("game-detail-play")
        .px(px(18.0))
        .py(px(8.0))
        .rounded(px(4.0))
        .bg(rgb(colors.play_green))
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(move |_ev, win, cx| {
            on_play(UiAction::LaunchGame(app_id), win, cx);
        })
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(icon_svg(IconId::PlayFilled, 14.0, colors.text_primary))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(play_label.to_string())),
        );

    let fav_icon = if game.favorite {
        IconId::StarFilled
    } else {
        IconId::Star
    };
    let fav_color = if game.favorite {
        colors.accent
    } else {
        colors.text_secondary
    };

    let fav_btn = div()
        .id("game-detail-favorite")
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_fav(UiAction::ToggleFavorite(app_id), win, cx);
        })
        .child(icon_svg(fav_icon, 16.0, fav_color));

    let review_btn = div()
        .id("game-detail-review")
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_review(UiAction::ToggleReviewModal(true), win, cx);
        })
        .text_xs()
        .text_color(rgb(colors.text_primary))
        .child("Write Review");

    let ach_btn = div()
        .id("game-detail-achievements")
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_ach(UiAction::ToggleAchievementsModal(true), win, cx);
        })
        .text_xs()
        .text_color(rgb(colors.text_primary))
        .child("Achievements");

    let settings_btn = div()
        .id("game-detail-settings")
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_settings(
                UiAction::OpenMenu(MenuId::GameContext, Some(app_id)),
                win,
                cx,
            );
        })
        .child(icon_svg(IconId::Settings, 16.0, colors.text_secondary));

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
                .child(play_btn)
                .child(render_stat_block("LAST PLAYED", &game.last_played, colors))
                .child(render_stat_block(
                    "PLAY TIME",
                    &format!("{:.1} hrs", game.playtime_hours),
                    colors,
                ))
                .child(render_stat_block("DISK USAGE", &game.size_label, colors)),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(fav_btn)
                .child(review_btn)
                .child(ach_btn)
                .child(settings_btn),
        )
}

fn render_cloud_divider(colors: &ThemeColors) -> Div {
    div()
        .w_full()
        .px(px(24.0))
        .py(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_b_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(icon_svg(IconId::Cloud, 14.0, colors.accent))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_secondary))
                .child("STEAM CLOUD: UP TO DATE"),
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

fn render_subnav_strip(
    active_tab: GameDetailTab,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let mut strip = div()
        .w_full()
        .px(px(24.0))
        .py(px(10.0))
        .border_b_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0));

    for (idx, tab) in GameDetailTab::ALL.iter().copied().enumerate() {
        let is_active = tab == active_tab;
        let on_click = on_action.clone();
        let item = div()
            .id(("game-detail-tab", idx as u32))
            .px(px(14.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(rgb(if is_active {
                colors.accent
            } else {
                colors.bg_surface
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
                on_click(UiAction::SetGameDetailTab(tab), win, cx);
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

fn render_review_modal(game: &GameItem, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_cancel = on_action.clone();
    let on_submit = on_action.clone();

    let cancel_btn = div()
        .id("review-cancel")
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface_alt))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_cancel(UiAction::ToggleReviewModal(false), win, cx);
        })
        .text_xs()
        .text_color(rgb(colors.text_primary))
        .child("Cancel");

    let submit_btn = div()
        .id("review-submit")
        .px(px(14.0))
        .py(px(7.0))
        .rounded(px(4.0))
        .bg(rgb(colors.play_green))
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(move |_ev, win, cx| {
            on_submit(UiAction::ToggleReviewModal(false), win, cx);
        })
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(colors.text_primary))
        .child("Post Review");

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
                .child(cancel_btn)
                .child(submit_btn),
        );

    modal_shell("Write a Review", body, colors)
}

fn render_achievements_modal(game: &GameItem, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let on_close = on_action.clone();
    let close_btn = div()
        .id("achievements-close")
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface_alt))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_close(UiAction::ToggleAchievementsModal(false), win, cx);
        })
        .text_xs()
        .text_color(rgb(colors.text_primary))
        .child("Close");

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
        .child(div().flex().flex_row().justify_end().child(close_btn));

    modal_shell("Achievements", body, colors)
}
