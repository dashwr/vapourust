//! Entrypoint for the vapourust desktop client.

mod config;
mod webview_router;

use config::{AppConfig, AppMode, AppPaths};
use gpui::{
    div, ease_out_quint, prelude::*, px, rgb, size, Animation, AnimationExt as _, App, Bounds,
    Context, SharedString, Window, WindowBounds, WindowOptions,
};
use std::rc::Rc;
use std::time::Duration;
use steam_local::discovery::discover_steam_install;
use steam_local::library::LocalLibraryIndex;
use steam_social::chat::{ChatAttachment, ChatEngine};
use steam_social::friends::FriendsRoster;
use tracing_subscriber::EnvFilter;
use vapourust_ui::actions::{GameWebRoute, NavTab, OnAction, UiAction};
use vapourust_ui::artwork::resolve_game_artwork;
use vapourust_ui::components::{
    render_confirm_modal, render_notice_modal, render_verify_modal, render_window_titlebar,
    VerifyModalState,
};
use vapourust_ui::controller::has_connected_controller;
use vapourust_ui::icons::{icon_svg, IconId};
use vapourust_ui::menus::{render_menu_overlay, MenuAction, MenuId, MenuState};
use vapourust_ui::sound::{SoundPlayer, UiSound};
use vapourust_ui::theme::{Theme, ThemeId};
use vapourust_ui::views::deck_mode::{render_deck_mode, DeckModeState, DeckPage, DeckTab};
use vapourust_ui::views::friends::{render_friends_view, FriendsViewState};
use vapourust_ui::views::game_detail::{render_game_detail, GameDetailState};
use vapourust_ui::views::library::{
    render_library_home, render_library_sidebar, GameItem, LibraryState,
};
use vapourust_ui::views::login::{
    render_login_view, LoginField, LoginMode, LoginStep, LoginViewState, TextFieldState,
};
use vapourust_ui::views::settings::{render_settings, SettingsSection, SettingsState};

struct VapourustShell {
    paths: AppPaths,
    config: AppConfig,
    theme: Theme,
    nav: NavTab,
    library: LibraryState,
    game_detail: GameDetailState,
    settings: SettingsState,
    deck_mode: DeckModeState,
    friends: FriendsViewState,
    roster: FriendsRoster,
    chat: ChatEngine,
    login: LoginViewState,
    menus: MenuState,
    show_settings: bool,
    show_login: bool,
    confirm_sign_out: bool,
    confirm_uninstall: Option<(u32, String)>,
    user_status: String,
    status_toast: Option<String>,
    notice: Option<(String, String)>,
    controller_connected: bool,
    deck_sort_alpha: bool,
    deck_history: Vec<DeckPage>,
    sound: SoundPlayer,
    webview: webview_router::WebViewRouter,
    process_manager: steam_launch::runner::GameProcessManager,
    cloud_store: steam_launch::cloud::CloudSyncStore,
    cloud_conflict: Option<vapourust_ui::views::storage_bind::CloudConflictModalState>,
    verify_modal: Option<VerifyModalState>,
    local_index: Option<steam_local::library::LocalLibraryIndex>,
    steam_root: Option<std::path::PathBuf>,
    active_session: Option<steam_net::session::StoredSession>,
    achievements_cache:
        std::collections::HashMap<u32, Vec<vapourust_ui::views::game_detail::AchievementEntry>>,
}

impl VapourustShell {
    fn new(paths: AppPaths, config: AppConfig) -> Self {
        let theme = theme_from_id(&config.theme_id);
        let install = discover_steam_install(config.steam_path.as_deref());
        let steam_root = install.as_ref().map(|i| i.root.clone());
        let local_index = install
            .as_ref()
            .map(steam_local::library::LocalLibraryIndex::scan);
        let detected_account = detect_local_steam_account(steam_root.as_deref());
        let saved_account = load_session_marker(&paths.config_dir);
        let active_session = if std::env::var_os("VAPOURUST_TEST_MODE").is_none() {
            saved_account.as_deref().and_then(|acc| {
                steam_net::session::default_session_store()
                    .ok()
                    .and_then(|store| store.load(acc).ok().flatten())
            })
        } else {
            None
        };
        let initial_user_status = if saved_account.is_some() {
            "Online".to_string()
        } else {
            "Offline".to_string()
        };
        let initial_login_status = saved_account
            .as_ref()
            .map(|a| format!("Signed in as {a}"))
            .unwrap_or_default();
        let initial_show_login = false;
        let detected_steam_library = match (&steam_root, &local_index) {
            (Some(root), Some(idx)) => {
                let game_count = idx
                    .games
                    .iter()
                    .filter(|g| !is_steam_tool(g.app_id, &g.name))
                    .count();
                Some(format!(
                    "Steam library detected: {} ({game_count} games)",
                    root.display()
                ))
            }
            (Some(root), None) => Some(format!("Steam folder: {}", root.display())),
            (None, _) => {
                Some("No local Steam library found — set path in Settings -> Storage.".to_string())
            }
        };
        let mut library = load_local_library_or_demo(install.as_ref(), steam_root.as_deref());
        if library.selected_app_id.is_none() {
            library.selected_app_id = library.games.first().map(|g| g.app_id);
        }

        let mut config = config;
        config.mode = AppMode::Deck;

        let mut settings = SettingsState {
            active_theme: config.theme_id.clone(),
            ..Default::default()
        };
        let mut deck_mode = DeckModeState::default();
        if let Some(ref session) = active_session {
            settings.account_name = saved_account
                .clone()
                .unwrap_or_else(|| session.account_name.clone());
            settings.account_status = initial_user_status.clone();
            settings.friend_code = (session.steam_id & 0xFFFF_FFFF).to_string();
            let cached_avatar = paths
                .cache_dir
                .join("avatars")
                .join(format!("{}.jpg", session.steam_id));
            if cached_avatar.exists() {
                deck_mode.user_avatar = Some(cached_avatar.clone());
                settings.account_avatar = Some(cached_avatar);
            }
        }
        let ui_sounds_enabled = settings.ui_sounds_enabled;

        let is_test_mode = std::env::var_os("VAPOURUST_TEST_MODE").is_some();
        let (friends, roster, chat) = if is_test_mode {
            (
                FriendsViewState::sanitized_demo(),
                FriendsRoster::sanitized_demo(),
                ChatEngine::sanitized_demo(),
            )
        } else {
            (
                FriendsViewState::default(),
                FriendsRoster::default(),
                ChatEngine::default(),
            )
        };

        Self {
            paths,
            config,
            theme,
            nav: NavTab::Library,
            library,
            game_detail: GameDetailState::default(),
            settings,
            deck_mode,
            friends,
            roster,
            chat,
            login: LoginViewState {
                username: saved_account
                    .clone()
                    .or_else(|| detected_account.clone())
                    .unwrap_or_default(),
                status_text: initial_login_status,
                detected_steam_account: detected_account,
                detected_steam_library,
                ..LoginViewState::default()
            },
            menus: MenuState::default(),
            show_settings: false,
            show_login: initial_show_login,
            confirm_sign_out: false,
            confirm_uninstall: None,
            user_status: initial_user_status,
            status_toast: None,
            notice: None,
            controller_connected: has_connected_controller(),
            deck_sort_alpha: true,
            deck_history: Vec::new(),
            sound: SoundPlayer::with_steam_root(ui_sounds_enabled, steam_root.clone()),
            webview: webview_router::WebViewRouter::default(),
            process_manager: steam_launch::runner::GameProcessManager::new(),
            cloud_store: steam_launch::cloud::CloudSyncStore::new(),
            cloud_conflict: None,
            verify_modal: None,
            local_index,
            steam_root,
            active_session,
            achievements_cache: std::collections::HashMap::new(),
        }
    }

    fn effective_colors(&self) -> vapourust_ui::theme::ThemeColors {
        if self.settings.high_contrast {
            self.theme.colors.with_high_contrast()
        } else {
            self.theme.colors
        }
    }

    fn has_controller(&self) -> bool {
        self.controller_connected || self.settings.preview_controller_glyphs
    }

