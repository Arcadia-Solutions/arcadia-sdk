use crate::models;
use serde::{Deserialize, Serialize};

/// the invitation through which a user joined, as shown on their profile
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InviteInfo {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub expires_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter_notes: Option<String>,
    pub message: String,
    pub receiver_email: String,
    pub sender: models::UserLite,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_application: Option<models::UserApplication>,
}
