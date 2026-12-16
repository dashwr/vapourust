//! Reusable GPUI 0.3.0 UI components following the vapourust design system.
//!
//! All components use flat surfaces, a 4px spacing grid, high-contrast borders,
//! and zero gradients or unicode icon glyphs.

use crate::actions::{OnAction, UiAction};
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;
use gpui::{
    div, ease_out_quint, point, prelude::*, px, relative, rgb, rgba, Animation, AnimationExt as _,
    BoxShadow, Div, ElementId, SharedString, Stateful,
};
use std::time::Duration;

/// Converts a 24-bit `0xRRGGBB` color and 8-bit alpha into a `0xRRGGBBAA` `u32`.
pub const fn with_alpha(rgb_hex: u32, alpha: u8) -> u32 {
    (rgb_hex << 8) | (alpha as u32)
}

/// Builds a soft outer glow `BoxShadow` for button hover states.
pub fn hover_glow_shadow(color_rgb: u32, alpha: u8, blur_px: f32, spread_px: f32) -> BoxShadow {
    BoxShadow {
        color: rgba(with_alpha(color_rgb, alpha)).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(blur_px),
        spread_radius: px(spread_px),
        inset: false,
    }
}

/// Builds a subtle top-edge inner highlight `BoxShadow` for hovered buttons.
pub fn hover_inner_highlight() -> BoxShadow {
    BoxShadow {
        color: rgba(0xffffff28).into(),
        offset: point(px(0.0), px(1.0)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: true,
    }
}

/// Primary action button styled with the theme accent color.
pub fn btn_primary(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let accent = colors.accent;
    div()
        .id(id)
        .px(px(16.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(accent))
        .text_color(rgb(colors.bg_window))
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |s| {
            s.opacity(0.95).shadow(vec![
                hover_glow_shadow(accent, 0x66, 14.0, 1.0),
                hover_inner_highlight(),
            ])
        })
        .active(|s| s.opacity(0.85))
        .child(label.into())
}

/// Primary launch/play button styled with `play_green` (`#5ba32b`).
pub fn btn_play(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let play_green = colors.play_green;
    div()
        .id(id)
        .px(px(20.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(play_green))
        .text_color(rgb(colors.text_primary))
        .text_sm()
        .font_weight(gpui::FontWeight::BOLD)
        .cursor_pointer()
        .hover(move |s| {
            s.opacity(0.95).shadow(vec![
                hover_glow_shadow(play_green, 0x66, 14.0, 1.0),
                hover_inner_highlight(),
            ])
        })
        .active(|s| s.opacity(0.85))
        .child(label.into())
}

/// Secondary button styled with an elevated flat surface and subtle border.
pub fn btn_secondary(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let bg_surface_alt = colors.bg_surface_alt;
    let accent = colors.accent;
    div()
        .id(id)
        .px(px(16.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_elevated))
        .border_1()
        .border_color(rgb(bg_surface_alt))
        .text_color(rgb(colors.text_primary))
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| {
            s.bg(rgb(bg_surface_alt))
                .border_color(rgba(with_alpha(accent, 0x88)))
                .shadow(vec![
                    hover_glow_shadow(accent, 0x40, 12.0, 0.5),
                    hover_inner_highlight(),
                ])
        })
        .active(|s| s.opacity(0.88))
        .child(label.into())
}

/// Binary toggle switch on a 4px grid (40x20px track, 14px knob) with flip animation.
pub fn toggle_switch(
    id: impl Into<ElementId>,
    checked: bool,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let elem_id: ElementId = id.into();
    let anim_id: SharedString = format!("{elem_id:?}-flip-{}", checked as u8).into();
    let track_bg = if checked {
        colors.accent
    } else {
        colors.bg_input
    };
    let border_col = if checked {
        colors.accent
    } else {
        colors.text_muted
    };
    let accent = colors.accent;
    let knob_bg = colors.text_primary;

    div()
        .id(elem_id)
        .w(px(40.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded(px(10.0))
        .bg(rgb(track_bg))
        .border_1()
        .border_color(rgb(border_col))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| {
            s.shadow(vec![
                hover_glow_shadow(accent, 0x48, 10.0, 0.5),
                hover_inner_highlight(),
            ])
        })
        .child(
            div()
                .h(px(14.0))
                .rounded(px(7.0))
                .bg(rgb(knob_bg))
                .shadow(vec![BoxShadow {
                    color: rgba(0x00000044).into(),
                    offset: point(px(0.0), px(1.0)),
                    blur_radius: px(2.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(165)).with_easing(ease_out_quint()),
                    move |el, delta| {
                        let t = if checked { delta } else { 1.0 - delta };
                        let stretch = 4.0 * (1.0 - (2.0 * delta - 1.0).abs());
                        let knob_w = 14.0 + stretch;
                        let offset = t * (20.0 - stretch);
                        el.w(px(knob_w)).ml(px(offset))
                    },
                ),
        )
}

/// Horizontal segmented control (e.g., `Small | Default | Large`).
pub fn segmented_control(
    id: impl Into<ElementId>,
    options: &[&str],
    selected_idx: usize,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let mut container = div()
        .id(id)
        .p(px(4.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_input))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_row()
        .gap(px(4.0));

    for (idx, option) in options.iter().enumerate() {
        let is_selected = idx == selected_idx;
        let segment = div()
            .px(px(12.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .text_xs()
            .font_weight(if is_selected {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .bg(rgb(if is_selected {
                colors.bg_elevated
            } else {
                colors.bg_input
            }))
            .text_color(rgb(if is_selected {
                colors.text_primary
            } else {
                colors.text_secondary
            }))
            .cursor_pointer()
            .child(SharedString::from((*option).to_string()));

        container = container.child(segment);
    }

    container
}

/// Continuous slider with a default-value marker (e.g., for `UI Scale`).
pub fn continuous_slider(
    id: impl Into<ElementId>,
    value_0_to_1: f32,
    default_0_to_1: f32,
    left_label: &str,
    right_label: &str,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let clamped_val = value_0_to_1.clamp(0.0, 1.0);
    let clamped_default = default_0_to_1.clamp(0.0, 1.0);

    div()
        .id(id)
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(20.0))
                .flex()
                .items_center()
                .cursor_pointer()
                // Track background
                .child(
                    div()
                        .w_full()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .bg(rgb(colors.bg_input))
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative(clamped_val))
                                .bg(rgb(colors.accent)),
                        ),
                )
                // Default value tick marker
                .child(
                    div()
                        .absolute()
                        .left(relative(clamped_default))
                        .w(px(2.0))
                        .h(px(12.0))
                        .bg(rgb(colors.text_muted)),
                )
                // Thumb
                .child(
                    div()
                        .absolute()
                        .left(relative(clamped_val))
                        .ml(px(-6.0))
                        .w(px(12.0))
                        .h(px(12.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.text_primary))
                        .border_2()
                        .border_color(rgb(colors.accent)),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .justify_between()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(left_label.to_string()))
                .child(SharedString::from(right_label.to_string())),
        )
}

/// Flat bento-style card tile with title and subtitle.
pub fn bento_tile(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    div()
        .id(id)
        .p(px(16.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(subtitle.into()),
        )
}

/// Compact drive selection pill showing drive label and used space.
pub fn drive_pill(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    used_label: impl Into<SharedString>,
    selected: bool,
    colors: &ThemeColors,
) -> Stateful<Div> {
    let bg_col = if selected {
        colors.bg_elevated
    } else {
        colors.bg_surface
    };
    let border_col = if selected {
        colors.accent
    } else {
        colors.bg_surface_alt
    };

    div()
        .id(id)
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg_col))
        .border_1()
        .border_color(rgb(border_col))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .cursor_pointer()
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(label.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(used_label.into()),
        )
}

/// Horizontal segmented storage usage bar.
///
/// Each tuple in `segments` is `(rgb_hex_color, fraction_0_to_1)`.
pub fn segmented_bar(segments: &[(u32, f32)], colors: &ThemeColors) -> Div {
    let mut bar = div()
        .w_full()
        .h(px(8.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_input))
        .overflow_hidden()
        .flex()
        .flex_row();

    for &(color, fraction) in segments {
        let clamped = fraction.clamp(0.0, 1.0);
        if clamped > 0.0 {
            bar = bar.child(div().h_full().w(relative(clamped)).bg(rgb(color)));
        }
    }

    bar
}

/// Centered modal shell with flat elevated surface, title header, and body slot.
pub fn modal_shell(title: impl Into<SharedString>, body: Div, colors: &ThemeColors) -> Div {
    div()
        .w(px(480.0))
        .max_w_full()
        .overflow_hidden()
        .p(px(24.0))
        .rounded(px(12.0))
        .bg(rgb(colors.bg_elevated))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .w_full()
                .min_w_0()
                .text_base()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_primary))
                .child(title.into()),
        )
        .child(body.w_full().min_w_0())
}

