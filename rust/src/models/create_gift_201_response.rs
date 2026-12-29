use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateGift201Response {
    pub data: models::Gift,
    pub side_effects: Vec<models::SideEffect>,
}
