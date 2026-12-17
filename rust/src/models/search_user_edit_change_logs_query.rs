use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUserEditChangeLogsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    pub page: i64,
    pub page_size: i64,
    pub sort_by_column: models::UserEditChangeLogSortByColumn,
    pub sort_by_direction: models::OrderByDirection,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i32>,
}
