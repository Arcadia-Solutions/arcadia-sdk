use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTorrentActivitiesOverview200Response {
    pub data: models::TorrentActivitiesOverview,
    pub side_effects: Vec<models::SideEffect>,
}
