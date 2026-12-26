use crate::models;
use serde::{Deserialize, Serialize};

/// A gift to send to every user matching the search filter. The amounts are what each of them receives.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MassGiftRequest {
    pub hide_banned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<models::UserPermission>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions_match: Option<models::UserPermissionMatchMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_after: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_before: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    pub bonus_points: i64,
    pub freeleech_tokens: i32,
    pub message: String,
}
