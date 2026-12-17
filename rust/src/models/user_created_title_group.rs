use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTitleGroup {
    pub affiliated_artists: Vec<models::UserCreatedAffiliatedArtist>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<models::TitleGroupCategory>,
    pub content_type: models::ContentType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_from: Option<String>,
    pub covers: Vec<String>,
    pub description: String,
    pub external_links: Vec<String>,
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
    pub screenshots: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
    pub tags: Vec<String>,
    pub trailers: Vec<String>,
}
