//! Live Steam Web API client and pure JSON response parsers.

use serde_json::Value;

/// Public player profile summary from `ISteamUser/GetPlayerSummaries/v2/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamPlayerSummary {
    pub steam_id: u64,
    pub persona_name: String,
    pub avatar_url: String,
    pub persona_state: u32,
    pub game_extra_info: Option<String>,
    pub game_id: Option<u32>,
}

/// Owned or recently played game entry from `IPlayerService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamOwnedGame {
    pub app_id: u32,
    pub name: String,
    pub playtime_forever_mins: u32,
    pub playtime_2weeks_mins: u32,
    pub rtime_last_played: u64,
}

/// News/announcement item from `ISteamNews/GetNewsForApp/v2/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamNewsItem {
    pub gid: String,
    pub title: String,
    pub url: String,
    pub author: String,
    pub contents: String,
    pub date: u64,
}

/// Achievement unlock progress from `ISteamUserStats/GetPlayerAchievements/v1/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteamAchievementProgress {
    pub unlocked: u32,
    pub total: u32,
}

/// Detailed achievement entry combining player unlock state and schema metadata.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SteamAchievementItem {
    pub api_name: String,
    pub name: String,
    pub description: String,
    pub achieved: bool,
    pub unlock_time: u64,
    pub icon_url: String,
    pub icon_gray_url: String,
}

/// Official game event/announcement from `store.steampowered.com/events/ajaxgetadjacentpartnerevents/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamPartnerEvent {
    pub gid: String,
    pub app_id: u32,
    pub title: String,
    pub subtitle: String,
    pub date: u64,
    pub url: String,
    pub image_url: Option<String>,
}

fn parse_u64_field(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
}

fn parse_u32_field(v: &Value) -> Option<u32> {
    parse_u64_field(v).and_then(|n| u32::try_from(n).ok())
}

/// Parses `ISteamUser/GetFriendList/v1/` or `IFriendsListService/GetFriendsList/v1/` JSON into friend SteamID64s.
pub fn parse_friend_ids_json(json_str: &str) -> Result<Vec<u64>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    if let Some(friends) = v
        .get("friendslist")
        .and_then(|fl| fl.get("friends"))
        .and_then(|f| f.as_array())
    {
        return Ok(friends
            .iter()
            .filter_map(|item| item.get("steamid").and_then(parse_u64_field))
            .collect());
    }
    if let Some(friends) = v
        .get("response")
        .and_then(|r| r.get("friends"))
        .and_then(|f| f.as_array())
    {
        return Ok(friends
            .iter()
            .filter_map(|item| {
                item.get("ulfriendid")
                    .or_else(|| item.get("steamid"))
                    .and_then(parse_u64_field)
            })
            .collect());
    }
    Ok(Vec::new())
}

/// Parses `steamcommunity.com/profiles/<id>/friends/?xml=1` into friend SteamID64s.
pub fn parse_friends_xml(xml: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<friend>") {
        let after = &rest[start + 8..];
        let Some(end) = after.find("</friend>") else {
            break;
        };
        if let Ok(id) = after[..end].trim().parse::<u64>() {
            out.push(id);
        }
        rest = &after[end + 9..];
    }
    out
}

/// Parses `ISteamUser/GetPlayerSummaries/v2/` JSON.
pub fn parse_player_summaries_json(json_str: &str) -> Result<Vec<SteamPlayerSummary>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let players = v
        .get("response")
        .and_then(|r| r.get("players"))
        .or_else(|| v.get("players"))
        .and_then(|p| p.as_array())
        .ok_or_else(|| "missing players array".to_owned())?;

    let mut out = Vec::with_capacity(players.len());
    for p in players {
        let Some(steam_id) = p.get("steamid").and_then(parse_u64_field) else {
            continue;
        };
        let persona_name = p
            .get("personaname")
            .and_then(|s| s.as_str())
            .unwrap_or("Unknown")
            .to_owned();
        let avatar_url = p
            .get("avatarmedium")
            .or_else(|| p.get("avatar"))
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_owned();
        let persona_state = p.get("personastate").and_then(parse_u32_field).unwrap_or(0);
        let game_extra_info = p
            .get("gameextrainfo")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let game_id = p.get("gameid").and_then(parse_u32_field);
        out.push(SteamPlayerSummary {
            steam_id,
            persona_name,
            avatar_url,
            persona_state,
            game_extra_info,
            game_id,
        });
    }
    Ok(out)
}

