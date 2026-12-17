use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedForumThread {
    pub first_post: models::UserCreatedForumPost,
    pub forum_sub_category_id: i32,
    pub name: String,
}
