//! Integrated WebKit2GTK browser window for vapourust with CSD and Steam cookie injection.

use gtk::prelude::*;
use std::path::PathBuf;
use webkit2gtk::{
    CookieManagerExt, SettingsExt, WebContext, WebContextExt, WebView, WebViewExt,
    WebsiteDataManager,
};

fn parse_args() -> (String, String) {
    let mut url = "https://store.steampowered.com/".to_string();
    let mut title = "vapourust Web".to_string();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--url" => {
                if let Some(v) = args.next() {
                    url = v;
                }
            }
            "--title" => {
                if let Some(v) = args.next() {
                    title = v;
                }
            }
            _ => {}
        }
    }
    (url, title)
}

fn web_profile_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(xdg).join("vapourust").join("web_profile")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("vapourust")
            .join("web_profile")
    } else {
        std::env::temp_dir().join("vapourust-web-profile")
    }
}

fn inject_steam_cookies(context: &WebContext) {
    let Ok(steam_id) = std::env::var("VAPOURUST_WEB_STEAM_ID") else {
        return;
    };
    let Ok(access_token) = std::env::var("VAPOURUST_WEB_ACCESS_TOKEN") else {
        return;
    };
    if steam_id.is_empty() || access_token.is_empty() {
        return;
    }
    let Some(cm) = context.cookie_manager() else {
        return;
    };
    let cookie_val = format!("{steam_id}%7C%7C{access_token}");
    for domain in [".steampowered.com", ".steamcommunity.com"] {
        let mut cookie = soup::Cookie::new("steamLoginSecure", &cookie_val, domain, "/", -1);
        cookie.set_http_only(true);
        cookie.set_secure(true);
        cm.add_cookie(&mut cookie, None::<&gtk::gio::Cancellable>, |_| {});
    }
}

fn main() {
    let (url, title) = parse_args();
    if gtk::init().is_err() {
        eprintln!("failed to initialize gtk");
        std::process::exit(1);
    }

    let css = gtk::CssProvider::new();
    let _ = css.load_from_data(
        b"headerbar { background: #181a1f; color: #e6e8ee; border-bottom: 1px solid #22262e; min-height: 38px; }
          headerbar button { background: #22262e; color: #e6e8ee; border: none; border-radius: 6px; padding: 4px 8px; }
          headerbar button:hover { background: #2d3340; }
          window { background: #181a1f; }",
    );
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_default_size(1160, 760);
    window.set_title(&title);
    gtk::glib::set_prgname(Some("vapourust"));

    let header = gtk::HeaderBar::new();
    header.set_show_close_button(true);
    header.set_title(Some(&title));
    header.set_subtitle(Some(&url));

    let back_btn = gtk::Button::with_label("<");
    let fwd_btn = gtk::Button::with_label(">");
    let reload_btn = gtk::Button::with_label("R");
    header.pack_start(&back_btn);
    header.pack_start(&fwd_btn);
    header.pack_start(&reload_btn);
    window.set_titlebar(Some(&header));

    let profile = web_profile_dir();
    let _ = std::fs::create_dir_all(&profile);
    let data_dir = profile.to_string_lossy().to_string();
    let mgr = WebsiteDataManager::builder()
        .base_data_directory(&data_dir)
        .base_cache_directory(&data_dir)
        .build();
    let context = WebContext::with_website_data_manager(&mgr);
    inject_steam_cookies(&context);

    let webview = WebView::with_context(&context);
    if let Some(settings) = WebViewExt::settings(&webview) {
        settings.set_enable_javascript(true);
        settings.set_enable_webgl(true);
    }

    let wv_back = webview.clone();
    back_btn.connect_clicked(move |_| wv_back.go_back());
    let wv_fwd = webview.clone();
    fwd_btn.connect_clicked(move |_| wv_fwd.go_forward());
    let wv_rel = webview.clone();
    reload_btn.connect_clicked(move |_| wv_rel.reload());

    let hdr_clone = header.clone();
    webview.connect_uri_notify(move |wv| {
        if let Some(uri) = wv.uri() {
            hdr_clone.set_subtitle(Some(uri.as_str()));
        }
    });

    webview.load_uri(&url);
    window.add(&webview);
    window.connect_delete_event(|_, _| {
        gtk::main_quit();
        gtk::glib::Propagation::Proceed
    });
    window.show_all();
    gtk::main();
}