/// Centered notice/explanation modal for actions that are stubbed or pending a later stage.
pub fn render_notice_modal(
    title: &str,
    reason: &str,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    use std::hash::{Hash, Hasher};

    let on_backdrop = on_action.clone();
    let on_close = on_action.clone();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    title.hash(&mut hasher);
    reason.hash(&mut hasher);
    let modal_hash = hasher.finish();

    let body = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(12.0))
                .p(px(12.0))
                .rounded(px(10.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .child(div().flex_shrink_0().pt(px(1.0)).child(icon_svg(
                    IconId::Info,
                    18.0,
                    colors.accent,
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(colors.text_secondary))
                        .child(SharedString::from(reason.to_string())),
                ),
        )
        .child(div().w_full().flex().flex_row().justify_end().child(
            btn_primary("notice-modal-ok", "OK", colors).on_click(move |_ev, win, cx| {
                on_close(UiAction::DismissNotice, win, cx);
            }),
        ));

    div()
        .id(("notice-modal-backdrop", modal_hash))
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .on_click(move |_ev, win, cx| {
            on_backdrop(UiAction::DismissNotice, win, cx);
        })
        .with_animation(
            ("notice-backdrop-fade", modal_hash),
            Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta),
        )
        .child(
            div()
                .id(("notice-modal-card", modal_hash))
                .occlude()
                .on_click(|_ev, _win, cx| {
                    cx.stop_propagation();
                })
                .child(modal_shell(title.to_string(), body, colors))
                .with_animation(
                    ("notice-modal-slide", modal_hash),
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 14.0)),
                ),
        )
}

