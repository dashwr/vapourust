//! On-demand WebView routing for Steam Store, Community, Profile, and game web tabs.

use gpui::{div, prelude::*, px, rgb, Div, SharedString};
use vapourust_ui::actions::{NavTab, OnAction, UiAction};
use vapourust_ui::icons::{icon_svg, IconId};
use vapourust_ui::theme::ThemeColors;
use vapourust_webview::host::{WebViewConfig, WebViewHost};

/// Routes native navigation tabs to canonical Steam web URLs and manages the on-demand host.
pub struct WebViewRouter {
    pub host: WebViewHost,
    pub show_address_bar: bool,
}

impl Default for WebViewRouter {
    fn default() -> Self {
        Self {
            host: WebViewHost::new(WebViewConfig::default()),
            show_address_bar: true,
        }
    }
}

impl WebViewRouter {
    pub fn open_for_nav(&mut self, nav: NavTab) {
        let url = match nav {
            NavTab::Store => "https://store.steampowered.com/",
            NavTab::Community => "https://steamcommunity.com/",
            NavTab::Profile => "https://steamcommunity.com/my/profile",
            NavTab::Library | NavTab::Friends | NavTab::Downloads => {
                self.host.close();
                return;
            }
        };
        self.host.open(url);
    }

    pub fn open_url(&mut self, url: &str) {
        self.host.open(url);
    }

    pub fn close(&mut self) {
        self.host.close();
    }
}

pub fn render_webview_panel(
    router: &WebViewRouter,
    nav: NavTab,
    colors: &ThemeColors,
    on_action: &OnAction,
) -> Div {
    let url = router
        .host
        .current_url()
        .unwrap_or("https://store.steampowered.com/");
    let title = match nav {
        NavTab::Store => "Steam Store",
        NavTab::Community => "Steam Community",
        NavTab::Profile => "dasher Profile",
        _ => "Steam Web",
    };

    let on_back = on_action.clone();
    let on_open_ext = on_action.clone();
    let ext_url = url.to_string();

    div()
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .bg(rgb(colors.bg_window))
        .when(router.show_address_bar, |this| {
            this.child(
                div()
                    .h(px(40.0))
                    .w_full()
                    .px(px(16.0))
                    .bg(rgb(colors.bg_surface))
                    .border_b_1()
                    .border_color(rgb(colors.bg_surface_alt))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(icon_svg(IconId::Globe, 14.0, colors.accent))
                            .child(
                                div()
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(colors.bg_input))
                                    .text_xs()
                                    .text_color(rgb(colors.text_secondary))
                                    .child(SharedString::from(url.to_string())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("webview-open-chromium")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(colors.accent))
                                    .text_xs()
                                    .text_color(rgb(colors.text_primary))
                                    .cursor_pointer()
                                    .on_click(move |_, w, app| {
                                        on_open_ext(
                                            UiAction::OpenExternalWeb(ext_url.clone()),
                                            w,
                                            app,
                                        );
                                    })
                                    .child("Open in Chromium"),
                            )
                            .child(
                                div()
                                    .id("webview-return-library")
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(colors.bg_elevated))
                                    .text_xs()
                                    .text_color(rgb(colors.text_primary))
                                    .cursor_pointer()
                                    .on_click(move |_, w, app| {
                                        on_back(UiAction::SetNav(NavTab::Library), w, app);
                                    })
                                    .child("Return to Library (Unload WebView)"),
                            ),
                    ),
            )
        })
        .child(
            div()
                .flex_1()
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_lg()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(colors.text_primary))
                        .child(SharedString::from(title)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(colors.text_secondary))
                        .child(SharedString::from(format!(
                            "On-demand WebView active for {url}. Returning to Library unloads the web process."
                        ))),
                ),
        )
}
