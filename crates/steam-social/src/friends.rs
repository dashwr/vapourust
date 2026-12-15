use serde::{Deserialize, Serialize};

/// Online presence status for the local user or a Steam friend.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PersonaState {
    /// Available and active on Steam.
    Online,
    /// Idle or temporarily away.
    Away,
    /// Online but appearing offline to others.
    Invisible,
    /// Signed out or disconnected.
    #[default]
    Offline,
    /// Currently running a Steam application.
    InGame {
        /// Steam application ID.
        app_id: u32,
        /// Display name of the running game.
        game_name: String,
    },
}

/// Profile and live presence metadata for a single Steam friend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendProfile {
    /// 64-bit Steam ID of the friend.
    pub steam_id: u64,
    /// Public Steam persona name.
    pub persona_name: String,
    /// Optional local nickname assigned by the user.
    pub nickname: Option<String>,
    /// Current presence state.
    pub state: PersonaState,
    /// Whether the friend is pinned in the favorites group.
    pub favorite: bool,
}

impl FriendProfile {
    /// Formats the display label, optionally appending a non-empty nickname.
    pub fn display_name(&self, append_nicknames: bool) -> String {
        let nick = append_nicknames
            .then_some(self.nickname.as_deref())
            .flatten()
            .map(str::trim)
            .filter(|n| !n.is_empty());

        match nick {
            Some(nick) => format!("{} ({})", self.persona_name, nick),
            None => self.persona_name.clone(),
        }
    }
}

/// Local user presence and friends roster snapshot.
#[derive(Debug, Clone, Default)]
pub struct FriendsRoster {
    /// Current persona name of the signed-in user.
    pub my_persona_name: String,
    /// Current presence state of the signed-in user.
    pub my_state: PersonaState,
    /// Known friends in the user's roster.
    pub friends: Vec<FriendProfile>,
}

impl FriendsRoster {
    /// Builds a sanitized offline fixture roster for local previews and tests.
    pub fn sanitized_demo() -> Self {
        Self {
            my_persona_name: "dasher".to_string(),
            my_state: PersonaState::Online,
            friends: vec![
                FriendProfile {
                    steam_id: 76561198000000001,
                    persona_name: "Friend 1".to_string(),
                    nickname: Some("Squad".to_string()),
                    state: PersonaState::InGame {
                        app_id: 440,
                        game_name: "Team Fortress 2".to_string(),
                    },
                    favorite: true,
                },
                FriendProfile {
                    steam_id: 76561198000000002,
                    persona_name: "Friend 2".to_string(),
                    nickname: None,
                    state: PersonaState::Online,
                    favorite: false,
                },
                FriendProfile {
                    steam_id: 76561198000000003,
                    persona_name: "Friend 3".to_string(),
                    nickname: Some("Co-op".to_string()),
                    state: PersonaState::Away,
                    favorite: false,
                },
            ],
        }
    }

    /// Filters friends whose persona name or nickname contains `query` (case-insensitive).
    pub fn filter_by_query(&self, query: &str) -> Vec<&FriendProfile> {
        let needle = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return self.friends.iter().collect();
        }

        self.friends
            .iter()
            .filter(|friend| {
                friend.persona_name.to_ascii_lowercase().contains(&needle)
                    || friend
                        .nickname
                        .as_deref()
                        .is_some_and(|nick| nick.to_ascii_lowercase().contains(&needle))
            })
            .collect()
    }

    /// Updates the local user's persona name.
    pub fn set_my_persona_name(&mut self, name: impl Into<String>) {
        self.my_persona_name = name.into();
    }

    /// Applies a live presence state update to the matching friend if present.
    pub fn apply_presence_update(&mut self, steam_id: u64, state: PersonaState) {
        if let Some(friend) = self
            .friends
            .iter_mut()
            .find(|friend| friend.steam_id == steam_id)
        {
            friend.state = state;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_name_respects_append_nicknames_flag() {
        let with_nick = FriendProfile {
            steam_id: 76561198000000001,
            persona_name: "Friend 1".to_string(),
            nickname: Some("Nick".to_string()),
            state: PersonaState::Online,
            favorite: false,
        };
        assert_eq!(with_nick.display_name(true), "Friend 1 (Nick)");
        assert_eq!(with_nick.display_name(false), "Friend 1");

        let without_nick = FriendProfile {
            steam_id: 76561198000000002,
            persona_name: "Friend 2".to_string(),
            nickname: None,
            state: PersonaState::Offline,
            favorite: false,
        };
        assert_eq!(without_nick.display_name(true), "Friend 2");

        let blank_nick = FriendProfile {
            steam_id: 76561198000000003,
            persona_name: "Friend 3".to_string(),
            nickname: Some("   ".to_string()),
            state: PersonaState::Away,
            favorite: false,
        };
        assert_eq!(blank_nick.display_name(true), "Friend 3");
    }

    #[test]
    fn filter_by_query_matches_persona_and_nickname_case_insensitively() {
        let roster = FriendsRoster::sanitized_demo();

        assert_eq!(roster.filter_by_query("").len(), 3);
        assert_eq!(roster.filter_by_query("   ").len(), 3);

        let by_name = roster.filter_by_query("friend 2");
        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name[0].persona_name, "Friend 2");

        let by_nick = roster.filter_by_query("SQUAD");
        assert_eq!(by_nick.len(), 1);
        assert_eq!(by_nick[0].persona_name, "Friend 1");

        assert!(roster.filter_by_query("nonexistent").is_empty());
    }

    #[test]
    fn set_my_persona_name_updates_local_name() {
        let mut roster = FriendsRoster::sanitized_demo();
        assert_eq!(roster.my_persona_name, "dasher");

        roster.set_my_persona_name("dasher_alt");
        assert_eq!(roster.my_persona_name, "dasher_alt");
    }

    #[test]
    fn apply_presence_update_updates_matching_friend_only() {
        let mut roster = FriendsRoster::sanitized_demo();

        roster.apply_presence_update(
            76561198000000002,
            PersonaState::InGame {
                app_id: 620,
                game_name: "Portal 2".to_string(),
            },
        );
        assert_eq!(
            roster.friends[1].state,
            PersonaState::InGame {
                app_id: 620,
                game_name: "Portal 2".to_string(),
            }
        );
        assert_eq!(roster.friends[2].state, PersonaState::Away);

        roster.apply_presence_update(99999999999999999, PersonaState::Offline);
        assert!(roster.friends[0].favorite);
        assert_eq!(roster.friends[2].state, PersonaState::Away);
    }
}
