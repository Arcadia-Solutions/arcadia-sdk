use crate::models;
use serde::{Deserialize, Serialize};

/// Query of the paginated ratings of every title group, optionally only the ones written by `user_id`, filtered like [`TitleGroupRatingSearchQuery`] (no `content` matches every rating).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteWideTitleGroupRatingSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    pub maximum_rating: i32,
    pub minimum_rating: i32,
    pub order_by_column: models::TitleGroupRatingSearchOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i32>,
}
