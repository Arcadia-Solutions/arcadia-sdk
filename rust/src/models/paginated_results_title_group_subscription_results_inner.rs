use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTitleGroupSubscriptionResultsInner {
    pub affiliated_artists: Vec<models::AffiliatedArtistLite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<models::TitleGroupCategory>,
    pub content_type: models::ContentType,
    pub covers: Vec<String>,
    pub edition_groups: Vec<models::EditionGroupHierarchyLite>,
    pub id: i32,
    pub name: String,
    pub original_release_date: Option<chrono::NaiveDate>,
    pub original_release_date_only_year_known: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<models::Platform>,
    /// the collected ratings of the title group on external websites
    pub public_ratings: Vec<models::PublicRating>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<models::SeriesLite>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_rating_average: Option<f32>,
    pub user_rating_count: i32,
    pub subscribed_at: chrono::DateTime<chrono::FixedOffset>,
}