fn parse_games_array(games: &[Value]) -> Vec<SteamOwnedGame> {
    games
        .iter()
        .filter_map(|g| {
            let app_id = g.get("appid").and_then(parse_u32_field)?;
            let name = g
                .get("name")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned();
            let playtime_forever_mins = g
                .get("playtime_forever")
                .and_then(parse_u32_field)
                .unwrap_or(0);
            let playtime_2weeks_mins = g
                .get("playtime_2weeks")
                .and_then(parse_u32_field)
                .unwrap_or(0);
            let rtime_last_played = g
                .get("rtime_last_played")
                .and_then(parse_u64_field)
                .unwrap_or(0);
            Some(SteamOwnedGame {
                app_id,
                name,
                playtime_forever_mins,
                playtime_2weeks_mins,
                rtime_last_played,
            })
        })
        .collect()
}

/// Parses `IPlayerService/GetOwnedGames/v1/` JSON.
pub fn parse_owned_games_json(json_str: &str) -> Result<Vec<SteamOwnedGame>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(games) = v
        .get("response")
        .and_then(|r| r.get("games"))
        .and_then(|g| g.as_array())
    else {
        return Ok(Vec::new());
    };
    Ok(parse_games_array(games))
}

/// Parses `IPlayerService/GetRecentlyPlayedGames/v1/` JSON.
pub fn parse_recent_games_json(json_str: &str) -> Result<Vec<SteamOwnedGame>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(games) = v
        .get("response")
        .and_then(|r| r.get("games"))
        .and_then(|g| g.as_array())
    else {
        return Ok(Vec::new());
    };
    Ok(parse_games_array(games))
}

/// Parses `ISteamNews/GetNewsForApp/v2/` JSON.
pub fn parse_news_for_app_json(json_str: &str) -> Result<Vec<SteamNewsItem>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(items) = v
        .get("appnews")
        .and_then(|a| a.get("newsitems"))
        .and_then(|n| n.as_array())
    else {
        return Ok(Vec::new());
    };
    Ok(items
        .iter()
        .map(|item| SteamNewsItem {
            gid: item
                .get("gid")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned(),
            title: item
                .get("title")
                .and_then(|s| s.as_str())
                .unwrap_or("Update")
                .to_owned(),
            url: item
                .get("url")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned(),
            author: item
                .get("author")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned(),
            contents: item
                .get("contents")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned(),
            date: item.get("date").and_then(parse_u64_field).unwrap_or(0),
        })
        .collect())
}

/// Parses `ISteamUserStats/GetPlayerAchievements/v1/` JSON into detailed achievement items.
pub fn parse_player_achievements_detailed_json(
    json_str: &str,
) -> Result<Vec<SteamAchievementItem>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(stats) = v.get("playerstats") else {
        return Ok(Vec::new());
    };
    if !stats
        .get("success")
        .and_then(|b| b.as_bool())
        .unwrap_or(false)
    {
        return Ok(Vec::new());
    }
    let Some(achievements) = stats.get("achievements").and_then(|a| a.as_array()) else {
        return Ok(Vec::new());
    };
    Ok(achievements
        .iter()
        .filter_map(|a| {
            let api_name = a.get("apiname").and_then(|s| s.as_str())?.to_owned();
            let name = a
                .get("name")
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(&api_name)
                .to_owned();
            let description = a
                .get("description")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned();
            let achieved = a.get("achieved").and_then(parse_u32_field) == Some(1);
            let unlock_time = a.get("unlocktime").and_then(parse_u64_field).unwrap_or(0);
            Some(SteamAchievementItem {
                api_name,
                name,
                description,
                achieved,
                unlock_time,
                icon_url: String::new(),
                icon_gray_url: String::new(),
            })
        })
        .collect())
}

