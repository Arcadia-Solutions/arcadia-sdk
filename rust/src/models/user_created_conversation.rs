use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedConversation {
    pub first_message: models::UserCreatedConversationMessage,
    pub receiver_id: i32,
    pub subject: String,
}
