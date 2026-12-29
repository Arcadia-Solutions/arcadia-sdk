use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTorrentRequestVote201Response {
    pub data: models::TorrentRequestVote,
    pub side_effects: Vec<models::SideEffect>,
}
