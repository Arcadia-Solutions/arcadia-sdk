use crate::models;
use serde::{Deserialize, Serialize};

/// A forum category along with the users allowed in it regardless of their class
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumCategoryEnriched {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub id: i32,
    /// only users of this class or of a class promoted from it see the category, every class when null
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_user_class_name: Option<String>,
    pub name: String,
    pub sort_order: i32,
    pub allowed_users: Vec<models::UserLite>,
}
