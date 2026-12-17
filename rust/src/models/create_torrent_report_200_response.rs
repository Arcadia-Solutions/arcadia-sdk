use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTorrentReport200Response {
    pub data: models::TorrentReport,
    pub side_effects: Vec<models::SideEffect>,
}
