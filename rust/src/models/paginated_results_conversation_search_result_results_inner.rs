use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsConversationSearchResultResultsInner {
    pub conversation_created_at: chrono::DateTime<chrono::FixedOffset>,
    pub conversation_id: i64,
    pub correspondent_banned: bool,
    pub correspondent_id: i32,
    pub correspondent_username: String,
    pub correspondent_warned: bool,
    pub last_message_created_at: chrono::DateTime<chrono::FixedOffset>,
    pub last_message_created_by_id: i32,
    pub last_message_created_by_username: String,
    pub locked: bool,
    pub messages_amount: i64,
    pub receiver_banned: bool,
    pub receiver_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_last_seen_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub receiver_username: String,
    pub receiver_warned: bool,
    pub sender_banned: bool,
    pub sender_id: i32,
    pub sender_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub sender_username: String,
    pub sender_warned: bool,
    pub subject: String,
}
