use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUsersQuery {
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
    pub order_by: models::UserSearchOrderBy,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
}
