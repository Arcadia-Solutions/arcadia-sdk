use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetHomeData200Response {
    pub data: models::HomePage,
    pub side_effects: Vec<models::SideEffect>,
}
