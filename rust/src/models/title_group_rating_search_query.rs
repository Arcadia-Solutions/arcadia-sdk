use crate::models;
use serde::{Deserialize, Serialize};

/// Query of the paginated ratings of a title group whose rating is within `minimum_rating..=maximum_rating` and whose comment contains `content` (case insensitive, empty matches every rating).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupRatingSearchQuery {
    pub content: String,
    pub maximum_rating: i32,
    pub minimum_rating: i32,
    pub order_by_column: models::TitleGroupRatingSearchOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
    pub title_group_id: i32,
}
