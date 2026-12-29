use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTorrentRequest201Response {
    pub data: models::TorrentRequest,
    pub side_effects: Vec<models::SideEffect>,
}
