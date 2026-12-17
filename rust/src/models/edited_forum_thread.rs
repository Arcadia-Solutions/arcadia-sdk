use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedForumThread {
    pub forum_sub_category_id: i32,
    pub id: i64,
    pub locked: bool,
    pub name: String,
}
