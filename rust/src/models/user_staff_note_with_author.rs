use serde::{Deserialize, Serialize};

/// A note a staff member left on the profile of a user, along with the member of the staff who wrote it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserStaffNoteWithAuthor {
    pub author_id: i32,
    pub author_username: String,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub user_id: i32,
}
