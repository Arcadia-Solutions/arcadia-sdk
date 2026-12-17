use crate::models;
use serde::{Deserialize, Serialize};

/// counts the ratings between minimum_rating and maximum_rating (inclusive) given to title groups matching the search
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserBadgeCriteriaOneOf5 {
    pub maximum_rating: i32,
    pub minimum_rating: i32,
    pub minimum_rating_amount: i64,
    pub search: models::TorrentSearch,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "title_group_ratings")]
    TitleGroupRatings,
}