/// Parses `IPlayerService/GetGameAchievements/v1/` JSON into schema items (names, descriptions, icons).
pub fn parse_game_achievements_schema_json(
    json_str: &str,
    app_id: u32,
) -> Result<Vec<SteamAchievementItem>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(achievements) = v
        .get("response")
        .and_then(|r| r.get("achievements"))
        .and_then(|a| a.as_array())
    else {
        return Ok(Vec::new());
    };
    Ok(achievements
        .iter()
        .filter_map(|a| {
            let api_name = a.get("internal_name").and_then(|s| s.as_str())?.to_owned();
            let name = a
                .get("localized_name")
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(&api_name)
                .to_owned();
            let description = a
                .get("localized_desc")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_owned();
            let icon = a.get("icon").and_then(|s| s.as_str()).unwrap_or("");
            let icon_gray = a.get("icon_gray").and_then(|s| s.as_str()).unwrap_or("");
            let icon_url = if icon.is_empty() {
                String::new()
            } else if icon.starts_with("http") {
                icon.to_owned()
            } else {
                format!(
                    "https://steamcdn-a.akamaihd.net/steamcommunity/public/images/apps/{app_id}/{icon}"
                )
            };
            let icon_gray_url = if icon_gray.is_empty() {
                icon_url.clone()
            } else if icon_gray.starts_with("http") {
                icon_gray.to_owned()
            } else {
                format!(
                    "https://steamcdn-a.akamaihd.net/steamcommunity/public/images/apps/{app_id}/{icon_gray}"
                )
            };
            Some(SteamAchievementItem {
                api_name,
                name,
                description,
                achieved: false,
                unlock_time: 0,
                icon_url,
                icon_gray_url,
            })
        })
        .collect())
}

fn extract_xml_tag(block: &str, tag: &str) -> String {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let Some(s) = block.find(&open) else {
        return String::new();
    };
    let rest = &block[s + open.len()..];
    let Some(e) = rest.find(&close) else {
        return String::new();
    };
    let raw = rest[..e].trim();
    raw.strip_prefix("<![CDATA[")
        .and_then(|r| r.strip_suffix("]]>"))
        .unwrap_or(raw)
        .trim()
        .to_owned()
}

/// Parses `steamcommunity.com/profiles/<id>/stats/<appid>/achievements/?xml=1` into detailed achievement items.
pub fn parse_achievements_xml(xml: &str) -> Vec<SteamAchievementItem> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<achievement ") {
        let after_tag = &rest[start..];
        let Some(tag_end) = after_tag.find('>') else {
            break;
        };
        let header = &after_tag[..tag_end];
        let achieved = header.contains("closed=\"1\"");
        let Some(close_pos) = after_tag.find("</achievement>") else {
            break;
        };
        let block = &after_tag[tag_end + 1..close_pos];
        let api_name = extract_xml_tag(block, "apiname");
        let name = extract_xml_tag(block, "name");
        let description = extract_xml_tag(block, "description");
        let icon_url = extract_xml_tag(block, "iconClosed");
        let icon_gray_url = extract_xml_tag(block, "iconOpen");
        let unlock_time = extract_xml_tag(block, "unlockTimestamp")
            .parse::<u64>()
            .unwrap_or(0);
        if !name.is_empty() || !api_name.is_empty() {
            out.push(SteamAchievementItem {
                api_name: if api_name.is_empty() {
                    name.clone()
                } else {
                    api_name.clone()
                },
                name: if name.is_empty() { api_name } else { name },
                description,
                achieved,
                unlock_time,
                icon_url,
                icon_gray_url,
            });
        }
        rest = &after_tag[close_pos + 14..];
    }
    out
}

