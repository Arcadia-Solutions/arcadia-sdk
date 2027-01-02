use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExternalDbData {
    pub affiliated_artists: Vec<models::AffiliatedArtistHierarchy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group: Option<models::UserCreatedEditionGroup>,
    /// The title group already having the link. When `title_group` is given as well, the link is one shared by its master group, so the title can still be uploaded for another platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_title_group_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group: Option<models::UserCreatedTitleGroup>,
}
