use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExternalDbData {
    pub affiliated_artists: Vec<models::AffiliatedArtistHierarchy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group: Option<models::UserCreatedEditionGroup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_title_group_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group: Option<models::UserCreatedTitleGroup>,
}