    fn sync_steam_account(&mut self, cx: &mut Context<Self>) {
        if std::env::var_os("VAPOURUST_TEST_MODE").is_some() {
            return;
        }
        let Some(mut session) = self.active_session.clone() else {
            return;
        };
        if session.refresh_token.is_empty() || session.steam_id == 0 {
            return;
        }
        let cache_dir = self.paths.cache_dir.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let now_unix = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let needs_refresh = session
                .access_token
                .as_deref()
                .map(|t| steam_net::session::is_jwt_expired(t, now_unix))
                .unwrap_or(true);
            if needs_refresh {
                if let Ok((new_access, new_refresh)) =
                    steam_net::auth_qr::generate_access_token_live(
                        &session.refresh_token,
                        session.steam_id,
                    )
                {
                    session.access_token = Some(new_access);
                    if let Some(rt) = new_refresh {
                        session.refresh_token = rt;
                    }
                    if let Ok(store) = steam_net::session::default_session_store() {
                        let _ = store.save(&session);
                    }
                }
            }
            let Some(access_token) = session.access_token.as_deref() else {
                return;
            };
            let own_summary =
                steam_net::api::fetch_player_summaries_live(access_token, &[session.steam_id])
                    .ok()
                    .and_then(|v| v.into_iter().next());

            let own_avatar_path = own_summary.as_ref().and_then(|me| {
                if me.avatar_url.is_empty() {
                    return None;
                }
                let avatars_dir = cache_dir.join("avatars");
                let _ = std::fs::create_dir_all(&avatars_dir);
                let final_path = avatars_dir.join(format!("{}.jpg", session.steam_id));
                let tmp_path = avatars_dir.join(format!("{}.jpg.tmp", session.steam_id));
                let ok = std::process::Command::new("curl")
                    .args([
                        "-fsSL",
                        "--max-time",
                        "8",
                        "-o",
                        &tmp_path.to_string_lossy(),
                        &me.avatar_url,
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if ok && tmp_path.exists() {
                    let _ = std::fs::rename(&tmp_path, &final_path);
                } else {
                    let _ = std::fs::remove_file(&tmp_path);
                }
                final_path.exists().then_some(final_path)
            });

            let friend_ids = steam_net::api::fetch_friend_ids_live(access_token, session.steam_id)
                .unwrap_or_default();
            let friend_summaries = if friend_ids.is_empty() {
                Vec::new()
            } else {
                steam_net::api::fetch_player_summaries_live(access_token, &friend_ids)
                    .unwrap_or_default()
            };
            let owned_games =
                steam_net::api::fetch_owned_games_live(access_token, session.steam_id)
                    .unwrap_or_default();
            let recent_games =
                steam_net::api::fetch_recent_games_live(access_token, session.steam_id)
                    .unwrap_or_default();

            let _ = tx.send((
                session,
                own_summary,
                own_avatar_path,
                friend_summaries,
                owned_games,
                recent_games,
            ));
        });

        cx.spawn(async move |this, cx| {
            for _ in 0..120 {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                if let Ok((
                    updated_session,
                    own_summary,
                    own_avatar_path,
                    mut friend_summaries,
                    owned_games,
                    recent_games,
                )) = rx.try_recv()
                {
                    let _ = this.update(cx, |shell, cx| {
                        shell.settings.friend_code =
                            (updated_session.steam_id & 0xFFFF_FFFF).to_string();
                        shell.active_session = Some(updated_session);
                        if let Some(me) = own_summary {
                            shell.login.username = me.persona_name.clone();
                            shell.user_status = if me.game_extra_info.is_some() {
                                "In-Game".to_string()
                            } else if me.persona_state > 0 {
                                "Online".to_string()
                            } else {
                                "Offline".to_string()
                            };
                            shell.settings.account_name = me.persona_name.clone();
                            shell.settings.account_status = shell.user_status.clone();
                            shell.friends.my_name = me.persona_name.clone();
                            shell.roster.set_my_persona_name(&me.persona_name);
                        }
                        if let Some(avatar_path) = own_avatar_path {
                            shell.deck_mode.user_avatar = Some(avatar_path.clone());
                            shell.settings.account_avatar = Some(avatar_path);
                        }
                        if !friend_summaries.is_empty() {
                            friend_summaries.sort_by_key(|f| {
                                let tier = if f.game_extra_info.is_some() {
                                    0
                                } else if f.persona_state > 0 {
                                    1
                                } else {
                                    2
                                };
                                (tier, f.persona_name.to_lowercase())
                            });
                            shell.friends.friends = friend_summaries
                                .iter()
                                .map(|f| vapourust_ui::views::friends::FriendEntry {
                                    name: f.persona_name.clone(),
                                    status: if let Some(game) = &f.game_extra_info {
                                        vapourust_ui::views::friends::FriendStatus::InGame(
                                            game.clone(),
                                        )
                                    } else if f.persona_state > 0 {
                                        vapourust_ui::views::friends::FriendStatus::Online
                                    } else {
                                        vapourust_ui::views::friends::FriendStatus::Offline
                                    },
                                    steam_id: f.steam_id,
                                })
                                .collect();
                            shell.roster.friends = friend_summaries
                                .iter()
                                .map(|f| steam_social::friends::FriendProfile {
                                    steam_id: f.steam_id,
                                    persona_name: f.persona_name.clone(),
                                    nickname: None,
                                    state: if let Some(game_name) = &f.game_extra_info {
                                        steam_social::friends::PersonaState::InGame {
                                            app_id: f.game_id.unwrap_or(0),
                                            game_name: game_name.clone(),
                                        }
                                    } else if f.persona_state > 0 {
                                        steam_social::friends::PersonaState::Online
                                    } else {
                                        steam_social::friends::PersonaState::Offline
                                    },
                                    favorite: false,
                                })
                                .collect();
                        }
                        for og in owned_games.into_iter().chain(recent_games) {
                            if is_steam_tool(og.app_id, &og.name) {
                                continue;
                            }
                            let hours = og.playtime_forever_mins as f32 / 60.0;
                            if let Some(existing) = shell
                                .library
                                .games
                                .iter_mut()
                                .find(|g| g.app_id == og.app_id)
                            {
                                existing.playtime_hours = hours;
                                if og.rtime_last_played > 0 {
                                    existing.last_played = "Recently".to_string();
                                }
                            } else if !og.name.is_empty() {
                                let artwork =
                                    resolve_game_artwork(shell.steam_root.as_deref(), og.app_id);
                                shell.library.games.push(GameItem {
                                    app_id: og.app_id,
                                    name: og.name,
                                    installed: false,
                                    favorite: false,
                                    size_label: "Not installed".to_string(),
                                    playtime_hours: hours,
                                    last_played: if og.rtime_last_played > 0 {
                                        "Recently".to_string()
                                    } else {
                                        "Never".to_string()
                                    },
                                    collection: "Owned".to_string(),
                                    artwork,
                                });
                            }
                        }
                        shell.library.games.sort_by(|a, b| {
                            b.installed
                                .cmp(&a.installed)
                                .then_with(|| {
                                    b.playtime_hours
                                        .partial_cmp(&a.playtime_hours)
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                })
                                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                        });
                        shell.fetch_home_news_and_artwork(cx);
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    fn fetch_home_news_and_artwork(&mut self, cx: &mut Context<Self>) {
        if std::env::var_os("VAPOURUST_TEST_MODE").is_some() {
            return;
        }
        let steam_root = self.steam_root.clone();
        let top_games: Vec<(
            u32,
            String,
            Option<std::path::PathBuf>,
            Option<std::path::PathBuf>,
        )> = self
            .library
            .games
            .iter()
            .take(8)
            .map(|g| {
                (
                    g.app_id,
                    g.name.clone(),
                    g.artwork.header.clone(),
                    g.artwork.icon.clone(),
                )
            })
            .collect();
        let missing_art: Vec<u32> = self
            .library
            .games
            .iter()
            .filter(|g| g.artwork.cover_600x900.is_none() || g.artwork.header.is_none())
            .take(24)
            .map(|g| g.app_id)
            .collect();

        let cache_dir = self.paths.cache_dir.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let now_unix = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let events_cache = cache_dir.join("events");
            let _ = std::fs::create_dir_all(&events_cache);
            let mut news_raw: Vec<(u64, vapourust_ui::views::deck_mode::NewsCardItem)> = Vec::new();
            for (app_id, game_name, header_image, game_icon) in top_games {
                let events =
                    steam_net::api::fetch_partner_events_live(app_id, 2).unwrap_or_default();
                if !events.is_empty() {
                    for ev in events {
                        let age_secs = now_unix.saturating_sub(ev.date);
                        let date_label = if age_secs < 86_400 {
                            "Today".to_string()
                        } else if age_secs < 172_800 {
                            "Yesterday".to_string()
                        } else if age_secs < 604_800 {
                            format!("{} days ago", age_secs / 86_400)
                        } else {
                            format!("{} weeks ago", (age_secs / 604_800).max(1))
                        };
                        let mut cover_path = header_image.clone();
                        if let Some(img_url) = &ev.image_url {
                            let dest = events_cache.join(format!("{}.jpg", ev.gid));
                            if !dest.is_file() {
                                let _ = std::process::Command::new("curl")
                                    .args(["-fsSL", "--max-time", "5", "-o"])
                                    .arg(&dest)
                                    .arg(img_url)
                                    .status();
                            }
                            if dest.is_file() {
                                cover_path = Some(dest);
                            }
                        }
                        news_raw.push((
                            ev.date,
                            vapourust_ui::views::deck_mode::NewsCardItem {
                                app_id,
                                game_name: game_name.clone(),
                                title: ev.title,
                                snippet: ev.subtitle,
                                date_label,
                                url: ev.url,
                                header_image: cover_path,
                                game_icon: game_icon.clone(),
                            },
                        ));
                    }
                } else if let Ok(items) = steam_net::api::fetch_news_for_app_live(app_id, 2) {
                    for item in items {
                        let age_secs = now_unix.saturating_sub(item.date);
                        let date_label = if age_secs < 86_400 {
                            "Today".to_string()
                        } else if age_secs < 172_800 {
                            "Yesterday".to_string()
                        } else {
                            format!("{} days ago", age_secs / 86_400)
                        };
                        let clean: String = item
                            .contents
                            .replace(['\r', '\n'], " ")
                            .chars()
                            .take(140)
                            .collect();
                        news_raw.push((
                            item.date,
                            vapourust_ui::views::deck_mode::NewsCardItem {
                                app_id,
                                game_name: game_name.clone(),
                                title: item.title,
                                snippet: clean,
                                date_label,
                                url: item.url,
                                header_image: header_image.clone(),
                                game_icon: game_icon.clone(),
                            },
                        ));
                    }
                }
            }
            news_raw.sort_by_key(|a| std::cmp::Reverse(a.0));
            let news: Vec<_> = news_raw.into_iter().take(9).map(|(_, n)| n).collect();

            let mut updated_art = false;
            for app_id in missing_art {
                let app_cache = cache_dir.join("artwork").join(app_id.to_string());
                let _ = std::fs::create_dir_all(&app_cache);
                for (file_name, url_suffix) in [
                    ("library_600x900.jpg", "library_600x900.jpg"),
                    ("header.jpg", "header.jpg"),
                ] {
                    let dest = app_cache.join(file_name);
                    if dest.is_file() {
                        continue;
                    }
                    let url = format!(
                        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{app_id}/{url_suffix}"
                    );
                    if std::process::Command::new("curl")
                        .args(["-fsSL", "--max-time", "5", "-o"])
                        .arg(&dest)
                        .arg(&url)
                        .status()
                        .is_ok_and(|s| s.success())
                        && dest.is_file()
                    {
                        updated_art = true;
                    }
                }
            }
            let _ = tx.send((news, updated_art, steam_root, cache_dir));
        });

        cx.spawn(async move |this, cx| {
            for _ in 0..80 {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                if let Ok((news, updated_art, steam_root, cache_dir)) = rx.try_recv() {
                    let _ = this.update(cx, |shell, cx| {
                        if !news.is_empty() {
                            shell.deck_mode.news_items = news;
                        }
                        if updated_art {
                            for g in &mut shell.library.games {
                                g.artwork = vapourust_ui::artwork::resolve_game_artwork_with_cache(
                                    steam_root.as_deref(),
                                    &cache_dir,
                                    g.app_id,
                                );
                            }
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    fn fetch_achievements_for_app(&mut self, app_id: u32, cx: &mut Context<Self>) {
        if std::env::var_os("VAPOURUST_TEST_MODE").is_some() {
            return;
        }
        if let Some(cached) = self.achievements_cache.get(&app_id) {
            self.game_detail.achievements = cached.clone();
            self.game_detail.achievements_loading = false;
            return;
        }
        let Some(session) = self.active_session.as_ref() else {
            return;
        };
        let Some(access_token) = session.access_token.clone() else {
            return;
        };
        let steam_id = session.steam_id;
        let ach_cache_dir = self
            .paths
            .cache_dir
            .join("achievements")
            .join(app_id.to_string());
        self.game_detail.achievements_loading = true;
        self.game_detail.achievements.clear();

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let raw = steam_net::api::fetch_game_achievements_live(&access_token, steam_id, app_id)
                .unwrap_or_default();
            let _ = std::fs::create_dir_all(&ach_cache_dir);
            let mut list = Vec::with_capacity(raw.len());
            for (idx, item) in raw.into_iter().enumerate() {
                let icon_url = if item.achieved {
                    &item.icon_url
                } else {
                    &item.icon_gray_url
                };
                let mut icon_path = None;
                if !icon_url.is_empty() && idx < 24 {
                    let safe_name: String = item
                        .api_name
                        .chars()
                        .map(|c| {
                            if c.is_ascii_alphanumeric() || c == '_' {
                                c
                            } else {
                                '_'
                            }
                        })
                        .collect();
                    let dest = ach_cache_dir.join(format!("{safe_name}.jpg"));
                    if !dest.is_file() {
                        let _ = std::process::Command::new("curl")
                            .args(["-fsSL", "--max-time", "4", "-o"])
                            .arg(&dest)
                            .arg(icon_url)
                            .status();
                    }
                    if dest.is_file() {
                        icon_path = Some(dest);
                    }
                }
                list.push(vapourust_ui::views::game_detail::AchievementEntry {
                    name: item.name,
                    description: item.description,
                    achieved: item.achieved,
                    unlock_time: item.unlock_time,
                    icon_path,
                });
            }
            let _ = tx.send(list);
        });

        cx.spawn(async move |this, cx| {
            for _ in 0..40 {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                if let Ok(list) = rx.try_recv() {
                    let _ = this.update(cx, |shell, cx| {
                        shell.achievements_cache.insert(app_id, list.clone());
                        if shell.library.selected_app_id == Some(app_id)
                            || shell.deck_mode.selected_app_id == Some(app_id)
                        {
                            shell.game_detail.achievements = list;
                            shell.game_detail.achievements_loading = false;
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    fn push_deck_page(&mut self, next: DeckPage) {
        if matches!(next, DeckPage::Home | DeckPage::Library) {
            self.deck_history.clear();
            if self.deck_mode.page != next {
                self.deck_mode.nav_generation = self.deck_mode.nav_generation.wrapping_add(1);
            }
            self.deck_mode.page = next;
            self.deck_mode.can_go_back = false;
            return;
        }
        if self.deck_mode.page != next {
            self.deck_history.push(self.deck_mode.page);
            self.deck_mode.page = next;
            self.deck_mode.nav_generation = self.deck_mode.nav_generation.wrapping_add(1);
        }
        self.deck_mode.can_go_back = !self.deck_history.is_empty();
    }

    fn open_friends_window(&self, cx: &mut Context<Self>) {
        let state = self.friends.clone();
        let colors = self.effective_colors();
        let shell_entity = cx.entity().clone();
        let bounds = Bounds::centered(None, size(px(860.0), px(600.0)), cx);
        std::mem::drop(cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_decorations: Some(gpui::WindowDecorations::Client),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Friends & Chat".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                app_id: Some("vapourust".to_string()),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| FriendsWindow {
                    shell: shell_entity,
                    state,
                    colors,
                })
            },
        ));
    }

    fn open_web_window(&self, title: String, url: String, _cx: &mut Context<Self>) {
        let exe_sibling = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("vapourust-web")))
            .filter(|p| p.is_file());
        let mut cmd = if let Some(bin) = exe_sibling {
            std::process::Command::new(bin)
        } else {
            std::process::Command::new("vapourust-web")
        };
        cmd.arg("--url").arg(&url).arg("--title").arg(&title);
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            cmd.env("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        if std::env::var_os("GDK_BACKEND").is_none() {
            cmd.env("GDK_BACKEND", "x11,wayland");
        }
        cmd.env(
            "VAPOURUST_URI_QUEUE_FILE",
            self.paths.cache_dir.join("uri_queue.txt"),
        );
        if let Some(session) = &self.active_session {
            cmd.env("VAPOURUST_WEB_STEAM_ID", session.steam_id.to_string());
            if let Some(token) = &session.access_token {
                cmd.env("VAPOURUST_WEB_ACCESS_TOKEN", token);
            }
        }
        if cmd.spawn().is_err() {
            let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
        }
    }

    fn handle_steam_uri(&mut self, raw: &str, cx: &mut Context<Self>) {
        use vapourust_webview::session_bridge::{parse_steam_uri, SteamUri};
        let Some(uri) = parse_steam_uri(raw.trim()) else {
            return;
        };
        match uri {
            SteamUri::Run(app_id) => {
                let game_name = self
                    .library
                    .games
                    .iter()
                    .find(|g| g.app_id == app_id)
                    .map(|g| g.name.clone())
                    .unwrap_or_else(|| format!("App {app_id}"));
                let spec = resolve_game_launch_spec(
                    app_id,
                    self.local_index.as_ref(),
                    self.steam_root.as_deref(),
                );
                match self.process_manager.launch(&spec) {
                    Ok(()) => {
                        self.status_toast = Some(format!("Running {game_name}..."));
                    }
                    Err(err) => {
                        self.notice =
                            Some((format!("Failed to launch {game_name}"), err.to_string()));
                    }
                }
            }
            SteamUri::Install(app_id) | SteamUri::GameDetails(app_id) => {
                self.library.selected_app_id = Some(app_id);
                let prev = self.deck_mode.page;
                self.deck_history.push(prev);
                self.deck_mode.page = DeckPage::GameDetail(app_id);
                self.deck_mode.can_go_back = !self.deck_history.is_empty();
                self.status_toast = Some(format!("Opened app {app_id}"));
            }
            SteamUri::Store(app_id) => {
                self.open_web_window(
                    format!("Store ({app_id})"),
                    format!("https://store.steampowered.com/app/{app_id}/"),
                    cx,
                );
            }
            SteamUri::OpenFriends => {
                self.deck_mode.page = DeckPage::Friends;
            }
            SteamUri::OpenSettings => {
                self.show_settings = true;
                self.deck_mode.page = DeckPage::Settings;
            }
            SteamUri::OpenDownloads => {
                self.deck_mode.page = DeckPage::Downloads;
            }
            SteamUri::OpenProfile => {
                self.open_web_window(
                    "Steam Profile".to_string(),
                    "https://steamcommunity.com/my/profile".to_string(),
                    cx,
                );
            }
            SteamUri::OpenLibrary => {
                self.deck_mode.page = DeckPage::Library;
            }
            SteamUri::OpenUrl(url) => {
                self.open_web_window("Steam Web".to_string(), url, cx);
            }
            SteamUri::Unknown(u) => {
                self.status_toast = Some(format!("Unhandled Steam URI: {u}"));
            }
        }
        cx.notify();
    }

    fn start_uri_queue_poller(&mut self, cx: &mut Context<Self>) {
        let queue_path = self.paths.cache_dir.join("uri_queue.txt");
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            if let Ok(contents) = std::fs::read_to_string(&queue_path) {
                if !contents.trim().is_empty() {
                    let _ = std::fs::write(&queue_path, "");
                    let lines: Vec<String> = contents
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(ToString::to_string)
                        .collect();
                    let ok = this
                        .update(cx, |shell, cx| {
                            for line in lines {
                                shell.handle_steam_uri(&line, cx);
                            }
                        })
                        .is_ok();
                    if !ok {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    #[allow(dead_code)]
    fn toggle_mode(&mut self) {
        self.config.mode = match self.config.mode {
            AppMode::Desktop => AppMode::Deck,
            AppMode::Deck => AppMode::Desktop,
        };
        let _ = self.config.save_atomic(&self.paths);
    }

    fn set_theme(&mut self, id: ThemeId) {
        self.theme = theme_from_id(&id);
        self.config.theme_id = id.clone();
        self.settings.active_theme = id;
        let _ = self.config.save_atomic(&self.paths);
    }

    fn handle_action(&mut self, action: UiAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            UiAction::SetNav(tab) => {
                self.sound.play(UiSound::Nav);
                self.nav = tab;
                self.show_settings = false;
                self.show_login = false;
                self.menus.close();
                self.webview.open_for_nav(tab);
            }
            UiAction::ToggleMode => {
                self.sound.play(UiSound::Confirm);
                self.menus.close();
                self.deck_mode.steam_menu_open = false;
                self.deck_mode.quick_access_open = false;
                self.toggle_mode();
            }
            UiAction::OpenSettings => {
                self.sound.play(UiSound::DrawerOpen);
                self.show_settings = true;
                self.show_login = false;
                self.menus.close();
                self.webview.close();
                self.deck_mode.quick_access_open = false;
                self.deck_mode.steam_menu_open = false;
                if self.deck_mode.page != DeckPage::Settings {
                    let prev = self.deck_mode.page;
                    self.deck_history.push(prev);
                    self.deck_mode.page = DeckPage::Settings;
                }
                self.deck_mode.can_go_back = !self.deck_history.is_empty();
            }
            UiAction::CloseSettings => {
                self.sound.play(UiSound::Back);
                self.show_settings = false;
                if let Some(prev) = self.deck_history.pop() {
                    self.deck_mode.page = prev;
                } else {
                    self.deck_mode.page = DeckPage::Library;
                }
                self.deck_mode.can_go_back = !self.deck_history.is_empty();
            }
            UiAction::OpenLogin => {
                self.sound.play(UiSound::DrawerOpen);
                self.show_login = true;
                self.show_settings = false;
                self.menus.close();
                self.webview.close();
            }
            UiAction::CloseLogin => {
                self.sound.play(UiSound::Back);
                self.show_login = false;
            }
            UiAction::RequestSignOut => {
                self.sound.play(UiSound::Nav);
                self.confirm_sign_out = true;
                self.deck_mode.quick_access_open = false;
                self.deck_mode.steam_menu_open = false;
                self.menus.close();
            }
            UiAction::CancelSignOut => {
                self.sound.play(UiSound::Back);
                self.confirm_sign_out = false;
            }
            UiAction::ConfirmSignOut => {
                self.sound.play(UiSound::Confirm);
                self.confirm_sign_out = false;
                let account = self
                    .active_session
                    .as_ref()
                    .map(|s| s.account_name.clone())
                    .or_else(|| load_session_marker(&self.paths.config_dir));
                if let Some(acc) = account {
                    if let Ok(store) = steam_net::session::default_session_store() {
                        let _ = store.revoke(&acc);
                    }
                }
                let _ = std::fs::remove_file(self.paths.config_dir.join("session.toml"));
                if let Some(home) = std::env::var_os("HOME") {
                    let _ = std::fs::remove_file(
                        std::path::PathBuf::from(home)
                            .join(".local/share/vapourust/web_profile/cookies.sqlite"),
                    );
                }
                let init_paths = self.paths.clone();
                let init_cfg = self.config.clone();
                let win_handle = window.window_handle();
                let bounds = Bounds::centered(None, size(px(680.0), px(375.0)), cx);
                cx.spawn(async move |_, cx| {
                    if cx
                        .open_window(
                            WindowOptions {
                                window_bounds: Some(WindowBounds::Windowed(bounds)),
                                window_decorations: Some(gpui::WindowDecorations::Client),
                                titlebar: Some(gpui::TitlebarOptions {
                                    title: Some("Sign in to Steam".into()),
                                    appears_transparent: true,
                                    ..Default::default()
                                }),
                                app_id: Some("vapourust".to_string()),
                                ..Default::default()
                            },
                            move |_, cx| {
                                cx.new(|cx| {
                                    let mut w =
                                        LoginWindow::new(init_paths, init_cfg, cx.focus_handle());
                                    w.start_live_qr(cx);
                                    w
                                })
                            },
                        )
                        .await
                        .is_ok()
                    {
                        let _ = win_handle.update(cx, |_, window, _| {
                            window.remove_window();
                        });
                    }
                })
                .detach();
            }
            UiAction::OpenMenu(menu_id, app_id) => {
                self.sound.play(UiSound::Nav);
                if self.menus.is_open(menu_id) && self.menus.context_app_id == app_id {
                    self.menus.close();
                } else {
                    self.menus.open(menu_id, app_id);
                    self.menus.context_is_favorite = app_id
                        .and_then(|id| self.library.games.iter().find(|g| g.app_id == id))
                        .is_some_and(|g| g.favorite);
                }
            }
            UiAction::OpenMenuAt(menu_id, app_id, x, y) => {
                self.sound.play(UiSound::Nav);
                if self.menus.is_open(menu_id) && self.menus.context_app_id == app_id {
                    self.menus.close();
                } else {
                    self.menus.open_at(menu_id, app_id, x, y);
                    self.menus.context_is_favorite = app_id
                        .and_then(|id| self.library.games.iter().find(|g| g.app_id == id))
                        .is_some_and(|g| g.favorite);
                }
            }
            UiAction::ToggleMenuSubmenu(idx) => {
                self.sound.play(UiSound::Nav);
                if self.menus.active_submenu == Some(idx) {
                    self.menus.active_submenu = None;
                } else {
                    self.menus.active_submenu = Some(idx);
                }
            }
            UiAction::CloseMenu => {
                self.sound.play(UiSound::Back);
                self.menus.close();
            }
            UiAction::ShowNotice { title, reason } => {
                self.sound.play(UiSound::Notice);
                self.menus.close();
                self.deck_mode.steam_menu_open = false;
                self.deck_mode.quick_access_open = false;
                self.notice = Some((title, reason));
            }
            UiAction::DismissNotice => {
                self.sound.play(UiSound::Back);
                self.notice = None;
            }
            UiAction::NavigateBack => {
                self.sound.play(UiSound::Back);
                if self.verify_modal.is_some() {
                    self.verify_modal = None;
                } else if self.notice.is_some() {
                    self.notice = None;
                } else if self.deck_mode.steam_menu_open {
                    self.deck_mode.steam_menu_open = false;
                } else if self.deck_mode.quick_access_open {
                    self.deck_mode.quick_access_open = false;
                } else if let Some(prev) = self.deck_history.pop() {
                    if prev != DeckPage::WebView {
                        self.webview.close();
                    }
                    self.deck_mode.page = prev;
                    self.deck_mode.nav_generation = self.deck_mode.nav_generation.wrapping_add(1);
                } else {
                    self.webview.close();
                    if self.deck_mode.page != DeckPage::Library {
                        self.deck_mode.nav_generation =
                            self.deck_mode.nav_generation.wrapping_add(1);
                    }
                    self.deck_mode.page = DeckPage::Library;
                }
                self.deck_mode.can_go_back = !self.deck_history.is_empty();
            }
            UiAction::ExecuteMenuAction(menu_action) => {
                self.menus.close();
                match menu_action {
                    MenuAction::OpenSettings => {
                        self.sound.play(UiSound::DrawerOpen);
                        self.show_settings = true;
                        self.deck_mode.quick_access_open = false;
                        self.deck_mode.steam_menu_open = false;
                        if self.deck_mode.page != DeckPage::Settings {
                            let prev = self.deck_mode.page;
                            self.deck_history.push(prev);
                            self.deck_mode.page = DeckPage::Settings;
                        }
                        self.deck_mode.can_go_back = !self.deck_history.is_empty();
                    }
                    MenuAction::SwitchToDeckMode => {
                        self.sound.play(UiSound::Confirm);
                        self.toggle_mode();
                    }
                    MenuAction::OpenLogin => {
                        self.sound.play(UiSound::DrawerOpen);
                        self.show_login = true;
                    }
                    MenuAction::ExitApp => cx.quit(),
                    MenuAction::OpenLibrary => {
                        self.sound.play(UiSound::Nav);
                        self.nav = NavTab::Library;
                        self.show_settings = false;
                        self.webview.close();
                    }
                    MenuAction::OpenFriends => {
                        self.sound.play(UiSound::Nav);
                        self.deck_mode.steam_menu_open = false;
                        if self.has_controller() {
                            self.push_deck_page(DeckPage::Friends);
                        } else {
                            self.open_friends_window(cx);
                        }
                    }
                    MenuAction::OpenDownloads => {
                        self.sound.play(UiSound::Nav);
                        self.deck_mode.steam_menu_open = false;
                        self.push_deck_page(DeckPage::Downloads);
                    }
                    MenuAction::OpenStore => {
                        self.sound.play(UiSound::Nav);
                        self.deck_mode.steam_menu_open = false;
                        if self.has_controller() {
                            self.webview.open_for_nav(NavTab::Store);
                            self.push_deck_page(DeckPage::WebView);
                        } else {
                            self.open_web_window(
                                "Steam Store".to_string(),
                                "https://store.steampowered.com".to_string(),
                                cx,
                            );
                        }
                    }
                    MenuAction::OpenCommunity => {
                        self.sound.play(UiSound::Nav);
                        self.deck_mode.steam_menu_open = false;
                        if self.has_controller() {
                            self.webview.open_for_nav(NavTab::Community);
                            self.push_deck_page(DeckPage::WebView);
                        } else {
                            self.open_web_window(
                                "Steam Community".to_string(),
                                "https://steamcommunity.com".to_string(),
                                cx,
                            );
                        }
                    }
                    MenuAction::OpenProfile => {
                        self.sound.play(UiSound::Nav);
                        self.deck_mode.steam_menu_open = false;
                        if self.has_controller() {
                            self.webview.open_for_nav(NavTab::Profile);
                            self.push_deck_page(DeckPage::WebView);
                        } else {
                            self.open_web_window(
                                "Steam Profile".to_string(),
                                "https://steamcommunity.com/my".to_string(),
                                cx,
                            );
                        }
                    }
                    MenuAction::SetUserStatus(status) => {
                        self.sound.play(UiSound::Confirm);
                        self.user_status = status.clone();
                        self.status_toast = Some(format!("Status: {status}"));
                    }
                    MenuAction::LaunchGame(app_id) => {
                        self.handle_action(UiAction::LaunchGame(app_id), window, cx);
                    }
                    MenuAction::AddToFavorites(app_id) => {
                        self.sound.play(UiSound::Confirm);
                        if let Some(g) = self.library.games.iter_mut().find(|g| g.app_id == app_id)
                        {
                            g.favorite = true;
                        }
                    }
                    MenuAction::RemoveFromFavorites(app_id) => {
                        self.sound.play(UiSound::Nav);
                        if let Some(g) = self.library.games.iter_mut().find(|g| g.app_id == app_id)
                        {
                            g.favorite = false;
                        }
                    }
                    MenuAction::BrowseLocalFiles(app_id) => {
                        self.sound.play(UiSound::Confirm);
                        if let Some(drive) = self.settings.drives.first() {
                            let game_name = self
                                .library
                                .games
                                .iter()
                                .find(|g| g.app_id == app_id)
                                .map(|g| g.name.clone())
                                .unwrap_or_else(|| app_id.to_string());
                            let candidate = std::path::PathBuf::from(&drive.label)
                                .join("steamapps/common")
                                .join(&game_name);
                            let target = if candidate.is_dir() {
                                candidate
                            } else {
                                std::path::PathBuf::from(&drive.label)
                            };
                            let _ = std::process::Command::new("xdg-open").arg(&target).spawn();
                            self.status_toast = Some(format!("Opened {}", target.display()));
                        }
                    }
                    MenuAction::VerifyGameFiles(app_id) => {
                        self.handle_action(UiAction::VerifyGameFiles(app_id), window, cx);
                    }
                    MenuAction::UninstallGame(app_id) => {
                        self.sound.play(UiSound::Notice);
                        let game_name = self
                            .library
                            .games
                            .iter()
                            .find(|g| g.app_id == app_id)
                            .map(|g| g.name.clone())
                            .unwrap_or_else(|| format!("App {app_id}"));
                        self.confirm_uninstall = Some((app_id, game_name));
                    }
                    MenuAction::OpenScreenshots => {
                        self.sound.play(UiSound::Confirm);
                        let shots = self
                            .steam_root
                            .as_deref()
                            .map(steam_launch::screenshots::scan_screenshots)
                            .unwrap_or_default();
                        let summary = if shots.is_empty() {
                            "No local Steam screenshots found in userdata/*/760/remote/."
                                .to_string()
                        } else {
                            let latest = &shots[0].file_path;
                            format!(
                                "Found {} local screenshots. Latest: {}",
                                shots.len(),
                                latest.display()
                            )
                        };
                        self.notice = Some(("Screenshots".to_string(), summary));
                    }
                    MenuAction::AttachImage => {
                        self.sound.play(UiSound::Confirm);
                        if let Some(friend) = self.roster.friends.get(self.friends.selected_idx) {
                            self.chat.send_message(
                                friend.steam_id,
                                &self.roster.my_persona_name,
                                "Shared an image",
                                Some(ChatAttachment::Image {
                                    path: std::path::PathBuf::from("screenshot.png"),
                                    spoiler: false,
                                }),
                            );
                            self.friends.messages.push((
                                self.roster.my_persona_name.clone(),
                                "Shared an image".to_string(),
                            ));
                        }
                    }
                    other => {
                        self.sound.play(UiSound::Notice);
                        self.notice = Some((
                            format!("{other:?}"),
                            "This menu action is currently a UI stub and requires live Steam backend integration.".to_string(),
                        ));
                    }
                }
            }
            UiAction::QuitApp => {
                cx.quit();
            }
            UiAction::SelectGame(app_id) => {
                self.sound.play(UiSound::Nav);
                self.library.selected_app_id = app_id;
                self.deck_mode.selected_app_id = app_id;
                self.game_detail.show_review_modal = false;
                self.game_detail.show_achievements_modal = false;
                if let Some(id) = app_id {
                    self.fetch_achievements_for_app(id, cx);
                }
            }
            UiAction::SetLibraryFilter(filter) => {
                self.sound.play(UiSound::Nav);
                self.library.filter = filter;
            }
            UiAction::ToggleFavorite(app_id) => {
                self.sound.play(UiSound::Confirm);
                if let Some(g) = self.library.games.iter_mut().find(|g| g.app_id == app_id) {
                    g.favorite = !g.favorite;
                }
            }
            UiAction::OpenGameWebUrl(app_id, route) => {
                self.sound.play(UiSound::Confirm);
                let url = route.url_for_app(app_id);
                self.nav = match route {
                    GameWebRoute::StorePage => NavTab::Store,
                    GameWebRoute::CommunityHub
                    | GameWebRoute::Discussions
                    | GameWebRoute::Guides
                    | GameWebRoute::Support => NavTab::Community,
                };
                if std::env::var("VAPOURUST_TEST_MODE").as_deref() != Ok("1") {
                    if self.has_controller() {
                        self.webview.open_url(&url);
                        self.push_deck_page(DeckPage::WebView);
                    } else {
                        self.open_web_window(route.label().to_string(), url, cx);
                    }
                } else {
                    self.status_toast = Some(format!("Opened {} (test mode).", route.label()));
                }
            }
            UiAction::ToggleReviewModal(open) => {
                self.sound.play(if open {
                    UiSound::DrawerOpen
                } else {
                    UiSound::Back
                });
                self.game_detail.show_review_modal = open;
                if open {
                    self.game_detail.show_achievements_modal = false;
                }
            }
            UiAction::ToggleAchievementsModal(open) => {
                self.sound.play(if open {
                    UiSound::DrawerOpen
                } else {
                    UiSound::Back
                });
                self.game_detail.show_achievements_modal = open;
                if open {
                    if let Some(id) = self
                        .deck_mode
                        .selected_app_id
                        .or(self.library.selected_app_id)
                    {
                        self.fetch_achievements_for_app(id, cx);
                    }
                }
                if open {
                    self.game_detail.show_review_modal = false;
                }
            }
            UiAction::ToggleAchGlobalStats => {
                self.sound.play(UiSound::Confirm);
                self.game_detail.show_global_stats = !self.game_detail.show_global_stats;
            }
            UiAction::ToggleAchPin => {
                self.sound.play(UiSound::Confirm);
                self.game_detail.pin_achievements = !self.game_detail.pin_achievements;
            }
            UiAction::CycleAchFilter => {
                self.sound.play(UiSound::Nav);
                self.game_detail.ach_filter = (self.game_detail.ach_filter + 1) % 3;
            }
            UiAction::CycleAchSort => {
                self.sound.play(UiSound::Nav);
                self.game_detail.ach_sort = (self.game_detail.ach_sort + 1) % 2;
            }
            UiAction::LaunchGame(app_id) => {
                self.sound.play(UiSound::Confirm);
                if self.process_manager.is_running(app_id) {
                    self.handle_action(UiAction::StopGame(app_id), window, cx);
                } else {
                    match self.cloud_store.check_sync(app_id) {
                        steam_launch::cloud::CloudSyncOutcome::Conflict(conflict) => {
                            let game_name = self
                                .library
                                .games
                                .iter()
                                .find(|g| g.app_id == app_id)
                                .map(|g| g.name.clone())
                                .unwrap_or_else(|| format!("App {app_id}"));
                            self.cloud_conflict =
                                Some(vapourust_ui::views::storage_bind::CloudConflictModalState {
                                    app_id,
                                    game_name,
                                    local_timestamp: conflict.local_timestamp,
                                    cloud_timestamp: conflict.cloud_timestamp,
                                    diverging_files: conflict.diverging_files,
                                });
                        }
                        _ => {
                            let game_name = self
                                .library
                                .games
                                .iter()
                                .find(|g| g.app_id == app_id)
                                .map(|g| g.name.clone())
                                .unwrap_or_else(|| format!("App {app_id}"));
                            if std::env::var("VAPOURUST_TEST_MODE").as_deref() == Ok("1") {
                                self.status_toast =
                                    Some(format!("Launch spec ready for {game_name} (test mode)."));
                            } else {
                                let mut spec = resolve_game_launch_spec(
                                    app_id,
                                    self.local_index.as_ref(),
                                    self.steam_root.as_deref(),
                                );
                                let overlay_env = steam_launch::overlay::build_overlay_env(
                                    &steam_launch::overlay::OverlayConfig {
                                        enabled: self.settings.toggle_value("ingame_overlay", true),
                                        fps_corner:
                                            steam_launch::overlay::OverlayCorner::from_index(
                                                self.settings.fps_corner,
                                            ),
                                        steam_root: self.steam_root.clone(),
                                    },
                                );
                                spec.env.extend(overlay_env);
                                match self.process_manager.launch(&spec) {
                                    Ok(()) => {
                                        self.status_toast = Some(format!("Running {game_name}..."));
                                    }
                                    Err(err) => {
                                        self.notice = Some((
                                            format!("Failed to launch {game_name}"),
                                            err.to_string(),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            UiAction::StopGame(app_id) => {
                self.sound.play(UiSound::Nav);
                if let Ok(elapsed) = self.process_manager.stop(app_id) {
                    self.status_toast = Some(format!(
                        "Stopped app {app_id} ({:.1}s).",
                        elapsed.as_secs_f32()
                    ));
                }
            }
            UiAction::VerifyGameFiles(app_id) => {
                self.sound.play(UiSound::Confirm);
                let game_name = self
                    .library
                    .games
                    .iter()
                    .find(|g| g.app_id == app_id)
                    .map(|g| g.name.clone())
                    .unwrap_or_else(|| format!("App {app_id}"));
                let drive_path = self
                    .local_index
                    .as_ref()
                    .and_then(|idx| idx.games.iter().find(|g| g.app_id == app_id))
                    .map(|g| g.library_folder.clone())
                    .or_else(|| {
                        self.settings
                            .drives
                            .first()
                            .map(|d| std::path::PathBuf::from(&d.label))
                    });
                let Some(path) = drive_path else {
                    self.verify_modal = Some(VerifyModalState {
                        app_id,
                        game_name,
                        progress_pct: 100.0,
                        current_step: "Verification failed".to_string(),
                        files_checked: 0,
                        total_files: 0,
                        finished: true,
                        summary: Some(
                            "No Steam library folder configured for this game.".to_string(),
                        ),
                        has_error: true,
                    });
                    return;
                };

                self.verify_modal = Some(VerifyModalState {
                    app_id,
                    game_name: game_name.clone(),
                    progress_pct: 15.0,
                    current_step: "Reading app manifest...".to_string(),
                    files_checked: 0,
                    total_files: 0,
                    finished: false,
                    summary: None,
                    has_error: false,
                });

                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let report = steam_local::storage::verify_game_integrity(app_id, &path);
                    let _ = tx.send(report);
                });

                cx.spawn(async move |this, cx| {
                    let mut pct = 25.0_f32;
                    for step in 0..80 {
                        cx.background_executor()
                            .timer(Duration::from_millis(80))
                            .await;
                        if let Ok(report) = rx.try_recv() {
                            let size_gb = report.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                            let (summary, has_error) = if !report.manifest_ok {
                                (
                                    format!("Missing or unreadable app manifest for {game_name}."),
                                    true,
                                )
                            } else if !report.install_dir_ok {
                                (
                                    format!(
                                        "Install folder for {game_name} was not found on disk."
                                    ),
                                    true,
                                )
                            } else if report.files_checked == 0 {
                                (
                                    format!(
                                        "No local files found in {game_name} install directory."
                                    ),
                                    true,
                                )
                            } else {
                                (
                                    format!(
                                        "All {} files successfully verified ({size_gb:.2} GB).",
                                        report.files_checked
                                    ),
                                    false,
                                )
                            };
                            let _ = this.update(cx, |shell, cx| {
                                if let Some(vm) = shell.verify_modal.as_mut() {
                                    if vm.app_id == app_id {
                                        vm.progress_pct = 100.0;
                                        vm.files_checked = report.files_checked;
                                        vm.total_files = report.files_checked;
                                        vm.current_step = if has_error {
                                            "Verification completed with issues".to_string()
                                        } else {
                                            "Verification complete".to_string()
                                        };
                                        vm.finished = true;
                                        vm.summary = Some(summary);
                                        vm.has_error = has_error;
                                    }
                                }
                                cx.notify();
                            });
                            break;
                        } else {
                            pct = (pct + 6.0).min(92.0);
                            let label = match step % 3 {
                                0 => "Scanning install directory...",
                                1 => "Validating local game files...",
                                _ => "Checking file sizes and manifests...",
                            };
                            let _ = this.update(cx, |shell, cx| {
                                if let Some(vm) = shell.verify_modal.as_mut() {
                                    if vm.app_id == app_id && !vm.finished {
                                        vm.progress_pct = pct;
                                        vm.current_step = label.to_string();
                                    }
                                }
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
            }
            UiAction::DismissVerifyModal => {
                self.sound.play(UiSound::Back);
                self.verify_modal = None;
            }
            UiAction::OpenExternalWeb(url) => {
                self.sound.play(UiSound::Confirm);
                if std::env::var("VAPOURUST_TEST_MODE").as_deref() != Ok("1") {
                    self.open_web_window("Steam Web".to_string(), url, cx);
                }
            }
            UiAction::LoginUseLocalSteamAccount => {
                self.sound.play(UiSound::Confirm);
                let account = self
                    .login
                    .detected_steam_account
                    .clone()
                    .unwrap_or_else(|| "dasher".to_string());
                self.user_status = "Online".to_string();
                self.show_login = false;
                self.login.status_text = format!("Signed in as {account}");
                persist_session_marker(&self.paths.config_dir, &account);
                self.status_toast = Some(format!("Signed in with local Steam session ({account})"));
            }
            UiAction::LoginToggleRememberMe
            | UiAction::LoginToggleHelp
            | UiAction::LoginBackToSignIn
            | UiAction::LoginConfirmLibrary
            | UiAction::LoginFocusField(_)
            | UiAction::LoginSetCursor { .. }
            | UiAction::LoginSelectAll(_)
            | UiAction::LoginAddLibraryFolder => {}
            UiAction::LoginSignOut => {
                self.sound.play(UiSound::Nav);
                if let Some(session) = self.active_session.take() {
                    if let Ok(store) = steam_net::session::default_session_store() {
                        let _ = store.revoke(&session.account_name);
                    }
                }
                let _ = std::fs::remove_file(self.paths.config_dir.join("session.toml"));
                self.user_status = "Offline".to_string();
                self.show_login = true;
                self.status_toast = Some("Signed out".to_string());
            }
            UiAction::ResolveCloudConflict { app_id, use_cloud } => {
                self.sound.play(UiSound::Confirm);
                let res = if use_cloud {
                    steam_launch::cloud::CloudResolution::UseCloud
                } else {
                    steam_launch::cloud::CloudResolution::UseLocal
                };
                self.cloud_store.resolve_conflict(app_id, res);
                self.cloud_conflict = None;
                self.status_toast =
                    Some(format!("Resolved Steam Cloud conflict for app {app_id}."));
            }
            UiAction::SetDeckPage(page) => {
                self.sound.play(UiSound::Nav);
                self.deck_mode.steam_menu_open = false;
                self.deck_mode.quick_access_open = false;
                if page == DeckPage::Friends && !self.has_controller() {
                    self.open_friends_window(cx);
                } else {
                    if let DeckPage::GameDetail(app_id) = page {
                        self.deck_mode.selected_app_id = Some(app_id);
                        self.library.selected_app_id = Some(app_id);
                        self.fetch_achievements_for_app(app_id, cx);
                    }
                    self.push_deck_page(page);
                }
            }
            UiAction::SetDeckTab(tab) => {
                self.sound.play(UiSound::Nav);
                self.deck_mode.active_tab = tab;
                self.push_deck_page(DeckPage::Library);
            }
            UiAction::ToggleLibraryLayout => {
                self.sound.play(UiSound::Confirm);
                self.deck_mode.vertical_library = !self.deck_mode.vertical_library;
                if self.deck_mode.selected_app_id.is_none() {
                    self.deck_mode.selected_app_id = self.library.games.first().map(|g| g.app_id);
                }
            }
            UiAction::CycleDeckTab(delta) => {
                self.sound.play(UiSound::Nav);
                let all = DeckTab::ALL;
                let cur = all
                    .iter()
                    .position(|t| *t == self.deck_mode.active_tab)
                    .unwrap_or(0);
                let next = if delta < 0 {
                    (cur + all.len() - 1) % all.len()
                } else {
                    (cur + 1) % all.len()
                };
                self.deck_mode.active_tab = all[next];
                self.push_deck_page(DeckPage::Library);
            }
            UiAction::CycleDeckFilter => {
                self.sound.play(UiSound::Nav);
                let all = DeckTab::ALL;
                let cur = all
                    .iter()
                    .position(|t| *t == self.deck_mode.active_tab)
                    .unwrap_or(0);
                self.deck_mode.active_tab = all[(cur + 1) % all.len()];
                self.push_deck_page(DeckPage::Library);
            }
            UiAction::CycleDeckSort => {
                self.sound.play(UiSound::Nav);
                self.deck_sort_alpha = !self.deck_sort_alpha;
                if self.deck_sort_alpha {
                    self.library
                        .games
                        .sort_by_key(|g| (is_utility_tool(&g.name), g.name.to_lowercase()));
                    self.status_toast = Some("Sorted: A-Z".to_string());
                } else {
                    self.library
                        .games
                        .sort_by_key(|a| std::cmp::Reverse(a.app_id));
                    self.status_toast = Some("Sorted: App ID".to_string());
                }
            }
            UiAction::ToggleSteamMenu => {
                self.deck_mode.steam_menu_open = !self.deck_mode.steam_menu_open;
                self.sound.play(if self.deck_mode.steam_menu_open {
                    UiSound::DrawerOpen
                } else {
                    UiSound::DrawerClose
                });
                if self.deck_mode.steam_menu_open {
                    self.deck_mode.quick_access_open = false;
                }
            }
            UiAction::CloseSteamMenu => {
                self.sound.play(UiSound::DrawerClose);
                self.deck_mode.steam_menu_open = false;
            }
            UiAction::ToggleQuickAccess => {
                self.deck_mode.quick_access_open = !self.deck_mode.quick_access_open;
                self.sound.play(if self.deck_mode.quick_access_open {
                    UiSound::DrawerOpen
                } else {
                    UiSound::DrawerClose
                });
                if self.deck_mode.quick_access_open {
                    self.deck_mode.steam_menu_open = false;
                }
            }
            UiAction::CloseQuickAccess => {
                self.sound.play(UiSound::DrawerClose);
                self.deck_mode.quick_access_open = false;
            }
            UiAction::SetQuickAccessTab(tab) => {
                self.sound.play(UiSound::Nav);
                self.deck_mode.quick_access_tab = tab;
            }
            UiAction::FocusDeckIndex(idx) => {
                self.sound.play(UiSound::Nav);
                self.deck_mode.focus.focused_index = idx;
            }
            UiAction::SetDeckHomeFeed(feed) => {
                self.sound.play(UiSound::Nav);
                self.deck_mode.home_feed = feed;
            }
            UiAction::SetSettingsSection(section) => {
                self.sound.play(UiSound::Nav);
                self.settings.active_section = section;
            }
            UiAction::SetTheme(id) => {
                self.sound.play(UiSound::Confirm);
                self.set_theme(id);
            }
            UiAction::ToggleAppendNicknames => {
                self.sound.play(UiSound::Confirm);
                self.settings.append_nicknames = !self.settings.append_nicknames;
            }
            UiAction::SetChatFontSize(idx) => {
                self.sound.play(UiSound::Nav);
                self.settings.chat_font_size_idx = idx;
            }
            UiAction::SetUiScale(val) => {
                self.sound.play(UiSound::Nav);
                self.settings.ui_scale_0_to_1 = val.clamp(0.0, 1.0);
                let scale = 0.8 + self.settings.ui_scale_0_to_1 * 0.4;
                window.set_rem_size(px(16.0 * scale));
            }
            UiAction::ToggleHighContrast => {
                self.sound.play(UiSound::Confirm);
                self.settings.high_contrast = !self.settings.high_contrast;
            }
            UiAction::ToggleReduceMotion => {
                self.sound.play(UiSound::Confirm);
                self.settings.reduce_motion = !self.settings.reduce_motion;
            }
            UiAction::ToggleUiSounds => {
                self.settings.ui_sounds_enabled = !self.settings.ui_sounds_enabled;
                self.sound.enabled = self.settings.ui_sounds_enabled;
                if self.sound.enabled {
                    self.sound.play(UiSound::Confirm);
                }
            }
            UiAction::ToggleControllerGlyphsPreview => {
                self.sound.play(UiSound::Confirm);
                self.settings.preview_controller_glyphs = !self.settings.preview_controller_glyphs;
            }
            UiAction::SetFpsCorner(idx) => {
                self.sound.play(UiSound::Nav);
                self.settings.fps_corner = idx;
            }
            UiAction::SelectDrive(idx) => {
                self.sound.play(UiSound::Nav);
                self.settings.selected_drive = idx;
            }
            UiAction::AddStorageDrive => {
                self.sound.play(UiSound::Confirm);
                let steam_root = self.steam_root.clone();
                cx.spawn(async move |this, cx| {
                    let picked = cx
                        .background_executor()
                        .spawn(async move { pick_directory_dialog() })
                        .await;
                    if let Some(folder) = picked {
                        if let Some(root) = &steam_root {
                            let vdf_path = root.join("steamapps/libraryfolders.vdf");
                            let _ =
                                steam_local::storage::add_library_drive(&vdf_path, &folder, None);
                        }
                        let bd = steam_local::storage::compute_storage_breakdown(&folder);
                        let used_gb = bd.used_bytes() as f64 / (1024.0 * 1024.0 * 1024.0);
                        let app_count =
                            steam_local::storage::repair_library_folder(&folder).unwrap_or(0);
                        let _ = this.update(cx, |shell, cx| {
                            shell
                                .settings
                                .drives
                                .push(vapourust_ui::views::settings::DriveInfo {
                                    label: folder.to_string_lossy().to_string(),
                                    used_label: format!("{used_gb:.1} GB used"),
                                    used_ratio: 0.25,
                                    app_count,
                                });
                            shell.settings.selected_drive =
                                shell.settings.drives.len().saturating_sub(1);
                            shell.status_toast =
                                Some(format!("Added Steam library {}", folder.display()));
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            UiAction::RepairStorageDrive(idx) => {
                self.sound.play(UiSound::Confirm);
                if let Some(drive) = self.settings.drives.get_mut(idx) {
                    let path = std::path::PathBuf::from(&drive.label);
                    match steam_local::storage::repair_library_folder(&path) {
                        Ok(count) => {
                            drive.app_count = count;
                            self.notice = Some((
                                "Library Folder Repaired".to_string(),
                                format!(
                                    "Verified steamapps structure at {} ({count} valid app manifests).",
                                    drive.label
                                ),
                            ));
                        }
                        Err(e) => {
                            self.notice = Some((
                                "Repair Failed".to_string(),
                                format!("Could not repair {}: {e}", drive.label),
                            ));
                        }
                    }
                }
            }
            UiAction::ConfirmUninstallGame(app_id) => {
                self.sound.play(UiSound::Confirm);
                self.confirm_uninstall = None;
                let drive_path = self
                    .local_index
                    .as_ref()
                    .and_then(|idx| idx.games.iter().find(|g| g.app_id == app_id))
                    .map(|g| g.library_folder.clone())
                    .or_else(|| {
                        self.settings
                            .drives
                            .first()
                            .map(|d| std::path::PathBuf::from(&d.label))
                    });
                if let Some(path) = drive_path {
                    match steam_local::storage::uninstall_game(app_id, &path) {
                        Ok(freed) => {
                            if let Some(g) =
                                self.library.games.iter_mut().find(|g| g.app_id == app_id)
                            {
                                g.installed = false;
                                g.size_label = "Not installed".to_string();
                            }
                            if let Some(idx) = self.local_index.as_mut() {
                                idx.games.retain(|g| g.app_id != app_id);
                            }
                            let freed_gb = freed as f64 / (1024.0 * 1024.0 * 1024.0);
                            self.status_toast = Some(format!(
                                "Uninstalled app {app_id} ({freed_gb:.2} GB freed)."
                            ));
                        }
                        Err(e) => {
                            self.notice = Some(("Uninstall Failed".to_string(), e));
                        }
                    }
                }
            }
            UiAction::CancelUninstallGame => {
                self.sound.play(UiSound::Back);
                self.confirm_uninstall = None;
            }
            UiAction::ToggleSettingFlag { key, default } => {
                self.sound.play(UiSound::Confirm);
                let next = !self.settings.toggle_value(&key, default);
                self.settings.toggles.insert(key, next);
            }
            UiAction::RunSettingAction { key, title } => {
                self.sound.play(UiSound::Confirm);
                match key.as_str() {
                    "add_funds" => self.open_web_window(
                        "Add Funds".to_string(),
                        "https://store.steampowered.com/steamaccount/addfunds".to_string(),
                        cx,
                    ),
                    "privacy_settings" => self.open_web_window(
                        "Privacy Settings".to_string(),
                        "https://steamcommunity.com/my/edit/settings".to_string(),
                        cx,
                    ),
                    "account_details" => self.open_web_window(
                        "Account Details".to_string(),
                        "https://store.steampowered.com/account/".to_string(),
                        cx,
                    ),
                    "backup_guard" | "deauthorize_devices" => self.open_web_window(
                        title,
                        "https://store.steampowered.com/twofactor/manage".to_string(),
                        cx,
                    ),
                    "activate_product" => self.open_web_window(
                        "Activate a Product".to_string(),
                        "https://store.steampowered.com/account/registerkey".to_string(),
                        cx,
                    ),
                    "controller_calibration" => {
                        let pads = steam_launch::controller::scan_linux_gamepads();
                        let msg = if pads.is_empty() {
                            "No connected gamepads detected under /sys/class/input/js*.".to_string()
                        } else {
                            let names: Vec<String> = pads
                                .iter()
                                .map(|p| format!("{} ({})", p.name, p.device_path.display()))
                                .collect();
                            format!("Detected gamepads:\n{}", names.join("\n"))
                        };
                        self.notice = Some(("Controller Devices".to_string(), msg));
                    }
                    "clear_download_cache" => {
                        for sub in ["artwork", "events", "achievements"] {
                            let _ = std::fs::remove_dir_all(self.paths.cache_dir.join(sub));
                        }
                        self.achievements_cache.clear();
                        self.status_toast =
                            Some("Cleared local artwork and download cache.".to_string());
                    }
                    "delete_web_data" => {
                        if let Some(home) = std::env::var_os("HOME") {
                            let web_cache = std::path::PathBuf::from(home)
                                .join(".local/share/vapourust/web_profile/WebKitCache");
                            let _ = std::fs::remove_dir_all(web_cache);
                        }
                        self.status_toast = Some("Deleted web browser cache.".to_string());
                    }
                    _ => {
                        self.status_toast = Some(format!("Updated {title}."));
                    }
                }
            }
            UiAction::SelectFriend(idx) => {
                self.sound.play(UiSound::Nav);
                self.friends.selected_idx = idx;
            }
            UiAction::SendQuickMessage(msg) => {
                self.sound.play(UiSound::Confirm);
                if let Some(friend) = self.roster.friends.get(self.friends.selected_idx) {
                    self.chat.send_message(
                        friend.steam_id,
                        &self.roster.my_persona_name,
                        &msg,
                        None,
                    );
                }
                self.friends
                    .messages
                    .push((self.roster.my_persona_name.clone(), msg));
            }
            UiAction::SetLoginMode(mode) => {
                self.sound.play(UiSound::Nav);
                self.login.mode = mode;
                if mode == LoginMode::QrCode && self.login.qr_modules.is_none() {
                    self.login.qr_modules = Some(demo_qr_matrix());
                    self.login.status_text = "Demo QR ready (offline mode).".to_string();
                }
            }
            UiAction::TriggerDemoQr => {
                self.sound.play(UiSound::Confirm);
                self.login.qr_modules = steam_net::auth_qr::QrMatrix::from_url(
                    "https://steamcommunity.com/login/home/",
                )
                .ok()
                .map(|m| (m.width, m.modules))
                .or_else(|| Some(demo_qr_matrix()));
                self.login.status_text =
                    "Scan with Steam Mobile App or sign in via Chromium.".to_string();
            }
            UiAction::SubmitDemoLogin => {
                self.sound.play(UiSound::Confirm);
                let account = if self.login.username.trim().is_empty() {
                    self.login
                        .detected_steam_account
                        .clone()
                        .unwrap_or_else(|| "dasher".to_string())
                } else {
                    self.login.username.trim().to_string()
                };
                self.user_status = "Online".to_string();
                self.show_login = false;
                self.login.status_text = format!("Signed in as {account}");
                persist_session_marker(&self.paths.config_dir, &account);
                self.status_toast = Some(format!("Signed in as {account}"));
            }
            UiAction::LoginRemoveLibraryFolder(_) | UiAction::LoginDismissLibraryPopup => {}
        }
        cx.notify();
    }
}

fn demo_qr_matrix() -> (usize, Vec<bool>) {
    let size = 15usize;
    let mut modules = vec![false; size * size];
    for r in 0..size {
        for c in 0..size {
            let border = r == 0 || r == size - 1 || c == 0 || c == size - 1;
            let checker = (r + c) % 3 == 0;
            modules[r * size + c] = border || checker;
        }
    }
    (size, modules)
}

fn theme_from_id(id: &ThemeId) -> Theme {
    match id {
        ThemeId::CosmicDark => Theme::cosmic_dark(),
        ThemeId::Qt6Breeze => Theme::qt6_breeze(),
        ThemeId::SteamClassic => Theme::steam_classic(),
        ThemeId::Custom(_) => Theme::cosmic_dark(),
    }
}

fn is_utility_tool(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("proton")
        || lower.contains("steam linux runtime")
        || lower.contains("steamworks common redistributables")
}

fn load_local_library_or_demo(
    install: Option<&steam_local::discovery::SteamInstall>,
    steam_root: Option<&std::path::Path>,
) -> LibraryState {
    if let Some(install) = install {
        let index = LocalLibraryIndex::scan(install);
        if !index.games.is_empty() {
            let mut games: Vec<GameItem> = index
                .games
                .into_iter()
                .filter(|g| !is_steam_tool(g.app_id, &g.name))
                .map(|g| GameItem {
                    app_id: g.app_id,
                    name: g.name,
                    installed: true,
                    favorite: false,
                    size_label: format!("{:.1} GB", g.size_on_disk as f64 / 1_073_741_824.0),
                    playtime_hours: 0.0,
                    last_played: "Local".to_string(),
                    collection: "Installed".to_string(),
                    artwork: resolve_game_artwork(steam_root, g.app_id),
                })
                .collect();
            games.sort_by_key(|g| (is_utility_tool(&g.name), g.name.to_lowercase()));
            return LibraryState {
                games,
                search_query: String::new(),
                filter: vapourust_ui::views::library::LibraryFilter::All,
                selected_app_id: None,
            };
        }
    }
    let mut demo = LibraryState::sanitized_demo();
    for game in &mut demo.games {
        game.artwork = resolve_game_artwork(steam_root, game.app_id);
    }
    demo
}

impl Render for VapourustShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().clone();
        let on_action: OnAction = Rc::new(move |action, window, app| {
            entity.update(app, |this, cx| {
                this.handle_action(action, window, cx);
            });
        });

        let colors = self.effective_colors();
        let c = &colors;
        let show_glyphs = self.has_controller();
        let web_view = if self.deck_mode.page == DeckPage::WebView {
            Some(
                webview_router::render_webview_panel(&self.webview, self.nav, c, &on_action)
                    .into_any_element(),
            )
        } else {
            None
        };

        let mut deck_root =
            div()
                .relative()
                .size_full()
                .font_family("Noto Sans")
                .flex()
                .flex_col()
                .bg(rgb(c.bg_window))
                .text_color(rgb(c.text_primary))
                .child(render_window_titlebar("vapourust", true, c))
                .child(div().relative().flex_1().w_full().overflow_hidden().child(
                    render_deck_mode(
                        &self.deck_mode,
                        &self.library.games,
                        &self.game_detail,
                        &self.settings,
                        &self.friends,
                        web_view,
                        show_glyphs,
                        c,
                        &on_action,
                    ),
                ));

        if let Some(menu_overlay) = render_menu_overlay(&self.menus, c, &on_action) {
            deck_root = deck_root.child(menu_overlay);
        }

        if self.show_login {
            let on_close = on_action.clone();
            deck_root = deck_root.child(
                div()
                    .id("deck-login-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(gpui::rgba(0x00000099))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(move |_, w, cx| {
                        on_close(UiAction::SetNav(NavTab::Library), w, cx);
                    })
                    .child(
                        div()
                            .id("deck-login-card-wrap")
                            .on_click(|_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(render_login_view(&self.login, c, &on_action)),
                    ),
            );
        }
        if let Some((title, reason)) = &self.notice {
            deck_root = deck_root.child(render_notice_modal(title, reason, c, &on_action));
        }
        if let Some(vm) = &self.verify_modal {
            deck_root = deck_root.child(render_verify_modal(vm, c, &on_action));
        }
        if let Some(conflict) = &self.cloud_conflict {
            deck_root = deck_root.child(
                vapourust_ui::views::storage_bind::render_cloud_conflict_modal(
                    conflict, *c, &on_action,
                ),
            );
        }
        if self.confirm_sign_out {
            deck_root = deck_root.child(render_confirm_modal(
                "Sign Out",
                "Are you sure you want to sign out and return to the login screen?",
                "Sign Out",
                UiAction::ConfirmSignOut,
                UiAction::CancelSignOut,
                c,
                &on_action,
            ));
        }
        if let Some((app_id, game_name)) = &self.confirm_uninstall {
            deck_root = deck_root.child(render_confirm_modal(
                "Uninstall Game",
                &format!("Remove {game_name} and all local game files from disk?"),
                "Uninstall",
                UiAction::ConfirmUninstallGame(*app_id),
                UiAction::CancelUninstallGame,
                c,
                &on_action,
            ));
        }

        deck_root
    }
}

impl VapourustShell {
    /// Archived Desktop Mode renderer kept for future opt-in restoration.
    #[allow(dead_code)]
    fn render_archived_desktop(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let entity = cx.entity().clone();
        let on_action: OnAction = Rc::new(move |action, window, app| {
            entity.update(app, |this, cx| {
                this.handle_action(action, window, cx);
            });
        });

        let c = &self.theme.colors;

        let menu_btn = |id: &'static str, label: &'static str, menu: MenuId| {
            let act = on_action.clone();
            div()
                .id(id)
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(c.bg_surface)))
                .on_click(move |_, w, app| act(UiAction::OpenMenu(menu, None), w, app))
                .child(label)
        };

        let top_menu_bar = div()
            .h(px(28.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .px(px(12.0))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.0))
            .text_color(rgb(c.text_secondary))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(menu_btn("menu-steam", "Steam", MenuId::Steam))
                    .child(menu_btn("menu-view", "View", MenuId::View))
                    .child(menu_btn("menu-friends", "Friends", MenuId::Friends))
                    .child(menu_btn("menu-games", "Games", MenuId::Games))
                    .child(menu_btn("menu-help", "Help", MenuId::Help)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-deck-mode")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_elevated))
                            .text_color(rgb(c.text_primary))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(c.bg_surface_alt)))
                            .on_click(move |_, w, app| act(UiAction::ToggleMode, w, app))
                            .child(icon_svg(IconId::Gamepad, 13.0, c.text_primary))
                            .child("Deck Mode")
                    })
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-settings")
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_elevated))
                            .text_color(rgb(c.text_primary))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(c.bg_surface_alt)))
                            .on_click(move |_, w, app| act(UiAction::OpenSettings, w, app))
                            .child(icon_svg(IconId::Settings, 13.0, c.text_primary))
                            .child("Settings")
                    }),
            );

        let nav_item = |id: &'static str, label: &'static str, tab: NavTab| {
            let active = !self.show_settings && !self.show_login && self.nav == tab;
            let act = on_action.clone();
            div()
                .id(id)
                .cursor_pointer()
                .font_weight(if active {
                    gpui::FontWeight::BOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(rgb(if active { c.accent } else { c.text_secondary }))
                .hover(|s| s.text_color(rgb(c.text_primary)))
                .on_click(move |_, w, app| act(UiAction::SetNav(tab), w, app))
                .child(SharedString::from(label))
        };

        let nav_bar = div()
            .h(px(42.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .border_b_1()
            .border_color(rgb(c.bg_surface_alt))
            .px(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(20.0))
                    .text_size(px(14.0))
                    .child(nav_item("nav-store", "STORE", NavTab::Store))
                    .child(nav_item("nav-library", "LIBRARY", NavTab::Library))
                    .child(nav_item("nav-community", "COMMUNITY", NavTab::Community))
                    .child(nav_item("nav-profile", "DASHER", NavTab::Profile)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(icon_svg(IconId::Megaphone, 16.0, c.text_secondary))
                    .child(icon_svg(IconId::Bell, 16.0, c.text_secondary))
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-login-pill")
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(4.0))
                            .bg(rgb(c.bg_surface))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_size(px(12.0))
                            .text_color(rgb(c.status_online))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(c.bg_elevated)))
                            .on_click(move |_, w, app| act(UiAction::OpenLogin, w, app))
                            .child(icon_svg(IconId::SteamAvatarDefault, 16.0, c.text_primary))
                            .child(SharedString::from(format!(
                                "{} ({})",
                                if self.login.username.is_empty() {
                                    "Account"
                                } else {
                                    &self.login.username
                                },
                                self.user_status
                            )))
                    }),
            );

        let main_content = if self.show_settings {
            render_settings(&self.settings, c, &on_action)
        } else if self.show_login {
            render_login_view(&self.login, c, &on_action)
        } else if self.nav == NavTab::Friends {
            render_friends_view(&self.friends, c, &on_action)
        } else if self.nav == NavTab::Store
            || self.nav == NavTab::Community
            || self.nav == NavTab::Profile
        {
            webview_router::render_webview_panel(&self.webview, self.nav, c, &on_action)
        } else if self.nav == NavTab::Downloads {
            div()
                .flex_1()
                .h_full()
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_lg()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child("Downloads Queue (Idle)"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(c.text_secondary))
                        .child("Click LIBRARY to return to your local games."),
                )
        } else {
            let detail_or_home = if let Some(selected_id) = self.library.selected_app_id {
                if let Some(game) = self.library.games.iter().find(|g| g.app_id == selected_id) {
                    div()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .child(render_game_detail(game, &self.game_detail, c, &on_action))
                } else {
                    div()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .child(render_library_home(&self.library, c, &on_action))
                }
            } else {
                div()
                    .flex_1()
                    .h_full()
                    .overflow_hidden()
                    .child(render_library_home(&self.library, c, &on_action))
            };

            div()
                .flex_1()
                .h_full()
                .w_full()
                .flex()
                .overflow_hidden()
                .child(render_library_sidebar(&self.library, c, &on_action))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .child(detail_or_home),
                )
        };

        let bottom_bar = div()
            .h(px(32.0))
            .w_full()
            .bg(rgb(c.bg_topbar))
            .border_t_1()
            .border_color(rgb(c.bg_surface_alt))
            .px(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.0))
            .text_color(rgb(c.text_secondary))
            .child({
                let act = on_action.clone();
                div()
                    .id("btn-downloads")
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(c.text_primary)))
                    .on_click(move |_, w, app| act(UiAction::SetNav(NavTab::Downloads), w, app))
                    .child(icon_svg(IconId::Download, 13.0, c.text_secondary))
                    .child("Downloads: Idle")
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .when_some(self.status_toast.clone(), |this, toast| {
                        this.child(
                            div()
                                .px(px(8.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(rgb(c.bg_elevated))
                                .text_color(rgb(c.accent))
                                .child(SharedString::from(toast)),
                        )
                    })
                    .child({
                        let act = on_action.clone();
                        div()
                            .id("btn-friends")
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.text_color(rgb(c.text_primary)))
                            .on_click(move |_, w, app| {
                                act(UiAction::SetNav(NavTab::Friends), w, app)
                            })
                            .child(icon_svg(IconId::Users, 13.0, c.text_secondary))
                            .child("Friends & Chat")
                    }),
            );

        let nav_anim_key: u64 = match self.nav {
            NavTab::Library => 1,
            NavTab::Store => 2,
            NavTab::Community => 3,
            NavTab::Profile => 4,
            NavTab::Downloads => 5,
            NavTab::Friends => 6,
        };

        let mut root = div()
            .relative()
            .size_full()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .bg(rgb(c.bg_window))
            .text_color(rgb(c.text_primary))
            .child(top_menu_bar)
            .child(nav_bar)
            .child(div().flex_1().w_full().overflow_hidden().flex().child(
                div().size_full().flex().child(main_content).with_animation(
                    ("desktop-nav-transition", nav_anim_key),
                    Animation::new(Duration::from_millis(170)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 10.0)),
                ),
            ))
            .child(bottom_bar);

        if let Some(menu_overlay) = render_menu_overlay(&self.menus, c, &on_action) {
            root = root.child(menu_overlay);
        }

        if self.show_login {
            let on_close = on_action.clone();
            root = root.child(
                div()
                    .id("desktop-login-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(gpui::rgba(0x00000099))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(move |_, w, cx| {
                        on_close(UiAction::SetNav(NavTab::Library), w, cx);
                    })
                    .child(
                        div()
                            .id("desktop-login-card-wrap")
                            .on_click(|_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(render_login_view(&self.login, c, &on_action)),
                    ),
            );
        }
        if let Some((title, reason)) = &self.notice {
            root = root.child(render_notice_modal(title, reason, c, &on_action));
        }

        root
    }
}

struct FriendsWindow {
    shell: gpui::Entity<VapourustShell>,
    state: FriendsViewState,
    colors: vapourust_ui::theme::ThemeColors,
}

impl Render for FriendsWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let shell = self.shell.clone();
        let on_action: OnAction = Rc::new(move |action, window, app| {
            shell.update(app, |this, cx| {
                this.handle_action(action, window, cx);
            });
        });

        div()
            .size_full()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .bg(rgb(self.colors.bg_window))
            .text_color(rgb(self.colors.text_primary))
            .child(render_window_titlebar(
                "Friends & Chat",
                false,
                &self.colors,
            ))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .child(render_friends_view(&self.state, &self.colors, &on_action)),
            )
    }
}

#[allow(dead_code)]
struct WebWindow {
    title: String,
    router: webview_router::WebViewRouter,
    colors: vapourust_ui::theme::ThemeColors,
}

impl Render for WebWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let on_action = vapourust_ui::actions::noop_action();
        div()
            .size_full()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .bg(rgb(self.colors.bg_window))
            .text_color(rgb(self.colors.text_primary))
            .child(render_window_titlebar(
                self.title.clone(),
                false,
                &self.colors,
            ))
            .child(div().flex_1().w_full().overflow_hidden().child(
                webview_router::render_webview_panel(
                    &self.router,
                    NavTab::Store,
                    &self.colors,
                    &on_action,
                ),
            ))
    }
}

struct LoginWindow {
    paths: AppPaths,
    config: AppConfig,
    colors: vapourust_ui::theme::ThemeColors,
    login: LoginViewState,
    steam_root: Option<std::path::PathBuf>,
    sound: SoundPlayer,
    qr_session_seq: u64,
    pending_cred_auth: Option<(u64, String, u64, u32)>,
    authenticated_session: Option<steam_net::session::StoredSession>,
    focus_handle: gpui::FocusHandle,
}

impl LoginWindow {
    fn new(paths: AppPaths, config: AppConfig, focus_handle: gpui::FocusHandle) -> Self {
        let colors = theme_from_id(&config.theme_id).colors;
        let install = discover_steam_install(config.steam_path.as_deref());
        let steam_root = install.as_ref().map(|i| i.root.clone());
        let local_index = install
            .as_ref()
            .map(steam_local::library::LocalLibraryIndex::scan);
        let detected_account = detect_local_steam_account(steam_root.as_deref());
        let detected_steam_library = match (&steam_root, &local_index) {
            (Some(root), Some(idx)) => {
                let game_count = idx
                    .games
                    .iter()
                    .filter(|g| !is_steam_tool(g.app_id, &g.name))
                    .count();
                Some(format!(
                    "Steam library detected: {} ({game_count} games)",
                    root.display()
                ))
            }
            (Some(root), None) => Some(format!("Steam folder: {}", root.display())),
            (None, _) => {
                Some("No local Steam library found — set path in Settings -> Storage.".to_string())
            }
        };

        let scanned_roots =
            steam_local::discovery::scan_mounted_steam_libraries(steam_root.as_deref());
        let detected_libraries: Vec<(String, usize)> = scanned_roots
            .iter()
            .map(|root| {
                (
                    root.display().to_string(),
                    count_games_in_library_root(root),
                )
            })
            .collect();

        Self {
            paths,
            config,
            colors,
            login: LoginViewState {
                step: LoginStep::SignIn,
                username: detected_account.clone().unwrap_or_default(),
                username_state: TextFieldState::from_text(
                    detected_account.clone().unwrap_or_default(),
                ),
                qr_modules: None,
                status_text: "Requesting QR from Steam...".to_string(),
                detected_steam_account: detected_account,
                detected_steam_library,
                detected_libraries,
                remember_me: true,
                ..LoginViewState::default()
            },
            steam_root: steam_root.clone(),
            sound: SoundPlayer::with_steam_root(true, steam_root),
            qr_session_seq: 0,
            pending_cred_auth: None,
            authenticated_session: None,
            focus_handle,
        }
    }

    fn start_live_qr(&mut self, cx: &mut Context<Self>) {
        self.qr_session_seq = self.qr_session_seq.wrapping_add(1);
        let seq = self.qr_session_seq;
        self.login.qr_modules = None;
        self.login.status_text = "Requesting QR from Steam...".to_string();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let challenge_res = cx
                .background_executor()
                .spawn(async { steam_net::auth_qr::begin_qr_auth_session_live("vapourust") })
                .await;

            let challenge = match challenge_res {
                Ok(c) => c,
                Err(err) => {
                    let _ = this.update(cx, |win, cx| {
                        if win.qr_session_seq == seq {
                            win.login.qr_modules = None;
                            win.login.status_text = format!("QR unavailable: {err}");
                            cx.notify();
                        }
                    });
                    return;
                }
            };

            if let Ok(qr) = steam_net::auth_qr::QrMatrix::from_url(&challenge.challenge_url) {
                let _ = this.update(cx, |win, cx| {
                    if win.qr_session_seq == seq {
                        win.login.qr_modules = Some((qr.width, qr.modules));
                        win.login.status_text.clear();
                        cx.notify();
                    }
                });
            }

            let interval = Duration::from_secs((challenge.interval.max(5.0)) as u64);
            let client_id = challenge.client_id;
            let request_id = challenge.request_id;

            for _ in 0..60 {
                cx.background_executor().timer(interval).await;

                let still_active = this
                    .read_with(cx, |win, _| {
                        win.qr_session_seq == seq && win.login.step == LoginStep::SignIn
                    })
                    .unwrap_or(false);
                if !still_active {
                    break;
                }

                let req_id_clone = request_id.clone();
                let poll_res = cx
                    .background_executor()
                    .spawn(async move {
                        steam_net::auth_qr::poll_qr_auth_session_live(client_id, &req_id_clone)
                    })
                    .await;

                if let Ok(poll) = poll_res {
                    if let Some(new_url) = poll.new_challenge_url {
                        if let Ok(qr) = steam_net::auth_qr::QrMatrix::from_url(&new_url) {
                            let _ = this.update(cx, |win, cx| {
                                if win.qr_session_seq == seq {
                                    win.login.qr_modules = Some((qr.width, qr.modules));
                                    cx.notify();
                                }
                            });
                        }
                    }
                    if let (Some(account), Some(refresh)) = (poll.account_name, poll.refresh_token)
                    {
                        let steam_id = steam_net::session::decode_jwt_claims(&refresh)
                            .map(|(id, _)| id)
                            .unwrap_or(0);
                        let access_token = poll.access_token;
                        let _ = this.update(cx, |win, cx| {
                            if win.qr_session_seq == seq {
                                win.authenticated_session =
                                    Some(steam_net::session::StoredSession {
                                        account_name: account.clone(),
                                        steam_id,
                                        refresh_token: refresh,
                                        access_token,
                                        remember_me: win.login.remember_me,
                                    });
                                win.login.username = account;
                                win.login.step = LoginStep::LibrarySetup;
                                win.login.status_text.clear();
                                cx.notify();
                            }
                        });
                        break;
                    }
                }
            }
        })
        .detach();
    }

    fn resize_for_state(&self, window: &mut Window) {
        let (w, mut h) = match self.login.step {
            LoginStep::SignIn => {
                if self.login.show_help {
                    (680.0, 425.0)
                } else {
                    (680.0, 375.0)
                }
            }
            LoginStep::SteamGuard => (480.0, 356.0),
            LoginStep::LibrarySetup => {
                let extra = (self.login.detected_libraries.len().min(5) as f32) * 32.0;
                (540.0, 270.0 + extra)
            }
        };
        if self.login.error_text.is_some() {
            h += 38.0;
        }
        if !self.login.status_text.is_empty() {
            h += 32.0;
        }
        window.resize(size(px(w), px(h)));
    }

    fn handle_action(&mut self, action: UiAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            UiAction::LoginToggleRememberMe => {
                self.sound.play(UiSound::Confirm);
                self.login.remember_me = !self.login.remember_me;
                cx.notify();
            }
            UiAction::LoginToggleHelp => {
                self.sound.play(UiSound::Confirm);
                self.login.show_help = !self.login.show_help;
                self.login.anim_seq = self.login.anim_seq.wrapping_add(1);
                self.resize_for_state(window);
                cx.notify();
            }
            UiAction::LoginBackToSignIn => {
                self.sound.play(UiSound::Back);
                self.login.step = LoginStep::SignIn;
                self.resize_for_state(window);
                cx.notify();
            }
            UiAction::TriggerDemoQr => {
                self.sound.play(UiSound::Confirm);
                self.start_live_qr(cx);
            }
            UiAction::LoginFocusField(field) => {
                self.login.active_field = Some(field);
                self.focus_handle.focus(window, cx);
                cx.notify();
            }
            UiAction::LoginSetCursor {
                field,
                index,
                extend,
            } => {
                self.login.active_field = Some(field);
                self.focus_handle.focus(window, cx);
                if let Some(state) = self.active_field_mut() {
                    state.set_cursor(index, extend);
                }
                cx.notify();
            }
            UiAction::LoginSelectAll(field) => {
                self.login.active_field = Some(field);
                self.focus_handle.focus(window, cx);
                if let Some(state) = self.active_field_mut() {
                    state.select_all();
                }
                cx.notify();
            }
            UiAction::LoginAddLibraryFolder => {
                self.sound.play(UiSound::Confirm);
                let win_handle = window.window_handle();
                let steam_root = self.steam_root.clone();
                cx.spawn(async move |this, cx| {
                    let picked = cx
                        .background_executor()
                        .spawn(async move { pick_directory_dialog() })
                        .await;
                    if let Some(path) = picked {
                        if !is_valid_steam_library(&path) {
                            let msg = format!(
                                "{} is not a valid Steam library folder (missing steamapps).",
                                path.display()
                            );
                            let _ = this.update(cx, |win, cx| {
                                win.login.invalid_library_popup = Some(msg);
                                cx.notify();
                            });
                            return;
                        }
                        let count = count_games_in_library_root(&path);
                        if let Some(root) = steam_root.as_deref() {
                            let _ = steam_local::storage::add_library_drive(root, &path, None);
                        }
                        let path_str = path.display().to_string();
                        let _ = this.update(cx, |win, cx| {
                            if !win
                                .login
                                .detected_libraries
                                .iter()
                                .any(|(p, _)| p == &path_str)
                            {
                                win.login.detected_libraries.push((path_str, count));
                            }
                            let _ = win_handle.update(cx, |_, window, _| {
                                win.resize_for_state(window);
                            });
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            UiAction::LoginRemoveLibraryFolder(path) => {
                self.sound.play(UiSound::Nav);
                self.login.detected_libraries.retain(|(p, _)| p != &path);
                self.resize_for_state(window);
                cx.notify();
            }
            UiAction::LoginDismissLibraryPopup => {
                self.sound.play(UiSound::Confirm);
                self.login.invalid_library_popup = None;
                cx.notify();
            }
            UiAction::SubmitDemoLogin => {
                self.sound.play(UiSound::Confirm);
                match self.login.step {
                    LoginStep::SignIn => {
                        if self.login.username.trim().is_empty() || self.login.password.is_empty() {
                            self.login.error_text = Some(
                                "Enter both your Steam account name and password.".to_string(),
                            );
                            self.resize_for_state(window);
                            cx.notify();
                            return;
                        }
                        let account = self.login.username.trim().to_string();
                        let password = self.login.password.clone();
                        let remember = self.login.remember_me;
                        self.login.error_text = None;
                        self.login.status_text = "Signing in to Steam...".to_string();
                        self.resize_for_state(window);
                        cx.notify();

                        let win_handle = window.window_handle();
                        cx.spawn(async move |this, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    steam_net::auth_credentials::begin_credentials_auth_live(
                                        &account, &password, remember,
                                    )
                                })
                                .await;

                            match res {
                                Ok(challenge) => {
                                    let needs_guard = challenge
                                        .confirmation_types
                                        .iter()
                                        .any(|t| matches!(t, 2..=4));
                                    let code_type = if challenge.confirmation_types.contains(&3) {
                                        3
                                    } else if challenge.confirmation_types.contains(&2) {
                                        2
                                    } else {
                                        3
                                    };
                                    if needs_guard {
                                        let prompt = if code_type == 2 {
                                            "Enter the Steam Guard code sent to your email."
                                        } else {
                                            "Approve this sign-in in the Steam Mobile App or enter your Steam Guard code."
                                        };
                                        let client_id = challenge.client_id;
                                        let req_id = challenge.request_id.clone();
                                        let steam_id = challenge.steam_id;
                                        let interval = Duration::from_secs(
                                            (challenge.interval.max(5.0)) as u64,
                                        );
                                        let _ = this.update(cx, |win, cx| {
                                            win.pending_cred_auth = Some((
                                                client_id,
                                                req_id.clone(),
                                                steam_id,
                                                code_type,
                                            ));
                                            win.login.status_text.clear();
                                            win.login.error_text = None;
                                            win.login.guard_prompt = Some(prompt.to_string());
                                            win.login.active_field = Some(LoginField::GuardCode);
                                            win.login.step = LoginStep::SteamGuard;
                                            let _ = win_handle.update(cx, |_, window, _| {
                                                win.resize_for_state(window);
                                            });
                                            cx.notify();
                                        });

                                        for _ in 0..60 {
                                            cx.background_executor().timer(interval).await;
                                            let still_guard = this
                                                .read_with(cx, |win, _| {
                                                    win.login.step == LoginStep::SteamGuard
                                                })
                                                .unwrap_or(false);
                                            if !still_guard {
                                                break;
                                            }
                                            let r_id = req_id.clone();
                                            if let Ok(poll) = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    steam_net::auth_qr::poll_qr_auth_session_live(
                                                        client_id, &r_id,
                                                    )
                                                })
                                                .await
                                            {
                                                if let (Some(acc), Some(tok)) =
                                                    (poll.account_name, poll.refresh_token)
                                                {
                                                    let sid =
                                                        steam_net::session::decode_jwt_claims(&tok)
                                                            .map(|(id, _)| id)
                                                            .unwrap_or(challenge.steam_id);
                                                    let access_token = poll.access_token;
                                                    let _ = this.update(cx, |win, cx| {
                                                        win.authenticated_session = Some(
                                                            steam_net::session::StoredSession {
                                                                account_name: acc.clone(),
                                                                steam_id: sid,
                                                                refresh_token: tok,
                                                                access_token,
                                                                remember_me: win.login.remember_me,
                                                            },
                                                        );
                                                        win.login.username = acc;
                                                        win.login.step = LoginStep::LibrarySetup;
                                                        win.login.error_text = None;
                                                        let _ =
                                                            win_handle.update(cx, |_, window, _| {
                                                                win.resize_for_state(window);
                                                            });
                                                        cx.notify();
                                                    });
                                                    break;
                                                }
                                            }
                                        }
                                    } else {
                                        let client_id = challenge.client_id;
                                        let req_id = challenge.request_id;
                                        let poll = cx
                                            .background_executor()
                                            .spawn(async move {
                                                steam_net::auth_qr::poll_qr_auth_session_live(
                                                    client_id, &req_id,
                                                )
                                            })
                                            .await;
                                        let _ = this.update(cx, |win, cx| {
                                            win.login.status_text.clear();
                                            if let Ok(p) = poll {
                                                let acc = p
                                                    .account_name
                                                    .unwrap_or_else(|| win.login.username.clone());
                                                let tok = p.refresh_token.unwrap_or_default();
                                                let sid =
                                                    steam_net::session::decode_jwt_claims(&tok)
                                                        .map(|(id, _)| id)
                                                        .unwrap_or(challenge.steam_id);
                                                win.authenticated_session = Some(
                                                    steam_net::session::StoredSession {
                                                        account_name: acc.clone(),
                                                        steam_id: sid,
                                                        refresh_token: tok,
                                                        access_token: p.access_token,
                                                        remember_me: win.login.remember_me,
                                                    },
                                                );
                                                win.login.username = acc;
                                                win.login.step = LoginStep::LibrarySetup;
                                            } else {
                                                win.login.error_text = Some(
                                                    "Could not complete Steam session.".to_string(),
                                                );
                                            }
                                            let _ = win_handle.update(cx, |_, window, _| {
                                                win.resize_for_state(window);
                                            });
                                            cx.notify();
                                        });
                                    }
                                }
                                Err(err) => {
                                    let _ = this.update(cx, |win, cx| {
                                        win.login.status_text.clear();
                                        win.login.error_text = Some(err);
                                        let _ = win_handle.update(cx, |_, window, _| {
                                            win.resize_for_state(window);
                                        });
                                        cx.notify();
                                    });
                                }
                            }
                        })
                        .detach();
                        return;
                    }
                    LoginStep::SteamGuard => {
                        if self.login.guard_code.trim().len() != 5 {
                            self.login.error_text =
                                Some("Enter the 5-character Steam Guard code.".to_string());
                            self.resize_for_state(window);
                            cx.notify();
                            return;
                        }
                        if let Some((client_id, req_id, steam_id, code_type)) =
                            self.pending_cred_auth.clone()
                        {
                            let code = self.login.guard_code.trim().to_string();
                            self.login.error_text = None;
                            self.login.status_text = "Verifying Steam Guard code...".to_string();
                            self.resize_for_state(window);
                            cx.notify();

                            let win_handle = window.window_handle();
                            cx.spawn(async move |this, cx| {
                                let submit_res = cx
                                    .background_executor()
                                    .spawn(async move {
                                        steam_net::auth_credentials::submit_steam_guard_code_live(
                                            client_id, steam_id, &code, code_type,
                                        )?;
                                        steam_net::auth_qr::poll_qr_auth_session_live(
                                            client_id, &req_id,
                                        )
                                    })
                                    .await;

                                let _ = this.update(cx, |win, cx| {
                                    win.login.status_text.clear();
                                    match submit_res {
                                        Ok(poll) if poll.refresh_token.is_some() => {
                                            let acc = poll
                                                .account_name
                                                .unwrap_or_else(|| win.login.username.clone());
                                            let tok = poll.refresh_token.unwrap_or_default();
                                            let sid = steam_net::session::decode_jwt_claims(&tok)
                                                .map(|(id, _)| id)
                                                .unwrap_or(steam_id);
                                            win.authenticated_session =
                                                Some(steam_net::session::StoredSession {
                                                    account_name: acc.clone(),
                                                    steam_id: sid,
                                                    refresh_token: tok,
                                                    access_token: poll.access_token,
                                                    remember_me: win.login.remember_me,
                                                });
                                            win.login.username = acc;
                                            win.login.step = LoginStep::LibrarySetup;
                                        }
                                        Ok(_) => {
                                            win.login.error_text = Some(
                                                "Invalid or expired Steam Guard code.".to_string(),
                                            );
                                        }
                                        Err(err) => {
                                            win.login.error_text = Some(err);
                                        }
                                    }
                                    let _ = win_handle.update(cx, |_, window, _| {
                                        win.resize_for_state(window);
                                    });
                                    cx.notify();
                                });
                            })
                            .detach();
                            return;
                        }
                    }
                    LoginStep::LibrarySetup => {}
                }
                cx.notify();
            }
            UiAction::LoginUseLocalSteamAccount => {
                self.sound.play(UiSound::Confirm);
                if let Some(account) = self.login.detected_steam_account.clone() {
                    self.login.username = account.clone();
                    self.authenticated_session = Some(steam_net::session::StoredSession {
                        account_name: account,
                        steam_id: 0,
                        refresh_token: String::new(),
                        access_token: None,
                        remember_me: self.login.remember_me,
                    });
                    self.login.step = LoginStep::LibrarySetup;
                    self.resize_for_state(window);
                }
                cx.notify();
            }
            UiAction::OpenExternalWeb(url) => {
                self.sound.play(UiSound::Confirm);
                let profile_dir = self.paths.cache_dir.join("chromium-profile");
                let _ = vapourust_webview::host::spawn_lightweight_browser(&url, &profile_dir);
                cx.notify();
            }
            UiAction::LoginConfirmLibrary => {
                self.sound.play(UiSound::Confirm);
                if let Some(session) = self.authenticated_session.as_ref() {
                    if let Ok(store) = steam_net::session::default_session_store() {
                        let _ = store.save(session);
                    }
                    persist_session_marker(&self.paths.config_dir, &session.account_name);
                }
                let init_paths = self.paths.clone();
                let init_cfg = self.config.clone();
                let win_handle = window.window_handle();
                let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
                cx.spawn(async move |_, cx| {
                    if cx
                        .open_window(
                            WindowOptions {
                                window_bounds: Some(WindowBounds::Windowed(bounds)),
                                window_decorations: Some(gpui::WindowDecorations::Client),
                                titlebar: Some(gpui::TitlebarOptions {
                                    title: Some("vapourust".into()),
                                    appears_transparent: true,
                                    ..Default::default()
                                }),
                                app_id: Some("vapourust".to_string()),
                                ..Default::default()
                            },
                            move |_, cx| {
                                cx.new(|cx| {
                                    let mut shell = VapourustShell::new(init_paths, init_cfg);
                                    shell.sync_steam_account(cx);
                                    shell.start_uri_queue_poller(cx);
                                    shell
                                })
                            },
                        )
                        .await
                        .is_ok()
                    {
                        let _ = win_handle.update(cx, |_, window, _| {
                            window.remove_window();
                        });
                    }
                })
                .detach();
            }
            UiAction::CloseLogin => {
                window.remove_window();
            }
            _ => {}
        }
    }
    fn active_field_mut(&mut self) -> Option<&mut TextFieldState> {
        match self.login.active_field? {
            LoginField::Username => Some(&mut self.login.username_state),
            LoginField::Password => Some(&mut self.login.password_state),
            LoginField::GuardCode => Some(&mut self.login.guard_state),
        }
    }

    fn sync_legacy_fields(&mut self) {
        self.login.username = self.login.username_state.text.clone();
        self.login.password = self.login.password_state.text.clone();
        self.login.guard_code = self.login.guard_state.text.clone();
    }

    fn handle_key_down(
        &mut self,
        ev: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = ev.keystroke.key.as_str();
        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        let shift = ev.keystroke.modifiers.shift;

        if key == "tab" {
            match self.login.step {
                LoginStep::SignIn => {
                    self.login.active_field = Some(match self.login.active_field {
                        Some(LoginField::Username) => LoginField::Password,
                        _ => LoginField::Username,
                    });
                    cx.notify();
                    return;
                }
                LoginStep::SteamGuard => {
                    self.login.active_field = Some(LoginField::GuardCode);
                    cx.notify();
                    return;
                }
                LoginStep::LibrarySetup => {}
            }
        }

        if key == "enter" {
            self.handle_action(UiAction::SubmitDemoLogin, window, cx);
            return;
        }

        if self.login.active_field.is_none() {
            return;
        }

        if ctrl {
            match key {
                "a" => {
                    if let Some(field) = self.active_field_mut() {
                        field.select_all();
                    }
                    cx.notify();
                    return;
                }
                "c" => {
                    if self.login.active_field != Some(LoginField::Password) {
                        if let Some(sel) = self.active_field_mut().and_then(|f| f.selected_text()) {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(sel));
                        }
                    }
                    return;
                }
                "x" => {
                    if self.login.active_field != Some(LoginField::Password) {
                        if let Some(sel) = self.active_field_mut().and_then(|f| f.selected_text()) {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(sel));
                            if let Some(field) = self.active_field_mut() {
                                field.backspace();
                            }
                            self.sync_legacy_fields();
                            if self.login.error_text.take().is_some() {
                                self.resize_for_state(window);
                            }
                            cx.notify();
                        }
                    }
                    return;
                }
                "v" => {
                    if let Some(clip) = cx.read_from_clipboard().and_then(|i| i.text()) {
                        let clean: String = clip.chars().filter(|c| !c.is_control()).collect();
                        let (max, upper) = if self.login.active_field == Some(LoginField::GuardCode)
                        {
                            (Some(5), true)
                        } else {
                            (None, false)
                        };
                        if let Some(field) = self.active_field_mut() {
                            field.insert_str(&clean, max, upper);
                        }
                        self.sync_legacy_fields();
                        if self.login.error_text.take().is_some() {
                            self.resize_for_state(window);
                        }
                        cx.notify();
                    }
                    return;
                }
                _ => {}
            }
        }

        match key {
            "left" => {
                if let Some(field) = self.active_field_mut() {
                    field.move_left(shift);
                }
                cx.notify();
                return;
            }
            "right" => {
                if let Some(field) = self.active_field_mut() {
                    field.move_right(shift);
                }
                cx.notify();
                return;
            }
            "home" => {
                if let Some(field) = self.active_field_mut() {
                    field.move_home(shift);
                }
                cx.notify();
                return;
            }
            "end" => {
                if let Some(field) = self.active_field_mut() {
                    field.move_end(shift);
                }
                cx.notify();
                return;
            }
            "backspace" => {
                if let Some(field) = self.active_field_mut() {
                    field.backspace();
                }
                self.sync_legacy_fields();
                if self.login.error_text.take().is_some() {
                    self.resize_for_state(window);
                }
                cx.notify();
                return;
            }
            "delete" => {
                if let Some(field) = self.active_field_mut() {
                    field.delete_forward();
                }
                self.sync_legacy_fields();
                if self.login.error_text.take().is_some() {
                    self.resize_for_state(window);
                }
                cx.notify();
                return;
            }
            _ => {}
        }

        if !ctrl && !ev.keystroke.modifiers.alt {
            if let Some(ch) = &ev.keystroke.key_char {
                let clean: String = ch.chars().filter(|c| !c.is_control()).collect();
                if !clean.is_empty() {
                    let (max, upper) = if self.login.active_field == Some(LoginField::GuardCode) {
                        (Some(5), true)
                    } else {
                        (None, false)
                    };
                    if let Some(field) = self.active_field_mut() {
                        field.insert_str(&clean, max, upper);
                    }
                    self.sync_legacy_fields();
                    if self.login.error_text.take().is_some() {
                        self.resize_for_state(window);
                    }
                    cx.notify();
                }
            }
        }
    }
}

impl Render for LoginWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let on_action: OnAction = Rc::new(move |action, window, app| {
            entity.update(app, |this, cx| {
                this.handle_action(action, window, cx);
            });
        });

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, window, cx| {
                this.handle_key_down(ev, window, cx);
            }))
            .size_full()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .bg(rgb(self.colors.bg_window))
            .text_color(rgb(self.colors.text_primary))
            .child(render_window_titlebar(
                "Sign in to Steam",
                false,
                &self.colors,
            ))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .child(render_login_view(&self.login, &self.colors, &on_action)),
            )
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let paths = AppPaths::resolve();
    let cfg = AppConfig::load_or_default(&paths);

    for arg in std::env::args().skip(1) {
        if arg.starts_with("steam://") {
            let queue = paths.cache_dir.join("uri_queue.txt");
            if let Some(parent) = queue.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&queue)
            {
                use std::io::Write as _;
                let _ = writeln!(f, "{arg}");
            }
        }
    }

    if std::env::var("VAPOURUST_TEST_MODE").as_deref() == Ok("1") {
        let mut shell = VapourustShell::new(paths, cfg);
        let _svg = IconId::SteamAvatarDefault.svg();
        shell.set_theme(ThemeId::Qt6Breeze);
        shell.set_theme(ThemeId::CosmicDark);
        shell.menus.open(MenuId::Steam, None);
        assert!(shell.menus.is_open(MenuId::Steam));
        shell.menus.close();
        shell.settings.active_section = SettingsSection::Interface;
        tracing::info!(
            theme = %shell.theme.name,
            games = shell.library.games.len(),
            "vapourust test mode initialized"
        );
        std::process::exit(0);
    }

    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            cx.set_app_identity("vapourust", "Vapourust");
            let has_session = load_session_marker(&paths.config_dir).is_some();
            let init_paths = paths.clone();
            let init_cfg = cfg.clone();
            if has_session {
                let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
                let opening = cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        window_decorations: Some(gpui::WindowDecorations::Client),
                        titlebar: Some(gpui::TitlebarOptions {
                            title: Some("vapourust".into()),
                            appears_transparent: true,
                            ..Default::default()
                        }),
                        app_id: Some("vapourust".to_string()),
                        ..Default::default()
                    },
                    move |_, cx| {
                        cx.new(|cx| {
                            let mut shell = VapourustShell::new(init_paths, init_cfg);
                            shell.sync_steam_account(cx);
                            shell.start_uri_queue_poller(cx);
                            shell
                        })
                    },
                );
                cx.spawn(async move |cx| {
                    if let Err(err) = opening.await {
                        tracing::error!(error = ?err, "failed to open vapourust window");
                        cx.update(|cx| cx.quit());
                    }
                })
                .detach();
            } else {
                let bounds = Bounds::centered(None, size(px(680.0), px(375.0)), cx);
                let opening = cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        window_decorations: Some(gpui::WindowDecorations::Client),
                        titlebar: Some(gpui::TitlebarOptions {
                            title: Some("Sign in to Steam".into()),
                            appears_transparent: true,
                            ..Default::default()
                        }),
                        app_id: Some("vapourust".to_string()),
                        ..Default::default()
                    },
                    move |_, cx| {
                        cx.new(|cx| {
                            let mut w = LoginWindow::new(init_paths, init_cfg, cx.focus_handle());
                            w.start_live_qr(cx);
                            w
                        })
                    },
                );
                cx.spawn(async move |cx| {
                    if let Err(err) = opening.await {
                        tracing::error!(error = ?err, "failed to open login window");
                        cx.update(|cx| cx.quit());
                    }
                })
                .detach();
            }
            cx.activate(true);
        });
}

