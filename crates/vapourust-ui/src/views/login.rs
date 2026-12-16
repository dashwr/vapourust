//! Steam authentication view supporting credentials, Steam Guard, QR login, and library setup.

use crate::actions::{OnAction, UiAction};
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;
use gpui::{
    div, ease_out_quint, prelude::*, px, rgb, rgba, Animation, AnimationExt as _, Div, SharedString,
};
use std::time::Duration;

/// Active authentication method in the login view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LoginMode {
    #[default]
    Credentials,
    QrCode,
}

/// Active step in the single-window login flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LoginStep {
    #[default]
    SignIn,
    SteamGuard,
    LibrarySetup,
}

/// Editable input field in the login window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LoginField {
    #[default]
    Username,
    Password,
    GuardCode,
}

/// Editable single-line text field state with cursor and selection (in char indices).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextFieldState {
    pub text: String,
    pub cursor: usize,
    pub selection_anchor: Option<usize>,
}

impl TextFieldState {
    pub fn from_text(text: String) -> Self {
        let cursor = text.chars().count();
        Self {
            text,
            cursor,
            selection_anchor: None,
        }
    }

    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            None
        } else if anchor < self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }

    fn byte_idx(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map(|(i, _)| i)
            .unwrap_or(self.text.len())
    }

    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection_range()?;
        let b0 = self.byte_idx(start);
        let b1 = self.byte_idx(end);
        Some(self.text[b0..b1].to_string())
    }

    fn delete_selection(&mut self) -> bool {
        if let Some((start, end)) = self.selection_range() {
            let b0 = self.byte_idx(start);
            let b1 = self.byte_idx(end);
            self.text.replace_range(b0..b1, "");
            self.cursor = start;
            self.selection_anchor = None;
            true
        } else {
            false
        }
    }

    pub fn insert_str(&mut self, s: &str, max_chars: Option<usize>, uppercase: bool) {
        self.delete_selection();
        let current_len = self.char_len();
        let mut to_insert = String::new();
        for ch in s.chars() {
            if let Some(max) = max_chars {
                if current_len + to_insert.chars().count() >= max {
                    break;
                }
            }
            if uppercase {
                to_insert.push(ch.to_ascii_uppercase());
            } else {
                to_insert.push(ch);
            }
        }
        if to_insert.is_empty() {
            return;
        }
        let b = self.byte_idx(self.cursor);
        self.text.insert_str(b, &to_insert);
        self.cursor += to_insert.chars().count();
        self.selection_anchor = None;
    }

    pub fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor > 0 {
            let b0 = self.byte_idx(self.cursor - 1);
            let b1 = self.byte_idx(self.cursor);
            self.text.replace_range(b0..b1, "");
            self.cursor -= 1;
        }
    }

    pub fn delete_forward(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor < self.char_len() {
            let b0 = self.byte_idx(self.cursor);
            let b1 = self.byte_idx(self.cursor + 1);
            self.text.replace_range(b0..b1, "");
        }
    }

    pub fn move_left(&mut self, extend: bool) {
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
            if self.cursor > 0 {
                self.cursor -= 1;
            }
        } else if let Some((start, _)) = self.selection_range() {
            self.cursor = start;
            self.selection_anchor = None;
        } else {
            if self.cursor > 0 {
                self.cursor -= 1;
            }
            self.selection_anchor = None;
        }
    }

    pub fn move_right(&mut self, extend: bool) {
        let len = self.char_len();
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
            if self.cursor < len {
                self.cursor += 1;
            }
        } else if let Some((_, end)) = self.selection_range() {
            self.cursor = end;
            self.selection_anchor = None;
        } else {
            if self.cursor < len {
                self.cursor += 1;
            }
            self.selection_anchor = None;
        }
    }

    pub fn move_home(&mut self, extend: bool) {
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
        } else {
            self.selection_anchor = None;
        }
        self.cursor = 0;
    }

    pub fn move_end(&mut self, extend: bool) {
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
        } else {
            self.selection_anchor = None;
        }
        self.cursor = self.char_len();
    }

    pub fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor = self.char_len();
    }

    pub fn set_cursor(&mut self, index: usize, extend: bool) {
        let clamped = index.min(self.char_len());
        if extend {
            self.selection_anchor.get_or_insert(self.cursor);
            self.cursor = clamped;
        } else {
            self.cursor = clamped;
            self.selection_anchor = None;
        }
    }
}

