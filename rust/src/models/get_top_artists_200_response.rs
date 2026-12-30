use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTopArtists200Response {
    pub data: Vec<models::TopArtist>,
    pub side_effects: Vec<models::SideEffect>,
}
