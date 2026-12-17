use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTorrentActivities200Response {
    pub data: models::PaginatedResultsTorrentActivityAndUser,
    pub side_effects: Vec<models::SideEffect>,
}
