use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateConversation201Response {
    pub data: models::Conversation,
    pub side_effects: Vec<models::SideEffect>,
}
