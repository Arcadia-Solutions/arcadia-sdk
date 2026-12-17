use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedForumPost {
    pub content: String,
    pub id: i64,
    pub locked: bool,
    pub sticky: bool,
}