/// Centered confirmation modal with Cancel and Confirm buttons.
pub fn render_confirm_modal(
    title: &str,
    message: &str,
    confirm_label: &str,
    confirm_action: UiAction,
    cancel_action: UiAction,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    use std::hash::{Hash, Hasher};

    let on_backdrop = on_action.clone();
    let on_cancel = on_action.clone();
    let on_confirm = on_action.clone();
    let cancel_bg = cancel_action.clone();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    title.hash(&mut hasher);
    message.hash(&mut hasher);
    let modal_hash = hasher.finish();

    let body = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(12.0))
                .p(px(12.0))
                .rounded(px(10.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .child(div().flex_shrink_0().pt(px(1.0)).child(icon_svg(
                    IconId::Info,
                    18.0,
                    colors.accent,
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(colors.text_secondary))
                        .child(SharedString::from(message.to_string())),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .child(
                    btn_secondary("confirm-modal-cancel", "Cancel", colors).on_click(
                        move |_ev, win, cx| {
                            on_cancel(cancel_action.clone(), win, cx);
                        },
                    ),
                )
                .child(
                    btn_primary("confirm-modal-ok", confirm_label.to_string(), colors).on_click(
                        move |_ev, win, cx| {
                            on_confirm(confirm_action.clone(), win, cx);
                        },
                    ),
                ),
        );

    div()
        .id(("confirm-modal-backdrop", modal_hash))
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .on_click(move |_ev, win, cx| {
            on_backdrop(cancel_bg.clone(), win, cx);
        })
        .with_animation(
            ("confirm-backdrop-fade", modal_hash),
            Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta),
        )
        .child(
            div()
                .id(("confirm-modal-card", modal_hash))
                .occlude()
                .on_click(|_ev, _win, cx| {
                    cx.stop_propagation();
                })
                .child(modal_shell(title.to_string(), body, colors))
                .with_animation(
                    ("confirm-modal-slide", modal_hash),
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 14.0)),
                ),
        )
}

/// Live state for the adaptive Verify Local Files progress modal.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifyModalState {
    pub app_id: u32,
    pub game_name: String,
    pub progress_pct: f32,
    pub current_step: String,
    pub files_checked: usize,
    pub total_files: usize,
    pub finished: bool,
    pub summary: Option<String>,
    pub has_error: bool,
}

