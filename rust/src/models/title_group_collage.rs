use crate::models;
use serde::{Deserialize, Serialize};

/// a collage containing a given title group, with the user who added it there
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupCollage {
    pub added_by: models::UserLite,
    pub category: models::CollageCategory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub description: String,
    pub entries_amount: i64,
    pub id: i64,
    pub last_entry_at: chrono::DateTime<chrono::FixedOffset>,
    pub name: String,
    pub tags: Vec<String>,
}
