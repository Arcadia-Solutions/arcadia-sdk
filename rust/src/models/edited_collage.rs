use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedCollage {
    pub category: models::CollageCategory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    pub description: String,
    pub id: i64,
    pub name: String,
    pub tags: Vec<String>,
}
