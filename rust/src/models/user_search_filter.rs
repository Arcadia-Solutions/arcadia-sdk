use crate::models;
use serde::{Deserialize, Serialize};

/// The criteria selecting users, shared by the user search and the actions applied to every user matching it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserSearchFilter {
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
}
