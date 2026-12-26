use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteConversationsForm {
    pub conversation_ids: Vec<i64>,
}
