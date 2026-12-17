use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetMe200Response {
    pub data: models::Profile,
    pub side_effects: Vec<models::SideEffect>,
}