/// Adaptive modal for Verify Game Files with live progress bar and human-readable results.
pub fn render_verify_modal(
    state: &VerifyModalState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> impl IntoElement {
    let on_backdrop = on_action.clone();
    let on_close = on_action.clone();
    let pct = state.progress_pct.clamp(0.0, 100.0);
    let fill_pct = (pct / 100.0).clamp(0.0, 1.0);
    let bar_color = if state.has_error {
        colors.danger
    } else if state.finished {
        colors.status_online
    } else {
        colors.accent
    };

    let status_text = state
        .summary
        .clone()
        .unwrap_or_else(|| state.current_step.clone());

    let mut body = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child(SharedString::from(state.game_name.clone())),
        )
        .child(
            div()
                .w_full()
                .h(px(8.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_surface))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(fill_pct))
                        .rounded(px(4.0))
                        .bg(rgb(bar_color)),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(status_text))
                .child(SharedString::from(format!("{pct:.0}%"))),
        );

    if state.total_files > 0 && !state.finished {
        body = body.child(div().text_xs().text_color(rgb(colors.text_muted)).child(
            SharedString::from(format!(
                "Checked {} of {} files...",
                state.files_checked, state.total_files
            )),
        ));
    }

    let btn_label = if state.finished { "Done" } else { "Hide" };
    body = body.child(div().w_full().flex().flex_row().justify_end().child(
        btn_primary("verify-modal-done", btn_label, colors).on_click(move |_ev, win, cx| {
            on_close(UiAction::DismissVerifyModal, win, cx);
        }),
    ));

    let key = state.app_id;
    div()
        .id(("verify-modal-backdrop", key))
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .on_click(move |_ev, win, cx| {
            on_backdrop(UiAction::DismissVerifyModal, win, cx);
        })
        .with_animation(
            ("verify-backdrop-fade", key),
            Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta),
        )
        .child(
            div()
                .id(("verify-modal-card", key))
                .occlude()
                .on_click(|_ev, _win, cx| {
                    cx.stop_propagation();
                })
                .child(modal_shell("Verify Local Files", body, colors))
                .with_animation(
                    ("verify-modal-slide", key),
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 14.0)),
                ),
        )
}

/// Non-native client-side title bar shared across all vapourust windows.
pub fn render_window_titlebar(
    title: impl Into<SharedString>,
    is_main: bool,
    colors: &ThemeColors,
) -> Div {
    let title_str: SharedString = title.into();
    div()
        .h(px(32.0))
        .w_full()
        .flex_shrink_0()
        .bg(rgb(colors.bg_topbar))
        .px(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .id("csd-drag-area")
                .flex_1()
                .h_full()
                .window_control_area(gpui::WindowControlArea::Drag)
                .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                    window.start_window_move();
                })
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    gpui::img(crate::icons::vapourust_mark_image())
                        .w(px(18.0))
                        .h(px(18.0))
                        .object_fit(gpui::ObjectFit::Contain),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_secondary))
                        .child(title_str),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .id("csd-btn-minimize")
                        .w(px(26.0))
                        .h(px(22.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_surface)))
                        .on_click(|_ev, window, _cx| {
                            window.minimize_window();
                        })
                        .child(div().w(px(9.0)).h(px(1.5)).bg(rgb(colors.text_secondary))),
                )
                .child(
                    div()
                        .id("csd-btn-maximize")
                        .w(px(26.0))
                        .h(px(22.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_surface)))
                        .on_click(|_ev, window, _cx| {
                            window.zoom_window();
                        })
                        .child(
                            div()
                                .w(px(9.0))
                                .h(px(9.0))
                                .rounded(px(2.0))
                                .border_1()
                                .border_color(rgb(colors.text_secondary)),
                        ),
                )
                .child(
                    div()
                        .id("csd-btn-close")
                        .w(px(26.0))
                        .h(px(22.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(0xd94b4b)))
                        .on_click(move |_ev, window, cx| {
                            if is_main {
                                cx.quit();
                            } else {
                                window.remove_window();
                            }
                        })
                        .child(icon_svg(IconId::X, 12.0, colors.text_secondary)),
                ),
        )
}
