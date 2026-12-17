use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RehashTorrentsWithSourceTag200Response {
    pub data: models::RehashTorrentsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
