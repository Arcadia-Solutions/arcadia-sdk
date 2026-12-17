use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsUserEditChangeLogResultResultsInner {
    pub edited_at: chrono::DateTime<chrono::FixedOffset>,
    pub edited_by: models::UserLiteAvatar,
    pub edits: std::collections::HashMap<String, models::FieldEdit>,
    pub id: i64,
    pub item_id: i64,
    pub item_type: String,
}
