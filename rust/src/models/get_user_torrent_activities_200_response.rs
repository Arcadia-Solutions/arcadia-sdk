use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserTorrentActivities200Response {
    pub data: models::PaginatedResultsTorrentActivityAndTitleGroup,
    pub side_effects: Vec<models::SideEffect>,
}
