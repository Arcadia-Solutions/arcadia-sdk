use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WikiArticle {
    pub body: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub id: i64,
    pub title: String,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_by_id: i32,
}
