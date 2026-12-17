use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConversationHierarchy {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub locked: bool,
    pub messages: Vec<models::ConversationMessageHierarchy>,
    pub receiver: models::UserLiteAvatar,
    pub receiver_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub sender: models::UserLiteAvatar,
    pub sender_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub subject: String,
}
