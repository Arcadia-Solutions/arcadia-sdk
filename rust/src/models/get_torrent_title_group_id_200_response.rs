use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTorrentTitleGroupId200Response {
    pub data: models::TorrentTitleGroupId,
    pub side_effects: Vec<models::SideEffect>,
}
