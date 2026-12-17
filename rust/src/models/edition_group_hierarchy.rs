use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditionGroupHierarchy {
    pub covers: Vec<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub details: models::EditionGroupDetails,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distributor: Option<String>,
    pub external_links: Vec<String>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub release_date: Option<chrono::NaiveDate>,
    pub release_date_only_year_known: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<models::Source>,
    pub title_group_id: i32,
    pub torrents: Vec<models::TorrentHierarchy>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
