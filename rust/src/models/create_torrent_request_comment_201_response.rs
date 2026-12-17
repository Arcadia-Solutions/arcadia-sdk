use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTorrentRequestComment201Response {
    pub data: models::TorrentRequestComment,
    pub side_effects: Vec<models::SideEffect>,
}
