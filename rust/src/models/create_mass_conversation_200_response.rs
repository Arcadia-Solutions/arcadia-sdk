use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateMassConversation200Response {
    pub data: models::MassMessageResult,
    pub side_effects: Vec<models::SideEffect>,
}
