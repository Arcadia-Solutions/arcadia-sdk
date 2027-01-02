use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<models::TitleGroupCategory>,
    pub content_type: models::ContentType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_from: Option<String>,
    pub covers: Vec<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub description: String,
    pub external_links: Vec<String>,
    pub id: i32,
    /// the links of the master group, shared with its other title groups
    pub master_group_external_links: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub master_group_id: Option<i32>,
    pub name: String,
    pub name_aliases: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_language: Option<models::Language>,
    pub original_release_date: Option<chrono::NaiveDate>,
    pub original_release_date_only_year_known: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<models::Platform>,
    /// the collected ratings of the title group on external websites
    pub public_ratings: Vec<models::PublicRating>,
    pub screenshots: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
    pub tags: Vec<String>,
    pub trailers: Vec<String>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    /// mean of the ratings of the title group, None when there is none
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_rating_average: Option<f32>,
    pub user_rating_count: i32,
}
