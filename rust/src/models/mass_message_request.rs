use crate::models;
use serde::{Deserialize, Serialize};

/// A private message to send to every user matching the search filter.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MassMessageRequest {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<models::UserPermission>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions_match: Option<models::UserPermissionMatchMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_after: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_before: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}
