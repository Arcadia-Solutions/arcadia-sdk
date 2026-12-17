use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FillTorrentRequest200Response {
    pub data: models::TorrentRequestFillResponse,
    pub side_effects: Vec<models::SideEffect>,
}
