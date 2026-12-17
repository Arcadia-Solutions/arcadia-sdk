use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedConversationMessage {
    pub content: String,
    pub conversation_id: i64,
}
