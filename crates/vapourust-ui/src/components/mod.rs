//! Reusable GPUI 0.3.0 UI components following the vapourust design system.
//!
//! All components use flat surfaces, a 4px spacing grid, high-contrast borders,
//! and zero gradients or unicode icon glyphs.

use crate::theme::ThemeColors;
use gpui::{div, prelude::*, px, relative, rgb, Div, ElementId, SharedString, Stateful};

/// Primary action button styled with the theme accent color.
pub fn btn_primary(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(16.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(rgb(colors.accent))
        .text_color(rgb(colors.bg_window))
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .child(label.into())
}

/// Primary launch/play button styled with `play_green` (`#5ba32b`).
pub fn btn_play(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(20.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(rgb(colors.play_green))
        .text_color(rgb(colors.text_primary))
        .text_sm()
        .font_weight(gpui::FontWeight::BOLD)
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .child(label.into())
}

/// Secondary button styled with an elevated flat surface and subtle border.
pub fn btn_secondary(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: &ThemeColors,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(16.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_elevated))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .text_color(rgb(colors.text_primary))
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_surface_alt)))
        .child(label.into())
}

/// Binary toggle switch on a 4px grid (40x20px track, 14px knob).
pub fn toggle_switch(
    id: impl Into<ElementId>,
    checked: bool,
    colors: &ThemeColors,
) -> Stateful<Div> {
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

    div()
        .id(id)
        .w(px(40.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded(px(10.0))
        .bg(rgb(track_bg))
        .border_1()
        .border_color(rgb(border_col))
        .flex()
        .items_center()
        .when(checked, |this| this.justify_end())
        .when(!checked, |this| this.justify_start())
        .cursor_pointer()
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(7.0))
                .bg(rgb(colors.text_primary)),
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
        .rounded(px(6.0))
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
        .p(px(20.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_elevated))
        .border_1()
        .border_color(rgb(colors.bg_surface_alt))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .text_base()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(colors.text_primary))
                .child(title.into()),
        )
        .child(body)
}
