use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetArtist200Response {
    pub data: models::ArtistEnriched,
    pub side_effects: Vec<models::SideEffect>,
}
