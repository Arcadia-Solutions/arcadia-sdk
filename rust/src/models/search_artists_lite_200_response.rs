use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchArtistsLite200Response {
    pub data: Vec<models::ArtistLite>,
    pub side_effects: Vec<models::SideEffect>,
}
