//! Entrypoint for the vapourust desktop client.

mod config;

use config::{AppConfig, AppPaths};
use gpui::{div, prelude::*, rgb, size, App, Bounds, Context, Window, WindowBounds, WindowOptions};
use tracing_subscriber::EnvFilter;
use vapourust_ui::icons::IconId;
use vapourust_ui::theme::{Theme, ThemeId};

struct RootView {
    theme: Theme,
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(self.theme.colors.bg_window))
            .text_color(rgb(self.theme.colors.text_primary))
            .child("vapourust")
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let paths = AppPaths::resolve();
    let cfg = AppConfig::load_or_default(&paths);
    let _mode = cfg.mode;
    let theme = match cfg.theme_id {
        ThemeId::CosmicDark => Theme::cosmic_dark(),
        ThemeId::Qt6Breeze => Theme::qt6_breeze(),
        ThemeId::SteamClassic => Theme::steam_classic(),
        ThemeId::Custom(_) => Theme::cosmic_dark(),
    };

    if std::env::var("VAPOURUST_TEST_MODE").as_deref() == Ok("1") {
        let _svg = IconId::SteamAvatarDefault.svg();
        tracing::info!(theme = %theme.name, "vapourust test mode initialized");
        std::process::exit(0);
    }

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(gpui::px(1280.0), gpui::px(800.0)), cx);
        let initial_theme = theme.clone();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| RootView {
                    theme: initial_theme,
                })
            },
        )
        .detach();
    });
}
