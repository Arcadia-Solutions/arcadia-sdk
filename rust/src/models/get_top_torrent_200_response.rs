use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTopTorrent200Response {
    pub data: models::PaginatedResultsTorrentHierarchyLite,
    pub side_effects: Vec<models::SideEffect>,
}
