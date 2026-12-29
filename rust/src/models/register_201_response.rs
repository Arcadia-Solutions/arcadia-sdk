use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Register201Response {
    pub data: models::RegisteredUser,
    pub side_effects: Vec<models::SideEffect>,
}
