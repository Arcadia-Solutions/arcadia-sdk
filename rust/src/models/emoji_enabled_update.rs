use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmojiEnabledUpdate {
    pub enabled: bool,
    pub id: i32,
}
