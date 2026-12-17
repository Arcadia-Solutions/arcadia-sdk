use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditTorrent200Response {
    pub data: models::Torrent,
    pub side_effects: Vec<models::SideEffect>,
}