/// UI state for the Steam login window.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoginViewState {
    pub step: LoginStep,
    pub mode: LoginMode,
    pub username: String,
    pub password: String,
    pub guard_code: String,
    pub username_state: TextFieldState,
    pub password_state: TextFieldState,
    pub guard_state: TextFieldState,
    pub active_field: Option<LoginField>,
    pub guard_prompt: Option<String>,
    pub qr_modules: Option<(usize, Vec<bool>)>,
    pub status_text: String,
    pub error_text: Option<String>,
    pub detected_steam_account: Option<String>,
    pub detected_steam_library: Option<String>,
    pub detected_libraries: Vec<(String, usize)>,
    pub show_help: bool,
    pub remember_me: bool,
    pub anim_seq: u64,
    pub invalid_library_popup: Option<String>,
}

/// Renders the flat Steam login surface that expands/contracts across steps.
pub fn render_login_view(
    state: &LoginViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let step_key: u64 = match state.step {
        LoginStep::SignIn => 1,
        LoginStep::SteamGuard => 2,
        LoginStep::LibrarySetup => 3,
    };

    let body = match state.step {
        LoginStep::SignIn => render_sign_in_step(state, colors, on_action),
        LoginStep::SteamGuard => render_steam_guard_step(state, colors, on_action),
        LoginStep::LibrarySetup => render_library_setup_step(state, colors, on_action),
    };

    let on_create = on_action.clone();
    let footer = div()
        .w_full()
        .h(px(44.0))
        .flex_shrink_0()
        .px(px(32.0))
        .bg(rgb(colors.bg_surface))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .child("Don't have a Steam account?"),
        )
        .child(
            div()
                .id("login-create-account-link")
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .cursor_pointer()
                .hover(|s| s.text_color(rgb(colors.text_primary)))
                .on_click(move |_, win, cx| {
                    on_create(
                        UiAction::OpenExternalWeb(
                            "https://store.steampowered.com/join/".to_string(),
                        ),
                        win,
                        cx,
                    );
                })
                .child("Create a Free Account"),
        );

    let mut root = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .bg(rgb(colors.bg_window))
        .text_color(rgb(colors.text_primary))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .w_full()
                .px(px(32.0))
                .py(px(18.0))
                .flex()
                .flex_col()
                .child(body)
                .with_animation(
                    ("login-step-transition", step_key),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 8.0)),
                ),
        )
        .child(footer);

    if let Some(msg) = &state.invalid_library_popup {
        let on_ok = on_action.clone();
        root = root.child(
            div()
                .id("login-invalid-lib-backdrop")
                .absolute()
                .inset_0()
                .bg(rgba(0x000000aa))
                .flex()
                .items_center()
                .justify_center()
                .px(px(24.0))
                .child(
                    div()
                        .w(px(340.0))
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .p(px(18.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.bg_surface))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.text_primary))
                                .child("Invalid Steam Library"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child(SharedString::from(msg.clone())),
                        )
                        .child(
                            div().flex().justify_end().child(
                                div()
                                    .id("login-invalid-lib-ok-btn")
                                    .px(px(18.0))
                                    .h(px(30.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(colors.accent))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(colors.bg_window))
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.9))
                                    .on_click(move |_, win, cx| {
                                        on_ok(UiAction::LoginDismissLibraryPopup, win, cx);
                                    })
                                    .child("OK"),
                            ),
                        ),
                ),
        );
    }

    root
}

