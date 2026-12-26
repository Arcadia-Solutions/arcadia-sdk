use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConversationHierarchy {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub locked: bool,
    pub messages: Vec<models::ConversationMessageHierarchy>,
    pub receiver: models::UserLiteAvatar,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_deleted_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub receiver_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub sender: models::UserLiteAvatar,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_deleted_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub sender_last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub subject: String,
}
