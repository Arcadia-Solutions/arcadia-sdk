use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedEditionGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_format: Option<models::BookFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalogue_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isbn_13: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_label: Option<String>,
    pub covers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distributor: Option<String>,
    pub external_links: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub release_date: Option<chrono::NaiveDate>,
    pub release_date_only_year_known: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<models::Source>,
    pub title_group_id: i32,
}
