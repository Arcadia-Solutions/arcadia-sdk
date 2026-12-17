use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetCollage200Response {
    pub data: models::CollageEnriched,
    pub side_effects: Vec<models::SideEffect>,
}
