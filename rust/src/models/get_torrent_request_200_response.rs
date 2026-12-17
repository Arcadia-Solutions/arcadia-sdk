use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTorrentRequest200Response {
    pub data: models::TorrentRequestAndAssociatedData,
    pub side_effects: Vec<models::SideEffect>,
}
