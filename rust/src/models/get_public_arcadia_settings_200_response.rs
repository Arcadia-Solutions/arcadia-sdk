use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetPublicArcadiaSettings200Response {
    pub data: models::PublicArcadiaSettings,
    pub side_effects: Vec<models::SideEffect>,
}
