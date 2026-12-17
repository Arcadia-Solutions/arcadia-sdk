use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedForumPostReaction {
    pub emoji_id: i32,
    pub forum_post_id: i64,
}
