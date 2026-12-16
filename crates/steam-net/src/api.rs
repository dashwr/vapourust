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

fn parse_u64_field(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
}

fn parse_u32_field(v: &Value) -> Option<u32> {
    parse_u64_field(v).and_then(|n| u32::try_from(n).ok())
}

/// Parses `ISteamUser/GetFriendList/v1/` JSON into friend SteamID64s.
pub fn parse_friend_ids_json(json_str: &str) -> Result<Vec<u64>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(friends) = v
        .get("friendslist")
        .and_then(|fl| fl.get("friends"))
        .and_then(|f| f.as_array())
    else {
        return Ok(Vec::new());
    };
    Ok(friends
        .iter()
        .filter_map(|item| item.get("steamid").and_then(parse_u64_field))
        .collect())
}

/// Parses `ISteamUser/GetPlayerSummaries/v2/` JSON.
pub fn parse_player_summaries_json(json_str: &str) -> Result<Vec<SteamPlayerSummary>, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let players = v
        .get("response")
        .and_then(|r| r.get("players"))
        .and_then(|p| p.as_array())
        .ok_or_else(|| "missing response.players array".to_owned())?;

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

/// Fetches friend SteamID64s for `steam_id` using `access_token`.
pub fn fetch_friend_ids_live(access_token: &str, steam_id: u64) -> Result<Vec<u64>, String> {
    let url = format!(
        "https://api.steampowered.com/ISteamUser/GetFriendList/v1/?access_token={access_token}&steamid={steam_id}&relationship=friend"
    );
    let body = curl_get(&url)?;
    parse_friend_ids_json(&body)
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
            "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/?access_token={access_token}&steamids={joined}"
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

/// Fetches recent news items for `app_id` (public endpoint, no token required).
pub fn fetch_news_for_app_live(app_id: u32, count: u32) -> Result<Vec<SteamNewsItem>, String> {
    let url = format!(
        "https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid={app_id}&count={count}&maxlength=400"
    );
    let body = curl_get(&url)?;
    parse_news_for_app_json(&body)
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
}
