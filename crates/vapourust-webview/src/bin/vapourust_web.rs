//! Integrated WebKit2GTK browser window for vapourust with CSD, Steam UA, cookies, and `steam://` IPC.

use gtk::prelude::*;
use std::cell::Cell;
use std::io::Write as _;
use std::path::PathBuf;
use std::rc::Rc;
use vapourust_webview::session_bridge::{
    build_session_cookies, parse_steam_uri, SteamUri, STEAM_CLIENT_USER_AGENT,
};
use webkit2gtk::{
    CacheModel, CookieManagerExt, CookiePersistentStorage, HardwareAccelerationPolicy,
    NavigationPolicyDecision, NavigationPolicyDecisionExt, PolicyDecisionExt, PolicyDecisionType,
    SettingsExt, URIRequestExt, WebContext, WebContextExt, WebView, WebViewExt, WebsiteDataManager,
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

fn uri_queue_file_path() -> PathBuf {
    if let Some(path) = std::env::var_os("VAPOURUST_URI_QUEUE_FILE") {
        PathBuf::from(path)
    } else if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        PathBuf::from(xdg).join("vapourust").join("uri_queue.txt")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home)
            .join(".cache")
            .join("vapourust")
            .join("uri_queue.txt")
    } else {
        std::env::temp_dir().join("vapourust-uri-queue.txt")
    }
}

fn enqueue_steam_uri(raw: &str) {
    let path = uri_queue_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{raw}");
        let _ = file.flush();
    }
}

fn handle_steam_uri_in_webview(wv: &WebView, raw: &str) {
    match parse_steam_uri(raw) {
        Some(SteamUri::Store(id)) => {
            wv.load_uri(&format!("https://store.steampowered.com/app/{id}/"));
        }
        Some(SteamUri::OpenUrl(u)) if u.starts_with("http://") || u.starts_with("https://") => {
            wv.load_uri(&u);
        }
        _ => enqueue_steam_uri(raw),
    }
}

