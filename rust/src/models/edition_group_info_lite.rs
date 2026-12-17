use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditionGroupInfoLite {
    pub details: models::EditionGroupDetails,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distributor: Option<String>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub release_date: Option<chrono::NaiveDate>,
    pub release_date_only_year_known: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<models::Source>,
}
