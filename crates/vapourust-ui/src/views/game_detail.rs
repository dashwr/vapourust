//! Game detail view with hero header, action bar, Chromium web link bar, and activity feed.

use crate::actions::{GameWebRoute, OnAction, UiAction};
use crate::components::{hover_glow_shadow, hover_inner_highlight, modal_shell, with_alpha};
use crate::icons::{icon_svg, IconId};
use crate::menus::MenuId;
use crate::theme::ThemeColors;
use crate::views::library::GameItem;
use gpui::{
    div, ease_out_quint, img, prelude::*, px, rgb, rgba, Animation, AnimationExt, Div, ObjectFit,
    SharedString,
};
use std::time::Duration;

/// Single achievement entry for a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementEntry {
    pub name: String,
    pub description: String,
    pub achieved: bool,
    pub unlock_time: u64,
    pub icon_path: Option<std::path::PathBuf>,
}

/// UI state for the game detail view.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GameDetailState {
    pub show_review_modal: bool,
    pub show_achievements_modal: bool,
    pub notes_text: String,
    pub achievements: Vec<AchievementEntry>,
    pub achievements_loading: bool,
}

/// Renders the game detail view with hero header, action bar, Chromium link bar,
/// native activity feed, and optional review/achievements modals.
pub fn render_game_detail(
    game: &GameItem,
    detail: &GameDetailState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let scroll_body = div()
        .id("game-detail-scroll")
        .relative()
        .flex_1()
        .min_h_0()
        .h_full()
        .overflow_y_scroll()
        .bg(rgb(colors.bg_window))
        .flex()
        .flex_col()
        .child(render_hero_header(game, colors))
        .child(render_action_bar(game, colors, on_action))
        .child(render_cloud_divider(colors))
        .child(render_web_links_bar(game.app_id, colors, on_action))
        .child(render_activity_body(game, detail, colors, on_action));

    let mut root = div()
        .relative()
        .flex_1()
        .min_h_0()
        .size_full()
        .flex()
        .flex_col()
        .child(scroll_body);

    if detail.show_review_modal {
        root = root.child(render_modal_overlay(
            "review",
            game.app_id,
            UiAction::ToggleReviewModal(false),
            render_review_modal(game, colors, on_action),
            on_action,
        ));
    } else if detail.show_achievements_modal {
        root = root.child(render_modal_overlay(
            "achievements",
            game.app_id,
            UiAction::ToggleAchievementsModal(false),
            render_achievements_modal(game, detail, colors, on_action),
            on_action,
        ));
    }

    root
}

