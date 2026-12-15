//! Split Friends list and chat pane view.

use crate::theme::ThemeColors;
use gpui::{div, prelude::*, px, rgb, Div};

/// Presence status for a friend entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FriendStatus {
    Online,
    InGame(String),
    Offline,
}

impl FriendStatus {
    /// Plain ASCII status text.
    pub fn label(&self) -> String {
        match self {
            Self::Online => "Online".to_string(),
            Self::InGame(game) => format!("In-Game: {game}"),
            Self::Offline => "Offline".to_string(),
        }
    }
}

/// A single friend row in the friends list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendEntry {
    pub name: String,
    pub status: FriendStatus,
}

/// UI state for the split Friends & Chat view.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FriendsViewState {
    pub friends: Vec<FriendEntry>,
    pub selected_idx: usize,
    pub draft_message: String,
}

impl FriendsViewState {
    /// Returns a sanitized demo state for previews and tests.
    pub fn sanitized_demo() -> Self {
        Self {
            friends: vec![
                FriendEntry {
                    name: "Friend 1".to_string(),
                    status: FriendStatus::InGame("Counter-Strike 2".to_string()),
                },
                FriendEntry {
                    name: "Friend 2".to_string(),
                    status: FriendStatus::Online,
                },
                FriendEntry {
                    name: "Friend 3".to_string(),
                    status: FriendStatus::Offline,
                },
            ],
            selected_idx: 0,
            draft_message: String::new(),
        }
    }
}

/// Renders the split friends list and chat pane.
pub fn render_friends_view(state: &FriendsViewState, colors: &ThemeColors) -> Div {
    let mut list_pane = div()
        .flex()
        .flex_col()
        .w(px(260.0))
        .h_full()
        .bg(rgb(colors.bg_sidebar))
        .border_r_1()
        .border_color(rgb(colors.bg_elevated))
        .child(
            div()
                .px(px(14.0))
                .py(px(12.0))
                .border_b_1()
                .border_color(rgb(colors.bg_elevated))
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .child("Friends"),
        );

    let mut rows = div().flex().flex_col().p(px(8.0)).gap(px(4.0));
    for (idx, friend) in state.friends.iter().enumerate() {
        let is_selected = idx == state.selected_idx;
        let status_color = match friend.status {
            FriendStatus::Online => colors.status_online,
            FriendStatus::InGame(_) => colors.status_ingame,
            FriendStatus::Offline => colors.text_muted,
        };

        let mut row = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .px(px(10.0))
            .py(px(8.0))
            .rounded(px(4.0));

        if is_selected {
            row = row.bg(rgb(colors.bg_elevated));
        } else {
            row = row.bg(rgb(colors.bg_surface));
        }

        row = row
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(colors.text_primary))
                    .child(friend.name.clone()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(status_color))
                    .child(friend.status.label()),
            );

        rows = rows.child(row);
    }
    list_pane = list_pane.child(rows);

    let selected_friend = state.friends.get(state.selected_idx);
    let chat_header_title = selected_friend
        .map(|f| f.name.clone())
        .unwrap_or_else(|| "Select a friend".to_string());
    let chat_header_status = selected_friend
        .map(|f| f.status.label())
        .unwrap_or_default();

    let draft_display = if state.draft_message.is_empty() {
        "Type a message...".to_string()
    } else {
        state.draft_message.clone()
    };

    let chat_pane = div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .bg(rgb(colors.bg_window))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(16.0))
                .py(px(12.0))
                .bg(rgb(colors.bg_surface))
                .border_b_1()
                .border_color(rgb(colors.bg_elevated))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child(chat_header_title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.text_secondary))
                        .child(chat_header_status),
                ),
        )
        .child(
            div()
                .flex_1()
                .p(px(16.0))
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child("No messages yet."),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .p(px(12.0))
                .bg(rgb(colors.bg_surface))
                .border_t_1()
                .border_color(rgb(colors.bg_elevated))
                .child(
                    div()
                        .flex_1()
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(4.0))
                        .bg(rgb(colors.bg_input))
                        .text_sm()
                        .text_color(rgb(colors.text_secondary))
                        .child(draft_display),
                )
                .child(
                    div()
                        .px(px(14.0))
                        .py(px(8.0))
                        .rounded(px(4.0))
                        .bg(rgb(colors.accent))
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.bg_window))
                        .child("Send"),
                ),
        );

    div()
        .flex()
        .size_full()
        .bg(rgb(colors.bg_window))
        .child(list_pane)
        .child(chat_pane)
}
