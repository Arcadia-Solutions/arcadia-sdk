use serde::{Deserialize, Serialize};

/// Query of the paginated list of every title group comment written by a user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserTitleGroupCommentSearchQuery {
    pub created_by_id: i32,
    pub page: i32,
    pub page_size: i32,
}
