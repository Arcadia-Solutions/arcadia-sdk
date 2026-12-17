use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmojiUsage {
    pub emoji_id: i32,
    pub reactions_amount: i64,
}
