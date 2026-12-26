use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateConversationsReadStatusForm {
    pub conversation_ids: Vec<i64>,
    pub read: bool,
}
