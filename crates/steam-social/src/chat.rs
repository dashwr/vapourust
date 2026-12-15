//! Friends chat threads, rich attachments, and offline message queueing.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Structured attachment carried by a Steam chat message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatAttachment {
    /// Local or cached image attachment, optionally marked as a spoiler.
    Image {
        /// Path to the attached image file.
        path: PathBuf,
        /// Whether the image preview should be hidden behind a spoiler overlay.
        spoiler: bool,
    },
    /// In-game screenshot attachment associated with an app ID.
    Screenshot {
        /// Path to the screenshot image file.
        path: PathBuf,
        /// Steam application ID where the screenshot was captured.
        app_id: u32,
        /// Whether the screenshot preview should be hidden behind a spoiler overlay.
        spoiler: bool,
    },
    /// Steam trade offer URL shared in chat.
    TradeOfferUrl(String),
    /// Generic web link shared in chat.
    Link(String),
}

/// Single message within a friend chat thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Display name of the message sender.
    pub sender: String,
    /// Message text payload.
    pub body: String,
    /// Optional structured attachment accompanying the message.
    pub attachment: Option<ChatAttachment>,
    /// Whether the message is queued locally while offline.
    pub queued_offline: bool,
}

/// In-memory chat thread store and offline outbound message queue.
#[derive(Debug, Clone, Default)]
pub struct ChatEngine {
    /// Chat message history grouped by friend 64-bit Steam ID.
    pub threads: HashMap<u64, Vec<ChatMessage>>,
    /// Outbound messages queued while offline, paired with target Steam ID.
    pub offline_queue: Vec<(u64, ChatMessage)>,
}

impl ChatEngine {
    /// Builds a sanitized offline demo chat state using fixture personas (`dasher`, `Friend 1..N`).
    pub fn sanitized_demo() -> Self {
        let mut engine = Self::default();
        let friend_one = 76_561_198_000_000_001;
        let friend_two = 76_561_198_000_000_002;
        let trade_url =
            "https://steamcommunity.com/tradeoffer/new/?partner=100000002&token=demo1234";

        engine.send_message(friend_one, "Friend 1", "Ready for co-op later?", None);
        engine.send_message(
            friend_one,
            "dasher",
            "Yes, finishing shader compilation now.",
            None,
        );
        engine.send_message(
            friend_one,
            "Friend 1",
            "Last match screenshot from earlier.",
            Some(ChatAttachment::Screenshot {
                path: PathBuf::from("fixtures/screenshots/friend-1-run.png"),
                app_id: 730,
                spoiler: false,
            }),
        );

        engine.send_message(
            friend_two,
            "Friend 2",
            "Trade link for the spare cards.",
            Some(ChatAttachment::TradeOfferUrl(String::from(trade_url))),
        );
        engine.send_message(friend_two, "dasher", "Thanks, checking it now.", None);

        engine
    }

    /// Returns the ordered messages for `steam_id`, or an empty slice if no thread exists.
    pub fn messages_for(&self, steam_id: u64) -> &[ChatMessage] {
        self.threads.get(&steam_id).map_or(&[], Vec::as_slice)
    }

    /// Appends a delivered message to the thread for `steam_id`.
    pub fn send_message(
        &mut self,
        steam_id: u64,
        sender: impl Into<String>,
        body: impl Into<String>,
        attachment: Option<ChatAttachment>,
    ) {
        let message = ChatMessage {
            sender: sender.into(),
            body: body.into(),
            attachment,
            queued_offline: false,
        };
        self.threads.entry(steam_id).or_default().push(message);
    }

    /// Queues an outbound message for `steam_id` while offline.
    pub fn queue_offline_message(
        &mut self,
        steam_id: u64,
        sender: impl Into<String>,
        body: impl Into<String>,
        attachment: Option<ChatAttachment>,
    ) {
        let message = ChatMessage {
            sender: sender.into(),
            body: body.into(),
            attachment,
            queued_offline: true,
        };
        self.offline_queue.push((steam_id, message));
    }

    /// Moves all queued offline messages into their target threads and returns the flushed count.
    pub fn flush_offline_queue(&mut self) -> usize {
        let flushed = self.offline_queue.len();
        for (steam_id, mut message) in self.offline_queue.drain(..) {
            message.queued_offline = false;
            self.threads.entry(steam_id).or_default().push(message);
        }
        if flushed > 0 {
            tracing::debug!(flushed, "flushed offline chat queue");
        }
        flushed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_message_appends_to_thread() {
        let mut engine = ChatEngine::default();
        let friend_one = 76_561_198_000_000_001;

        assert!(engine.messages_for(friend_one).is_empty());

        engine.send_message(friend_one, "dasher", "Hello Friend 1", None);
        engine.send_message(
            friend_one,
            "Friend 1",
            "Check this link",
            Some(ChatAttachment::Link(String::from(
                "https://example.invalid/guide",
            ))),
        );

        let messages = engine.messages_for(friend_one);
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].sender, "dasher");
        assert_eq!(messages[0].body, "Hello Friend 1");
        assert_eq!(messages[0].attachment, None);
        assert!(!messages[0].queued_offline);

