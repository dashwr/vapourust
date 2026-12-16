//! Split Friends list and chat pane view.

use crate::actions::{OnAction, UiAction};
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;
use gpui::{div, prelude::*, px, rgb, Div, SharedString};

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

    fn border_color(&self, colors: &ThemeColors) -> u32 {
        match self {
            Self::Online => colors.status_online,
            Self::InGame(_) => colors.status_ingame,
            Self::Offline => colors.text_muted,
        }
    }
}

/// A single friend row in the friends list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendEntry {
    pub name: String,
    pub status: FriendStatus,
    pub steam_id: u64,
}

/// UI state for the split Friends & Chat view.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FriendsViewState {
    pub friends: Vec<FriendEntry>,
    pub selected_idx: usize,
    pub draft_message: String,
    pub messages: Vec<(String, String)>,
    pub my_name: String,
}

impl FriendsViewState {
    /// Returns a sanitized demo state for previews and tests.
    pub fn sanitized_demo() -> Self {
        Self {
            friends: vec![
                FriendEntry {
                    name: "Friend 1".to_string(),
                    status: FriendStatus::InGame("Counter-Strike 2".to_string()),
                    steam_id: 0,
                },
                FriendEntry {
                    name: "Friend 2".to_string(),
                    status: FriendStatus::Online,
                    steam_id: 0,
                },
                FriendEntry {
                    name: "Friend 3".to_string(),
                    status: FriendStatus::Offline,
                    steam_id: 0,
                },
            ],
            selected_idx: 0,
            draft_message: String::new(),
            messages: vec![
                (
                    "Friend 1".to_string(),
                    "Ready for a match in Counter-Strike 2?".to_string(),
                ),
                (
                    "dasher".to_string(),
                    "Launching now, give me two minutes.".to_string(),
                ),
            ],
            my_name: "dasher".to_string(),
        }
    }
}

/// Renders the split friends list and chat pane.
pub fn render_friends_view(
    state: &FriendsViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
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

    let mut rows = div()
        .id("friends-list-scroll")
        .flex_1()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .p(px(8.0))
        .gap(px(4.0));

    for (idx, friend) in state.friends.iter().enumerate() {
        let is_selected = idx == state.selected_idx;
        let status_color = friend.status.border_color(colors);
        let on_select = on_action.clone();

        let row = div()
            .id(("friend-row", idx))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .px(px(10.0))
            .py(px(8.0))
            .rounded(px(4.0))
            .bg(rgb(if is_selected {
                colors.bg_elevated
            } else {
                colors.bg_surface
            }))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(colors.bg_elevated)))
            .on_click(move |_ev, win, cx| {
                on_select(UiAction::SelectFriend(idx), win, cx);
            })
            .child(
                div()
                    .w(px(32.0))
                    .h(px(32.0))
                    .rounded(px(4.0))
                    .bg(rgb(colors.bg_elevated))
                    .border_2()
                    .border_color(rgb(status_color))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon_svg(
                        IconId::SteamAvatarDefault,
                        28.0,
                        colors.text_secondary,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(rgb(colors.text_primary))
                            .child(SharedString::from(friend.name.clone())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(status_color))
                            .child(SharedString::from(friend.status.label())),
                    ),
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
    let chat_header_color = selected_friend
        .map(|f| f.status.border_color(colors))
        .unwrap_or(colors.text_muted);
    let selected_steam_id = selected_friend.map(|f| f.steam_id).unwrap_or(0);

    let draft_display = if state.draft_message.is_empty() {
        "Type a message...".to_string()
    } else {
        state.draft_message.clone()
    };

    let mut message_list = div()
        .id("friends-chat-messages")
        .flex_1()
        .overflow_y_scroll()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(10.0));

    if state.messages.is_empty() {
        message_list = message_list.child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child("No messages yet."),
        );
    } else {
        for (sender, body) in &state.messages {
            let sender_color = if !state.my_name.is_empty() && sender == &state.my_name {
                colors.accent
            } else {
                chat_header_color
            };
            message_list = message_list.child(
                div()
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(colors.bg_surface))
                    .border_1()
                    .border_color(rgb(colors.bg_surface_alt))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(sender_color))
                            .child(SharedString::from(sender.clone())),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(colors.text_primary))
                            .child(SharedString::from(body.clone())),
                    ),
            );
        }
    }

    let on_send = on_action.clone();
    let send_btn = div()
        .id("friends-send-btn")
        .px(px(14.0))
        .py(px(8.0))
        .rounded(px(4.0))
        .bg(rgb(colors.accent))
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(move |_ev, win, cx| {
            on_send(UiAction::SendQuickMessage("Hello!".into()), win, cx);
        })
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(icon_svg(IconId::SendFilled, 14.0, colors.bg_window))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.bg_window))
                .child("Send"),
        );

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
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(4.0))
                                .bg(rgb(colors.bg_elevated))
                                .border_2()
                                .border_color(rgb(chat_header_color))
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_svg(
                                    IconId::SteamAvatarDefault,
                                    24.0,
                                    colors.text_secondary,
                                )),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child(SharedString::from(chat_header_title)),
                        ),
                )
                .child({
                    let mut right = div().flex().flex_row().items_center().gap(px(10.0)).child(
                        div()
                            .text_xs()
                            .text_color(rgb(chat_header_color))
                            .child(SharedString::from(chat_header_status)),
                    );
                    if selected_steam_id != 0 {
                        let on_profile = on_action.clone();
                        let profile_url =
                            format!("https://steamcommunity.com/profiles/{selected_steam_id}");
                        right = right.child(
                            div()
                                .id("friends-view-profile")
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(px(4.0))
                                .bg(rgb(colors.bg_elevated))
                                .text_xs()
                                .text_color(rgb(colors.text_primary))
                                .cursor_pointer()
                                .hover(|s| s.bg(rgb(colors.accent)))
                                .on_click(move |_ev, win, cx| {
                                    on_profile(
                                        UiAction::OpenExternalWeb(profile_url.clone()),
                                        win,
                                        cx,
                                    );
                                })
                                .child("View Profile"),
                        );
                    }
                    right
                }),
        )
        .child(message_list)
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
                        .child(SharedString::from(draft_display)),
                )
                .child(send_btn),
        );

    div()
        .flex()
        .size_full()
        .bg(rgb(colors.bg_window))
        .child(list_pane)
        .child(chat_pane)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_demo_seeds_friends_and_messages() {
        let state = FriendsViewState::sanitized_demo();
        assert_eq!(state.friends.len(), 3);
        assert_eq!(state.friends[0].name, "Friend 1");
        assert_eq!(state.messages.len(), 2);
    }
}
