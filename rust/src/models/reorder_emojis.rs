use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReorderEmojis {
    pub emojis: Vec<models::ReorderEmojiEntry>,
}
