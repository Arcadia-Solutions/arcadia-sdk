use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateMassGift201Response {
    pub data: models::MassGiftResult,
    pub side_effects: Vec<models::SideEffect>,
}
