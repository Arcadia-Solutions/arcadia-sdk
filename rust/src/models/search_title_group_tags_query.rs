use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupTagsQuery {
    pub name: String,
    pub order_by_column: models::TitleGroupTagSearchOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
    /// when true, the deleted tags are returned alongside the live ones
    pub show_deleted: bool,
}
