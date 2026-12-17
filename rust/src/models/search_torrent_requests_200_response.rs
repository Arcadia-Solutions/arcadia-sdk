use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTorrentRequests200Response {
    pub data: models::PaginatedResultsTorrentRequestWithTitleGroupLite,
    pub side_effects: Vec<models::SideEffect>,
}