/// Parses `store.steampowered.com/events/ajaxgetadjacentpartnerevents/` JSON into game events.
pub fn parse_partner_events_json(
    json_str: &str,
    default_app_id: u32,
) -> Result<Vec<SteamPartnerEvent>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(events) = v.get("events").and_then(|e| e.as_array()) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for ev in events {
        let gid = ev
            .get("gid")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_owned();
        if gid.is_empty() {
            continue;
        }
        let app_id = ev
            .get("appid")
            .and_then(parse_u32_field)
            .unwrap_or(default_app_id);
        let title = ev
            .get("event_name")
            .and_then(|s| s.as_str())
            .unwrap_or("Update")
            .to_owned();
        let date = ev
            .get("rtime32_start_time")
            .and_then(parse_u64_field)
            .unwrap_or(0);
        let clan_steamid = ev
            .get("clan_steamid")
            .and_then(parse_u64_field)
            .unwrap_or(0);
        let clan_account_id = (clan_steamid & 0xFFFF_FFFF) as u32;

        let mut subtitle = String::new();
        let mut image_url = None;
        if let Some(jsondata_str) = ev.get("jsondata").and_then(|s| s.as_str()) {
            if let Ok(jd) = serde_json::from_str::<Value>(jsondata_str) {
                if let Some(sub) = jd
                    .get("localized_subtitle")
                    .and_then(|a| a.as_array())
                    .and_then(|a| a.first())
                    .and_then(|s| s.as_str())
                {
                    subtitle = sub.to_owned();
                }
                let img_name = jd
                    .get("localized_title_image")
                    .and_then(|a| a.as_array())
                    .and_then(|a| a.first())
                    .and_then(|s| s.as_str())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        jd.get("localized_capsule_image")
                            .and_then(|a| a.as_array())
                            .and_then(|a| a.first())
                            .and_then(|s| s.as_str())
                            .filter(|s| !s.is_empty())
                    });
                if let (Some(img), true) = (img_name, clan_account_id > 0) {
                    image_url = Some(format!(
                        "https://clan.fastly.steamstatic.com/images/{clan_account_id}/{img}"
                    ));
                }
            }
        }
        let ann_gid = ev
            .get("announcement_body")
            .and_then(|b| b.get("gid"))
            .and_then(|s| s.as_str())
            .unwrap_or(&gid);
        let url = format!("https://store.steampowered.com/news/app/{app_id}/view/{ann_gid}");
        out.push(SteamPartnerEvent {
            gid,
            app_id,
            title,
            subtitle,
            date,
            url,
            image_url,
        });
    }
    Ok(out)
}
/// Parses `ISteamUserStats/GetPlayerAchievements/v1/` JSON.
pub fn parse_player_achievements_json(json_str: &str) -> Result<SteamAchievementProgress, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(stats) = v.get("playerstats") else {
        return Ok(SteamAchievementProgress::default());
    };
    if !stats
        .get("success")
        .and_then(|b| b.as_bool())
        .unwrap_or(false)
    {
        return Ok(SteamAchievementProgress::default());
    }
    let Some(achievements) = stats.get("achievements").and_then(|a| a.as_array()) else {
        return Ok(SteamAchievementProgress::default());
    };
    let total = achievements.len() as u32;
    let unlocked = achievements
        .iter()
        .filter(|a| a.get("achieved").and_then(parse_u32_field) == Some(1))
        .count() as u32;
    Ok(SteamAchievementProgress { unlocked, total })
}

