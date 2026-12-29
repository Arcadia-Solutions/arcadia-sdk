use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateArtistAffiliation201Response {
    pub data: Vec<models::AffiliatedArtistHierarchy>,
    pub side_effects: Vec<models::SideEffect>,
}