fn detect_local_steam_account(steam_root: Option<&std::path::Path>) -> Option<String> {
    let root = steam_root?;
    let vdf_path = root.join("config/loginusers.vdf");
    let text = std::fs::read_to_string(vdf_path).ok()?;
    let doc = steam_local::vdf::parse_vdf(&text).ok()?;
    let users = doc
        .entries
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("users"))?
        .1
        .as_object()?;
    for (_steam_id, val) in users {
        if let Some(entry) = val.as_object() {
            let most_recent = entry
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("MostRecent"))
                .and_then(|(_, v)| v.as_str())
                == Some("1");
            if most_recent {
                if let Some(name) = entry
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("PersonaName"))
                    .or_else(|| {
                        entry
                            .iter()
                            .find(|(k, _)| k.eq_ignore_ascii_case("AccountName"))
                    })
                    .and_then(|(_, v)| v.as_str())
                {
                    return Some(name.to_string());
                }
            }
        }
    }
    None
}

fn resolve_game_launch_spec(
    app_id: u32,
    local_index: Option<&steam_local::library::LocalLibraryIndex>,
    steam_root: Option<&std::path::Path>,
) -> steam_launch::runner::LaunchSpec {
    if let Some(idx) = local_index {
        if let Some(game) = idx.games.iter().find(|g| g.app_id == app_id) {
            if let Ok(entries) = std::fs::read_dir(&game.install_dir) {
                let mut exe_candidate = None;
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                        if name.ends_with(".sh") {
                            return steam_launch::runner::build_launch_spec(
                                app_id,
                                path,
                                game.install_dir.clone(),
                                steam_launch::runner::LaunchRuntime::Native,
                                None,
                            );
                        }
                        if name.ends_with(".exe") && exe_candidate.is_none() {
                            exe_candidate = Some(path);
                        }
                    }
                }
                if let Some(exe) = exe_candidate {
                    let root = steam_root
                        .map(std::path::Path::to_path_buf)
                        .unwrap_or_else(|| game.library_folder.clone());
                    let proton_bin = idx
                        .compat_tools
                        .iter()
                        .find_map(|t| {
                            let p = t.path.join("proton");
                            p.is_file().then_some(p)
                        })
                        .unwrap_or_else(|| {
                            root.join("steamapps/common/Proton - Experimental/proton")
                        });
                    let compat_data = game
                        .library_folder
                        .join("steamapps/compatdata")
                        .join(app_id.to_string());
                    return steam_launch::runner::build_launch_spec(
                        app_id,
                        exe,
                        game.install_dir.clone(),
                        steam_launch::runner::LaunchRuntime::Proton {
                            proton_bin,
                            compat_data_path: compat_data,
                            client_install_path: root,
                        },
                        None,
                    );
                }
            }
        }
    }

    steam_launch::runner::build_launch_spec(
        app_id,
        std::path::PathBuf::from("steam"),
        std::path::PathBuf::from("."),
        steam_launch::runner::LaunchRuntime::Native,
        Some(&format!("-applaunch {app_id}")),
    )
}

