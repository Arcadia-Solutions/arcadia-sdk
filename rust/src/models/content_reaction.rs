use serde::{Deserialize, Serialize};

/// One emoji used on one piece of content, with its count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ContentReaction {
    pub amount: i64,
    pub emoji_id: i32,
    pub emoji_image_version: i64,
    pub emoji_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_unicode_character: Option<String>,
    pub reacted_by_current_user: bool,
}