fn generate_session_id() -> String {
    if let Ok(id) = std::env::var("VAPOURUST_WEB_SESSION_ID") {
        if !id.is_empty() {
            return id;
        }
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    format!("{:024x}", nanos ^ (pid << 64))
        .chars()
        .take(24)
        .collect()
}

fn inject_steam_cookies(context: &WebContext, profile_dir: &std::path::Path) {
    let Some(cm) = context.cookie_manager() else {
        return;
    };
    let cookie_db = profile_dir.join("cookies.sqlite");
    cm.set_persistent_storage(
        &cookie_db.to_string_lossy(),
        CookiePersistentStorage::Sqlite,
    );

    let Ok(steam_id_raw) = std::env::var("VAPOURUST_WEB_STEAM_ID") else {
        return;
    };
    let Ok(steam_id) = steam_id_raw.parse::<u64>() else {
        return;
    };
    let Ok(access_token) = std::env::var("VAPOURUST_WEB_ACCESS_TOKEN") else {
        return;
    };
    if steam_id == 0 || access_token.is_empty() {
        return;
    }

    let session_id = generate_session_id();
    for spec in build_session_cookies(steam_id, &access_token, &session_id) {
        let mut cookie = soup::Cookie::new(&spec.name, &spec.value, &spec.domain, &spec.path, -1);
        cookie.set_http_only(spec.http_only);
        cookie.set_secure(spec.secure);
        cm.add_cookie(&mut cookie, None::<&gtk::gio::Cancellable>, |_| {});
    }
}

fn main() {
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11,wayland");
    }

    let (url, title) = parse_args();
    if gtk::init().is_err() {
        eprintln!("failed to initialize gtk");
        std::process::exit(1);
    }

    let css = gtk::CssProvider::new();
    let _ = css.load_from_data(
        b"headerbar { background: #181a1f; color: #e6e8ee; border-bottom: 1px solid #22262e; min-height: 42px; padding: 4px 8px; }
          headerbar button { background: #22262e; color: #e6e8ee; border: none; border-radius: 6px; padding: 4px 8px; min-height: 28px; }
          headerbar button:hover { background: #2d3340; }
          headerbar button:disabled { opacity: 0.4; }
          headerbar entry { background: #111318; color: #e6e8ee; border: 1px solid #2d3340; border-radius: 6px; padding: 4px 10px; min-height: 28px; caret-color: #66c0f4; }
          headerbar entry:focus { border-color: #1a9fff; }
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
    gtk::Window::set_default_icon_name("vapourust");

    let header = gtk::HeaderBar::new();
    header.set_show_close_button(true);
    header.set_title(Some(&title));

    let back_btn = gtk::Button::new();
    back_btn.set_image(Some(&gtk::Image::from_icon_name(
        Some("go-previous-symbolic"),
        gtk::IconSize::SmallToolbar,
    )));
    back_btn.set_tooltip_text(Some("Back"));

    let fwd_btn = gtk::Button::new();
    fwd_btn.set_image(Some(&gtk::Image::from_icon_name(
        Some("go-next-symbolic"),
        gtk::IconSize::SmallToolbar,
    )));
    fwd_btn.set_tooltip_text(Some("Forward"));

    let reload_btn = gtk::Button::new();
    reload_btn.set_image(Some(&gtk::Image::from_icon_name(
        Some("view-refresh-symbolic"),
        gtk::IconSize::SmallToolbar,
    )));
    reload_btn.set_tooltip_text(Some("Reload"));

    let url_entry = gtk::Entry::new();
    url_entry.set_text(&url);
    url_entry.set_width_chars(54);
    url_entry.set_hexpand(true);
    url_entry.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );

    header.pack_start(&back_btn);
    header.pack_start(&fwd_btn);
    header.pack_start(&reload_btn);
    header.set_custom_title(Some(&url_entry));
    window.set_titlebar(Some(&header));

    let profile = web_profile_dir();
    let _ = std::fs::create_dir_all(&profile);
    let data_dir = profile.to_string_lossy().to_string();
    let mgr = WebsiteDataManager::builder()
        .base_data_directory(&data_dir)
        .base_cache_directory(&data_dir)
        .build();
    let context = WebContext::with_website_data_manager(&mgr);
    context.set_cache_model(CacheModel::WebBrowser);
    inject_steam_cookies(&context, &profile);

    let webview = WebView::with_context(&context);
    if let Some(settings) = WebViewExt::settings(&webview) {
        settings.set_user_agent(Some(STEAM_CLIENT_USER_AGENT));
        settings.set_enable_javascript(true);
        settings.set_enable_webgl(true);
        settings.set_enable_smooth_scrolling(true);
        settings.set_enable_page_cache(true);
        settings.set_enable_dns_prefetching(true);
        settings.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Always);
        settings.set_javascript_can_open_windows_automatically(true);
    }

    let wv_back = webview.clone();
    back_btn.connect_clicked(move |_| wv_back.go_back());
    let wv_fwd = webview.clone();
    fwd_btn.connect_clicked(move |_| wv_fwd.go_forward());
    let wv_rel = webview.clone();
    reload_btn.connect_clicked(move |_| wv_rel.reload());

    let wv_url = webview.clone();
    url_entry.connect_activate(move |entry| {
        let raw = entry.text();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        if trimmed.starts_with("steam://") {
            handle_steam_uri_in_webview(&wv_url, trimmed);
        } else if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            wv_url.load_uri(trimmed);
        } else {
            wv_url.load_uri(&format!("https://{trimmed}"));
        }
    });

    let entry_clone = url_entry.clone();
    let back_clone = back_btn.clone();
    let fwd_clone = fwd_btn.clone();
    webview.connect_uri_notify(move |wv| {
        if let Some(uri) = wv.uri() {
            if !entry_clone.has_focus() {
                entry_clone.set_text(uri.as_str());
            }
        }
        back_clone.set_sensitive(wv.can_go_back());
        fwd_clone.set_sensitive(wv.can_go_forward());
    });

    let win_title = window.clone();
    webview.connect_title_notify(move |wv| {
        if let Some(t) = wv.title() {
            if !t.is_empty() {
                win_title.set_title(t.as_str());
            }
        }
    });

    webview.connect_create(|wv, action| {
        if let Some(uri) = action.request().and_then(|r| r.uri()) {
            let s = uri.as_str();
            if s.starts_with("steam://") {
                handle_steam_uri_in_webview(wv, s);
            } else {
                wv.load_uri(s);
            }
        }
        None
    });

    webview.connect_decide_policy(|wv, decision, decision_type| {
        if matches!(
            decision_type,
            PolicyDecisionType::NavigationAction | PolicyDecisionType::NewWindowAction
        ) {
            if let Ok(nav) = decision.clone().downcast::<NavigationPolicyDecision>() {
                if let Some(uri) = nav
                    .navigation_action()
                    .and_then(|a| a.request())
                    .and_then(|r| r.uri())
                {
                    let s = uri.as_str();
                    if s.starts_with("steam://") {
                        decision.ignore();
                        handle_steam_uri_in_webview(wv, s);
                        return true;
                    }
                }
            }
        }
        false
    });

    let reloaded_once = Rc::new(Cell::new(false));
    let entry_term = url_entry.clone();
    webview.connect_web_process_terminated(move |wv, _| {
        if !reloaded_once.get() {
            reloaded_once.set(true);
            entry_term.set_placeholder_text(Some("Web process terminated — reloading..."));
            wv.reload();
        } else {
            entry_term.set_placeholder_text(Some("Web process terminated."));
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
