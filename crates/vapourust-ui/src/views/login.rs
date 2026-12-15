//! Steam authentication view supporting credentials, Steam Guard, and QR login.

use crate::actions::{OnAction, UiAction};
use crate::icons::{icon_svg, IconId};
use crate::theme::ThemeColors;
use gpui::{div, prelude::*, px, rgb, Div, SharedString};

/// Active authentication method in the login view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LoginMode {
    #[default]
    Credentials,
    QrCode,
}

/// UI state for the Steam login card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoginViewState {
    pub mode: LoginMode,
    pub username: String,
    pub guard_prompt: Option<String>,
    pub qr_modules: Option<(usize, Vec<bool>)>,
    pub status_text: String,
    pub detected_steam_account: Option<String>,
    pub detected_steam_library: Option<String>,
}

/// Renders the flat Steam login card with Credentials/QR tabs, QR matrix, and status feedback.
pub fn render_login_view(
    state: &LoginViewState,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let on_local_session = on_action.clone();
    let on_web_login = on_action.clone();
    let mut card = div()
        .flex()
        .flex_col()
        .w(px(420.0))
        .p(px(24.0))
        .gap(px(16.0))
        .rounded(px(8.0))
        .bg(rgb(colors.bg_surface))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .text_color(rgb(colors.text_primary));

    // Header
    let on_close = on_action.clone();
    let close_btn = div()
        .id("login-close-btn")
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(4.0))
        .bg(rgb(colors.bg_surface_alt))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(colors.bg_elevated)))
        .on_click(move |_ev, win, cx| {
            on_close(UiAction::CloseLogin, win, cx);
        })
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .child(icon_svg(IconId::X, 12.0, colors.text_secondary))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child("Close"),
        );

    card = card.child(
        div()
            .flex()
            .flex_row()
            .justify_between()
            .items_start()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("Sign in to Steam"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text_secondary))
                            .child("vapourust native client"),
                    ),
            )
            .child(close_btn),
    );

    // Mode tabs
    let creds_active = state.mode == LoginMode::Credentials;
    let qr_active = state.mode == LoginMode::QrCode;
    let tabs = div()
        .flex()
        .gap(px(8.0))
        .child(mode_tab(
            "login-tab-credentials",
            "Credentials",
            LoginMode::Credentials,
            creds_active,
            colors,
            on_action,
        ))
        .child(mode_tab(
            "login-tab-qr",
            "QR Code",
            LoginMode::QrCode,
            qr_active,
            colors,
            on_action,
        ));
    card = card.child(tabs);

    // Mode body
    match state.mode {
        LoginMode::Credentials => {
            let username_display = if state.username.is_empty() {
                "Enter Steam account name".to_string()
            } else {
                state.username.clone()
            };

            let mut form = div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(input_box("Account Name", &username_display, colors))
                .child(input_box("Password", "********", colors));

            if let Some(prompt) = &state.guard_prompt {
                form = form.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .p(px(10.0))
                        .rounded(px(6.0))
                        .bg(rgb(colors.bg_surface_alt))
                        .border_1()
                        .border_color(rgb(colors.accent))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(colors.accent))
                                .child("Steam Guard"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(colors.text_secondary))
                                .child(SharedString::from(prompt.clone())),
                        ),
                );
            }

            let on_submit = on_action.clone();
            form = form.child(
                div()
                    .id("login-submit-btn")
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(colors.accent))
                    .text_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(colors.bg_window))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .on_click(move |_ev, win, cx| {
                        on_submit(UiAction::SubmitDemoLogin, win, cx);
                    })
                    .child("Sign In"),
            );

            card = card.child(form);
        }
        LoginMode::QrCode => {
            let qr_box = match &state.qr_modules {
                Some((size, modules)) if *size > 0 && modules.len() == size * size => {
                    render_qr_matrix(*size, modules, colors)
                }
                _ => div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(200.0))
                    .h(px(200.0))
                    .rounded(px(6.0))
                    .bg(rgb(colors.bg_input))
                    .text_xs()
                    .text_color(rgb(colors.text_muted))
                    .child("Generating QR code..."),
            };

            let on_qr = on_action.clone();
            let generate_btn = div()
                .id("login-generate-qr-btn")
                .px(px(16.0))
                .py(px(8.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_elevated))
                .border_1()
                .border_color(rgb(colors.bg_surface_alt))
                .text_sm()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(colors.text_primary))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(colors.bg_surface_alt)))
                .on_click(move |_ev, win, cx| {
                    on_qr(UiAction::TriggerDemoQr, win, cx);
                })
                .child("Generate QR");

            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0))
                    .child(qr_box)
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.text_secondary))
                            .child("Scan with the Steam Mobile App to sign in."),
                    )
                    .child(generate_btn),
            );
        }
    }

    // Status feedback
    if !state.status_text.is_empty() {
        card = card.child(
            div()
                .p(px(10.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_input))
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(state.status_text.clone())),
        );
    }

    if let Some(lib_info) = &state.detected_steam_library {
        card = card.child(
            div()
                .p(px(8.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_input))
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(SharedString::from(lib_info.clone())),
        );
    }

    if let Some(account) = &state.detected_steam_account {
        card = card.child(
            div()
                .id("login-local-steam-session")
                .w_full()
                .py(px(9.0))
                .px(px(12.0))
                .rounded(px(6.0))
                .bg(rgb(colors.bg_elevated))
                .border_1()
                .border_color(rgb(colors.accent))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(colors.text_primary))
                .cursor_pointer()
                .on_click(move |_, w, app| {
                    on_local_session(UiAction::LoginUseLocalSteamAccount, w, app);
                })
                .child(SharedString::from(format!(
                    "Continue with local Steam session ({account})"
                ))),
        );
    }

    card = card.child(
        div()
            .id("login-steam-community-web")
            .w_full()
            .py(px(9.0))
            .px(px(12.0))
            .rounded(px(6.0))
            .bg(rgb(colors.bg_elevated))
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgb(colors.text_primary))
            .cursor_pointer()
            .on_click(move |_, w, app| {
                on_web_login(
                    UiAction::OpenExternalWeb("https://steamcommunity.com/login/home/".to_string()),
                    w,
                    app,
                );
            })
            .child("Sign In via Steam Community (Chromium)"),
    );

    div()
        .flex()
        .items_center()
        .justify_center()
        .size_full()
        .bg(rgb(colors.bg_window))
        .child(card)
}

