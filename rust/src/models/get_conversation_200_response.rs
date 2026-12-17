use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetConversation200Response {
    pub data: models::ConversationHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
