use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SentInvitation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inviter_notes: Option<String>,
    pub message: String,
    pub receiver_email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_application_id: Option<i64>,
}