fn persist_session_marker(config_dir: &std::path::Path, account: &str) {
    let _ = std::fs::create_dir_all(config_dir);
    let _ = std::fs::write(
        config_dir.join("session.toml"),
        format!("account = \"{}\"\n", account.replace('"', "\\\"")),
    );
}

fn load_session_marker(config_dir: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(config_dir.join("session.toml")).ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("account = ") {
            let trimmed = rest.trim().trim_matches('"').replace("\\\"", "\"");
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

fn is_valid_steam_library(root: &std::path::Path) -> bool {
    root.join("steamapps").is_dir() || root.join("libraryfolder.vdf").is_file()
}

fn count_games_in_library_root(root: &std::path::Path) -> usize {
    let steamapps = root.join("steamapps");
    let Ok(entries) = std::fs::read_dir(steamapps) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let s = name.to_string_lossy();
            s.starts_with("appmanifest_") && s.ends_with(".acf")
        })
        .count()
}

fn pick_directory_dialog() -> Option<std::path::PathBuf> {
    if let Ok(out) = std::process::Command::new("zenity")
        .args([
            "--file-selection",
            "--directory",
            "--title=Select Steam Library Folder",
        ])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(std::path::PathBuf::from(s));
            }
        }
    }
    if let Ok(out) = std::process::Command::new("kdialog")
        .args(["--getexistingdirectory", "~"])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(std::path::PathBuf::from(s));
            }
        }
    }
    None
}

fn is_steam_tool(app_id: u32, name: &str) -> bool {
    if matches!(app_id, 228980 | 1070560 | 1391110 | 1628350 | 250820) {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    lower.starts_with("proton")
        || lower.starts_with("steam linux runtime")
        || lower.contains("steamworks common redistributables")
}
