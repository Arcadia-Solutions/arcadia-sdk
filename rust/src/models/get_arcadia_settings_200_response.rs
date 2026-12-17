use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetArcadiaSettings200Response {
    pub data: models::ArcadiaSettings,
    pub side_effects: Vec<models::SideEffect>,
}