        assert_eq!(messages[1].sender, "Friend 1");
        assert_eq!(
            messages[1].attachment,
            Some(ChatAttachment::Link(String::from(
                "https://example.invalid/guide",
            )))
        );
        assert!(!messages[1].queued_offline);
        assert!(engine.offline_queue.is_empty());
    }

    #[test]
    fn queue_offline_message_and_flush_offline_queue() {
        let mut engine = ChatEngine::default();
        let friend_one = 76_561_198_000_000_001;
        let friend_two = 76_561_198_000_000_002;

        engine.queue_offline_message(friend_one, "dasher", "Offline message 1", None);
        engine.queue_offline_message(
            friend_one,
            "dasher",
            "Offline spoiler image",
            Some(ChatAttachment::Image {
                path: PathBuf::from("fixtures/images/boss.png"),
                spoiler: true,
            }),
        );
        engine.queue_offline_message(friend_two, "dasher", "Ping Friend 2", None);

        assert_eq!(engine.offline_queue.len(), 3);
        assert!(engine
            .offline_queue
            .iter()
            .all(|(_, msg)| msg.queued_offline));
        assert!(engine.messages_for(friend_one).is_empty());
        assert!(engine.messages_for(friend_two).is_empty());

        let flushed = engine.flush_offline_queue();
        assert_eq!(flushed, 3);
        assert!(engine.offline_queue.is_empty());

        let friend_one_msgs = engine.messages_for(friend_one);
        assert_eq!(friend_one_msgs.len(), 2);
        assert_eq!(friend_one_msgs[0].body, "Offline message 1");
        assert!(!friend_one_msgs[0].queued_offline);
        assert_eq!(friend_one_msgs[1].body, "Offline spoiler image");
        assert!(!friend_one_msgs[1].queued_offline);

        let friend_two_msgs = engine.messages_for(friend_two);
        assert_eq!(friend_two_msgs.len(), 1);
        assert_eq!(friend_two_msgs[0].body, "Ping Friend 2");
        assert!(!friend_two_msgs[0].queued_offline);

        assert_eq!(engine.flush_offline_queue(), 0);
    }

    #[test]
    fn sanitized_demo_contains_fixture_threads() {
        let engine = ChatEngine::sanitized_demo();
        assert_eq!(engine.messages_for(76_561_198_000_000_001).len(), 3);
        assert_eq!(engine.messages_for(76_561_198_000_000_002).len(), 2);
        assert!(engine.offline_queue.is_empty());
    }

    #[test]
    fn serde_json_roundtrip_with_attachments() {
        let samples = [
            ChatMessage {
                sender: String::from("dasher"),
                body: String::from("Spoiler image"),
                attachment: Some(ChatAttachment::Image {
                    path: PathBuf::from("fixtures/images/spoiler.png"),
                    spoiler: true,
                }),
                queued_offline: true,
            },
            ChatMessage {
                sender: String::from("Friend 1"),
                body: String::from("Ending screenshot"),
                attachment: Some(ChatAttachment::Screenshot {
                    path: PathBuf::from("fixtures/screenshots/ending.png"),
                    app_id: 730,
                    spoiler: true,
                }),
                queued_offline: false,
            },
            ChatMessage {
                sender: String::from("Friend 2"),
                body: String::from("Trade offer"),
                attachment: Some(ChatAttachment::TradeOfferUrl(String::from(
                    "https://steamcommunity.com/tradeoffer/new/?partner=100000002&token=demo",
                ))),
                queued_offline: false,
            },
            ChatMessage {
                sender: String::from("dasher"),
                body: String::from("Patch notes"),
                attachment: Some(ChatAttachment::Link(String::from(
                    "https://example.invalid/patch-notes",
                ))),
                queued_offline: false,
            },
        ];

        for message in samples {
            let encoded = serde_json::to_string(&message).expect("serialize ChatMessage");
            let decoded: ChatMessage =
                serde_json::from_str(&encoded).expect("deserialize ChatMessage");
            assert_eq!(decoded, message);
        }
    }
}
