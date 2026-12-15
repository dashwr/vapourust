//! Storage move progress bar and Steam Cloud conflict resolution modal.

use gpui::prelude::*;
use gpui::{div, px, rgb, rgba, AnyElement, SharedString};

use crate::actions::UiAction;
use crate::components::modal_shell;
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;

/// State for an active Steam Cloud save conflict modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudConflictModalState {
    pub app_id: u32,
    pub game_name: String,
    pub local_timestamp: u64,
    pub cloud_timestamp: u64,
    pub diverging_files: Vec<String>,
}

/// State for an active game move operation between drives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageMoveState {
    pub app_id: u32,
    pub game_name: String,
    pub copied_bytes: u64,
    pub total_bytes: u64,
    pub current_file: String,
}

fn action_button(
    id: impl Into<SharedString>,
    label: &str,
    primary: bool,
    colors: &ThemeColors,
    on_click: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let bg = if primary {
        rgb(colors.accent)
    } else {
        rgb(colors.bg_elevated)
    };
    let fg = rgb(colors.text_primary);
    div()
        .id(id.into())
        .px(px(14.0))
        .py(px(7.0))
        .rounded(px(6.0))
        .bg(bg)
        .text_size(px(12.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(fg)
        .cursor_pointer()
        .on_click(move |_, w, cx| on_click(w, cx))
        .child(label.to_string())
        .into_any_element()
}

pub type ActionFn = std::rc::Rc<dyn Fn(UiAction, &mut gpui::Window, &mut gpui::App)>;

/// Renders the Steam Cloud conflict resolution modal (`Use Local` vs `Use Cloud`).
pub fn render_cloud_conflict_modal(
    conflict: &CloudConflictModalState,
    colors: ThemeColors,
    on_action: &ActionFn,
) -> AnyElement {
    let file_count = conflict.diverging_files.len();
    let app_id = conflict.app_id;
    let on_local = on_action.clone();
    let on_cloud = on_action.clone();

    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .w_full()
        .min_w_0()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(icon_svg(IconId::AlertTriangle, 18.0, 0xEAB308))
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(rgb(colors.text_primary))
                        .child(format!(
                            "Steam Cloud saves for {} have diverged ({file_count} file(s)).",
                            conflict.game_name
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .w_full()
                .child(
                    div()
                        .flex_1()
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(rgba(0xFFFFFF08))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("Local Save"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(colors.text_secondary))
                                .child(format!("Timestamp: {}", conflict.local_timestamp)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(rgba(0xFFFFFF08))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("Cloud Save"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(colors.text_secondary))
                                .child(format!("Timestamp: {}", conflict.cloud_timestamp)),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .pt(px(6.0))
                .child(action_button(
                    "cloud-use-local",
                    "Use Local",
                    false,
                    &colors,
                    move |w, cx| {
                        on_local(
                            UiAction::ResolveCloudConflict {
                                app_id,
                                use_cloud: false,
                            },
                            w,
                            cx,
                        );
                    },
                ))
                .child(action_button(
                    "cloud-use-cloud",
                    "Use Cloud",
                    true,
                    &colors,
                    move |w, cx| {
                        on_cloud(
                            UiAction::ResolveCloudConflict {
                                app_id,
                                use_cloud: true,
                            },
                            w,
                            cx,
                        );
                    },
                )),
        );

    modal_shell("Steam Cloud Conflict", body, &colors).into_any_element()
}

/// Renders a compact progress bar for moving a game between library drives.
pub fn render_storage_move_progress(state: &StorageMoveState, colors: ThemeColors) -> AnyElement {
    let pct = if state.total_bytes == 0 {
        0.0
    } else {
        ((state.copied_bytes as f32 / state.total_bytes as f32) * 100.0).clamp(0.0, 100.0)
    };

    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(10.0))
        .rounded(px(6.0))
        .bg(rgb(colors.bg_elevated))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child(format!("Moving {}...", state.game_name)),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(colors.text_secondary))
                        .child(format!("{pct:.0}%")),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(rgba(0xFFFFFF14))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(pct / 100.0))
                        .bg(rgb(colors.accent)),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(rgb(colors.text_muted))
                .child(state.current_file.clone()),
        )
        .into_any_element()
}