fn curl_get(url: &str) -> Result<String, String> {
    let output = std::process::Command::new("curl")
        .args(["-sS", "--max-time", "10", url])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Fetches friend SteamID64s for `steam_id` using `access_token` with `IFriendsListService` and XML fallbacks.
pub fn fetch_friend_ids_live(access_token: &str, steam_id: u64) -> Result<Vec<u64>, String> {
    let friends_svc_url = format!(
        "https://api.steampowered.com/IFriendsListService/GetFriendsList/v1/?access_token={access_token}"
    );
    if let Ok(body) = curl_get(&friends_svc_url) {
        if let Ok(ids) = parse_friend_ids_json(&body) {
            if !ids.is_empty() {
                return Ok(ids);
            }
        }
    }

    let legacy_url = format!(
        "https://api.steampowered.com/ISteamUser/GetFriendList/v1/?access_token={access_token}&steamid={steam_id}&relationship=friend"
    );
    if let Ok(body) = curl_get(&legacy_url) {
        if let Ok(ids) = parse_friend_ids_json(&body) {
            if !ids.is_empty() {
                return Ok(ids);
            }
        }
    }

    let xml_url = format!("https://steamcommunity.com/profiles/{steam_id}/friends/?xml=1");
    let xml_body = curl_get(&xml_url)?;
    Ok(parse_friends_xml(&xml_body))
}

/// Fetches player summaries in chunks of 100.
pub fn fetch_player_summaries_live(
    access_token: &str,
    steam_ids: &[u64],
) -> Result<Vec<SteamPlayerSummary>, String> {
    let mut all = Vec::new();
    for chunk in steam_ids.chunks(100) {
        if chunk.is_empty() {
            continue;
        }
        let ids: Vec<String> = chunk.iter().map(u64::to_string).collect();
        let joined = ids.join(",");
        let url = format!(
            "https://api.steampowered.com/ISteamUserOAuth/GetUserSummaries/v1/?access_token={access_token}&steamids={joined}"
        );
        let body = curl_get(&url)?;
        all.extend(parse_player_summaries_json(&body)?);
    }
    Ok(all)
}

/// Fetches owned games with appinfo and free games for `steam_id`.
pub fn fetch_owned_games_live(
    access_token: &str,
    steam_id: u64,
) -> Result<Vec<SteamOwnedGame>, String> {
    let url = format!(
        "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?access_token={access_token}&steamid={steam_id}&include_appinfo=1&include_played_free_games=1"
    );
    let body = curl_get(&url)?;
    parse_owned_games_json(&body)
}

/// Fetches recently played games for `steam_id`.
pub fn fetch_recent_games_live(
    access_token: &str,
    steam_id: u64,
) -> Result<Vec<SteamOwnedGame>, String> {
    let url = format!(
        "https://api.steampowered.com/IPlayerService/GetRecentlyPlayedGames/v1/?access_token={access_token}&steamid={steam_id}"
    );
    let body = curl_get(&url)?;
    parse_recent_games_json(&body)
}

/// Fetches recent official community announcements for `app_id` (public endpoint, no token required).
pub fn fetch_news_for_app_live(app_id: u32, count: u32) -> Result<Vec<SteamNewsItem>, String> {
    let url = format!(
        "https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid={app_id}&count={count}&maxlength=400&feeds=steam_community_announcements"
    );
    let body = curl_get(&url)?;
    parse_news_for_app_json(&body)
}

/// Fetches official game events/announcements with cover artwork for `app_id`.
pub fn fetch_partner_events_live(
    app_id: u32,
    count: u32,
) -> Result<Vec<SteamPartnerEvent>, String> {
    let url = format!(
        "https://store.steampowered.com/events/ajaxgetadjacentpartnerevents/?appid={app_id}&count_before=0&count_after={count}"
    );
    let body = curl_get(&url)?;
    parse_partner_events_json(&body, app_id)
}

/// Fetches achievement unlock progress for `steam_id` and `app_id`.
pub fn fetch_player_achievements_live(
    access_token: &str,
    steam_id: u64,
    app_id: u32,
) -> Result<SteamAchievementProgress, String> {
    let url = format!(
        "https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v1/?access_token={access_token}&steamid={steam_id}&appid={app_id}"
    );
    let body = curl_get(&url)?;
    parse_player_achievements_json(&body)
}

/// Fetches detailed per-achievement list with icons, descriptions, and unlock timestamps.
pub fn fetch_game_achievements_live(
    access_token: &str,
    steam_id: u64,
    app_id: u32,
) -> Result<Vec<SteamAchievementItem>, String> {
    let player_url = format!(
        "https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v1/?access_token={access_token}&steamid={steam_id}&appid={app_id}&l=english"
    );
    let mut items = curl_get(&player_url)
        .ok()
        .and_then(|b| parse_player_achievements_detailed_json(&b).ok())
        .unwrap_or_default();

    let schema_url = format!(
        "https://api.steampowered.com/IPlayerService/GetGameAchievements/v1/?access_token={access_token}&appid={app_id}&language=english"
    );
    let schema = curl_get(&schema_url)
        .ok()
        .and_then(|b| parse_game_achievements_schema_json(&b, app_id).ok())
        .unwrap_or_default();

    if items.is_empty() {
        let xml_url = format!(
            "https://steamcommunity.com/profiles/{steam_id}/stats/{app_id}/achievements/?xml=1"
        );
        if let Ok(xml) = curl_get(&xml_url) {
            items = parse_achievements_xml(&xml);
        }
    }

    if items.is_empty() && !schema.is_empty() {
        items = schema;
    } else if !schema.is_empty() {
        for item in &mut items {
            if let Some(s) = schema.iter().find(|s| s.api_name == item.api_name) {
                if item.name == item.api_name && !s.name.is_empty() {
                    item.name = s.name.clone();
                }
                if item.description.is_empty() && !s.description.is_empty() {
                    item.description = s.description.clone();
                }
                if item.icon_url.is_empty() {
                    item.icon_url = s.icon_url.clone();
                }
                if item.icon_gray_url.is_empty() {
                    item.icon_gray_url = s.icon_gray_url.clone();
                }
            }
        }
    }

    items.sort_by(|a, b| {
        b.achieved
            .cmp(&a.achieved)
            .then_with(|| b.unlock_time.cmp(&a.unlock_time))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_friend_ids_and_empty_private_list() {
        let json = r#"{"friendslist":{"friends":[{"steamid":"76561198000000002","relationship":"friend"},{"steamid":"76561198000000003"}]}}"#;
        assert_eq!(
            parse_friend_ids_json(json).expect("parse"),
            vec![76561198000000002, 76561198000000003]
        );
        assert_eq!(
            parse_friend_ids_json("{}").expect("empty"),
            Vec::<u64>::new()
        );
    }

    #[test]
    fn parses_player_summaries() {
        let json = r#"{"response":{"players":[{"steamid":"76561198000000001","personaname":"dasher","avatarmedium":"https://example.com/a.jpg","personastate":1,"gameextrainfo":"Portal 2","gameid":"620"}]}}"#;
        let players = parse_player_summaries_json(json).expect("parse");
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].persona_name, "dasher");
        assert_eq!(players[0].persona_state, 1);
        assert_eq!(players[0].game_extra_info.as_deref(), Some("Portal 2"));
        assert_eq!(players[0].game_id, Some(620));

        let oauth_json = r#"{"players":[{"steamid":"76561198000000002","personaname":"player_two","avatarmedium":"https://example.com/b.jpg","personastate":0}]}"#;
        let oauth_players = parse_player_summaries_json(oauth_json).expect("oauth parse");
        assert_eq!(oauth_players.len(), 1);
        assert_eq!(oauth_players[0].persona_name, "player_two");
        assert_eq!(oauth_players[0].avatar_url, "https://example.com/b.jpg");
    }

    #[test]
    fn parses_owned_and_recent_games() {
        let json = r#"{"response":{"game_count":1,"games":[{"appid":620,"name":"Portal 2","playtime_forever":125,"playtime_2weeks":30,"rtime_last_played":1700000000}]}}"#;
        let owned = parse_owned_games_json(json).expect("owned");
        assert_eq!(owned.len(), 1);
        assert_eq!(owned[0].app_id, 620);
        assert_eq!(owned[0].playtime_forever_mins, 125);
        let recent = parse_recent_games_json(json).expect("recent");
        assert_eq!(recent, owned);
        assert_eq!(
            parse_owned_games_json(r#"{"response":{}}"#).expect("empty"),
            vec![]
        );
    }

    #[test]
    fn parses_news_for_app() {
        let json = r#"{"appnews":{"appid":620,"newsitems":[{"gid":"1","title":"Patch 1.2","url":"https://store.steampowered.com/news/1","author":"Valve","contents":"Bug fixes","date":1700000000}]}}"#;
        let items = parse_news_for_app_json(json).expect("news");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Patch 1.2");
        assert_eq!(items[0].author, "Valve");
    }

    #[test]
    fn parses_player_achievements() {
        let json = r#"{"playerstats":{"steamID":"76561198000000001","gameName":"Portal 2","achievements":[{"apiname":"A1","achieved":1},{"apiname":"A2","achieved":0},{"apiname":"A3","achieved":1}],"success":true}}"#;
        let prog = parse_player_achievements_json(json).expect("achievements");
        assert_eq!(
            prog,
            SteamAchievementProgress {
                unlocked: 2,
                total: 3
            }
        );

        let priv_json = r#"{"playerstats":{"error":"Profile is not public","success":false}}"#;
        assert_eq!(
            parse_player_achievements_json(priv_json).expect("private"),
            SteamAchievementProgress::default()
        );
    }

    #[test]
    fn parses_friends_service_and_xml_and_partner_events() {
        let svc_json = r#"{"response":{"friends":[{"ulfriendid":"76561198000000010"},{"ulfriendid":76561198000000011}]}}"#;
        assert_eq!(
            parse_friend_ids_json(svc_json).expect("svc"),
            vec![76561198000000010, 76561198000000011]
        );
        let xml =
            "<friendsList><friends><friend>76561198000000012</friend></friends></friendsList>";
        assert_eq!(parse_friends_xml(xml), vec![76561198000000012]);

        let ach_xml = r#"<playerstats><achievements><achievement closed="1"><iconClosed>https://example.com/a.jpg</iconClosed><iconOpen>https://example.com/b.jpg</iconOpen><name><![CDATA[First Step]]></name><apiname>ACH_1</apiname><description><![CDATA[Start the game]]></description><unlockTimestamp>1700000000</unlockTimestamp></achievement></achievements></playerstats>"#;
        let achs = parse_achievements_xml(ach_xml);
        assert_eq!(achs.len(), 1);
        assert!(achs[0].achieved);
        assert_eq!(achs[0].name, "First Step");
        assert_eq!(achs[0].icon_url, "https://example.com/a.jpg");

        let ev_json = r#"{"success":1,"events":[{"gid":"999","appid":1794680,"event_name":"FINAL UPDATE","clan_steamid":"103582791471086789","rtime32_start_time":1797343560,"jsondata":"{\"localized_subtitle\":[\"Anniversary\"],\"localized_title_image\":[\"abc.png\"]}","announcement_body":{"gid":"888"}}]}"#;
        let evs = parse_partner_events_json(ev_json, 1794680).expect("events");
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].title, "FINAL UPDATE");
        assert_eq!(
            evs[0].url,
            "https://store.steampowered.com/news/app/1794680/view/888"
        );
        assert!(evs[0]
            .image_url
            .as_deref()
            .is_some_and(|u| u.ends_with("/abc.png")));
    }
}
