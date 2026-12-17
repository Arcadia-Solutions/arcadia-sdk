use serde::{Deserialize, Serialize};

/// The icon displayed next to the ratings greater than or equal to `minimum_rating`, up to the next threshold.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RatingIcon {
    pub icon_url: String,
    pub minimum_rating: i32,
}
