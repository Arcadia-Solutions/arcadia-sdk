use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RefetchTitleGroupPublicRatings200Response {
    pub data: models::RefetchTitleGroupPublicRatingsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
