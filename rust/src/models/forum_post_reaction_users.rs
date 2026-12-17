use crate::models;
use serde::{Deserialize, Serialize};

/// The users who used one emoji on one forum post.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumPostReactionUsers {
    pub emoji_id: i32,
    /// The real amount of reactions, which can be greater than `users.len()`.
    pub total_amount: i64,
    /// Capped at 100 entries, oldest reaction first.
    pub users: Vec<models::UserLite>,
}