fn render_sign_in_step(state: &LoginViewState, colors: &ThemeColors, on_action: &OnAction) -> Div {
    let username_text = if !state.username_state.text.is_empty() {
        state.username_state.text.clone()
    } else {
        state.username.clone()
    };
    let password_text = if !state.password_state.text.is_empty() {
        "•".repeat(state.password_state.char_len())
    } else {
        "•".repeat(state.password.chars().count())
    };

    let on_remember = on_action.clone();
    let remember_row = div()
        .id("login-remember-me")
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .cursor_pointer()
        .on_click(move |_ev, win, cx| {
            on_remember(UiAction::LoginToggleRememberMe, win, cx);
        })
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(2.0))
                .bg(rgb(if state.remember_me {
                    colors.accent
                } else {
                    colors.bg_input
                }))
                .border_1()
                .border_color(rgb(if state.remember_me {
                    colors.accent
                } else {
                    colors.bg_elevated
                }))
                .flex()
                .items_center()
                .justify_center()
                .when(state.remember_me, |el| {
                    el.child(icon_svg(IconId::Check, 11.0, colors.bg_window))
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child("Remember me"),
        );

    let on_submit = on_action.clone();
    let sign_in_btn = div()
        .id("login-submit-btn")
        .w(px(220.0))
        .h(px(40.0))
        .rounded(px(3.0))
        .bg(rgb(colors.accent))
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(colors.bg_window))
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(move |_ev, win, cx| {
            on_submit(UiAction::SubmitDemoLogin, win, cx);
        })
        .child("Sign in");

    let on_toggle_help = on_action.clone();
    let help_link = div()
        .id("login-toggle-help-btn")
        .text_xs()
        .text_color(rgb(colors.text_muted))
        .cursor_pointer()
        .hover(|s| s.text_color(rgb(colors.text_primary)))
        .on_click(move |_ev, win, cx| {
            on_toggle_help(UiAction::LoginToggleHelp, win, cx);
        })
        .child("Help, I can't sign in");

    let left_col = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(input_box(
            "login-input-username",
            "SIGN IN WITH ACCOUNT NAME",
            &username_text,
            "Enter Steam account name",
            state.username_state.cursor,
            state.username_state.selection_range(),
            true,
            state.active_field == Some(LoginField::Username),
            LoginField::Username,
            colors,
            on_action,
        ))
        .child(input_box(
            "login-input-password",
            "PASSWORD",
            &password_text,
            "Enter password",
            state.password_state.cursor,
            state.password_state.selection_range(),
            false,
            state.active_field == Some(LoginField::Password),
            LoginField::Password,
            colors,
            on_action,
        ))
        .child(remember_row)
        .child(
            div()
                .w_full()
                .pt(px(4.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(sign_in_btn)
                .child(help_link),
        );

    let qr_box = match &state.qr_modules {
        Some((size, modules)) if *size > 0 && modules.len() == size * size => {
            render_qr_matrix(*size, modules)
        }
        _ => div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(164.0))
            .h(px(164.0))
            .rounded(px(6.0))
            .bg(rgb(colors.bg_surface))
            .text_xs()
            .text_color(rgb(colors.text_muted))
            .child("Generating QR..."),
    };

    let on_qr = on_action.clone();
    let on_qr_click = on_action.clone();
    let right_col = div()
        .w(px(200.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(colors.accent))
                        .child("OR SIGN IN WITH QR"),
                )
                .child(
                    div()
                        .id("login-generate-qr-btn")
                        .text_xs()
                        .text_color(rgb(colors.text_muted))
                        .cursor_pointer()
                        .hover(|s| s.text_color(rgb(colors.text_primary)))
                        .on_click(move |_ev, win, cx| {
                            on_qr(UiAction::TriggerDemoQr, win, cx);
                        })
                        .child("Refresh"),
                ),
        )
        .child(
            div()
                .id("login-qr-matrix-btn")
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_qr_click(UiAction::TriggerDemoQr, win, cx);
                })
                .child(qr_box),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_muted))
                .text_center()
                .child("Use the Steam Mobile App to sign in via QR code"),
        );

    let mut container = div().flex().flex_col().gap(px(16.0)).child(
        div()
            .flex()
            .flex_row()
            .gap(px(32.0))
            .items_start()
            .child(left_col)
            .child(right_col),
    );

    if let Some(err) = &state.error_text {
        container = container.child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(3.0))
                .bg(rgb(colors.bg_surface))
                .border_1()
                .border_color(rgb(0xd94b4b))
                .text_xs()
                .text_color(rgb(0xf28b82))
                .child(SharedString::from(err.clone())),
        );
    }

    if !state.status_text.is_empty() {
        container = container.child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(3.0))
                .bg(rgb(colors.bg_surface))
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(state.status_text.clone())),
        );
    }

    if state.show_help {
        let on_local_session = on_action.clone();
        let on_web_login = on_action.clone();
        let mut options = div().flex().flex_row().gap(px(10.0)).w_full();

        if let Some(account) = &state.detected_steam_account {
            options = options.child(
                div()
                    .id("login-local-steam-session")
                    .flex_1()
                    .py(px(8.0))
                    .px(px(12.0))
                    .rounded(px(3.0))
                    .bg(rgb(colors.bg_surface))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(colors.text_primary))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(colors.bg_elevated)))
                    .on_click(move |_, w, app| {
                        on_local_session(UiAction::LoginUseLocalSteamAccount, w, app);
                    })
                    .child(SharedString::from(format!(
                        "Continue with local Steam session ({account})"
                    ))),
            );
        }

        options = options.child(
            div()
                .id("login-steam-community-web")
                .flex_1()
                .py(px(8.0))
                .px(px(12.0))
                .rounded(px(3.0))
                .bg(rgb(colors.bg_surface))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(colors.text_primary))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_elevated)))
                .on_click(move |_, w, app| {
                    on_web_login(
                        UiAction::OpenExternalWeb(
                            "https://steamcommunity.com/login/home/".to_string(),
                        ),
                        w,
                        app,
                    );
                })
                .child("Sign in via Steam Community (Chromium)"),
        );

        container = container.child(options.with_animation(
            ("login-help-expand", state.anim_seq),
            Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 6.0)),
        ));
    }

    container
}