fn mode_tab(
    id: &'static str,
    label: &str,
    mode: LoginMode,
    active: bool,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> gpui::Stateful<Div> {
    let on_click = on_action.clone();
    let mut el = div()
        .id(id)
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .py(px(8.0))
        .rounded(px(4.0))
        .text_sm()
        .cursor_pointer()
        .on_click(move |_ev, win, cx| {
            on_click(UiAction::SetLoginMode(mode), win, cx);
        })
        .child(SharedString::from(label.to_string()));

    if active {
        el = el
            .bg(rgb(colors.accent))
            .text_color(rgb(colors.bg_window))
            .font_weight(gpui::FontWeight::SEMIBOLD);
    } else {
        el = el
            .bg(rgb(colors.bg_surface_alt))
            .text_color(rgb(colors.text_secondary))
            .hover(|s| s.bg(rgb(colors.bg_elevated)));
    }
    el
}

fn input_box(label: &str, value: &str, colors: &ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_xs()
                .text_color(rgb(colors.text_secondary))
                .child(label.to_string()),
        )
        .child(
            div()
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(4.0))
                .bg(rgb(colors.bg_input))
                .border_1()
                .border_color(rgb(colors.bg_elevated))
                .text_sm()
                .text_color(rgb(colors.text_primary))
                .child(value.to_string()),
        )
}

fn render_qr_matrix(size: usize, modules: &[bool], colors: &ThemeColors) -> Div {
    let cell_px = 6.0;
    let mut matrix = div()
        .flex()
        .flex_col()
        .p(px(12.0))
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

    div()
        .p(px(2.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(colors.bg_elevated))
        .child(matrix)
}
