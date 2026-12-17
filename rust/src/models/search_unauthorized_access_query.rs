use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUnauthorizedAccessQuery {
    pub from_date: chrono::DateTime<chrono::FixedOffset>,
    pub page: i64,
    pub page_size: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission: Option<models::UserPermission>,
    pub sort_by_column: models::UnauthorizedAccessSortByColumn,
    pub sort_by_direction: models::OrderByDirection,
    pub to_date: chrono::DateTime<chrono::FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i32>,
}