fn render_hero_header(game: &GameItem, colors: &ThemeColors) -> Div {
    let mut hero = div()
        .relative()
        .w_full()
        .h(px(320.0))
        .flex_shrink_0()
        .overflow_hidden()
        .bg(rgb(colors.bg_surface))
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

    // Subtle uniform scrim over hero artwork for readable logo contrast without a hard horizontal cut
    hero = hero.child(div().absolute().inset_0().bg(rgba(0x0b0d1044)));

    let foreground =
        if let Some(logo_path) = &game.artwork.logo {
            div().relative().px(px(28.0)).py(px(24.0)).child(
                div()
                    .w(px(360.0))
                    .h(px(120.0))
                    .flex()
                    .items_end()
                    .justify_start()
                    .child(
                        img(logo_path.clone())
                            .w_full()
                            .h_full()
                            .object_fit(ObjectFit::Contain),
                    ),
            )
        } else {
            div()
                .relative()
                .px(px(28.0))
                .py(px(24.0))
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
    let on_ach = on_action.clone();
    let on_settings = on_action.clone();

    let play_btn = div()
        .id("game-detail-play")
        .px(px(20.0))
        .py(px(9.0))
        .rounded(px(8.0))
        .bg(rgb(colors.play_green))
        .cursor_pointer()
        .hover({
            let play_green = colors.play_green;
            move |s| {
                s.opacity(0.95).shadow(vec![
                    hover_glow_shadow(play_green, 0x66, 14.0, 1.0),
                    hover_inner_highlight(),
                ])
            }
        })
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
        .p(px(9.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover({
            let bg_elevated = colors.bg_elevated;
            let accent = colors.accent;
            move |s| {
                s.bg(rgb(bg_elevated))
                    .border_color(rgba(with_alpha(accent, 0x88)))
                    .shadow(vec![
                        hover_glow_shadow(accent, 0x40, 12.0, 0.5),
                        hover_inner_highlight(),
                    ])
            }
        })
        .on_click(move |_ev, win, cx| {
            on_fav(UiAction::ToggleFavorite(app_id), win, cx);
        })
        .child(icon_svg(fav_icon, 16.0, fav_color));

    let ach_btn = div()
        .id("game-detail-achievements")
        .px(px(14.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover({
            let bg_elevated = colors.bg_elevated;
            let accent = colors.accent;
            move |s| {
                s.bg(rgb(bg_elevated))
                    .border_color(rgba(with_alpha(accent, 0x88)))
                    .shadow(vec![
                        hover_glow_shadow(accent, 0x40, 12.0, 0.5),
                        hover_inner_highlight(),
                    ])
            }
        })
        .on_click(move |_ev, win, cx| {
            on_ach(UiAction::ToggleAchievementsModal(true), win, cx);
        })
        .text_xs()
        .text_color(rgb(colors.text_primary))
        .child("Achievements");

    let settings_btn = div()
        .id("game-detail-settings")
        .p(px(9.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover({
            let bg_elevated = colors.bg_elevated;
            let accent = colors.accent;
            move |s| {
                s.bg(rgb(bg_elevated))
                    .border_color(rgba(with_alpha(accent, 0x88)))
                    .shadow(vec![
                        hover_glow_shadow(accent, 0x40, 12.0, 0.5),
                        hover_inner_highlight(),
                    ])
            }
        })
        .on_click(move |ev, win, cx| {
            let pos = ev.position();
            on_settings(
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

fn render_web_links_bar(app_id: u32, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let mut bar = div()
        .w_full()
        .mx(px(24.0))
        .mt(px(12.0))
        .px(px(12.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0));

    for (idx, route) in GameWebRoute::ALL.iter().copied().enumerate() {
        let on_click = on_action.clone();
        let item = div()
            .id(("game-detail-web-link", idx as u32))
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(|s| {
                s.bg(rgb(colors.bg_elevated))
                    .text_color(rgb(colors.text_primary))
            })
            .on_click(move |_ev, win, cx| {
                on_click(UiAction::OpenGameWebUrl(app_id, route), win, cx);
            })
            .text_xs()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(colors.text_secondary))
            .child(SharedString::from(route.label().to_string()));

        bar = bar.child(item);
    }

    div().w_full().pr(px(48.0)).child(bar)
}

fn render_activity_body(
    game: &GameItem,
    detail: &GameDetailState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_ach = on_action.clone();
    let on_notes = on_action.clone();
    let notes_display = if detail.notes_text.is_empty() {
        "No personal notes yet for this game.".to_string()
    } else {
        detail.notes_text.clone()
    };

    div()
        .flex_1()
        .p(px(24.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_muted))
                .child("ACTIVITY"),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(16.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(320.0))
                        .p(px(16.0))
                        .rounded(px(10.0))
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
                                .child(SharedString::from(format!("{} - Recent Activity", game.name))),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child(SharedString::from(format!(
                                    "Playtime: {:.1} hrs  |  Last played: {}  |  Disk: {}",
                                    game.playtime_hours, game.last_played, game.size_label
                                ))),
                        ),
                )
                .child({
                    let unlocked = detail.achievements.iter().filter(|a| a.achieved).count();
                    let total = detail.achievements.len();
                    let summary_text = if detail.achievements_loading {
                        "Loading achievements...".to_string()
                    } else if total == 0 {
                        "No achievements recorded".to_string()
                    } else {
                        format!("{unlocked} / {total} unlocked")
                    };
                    let mut icons_row = div().flex().flex_row().items_center().gap(px(6.0)).pt(px(2.0));
                    for ach in detail.achievements.iter().filter(|a| a.achieved).take(4) {
                        if let Some(icon_path) = &ach.icon_path {
                            icons_row = icons_row.child(
                                img(icon_path.clone())
                                    .w(px(36.0))
                                    .h(px(36.0))
                                    .rounded(px(4.0))
                                    .object_fit(ObjectFit::Cover),
                            );
                        } else {
                            icons_row = icons_row.child(
                                div()
                                    .w(px(36.0))
                                    .h(px(36.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(colors.bg_elevated))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(icon_svg(IconId::Star, 16.0, colors.accent)),
                            );
                        }
                    }

                    div()
                        .id("game-detail-activity-ach")
                        .w(px(280.0))
                        .p(px(16.0))
                        .rounded(px(10.0))
                        .bg(rgb(colors.bg_surface))
                        .border_1()
                        .border_color(rgb(colors.bg_surface_alt))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_elevated)))
                        .on_click(move |_ev, win, cx| {
                            on_ach(UiAction::ToggleAchievementsModal(true), win, cx);
                        })
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("Achievements"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child(SharedString::from(summary_text)),
                        )
                        .when(
                            detail.achievements.iter().any(|a| a.achieved),
                            |el| el.child(icons_row),
                        )
                })
                .child(
                    div()
                        .id("game-detail-activity-notes")
                        .w(px(280.0))
                        .p(px(16.0))
                        .rounded(px(10.0))
                        .bg(rgb(colors.bg_surface))
                        .border_1()
                        .border_color(rgb(colors.bg_surface_alt))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_elevated)))
                        .on_click(move |_ev, win, cx| {
                            on_notes(
                                UiAction::ShowNotice {
                                    title: "Game Notes".to_string(),
                                    reason: "Rich local notes editor is scheduled for Steam Cloud sync in Stage 06."
                                        .to_string(),
                                },
                                win,
                                cx,
                            );
                        })
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("Notes"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child(SharedString::from(notes_display)),
                        ),
                ),
        )
}

fn render_modal_overlay(
    id_prefix: &'static str,
    key: u32,
    dismiss_action: UiAction,
    modal: Div,
    on_action: &OnAction,
) -> impl IntoElement {
    let on_backdrop = on_action.clone();
    div()
        .id((id_prefix, key))
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .on_click(move |_ev, win, cx| {
            on_backdrop(dismiss_action.clone(), win, cx);
        })
        .with_animation(
            ("modal-backdrop-fade", key),
            Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta),
        )
        .child(
            div()
                .id(("modal-card-wrap", key))
                .occlude()
                .on_click(|_ev, _win, cx| {
                    cx.stop_propagation();
                })
                .child(modal)
                .with_animation(
                    ("modal-card-slide", key),
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 14.0)),
                ),
        )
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
        .hover({
            let play_green = colors.play_green;
            move |s| {
                s.opacity(0.95).shadow(vec![
                    hover_glow_shadow(play_green, 0x66, 14.0, 1.0),
                    hover_inner_highlight(),
                ])
            }
        })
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

