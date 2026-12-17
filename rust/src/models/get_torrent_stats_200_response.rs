use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTorrentStats200Response {
    pub data: models::TorrentStatsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
