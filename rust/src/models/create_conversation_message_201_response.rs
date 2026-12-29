use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateConversationMessage201Response {
    pub data: models::ConversationMessage,
    pub side_effects: Vec<models::SideEffect>,
}
