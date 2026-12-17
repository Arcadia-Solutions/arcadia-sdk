use serde::{Deserialize, Serialize};

/// A title group's rating on an external website, on the scale of that website.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicRating {
    pub collected_at: chrono::DateTime<chrono::FixedOffset>,
    pub external_link: String,
    /// the average rating, on the scale of the website
    pub rating: f64,
    pub votes: i64,
}
