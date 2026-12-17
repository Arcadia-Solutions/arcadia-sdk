use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditArtist200Response {
    pub data: models::Artist,
    pub side_effects: Vec<models::SideEffect>,
}