fn render_steam_guard_step(
    state: &LoginViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let prompt = state
        .guard_prompt
        .as_deref()
        .unwrap_or("Approve this sign-in in the Steam Mobile App or enter your Steam Guard code.");
    let on_back = on_action.clone();
    let on_verify = on_action.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .p(px(14.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_surface))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.accent))
                        .child("Steam Guard"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.text_secondary))
                        .child(SharedString::from(prompt.to_string())),
                ),
        )
        .child({
            let guard_text = if !state.guard_state.text.is_empty() {
                state.guard_state.text.clone()
            } else {
                state.guard_code.clone()
            };
            input_box(
                "login-input-guard",
                "STEAM GUARD CODE",
                &guard_text,
                "Enter 5-character code",
                state.guard_state.cursor,
                state.guard_state.selection_range(),
                false,
                state.active_field == Some(LoginField::GuardCode),
                LoginField::GuardCode,
                colors,
                on_action,
            )
        })
        .when_some(state.error_text.clone(), |el, err| {
            el.child(
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(3.0))
                    .bg(rgb(colors.bg_surface))
                    .border_1()
                    .border_color(rgb(0xd94b4b))
                    .text_xs()
                    .text_color(rgb(0xf28b82))
                    .child(SharedString::from(err)),
            )
        })
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(10.0))
                .child(
                    div()
                        .id("login-guard-back-btn")
                        .px(px(16.0))
                        .h(px(38.0))
                        .rounded(px(3.0))
                        .bg(rgb(colors.bg_surface))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .text_color(rgb(colors.text_secondary))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(colors.bg_elevated)))
                        .on_click(move |_, win, cx| {
                            on_back(UiAction::LoginBackToSignIn, win, cx);
                        })
                        .child("Back"),
                )
                .child(
                    div()
                        .id("login-guard-verify-btn")
                        .flex_1()
                        .h(px(38.0))
                        .rounded(px(3.0))
                        .bg(rgb(colors.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.bg_window))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .on_click(move |_, win, cx| {
                            on_verify(UiAction::SubmitDemoLogin, win, cx);
                        })
                        .child("Verify"),
                ),
        )
}

