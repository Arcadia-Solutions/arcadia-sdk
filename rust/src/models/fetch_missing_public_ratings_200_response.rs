use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FetchMissingPublicRatings200Response {
    pub data: models::FetchMissingPublicRatingsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
