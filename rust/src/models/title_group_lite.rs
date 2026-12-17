use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupLite {
    pub content_type: models::ContentType,
    pub covers: Vec<String>,
    pub edition_groups: Vec<models::EditionGroupInfoLite>,
    pub id: i32,
    pub name: String,
    pub original_release_date: Option<chrono::NaiveDate>,
    pub original_release_date_only_year_known: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<models::Platform>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<models::SeriesLite>,
}
