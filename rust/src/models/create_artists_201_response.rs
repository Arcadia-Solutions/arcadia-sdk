use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateArtists201Response {
    pub data: Vec<models::Artist>,
    pub side_effects: Vec<models::SideEffect>,
}
