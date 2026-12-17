use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsUnauthorizedAccessResultsInner {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub missing_permission: models::UserPermission,
    pub path: String,
    pub user: models::UserLiteAvatar,
}