fn render_achievements_modal(
    game: &GameItem,
    detail: &GameDetailState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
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

    let unlocked = detail.achievements.iter().filter(|a| a.achieved).count();
    let total = detail.achievements.len();
    let summary = if detail.achievements_loading {
        format!("Loading achievements for {}...", game.name)
    } else if total == 0 {
        format!("No achievements available for {}.", game.name)
    } else {
        format!(
            "Unlocked {unlocked} of {total} achievements in {}.",
            game.name
        )
    };

    let mut list = div()
        .id("achievements-list-scroll")
        .max_h(px(260.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(6.0));

    for ach in &detail.achievements {
        let icon_el = if let Some(icon_path) = &ach.icon_path {
            img(icon_path.clone())
                .w(px(36.0))
                .h(px(36.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        } else {
            div()
                .w(px(36.0))
                .h(px(36.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .bg(rgb(colors.bg_elevated))
                .flex()
                .items_center()
                .justify_center()
                .child(icon_svg(
                    IconId::Star,
                    16.0,
                    if ach.achieved {
                        colors.accent
                    } else {
                        colors.text_muted
                    },
                ))
                .into_any_element()
        };

        let mut text_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(if ach.achieved {
                        colors.text_primary
                    } else {
                        colors.text_muted
                    }))
                    .child(SharedString::from(ach.name.clone())),
            );
        if !ach.description.is_empty() {
            text_col = text_col.child(
                div()
                    .text_xs()
                    .text_color(rgb(colors.text_muted))
                    .child(SharedString::from(ach.description.clone())),
            );
        }

        list = list.child(
            div()
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(icon_el)
                .child(text_col)
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(rgb(if ach.achieved {
                            colors.status_online
                        } else {
                            colors.text_muted
                        }))
                        .child(if ach.achieved { "Unlocked" } else { "Locked" }),
                ),
        );
    }

    let body = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(summary)),
        )
        .child(list)
        .child(div().flex().flex_row().justify_end().child(close_btn));

    modal_shell("Achievements", body, colors)
}