fn render_library_setup_step(
    state: &LoginViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let lib_text = state
        .detected_steam_library
        .as_deref()
        .unwrap_or("No local Steam library found — click + to add a Steam library folder.");
    let on_add = on_action.clone();
    let on_launch = on_action.clone();

    let add_btn = div()
        .id("login-add-library-btn")
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(4.0))
        .bg(rgb(colors.accent))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(move |_, win, cx| {
            on_add(UiAction::LoginAddLibraryFolder, win, cx);
        })
        .child(icon_svg(IconId::Plus, 16.0, colors.bg_window));

    let mut card = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .p(px(14.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(colors.text_primary))
                        .child("Steam Libraries"),
                )
                .child(add_btn),
        );

    if state.detected_libraries.is_empty() {
        card = card.child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(lib_text.to_string())),
        );
    } else {
        for (idx, (path, count)) in state.detected_libraries.iter().enumerate() {
            let on_remove = on_action.clone();
            let remove_path = path.clone();
            card = card.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(3.0))
                    .bg(rgb(colors.bg_input))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgb(colors.text_primary))
                            .child(SharedString::from(path.clone())),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(colors.text_muted))
                                    .child(SharedString::from(format!("{count} games"))),
                            )
                            .child(
                                div()
                                    .id(("login-remove-lib-btn", idx))
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(colors.bg_elevated))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(colors.danger)))
                                    .on_click(move |_, win, cx| {
                                        on_remove(
                                            UiAction::LoginRemoveLibraryFolder(remove_path.clone()),
                                            win,
                                            cx,
                                        );
                                    })
                                    .child(icon_svg(IconId::Minus, 14.0, colors.text_primary)),
                            ),
                    ),
            );
        }
    }

    div().flex().flex_col().gap(px(14.0)).child(card).child(
        div()
            .id("login-confirm-library-btn")
            .w_full()
            .h(px(40.0))
            .rounded(px(3.0))
            .bg(rgb(colors.accent))
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgb(colors.bg_window))
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .on_click(move |_, win, cx| {
                on_launch(UiAction::LoginConfirmLibrary, win, cx);
            })
            .child("Save and Launch"),
    )
}

