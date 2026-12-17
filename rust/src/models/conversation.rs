use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Conversation {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub locked: bool,
    pub receiver_id: i32,
    pub receiver_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub sender_id: i32,
    pub sender_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub subject: String,
}
