use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateMasterGroup200Response {
    pub data: models::MasterGroup,
    pub side_effects: Vec<models::SideEffect>,
}