#[allow(clippy::too_many_arguments)]
fn input_box(
    id: &'static str,
    label: &str,
    value: &str,
    placeholder: &str,
    cursor: usize,
    selection: Option<(usize, usize)>,
    accent_label: bool,
    is_active: bool,
    field: LoginField,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_focus = on_action.clone();
    let chars: Vec<char> = value.chars().collect();
    let len = chars.len();
    let cur = cursor.min(len);

    let mut content = div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .h_full()
        .text_sm();
    if len == 0 && !is_active {
        content = content
            .text_color(rgb(colors.text_muted))
            .child(placeholder.to_string());
    } else if len == 0 && is_active {
        content = content
            .child(div().w(px(1.5)).h(px(16.0)).bg(rgb(colors.accent)))
            .child(
                div()
                    .text_color(rgb(colors.text_muted))
                    .child(placeholder.to_string()),
            );
    } else {
        for (i, ch) in chars.iter().enumerate() {
            if is_active && cur == i {
                content = content.child(div().w(px(1.5)).h(px(16.0)).bg(rgb(colors.accent)));
            }
            let selected = matches!(selection, Some((s0, s1)) if i >= s0 && i < s1);
            let on_down = on_action.clone();
            let on_move = on_action.clone();
            let mut ch_el = div()
                .id((id, i))
                .text_color(rgb(colors.text_primary))
                .on_mouse_down(gpui::MouseButton::Left, move |ev, win, cx| {
                    cx.stop_propagation();
                    if ev.click_count >= 2 {
                        on_down(UiAction::LoginSelectAll(field), win, cx);
                    } else {
                        on_down(
                            UiAction::LoginSetCursor {
                                field,
                                index: i,
                                extend: ev.modifiers.shift,
                            },
                            win,
                            cx,
                        );
                    }
                })
                .on_mouse_move(move |ev, win, cx| {
                    if ev.pressed_button == Some(gpui::MouseButton::Left) {
                        on_move(
                            UiAction::LoginSetCursor {
                                field,
                                index: i + 1,
                                extend: true,
                            },
                            win,
                            cx,
                        );
                    }
                })
                .child(ch.to_string());
            if selected {
                ch_el = ch_el.bg(rgba(0x4aa8ff55));
            }
            content = content.child(ch_el);
        }
        if is_active && cur == len {
            content = content.child(div().w(px(1.5)).h(px(16.0)).bg(rgb(colors.accent)));
        }
        let on_tail_down = on_action.clone();
        let on_tail_move = on_action.clone();
        content = content.child(
            div()
                .id((id, len + 1))
                .flex_1()
                .h_full()
                .on_mouse_down(gpui::MouseButton::Left, move |ev, win, cx| {
                    cx.stop_propagation();
                    if ev.click_count >= 2 {
                        on_tail_down(UiAction::LoginSelectAll(field), win, cx);
                    } else {
                        on_tail_down(
                            UiAction::LoginSetCursor {
                                field,
                                index: len,
                                extend: ev.modifiers.shift,
                            },
                            win,
                            cx,
                        );
                    }
                })
                .on_mouse_move(move |ev, win, cx| {
                    if ev.pressed_button == Some(gpui::MouseButton::Left) {
                        on_tail_move(
                            UiAction::LoginSetCursor {
                                field,
                                index: len,
                                extend: true,
                            },
                            win,
                            cx,
                        );
                    }
                }),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_xs()
                .font_weight(if accent_label {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(rgb(if accent_label {
                    colors.accent
                } else {
                    colors.text_secondary
                }))
                .child(label.to_string()),
        )
        .child(
            div()
                .id(id)
                .h(px(38.0))
                .px(px(10.0))
                .rounded(px(3.0))
                .bg(rgb(colors.bg_input))
                .when(is_active, |el| {
                    el.border_1().border_color(rgb(colors.accent))
                })
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(move |_ev, win, cx| {
                    on_focus(UiAction::LoginFocusField(field), win, cx);
                })
                .child(content),
        )
}

fn render_qr_matrix(size: usize, modules: &[bool]) -> Div {
    let cell_px = 5.0;
    let mut matrix = div()
        .flex()
        .flex_col()
        .p(px(10.0))
        .rounded(px(6.0))
        .bg(rgb(0xffffff));

    for row in 0..size {
        let mut row_el = div().flex();
        for col in 0..size {
            let dark = modules[row * size + col];
            let color = if dark { 0x000000 } else { 0xffffff };
            row_el = row_el.child(div().w(px(cell_px)).h(px(cell_px)).bg(rgb(color)));
        }
        matrix = matrix.child(row_el);
    }

    matrix
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::noop_action;
    use crate::theme::Theme;

    #[test]
    fn login_steps_render_without_panicking() {
        let colors = Theme::cosmic_dark().colors;
        let on_action = noop_action();

        for step in [
            LoginStep::SignIn,
            LoginStep::SteamGuard,
            LoginStep::LibrarySetup,
        ] {
            let state = LoginViewState {
                step,
                username: "dasher".to_string(),
                show_help: true,
                remember_me: true,
                detected_steam_account: Some("dasher".to_string()),
                detected_steam_library: Some(
                    "Steam library detected: /home/dasher/.local/share/Steam (4 games)".to_string(),
                ),
                ..LoginViewState::default()
            };
            let _ = render_login_view(&state, &colors, &on_action);
        }
    }

    #[test]
    fn text_field_state_supports_cursor_selection_and_editing() {
        let mut f = TextFieldState::from_text("hello".to_string());
        assert_eq!(f.cursor, 5);
        f.move_left(false);
        f.move_left(false);
        f.insert_str("XY", None, false);
        assert_eq!(f.text, "helXYlo");
        assert_eq!(f.cursor, 5);

        f.move_home(true);
        assert_eq!(f.selected_text().as_deref(), Some("helXY"));
        f.backspace();
        assert_eq!(f.text, "lo");
        assert_eq!(f.cursor, 0);

        f.delete_forward();
        assert_eq!(f.text, "o");
        f.select_all();
        assert_eq!(f.selected_text().as_deref(), Some("o"));
    }
}
