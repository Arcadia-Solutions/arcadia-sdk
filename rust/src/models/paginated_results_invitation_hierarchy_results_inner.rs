use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsInvitationHierarchyResultsInner {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub expires_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub invitation_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter_notes: Option<String>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver: Option<models::UserLiteAvatar>,
    pub receiver_email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<models::UserLiteAvatar>,
    pub sender_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_application_id: Option<i64>,
}
